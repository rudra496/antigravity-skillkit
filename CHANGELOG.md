# Changelog

## v0.3.0 — 2027-01-01
### Added
- **6 new universal 80/20 skills (18 total, 6 focused profiles ≤ 6 skills each):**
  - `pr-evidence-review` — adversarial PR diff review with caller blast-radius & merge evidence.
  - `frontend-polish` — UI/UX hierarchy, typography, WCAG 2.2 AA contrast, responsive states & motion hygiene.
  - `prose-de-slop` + stdlib [`slop_check.py`](skills/prose-de-slop/scripts/slop_check.py) — offline AI-cliché, burstiness & hidden-char linter.
  - `docker-ci-hardener` + stdlib [`ci_audit.py`](skills/docker-ci-hardener/scripts/ci_audit.py) — Dockerfile & GitHub Actions least-privilege/supply-chain auditor.
  - `db-schema-guard` — zero-downtime expand-and-contract SQL migrations & lock-timeout safety.
  - `research-cite-guard` — primary-source DOI/URL verification & claim-to-source ledger workflow.
- **3 new `agyskill` subcommands (16 total, still 0 extra crates):**
  - `agyskill bundle --profile <p> --out <dir> [--with-hook]` — builds standalone validated Antigravity plugin folders from canonical `skills/` (zero duplicate files in git).
  - `agyskill diff <old> <new>` — supply-chain upgrade diff gate tracking trust-score delta, new findings, SHA-256 modified files, and frontmatter token delta (exits `1` on regression).
  - `agyskill report [path] [-o scorecard.md]` — PR-ready Markdown security, token-budget & collision scorecard.
- **Ecosystem integrations for adoption & CI:**
  - Composite **GitHub Action** ([`action.yml`](action.yml)) with SARIF output, optional `validate` & `lockfile` verification, and `$GITHUB_STEP_SUMMARY`.
  - [`.pre-commit-hooks.yaml`](.pre-commit-hooks.yaml) template (`audit`, `sanitize`, `validate`).
  - [`plugins/README.md`](plugins/README.md) modular plugin packaging guide.
- **Expanded 144-case hard ML benchmark** (`126` in-domain across 18 skills + `18` OOD `ABSTAIN`), `docs/images/benchmark-chart.svg`, and interactive **Custom Profile / Plugin / Action Builder** in `docs/index.html`.

## v0.2.0 — 2027-01-01
- Pure-Rust FIPS 180-4 SHA-256 (`sha256.rs`), `lock`/`verify` lockfile, `sanitize`, `init`, `badge`, `export`, `.agyskillignore`, `release.yml`, `audit.rs` JS/MCP/postinstall rules, `sast_audit.py` v0.2.0 (2-hop SQLi, TLS, JWT, path traversal, SARIF 2.1.0), `guard_hook.js` v0.2.0 (LOLBins, exfil, `--explain`), calibrated ensemble + OOD abstention (`96`-case benchmark).

## v0.1.0 — 2027-01-01
- Initial release: `agyskill` Rust CLI, 12 universal 80/20 skills, `sast_audit.py`, `ml_metrics.py`, `guard_hook.js`, `install.ps1`/`install.sh`, `COMPLIANCE.md`, `CREDITS.md`, interactive GitHub Pages site, and Ubuntu/Windows CI.
