use crate::common::{discover_skills, tokenize};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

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

#[derive(Debug, Serialize)]
pub struct RouteScore {
    pub skill: String,
    pub confidence: f64,
    pub ensemble: f64,
    pub bm25: f64,
    pub tfidf_cosine: f64,
    pub naive_bayes: f64,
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
}

#[derive(Debug, Serialize)]
pub struct EvalReport {
    pub total_cases: usize,
    pub skills: usize,
    pub top1_accuracy: f64,
    pub top3_recall: f64,
    pub mrr: f64,
    pub macro_f1: f64,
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
    nb_token_counts: Vec<HashMap<String, usize>>,
    nb_totals: Vec<usize>,
    vocab_size: usize,
}

impl EnsembleRouter {
    /// Builds a 3-model ensemble (BM25 + TF-IDF cosine + Multinomial Naive Bayes)
    /// from skill metadata and optional labeled training examples.
    pub fn fit(skill_texts: &[(String, String)], extra_examples: &[(String, String)]) -> Self {
        let mut docs = Vec::with_capacity(skill_texts.len());
        let mut name_to_idx = HashMap::new();

        for (idx, (name, text)) in skill_texts.iter().enumerate() {
            let mut toks = tokenize(text);
            // Weight the skill's own name slightly for exact identifier matches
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

        let mut nb_token_counts: Vec<HashMap<String, usize>> =
            vec![HashMap::new(); docs.len()];
        let mut nb_totals = vec![0usize; docs.len()];

        // Seed NB counts from skill description tokens (weight 1)
        for (i, d) in docs.iter().enumerate() {
            for t in &d.tokens {
                *nb_token_counts[i].entry(t.clone()).or_insert(0) += 1;
                nb_totals[i] += 1;
            }
        }

        // Fold labeled examples into NB and lightly enrich doc TF (weight 1)
        for (label, prompt) in extra_examples {
            if let Some(&idx) = name_to_idx.get(label) {
                let ptoks = tokenize(prompt);
                for t in ptoks {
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
            // BM25 smooth IDF (always >= 0)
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

        Self {
            docs,
            idf,
            avg_dl: avg_dl.max(1.0),
            tfidf_vecs,
            nb_token_counts,
            nb_totals,
            vocab_size: vocab.len().max(1),
        }
    }

    pub fn score(&self, prompt: &str) -> Vec<RouteScore> {
        let qtoks = tokenize(prompt);
        let n = self.docs.len();
        if n == 0 {
            return Vec::new();
        }
        let mut qtf: HashMap<String, f64> = HashMap::new();
        for t in &qtoks {
            *qtf.entry(t.clone()).or_insert(0.0) += 1.0;
        }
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

        let bm25_norm = minmax_norm(&bm25_raw);
        let nb_prob = softmax(&nb_log);

        let mut ensemble_raw = vec![0.0; n];
        for i in 0..n {
            ensemble_raw[i] = 0.40 * bm25_norm[i] + 0.30 * cos_raw[i] + 0.30 * nb_prob[i];
        }
        let temp_scaled: Vec<f64> = ensemble_raw.iter().map(|v| v * 4.5).collect();
        let conf = softmax(&temp_scaled);

        let mut out: Vec<RouteScore> = (0..n)
            .map(|i| RouteScore {
                skill: self.docs[i].name.clone(),
                confidence: round4(conf[i]),
                ensemble: round4(ensemble_raw[i]),
                bm25: round4(bm25_norm[i]),
                tfidf_cosine: round4(cos_raw[i]),
                naive_bayes: round4(nb_prob[i]),
            })
            .collect();
        out.sort_by(|a, b| b.ensemble.partial_cmp(&a.ensemble).unwrap());
        out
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

/// Strict Leave-One-Out Cross-Validation: the evaluated prompt is excluded from NB/TF-IDF training.
pub fn evaluate_loo(skill_texts: &[(String, String)], cases: &[EvalCase]) -> EvalReport {
    let mut top1 = 0usize;
    let mut top3 = 0usize;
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
        let train: Vec<(String, String)> = cases
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, c)| (c.expected.clone(), c.prompt.clone()))
            .collect();
        let router = EnsembleRouter::fit(skill_texts, &train);
        let ranked = router.score(&case.prompt);
        *support.entry(case.expected.clone()).or_insert(0) += 1;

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
    let mut active_classes = 0usize;
    for (skill, &sup) in &support {
        let t = tp.get(skill).copied().unwrap_or(0);
        let f_p = fp.get(skill).copied().unwrap_or(0);
        let f_n = fn_c.get(skill).copied().unwrap_or(0);
        let prec = if t + f_p > 0 { t as f64 / (t + f_p) as f64 } else { 0.0 };
        let rec = if t + f_n > 0 { t as f64 / (t + f_n) as f64 } else { 0.0 };
        let f1 = if prec + rec > 0.0 { 2.0 * prec * rec / (prec + rec) } else { 0.0 };
        if sup > 0 {
            f1_sum += f1;
            active_classes += 1;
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

    let total = cases.len().max(1) as f64;
    EvalReport {
        total_cases: cases.len(),
        skills: skill_texts.len(),
        top1_accuracy: round4(top1 as f64 / total),
        top3_recall: round4(top3 as f64 / total),
        mrr: round4(mrr_sum / total),
        macro_f1: round4(if active_classes > 0 { f1_sum / active_classes as f64 } else { 0.0 }),
        per_skill,
        errors,
    }
}

fn minmax_norm(xs: &[f64]) -> Vec<f64> {
    let max_v = xs.iter().cloned().fold(0.0_f64, f64::max);
    if max_v <= 1e-9 {
        return vec![0.0; xs.len()];
    }
    xs.iter().map(|v| (v / max_v).clamp(0.0, 1.0)).collect()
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
        "agyskill eval (strict LOO-CV)  cases={}  skills={}",
        r.total_cases, r.skills
    );
    println!(
        "  Top-1 Accuracy : {:.1}%",
        r.top1_accuracy * 100.0
    );
    println!("  Top-3 Recall   : {:.1}%", r.top3_recall * 100.0);
    println!("  MRR            : {:.4}", r.mrr);
    println!("  Macro-F1       : {:.4}", r.macro_f1);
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
        println!("\n  Misclassifications ({}):", r.errors.len());
        for e in &r.errors {
            println!(
                "    exp={} pred={} ({:.1}%)  \"{}\"",
                e.expected,
                e.predicted,
                e.confidence * 100.0,
                e.prompt
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_separates_distinct_skills_and_detects_overlap() {
        let corpus = vec![
            ("sast-audit".to_string(), "Audit Python SQL injection command injection pickle SSRF vulnerabilities".to_string()),
            ("ml-eval-lab".to_string(), "Evaluate machine learning calibration Brier ECE temporal cross validation leakage".to_string()),
            ("sql-checker".to_string(), "Audit SQL injection database query vulnerabilities".to_string()),
        ];
        let router = EnsembleRouter::fit(&corpus, &[]);
        let top = router.score("check this python app for SQL injection and pickle");
        assert_eq!(top[0].skill, "sast-audit");
        let cols = router.detect_collisions(0.20);
        assert!(cols.pairs.iter().any(|p| p.skill_a == "sast-audit" && p.skill_b == "sql-checker"));
    }

    #[test]
    fn loo_eval_runs_without_leakage() {
        let corpus = vec![
            ("alpha".to_string(), "debug stacktrace crash reproduction".to_string()),
            ("beta".to_string(), "profile latency memory flamegraph lcp".to_string()),
        ];
        let cases = vec![
            EvalCase { prompt: "reproduce crash stacktrace".to_string(), expected: "alpha".to_string() },
            EvalCase { prompt: "debug null pointer crash".to_string(), expected: "alpha".to_string() },
            EvalCase { prompt: "measure memory leak flamegraph".to_string(), expected: "beta".to_string() },
            EvalCase { prompt: "optimize lcp latency profile".to_string(), expected: "beta".to_string() },
        ];
        let r = evaluate_loo(&corpus, &cases);
        assert_eq!(r.total_cases, 4);
        assert!(r.top1_accuracy >= 0.75);
    }
}
