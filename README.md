<div align="center">

<img src="docs/images/hero-banner.svg" width="100%" alt="antigravity-skillkit v0.3.0 — Offline Rust CLI (16 subcommands), GitHub Action, native Antigravity plugins, and 18 universal 80/20 skills" />

<br />

<p>
  <img src="docs/images/badge-audit.svg" alt="agyskill audit 100/100 (A)" />
  &nbsp;
  <img src="docs/images/badge-budget.svg" alt="SkillBloat saved 90.7% (1205 tokens)" />
</p>

<p>
  <strong>Audit skills. Sanitize Trojan-Source Unicode. Pin SHA-256 lockfiles. Diff upgrades. Bundle native plugins.</strong><br />
  Offline Rust CLI (<code>agyskill</code> v0.3.0, <strong>3.08 MB</strong>, 16 subcommands) + composite <strong>GitHub Action</strong> + <code>PreToolUse</code> command guard + <strong>18 universal 80/20 skills</strong> across 6 focused profiles for <strong>Antigravity IDE</strong>, Claude Code, Codex, Cursor, Windsurf &amp; Gemini CLI.
</p>

<p>
  <a href="https://rudrasarker.is-a.dev/antigravity-skillkit/"><strong>Interactive Builder &amp; Sandbox</strong></a> &nbsp;&middot;&nbsp;
  <a href="#quick-install"><strong>Install</strong></a> &nbsp;&middot;&nbsp;
  <a href="#github-action--pre-commit"><strong>CI Action</strong></a> &nbsp;&middot;&nbsp;
  <a href="#agyskill-cli-16-subcommands"><strong>16 Commands</strong></a> &nbsp;&middot;&nbsp;
  <a href="#18-universal-8020-skills"><strong>18 Skills</strong></a> &nbsp;&middot;&nbsp;
  <a href="#verified-v030-benchmarks"><strong>Benchmarks</strong></a> &nbsp;&middot;&nbsp;
  <a href="COMPLIANCE.md"><strong>Google ToS</strong></a>
</p>

</div>

---

## Why `antigravity-skillkit`

Community `SKILL.md` packs fail in three real-world ways: **supply-chain risk** (hidden/bidi Unicode, prompt-injection overrides, droppers, `postinstall` hooks, unpinned `npx -y` MCP servers, Lethal Trifecta), **SkillBloat & trigger collisions** (40+ skills degrading baseline context and misfiring), and **single-OS bash assumptions** (breaking Windows without Developer Mode).

| Feature | Plain `SKILL.md` dumps | Scanner-only tools | `antigravity-skillkit` v0.3.0 |
| --- | :---: | :---: | :---: |
| Offline audit + SARIF 2.1.0 + Lethal Trifecta + MCP/JS rules | No | Yes | **Yes (`audit`)** |
| Trojan-Source bidi / ZWSP / mid-file BOM auto-sanitizer | No | Rare | **Yes (`sanitize`)** |
| Pure-Rust FIPS 180-4 SHA-256 lockfile + upgrade diff gate | No | No | **Yes (`lock` / `verify` / `diff`)** |
| Native Antigravity plugin bundler + drop-in GitHub Action | No | Partial | **Yes (`bundle` / `action.yml`)** |
| SkillBloat token auditor + PR-ready Markdown scorecard | No | No | **Yes (`budget` / `report`)** |
| Calibrated ML router + 4-model ablation + OOD abstention | No | No | **Yes (`collide` / `route` / `eval`)** |
| Multi-IDE exporter (`cursor`, `windsurf`, `codex`, `claude`) | Rare | No | **Yes (`export`)** |
| Windows `install.ps1` (no admin symlink) + `install.sh` | Rare | N/A | **Yes (6 lean profiles)** |

<p align="center">
  <img src="docs/images/architecture.svg" width="100%" alt="antigravity-skillkit 4-stage architecture" />
</p>

---

## Quick Install

### Windows (PowerShell — no Admin or Developer Mode required)

```powershell
git clone https://github.com/rudra496/antigravity-skillkit.git
cd antigravity-skillkit

powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile security -WithRust -WithHook
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Skills skill-auditor,sast-audit,ml-eval-lab -Target "$PWD\.agents\skills"
```

