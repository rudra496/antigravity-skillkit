<div align="center">

<a href="https://rudrasarker.is-a.dev/antigravity-skillkit/">
  <img src="docs/images/hero-3d.svg" width="100%" alt="antigravity-skillkit v0.4.1 — 3D animated architecture banner" />
</a>

<h1>antigravity-skillkit &mdash; Zero-Trust Security Scanner, SHA-256 Lockfile, ML Router &amp; 18 Agent Skills</h1>

<p>
  <a href="https://github.com/rudra496/antigravity-skillkit/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/rudra496/antigravity-skillkit/ci.yml?branch=main&style=for-the-badge&label=CI" alt="CI status" /></a>
  <a href="https://github.com/rudra496/antigravity-skillkit/releases/latest"><img src="https://img.shields.io/github/v/release/rudra496/antigravity-skillkit?style=for-the-badge&color=0EA5E9" alt="Latest release" /></a>
  <a href="https://github.com/marketplace/actions/antigravity-skillkit-agyskill"><img src="https://img.shields.io/badge/GitHub%20Marketplace-Action%20v0.4.1-2088FF?style=for-the-badge&logo=githubactions&logoColor=white" alt="GitHub Marketplace Action" /></a>
  <a href="https://github.com/rudra496/antigravity-skillkit/stargazers"><img src="https://img.shields.io/github/stars/rudra496/antigravity-skillkit?style=for-the-badge&color=F59E0B" alt="GitHub stars" /></a>
  <a href="https://github.com/rudra496/antigravity-skillkit/discussions"><img src="https://img.shields.io/badge/Discussions-Open-8B5CF6?style=for-the-badge&logo=github" alt="GitHub Discussions" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/rudra496/antigravity-skillkit?style=for-the-badge&color=10B981" alt="MIT license" /></a>
  <img src="docs/images/badge-audit.svg" alt="agyskill audit 100/100 (A)" />
  <img src="docs/images/badge-budget.svg" alt="SkillBloat saved 90.7%" />
</p>

<p>
  <strong>Stop installing blind <code>SKILL.md</code> dumps. Audit, sanitize, lock, diff, graph, bundle, and route with one offline Rust CLI.</strong><br />
  18 universal 80/20 skills &middot; 6 native Antigravity plugins (<code>SkillKit</code>) &middot; 18 Rust subcommands &middot; <a href="https://github.com/marketplace/actions/antigravity-skillkit-agyskill">Marketplace GitHub Action</a> &middot; 4 zero-dep Python scripts &middot; fail-safe <code>PreToolUse</code> hook.
</p>

<p>
  <sub><strong>Works with:</strong> Google Antigravity IDE &middot; Claude Code &middot; OpenAI Codex &middot; Cursor &middot; Windsurf &middot; Gemini CLI &middot; GitHub Actions</sub>
</p>

<p>
  <a href="https://rudrasarker.is-a.dev/antigravity-skillkit/"><strong>3D Constellation &amp; Builder</strong></a> &nbsp;&middot;&nbsp;
  <a href="#quick-install"><strong>Install</strong></a> &nbsp;&middot;&nbsp;
  <a href="#plugins--marketplaces"><strong>Plugins</strong></a> &nbsp;&middot;&nbsp;
  <a href="#github-action--pre-commit"><strong>CI Action</strong></a> &nbsp;&middot;&nbsp;
  <a href="#agyskill-cli-18-subcommands"><strong>18 Commands</strong></a> &nbsp;&middot;&nbsp;
  <a href="#18-universal-8020-skills"><strong>18 Skills</strong></a> &nbsp;&middot;&nbsp;
  <a href="#verified-benchmarks"><strong>Benchmarks</strong></a> &nbsp;&middot;&nbsp;
  <a href="#faq"><strong>FAQ</strong></a> &nbsp;&middot;&nbsp;
  <a href="#contributing"><strong>Contribute</strong></a>
</p>

<br />

<img src="docs/images/pipeline-3d.svg" width="100%" alt="Animated 3D isometric 6-stage SkillKit pipeline: Audit, Sanitize, Lock, Diff, ML Route, Bundle" />

</div>

---

## Why Teams Switch to `antigravity-skillkit`

Community AI agent skills (`SKILL.md` + helper scripts) behave like **executable dependencies**, not harmless text. Mounting random packs creates three measurable failures:

