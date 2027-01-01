mod audit;
mod budget;
mod common;
mod export;
mod graph_doctor;
mod lockfile;
mod ml_router;
mod ops;
mod registry;
mod sanitize;
mod sha256;
mod validate;

use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(
    name = "agyskill",
    version,
    about = "Security scanner, Unicode sanitizer, SHA-256 lockfile verifier, upgrade diff gate, plugin bundler, SkillBloat auditor, ML router & multi-agent exporter."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan skills, scripts, package.json, and MCP configs for threats + Lethal Trifecta.
    Audit {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
        #[arg(long, default_value = "high")]
        fail_on: String,
        #[arg(long, default_value = "")]
        exclude: String,
        #[arg(long)]
        ignore_file: Option<PathBuf>,
    },
    /// Strip invisible/Trojan-Source bidi Unicode & mid-file BOMs (dry-run by default).
    Sanitize {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        apply: bool,
        #[arg(long, default_value = "")]
        exclude: String,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Generate a deterministic SHA-256 supply-chain lockfile for installed skills.
    Lock {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(short, long, default_value = "agyskill.lock.json")]
        out: PathBuf,
    },
    /// Verify installed skills match a pinned SHA-256 lockfile (exits 1 on drift/tampering).
    Verify {
        #[arg(default_value = "agyskill.lock.json")]
        lockfile: PathBuf,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Diff two versions of a skill or pack for supply-chain & token regressions (exits 1 on regression).
    Diff {
        old_path: PathBuf,
        new_path: PathBuf,
        #[arg(long, default_value = "")]
        exclude: String,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Package a standalone, validated Antigravity plugin folder for any 80/20 profile.
    Bundle {
        #[arg(long, default_value = "core")]
        profile: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        with_hook: bool,
    },
    /// Generate a skill topology & TF-IDF overlap graph (Mermaid, Graphviz DOT, or JSON).
    Graph {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 0.15)]
        threshold: f64,
        #[arg(long, default_value = "mermaid")]
        format: String,
    },
    /// Run a complete environment, toolchain, audit, lockfile & live guard_hook healthcheck.
    Doctor {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Generate a PR-ready Markdown security, token-budget & collision scorecard.
    Report {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "")]
        exclude: String,
        #[arg(long, default_value_t = 0.25)]
        threshold: f64,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Audit SkillBloat token budgets (always-on frontmatter vs progressive-disclosure body).
    Budget {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 128000)]
        context_limit: usize,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Detect overlapping / colliding skill trigger descriptions via TF-IDF cosine similarity.
    Collide {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 0.25)]
        threshold: f64,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Route a prompt to top-K skills with calibrated BM25 + TF-IDF + NB & OOD abstention.
    Route {
        prompt: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        eval: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        top: usize,
        #[arg(long, default_value_t = 0.28)]
        ood_threshold: f64,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Evaluate routing accuracy with strict LOO-CV, model ablation, and OOD rejection metrics.
    Eval {
        triggers: PathBuf,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value_t = 0.28)]
        ood_threshold: f64,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Validate Antigravity SKILL.md frontmatter, plugin.json, hooks.json, skills.json, and links.
    Validate {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Scaffold a clean, schema-valid, low-bloat SKILL.md package.
    Init {
        name: String,
        #[arg(long, default_value = "skills")]
        dir: PathBuf,
        #[arg(long)]
        with_script: bool,
    },
    /// Generate a self-hosted offline SVG badge (audit trust score or SkillBloat savings).
    Badge {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "audit")]
        kind: String,
        #[arg(long, default_value = "")]
        exclude: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Export compact progressive-disclosure rule bundle for Cursor, Windsurf, Codex, Claude, or JSON.
    Export {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Search the credited open-source AI agent skill ecosystem index (with SPDX license flags).
    Index {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        license: Option<String>,
        #[arg(long)]
        search: Option<String>,
        #[arg(long, default_value = "text")]
        format: String,
    },
}

