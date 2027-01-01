---
name: pr-evidence-review
description: >-
  Adversarial pull-request code review and evidence-backed change verification
  covering correctness, edge cases, security boundaries, contract breaks,
  rollback safety, and concise diff summaries. Use when reviewing PRs, staged
  git diffs, or preparing a change for merge.
---

# pr-evidence-review

Review the **diff and its callers**, not just the lines that look tidy.

## Workflow

1. **Map blast radius:** Run `git diff --stat` and inspect changed files alongside direct callers and public interfaces (CLI flags, HTTP schemas, DB columns, return types).
2. **Audit 5 merge risks:**
   - **Correctness:** Off-by-one, empty/null inputs, encoding/CRLF issues, timezone drift, integer overflow, unhandled async errors.
   - **Contracts:** Silent breaking changes to exports, error codes, exit statuses, or migrations.
   - **Security:** Unvalidated input reaching SQL, shell, HTML, filesystem, or outbound HTTP sinks; missing AuthZ checks; leaked secrets.
   - **Reliability:** Unclosed handles/sockets, missing timeouts, non-idempotent retries, race conditions.
   - **Scope:** Drive-by refactors, dead code, missing tests for new branches.
3. **Rank findings by severity (`BLOCKER` / `MAJOR` / `MINOR`):** Cite exact `file:line`, failure scenario, and minimal drop-in fix.
4. **Attach merge evidence:** Include exact test/lint/build command output, exit code, and explicit callouts for anything untested.

## Validation

Every claimed risk cites a concrete line and reproduction path; zero speculative nitpicks disguised as blockers.
