mod audit;
mod budget;
mod common;
mod ml_router;
mod registry;
mod validate;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(
    name = "agyskill",
    version,
    about = "Security scanner, SkillBloat token-budget auditor, ML trigger-collision router, and Antigravity plugin validator."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan skills, scripts, and plugins for prompt injection, hidden Unicode, droppers, secrets, and Lethal Trifecta.
    Audit {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
        #[arg(long, default_value = "high")]
        fail_on: String,
        #[arg(long, default_value = "")]
        exclude: String,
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
    /// Route a prompt to top-K skills using BM25 + TF-IDF cosine + Multinomial Naive Bayes.
    Route {
        prompt: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        eval: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        top: usize,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Evaluate routing accuracy with strict Leave-One-Out Cross-Validation (Top-1, Top-3, MRR, Macro-F1).
    Eval {
        triggers: PathBuf,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Validate Antigravity SKILL.md frontmatter, plugin.json, hooks.json, skills.json, and relative links.
    Validate {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, default_value = "text")]
        format: String,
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

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Audit {
            path,
            format,
            fail_on,
            exclude,
        } => {
            let excludes: Vec<String> = exclude
                .split(',')
                .map(|s| s.trim().replace('\\', "/").trim_end_matches('/').to_string())
                .filter(|s| !s.is_empty())
                .collect();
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
            format,
        } => {
            let corpus = ml_router::load_skill_corpus(&path);
            let extra = match eval {
                Some(ep) => match ml_router::load_eval_cases(&ep) {
                    Ok(cases) => cases.into_iter().map(|c| (c.expected, c.prompt)).collect(),
                    Err(e) => {
                        eprintln!("error: {e}");
                        process::exit(2);
                    }
                },
                None => Vec::new(),
            };
            let router = ml_router::EnsembleRouter::fit(&corpus, &extra);
            let scores: Vec<_> = router.score(&prompt).into_iter().take(top.max(1)).collect();
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&scores).unwrap());
            } else {
                println!("agyskill route  prompt=\"{prompt}\"");
                for (i, s) in scores.iter().enumerate() {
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
            let report = ml_router::evaluate_loo(&corpus, &cases);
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
