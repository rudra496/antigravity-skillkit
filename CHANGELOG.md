# Changelog

## v0.4.1 — 2027-01-01
### Fixed & Maintained
- Shortened `action.yml` `description` to `108` characters to pass GitHub Actions Marketplace's `< 125`-character validator (`README.md` example updated to `@v0.4.1`).
- Upgraded SHA-pinned workflow actions to Node 24 releases via Dependabot (`#4`–`#8`): `actions/checkout@v7.0.1`, `actions/setup-node@v7.2.0`, `actions/upload-artifact@v7.0.2`, `actions/download-artifact@v8.0.2`, and `softprops/action-gh-release@v3.1.1`.
- Added `CITATION.cff` (ORCID + MIT metadata) and refreshed `docs/PLUGINS.md`, `docs/LAUNCH_PLAYBOOK.md`, and `docs/DRAFT_POSTS.md` with verified Awesome-List targets.

## v0.4.0 — 2027-01-01
### Added
- **2 new `agyskill` commands (`18` total, `0` new crates):**
  - `agyskill graph [path] [--threshold 0.15] [--format mermaid|dot|json]` — skill topology & TF-IDF cosine overlap graph exporter.
  - `agyskill doctor [path] [--format text|json]` — end-to-end healthcheck verifying `node`/`python`/`git`/`cargo`, `validate`, `audit`, `sanitize`, `agyskill.lock.json`, and live `guard_hook.js` BOM deny-probe.
- **Official Antigravity Marketplace readiness:** `plugin.json` renamed `skillkit` (`displayName: "SkillKit"`, `$schema`, `version`, `description`, `suggestedPrompts`, bundled square `assets/logo.svg`) to comply with official Marketplace branding guidelines; verified via `agy plugin validate --strict .`.
- **SHA-pinned CI & Release workflows:** Pinned every third-party & core GitHub Action in `ci.yml` and `release.yml` to exact 40-char commit SHAs (`ci_audit.py .` → `0` findings).
- **3D Visuals & Interactive Explorer:** Animated 3D isometric SVGs (`hero-3d.svg`, `pipeline-3d.svg`, `benchmark-3d.svg`), ready-to-upload `social-card.png` (`1280×640`), and an interactive **zero-CDN 3D Skill Constellation** `<canvas>` on GitHub Pages.
- **Deep Docs & Community Kit:** `docs/SKILLS.md`, `docs/PLUGINS.md`, `docs/DRAFT_POSTS.md`, `SUPPORT.md`, `ROADMAP.md`, `.github/dependabot.yml`, and `.github/ISSUE_TEMPLATE/config.yml`.

## v0.3.0 — 2027-01-01
- 6 new skills (`18` total), `bundle`/`diff`/`report`, composite `action.yml`, `.pre-commit-hooks.yaml`, `plugins/README.md`, `144`-case hard benchmark, prebuilt 3-OS release assets.

## v0.2.0 — 2027-01-01
- Pure-Rust FIPS 180-4 SHA-256, `lock`/`verify`, `sanitize`, `init`, `badge`, `export`, `.agyskillignore`, `release.yml`, JS/MCP/postinstall audit rules, `sast_audit.py` v0.2.0, `guard_hook.js` v0.2.0, ML ablation & OOD abstention.

## v0.1.0 — 2027-01-01
- Initial release: `agyskill` Rust CLI, 12 skills, `sast_audit.py`, `ml_metrics.py`, `guard_hook.js`, Windows/POSIX installers, CI.
