# Complete 18-Skill Reference Guide

Every skill follows the **80/20 rule** — tiny progressive-disclosure YAML frontmatter (`56–85` est. tokens), sharp bodies (`247–484` est. tokens), and zero-dependency helper scripts where deterministic checks beat prose.

All metrics verified via `agyskill budget .` and `agyskill eval evals/triggers.json` (144-case strict LOO-CV, `2027-01-01`).

| # | Skill | Domain | Profiles | Front | Body | Extra | Total | Saved% | LOO-CV F1 |
| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | [`skill-auditor`](../skills/skill-auditor/SKILL.md) | Security | `core`, `security`, `all` | 72 | 484 | 0 | 556 | 87.1% | 0.800 |
| 2 | [`skill-router`](../skills/skill-router/SKILL.md) | Meta / ML | `core`, `ml`, `all` | 68 | 319 | 0 | 387 | 82.4% | 0.923 |
| 3 | [`sast-audit`](../skills/sast-audit/SKILL.md) | Security | `security`, `all` | 81 | 344 | 2,810 | 3,235 | 97.5% | 0.833 |
| 4 | [`artifact-safety-re`](../skills/artifact-safety-re/SKILL.md) | Security | `security`, `all` | 85 | 343 | 0 | 428 | 80.1% | 0.875 |
| 5 | [`docker-ci-hardener`](../skills/docker-ci-hardener/SKILL.md) | DevOps / Sec | `security`, `all` | 70 | 288 | 1,053 | 1,411 | 95.0% | **1.000** |
| 6 | [`ml-eval-lab`](../skills/ml-eval-lab/SKILL.md) | ML / Data | `ml`, `all` | 69 | 343 | 1,694 | 2,106 | 96.7% | 0.833 |
| 7 | [`rag-llm-architect`](../skills/rag-llm-architect/SKILL.md) | AI / LLM | `ml`, `all` | 66 | 317 | 0 | 383 | 82.8% | **1.000** |
| 8 | [`research-cite-guard`](../skills/research-cite-guard/SKILL.md) | Research | `ml`, `writer`, `all` | 69 | 272 | 0 | 341 | 79.8% | 0.933 |
| 9 | [`prose-de-slop`](../skills/prose-de-slop/SKILL.md) | Writing | `writer`, `all` | 60 | 275 | 806 | 1,141 | 94.7% | 0.933 |
| 10 | [`frontend-polish`](../skills/frontend-polish/SKILL.md) | UI / UX | `writer`, `all` | 62 | 301 | 0 | 363 | 82.9% | **1.000** |
| 11 | [`pr-evidence-review`](../skills/pr-evidence-review/SKILL.md) | Engineering | `ship`, `writer`, `all` | 64 | 269 | 0 | 333 | 80.8% | 0.933 |
| 12 | [`systematic-debug`](../skills/systematic-debug/SKILL.md) | Engineering | `core`, `security`, `all` | 63 | 314 | 0 | 377 | 83.3% | 0.824 |
| 13 | [`surgical-patch`](../skills/surgical-patch/SKILL.md) | Engineering | `core`, `ship`, `all` | 66 | 257 | 0 | 323 | 79.6% | 0.923 |
| 14 | [`tdd-ship`](../skills/tdd-ship/SKILL.md) | Engineering | `core`, `ship`, `all` | 56 | 249 | 0 | 305 | 81.6% | 0.923 |
| 15 | [`spec-plan-build`](../skills/spec-plan-build/SKILL.md) | Architecture | `ship`, `all` | 71 | 247 | 0 | 318 | 77.7% | **1.000** |
| 16 | [`db-schema-guard`](../skills/db-schema-guard/SKILL.md) | Database | `ship`, `all` | 62 | 261 | 0 | 323 | 80.8% | 0.933 |
| 17 | [`perf-profiler`](../skills/perf-profiler/SKILL.md) | Performance | `ml`, `all` | 62 | 271 | 0 | 333 | 81.4% | 0.923 |
| 18 | [`quality-gate`](../skills/quality-gate/SKILL.md) | Verification | All profiles | 59 | 285 | 0 | 344 | 82.8% | 0.833 |

## Bundled Zero-Dependency Helper Scripts

| Script | Skill | Capabilities |
| --- | --- | --- |
| [`sast_audit.py`](../skills/sast-audit/scripts/sast_audit.py) | `sast-audit` | Python AST + 2-hop SQL taint, CMDi, pickle, YAML, MD5/SHA1, TLS, JWT, path traversal, SSRF, secrets, **SARIF 2.1.0** |
| [`ml_metrics.py`](../skills/ml-eval-lab/scripts/ml_metrics.py) | `ml-eval-lab` | Exact Mann-Whitney ROC-AUC, PR-AUC, F1, LogLoss, Brier, 10-bin ECE, deterministic bootstrap 95% CI |
| [`slop_check.py`](../skills/prose-de-slop/scripts/slop_check.py) | `prose-de-slop` | AI-buzzword density, contrast-cliché detector, sentence burstiness std, smart-quote & hidden-char count |
| [`ci_audit.py`](../skills/docker-ci-hardener/scripts/ci_audit.py) | `docker-ci-hardener` | GitHub Actions `permissions:`, `pull_request_target`, untrusted expressions, unpinned SHAs + Dockerfile `:latest`/root/`ENV` secrets |

## Authoring a New Skill (Contributor Guide)

```bash
agyskill init my-workflow --dir skills --with-script
agyskill validate .
agyskill collide . --threshold 0.25
agyskill eval evals/triggers.json --path .
```

Keep frontmatter `<= 120` est. tokens with explicit negative boundaries (*"Do not use for X"*), add 5–7 realistic trigger prompts to `evals/triggers.json`, and ensure `agyskill doctor .` exits `0`.
