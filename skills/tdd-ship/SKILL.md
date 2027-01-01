---
name: tdd-ship
description: >-
  Test-driven development (red-green-refactor) paired with empirical
  verification-before-completion for implementing new features, APIs, libraries,
  or bug fixes. Use before writing production code when correctness must be
  proven by automated tests.
---

# tdd-ship

Write the failing check first, make it pass with minimal code, refactor safely, then prove it live.

## Workflow

1. **Red — failing test first:**
   - Encode the contract (happy path + boundary inputs + failure path) in a runnable test.
   - Execute it and verify it **fails for the expected reason** (never a typo or missing import).
2. **Green — minimal passing implementation:**
   - Write only the clean production code required to satisfy the test.
   - Avoid stubs, placeholders, `TODO` markers, or mock-only assertions that never exercise real code.
3. **Refactor — simplify under green bar:**
   - Remove duplication, tighten types and error handling, keep functions focused.
   - Re-run tests after each refactor step.
4. **Verification-before-completion gate:**
   - Run the full relevant test/typecheck/build command right before reporting done.
   - Inspect exit codes, warnings, and actual stdout — never extrapolate from an earlier run.

## Validation

Include the exact test command, pass/fail counts, exit code, and any untested external boundary explicitly marked as unverified.
