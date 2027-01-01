---
name: sast-audit
description: >-
  Static application security testing (SAST) and taint-tracking code audit for
  Python, JS/TS, and backend APIs covering SQL injection, command injection,
  SSRF, IDOR/BOLA, insecure deserialization, hardcoded secrets, and weak crypto.
  Use when auditing source code for vulnerabilities. Do not use for third-party
  SKILL.md supply-chain checks (use skill-auditor).
---

# sast-audit

Combine deterministic AST scanning with taint-flow tracing — every finding ships with a drop-in remediation patch.

## Workflow

1. **Run the bundled Python AST auditor (stdlib only, zero deps):**
   ```bash
   python3 ./scripts/sast_audit.py "<target-file-or-dir>" --format text
   ```
   (Use `python` on Windows if `python3` is not mapped; pass `--format json` for CI.)
2. **Trace source → sanitizer → sink manually across high-risk paths:**
   - **Sources:** HTTP query/body/headers, CLI args, filenames, webhooks, env vars, DB rows from untrusted writers.
   - **Sinks:** SQL `.execute()`, `subprocess`/`os.system`/`exec`, template renders (SSTI), outbound HTTP clients (SSRF), filesystem joins (path traversal), `pickle`/`yaml.load`/`eval`.
   - **AuthZ check (IDOR/BOLA):** Verify object queries scope to authenticated tenant/owner (`WHERE id = ? AND user_id = ?`).
3. **Verify cryptographic & session hygiene:**
   - Replace MD5/SHA1 with SHA-256 or Argon2id/scrypt for passwords.
   - Enforce JWT algorithm allowlists, expiration checks, and constant-time HMAC comparisons (`hmac.compare_digest`).
   - Block RFC 1918 / loopback / link-local metadata IPs (`169.254.169.254`) on user-controlled URL fetches.
4. **Emit remediation patches:** Supply complete, minimal replacement snippets plus a regression test proving the exploit vector is closed.

## Script Reference

- [sast_audit.py](./scripts/sast_audit.py) — Python AST vulnerability & taint scanner (exits `1` when HIGH/CRITICAL findings exist).

## Validation

Re-run `sast_audit.py` on patched files and confirm `0` CRITICAL/HIGH findings plus passing unit tests.
