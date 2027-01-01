---
name: spec-plan-build
description: >-
  Turn ambiguous feature requests or greenfield systems into tight specs,
  architecture decisions, atomic execution plans, and parallelized workstreams.
  Use before writing code on multi-file features, new repositories, or complex
  system designs. Do not use for tiny one-line fixes (use surgical-patch).
---

# spec-plan-build

Spend 10% of the effort eliminating ambiguity so the remaining 90% executes cleanly without thrashing.

## Workflow

1. **Capture the real contract (80/20 scope):**
   - Identify primary user, core problem, **3–5 MVP capabilities**, and explicit **non-goals**.
   - Inspect existing repository patterns, build commands, and constraints before proposing new tools.
2. **Choose one architecture & state why:** Compare 2–3 viable options briefly (tradeoffs + cost + risk), pick the simplest reliable one, and document invariants.
3. **Break into atomic, verifiable tasks:**
   - Each task names exact files, interface contract, acceptance test, and rollback point.
   - Mark independent tasks for parallel execution (no overlapping file writes).
4. **Checkpoint long runs:** Persist step status and produced artifacts to disk so work resumes cleanly after interruptions.
5. **Close with integration proof:** Run end-to-end tests, linter/typecheck, and `git diff --stat` before handoff.

## Validation

Confirm every acceptance criterion in the spec maps 1:1 to executed verification output — zero unverified checkboxes.