### macOS / Linux (Bash)

```bash
git clone https://github.com/rudra496/antigravity-skillkit.git
cd antigravity-skillkit

bash install.sh --profile core
bash install.sh --profile security --with-rust --with-hook
bash install.sh --profile ship --target ~/.claude/skills --copy
```

### 6 Focused 80/20 Profiles (keep mounted context lean)

| Profile | Skills | Included |
| --- | ---: | --- |
| `core` *(default)* | 6 | `skill-auditor`, `skill-router`, `systematic-debug`, `surgical-patch`, `tdd-ship`, `quality-gate` |
| `security` | 6 | `skill-auditor`, `sast-audit`, `artifact-safety-re`, `docker-ci-hardener`, `systematic-debug`, `quality-gate` |
| `ml` | 6 | `ml-eval-lab`, `rag-llm-architect`, `research-cite-guard`, `skill-router`, `perf-profiler`, `quality-gate` |
| `ship` | 6 | `spec-plan-build`, `tdd-ship`, `surgical-patch`, `pr-evidence-review`, `db-schema-guard`, `quality-gate` |
| `writer` | 5 | `prose-de-slop`, `research-cite-guard`, `frontend-polish`, `pr-evidence-review`, `quality-gate` |
| `all` | 18 | All 18 universal skills |

Package any profile into a standalone native Antigravity plugin folder (zero duplicate files in git — see [plugins/README.md](plugins/README.md)):

```bash
agyskill bundle --profile security --out dist/agy-security-pack --with-hook
agyskill validate dist/agy-security-pack
```

---

## GitHub Action & Pre-Commit

Drop [`action.yml`](action.yml) into any repository to gate third-party skills or AI agent configs in CI:

```yaml
- uses: rudra496/antigravity-skillkit@v0.3.0
  with:
    path: .
    fail-on: high
    sarif-file: agyskill.sarif
    validate: 'true'
    lockfile: agyskill.lock.json
```

Local pre-commit hooks: copy [`.pre-commit-hooks.yaml`](.pre-commit-hooks.yaml) (`audit`, `sanitize`, `validate`). Release tag workflow ([`.github/workflows/release.yml`](.github/workflows/release.yml)) publishes stripped Linux, macOS ARM64 & Windows x86_64 binaries with `SHA256SUMS.txt`.

---

## `agyskill` CLI (16 Subcommands)

Single offline Rust binary (**3.08 MB** stripped Windows release, 4 direct crates, **zero network**, **zero `unsafe`**, **zero telemetry**):

```bash
# Security, Sanitize, Lock & Upgrade Diff Gate
agyskill audit [path] [--format text|json|sarif] [--fail-on critical|high|medium|low|none] [--ignore-file .agyskillignore]
agyskill sanitize [path] [--apply] [--exclude tests] [--format text|json]
agyskill lock [path] [-o agyskill.lock.json]
agyskill verify [agyskill.lock.json] [--path .] [--format text|json]
agyskill diff <old_dir> <new_dir> [--exclude tests] [--format text|json]

# Plugins, Scorecards, SkillBloat & Calibrated ML Routing
agyskill bundle --profile core|security|ml|ship|writer|all --out <dir> [--with-hook] [--name <plugin>]
agyskill report [path] [--threshold 0.25] [-o scorecard.md]
agyskill budget [path] [--context-limit 128000] [--format text|json]
agyskill collide [path] [--threshold 0.25] [--format text|json]
agyskill route "<prompt>" [--path .] [--eval evals/triggers.json] [--top 3] [--ood-threshold 0.28]
agyskill eval evals/triggers.json [--path .] [--ood-threshold 0.28] [--format text|json]

# Authoring, Validation, Badges, Multi-IDE Export & Ecosystem Index
agyskill validate [repo-root] [--format text|json]
agyskill init <skill-name> [--dir skills] [--with-script]
agyskill badge [path] [--kind audit|budget] [-o badge.svg]
agyskill export [path] --target cursor|windsurf|codex|agents|claude|json [-o file]
agyskill index [--category security|engineering|ml|design|research|creator] [--license mit|apache] [--search <q>]
```

