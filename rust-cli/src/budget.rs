use crate::common::discover_skills;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct BudgetEntry {
    pub name: String,
    pub frontmatter_tokens: usize,
    pub body_tokens: usize,
    pub extra_tokens: usize,
    pub total_tokens: usize,
    pub savings_pct: f64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BudgetReport {
    pub target: String,
    pub skill_count: usize,
    pub context_limit: usize,
    pub always_on_tokens: usize,
    pub always_on_pct: f64,
    pub eager_total_tokens: usize,
    pub progressive_savings_pct: f64,
    pub warnings: Vec<String>,
    pub skills: Vec<BudgetEntry>,
}

pub fn analyze_budget(path: &Path, context_limit: usize) -> BudgetReport {
    let skills = discover_skills(path);
    let mut entries = Vec::new();
    let mut always_on_tokens = 0usize;
    let mut eager_total_tokens = 0usize;

    for s in skills {
        let mut warnings = Vec::new();
        if s.frontmatter_tokens > 120 {
            warnings.push(format!(
                "frontmatter_tokens={} > 120 (bloat on every turn)",
                s.frontmatter_tokens
            ));
        }
        if s.body_tokens > 2500 {
            warnings.push(format!(
                "body_tokens={} > 2500 (move detail into references/)",
                s.body_tokens
            ));
        }
        let savings_pct = if s.total_tokens > 0 {
            ((s.total_tokens.saturating_sub(s.frontmatter_tokens)) as f64 / s.total_tokens as f64)
                * 100.0
        } else {
            0.0
        };
        always_on_tokens += s.frontmatter_tokens;
        eager_total_tokens += s.total_tokens;
        entries.push(BudgetEntry {
            name: s.name,
            frontmatter_tokens: s.frontmatter_tokens,
            body_tokens: s.body_tokens,
            extra_tokens: s.extra_tokens,
            total_tokens: s.total_tokens,
            savings_pct: (savings_pct * 10.0).round() / 10.0,
            warnings,
        });
    }

    let mut warnings = Vec::new();
    if always_on_tokens > 2000 {
        warnings.push(format!(
            "Total always-on frontmatter ({always_on_tokens} est tokens) exceeds 2000 — consider selective profile installs."
        ));
    }
    if entries.len() > 25 {
        warnings.push(format!(
            "{} globally mounted skills risk trigger collisions; prefer <= 15 active per workspace.",
            entries.len()
        ));
    }

    let always_on_pct = if context_limit > 0 {
        (always_on_tokens as f64 / context_limit as f64) * 100.0
    } else {
        0.0
    };
    let progressive_savings_pct = if eager_total_tokens > 0 {
        ((eager_total_tokens.saturating_sub(always_on_tokens)) as f64
            / eager_total_tokens as f64)
            * 100.0
    } else {
        0.0
    };

    BudgetReport {
        target: path.to_string_lossy().replace('\\', "/"),
        skill_count: entries.len(),
        context_limit,
        always_on_tokens,
        always_on_pct: (always_on_pct * 1000.0).round() / 1000.0,
        eager_total_tokens,
        progressive_savings_pct: (progressive_savings_pct * 10.0).round() / 10.0,
        warnings,
        skills: entries,
    }
}

pub fn render_text(r: &BudgetReport) {
    println!("agyskill budget  target={}  skills={}", r.target, r.skill_count);
    println!(
        "  always-on frontmatter : {} est. tokens ({:.3}% of {} window)",
        r.always_on_tokens, r.always_on_pct, r.context_limit
    );
    println!(
        "  full eager load       : {} est. tokens  |  progressive savings: {:.1}%",
        r.eager_total_tokens, r.progressive_savings_pct
    );
    println!();
    println!(
        "  {:<22} {:>6} {:>7} {:>7} {:>7} {:>7}",
        "SKILL", "FRONT", "BODY", "EXTRA", "TOTAL", "SAVED%"
    );
    for s in &r.skills {
        println!(
            "  {:<22} {:>6} {:>7} {:>7} {:>7} {:>6.1}%",
            s.name, s.frontmatter_tokens, s.body_tokens, s.extra_tokens, s.total_tokens, s.savings_pct
        );
        for w in &s.warnings {
            println!("    WARN  {w}");
        }
    }
    for w in &r.warnings {
        println!("\n  WARN  {w}");
    }
}