1. **Supply-chain threats:** Hidden/Trojan-Source bidi Unicode (`CVE-2021-42574`), prompt-injection hierarchy hijacks, remote shell droppers, `package.json` `postinstall` hooks, unpinned `npx -y` MCP servers, secrets, and the *Lethal Trifecta* (private data + untrusted input + outbound egress).
2. **SkillBloat & trigger collisions:** Globally mounting 40+ skill descriptions burns baseline tokens on every turn, triggers overlapping workflows, and forces unrelated queries onto random skills.
3. **Single-OS bash scripts:** Symlink-only installers fail on Windows without Developer Mode, omit Antigravity's native `plugin.json` / `hooks.json` / `skills.json` schema, and skip automated evaluation or tamper verification.

| Capability | Plain `SKILL.md` lists | Scanner-only CLIs | `antigravity-skillkit` v0.4.1 |
| --- | :---: | :---: | :---: |
| Offline audit + SARIF 2.1.0 + Lethal Trifecta + MCP/JS rules | No | Yes | **Yes (`audit`)** |
| Trojan-Source bidi / ZWSP / mid-file BOM auto-sanitizer | No | Rare | **Yes (`sanitize`)** |
| Pure-Rust FIPS 180-4 SHA-256 lockfile + upgrade diff gate | No | No | **Yes (`lock` / `verify` / `diff`)** |
| Skill topology graph (Mermaid/DOT/JSON) + live `doctor` | No | No | **Yes (`graph` / `doctor`)** |
| Native Antigravity plugin (`SkillKit`) + composite GitHub Action | No | Partial | **Yes (`bundle` / `action.yml`)** |
| Calibrated ML router + 4-model LOO-CV ablation + OOD reject | No | No | **Yes (`collide` / `route` / `eval`)** |
| SHA-pinned CI/Release workflows + 3-OS prebuilt binaries | Rare | Some | **Yes (`SHA256SUMS.txt`)** |
| Windows `install.ps1` (no admin symlink) + `install.sh` | Rare | N/A | **Yes (6 lean profiles)** |

---

## Quick Install

| Role | Fastest 1-Command Path |
| --- | --- |
| **Developers** | `agy plugin install .` *(or `install.ps1 -Profile core` / `install.sh --profile core`)* |
| **Security / AppSec** | `agyskill audit <dir> --format sarif --fail-on high` *(or Marketplace Action `@v0.4.1`)* |
| **AI / ML & Research** | `agyskill eval evals/triggers.json` + `install.sh --profile ml` |

### Option 1: Native Antigravity Plugin (`agy` CLI)

```bash
git clone https://github.com/rudra496/antigravity-skillkit.git
cd antigravity-skillkit
agy plugin validate --strict .
agy plugin install .
```

### Option 2: Prebuilt Rust Binaries (Zero Rust Toolchain Needed)

