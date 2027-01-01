---
name: quality-gate
description: >-
  Adversarial weakest-link self-review and self-repair loop scoring deliverables
  0 to 10 on completeness, accuracy, formatting, edge cases, and consistency
  before shipping. Use right before declaring code, docs, research, data, or
  releases finished.
---

# quality-gate

Overall score = the **lowest** single dimension score, never the average. Weakest link governs.

## 4-Step Loop

1. **VERIFY empirically:**
   - **Code:** run unit/integration tests and builds; inspect exit codes and stderr.
   - **Links/APIs:** confirm live HTTP 200 status and matching metadata (never trust memory).
   - **Files/Data:** read back generated rows/counts/headers and verify zero truncation or corruption.
   - **Git/Release:** check `git status`, `git diff --stat`, and confirm zero leaked secrets or stray scratch files.
2. **SCORE (0–10 each):**
   - **Completeness:** Every requirement satisfied with zero stubs or `TODO`s?
   - **Accuracy:** Every number, path, metric, version, and URL verified from tool output?
   - **Formatting:** Clean structure, readable layout, valid schemas?
   - **Edge cases:** Empty inputs, Windows/POSIX paths, errors, and boundaries handled?
   - **Consistency:** Docs, code, tests, CLI flags, and README numbers match 100%?
3. **DECIDE:**
   - `≥ 9.5` → ship with executed evidence.
   - `7.0–9.4` → repair the weakest dimension directly, re-verify, and re-score (max 3 cycles).
   - `< 7.0` → step back and redesign the flawed layer.
4. **REPORT:** State exact executed checks, pass counts, and any unverified external dependency plainly.
