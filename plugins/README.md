# Modular Antigravity Plugins (`agyskill bundle`)

To keep **`skills/` as the single canonical source of truth** (zero duplicate Markdown files, zero drift), `antigravity-skillkit` builds standalone native Antigravity plugin folders on demand via `agyskill bundle`:

```bash
# Core engineering pack (6 skills + rules/AGENTS.md + PreToolUse command guard hook)
agyskill bundle --profile core --out dist/agy-core-pack --with-hook

# Security pack (skill-auditor, sast-audit, artifact-safety-re, docker-ci-hardener, systematic-debug, quality-gate)
agyskill bundle --profile security --out dist/agy-security-pack --with-hook

# ML & Research pack (ml-eval-lab, rag-llm-architect, research-cite-guard, skill-router, perf-profiler, quality-gate)
agyskill bundle --profile ml --out dist/agy-ml-pack

# Ship pack (spec-plan-build, tdd-ship, surgical-patch, pr-evidence-review, db-schema-guard, quality-gate)
agyskill bundle --profile ship --out dist/agy-ship-pack

# Writer & UI pack (prose-de-slop, research-cite-guard, frontend-polish, pr-evidence-review, quality-gate)
agyskill bundle --profile writer --out dist/agy-writer-pack

# Validate the generated plugin directly
agyskill validate dist/agy-security-pack
```

Each generated plugin contains:
- `plugin.json` — native Antigravity plugin manifest
- `skills/<name>/SKILL.md` (+ bundled zero-dep scripts where applicable)
- `rules/AGENTS.md` — concise engineering discipline rule
- Optional `hooks.json` + `scripts/guard_hook.js` (when `--with-hook` is passed)

Drop the output folder into `.agents/plugins/` (workspace) or `~/.gemini/config/plugins/` (global) to load it natively in Antigravity IDE / App / CLI.
