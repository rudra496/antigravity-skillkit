---
name: systematic-debug
description: >-
  Evidence-first root-cause debugging for crashes, failing tests, regressions,
  flaky behavior, and unexpected runtime errors. Use before proposing any fix
  when an error or broken behavior occurs. Do not use for greenfield feature
  design (use spec-plan-build).
---

# systematic-debug

Never guess-and-patch. Isolate the true cause with reproducible evidence before editing code.

## Workflow

1. **Reproduce deterministically:** Capture the exact command, inputs, exit code, environment, and verbatim stack trace or log line.
2. **Binary-search the fault boundary:**
   - Check recent diffs (`git diff`, `git log -n 5 --oneline`) when a regression appeared.
   - Trace the failing value backward from symptom/crash site to the first frame where actual state diverges from expected state.
   - Form **1–3 ranked hypotheses** and design the cheapest disconfirming experiment for each.
3. **Prove root cause before fixing:** Confirm *why* the defect occurs, including the triggering condition and any sibling call sites sharing the same bug pattern.
4. **Fix at the narrowest responsible layer:** Hand off minimal-diff execution to `surgical-patch` or write a failing regression test first (`tdd-ship`).
5. **Re-run proof & prevent recurrence:** Execute the failing repro plus related suite; confirm exit code `0` and note why the bug escaped earlier checks.

## Escalation Rule

After **2 failed fix attempts** with the same root symptom, stop patching, discard speculative edits, re-read the underlying code/contract, and test a fresh hypothesis.

## Validation

Report: (1) root cause file:line, (2) minimal fix summary, (3) exact command output proving failure before and pass after.
