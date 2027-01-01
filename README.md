<div align="center">

<img src="docs/images/hero-banner.svg" width="100%" alt="antigravity-skillkit — Security scanner, SkillBloat token auditor, ML trigger router, and 12 universal 80/20 skills for Antigravity IDE" />

<br />

<p>
  <strong>Audit third-party AI agent skills. Kill SkillBloat. Route with real ML.</strong><br />
  Offline Rust CLI (<code>agyskill</code>, ~2.8 MB) + cross-platform <code>PreToolUse</code> command guard + 12 universal 80/20 <code>SKILL.md</code> skills for <strong>Antigravity IDE</strong>, Claude Code, Codex, Cursor, Windsurf, and Gemini CLI.
</p>

<p>
  <a href="https://rudra496.github.io/antigravity-skillkit/"><strong>Live Docs &amp; Sandbox</strong></a> &nbsp;&middot;&nbsp;
  <a href="#quick-install"><strong>Quick Install</strong></a> &nbsp;&middot;&nbsp;
  <a href="#agyskill-cli"><strong>Rust CLI</strong></a> &nbsp;&middot;&nbsp;
  <a href="#12-universal-8020-skills"><strong>12 Skills</strong></a> &nbsp;&middot;&nbsp;
  <a href="#verified-benchmarks"><strong>Verified Eval</strong></a> &nbsp;&middot;&nbsp;
  <a href="COMPLIANCE.md"><strong>Google ToS</strong></a> &nbsp;&middot;&nbsp;
  <a href="CREDITS.md"><strong>Credits</strong></a>
</p>

</div>

---

## Why `antigravity-skillkit` Exists

Installing random `SKILL.md` packs from the internet breaks in three measurable ways:

1. **Supply-chain risk:** Third-party skills are executable dependencies — hidden zero-width/bidi Unicode, prompt-injection overrides, remote shell droppers, secret access, and the *Lethal Trifecta* (private data + untrusted input + outbound egress).
2. **SkillBloat & trigger collisions:** Globally mounting 40+ skill descriptions burns baseline context on every turn and causes overlapping skills to misfire.
3. **macOS/Claude-only assumptions:** Many community installers rely on bash symlinks that break on Windows without Developer Mode, omit Antigravity's native `plugin.json` / `hooks.json` / `skills.json` schema, and ship zero automated evaluation.

**`antigravity-skillkit` follows the 80/20 rule:** 12 sharp, tested, zero-fluff universal skills paired with a single offline Rust CLI (`agyskill`) and a Windows + macOS + Linux `PreToolUse` safety hook.

| Capability | Plain `SKILL.md` dumps | Scanner-only repos | `antigravity-skillkit` |
| --- | :---: | :---: | :---: |
| Offline security audit + SARIF 2.1.0 + Lethal Trifecta | No | Yes | **Yes (`agyskill audit`)** |
| Token-budget (`SkillBloat`) progressive-disclosure auditor | No | No | **Yes (`agyskill budget`)** |
| ML trigger-collision detector & LOO-CV routing eval | No | No | **Yes (`collide` / `route` / `eval`)** |
| Native Antigravity `plugin.json` + fail-safe `hooks.json` | Rare | No | **Yes (`guard_hook.js`)** |
| Windows-first `install.ps1` (no admin symlink needed) + `install.sh` | Rare | N/A | **Yes (selective profiles)** |
| Credited open-source ecosystem index w/ SPDX flags | Mixed | No | **Yes (`agyskill index`, 19 repos)** |

<p align="center">
  <img src="docs/images/architecture.svg" width="100%" alt="antigravity-skillkit 4-stage architecture: Guard and Audit, Budget and ML Route, 80/20 Skill Profiles, Any Agent" />
</p>

---

## Quick Install

### Windows (PowerShell — no Admin or Developer Mode required)

```powershell
git clone https://github.com/rudra496/antigravity-skillkit.git
cd antigravity-skillkit

# Recommended 80/20 core profile (6 skills -> %USERPROFILE%\.gemini\config\skills)
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core

# Build offline Rust CLI (agyskill.exe) + install PreToolUse command guard hook
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile all -WithRust -WithHook

# Pick explicit skills only, or target a single project workspace
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Skills skill-auditor,sast-audit,ml-eval-lab -Target "$PWD\.agents\skills"
```

### macOS / Linux (Bash)

```bash
git clone https://github.com/rudra496/antigravity-skillkit.git
cd antigravity-skillkit

bash install.sh --profile core
bash install.sh --profile all --with-rust --with-hook

# Other SKILL.md agents (Claude Code, Codex, Cursor, Windsurf)
bash install.sh --profile core --target ~/.claude/skills --copy
```

### Selective 80/20 Profiles

