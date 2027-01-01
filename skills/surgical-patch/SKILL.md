---
name: surgical-patch
description: >-
  Apply minimal-diff bug fixes and narrow behavior changes while preserving
  surrounding contracts, APIs, formatting, and unrelated code. Use once root
  cause is known and blast radius must stay small. Do not use for large
  greenfield builds or architectural rewrites.
---

# surgical-patch

Change only the exact lines required to fix the defect — zero drive-by refactors, zero style churn, zero broken contracts.

## Workflow

1. **Pin scope:** State the single defect, the owning file/function, and invariants that **must not change** (return types, error semantics, CLI flags, schema).
2. **Check callers & edge cases:** Inspect sibling call sites and boundary inputs (empty, null, Unicode, negative, zero, timeout, Windows vs POSIX paths).
3. **Draft smallest clean patch:**
   - Fix at the source (never silence exceptions or hardcode test fixtures).
   - Keep function/variable names faithful to surrounding conventions.
   - Remove dead lines introduced only by the bug; leave unrelated legacy code untouched.
4. **Prove regression + preservation:**
   - Run the targeted regression test verifying the broken case now passes.
   - Run existing tests around touched callers to prove zero regressions.
5. **Audit `git diff`:** Confirm every hunk ties directly to the task. Revert accidental formatting/whitespace noise.

## Validation

Verify `git diff --stat` stays minimal and report exact test command + exit code `0`.
