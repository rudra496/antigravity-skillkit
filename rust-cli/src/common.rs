use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct SkillInfo {
    pub name: String,
    pub dir_name: String,
    pub description: String,
    pub path: PathBuf,
    pub skill_md_path: PathBuf,
    pub frontmatter_raw: String,
    pub body: String,
    pub extra_files: Vec<PathBuf>,
    pub frontmatter_tokens: usize,
    pub body_tokens: usize,
    pub extra_tokens: usize,
    pub total_tokens: usize,
}

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "__pycache__",
    ".venv",
    "venv",
    "dist",
    "build",
];

const TEXT_EXTS: &[&str] = &[
    "md", "txt", "py", "js", "mjs", "cjs", "ts", "mts", "sh", "bash", "zsh", "ps1", "bat",
    "cmd", "json", "yaml", "yml", "toml", "rs", "go", "html", "css", "svg", "xml",
];

pub fn should_skip_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(|n| SKIP_DIRS.contains(&n))
        .unwrap_or(false)
}

pub fn is_text_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some(e) => TEXT_EXTS.contains(&e),
        None => matches!(
            path.file_name().and_then(|s| s.to_str()),
            Some("Dockerfile" | "Makefile" | "LICENSE" | "SKILL")
        ),
    }
}

pub fn collect_files(root: &Path, exclude_prefixes: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if root.is_file() {
        out.push(root.to_path_buf());
        return out;
    }
    collect_files_inner(root, root, exclude_prefixes, &mut out);
    out.sort();
    out
}

fn collect_files_inner(base: &Path, dir: &Path, exclude_prefixes: &[String], out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let rel = normalize_rel(base, &path);
        if exclude_prefixes
            .iter()
            .any(|p| !p.is_empty() && (rel == *p || rel.starts_with(&format!("{p}/"))))
        {
            continue;
        }
        if path.is_dir() {
            if !should_skip_dir(&path) {
                collect_files_inner(base, &path, exclude_prefixes, out);
            }
        } else if path.is_file() {
            out.push(path);
        }
    }
}

pub fn normalize_rel(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Heuristic BPE-style token estimator (~3.8-4.1 chars/token on mixed English + code).
pub fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let chars = text.chars().count();
    let words = text.split_whitespace().count();
    let by_chars = (chars as f64 / 4.0).ceil() as usize;
    let by_words = (words as f64 * 1.32).ceil() as usize;
    ((by_chars + by_words) as f64 / 2.0).ceil() as usize
}

/// Extracts YAML frontmatter (`--- ... ---`) and body without pulling in a heavy YAML crate.
pub fn split_frontmatter(content: &str) -> (Option<String>, String) {
    let normalized = content.replace("\r\n", "\n");
    let stripped = normalized.strip_prefix('\u{feff}').unwrap_or(&normalized);
    if !stripped.starts_with("---\n") {
        return (None, stripped.to_string());
    }
    let rest = &stripped[4..];
    if let Some(end_idx) = rest.find("\n---\n") {
        let fm = rest[..end_idx].to_string();
        let body = rest[end_idx + 5..].to_string();
        (Some(fm), body)
    } else if let Some(end_idx) = rest.find("\n---") {
        if end_idx + 4 == rest.len() {
            (Some(rest[..end_idx].to_string()), String::new())
        } else {
            (None, stripped.to_string())
        }
    } else {
        (None, stripped.to_string())
    }
}

/// Parses `name` and `description` from simple or folded/literal YAML frontmatter.
pub fn parse_frontmatter_fields(fm: &str) -> (Option<String>, Option<String>) {
    let lines: Vec<&str> = fm.lines().collect();
    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        if let Some((key, val)) = line.split_once(':') {
            if key.starts_with(' ') || key.starts_with('\t') {
                i += 1;
                continue;
            }
            let k = key.trim();
            let v = val.trim();
            let parsed_val = if matches!(v, ">" | ">-" | ">+" | "|" | "|-" | "|+") {
                let mut block = Vec::new();
                i += 1;
                while i < lines.len() {
                    let bl = lines[i];
                    if bl.starts_with(' ') || bl.starts_with('\t') {
                        block.push(bl.trim());
                        i += 1;
                    } else if bl.trim().is_empty() {
                        block.push("");
                        i += 1;
                    } else {
                        break;
                    }
                }
                let joiner = if v.starts_with('|') { "\n" } else { " " };
                let joined = block.join(joiner);
                joined.split_whitespace().collect::<Vec<_>>().join(" ")
            } else {
                i += 1;
                unquote_yaml(v)
            };
            if k == "name" && !parsed_val.is_empty() {
                name = Some(parsed_val);
            } else if k == "description" && !parsed_val.is_empty() {
                description = Some(parsed_val);
            }
        } else {
            i += 1;
        }
    }

    (name, description)
}

fn unquote_yaml(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].replace("\\\"", "\"").replace("''", "'")
    } else {
        t.to_string()
    }
}