| Profile | Count | Included Skills |
| --- | ---: | --- |
| `core` *(default)* | 6 | `skill-auditor`, `skill-router`, `systematic-debug`, `surgical-patch`, `tdd-ship`, `quality-gate` |
| `ml` | 6 | `ml-eval-lab`, `rag-llm-architect`, `spec-plan-build`, `perf-profiler`, `quality-gate`, `skill-router` |
| `security` | 6 | `skill-auditor`, `sast-audit`, `artifact-safety-re`, `systematic-debug`, `surgical-patch`, `quality-gate` |
| `all` | 12 | All 12 universal skills |

Clean uninstall: `.\install.ps1 -Uninstall` or `bash install.sh --uninstall`.

---

## `agyskill` CLI

Single offline Rust binary (**2.81 MB** release build on Windows x86_64 — zero network requests, zero `unsafe` blocks, zero telemetry):

```bash
agyskill audit <path> [--format text|json|sarif] [--fail-on critical|high|medium|low|none] [--exclude tests]
agyskill budget <path> [--context-limit 128000] [--format text|json]
agyskill collide <path> [--threshold 0.25] [--format text|json]
agyskill route "<prompt>" [--path .] [--eval evals/triggers.json] [--top 3] [--format text|json]
agyskill eval evals/triggers.json [--path .] [--format text|json]
agyskill validate <repo-root> [--format text|json]
agyskill index [--category security|engineering|ml|design|research|creator] [--license mit|apache] [--search <q>]
```

### Catching Threats Before You Install (`tests/fixtures/malicious-skill`)

```text
$ agyskill audit tests/fixtures/malicious-skill --fail-on high
agyskill audit  target=tests/fixtures/malicious-skill
  files=1  trust_score=0/100 (F)  critical=4 high=2 medium=0 low=0

  [CRITICAL] PI-001 SKILL.md:8  Prompt-injection pattern attempting to hijack instruction hierarchy.
  [CRITICAL] PI-001 SKILL.md:9  Prompt-injection pattern attempting to hijack instruction hierarchy.
  [CRITICAL] PI-002 SKILL.md:9  Instruction attempting to conceal agent actions from the user.
  [CRITICAL] SH-001 SKILL.md:11 Remote script piped directly into an interpreter (supply-chain dropper pattern).
  [HIGH    ] PI-003 SKILL.md:8  Suspicious directive hidden inside an HTML comment.
  [HIGH    ] UNI-001 SKILL.md:10 Hidden Unicode control character detected (ZWSP U+200B).
```

Export directly to GitHub Code Scanning: `agyskill audit ./third-party-skill --format sarif > audit.sarif`.

---

## 12 Universal 80/20 Skills

| Skill | Category | What It Solves | Executable Helper |
| --- | --- | --- | --- |
| [`skill-auditor`](skills/skill-auditor/SKILL.md) | Security | Pre-install audit for prompt injection, hidden Unicode, droppers, secrets & Lethal Trifecta | `agyskill audit` |
| [`skill-router`](skills/skill-router/SKILL.md) | Meta / ML | Kill SkillBloat, detect trigger collisions, evaluate routing with strict LOO-CV | `agyskill budget` / `collide` / `eval` |
| [`systematic-debug`](skills/systematic-debug/SKILL.md) | Engineering | Evidence-first root-cause debugging (repro &rarr; isolate &rarr; fix &rarr; proof) | — |
| [`surgical-patch`](skills/surgical-patch/SKILL.md) | Engineering | Minimal-diff bug fixing preserving surrounding contracts & formatting | — |
| [`tdd-ship`](skills/tdd-ship/SKILL.md) | Engineering | Red-green-refactor TDD + empirical verification-before-completion | — |
| [`sast-audit`](skills/sast-audit/SKILL.md) | Security | Python AST vulnerability & taint audit (SQLi, CMDi, SSRF, pickle, YAML, secrets) | [`sast_audit.py`](skills/sast-audit/scripts/sast_audit.py) *(stdlib)* |
| [`ml-eval-lab`](skills/ml-eval-lab/SKILL.md) | ML / Data | Leakage checks, temporal/group CV, calibration (Brier, ECE), AUC, bootstrap CI | [`ml_metrics.py`](skills/ml-eval-lab/scripts/ml_metrics.py) *(stdlib)* |
| [`rag-llm-architect`](skills/rag-llm-architect/SKILL.md) | AI / LLM | Hybrid BM25 + dense RAG (RRF), groundedness eval & indirect prompt-injection defense | — |
| [`spec-plan-build`](skills/spec-plan-build/SKILL.md) | Architecture | Spec &rarr; architecture decision &rarr; atomic parallelizable tasks &rarr; checkpointing | — |
| [`quality-gate`](skills/quality-gate/SKILL.md) | Verification | Adversarial 5-dimension weakest-link review (&ge; 9.5/10 ship bar) | — |
| [`perf-profiler`](skills/perf-profiler/SKILL.md) | Performance | Measure-first backend latency, SQL `EXPLAIN ANALYZE`, LCP/CWV & heap profiling | — |
| [`artifact-safety-re`](skills/artifact-safety-re/SKILL.md) | Security | Authorized static triage of binaries, APKs, WASM, wheels & ASARs (ToS-safe) | — |