fn split_excludes(exclude: &str, ignore_file: Option<&PathBuf>, base: &PathBuf) -> Vec<String> {
    let mut out: Vec<String> = exclude
        .split(',')
        .map(|s| s.trim().replace('\\', "/").trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(p) = ignore_file {
        out.extend(audit::load_ignore_file(p));
    } else {
        let default_ig = base.join(".agyskillignore");
        if default_ig.is_file() {
            out.extend(audit::load_ignore_file(&default_ig));
        }
    }
    out
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Audit {
            path,
            format,
            fail_on,
            exclude,
            ignore_file,
        } => {
            let excludes = split_excludes(&exclude, ignore_file.as_ref(), &path);
            let report = audit::scan_target(&path, &excludes);
            match format.to_ascii_lowercase().as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&report).unwrap()),
                "sarif" => println!("{}", audit::render_sarif(&report)),
                _ => audit::render_text(&report),
            }
            if audit::should_fail(&report, &fail_on) {
                process::exit(1);
            }
        }
        Commands::Sanitize {
            path,
            apply,
            exclude,
            format,
        } => {
            let excludes = split_excludes(&exclude, None, &path);
            let report = sanitize::sanitize_target(&path, apply, &excludes);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                sanitize::render_text(&report);
            }
        }
        Commands::Lock { path, out } => match lockfile::build_lockfile(&path) {
            Ok(lock) => {
                if let Err(e) = lockfile::write_lockfile(&lock, &out) {
                    eprintln!("error: {e}");
                    process::exit(2);
                }
                println!(
                    "agyskill lock  wrote={}  skills={}  files={}  root_digest={}",
                    out.display(),
                    lock.skill_count,
                    lock.total_files,
                    &lock.root_digest[..16]
                );
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(2);
            }
        },
        Commands::Verify {
            lockfile: lf,
            path,
            format,
        } => match lockfile::verify_against_lockfile(&lf, &path) {
            Ok(report) => {
                if format.eq_ignore_ascii_case("json") {
                    println!("{}", serde_json::to_string_pretty(&report).unwrap());
                } else {
                    lockfile::render_verify(&report);
                }
                if !report.ok {
                    process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(2);
            }
        },
        Commands::Diff {
            old_path,
            new_path,
            exclude,
            format,
        } => {
            let excludes = split_excludes(&exclude, None, &new_path);
            let report = ops::diff_skills(&old_path, &new_path, &excludes);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                ops::render_diff(&report);
            }
            if report.regressed {
                process::exit(1);
            }
        }
        Commands::Bundle {
            profile,
            path,
            out,
            name,
            with_hook,
        } => match ops::bundle_plugin(&path, &profile, &out, name.as_deref(), with_hook) {
            Ok((dir, sk, files)) => {
                println!(
                    "agyskill bundle  profile={profile}  skills={sk}  files={files}  out={}",
                    dir.display()
                );
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(2);
            }
        },
        Commands::Graph {
            path,
            threshold,
            format,
        } => {
            let g = graph_doctor::build_graph(&path, threshold);
            match format.to_ascii_lowercase().as_str() {
                "json" => println!("{}", serde_json::to_string_pretty(&g).unwrap()),
                "dot" => println!("{}", graph_doctor::render_graph_dot(&g)),
                _ => println!("{}", graph_doctor::render_graph_mermaid(&g)),
            }
        }
        Commands::Doctor { path, format } => {
            let report = graph_doctor::run_doctor(&path);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                graph_doctor::render_doctor(&report);
            }
            if !report.ok {
                process::exit(1);
            }
        }
        Commands::Report {
            path,
            exclude,
            threshold,
            out,
        } => {
            let excludes = split_excludes(&exclude, None, &path);
            let md = ops::markdown_report(&path, &excludes, threshold);
            match out {
                Some(o) => {
                    if let Err(e) = fs::write(&o, md) {
                        eprintln!("error: {e}");
                        process::exit(2);
                    }
                    println!("agyskill report  wrote={}", o.display());
                }
                None => println!("{md}"),
            }
        }
        Commands::Budget {
            path,
            context_limit,
            format,
        } => {
            let report = budget::analyze_budget(&path, context_limit);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                budget::render_text(&report);
            }
        }
        Commands::Collide {
            path,
            threshold,
            format,
        } => {
            let corpus = ml_router::load_skill_descriptions_only(&path);
            let router = ml_router::EnsembleRouter::fit(&corpus, &[]);
            let report = router.detect_collisions(threshold);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                ml_router::render_collisions(&report);
            }
        }
        Commands::Route {
            prompt,
            path,
            eval,
            top,
            ood_threshold,
            format,
        } => {
            let corpus = ml_router::load_skill_corpus(&path);
            let extra = match eval {
                Some(ep) => match ml_router::load_eval_cases(&ep) {
                    Ok(cases) => cases
                        .into_iter()
                        .filter(|c| c.expected != "ABSTAIN")
                        .map(|c| (c.expected, c.prompt))
                        .collect(),
                    Err(e) => {
                        eprintln!("error: {e}");
                        process::exit(2);
                    }
                },
                None => Vec::new(),
            };
            let router = ml_router::EnsembleRouter::fit(&corpus, &extra);
            let decision = router.route(&prompt, top, ood_threshold);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&decision).unwrap());
            } else if decision.abstained {
                println!(
                    "agyskill route  ABSTAIN (out-of-domain)  sig={:.3} < thr={:.2}  ({:.2} ms)",
                    decision.ood_signal, decision.ood_threshold, decision.latency_ms
                );
            } else {
                println!(
                    "agyskill route  prompt=\"{prompt}\"  sig={:.3}  ({:.2} ms)",
                    decision.ood_signal, decision.latency_ms
                );
                for (i, s) in decision.top.iter().enumerate() {
                    println!(
                        "  #{:<2} {:<22} conf={:>5.1}%  ens={:.3}  bm25={:.3}  cos={:.3}  nb={:.3}",
                        i + 1,
                        s.skill,
                        s.confidence * 100.0,
                        s.ensemble,
                        s.bm25,
                        s.tfidf_cosine,
                        s.naive_bayes
                    );
                }
            }
        }
        Commands::Eval {
            triggers,
            path,
            ood_threshold,
            format,
        } => {
            let corpus = ml_router::load_skill_corpus(&path);
            let cases = match ml_router::load_eval_cases(&triggers) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(2);
                }
            };
            let report = ml_router::evaluate_loo(&corpus, &cases, ood_threshold);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                ml_router::render_eval(&report);
            }
        }
        Commands::Validate { path, format } => {
            let report = validate::validate_repo(&path);
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                validate::render_text(&report);
            }
            if report.errors > 0 {
                process::exit(1);
            }
        }
        Commands::Init {
            name,
            dir,
            with_script,
        } => match export::init_skill(&name, &dir, with_script) {
            Ok(created) => {
                println!("agyskill init  created={}", created.display());
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(2);
            }
        },
        Commands::Badge {
            path,
            kind,
            exclude,
            out,
        } => {
            let excludes = split_excludes(&exclude, None, &path);
            match export::generate_badge(&path, &kind, &excludes) {
                Ok(svg) => match out {
                    Some(o) => {
                        if let Err(e) = fs::write(&o, svg) {
                            eprintln!("error: {e}");
                            process::exit(2);
                        }
                        println!("agyskill badge  wrote={}", o.display());
                    }
                    None => println!("{svg}"),
                },
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(2);
                }
            }
        }
        Commands::Export { path, target, out } => match export::export_bundle(&path, &target) {
            Ok(content) => match out {
                Some(o) => {
                    if let Some(parent) = o.parent() {
                        if !parent.as_os_str().is_empty() {
                            let _ = fs::create_dir_all(parent);
                        }
                    }
                    if let Err(e) = fs::write(&o, format!("{content}\n")) {
                        eprintln!("error: {e}");
                        process::exit(2);
                    }
                    println!("agyskill export  target={target}  wrote={}", o.display());
                }
                None => println!("{content}"),
            },
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(2);
            }
        },
        Commands::Index {
            category,
            license,
            search,
            format,
        } => {
            let entries = registry::filter_registry(
                category.as_deref(),
                license.as_deref(),
                search.as_deref(),
            );
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&entries).unwrap());
            } else {
                registry::render_text(&entries);
            }
        }
    }
}
