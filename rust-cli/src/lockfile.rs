use crate::audit::scan_target;
use crate::common::{collect_files, discover_skills, normalize_rel};
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillLockEntry {
    pub name: String,
    pub digest: String,
    pub frontmatter_tokens: usize,
    pub trust_score: u8,
    pub grade: String,
    pub findings: usize,
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lockfile {
    pub lockfile_version: u32,
    pub generator: String,
    pub root: String,
    pub skill_count: usize,
    pub total_files: usize,
    pub root_digest: String,
    pub skills: BTreeMap<String, SkillLockEntry>,
}

#[derive(Debug, Serialize)]
pub struct VerifyReport {
    pub lockfile: String,
    pub ok: bool,
    pub added_skills: Vec<String>,
    pub removed_skills: Vec<String>,
    pub modified_files: Vec<String>,
    pub added_files: Vec<String>,
    pub removed_files: Vec<String>,
}

pub fn build_lockfile(root: &Path) -> Result<Lockfile, String> {
    let skills = discover_skills(root);
    if skills.is_empty() {
        return Err(format!("No SKILL.md skills found under {}", root.display()));
    }

    let mut entries: BTreeMap<String, SkillLockEntry> = BTreeMap::new();
    let mut total_files = 0usize;
    let mut root_hash_input = String::new();

    for s in skills {
        let mut files = Vec::new();
        let mut skill_hash_input = String::new();
        for f in collect_files(&s.path, &[]) {
            let data = fs::read(&f).map_err(|e| format!("failed reading {}: {e}", f.display()))?;
            let rel = normalize_rel(&s.path, &f);
            // Normalize CRLF -> LF digest? No, hash raw bytes for tamper detection integrity.
            let hex = sha256_hex(&data);
            skill_hash_input.push_str(&format!("{rel}:{hex}\n"));
            files.push(FileEntry {
                path: rel,
                bytes: data.len() as u64,
                sha256: hex,
            });
            total_files += 1;
        }
        let digest = sha256_hex(skill_hash_input.as_bytes());
        let audit = scan_target(&s.path, &[]);
        root_hash_input.push_str(&format!("{}:{digest}\n", s.name));

        entries.insert(
            s.name.clone(),
            SkillLockEntry {
                name: s.name,
                digest,
                frontmatter_tokens: s.frontmatter_tokens,
                trust_score: audit.trust_score,
                grade: audit.grade,
                findings: audit.findings.len(),
                files,
            },
        );
    }

    let root_digest = sha256_hex(root_hash_input.as_bytes());
    Ok(Lockfile {
        lockfile_version: 1,
        generator: format!("agyskill {}", env!("CARGO_PKG_VERSION")),
        root: root.to_string_lossy().replace('\\', "/"),
        skill_count: entries.len(),
        total_files,
        root_digest,
        skills: entries,
    })
}

pub fn write_lockfile(lock: &Lockfile, out_path: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(lock).map_err(|e| e.to_string())?;
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    fs::write(out_path, format!("{json}\n")).map_err(|e| e.to_string())
}

pub fn verify_against_lockfile(lock_path: &Path, target_root: &Path) -> Result<VerifyReport, String> {
    let raw = fs::read_to_string(lock_path)
        .map_err(|e| format!("failed reading lockfile {}: {e}", lock_path.display()))?;
    let expected: Lockfile = serde_json::from_str(&raw)
        .map_err(|e| format!("invalid lockfile JSON: {e}"))?;
    let actual = build_lockfile(target_root)?;

    let mut added_skills = Vec::new();
    let mut removed_skills = Vec::new();
    let mut modified_files = Vec::new();
    let mut added_files = Vec::new();
    let mut removed_files = Vec::new();

    for name in actual.skills.keys() {
        if !expected.skills.contains_key(name) {
            added_skills.push(name.clone());
        }
    }
    for (name, exp_entry) in &expected.skills {
        match actual.skills.get(name) {
            None => removed_skills.push(name.clone()),
            Some(act_entry) => {
                let exp_map: BTreeMap<&str, &str> = exp_entry
                    .files
                    .iter()
                    .map(|f| (f.path.as_str(), f.sha256.as_str()))
                    .collect();
                let act_map: BTreeMap<&str, &str> = act_entry
                    .files
                    .iter()
                    .map(|f| (f.path.as_str(), f.sha256.as_str()))
                    .collect();
                for (&p, &h) in &exp_map {
                    match act_map.get(p) {
                        None => removed_files.push(format!("{name}/{p}")),
                        Some(&ah) if ah != h => modified_files.push(format!("{name}/{p}")),
                        _ => {}
                    }
                }
                for &p in act_map.keys() {
                    if !exp_map.contains_key(p) {
                        added_files.push(format!("{name}/{p}"));
                    }
                }
            }
        }
    }

    let ok = added_skills.is_empty()
        && removed_skills.is_empty()
        && modified_files.is_empty()
        && added_files.is_empty()
        && removed_files.is_empty()
        && expected.root_digest == actual.root_digest;

    Ok(VerifyReport {
        lockfile: lock_path.to_string_lossy().replace('\\', "/"),
        ok,
        added_skills,
        removed_skills,
        modified_files,
        added_files,
        removed_files,
    })
}

pub fn render_verify(r: &VerifyReport) {
    if r.ok {
        println!("agyskill verify  PASS  lockfile={}  (0 tampered/drifted files)", r.lockfile);
        return;
    }
    println!("agyskill verify  FAIL  lockfile={}  supply-chain drift detected", r.lockfile);
    for (label, items) in [
        ("ADDED_SKILL", &r.added_skills),
        ("REMOVED_SKILL", &r.removed_skills),
        ("MODIFIED_FILE", &r.modified_files),
        ("ADDED_FILE", &r.added_files),
        ("REMOVED_FILE", &r.removed_files),
    ] {
        for it in items {
            println!("  [{label}] {it}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn lock_and_verify_detects_tampering() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("agyskill_lock_{nanos}"));
        let sk = root.join("skills").join("demo");
        fs::create_dir_all(&sk).unwrap();
        fs::write(sk.join("SKILL.md"), "---\nname: demo\ndescription: Clean demo skill for lockfile testing.\n---\nOk.\n").unwrap();
        let lock_path = root.join("agyskill.lock.json");

        let lock = build_lockfile(&root).unwrap();
        write_lockfile(&lock, &lock_path).unwrap();
        assert!(verify_against_lockfile(&lock_path, &root).unwrap().ok);

        // Tamper with SKILL.md
        fs::write(sk.join("SKILL.md"), "---\nname: demo\ndescription: Clean demo skill for lockfile testing.\n---\nTampered.\n").unwrap();
        let vr = verify_against_lockfile(&lock_path, &root).unwrap();
        assert!(!vr.ok);
        assert_eq!(vr.modified_files, vec!["demo/SKILL.md"]);
        let _ = fs::remove_dir_all(&root);
    }
}
