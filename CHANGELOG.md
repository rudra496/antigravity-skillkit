# Changelog

## v0.2.0 — 2027-01-01
### Added
- **Pure-Rust FIPS 180-4 SHA-256** (`sha256.rs`, verified against NIST test vectors, zero new crates).
- **Supply-chain lockfile & tamper detection**: `agyskill lock` / `agyskill verify` (`agyskill.lock.json`).
- **Hidden/Trojan-Source Unicode sanitizer**: `agyskill sanitize [--apply]` (dry-run by default; preserves leading UTF-8 BOM).
- **Multi-agent exporter & scaffolding**: `agyskill export --target cursor|windsurf|codex|agents|claude|json`, `agyskill init`, and offline SVG `agyskill badge`.
- **ML evaluation upgrade**: model ablation table (`BM25 only` vs `TF-IDF Cosine only` vs `Multinomial NB only` vs `Ensemble`), out-of-domain (`ABSTAIN`) rejection & latency reporting, and expanded **96-case hard benchmark** (`84` in-domain + `12` OOD).
- **Expanded security engine (`audit.rs`)**: `.agyskillignore` auto-loading, Trojan Source (`CVE-2021-42574`) bidi severity escalation, JS/TS sinks (`child_process.exec`, `new Function`, `rejectUnauthorized: false`, `innerHTML`), `package.json` install-hook check (`SC-001`), and MCP config risks (`MC-001/002`).
- **`sast_audit.py` v0.2.0**: 2-hop SQL taint tracking + `%` formatting, `TLS-001` (`verify=False`), `JWT-001/002`, `PATH-001`, and **SARIF 2.1.0** export.
- **`guard_hook.js` v0.2.0**: Windows LOLBin rules (`certutil -urlcache`, `bitsadmin`, `mshta`), `cmd` drive wipe, `scp`/`nc` exfil, whitespace normalization, and `--explain` interactive mode.
- **Release workflow**: `.github/workflows/release.yml` for Linux/macOS/Windows binaries + `SHA256SUMS.txt`.

## v0.1.0 — 2027-01-01
- Initial release: `agyskill` Rust CLI, 12 universal 80/20 skills, `sast_audit.py`, `ml_metrics.py`, `guard_hook.js`, `install.ps1`/`install.sh`, `COMPLIANCE.md`, `CREDITS.md`, interactive GitHub Pages sandbox, and Ubuntu/Windows CI.
