use serde::{Deserialize, Serialize};

const ECOSYSTEM_JSON: &str = include_str!("../../registry/ecosystem.json");

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EcosystemEntry {
    pub repo: String,
    pub url: String,
    pub stars: u64,
    pub verified_date: String,
    pub category: String,
    pub license: String,
    pub license_note: String,
    pub commercial_safe: bool,
    pub summary: String,
}

pub fn load_registry() -> Vec<EcosystemEntry> {
    serde_json::from_str(ECOSYSTEM_JSON).expect("valid embedded registry/ecosystem.json")
}

pub fn filter_registry(
    category: Option<&str>,
    license: Option<&str>,
    query: Option<&str>,
) -> Vec<EcosystemEntry> {
    let q = query.map(|s| s.to_ascii_lowercase());
    let cat = category.map(|s| s.to_ascii_lowercase());
    let lic = license.map(|s| s.to_ascii_lowercase());

    load_registry()
        .into_iter()
        .filter(|e| {
            if let Some(ref c) = cat {
                if c != "all" && !e.category.to_ascii_lowercase().contains(c) {
                    return false;
                }
            }
            if let Some(ref l) = lic {
                if l != "all" && !e.license.to_ascii_lowercase().contains(l) {
                    return false;
                }
            }
            if let Some(ref query_s) = q {
                let hay = format!("{} {} {} {}", e.repo, e.category, e.license, e.summary)
                    .to_ascii_lowercase();
                if !hay.contains(query_s) {
                    return false;
                }
            }
            true
        })
        .collect()
}

pub fn render_text(entries: &[EcosystemEntry]) {
    println!("agyskill index  matches={}  (credits & SPDX licenses preserved)", entries.len());
    println!();
    for e in entries {
        let badge = if e.commercial_safe { "SAFE" } else { "CHECK" };
        println!(
            "  [{:<5}] {:>7}*  {:<38} {:<12} {}",
            badge, e.stars, e.repo, e.license, e.category
        );
        println!("          {}  — {}", e.url, e.summary);
        if !e.license_note.is_empty() {
            println!("          note: {}", e.license_note);
        }
    }
}