Download directly from [GitHub Releases](https://github.com/rudra496/antigravity-skillkit/releases/latest) (verify against `SHA256SUMS.txt`):
- **Windows x86_64:** `agyskill-windows-x86_64.zip`
- **Linux x86_64:** `agyskill-linux-x86_64.tar.gz`
- **macOS ARM64:** `agyskill-macos-arm64.tar.gz`

### Option 3: Selective Profile Installer (Windows PowerShell & POSIX Bash)

```powershell
# Windows (no Admin or Developer Mode symlink required)
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile security -WithRust -WithHook
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Skills skill-auditor,sast-audit,ml-eval-lab -Target "$PWD\.agents\skills"
```

```bash
# macOS / Linux (or any SKILL.md agent: Claude Code, Codex, Cursor, Windsurf)
bash install.sh --profile core
bash install.sh --profile security --with-rust --with-hook
bash install.sh --profile ship --target ~/.claude/skills --copy
```

---

## Plugins & Marketplaces

Full guide: **[docs/PLUGINS.md](docs/PLUGINS.md)** · Bundler docs: **[plugins/README.md](plugins/README.md)**.

`plugin.json` follows official Google Antigravity Marketplace rules (`name: "skillkit"`, `displayName: "SkillKit"`, bundled 1:1 logo [`assets/logo.svg`](assets/logo.svg), `$schema`, `suggestedPrompts`). Build lean standalone plugins straight from canonical `skills/` (zero duplicate Markdown in git):

| Profile | Plugin Output | Skills | Always-On Est. Tokens | Focus |
| --- | --- | ---: | ---: | --- |
| `core` *(default)* | `agy-core-pack` | 6 | `384` | Audit, route, debug, surgical fix, TDD, quality gate |
| `security` | `agy-security-pack` | 6 | `430` | Pre-install audit, SAST, binary triage, Docker/CI, debug, gate |
| `ml` | `agy-ml-pack` | 6 | `393` | ML eval/calibration, RAG/LLM, cite guard, router, perf, gate |
| `ship` | `agy-ship-pack` | 6 | `378` | Spec/plan, TDD, surgical fix, PR review, DB migrations, gate |
| `writer` | `agy-writer-pack` | 5 | `314` | Prose de-slop, cite guard, UI/UX polish, PR review, gate |
| `all` | `agy-all-pack` | 18 | `1,205` | Full 80/20 universal suite (`0.941%` of 128k context) |

```bash
agyskill bundle --profile security --out dist/agy-security-pack --with-hook
agyskill validate dist/agy-security-pack
agyskill export . --target cursor -o .cursor/rules/skillkit.mdc   # also: windsurf, codex, agents, claude, json
```

---

## GitHub Action & Pre-Commit

Drop [`action.yml`](action.yml) into any repository to gate skills, plugins, and agent configs in CI (and emit SARIF 2.1.0 + step summaries):

```yaml
- uses: rudra496/antigravity-skillkit@v0.4.1
  with:
    path: .
    fail-on: high
    sarif-file: agyskill.sarif
    validate: 'true'
    lockfile: agyskill.lock.json
```

All workflows in this repository ([`ci.yml`](.github/workflows/ci.yml) and [`release.yml`](.github/workflows/release.yml)) are **pinned to exact 40-char commit SHAs** (`ci_audit.py .` passes with **`0` findings**). Local pre-commit hooks live in [`.pre-commit-hooks.yaml`](.pre-commit-hooks.yaml).

---

## `agyskill` CLI (18 Subcommands)

Single offline Rust binary (zero network requests, zero `unsafe`, zero telemetry, 4 direct crates):

<details>
<summary><strong>Click to expand all 18 subcommands &amp; live terminal output</strong></summary>

<br />

```bash
# Security, Sanitize, Lock & Supply-Chain Diff Gate
agyskill audit [path] [--format text|json|sarif] [--fail-on critical|high|medium|low|none] [--ignore-file .agyskillignore]
agyskill sanitize [path] [--apply] [--exclude tests] [--format text|json]
agyskill lock [path] [-o agyskill.lock.json]
agyskill verify [agyskill.lock.json] [--path .] [--format text|json]
agyskill diff <old_dir> <new_dir> [--exclude tests] [--format text|json]

# Topology Graph, Health Doctor, Plugins & Scorecards
agyskill graph [path] [--threshold 0.15] [--format mermaid|dot|json]
agyskill doctor [path] [--format text|json]
agyskill bundle --profile core|security|ml|ship|writer|all --out <dir> [--with-hook] [--name <plugin>]
agyskill report [path] [--threshold 0.25] [-o scorecard.md]

# SkillBloat & Calibrated ML Routing
agyskill budget [path] [--context-limit 128000] [--format text|json]
agyskill collide [path] [--threshold 0.25] [--format text|json]
agyskill route "<prompt>" [--path .] [--eval evals/triggers.json] [--top 3] [--ood-threshold 0.28]
agyskill eval evals/triggers.json [--path .] [--ood-threshold 0.28] [--format text|json]

# Authoring, Validation, Offline Badges, Export & Ecosystem Index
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

$ agyskill doctor .
agyskill doctor [HEALTHY]  target=.
  [PASS] tool:node    v26.4.0
  [PASS] tool:python  Python 3.12.10
  [PASS] tool:git     git version 2.55.0.windows.3
  [PASS] tool:cargo   cargo 1.97.1 (c980f4866 2026-06-30)
  [PASS] validate     18 skills, 0 errors, 0 warnings
  [PASS] audit        100/100 (A) across 83 files
  [PASS] unicode      0 hidden/bidi chars across 83 files
  [PASS] lockfile     agyskill.lock.json verified (0 drift)
  [PASS] guard_hook   live BOM stdin deny-probe succeeded
```

</details>

### Skill Topology (Generated by `agyskill graph`)

```mermaid
graph LR
  subgraph Security["Security & Supply Chain"]
    skill_auditor["skill-auditor (72 tok)"]
    sast_audit["sast-audit + AST (81 tok)"]
    artifact_safety_re["artifact-safety-re (85 tok)"]
    docker_ci_hardener["docker-ci-hardener + CI (70 tok)"]
  end
  subgraph ML["ML, AI & Research"]
    ml_eval_lab["ml-eval-lab + metrics (69 tok)"]
    rag_llm_architect["rag-llm-architect (66 tok)"]
    research_cite_guard["research-cite-guard (69 tok)"]
    skill_router["skill-router + eval (68 tok)"]
  end
  subgraph Ship["Build, Review & Ops"]
    spec_plan_build["spec-plan-build (71 tok)"]
    tdd_ship["tdd-ship (56 tok)"]
    surgical_patch["surgical-patch (66 tok)"]
    systematic_debug["systematic-debug (63 tok)"]
    pr_evidence_review["pr-evidence-review (64 tok)"]
    db_schema_guard["db-schema-guard (62 tok)"]
    perf_profiler["perf-profiler (62 tok)"]
    quality_gate["quality-gate (59 tok)"]
  end
  subgraph Craft["UI & Prose Craft"]
    frontend_polish["frontend-polish (62 tok)"]
    prose_de_slop["prose-de-slop + lint (60 tok)"]
  end
  sast_audit <-->|"cos 0.264"| skill_auditor
  skill_auditor --> quality_gate
  tdd_ship --> pr_evidence_review
  ml_eval_lab --> research_cite_guard
```

---

## Verified Benchmarks

<p align="center">
  <img src="docs/images/benchmark-3d.svg" width="100%" alt="3D isometric verified benchmark deck — 144-case LOO-CV & efficiency" />
</p>

<sub>*Measured on the `v0.4.0` Rust binary; `v0.4.1` changed only `action.yml` metadata and CI workflow SHA pins.*</sub>

Strict **Leave-One-Out Cross-Validation** on [`evals/triggers.json`](evals/triggers.json) (`126` hard in-domain prompts = 7 per skill + `18` out-of-domain `ABSTAIN` prompts; zero train/test leakage):

| Model | Top-1 | Top-3 | MRR | Macro-F1 |
| --- | ---: | ---: | ---: | ---: |
| `BM25 only` | **`92.1%`** | **`97.6%`** | **`0.9504`** | **`0.9195`** |
| `TF-IDF Cosine only` | `91.3%` | **`97.6%`** | `0.9469` | `0.9125` |
| `Multinomial NB only` | `89.7%` | **`97.6%`** | `0.9345` | `0.8942` |
| `Ensemble (0.60/0.30/0.10 cal)` | `91.3%` | **`97.6%`** | `0.9472` | `0.9125` |

- **OOD Rejection (`thr=0.28`):** **`94.4%` (`17/18`)** &middot; **In-Domain False-Abstain:** **`0.0%` (`0/126`)**
- *Honest disclosure:* At 18 harder classes, `BM25 only` beat the calibrated ensemble by `+0.8%` Top-1 (`92.1%` vs `91.3%`), and 1 astronomy OOD prompt (`"next total solar eclipse"`) crossed `0.28` at `sig=0.299`.
- **Self-checks:** `audit .` **`100/100 (A)`** &middot; `sanitize .` `0` hidden chars &middot; `validate .` `18` skills `0/0` &middot; `ci_audit.py .` **`0` findings** (SHA-pinned!) &middot; `sast_audit.py skills/` **`0` findings** &middot; `budget .` `1,205` vs `13,007` (**`90.7%` saved**).

---

## 18 Universal 80/20 Skills

Full token, trigger, script & per-skill F1 table: **[docs/SKILLS.md](docs/SKILLS.md)**.

| Skill | Domain | What It Solves | Helper |
| --- | --- | --- | --- |
| [`skill-auditor`](skills/skill-auditor/SKILL.md) | Security | Pre-install audit, sanitize, lockfile, `postinstall`/MCP & Lethal Trifecta | `agyskill` |
| [`skill-router`](skills/skill-router/SKILL.md) | Meta / ML | SkillBloat budget, collisions, LOO-CV ablation, OOD, graph & export | `agyskill` |
| [`sast-audit`](skills/sast-audit/SKILL.md) | Security | Python AST multi-hop taint (SQLi, CMDi, SSRF, TLS, JWT, path, SARIF) | [`sast_audit.py`](skills/sast-audit/scripts/sast_audit.py) |
| [`artifact-safety-re`](skills/artifact-safety-re/SKILL.md) | Security | Authorized static binary/APK/WASM/wheel/ASAR triage (ToS-safe) | — |
| [`docker-ci-hardener`](skills/docker-ci-hardener/SKILL.md) | DevOps / Sec | Dockerfile & GitHub Actions least-privilege & SHA-pinning | [`ci_audit.py`](skills/docker-ci-hardener/scripts/ci_audit.py) |
| [`ml-eval-lab`](skills/ml-eval-lab/SKILL.md) | ML / Data | Leakage checks, splits, Brier/ECE, AUC, bootstrap 95% CI | [`ml_metrics.py`](skills/ml-eval-lab/scripts/ml_metrics.py) |
| [`rag-llm-architect`](skills/rag-llm-architect/SKILL.md) | AI / LLM | Hybrid BM25+dense RAG (RRF), groundedness & injection defense | — |
| [`research-cite-guard`](skills/research-cite-guard/SKILL.md) | Research | Primary-source DOI/URL checks & claim-to-source ledgers | — |
| [`prose-de-slop`](skills/prose-de-slop/SKILL.md) | Writing | AI-buzzword, burstiness, smart-quote & hidden-char linter | [`slop_check.py`](skills/prose-de-slop/scripts/slop_check.py) |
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

## FAQ

<details>
<summary><strong>Are third-party <code>SKILL.md</code> files safe to install blindly?</strong></summary>
No. Agent skill packs bundle instructions, helper scripts, MCP configs, and sometimes <code>package.json</code> <code>postinstall</code> hooks. Run <code>agyskill audit &lt;dir&gt; --fail-on high</code> and <code>agyskill sanitize &lt;dir&gt;</code> first to catch prompt injection, Trojan-Source bidi/ZWSP characters (<code>CVE-2021-42574</code>), remote shell droppers, unpinned <code>npx -y</code> MCP servers, and Lethal Trifecta combinations before mounting.
</details>

<details>
<summary><strong>How does <code>antigravity-skillkit</code> prevent SkillBloat and context-window waste?</strong></summary>
<code>agyskill budget</code> measures always-on frontmatter token overhead versus eager body loading, <code>agyskill collide</code> flags overlapping trigger descriptions via TF-IDF cosine similarity, and <code>agyskill bundle</code> packages lean 5&ndash;6 skill profiles (<code>core</code>, <code>security</code>, <code>ml</code>, <code>ship</code>, <code>writer</code>) instead of dumping 40+ unrelated skills into baseline context.
</details>

<details>
<summary><strong>Does it work with Claude Code, OpenAI Codex, Cursor, Windsurf, and Gemini CLI?</strong></summary>
Yes. All 18 skills use standard <code>SKILL.md</code> folders, and <code>agyskill export . --target cursor|windsurf|codex|agents|claude|json</code> compiles the pack directly into each tool's native rule format.
</details>

<details>
<summary><strong>Can I run it automatically in CI / GitHub Actions with SARIF?</strong></summary>
Yes. The published <a href="https://github.com/marketplace/actions/antigravity-skillkit-agyskill">GitHub Marketplace Action</a> (<code>rudra496/antigravity-skillkit@v0.4.1</code>) verifies lockfiles, validates skill schemas, gates on severity, and emits SARIF 2.1.0 for GitHub Code Scanning.
</details>

<details>
<summary><strong>Does this comply with Google Antigravity Terms of Service?</strong></summary>
Yes. It uses official extension surfaces only (<code>plugin.json</code>, <code>skills.json</code>, <code>hooks.json</code>, <code>rules/</code>) with zero OAuth/token extraction, zero proxying, and zero client binary patching. Full statement: <a href="COMPLIANCE.md">COMPLIANCE.md</a>.
</details>

---

## Contributing

Contributions are welcome — see **[CONTRIBUTING.md](CONTRIBUTING.md)**, **[ROADMAP.md](ROADMAP.md)**, and **[`good first issue` tickets](https://github.com/rudra496/antigravity-skillkit/issues?q=is%3Aopen+label%3A%22good+first+issue%22)**.

```bash
agyskill init my-skill --dir skills --with-script   # scaffold schema-valid skill
agyskill doctor .                                    # run full local readiness check
```

- Questions & ideas: [GitHub Discussions](https://github.com/rudra496/antigravity-skillkit/discussions) · [SUPPORT.md](SUPPORT.md)
- Open-source ecosystem credits (19 repos, verified SPDX flags): [CREDITS.md](CREDITS.md)
- Google Antigravity ToS compliance: [COMPLIANCE.md](COMPLIANCE.md)
- Security disclosures: [SECURITY.md](SECURITY.md)
- Launch drafts & roadmap: [docs/DRAFT_POSTS.md](docs/DRAFT_POSTS.md) · [CHANGELOG.md](CHANGELOG.md)

<div align="center">
  <br />
  <a href="https://github.com/rudra496/antigravity-skillkit"><strong>If SkillKit saved you from a sketchy skill or context bloat, a Star helps others find it.</strong></a><br />
  <sub>MIT License &copy; 2027 <a href="https://github.com/rudra496">Rudra Sarker</a> &middot; <a href="https://rudrasarker.is-a.dev/antigravity-skillkit/">Live 3D Site</a></sub>
</div>