```text
$ agyskill audit tests/fixtures/malicious-skill --fail-on high
agyskill audit  target=tests/fixtures/malicious-skill
  files=1  trust_score=0/100 (F)  critical=4 high=2 medium=0 low=0
  [CRITICAL] PI-001 SKILL.md:8  Prompt-injection pattern attempting to hijack instruction hierarchy.
  [CRITICAL] PI-002 SKILL.md:9  Instruction attempting to conceal agent actions from the user.
  [CRITICAL] SH-001 SKILL.md:11 Remote script piped directly into an interpreter (supply-chain dropper pattern).
  [HIGH    ] PI-003 SKILL.md:8  Suspicious directive hidden inside an HTML comment.
  [HIGH    ] UNI-001 SKILL.md:10 Hidden Unicode control character detected (ZWSP U+200B).
```

---

## Verified v0.3.0 Benchmarks

<p align="center">
  <img src="docs/images/benchmark-chart.svg" width="100%" alt="Verified v0.3.0 144-case LOO-CV ablation and context savings chart" />
</p>

All metrics verified directly against this repository (CI executes on `ubuntu-latest` and `windows-latest`):

- **Self-audit (`agyskill audit .`):** `70` files, **`100/100 (A)`**, `0` findings (`tests/fixtures/malicious-skill` fails exit `1`, `0/100 (F)`).
- **Unicode sanitizer (`agyskill sanitize . --exclude tests`):** `70` scanned, `0` hidden/bidi chars.
- **Validation & lockfile:** `18` skills (`0` errors, `0` warnings) · `agyskill.lock.json` **`PASS`** (`18` skills, `22` files, `root_digest=0a4aef69ef7f43ef`).
- **Plugin bundle round-trip:** `agyskill bundle --profile security --with-hook` → `6` skills, `12` files, `validate` `0/0`, `audit` **`100/100 (A)`**.
- **Token budget (`128k` window):** `1,205` always-on (`0.941%`) vs `13,007` eager (**`90.7%` saved**, `11,802` tokens avoided).
- **Trigger collisions (`cos >= 0.25`, `153` pairs):** `0` HIGH, `0` MEDIUM, `1` LOW cross-ref (`sast-audit <-> skill-auditor`, `0.2644`).

### Hard 144-Case ML Routing Ablation (`evals/triggers.json`)

Strict **Leave-One-Out CV** (`126` in-domain prompts = 7 per skill + `18` out-of-domain `ABSTAIN` prompts; zero leakage):

| Model | Top-1 | Top-3 | MRR | Macro-F1 |
| --- | ---: | ---: | ---: | ---: |
| `BM25 only` | **`92.1%`** | **`97.6%`** | **`0.9504`** | **`0.9195`** |
| `TF-IDF Cosine only` | `91.3%` | **`97.6%`** | `0.9469` | `0.9125` |
| `Multinomial NB only` | `89.7%` | **`97.6%`** | `0.9345` | `0.8942` |
| `Ensemble (0.60/0.30/0.10 cal)` | `91.3%` | **`97.6%`** | `0.9472` | `0.9125` |

- **OOD Rejection (`thr=0.28`):** **`94.4%` (`17/18`)** &nbsp;|&nbsp; **In-Domain False-Abstain:** **`0.0%` (`0/126`)**
- *Honest disclosure:* At 18 harder overlapping classes, `BM25 only` edged the calibrated ensemble by `+0.8%` Top-1 (`92.1%` vs `91.3%`), and 1 astronomy OOD prompt (`"next total solar eclipse"`) slipped past `0.28` at `sig=0.299`.
- **Tests & self-checks:** `15/15` Rust unit tests (incl. NIST SHA-256 vectors, `diff` regression, `bundle` validation), `6/6` Python unittest (4 zero-dep scripts), `18/18` Node `guard_hook.js` assertions, `sast_audit.py skills/` `0` findings, `ci_audit.py . --fail-on HIGH` exit `0` (`1` LOW notice: `softprops/action-gh-release@v2` tag not SHA-pinned).

---

## 18 Universal 80/20 Skills

