use crate::common::{discover_skills, parse_frontmatter_fields, split_frontmatter};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct ValidationIssue {
    pub level: String,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ValidationReport {
    pub target: String,
    pub skills_checked: usize,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<ValidationIssue>,
}

pub fn validate_repo(root: &Path) -> ValidationReport {
    let mut issues = Vec::new();
    let name_re = Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
    let rel_link_re = Regex::new(r"\]\((\./[^)#]+)").unwrap();

    // 1. Validate plugin.json if present
    let plugin_path = root.join("plugin.json");
    if plugin_path.is_file() {
        match fs::read_to_string(&plugin_path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()))
        {
            Ok(v) => {
                if v.get("name").and_then(|x| x.as_str()).map(|s| s.is_empty()).unwrap_or(true) {
                    issues.push(err("plugin.json", "Missing non-empty 'name' field."));
                }
                for url_key in ["homepage", "repository"] {
                    if let Some(u) = v.get(url_key).and_then(|x| x.as_str()) {
                        if !u.starts_with("https://") {
                            issues.push(err("plugin.json", &format!("'{url_key}' must use https://")));
                        }
                    }
                }
            }
            Err(e) => issues.push(err("plugin.json", &format!("Invalid JSON: {e}"))),
        }
    }

    // 2. Validate hooks.json (native Antigravity format) if present
    let hooks_path = root.join("hooks.json");
    if hooks_path.is_file() {
        match fs::read_to_string(&hooks_path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()))
        {
            Ok(Value::Object(map)) => {
                for (hook_name, def) in map {
                    for event_key in ["PreToolUse", "PostToolUse"] {
                        if let Some(groups) = def.get(event_key).and_then(|x| x.as_array()) {
                            for g in groups {
                                if g.get("matcher").and_then(|x| x.as_str()).is_none() {
                                    issues.push(err("hooks.json", &format!("{hook_name}.{event_key} missing 'matcher' string.")));
                                }
                                let handlers = g.get("hooks").and_then(|x| x.as_array());
                                if handlers.map(|a| a.is_empty()).unwrap_or(true) {
                                    issues.push(err("hooks.json", &format!("{hook_name}.{event_key} missing non-empty 'hooks' array.")));
                                } else {
                                    for h in handlers.unwrap() {
                                        let cmd = h.get("command").and_then(|x| x.as_str()).unwrap_or("");
                                        if cmd.is_empty() {
                                            issues.push(err("hooks.json", &format!("{hook_name}.{event_key} handler missing 'command'.")));
                                        } else if cmd.trim().ends_with(".sh") {
                                            issues.push(warn("hooks.json", &format!("{hook_name}.{event_key} uses .sh command '{cmd}' which fails under cmd.exe on Windows; prefer 'node ./scripts/...'")));
                                        }
                                        if let Some(t) = h.get("timeout") {
                                            if t.as_i64().map(|v| v <= 0).unwrap_or(true) {
                                                issues.push(err("hooks.json", &format!("{hook_name}.{event_key} 'timeout' must be positive integer.")));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Ok(_) => issues.push(err("hooks.json", "Top-level value must be a JSON object.")),
            Err(e) => issues.push(err("hooks.json", &format!("Invalid JSON: {e}"))),
        }
    }

    // 3. Validate skills.json if present
    let skills_cfg = root.join("skills.json");
    if skills_cfg.is_file() {
        if let Err(e) = fs::read_to_string(&skills_cfg)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()))
        {
            issues.push(err("skills.json", &format!("Invalid JSON: {e}")));
        }
    }

    // 4. Validate every SKILL.md
    let skills = discover_skills(root);
    if skills.is_empty() {
        issues.push(err(&root.to_string_lossy(), "No SKILL.md files found."));
    }
    for s in &skills {
        let rel = s
            .skill_md_path
            .strip_prefix(root)
            .unwrap_or(&s.skill_md_path)
            .to_string_lossy()
            .replace('\\', "/");
        let raw = fs::read_to_string(&s.skill_md_path).unwrap_or_default();
        let (fm_opt, body) = split_frontmatter(&raw);
        match fm_opt {
            None => issues.push(err(&rel, "Missing YAML frontmatter block (--- ... ---).")),
            Some(fm) => {
                let (name_opt, desc_opt) = parse_frontmatter_fields(&fm);
                match name_opt {
                    None => issues.push(err(&rel, "Frontmatter missing required 'name'.")),
                    Some(n) => {
                        if !name_re.is_match(&n) {
                            issues.push(err(&rel, &format!("Skill name '{n}' must be lowercase hyphenated (a-z0-9-).")));
                        }
                        if n != s.dir_name {
                            issues.push(warn(&rel, &format!("Skill name '{n}' differs from directory '{}'.", s.dir_name)));
                        }
                    }
                }
                match desc_opt {
                    None => issues.push(err(&rel, "Frontmatter missing required 'description'.")),
                    Some(d) => {
                        if d.len() < 35 {
                            issues.push(warn(&rel, "Description is very short (<35 chars); include what it does and when to trigger."));
                        }
                        if d.len() > 600 {
                            issues.push(warn(&rel, "Description >600 chars may cause SkillBloat on every turn."));
                        }
                    }
                }
            }
        }

        // Check relative links resolve
        for cap in rel_link_re.captures_iter(&body) {
            let link = &cap[1];
            let target = s.path.join(link);
            if !target.exists() {
                issues.push(err(&rel, &format!("Broken relative link: {link}")));
            }
        }
    }

    let errors = issues.iter().filter(|i| i.level == "ERROR").count();
    let warnings = issues.iter().filter(|i| i.level == "WARN").count();
    ValidationReport {
        target: root.to_string_lossy().replace('\\', "/"),
        skills_checked: skills.len(),
        errors,
        warnings,
        issues,
    }
}

fn err(path: &str, msg: &str) -> ValidationIssue {
    ValidationIssue {
        level: "ERROR".to_string(),
        path: path.to_string(),
        message: msg.to_string(),
    }
}

fn warn(path: &str, msg: &str) -> ValidationIssue {
    ValidationIssue {
        level: "WARN".to_string(),
        path: path.to_string(),
        message: msg.to_string(),
    }
}

pub fn render_text(r: &ValidationReport) {
    println!(
        "agyskill validate  target={}  skills={}  errors={}  warnings={}",
        r.target, r.skills_checked, r.errors, r.warnings
    );
    if r.issues.is_empty() {
        println!("  PASS  all manifests, skills, and relative links valid");
        return;
    }
    for i in &r.issues {
        println!("  [{:<5}] {}  {}", i.level, i.path, i.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn flags_broken_relative_link_and_bad_name() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("agyskill_val_{nanos}"));
        let sk = d.join("skills").join("bad-dir");
        fs::create_dir_all(&sk).unwrap();
        fs::write(
            sk.join("SKILL.md"),
            "---\nname: Bad_Name\ndescription: Short\n---\nSee [helper](./scripts/missing.py)\n",
        )
        .unwrap();
        let r = validate_repo(&d);
        assert!(r.errors >= 2);
        let _ = fs::remove_dir_all(&d);
    }
}
