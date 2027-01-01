# Security Policy

## Reporting a Vulnerability

If you discover a bypass in `agyskill audit`, `scripts/guard_hook.js`, or `skills/sast-audit/scripts/sast_audit.py`:
- **Do not** open a public issue containing weaponized exploit payloads.
- Report privately via GitHub Security Advisories on this repository (or email the maintainer listed on GitHub profile `rudra496`).
- Include: affected version/commit, minimal benign reproduction input, expected vs actual output, and severity assessment.

## Design Boundaries

- `agyskill` performs **100% offline static analysis** — zero network requests, zero telemetry, zero dynamic code execution.
- `scripts/guard_hook.js` exits `0` with `{"decision": "force_ask"}` on parse errors so Antigravity's fail-open user-hook contract never silently disables the guard.
- Regex-based static checks complement — and do **not** replace — sandboxing, manual code review, and least-privilege credentials.
