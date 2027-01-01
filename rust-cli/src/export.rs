use crate::audit::scan_target;
use crate::budget::analyze_budget;
use crate::common::discover_skills;
use std::fs;
use std::path::{Path, PathBuf};

/// Scaffolds a clean, schema-valid, low-bloat 80/20 SKILL.md bundle.
pub fn init_skill(name: &str, base_dir: &Path, with_script: bool) -> Result<PathBuf, String> {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--");
    if !valid {
        return Err(format!(
            "Invalid skill name '{name}'. Use lowercase alphanumeric hyphenated format (e.g. 'api-contract-check')."
        ));
    }
    let dir = base_dir.join(name);
    if dir.exists() {
        return Err(format!("Directory already exists: {}", dir.display()));
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let script_ref = if with_script {
        let sdir = dir.join("scripts");
        fs::create_dir_all(&sdir).map_err(|e| e.to_string())?;
        let spath = sdir.join("check.py");
        let py = format!(
            "#!/usr/bin/env python3\n\"\"\"Zero-dependency helper script for {name}.\"\"\"\nfrom __future__ import annotations\n\nimport argparse\nimport sys\n\n\ndef main() -> int:\n    parser = argparse.ArgumentParser(description=\"Run {name} check.\")\n    parser.add_argument(\"target\", nargs=\"?\", default=\".\")\n    args = parser.parse_args()\n    print(f\"{name}: inspected {{args.target}}\")\n    return 0\n\n\nif __name__ == \"__main__\":\n    sys.exit(main())\n"
        );
        fs::write(&spath, py).map_err(|e| e.to_string())?;
        "\n## Helper Script\n\n- [check.py](./scripts/check.py) — zero-dependency CLI helper.\n"
    } else {
        ""
    };

    let md = format!(
        "---\nname: {name}\ndescription: >-\n  Describe the exact task {name} performs and clear trigger conditions.\n  Use when the user asks for <domain workflow>. Do not use for <adjacent skill>.\n---\n\n# {name}\n\nKeep instructions crisp (<= 2,500 est. tokens) and move bulky tables into `references/`.\n\n## Workflow\n\n1. Inspect inputs and establish baseline evidence before changing files.\n2. Execute the minimal repeatable procedure.\n3. Verify results by running the relevant check and checking exit code `0`.\n{script_ref}\n## Validation\n\nReport exact command output, pass/fail counts, and any unverified boundary explicitly.\n"
    );
    fs::write(dir.join("SKILL.md"), md).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// Generates a deterministic self-hosted SVG trust or token-budget badge (zero external CDN).
pub fn generate_badge(target: &Path, kind: &str, exclude: &[String]) -> Result<String, String> {
    let (label, value, color) = match kind.to_ascii_lowercase().as_str() {
        "trust" | "audit" => {
            let r = scan_target(target, exclude);
            let col = match r.grade.as_str() {
                "A" => "#10B981",
                "B" => "#22C55E",
                "C" => "#F59E0B",
                _ => "#EF4444",
            };
            ("agyskill audit", format!("{}/100 ({})", r.trust_score, r.grade), col)
        }
        "budget" => {
            let b = analyze_budget(target, 128000);
            let col = if b.always_on_tokens <= 2000 { "#0EA5E9" } else { "#F59E0B" };
            (
                "SkillBloat saved",
                format!("{:.1}% ({} tok)", b.progressive_savings_pct, b.always_on_tokens),
                col,
            )
        }
        other => {
            return Err(format!("Unknown badge kind '{other}' (use 'audit' or 'budget')."));
        }
    };

    let lw = (label.len() * 7 + 20).max(96);
    let vw = (value.len() * 7 + 20).max(96);
    let total = lw + vw;
    Ok(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total}" height="22" role="img" aria-label="{label}: {value}"><rect width="{lw}" height="22" rx="3" fill="#0F172A"/><rect x="{lw}" width="{vw}" height="22" rx="3" fill="{color}"/><rect x="{lw}" width="4" height="22" fill="{color}"/><g fill="#F8FAFC" font-family="ui-monospace,SFMono-Regular,Consolas,monospace" font-size="11" font-weight="600" text-anchor="middle"><text x="{lx}" y="15">{label}</text><text x="{vx}" y="15">{value}</text></g></svg>"##,
        lx = lw / 2,
        vx = lw + vw / 2
    ))
}

/// Exports compact multi-agent rule bundles from discovered SKILL.md metadata.
pub fn export_bundle(path: &Path, target_agent: &str) -> Result<String, String> {
    let skills = discover_skills(path);
    if skills.is_empty() {
        return Err(format!("No SKILL.md skills found under {}", path.display()));
    }

    let mut md_rows = String::new();
    for s in &skills {
        md_rows.push_str(&format!("- **`{}`**: {}\n", s.name, s.description));
    }

    match target_agent.to_ascii_lowercase().as_str() {
        "cursor" => Ok(format!(
            "---\ndescription: Universal 80/20 skills index generated by agyskill\nalwaysApply: false\n---\n\n# antigravity-skillkit Rules (Cursor)\n\nActivate the relevant skill workflow from `skills/<name>/SKILL.md` only when matched:\n\n{md_rows}"
        )),
        "windsurf" => Ok(format!(
            "# antigravity-skillkit Rules (Windsurf)\n\nLoad `skills/<name>/SKILL.md` progressively when the prompt matches:\n\n{md_rows}"
        )),
        "codex" | "agents" => Ok(format!(
            "# AGENTS.md — Progressive Skill Index\n\nLoad only the matching skill file on demand to avoid context bloat:\n\n{md_rows}\nVerify outputs empirically before reporting completion.\n"
        )),
        "claude" => Ok(format!(
            "# CLAUDE.md — Progressive Skill Index\n\nMount `skills/<name>/SKILL.md` selectively; audit external skills before running.\n\n{md_rows}"
        )),
        "json" => {
            let items: Vec<_> = skills
                .iter()
                .map(|s| {
                    serde_json::json!({
                        "name": s.name,
                        "description": s.description,
                        "frontmatter_tokens": s.frontmatter_tokens,
                        "body_tokens": s.body_tokens,
                        "extra_tokens": s.extra_tokens,
                    })
                })
                .collect();
            serde_json::to_string_pretty(&items).map_err(|e| e.to_string())
        }
        other => Err(format!(
            "Unknown export target '{other}'. Use: cursor, windsurf, codex, agents, claude, json."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::validate_repo;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn init_skill_passes_validation_and_audit() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("agyskill_init_{nanos}"));
        let skills_dir = root.join("skills");
        fs::create_dir_all(&skills_dir).unwrap();
        let created = init_skill("api-contract-check", &skills_dir, true).unwrap();
        assert!(created.join("SKILL.md").is_file());
        assert!(created.join("scripts/check.py").is_file());
        let vr = validate_repo(&root);
        assert_eq!(vr.errors, 0);
        let ar = scan_target(&created, &[]);
        assert_eq!(ar.trust_score, 100);
        let badge = generate_badge(&created, "audit", &[]).unwrap();
        assert!(badge.contains("100/100 (A)"));
        let _ = fs::remove_dir_all(&root);
    }
}