pub fn discover_skills(path: &Path) -> Vec<SkillInfo> {
    let candidates = if path.join("skills").is_dir() {
        path.join("skills")
    } else {
        path.to_path_buf()
    };

    let mut skill_mds = Vec::new();
    if candidates.join("SKILL.md").is_file() {
        skill_mds.push(candidates.join("SKILL.md"));
    } else {
        for f in collect_files(&candidates, &[]) {
            if f.file_name().and_then(|s| s.to_str()) == Some("SKILL.md") {
                skill_mds.push(f);
            }
        }
    }

    let mut skills = Vec::new();
    for smd in skill_mds {
        let dir = match smd.parent() {
            Some(p) => p.to_path_buf(),
            None => continue,
        };
        let dir_name = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        let raw = match fs::read_to_string(&smd) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let (fm_opt, body) = split_frontmatter(&raw);
        let fm_raw = fm_opt.unwrap_or_default();
        let (name_opt, desc_opt) = parse_frontmatter_fields(&fm_raw);
        let name = name_opt.unwrap_or_else(|| dir_name.clone());
        let description = desc_opt.unwrap_or_default();

        let mut extra_files = Vec::new();
        let mut extra_tokens = 0usize;
        for f in collect_files(&dir, &[]) {
            if f == smd {
                continue;
            }
            if is_text_file(&f) {
                if let Ok(text) = fs::read_to_string(&f) {
                    extra_tokens += estimate_tokens(&text);
                }
            }
            extra_files.push(f);
        }

        let frontmatter_tokens = estimate_tokens(&format!("name: {name}\ndescription: {description}"));
        let body_tokens = estimate_tokens(&body);
        let total_tokens = frontmatter_tokens + body_tokens + extra_tokens;

        skills.push(SkillInfo {
            name,
            dir_name,
            description,
            path: dir,
            skill_md_path: smd,
            frontmatter_raw: fm_raw,
            body,
            extra_files,
            frontmatter_tokens,
            body_tokens,
            extra_tokens,
            total_tokens,
        });
    }

    skills.sort_by(|a, b| a.name.cmp(&b.name));
    skills
}

pub fn tokenize(text: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "a", "an", "and", "are", "as", "at", "be", "before", "by", "can", "do", "does",
        "for", "from", "get", "has", "have", "how", "i", "if", "in", "into", "is", "it",
        "its", "me", "my", "no", "not", "of", "on", "or", "our", "out", "should", "so",
        "some", "such", "than", "that", "the", "their", "them", "then", "there", "these",
        "they", "this", "to", "up", "use", "used", "using", "very", "want", "was", "we",
        "what", "when", "where", "which", "who", "will", "with", "would", "you", "your",
        "skill", "please", "help", "make", "need", "also", "any", "all",
    ];
    let mut tokens = Vec::new();
    let mut buf = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            buf.push(ch.to_ascii_lowercase());
        } else if !buf.is_empty() {
            let tok = light_stem(&buf);
            if tok.len() >= 2 && !STOP.contains(&buf.as_str()) && !STOP.contains(&tok.as_str()) {
                tokens.push(tok);
            }
            buf.clear();
        }
    }
    if !buf.is_empty() {
        let tok = light_stem(&buf);
        if tok.len() >= 2 && !STOP.contains(&buf.as_str()) && !STOP.contains(&tok.as_str()) {
            tokens.push(tok);
        }
    }
    tokens
}

/// Lightweight deterministic suffix stemmer (no heavy NLP crate needed).
fn light_stem(word: &str) -> String {
    if word.len() <= 3 {
        return word.to_string();
    }
    let suffixes = [
        "ization", "ational", "ication", "ations", "ation", "ments", "ment", "ness", "ings",
        "ing", "ies", "ion", "ed", "es", "s",
    ];
    for suf in suffixes {
        if let Some(stem) = word.strip_suffix(suf) {
            if stem.len() >= 3 {
                if suf == "ies" {
                    return format!("{stem}y");
                }
                let bytes = stem.as_bytes();
                if matches!(suf, "ing" | "ings" | "ed")
                    && bytes.len() >= 4
                    && bytes[bytes.len() - 1] == bytes[bytes.len() - 2]
                    && matches!(bytes[bytes.len() - 1], b'b' | b'd' | b'g' | b'm' | b'n' | b'p' | b'r' | b't')
                {
                    return stem[..stem.len() - 1].to_string();
                }
                return stem.to_string();
            }
        }
    }
    word.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_folded_multiline_parses() {
        let raw = "---\nname: ml-eval-lab\ndescription: >-\n  Evaluate ML models for leakage\n  and calibration.\n---\n# Body\nHello";
        let (fm, body) = split_frontmatter(raw);
        let (name, desc) = parse_frontmatter_fields(&fm.unwrap());
        assert_eq!(name.as_deref(), Some("ml-eval-lab"));
        assert_eq!(desc.as_deref(), Some("Evaluate ML models for leakage and calibration."));
        assert!(body.starts_with("# Body"));
    }

    #[test]
    fn token_estimation_non_zero_and_ordered() {
        assert_eq!(estimate_tokens(""), 0);
        assert!(estimate_tokens("hello world") < estimate_tokens("hello world ".repeat(20).trim()));
    }

    #[test]
    fn tokenizer_stems_and_removes_stopwords() {
        let toks = tokenize("Running the security scanners for debugging!");
        assert!(toks.contains(&"runn".to_string()) || toks.contains(&"run".to_string()));
        assert!(toks.contains(&"security".to_string()));
        assert!(toks.contains(&"scanner".to_string()));
        assert!(toks.contains(&"debugg".to_string()) || toks.contains(&"debug".to_string()));
        assert!(!toks.contains(&"the".to_string()));
        assert!(!toks.contains(&"for".to_string()));
    }
}
