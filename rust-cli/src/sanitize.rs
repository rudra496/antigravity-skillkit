use crate::common::{collect_files, is_text_file, normalize_rel};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct SanitizedFile {
    pub file: String,
    pub removed_count: usize,
    pub applied: bool,
    pub kinds: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SanitizeReport {
    pub target: String,
    pub apply: bool,
    pub files_scanned: usize,
    pub files_changed: usize,
    pub total_chars_removed: usize,
    pub items: Vec<SanitizedFile>,
}

fn hidden_char_kind(ch: char, is_start_of_file: bool) -> Option<&'static str> {
    match ch {
        '\u{200B}' => Some("ZWSP"),
        '\u{200C}' => Some("ZWNJ"),
        '\u{200D}' => Some("ZWJ"),
        '\u{200E}' | '\u{200F}' => Some("LRM/RLM"),
        '\u{202A}'..='\u{202E}' => Some("BIDI_OVERRIDE"),
        '\u{2060}'..='\u{2064}' => Some("INVISIBLE_FMT"),
        '\u{2066}'..='\u{2069}' => Some("BIDI_ISOLATE"),
        '\u{FEFF}' if !is_start_of_file => Some("MID_FILE_BOM"),
        '\u{E0000}'..='\u{E007F}' => Some("UNICODE_TAG"),
        _ => None,
    }
}

pub fn sanitize_text(input: &str) -> (String, usize, Vec<String>) {
    let mut out = String::with_capacity(input.len());
    let mut removed = 0usize;
    let mut kinds = std::collections::BTreeSet::new();

    for (i, ch) in input.chars().enumerate() {
        if let Some(kind) = hidden_char_kind(ch, i == 0) {
            removed += 1;
            kinds.insert(kind.to_string());
        } else {
            out.push(ch);
        }
    }
    (out, removed, kinds.into_iter().collect())
}

pub fn sanitize_target(target: &Path, apply: bool, exclude: &[String]) -> SanitizeReport {
    let mut files_scanned = 0usize;
    let mut total_chars_removed = 0usize;
    let mut items = Vec::new();

    for path in collect_files(target, exclude) {
        if !is_text_file(&path) {
            continue;
        }
        let raw = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        files_scanned += 1;
        let (cleaned, removed, kinds) = sanitize_text(&raw);
        if removed > 0 {
            let mut wrote = false;
            if apply {
                if fs::write(&path, cleaned).is_ok() {
                    wrote = true;
                }
            }
            total_chars_removed += removed;
            items.push(SanitizedFile {
                file: normalize_rel(target, &path),
                removed_count: removed,
                applied: wrote,
                kinds,
            });
        }
    }

    SanitizeReport {
        target: target.to_string_lossy().replace('\\', "/"),
        apply,
        files_scanned,
        files_changed: items.len(),
        total_chars_removed,
        items,
    }
}

pub fn render_text(r: &SanitizeReport) {
    let mode = if r.apply { "APPLY" } else { "DRY-RUN" };
    println!(
        "agyskill sanitize [{mode}]  target={}  scanned={}  affected={}  removed={}",
        r.target, r.files_scanned, r.files_changed, r.total_chars_removed
    );
    if r.items.is_empty() {
        println!("  PASS  no hidden/bidi Unicode or mid-file BOM characters found");
        return;
    }
    for it in &r.items {
        let state = if it.applied { "CLEANED" } else { "WOULD_CLEAN" };
        println!(
            "  [{state}] {}  removed={}  kinds=[{}]",
            it.file,
            it.removed_count,
            it.kinds.join(", ")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_zwsp_bidi_tags_and_midfile_bom_but_keeps_leading_bom() {
        let dirty = "\u{FEFF}hello\u{200B} \u{202E}world\u{FEFF}\u{E0041}!";
        let (clean, removed, kinds) = sanitize_text(dirty);
        assert_eq!(clean, "\u{FEFF}hello world!");
        assert_eq!(removed, 4);
        assert!(kinds.contains(&"ZWSP".to_string()));
        assert!(kinds.contains(&"BIDI_OVERRIDE".to_string()));
        assert!(kinds.contains(&"MID_FILE_BOM".to_string()));
        assert!(kinds.contains(&"UNICODE_TAG".to_string()));
    }
}
