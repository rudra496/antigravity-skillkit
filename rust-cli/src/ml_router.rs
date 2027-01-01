use crate::common::{discover_skills, tokenize};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Copy)]
pub enum ModelVariant {
    Ensemble,
    Bm25Only,
    TfIdfOnly,
    NaiveBayesOnly,
}

impl ModelVariant {
    pub fn name(&self) -> &'static str {
        match self {
            ModelVariant::Ensemble => "Ensemble (0.60/0.30/0.10 cal)",
            ModelVariant::Bm25Only => "BM25 only",
            ModelVariant::TfIdfOnly => "TF-IDF Cosine only",
            ModelVariant::NaiveBayesOnly => "Multinomial NB only",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct EvalCase {
    pub prompt: String,
    pub expected: String,
}

#[derive(Debug, Serialize)]
pub struct CollisionPair {
    pub skill_a: String,
    pub skill_b: String,
    pub cosine_similarity: f64,
    pub shared_terms: Vec<String>,
    pub risk: String,
}

#[derive(Debug, Serialize)]
pub struct CollisionReport {
    pub skill_count: usize,
    pub threshold: f64,
    pub pairs: Vec<CollisionPair>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RouteScore {
    pub skill: String,
    pub confidence: f64,
    pub ensemble: f64,
    pub bm25: f64,
    pub tfidf_cosine: f64,
    pub naive_bayes: f64,
}

#[derive(Debug, Serialize)]
pub struct RouteDecision {
    pub prompt: String,
    pub abstained: bool,
    pub ood_signal: f64,
    pub ood_threshold: f64,
    pub latency_ms: f64,
    pub top: Vec<RouteScore>,
}

#[derive(Debug, Serialize)]
pub struct ClassMetrics {
    pub skill: String,
    pub support: usize,
    pub tp: usize,
    pub fp: usize,
    pub fn_count: usize,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
}

#[derive(Debug, Serialize)]
pub struct Misclassification {
    pub prompt: String,
    pub expected: String,
    pub predicted: String,
    pub confidence: f64,
    pub ood_signal: f64,
}

#[derive(Debug, Serialize)]
pub struct AblationRow {
    pub model: String,
    pub top1_accuracy: f64,
    pub top3_recall: f64,
    pub mrr: f64,
    pub macro_f1: f64,
}

#[derive(Debug, Serialize)]
pub struct EvalReport {
    pub in_domain_cases: usize,
    pub ood_cases: usize,
    pub skills: usize,
    pub ood_threshold: f64,
    pub top1_accuracy: f64,
    pub top3_recall: f64,
    pub mrr: f64,
    pub macro_f1: f64,
    pub ood_rejection_rate: f64,
    pub false_abstain_rate: f64,
    pub total_latency_ms: f64,
    pub ablation: Vec<AblationRow>,
    pub per_skill: Vec<ClassMetrics>,
    pub errors: Vec<Misclassification>,
}

struct SkillDoc {
    name: String,
    tokens: Vec<String>,
    tf: HashMap<String, f64>,
    len: usize,
}

pub struct EnsembleRouter {
    docs: Vec<SkillDoc>,
    idf: HashMap<String, f64>,
    avg_dl: f64,
    tfidf_vecs: Vec<HashMap<String, f64>>,
    vocab: HashSet<String>,
    nb_token_counts: Vec<HashMap<String, usize>>,
    nb_totals: Vec<usize>,
    vocab_size: usize,
}

impl EnsembleRouter {
    pub fn fit(skill_texts: &[(String, String)], extra_examples: &[(String, String)]) -> Self {
        let mut docs = Vec::with_capacity(skill_texts.len());
        let mut name_to_idx = HashMap::new();

        for (idx, (name, text)) in skill_texts.iter().enumerate() {
            let mut toks = tokenize(text);
            let name_toks = tokenize(&name.replace('-', " "));
            toks.extend(name_toks.clone());
            toks.extend(name_toks);

            let mut tf = HashMap::new();
            for t in &toks {
                *tf.entry(t.clone()).or_insert(0.0) += 1.0;
            }
            let len = toks.len().max(1);
            name_to_idx.insert(name.clone(), idx);
            docs.push(SkillDoc {
                name: name.clone(),
                tokens: toks,
                tf,
                len,
            });
        }

        let mut nb_token_counts: Vec<HashMap<String, usize>> = vec![HashMap::new(); docs.len()];
        let mut nb_totals = vec![0usize; docs.len()];

        for (i, d) in docs.iter().enumerate() {
            for t in &d.tokens {
                *nb_token_counts[i].entry(t.clone()).or_insert(0) += 1;
                nb_totals[i] += 1;
            }
        }

        for (label, prompt) in extra_examples {
            if let Some(&idx) = name_to_idx.get(label) {
                for t in tokenize(prompt) {
                    *nb_token_counts[idx].entry(t.clone()).or_insert(0) += 2;
                    nb_totals[idx] += 2;
                    *docs[idx].tf.entry(t.clone()).or_insert(0.0) += 0.5;
                    docs[idx].tokens.push(t);
                    docs[idx].len += 1;
                }
            }
        }

        let n_docs = docs.len().max(1) as f64;
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut vocab: HashSet<String> = HashSet::new();
        for d in &docs {
            let mut seen = HashSet::new();
            for t in d.tf.keys() {
                vocab.insert(t.clone());
                if seen.insert(t.clone()) {
                    *df.entry(t.clone()).or_insert(0) += 1;
                }
            }
        }

        let mut idf = HashMap::new();
        for (term, count) in df {
            let c = count as f64;
            let val = ((n_docs - c + 0.5) / (c + 0.5) + 1.0).ln();
            idf.insert(term, val.max(0.01));
        }

        let avg_dl = docs.iter().map(|d| d.len as f64).sum::<f64>() / n_docs;

        let mut tfidf_vecs = Vec::with_capacity(docs.len());
        for d in &docs {
            let mut vec = HashMap::new();
            let mut norm_sq = 0.0;
            for (term, &freq) in &d.tf {
                let w = (1.0 + freq.ln()) * idf.get(term).copied().unwrap_or(0.01);
                norm_sq += w * w;
                vec.insert(term.clone(), w);
            }
            let norm = norm_sq.sqrt().max(1e-9);
            for w in vec.values_mut() {
                *w /= norm;
            }
            tfidf_vecs.push(vec);
        }

        let vocab_size = vocab.len().max(1);
        Self {
            docs,
            idf,
            avg_dl: avg_dl.max(1.0),
            tfidf_vecs,
            vocab,
            nb_token_counts,
            nb_totals,
            vocab_size,
        }
    }

    /// Computes (ranked scores, OOD in-domain signal in [0, 1]).
    /// OOD signal blends best raw TF-IDF cosine and in-vocabulary query coverage
    /// so unrelated prompts abstain cleanly instead of forcing a bogus skill.
    pub fn score_with_ood(&self, prompt: &str, variant: ModelVariant) -> (Vec<RouteScore>, f64) {
        let qtoks = tokenize(prompt);
        let n = self.docs.len();
        if n == 0 || qtoks.is_empty() {
            return (Vec::new(), 0.0);
        }

        let mut qtf: HashMap<String, f64> = HashMap::new();
        let mut unique_q: HashSet<&str> = HashSet::new();
        let mut in_vocab_hits = 0usize;
        for t in &qtoks {
            *qtf.entry(t.clone()).or_insert(0.0) += 1.0;
            if unique_q.insert(t.as_str()) && self.vocab.contains(t) {
                in_vocab_hits += 1;
            }
        }
        let coverage = in_vocab_hits as f64 / unique_q.len().max(1) as f64;

        let mut qvec: HashMap<String, f64> = HashMap::new();
        let mut qnorm_sq = 0.0;
        for (term, &freq) in &qtf {
            let idf = self.idf.get(term).copied().unwrap_or(0.5);
            let w = (1.0 + freq.ln()) * idf;
            qnorm_sq += w * w;
            qvec.insert(term.clone(), w);
        }
        let qnorm = qnorm_sq.sqrt().max(1e-9);
        for w in qvec.values_mut() {
            *w /= qnorm;
        }

        let k1 = 1.5;
        let b = 0.75;
        let alpha = 1.0;

        let mut bm25_raw = vec![0.0; n];
        let mut cos_raw = vec![0.0; n];
        let mut nb_log = vec![0.0; n];

        for i in 0..n {
            let d = &self.docs[i];
            let dl = d.len as f64;
            let mut bm = 0.0;
            for t in &qtoks {
                if let Some(&f) = d.tf.get(t) {
                    let idf = self.idf.get(t).copied().unwrap_or(0.01);
                    bm += idf * (f * (k1 + 1.0)) / (f + k1 * (1.0 - b + b * dl / self.avg_dl));
                }
            }
            bm25_raw[i] = bm;

            let mut dot = 0.0;
            for (t, &qw) in &qvec {
                if let Some(&dw) = self.tfidf_vecs[i].get(t) {
                    dot += qw * dw;
                }
            }
            cos_raw[i] = dot;

            let denom = (self.nb_totals[i] as f64) + alpha * (self.vocab_size as f64);
            let mut lp = 0.0;
            for t in &qtoks {
                let c = self.nb_token_counts[i].get(t).copied().unwrap_or(0) as f64;
                lp += ((c + alpha) / denom).ln();
            }
            nb_log[i] = lp;
        }

        let bm25_sat: Vec<f64> = bm25_raw.iter().map(|v| v / (v + 3.0)).collect();
        let nb_prob = softmax(&nb_log);
        // Scale-align components to [0, 1] before blending so overconfident NB spikes
        // cannot dominate smaller cosine magnitudes.
        let cos_scaled = scale_max(&cos_raw);
        let bm25_scaled = scale_max(&bm25_sat);
        let nb_soft_log: Vec<f64> = nb_log.iter().map(|v| v / 3.0).collect();
        let nb_cal = softmax(&nb_soft_log);
        let nb_scaled = scale_max(&nb_cal);

        let best_cos = cos_raw.iter().cloned().fold(0.0_f64, f64::max);
        let max_bm25 = bm25_raw.iter().cloned().fold(0.0_f64, f64::max);
        // Domain-specific overlap: require real vocabulary & lexical alignment
        let ood_signal = round4(
            0.45 * best_cos + 0.35 * coverage + 0.20 * (max_bm25 / (max_bm25 + 3.0)),
        );

        let mut score_raw = vec![0.0; n];
        for i in 0..n {
            score_raw[i] = match variant {
                ModelVariant::Ensemble => 0.60 * cos_scaled[i] + 0.30 * bm25_scaled[i] + 0.10 * nb_scaled[i],
                ModelVariant::Bm25Only => bm25_sat[i],
                ModelVariant::TfIdfOnly => cos_raw[i],
                ModelVariant::NaiveBayesOnly => nb_prob[i],
            };
        }

        let temp_scaled: Vec<f64> = score_raw.iter().map(|v| v * 4.5).collect();
        let conf = softmax(&temp_scaled);

        let mut out: Vec<RouteScore> = (0..n)
            .map(|i| RouteScore {
                skill: self.docs[i].name.clone(),
                confidence: round4(conf[i]),
                ensemble: round4(score_raw[i]),
                bm25: round4(bm25_sat[i]),
                tfidf_cosine: round4(cos_raw[i]),
                naive_bayes: round4(nb_prob[i]),
            })
            .collect();
        out.sort_by(|a, b| b.ensemble.partial_cmp(&a.ensemble).unwrap());
        (out, ood_signal)
    }

    pub fn route(&self, prompt: &str, top: usize, ood_threshold: f64) -> RouteDecision {
        let t0 = Instant::now();
        let (ranked, signal) = self.score_with_ood(prompt, ModelVariant::Ensemble);
        let latency_ms = round4(t0.elapsed().as_secs_f64() * 1000.0);
        let abstained = signal < ood_threshold || ranked.is_empty();
        RouteDecision {
            prompt: prompt.to_string(),
            abstained,
            ood_signal: signal,
            ood_threshold,
            latency_ms,
            top: ranked.into_iter().take(top.max(1)).collect(),
        }
    }

    pub fn detect_collisions(&self, threshold: f64) -> CollisionReport {
        let mut pairs = Vec::new();
        for i in 0..self.docs.len() {
            for j in (i + 1)..self.docs.len() {
                let mut dot = 0.0;
                let mut shared: Vec<(f64, String)> = Vec::new();
                for (t, &wi) in &self.tfidf_vecs[i] {
                    if let Some(&wj) = self.tfidf_vecs[j].get(t) {
                        let contrib = wi * wj;
                        dot += contrib;
                        shared.push((contrib, t.clone()));
                    }
                }
                if dot >= threshold {
                    shared.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
                    let top_terms = shared.into_iter().take(5).map(|(_, t)| t).collect();
                    let risk = if dot >= 0.45 {
                        "HIGH"
                    } else if dot >= 0.30 {
                        "MEDIUM"
                    } else {
                        "LOW"
                    }
                    .to_string();
                    pairs.push(CollisionPair {
                        skill_a: self.docs[i].name.clone(),
                        skill_b: self.docs[j].name.clone(),
                        cosine_similarity: round4(dot),
                        shared_terms: top_terms,
                        risk,
                    });
                }
            }
        }
        pairs.sort_by(|a, b| b.cosine_similarity.partial_cmp(&a.cosine_similarity).unwrap());
        CollisionReport {
            skill_count: self.docs.len(),
            threshold,
            pairs,
        }
    }
}

pub fn load_skill_corpus(path: &Path) -> Vec<(String, String)> {
    discover_skills(path)
        .into_iter()
        .map(|s| {
            let text = format!("{} {}", s.description, s.body.chars().take(1200).collect::<String>());
            (s.name, text)
        })
        .collect()
}

pub fn load_skill_descriptions_only(path: &Path) -> Vec<(String, String)> {
    discover_skills(path)
        .into_iter()
        .map(|s| (s.name, s.description))
        .collect()
}

pub fn load_eval_cases(path: &Path) -> Result<Vec<EvalCase>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("failed reading {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid eval JSON: {e}"))
}

fn eval_variant(
    skill_texts: &[(String, String)],
    cases: &[EvalCase],
    variant: ModelVariant,
    ood_threshold: f64,
) -> (AblationRow, Vec<ClassMetrics>, Vec<Misclassification>, usize, usize, usize, usize) {
    let mut top1 = 0usize;
    let mut top3 = 0usize;
    let mut in_domain = 0usize;
    let mut ood_total = 0usize;
    let mut ood_rejected = 0usize;
    let mut false_abstain = 0usize;
    let mut mrr_sum = 0.0;

    let mut tp: BTreeMap<String, usize> = BTreeMap::new();
    let mut fp: BTreeMap<String, usize> = BTreeMap::new();
    let mut fn_c: BTreeMap<String, usize> = BTreeMap::new();
    let mut support: BTreeMap<String, usize> = BTreeMap::new();
    let mut errors = Vec::new();

    for (name, _) in skill_texts {
        tp.insert(name.clone(), 0);
        fp.insert(name.clone(), 0);
        fn_c.insert(name.clone(), 0);
        support.insert(name.clone(), 0);
    }

    for (i, case) in cases.iter().enumerate() {
        // Strict LOO-CV: exclude held-out prompt AND never fold ABSTAIN cases into skill models
        let train: Vec<(String, String)> = cases
            .iter()
            .enumerate()
            .filter(|(j, c)| *j != i && c.expected != "ABSTAIN")
            .map(|(_, c)| (c.expected.clone(), c.prompt.clone()))
            .collect();
        let router = EnsembleRouter::fit(skill_texts, &train);
        let (ranked, sig) = router.score_with_ood(&case.prompt, variant);

        if case.expected == "ABSTAIN" {
            ood_total += 1;
            if sig < ood_threshold || ranked.is_empty() {
                ood_rejected += 1;
            } else if matches!(variant, ModelVariant::Ensemble) {
                errors.push(Misclassification {
                    prompt: case.prompt.clone(),
                    expected: "ABSTAIN".to_string(),
                    predicted: ranked[0].skill.clone(),
                    confidence: ranked[0].confidence,
                    ood_signal: sig,
                });
            }
            continue;
        }

        in_domain += 1;
        *support.entry(case.expected.clone()).or_insert(0) += 1;
        if sig < ood_threshold {
            false_abstain += 1;
        }

        if let Some(pos) = ranked.iter().position(|r| r.skill == case.expected) {
            mrr_sum += 1.0 / (pos as f64 + 1.0);
            if pos == 0 {
                top1 += 1;
                *tp.entry(case.expected.clone()).or_insert(0) += 1;
            } else {
                *fn_c.entry(case.expected.clone()).or_insert(0) += 1;
                if let Some(pred) = ranked.first() {
                    *fp.entry(pred.skill.clone()).or_insert(0) += 1;
                    errors.push(Misclassification {
                        prompt: case.prompt.clone(),
                        expected: case.expected.clone(),
                        predicted: pred.skill.clone(),
                        confidence: pred.confidence,
                        ood_signal: sig,
                    });
                }
            }
            if pos < 3 {
                top3 += 1;
            }
        }
    }

    let mut per_skill = Vec::new();
    let mut f1_sum = 0.0;
    let mut active = 0usize;
    for (skill, &sup) in &support {
        let t = tp.get(skill).copied().unwrap_or(0);
        let f_p = fp.get(skill).copied().unwrap_or(0);
        let f_n = fn_c.get(skill).copied().unwrap_or(0);
        let prec = if t + f_p > 0 { t as f64 / (t + f_p) as f64 } else { 0.0 };
        let rec = if t + f_n > 0 { t as f64 / (t + f_n) as f64 } else { 0.0 };
        let f1 = if prec + rec > 0.0 { 2.0 * prec * rec / (prec + rec) } else { 0.0 };
        if sup > 0 {
            f1_sum += f1;
            active += 1;
        }
        per_skill.push(ClassMetrics {
            skill: skill.clone(),
            support: sup,
            tp: t,
            fp: f_p,
            fn_count: f_n,
            precision: round4(prec),
            recall: round4(rec),
            f1: round4(f1),
        });
    }

    let denom = in_domain.max(1) as f64;
    let row = AblationRow {
        model: variant.name().to_string(),
        top1_accuracy: round4(top1 as f64 / denom),
        top3_recall: round4(top3 as f64 / denom),
        mrr: round4(mrr_sum / denom),
        macro_f1: round4(if active > 0 { f1_sum / active as f64 } else { 0.0 }),
    };
    (row, per_skill, errors, in_domain, ood_total, ood_rejected, false_abstain)
}

pub fn evaluate_loo(
    skill_texts: &[(String, String)],
    cases: &[EvalCase],
    ood_threshold: f64,
) -> EvalReport {
    let t0 = Instant::now();
    let (ens_row, per_skill, errors, in_domain, ood_total, ood_rejected, false_abstain) =
        eval_variant(skill_texts, cases, ModelVariant::Ensemble, ood_threshold);
    let (bm_row, _, _, _, _, _, _) =
        eval_variant(skill_texts, cases, ModelVariant::Bm25Only, ood_threshold);
    let (tf_row, _, _, _, _, _, _) =
        eval_variant(skill_texts, cases, ModelVariant::TfIdfOnly, ood_threshold);
    let (nb_row, _, _, _, _, _, _) =
        eval_variant(skill_texts, cases, ModelVariant::NaiveBayesOnly, ood_threshold);

    let ood_rejection_rate = if ood_total > 0 {
        round4(ood_rejected as f64 / ood_total as f64)
    } else {
        1.0
    };
    let false_abstain_rate = if in_domain > 0 {
        round4(false_abstain as f64 / in_domain as f64)
    } else {
        0.0
    };

    EvalReport {
        in_domain_cases: in_domain,
        ood_cases: ood_total,
        skills: skill_texts.len(),
        ood_threshold,
        top1_accuracy: ens_row.top1_accuracy,
        top3_recall: ens_row.top3_recall,
        mrr: ens_row.mrr,
        macro_f1: ens_row.macro_f1,
        ood_rejection_rate,
        false_abstain_rate,
        total_latency_ms: round4(t0.elapsed().as_secs_f64() * 1000.0),
        ablation: vec![bm_row, tf_row, nb_row, ens_row],
        per_skill,
        errors,
    }
}

fn scale_max(xs: &[f64]) -> Vec<f64> {
    let m = xs.iter().cloned().fold(0.0_f64, f64::max);
    if m <= 1e-12 {
        return vec![0.0; xs.len()];
    }
    xs.iter().map(|v| (v / m).clamp(0.0, 1.0)).collect()
}

fn softmax(xs: &[f64]) -> Vec<f64> {
    if xs.is_empty() {
        return Vec::new();
    }
    let max_v = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = xs.iter().map(|v| (v - max_v).exp()).collect();
    let sum: f64 = exps.iter().sum::<f64>().max(1e-12);
    exps.into_iter().map(|e| e / sum).collect()
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn render_collisions(r: &CollisionReport) {
    println!(
        "agyskill collide  skills={}  threshold={:.2}",
        r.skill_count, r.threshold
    );
    if r.pairs.is_empty() {
        println!("  PASS  0 colliding pairs above threshold");
        return;
    }
    for p in &r.pairs {
        println!(
            "  [{:<6}] cos={:.4}  {} <-> {}  shared=[{}]",
            p.risk,
            p.cosine_similarity,
            p.skill_a,
            p.skill_b,
            p.shared_terms.join(", ")
        );
    }
}

pub fn render_eval(r: &EvalReport) {
    println!(
        "agyskill eval (strict LOO-CV + ablation)  in_domain={}  ood={}  skills={}  ({:.1} ms)",
        r.in_domain_cases, r.ood_cases, r.skills, r.total_latency_ms
    );
    println!();
    println!("  {:<28} {:>8} {:>8} {:>8} {:>9}", "MODEL", "TOP-1", "TOP-3", "MRR", "MACRO-F1");
    for a in &r.ablation {
        println!(
            "  {:<28} {:>7.1}% {:>7.1}% {:>8.4} {:>9.4}",
            a.model,
            a.top1_accuracy * 100.0,
            a.top3_recall * 100.0,
            a.mrr,
            a.macro_f1
        );
    }
    println!();
    println!(
        "  OOD Rejection (thr={:.2}) : {:.1}%  |  In-Domain False-Abstain: {:.1}%",
        r.ood_threshold,
        r.ood_rejection_rate * 100.0,
        r.false_abstain_rate * 100.0
    );
    println!();
    println!(
        "  {:<22} {:>4} {:>4} {:>4} {:>4} {:>7} {:>7} {:>7}",
        "SKILL", "SUP", "TP", "FP", "FN", "PREC", "REC", "F1"
    );
    for c in &r.per_skill {
        println!(
            "  {:<22} {:>4} {:>4} {:>4} {:>4} {:>7.3} {:>7.3} {:>7.3}",
            c.skill, c.support, c.tp, c.fp, c.fn_count, c.precision, c.recall, c.f1
        );
    }
    if !r.errors.is_empty() {
        println!("\n  Errors / OOD False Triggers ({}):", r.errors.len());
        for e in &r.errors {
            println!(
                "    exp={} pred={} (conf={:.1}%, sig={:.3})  \"{}\"",
                e.expected,
                e.predicted,
                e.confidence * 100.0,
                e.ood_signal,
                e.prompt
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_separates_distinct_skills_and_abstains_on_ood() {
        let corpus = vec![
            ("sast-audit".to_string(), "Audit Python SQL injection command injection pickle SSRF vulnerabilities".to_string()),
            ("ml-eval-lab".to_string(), "Evaluate machine learning calibration Brier ECE temporal cross validation leakage".to_string()),
            ("sql-checker".to_string(), "Audit SQL injection database query vulnerabilities".to_string()),
        ];
        let router = EnsembleRouter::fit(&corpus, &[]);
        let d_in = router.route("check this python app for SQL injection and pickle", 3, 0.20);
        assert!(!d_in.abstained);
        assert_eq!(d_in.top[0].skill, "sast-audit");
        let d_ood = router.route("what is the weather forecast in Tokyo tomorrow", 3, 0.20);
        assert!(d_ood.abstained);
        let cols = router.detect_collisions(0.20);
        assert!(cols.pairs.iter().any(|p| p.skill_a == "sast-audit" && p.skill_b == "sql-checker"));
    }

    #[test]
    fn loo_eval_runs_ablation_and_ood() {
        let corpus = vec![
            ("alpha".to_string(), "debug stacktrace crash reproduction".to_string()),
            ("beta".to_string(), "profile latency memory flamegraph lcp".to_string()),
        ];
        let cases = vec![
            EvalCase { prompt: "reproduce crash stacktrace".to_string(), expected: "alpha".to_string() },
            EvalCase { prompt: "debug null pointer crash".to_string(), expected: "alpha".to_string() },
            EvalCase { prompt: "measure memory leak flamegraph".to_string(), expected: "beta".to_string() },
            EvalCase { prompt: "optimize lcp latency profile".to_string(), expected: "beta".to_string() },
            EvalCase { prompt: "bake chocolate sourdough bread recipe".to_string(), expected: "ABSTAIN".to_string() },
        ];
        let r = evaluate_loo(&corpus, &cases, 0.20);
        assert_eq!(r.in_domain_cases, 4);
        assert_eq!(r.ood_cases, 1);
        assert_eq!(r.ablation.len(), 4);
        assert_eq!(r.ood_rejection_rate, 1.0);
    }
}