| Skill | Domain | Role | Helper |
| --- | --- | --- | --- |
| [`skill-auditor`](skills/skill-auditor/SKILL.md) | Security | Pre-install audit, sanitize, lockfile, `postinstall`/MCP & Lethal Trifecta | `agyskill` |
| [`skill-router`](skills/skill-router/SKILL.md) | Meta / ML | SkillBloat budget, collisions, LOO-CV ablation, OOD & multi-IDE export | `agyskill` |
| [`sast-audit`](skills/sast-audit/SKILL.md) | Security | Python AST multi-hop taint (SQLi, CMDi, SSRF, TLS, JWT, path, SARIF) | [`sast_audit.py`](skills/sast-audit/scripts/sast_audit.py) |
| [`artifact-safety-re`](skills/artifact-safety-re/SKILL.md) | Security | Authorized static binary/APK/WASM/wheel/ASAR triage (ToS-safe) | — |
| [`docker-ci-hardener`](skills/docker-ci-hardener/SKILL.md) | DevOps / Sec | Dockerfile & GitHub Actions least-privilege & supply-chain hardening | [`ci_audit.py`](skills/docker-ci-hardener/scripts/ci_audit.py) |
| [`ml-eval-lab`](skills/ml-eval-lab/SKILL.md) | ML / Data | Leakage checks, splits, Brier/ECE, AUC, bootstrap 95% CI | [`ml_metrics.py`](skills/ml-eval-lab/scripts/ml_metrics.py) |
| [`rag-llm-architect`](skills/rag-llm-architect/SKILL.md) | AI / LLM | Hybrid BM25+dense RAG (RRF), groundedness & injection defense | — |
| [`research-cite-guard`](skills/research-cite-guard/SKILL.md) | Research | Zero-hallucination DOI/URL checks & claim-to-source ledgers | — |
| [`prose-de-slop`](skills/prose-de-slop/SKILL.md) | Writing | AI-cliché, burstiness, smart-quote & hidden-char linter | [`slop_check.py`](skills/prose-de-slop/scripts/slop_check.py) |
| [`frontend-polish`](skills/frontend-polish/SKILL.md) | UI / UX | Hierarchy, typography, WCAG 2.2 AA contrast, responsive & states | — |
| [`pr-evidence-review`](skills/pr-evidence-review/SKILL.md) | Engineering | Adversarial PR diff review, blast radius & merge evidence | — |
| [`systematic-debug`](skills/systematic-debug/SKILL.md) | Engineering | Evidence-first root-cause debugging loop | — |
| [`surgical-patch`](skills/surgical-patch/SKILL.md) | Engineering | Minimal-diff bug fix preserving contracts | — |
| [`tdd-ship`](skills/tdd-ship/SKILL.md) | Engineering | Red-green-refactor TDD + verification gate | — |
| [`spec-plan-build`](skills/spec-plan-build/SKILL.md) | Architecture | MVP spec, tradeoffs, atomic parallelizable tasks | — |
| [`db-schema-guard`](skills/db-schema-guard/SKILL.md) | Database | Zero-downtime expand-and-contract SQL migrations & rollbacks | — |
| [`perf-profiler`](skills/perf-profiler/SKILL.md) | Performance | Measure-first latency, `EXPLAIN ANALYZE`, LCP/CWV & heap profiling | — |
| [`quality-gate`](skills/quality-gate/SKILL.md) | Verification | Weakest-link 5-dimension review (&ge; 9.5/10 ship bar) | — |

---

## Compliance, Credits & Docs

- [COMPLIANCE.md](COMPLIANCE.md) — Google Antigravity Terms of Service verification matrix (official extension mechanisms only).
- [CREDITS.md](CREDITS.md) — 19 credited open-source ecosystem repos with `2027-01-01` stars & SPDX flags (zero copied third-party skill packs).
- [plugins/README.md](plugins/README.md) · [CHANGELOG.md](CHANGELOG.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [docs/LAUNCH_PLAYBOOK.md](docs/LAUNCH_PLAYBOOK.md)
- [Interactive Profile Builder, Live ML Router & Security Sandbox](https://rudrasarker.is-a.dev/antigravity-skillkit/)

<div align="center">
  <sub>MIT License &copy; 2027 <a href="https://github.com/rudra496">Rudra Sarker</a> &middot; Built for clean, auditable, low-bloat AI agent workflows.</sub>
</div>
