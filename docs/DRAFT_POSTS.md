# Ready-to-Post Launch Drafts (Zero Slop, Verified Facts)

Post manually to avoid spam flags and follow each community's self-promotion rules. Every figure below matches `v0.4.0` verified tool output.

---

## 1. Hacker News (`Show HN`)

**Title:** `Show HN: SkillKit – Offline Rust scanner, lockfile, and ML router for SKILL.md packs`

**Body:**
> Third-party AI agent skills (`SKILL.md` + helper scripts) behave like executable dependencies, not harmless Markdown. Between hidden/bidi Unicode (`CVE-2021-42574`), prompt-injection overrides, `postinstall` hooks, and installing 40+ skill descriptions that bloat baseline context, I wanted one offline tool to inspect and prune them before mounting.
>
> Repo: https://github.com/rudra496/antigravity-skillkit
> Interactive 3D constellation & sandbox: https://rudrasarker.is-a.dev/antigravity-skillkit/
>
> What it ships (MIT, zero network requests, zero `unsafe` in Rust, ~3 MB binary with prebuilt Linux/macOS/Windows releases + `SHA256SUMS.txt`):
> - `agyskill audit` / `sanitize` (SARIF 2.1.0, Lethal Trifecta correlation, MCP `npx -y` / `0.0.0.0`, `postinstall`, Trojan-Source bidi stripping)
> - `agyskill lock` / `verify` / `diff` (pure-Rust FIPS 180-4 SHA-256 lockfile + upgrade regression gate)
> - `agyskill budget` / `collide` / `graph` / `route` / `eval` (BM25 + TF-IDF + NB with 4-model LOO-CV ablation and OOD abstention)
> - `agyskill bundle` / `doctor` / `export` (native Antigravity plugin bundler, live `guard_hook.js` probe, Cursor/Windsurf/Codex/Claude export)
> - 18 original 80/20 skills + 4 zero-dependency Python scripts (`sast_audit.py`, `ml_metrics.py`, `slop_check.py`, `ci_audit.py`) + composite GitHub Action
>
> Honest numbers on the 144-case hard LOO-CV benchmark (126 in-domain + 18 OOD):
> `BM25 only` hit 92.1% Top-1 / 97.6% Top-3 / MRR 0.9504; the calibrated ensemble hit 91.3% Top-1 / 97.6% Top-3 / MRR 0.9472; OOD rejection at `thr=0.28` hit 94.4% (17/18) with 0.0% false abstains. All 18 skills cost 1,205 est. always-on tokens (90.7% savings vs 13,007 eager).
>
> Feedback on false-positive rules, new threat signatures, or skill ergonomics is very welcome.

---

## 2. Reddit (`r/LocalLLaMA`, `r/ChatGPTCoding`, `r/rust`)

**Title:** `I built an offline Rust CLI to audit SKILL.md packs for prompt injection, Trojan-Source Unicode, SkillBloat & SHA-256 drift (+ 18 lean skills & GitHub Action)`

Lead with the 3-command quick demo (`agyskill audit tests/fixtures/malicious-skill`, `agyskill doctor .`, `agyskill eval evals/triggers.json`), link the GitHub repo and interactive 3D Skill Constellation page, and explicitly mention the `BM25` vs `Ensemble` honest ablation finding (engineers love transparency).

---

## 3. X / LinkedIn Short Post

> Installing 40 random AI agent skills blindly creates two real bugs:
> 1. Supply-chain risk (hidden bidi Unicode, prompt injection, `postinstall` hooks, credential + egress "Lethal Trifecta").
> 2. Baseline context bloat and colliding triggers.
>
> Built `antigravity-skillkit` (MIT, offline Rust CLI + 18 lean skills + composite GitHub Action):
> - `audit` (SARIF 2.1.0) + `sanitize` + FIPS SHA-256 `lock`/`verify` + upgrade `diff`
> - `budget` (90.7% context saved) + `graph` (Mermaid/DOT) + `eval` (144-case LOO-CV, 97.6% Top-3, 94.4% OOD reject)
> - Native Antigravity plugin (`SkillKit`) + Cursor/Windsurf/Codex/Claude export + Windows-first `install.ps1`
>
> Live 3D Constellation & Builder: https://rudrasarker.is-a.dev/antigravity-skillkit/
> Code & Release Binaries: https://github.com/rudra496/antigravity-skillkit

---

## 4. Awesome-List Single-Line PR Entry

```markdown
- [antigravity-skillkit](https://github.com/rudra496/antigravity-skillkit) - Offline Rust security scanner (SARIF 2.1.0, SHA-256 lockfile, Unicode sanitizer, upgrade diff gate), SkillBloat auditor, LOO-CV ML router, composite GitHub Action, and 18 universal 80/20 skills with native Antigravity plugin support (MIT).
```