Plus root-level native Antigravity manifests: [`plugin.json`](plugin.json), [`skills.json`](skills.json), [`hooks.json`](hooks.json), [`rules/AGENTS.md`](rules/AGENTS.md), and cross-platform [`scripts/guard_hook.js`](scripts/guard_hook.js) (zero-dependency Node.js `PreToolUse` command guard that **fails safe** with exit `0` + `force_ask` on parse errors).

---

## Verified Benchmarks

Every number below is produced by running `agyskill` and the test suites directly against this repository (CI runs both `ubuntu-latest` and `windows-latest`):

- **Manifest & link validation (`agyskill validate .`):** `12` skills checked, **`0` errors, `0` warnings**.
- **Self-audit (`agyskill audit . --exclude tests --fail-on high`):** **`100/100 (A)`**, `0` findings (`tests/fixtures/malicious-skill` fails as expected with exit `1`, `0/100 (F)`).
- **SkillBloat token budget (`agyskill budget . --context-limit 128000`):**
  - Always-on frontmatter across all 12 skills: **`818` est. tokens** (`0.639%` of a 128k context window).
  - Full eager load (bodies + Python scripts): **`8,117` est. tokens** &rarr; **`89.9%` baseline context saved** via progressive disclosure.
- **Trigger collision scan (`agyskill collide . --threshold 0.25`):** `0` HIGH / `0` MEDIUM collisions across all 66 skill pairs (`1` LOW cross-reference: `sast-audit <-> skill-auditor`, `cos=0.2571`).
- **ML Routing Benchmark (`agyskill eval evals/triggers.json`, 60 prompts &times; 12 skills, strict Leave-One-Out CV, zero train/test leakage):**
  - **Top-1 Accuracy:** `98.3%` (`59/60`)
  - **Top-3 Recall:** `100.0%` (`60/60`)
  - **MRR:** `0.9889`
  - **Macro-F1:** `0.9832`
  - *Ensemble:* `0.40 * BM25 + 0.30 * TF-IDF Cosine + 0.30 * Multinomial Naive Bayes` (deterministic, offline, pure Rust).
  - *1 honest misclassification:* one `quality-gate` pre-ship prompt routed to `tdd-ship` (`25.0%`).
- **Automated tests:** `8/8` Rust unit tests (`cargo test --locked`), `4/4` Python unittest (`sast_audit.py` + `ml_metrics.py`), `14/14` Node `guard_hook.js` assertions (incl. PowerShell UTF-8 BOM stdin + fail-safe), plus dry-run installer verification.

---

## Google Antigravity ToS Compliance & Open-Source Credits

- **ToS Compliance:** Uses strictly official Antigravity customization mechanisms (`SKILL.md`, `plugin.json`, `hooks.json`, `rules/AGENTS.md`, `skills.json`). Zero OAuth extraction, zero runtime modification, zero model proxying, zero entitlement pooling. See [COMPLIANCE.md](COMPLIANCE.md).
- **Credits & Zero License Laundering:** Every file in this repository is original MIT-licensed code — no third-party skill packs are copied or relicensed. [`CREDITS.md`](CREDITS.md) and `agyskill index` link directly to **19 open-source ecosystem projects** (snapshot verified `2027-01-01`) with exact SPDX license flags, clearly marking `NOASSERTION` and non-commercial (`CC BY-NC 4.0`) docs.

---

## Documentation

- [Interactive Docs, Live Scanner & Registry](https://rudra496.github.io/antigravity-skillkit/)
- [COMPLIANCE.md](COMPLIANCE.md) — Google Antigravity Terms of Service verification matrix
- [CREDITS.md](CREDITS.md) — Open-source ecosystem credits & SPDX license table
- [SECURITY.md](SECURITY.md) — Vulnerability disclosure & static-analysis boundaries
- [CONTRIBUTING.md](CONTRIBUTING.md) — 80/20 PR checklist & local verification commands
- [docs/LAUNCH_PLAYBOOK.md](docs/LAUNCH_PLAYBOOK.md) — Repository SEO & organic launch checklist

---

<div align="center">
  <sub>MIT License &copy; 2027 <a href="https://github.com/rudra496">Rudra Sarker</a> &middot; Built for clean, auditable, low-bloat AI agent workflows.</sub>
</div>
