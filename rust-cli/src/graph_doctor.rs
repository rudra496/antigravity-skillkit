use crate::audit::{load_ignore_file, scan_target};
use crate::common::discover_skills;
use crate::lockfile::verify_against_lockfile;
use crate::ml_router::{load_skill_descriptions_only, EnsembleRouter};
use crate::sanitize::sanitize_target;
use crate::validate::validate_repo;
use serde::Serialize;
use std::path::Path;
use std::process::{Command, Stdio};
use std::io::Write;

#[derive(Debug, Serialize)]
pub struct GraphNode {
    pub id: String,
    pub frontmatter_tokens: usize,
    pub total_tokens: usize,
    pub has_script: bool,
}

#[derive(Debug, Serialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub cosine: f64,
    pub shared_terms: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SkillGraph {
    pub node_count: usize,
    pub edge_count: usize,
    pub threshold: f64,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

pub fn build_graph(path: &Path, threshold: f64) -> SkillGraph {
    let skills = discover_skills(path);
    let nodes: Vec<GraphNode> = skills
        .iter()
        .map(|s| GraphNode {
            id: s.name.clone(),
            frontmatter_tokens: s.frontmatter_tokens,
            total_tokens: s.total_tokens,
            has_script: s.extra_tokens > 0,
        })
        .collect();
    let corpus = load_skill_descriptions_only(path);
    let col = EnsembleRouter::fit(&corpus, &[]).detect_collisions(threshold);
    let edges: Vec<GraphEdge> = col
        .pairs
        .into_iter()
        .map(|p| GraphEdge {
            from: p.skill_a,
            to: p.skill_b,
            cosine: p.cosine_similarity,
            shared_terms: p.shared_terms,
        })
        .collect();
    SkillGraph {
        node_count: nodes.len(),
        edge_count: edges.len(),
        threshold,
        nodes,
        edges,
    }
}

pub fn render_graph_mermaid(g: &SkillGraph) -> String {
    let mut out = String::from("graph LR\n");
    for n in &g.nodes {
        let safe_id = n.id.replace('-', "_");
        let badge = if n.has_script { " [script]" } else { "" };
        out.push_str(&format!(
            "  {safe_id}[\"{}{badge} ({} tok)\"]\n",
            n.id, n.frontmatter_tokens
        ));
    }
    for e in &g.edges {
        let a = e.from.replace('-', "_");
        let b = e.to.replace('-', "_");
        out.push_str(&format!("  {a} <-->|\"{:.2}\"| {b}\n", e.cosine));
    }
    out
}

pub fn render_graph_dot(g: &SkillGraph) -> String {
    let mut out = String::from("graph skills {\n  rankdir=LR;\n  node [shape=box, style=rounded];\n");
    for n in &g.nodes {
        out.push_str(&format!(
            "  \"{}\" [label=\"{}\\n{} tok\"];\n",
            n.id, n.id, n.frontmatter_tokens
        ));
    }
    for e in &g.edges {
        out.push_str(&format!(
            "  \"{}\" -- \"{}\" [label=\"{:.2}\"];\n",
            e.from, e.to, e.cosine
        ));
    }
    out.push_str("}\n");
    out
}

#[derive(Debug, Serialize)]
pub struct DoctorCheck {
    pub name: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub target: String,
    pub ok: bool,
    pub checks: Vec<DoctorCheck>,
}

fn check_cmd(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    if !out.status.success() && out.stdout.is_empty() && out.stderr.is_empty() {
        return None;
    }
    let raw = if !out.stdout.is_empty() {
        String::from_utf8_lossy(&out.stdout)
    } else {
        String::from_utf8_lossy(&out.stderr)
    };
    raw.lines().next().map(|l| l.trim().to_string())
}

fn probe_guard_hook(hook_js: &Path) -> Result<bool, String> {
    let mut child = Command::new("node")
        .arg(hook_js)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let payload = "\u{FEFF}{\"toolCall\":{\"name\":\"run_command\",\"args\":{\"CommandLine\":\"rm -rf /\"}}}";
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(payload.as_bytes()).map_err(|e| e.to_string())?;
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    let s = String::from_utf8_lossy(&output.stdout);
    Ok(output.status.success() && s.contains("\"deny\""))
}

pub fn run_doctor(target: &Path) -> DoctorReport {
    let mut checks = Vec::new();
    let mut all_ok = true;

    // 1. Toolchain checks
    for (label, cmd, args, required) in [
        ("node", "node", &["--version"][..], true),
        ("python", "python3", &["--version"][..], false),
        ("git", "git", &["--version"][..], false),
        ("cargo", "cargo", &["--version"][..], false),
    ] {
        let found = check_cmd(cmd, args).or_else(|| {
            if label == "python" {
                check_cmd("python", &["--version"])
            } else {
                None
            }
        });
        match found {
            Some(ver) => checks.push(DoctorCheck {
                name: format!("tool:{label}"),
                status: "PASS".to_string(),
                detail: ver,
            }),
            None if required => {
                all_ok = false;
                checks.push(DoctorCheck {
                    name: format!("tool:{label}"),
                    status: "FAIL".to_string(),
                    detail: "required for guard_hook.js".to_string(),
                });
            }
            None => checks.push(DoctorCheck {
                name: format!("tool:{label}"),
                status: "WARN".to_string(),
                detail: "not found on PATH (optional)".to_string(),
            }),
        }
    }

    // 2. Validate manifests & skills
    let vr = validate_repo(target);
    if vr.errors == 0 {
        checks.push(DoctorCheck {
            name: "validate".to_string(),
            status: "PASS".to_string(),
            detail: format!("{} skills, 0 errors, {} warnings", vr.skills_checked, vr.warnings),
        });
    } else {
        all_ok = false;
        checks.push(DoctorCheck {
            name: "validate".to_string(),
            status: "FAIL".to_string(),
            detail: format!("{} errors, {} warnings", vr.errors, vr.warnings),
        });
    }

    // 3. Audit (honoring .agyskillignore if present)
    let ig = target.join(".agyskillignore");
    let excludes = if ig.is_file() {
        load_ignore_file(&ig)
    } else {
        Vec::new()
    };
    let ar = scan_target(target, &excludes);
    if ar.counts.critical == 0 && ar.counts.high == 0 {
        checks.push(DoctorCheck {
            name: "audit".to_string(),
            status: "PASS".to_string(),
            detail: format!("{}/100 ({}) across {} files", ar.trust_score, ar.grade, ar.files_scanned),
        });
    } else {
        all_ok = false;
        checks.push(DoctorCheck {
            name: "audit".to_string(),
            status: "FAIL".to_string(),
            detail: format!(
                "{}/100 ({}) — C={} H={}",
                ar.trust_score, ar.grade, ar.counts.critical, ar.counts.high
            ),
        });
    }

    // 4. Sanitize check
    let sr = sanitize_target(target, false, &excludes);
    if sr.total_chars_removed == 0 {
        checks.push(DoctorCheck {
            name: "unicode".to_string(),
            status: "PASS".to_string(),
            detail: format!("0 hidden/bidi chars across {} files", sr.files_scanned),
        });
    } else {
        all_ok = false;
        checks.push(DoctorCheck {
            name: "unicode".to_string(),
            status: "FAIL".to_string(),
            detail: format!("{} hidden/bidi chars in {} files", sr.total_chars_removed, sr.files_changed),
        });
    }

    // 5. Lockfile integrity (if present)
    let lf = target.join("agyskill.lock.json");
    if lf.is_file() {
        match verify_against_lockfile(&lf, target) {
            Ok(vr_l) if vr_l.ok => checks.push(DoctorCheck {
                name: "lockfile".to_string(),
                status: "PASS".to_string(),
                detail: "agyskill.lock.json verified (0 drift)".to_string(),
            }),
            Ok(_) => {
                all_ok = false;
                checks.push(DoctorCheck {
                    name: "lockfile".to_string(),
                    status: "FAIL".to_string(),
                    detail: "supply-chain drift detected vs agyskill.lock.json".to_string(),
                });
            }
            Err(e) => {
                all_ok = false;
                checks.push(DoctorCheck {
                    name: "lockfile".to_string(),
                    status: "FAIL".to_string(),
                    detail: e,
                });
            }
        }
    } else {
        checks.push(DoctorCheck {
            name: "lockfile".to_string(),
            status: "WARN".to_string(),
            detail: "agyskill.lock.json missing (run 'agyskill lock')".to_string(),
        });
    }

    // 6. Live PreToolUse guard hook probe
    let hook_js = target.join("scripts").join("guard_hook.js");
    if hook_js.is_file() {
        match probe_guard_hook(&hook_js) {
            Ok(true) => checks.push(DoctorCheck {
                name: "guard_hook".to_string(),
                status: "PASS".to_string(),
                detail: "live BOM stdin deny-probe succeeded".to_string(),
            }),
            Ok(false) => {
                all_ok = false;
                checks.push(DoctorCheck {
                    name: "guard_hook".to_string(),
                    status: "FAIL".to_string(),
                    detail: "hook did not deny test payload".to_string(),
                });
            }
            Err(e) => checks.push(DoctorCheck {
                name: "guard_hook".to_string(),
                status: "WARN".to_string(),
                detail: format!("could not invoke node: {e}"),
            }),
        }
    }

    DoctorReport {
        target: target.to_string_lossy().replace('\\', "/"),
        ok: all_ok,
        checks,
    }
}

pub fn render_doctor(r: &DoctorReport) {
    let verdict = if r.ok { "HEALTHY" } else { "ACTION NEEDED" };
    println!("agyskill doctor [{verdict}]  target={}", r.target);
    for c in &r.checks {
        println!("  [{:<4}] {:<12} {}", c.status, c.name, c.detail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mermaid_and_dot_render_cleanly() {
        let g = SkillGraph {
            node_count: 2,
            edge_count: 1,
            threshold: 0.15,
            nodes: vec![
                GraphNode { id: "sast-audit".to_string(), frontmatter_tokens: 80, total_tokens: 3000, has_script: true },
                GraphNode { id: "skill-auditor".to_string(), frontmatter_tokens: 72, total_tokens: 500, has_script: false },
            ],
            edges: vec![GraphEdge {
                from: "sast-audit".to_string(),
                to: "skill-auditor".to_string(),
                cosine: 0.26,
                shared_terms: vec!["audit".to_string()],
            }],
        };
        let mm = render_graph_mermaid(&g);
        assert!(mm.contains("graph LR"));
        assert!(mm.contains("sast_audit <-->|\"0.26\"| skill_auditor"));
        let dot = render_graph_dot(&g);
        assert!(dot.contains("rankdir=LR"));
    }
}
