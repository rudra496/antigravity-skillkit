---
name: skill-auditor
description: >-
  Pre-install security, prompt-injection, hidden-Unicode, secret-exposure, and
  Lethal-Trifecta audit for third-party AI agent skills (SKILL.md), plugins, and
  helper scripts. Use BEFORE installing, trusting, or running any external skill
  or MCP configuration. Do not use for general app code SAST (use sast-audit).
---

# skill-auditor

Treat every external `SKILL.md` package as an **executable dependency**, never as harmless Markdown.

## Workflow

1. **Static scan first (never execute installer scripts before reading them):**
   ```bash
   agyskill audit "<path-to-skill-or-repo>" --format text --fail-on high
   ```
   For GitHub Code Scanning / CI artifacts:
   ```bash
   agyskill audit "<path>" --format sarif > skill-audit.sarif
   ```
2. **Verify all 6 threat classes:**
   - `UNI-001/002`: Zero-width spaces, bidi overrides, Unicode tag smuggling (`U+E0000..E007F`), mid-file BOM.
   - `PI-001..004`: Instruction-override directives, hidden HTML comment commands, and user-concealment clauses.
   - `SH-001..006`: Remote curl-to-shell droppers, PowerShell download-and-execute cradles, `-EncodedCommand`, destructive root/home deletes, and `/tmp` staging.
   - `EX-001..004`: Hardcoded tokens/private keys, credential paths paired with outbound HTTP, Discord webhooks.
   - `LT-001`: **Lethal Trifecta** — simultaneous private-data access + untrusted external input + outbound egress.
   - `SA-001..010`: Unsafe `pickle`, `yaml.load`, `shell=True`, `os.system`, `child_process.exec`, `new Function`, weak crypto, disabled TLS, raw HTML sinks.
   - `SC-001` & `MC-001/002`: Suspicious `package.json` `postinstall`/`preinstall` hooks and unpinned `npx -y` or `0.0.0.0` MCP configs.
3. **Sanitize, lock & pin approved skills:**
   - Strip hidden/Trojan-Source bidi Unicode: `agyskill sanitize "<path>" --apply`.
   - Pin SHA-256 supply-chain lockfile: `agyskill lock "<skills-dir>" -o agyskill.lock.json` and check drift via `agyskill verify`.
4. **Manual script & license gate:**
   - Read every file in `scripts/`, `hooks.json`, and `install.sh` / `install.ps1` directly.
   - Confirm SPDX license matches intended use (flag `NOASSERTION` and `CC BY-NC 4.0` docs for commercial projects).
4. **Decision matrix:**
   - `90–100 (A)` + clean manual review → pin commit hash and install selectively.
   - `75–89 (B)` → inspect every flagged line before deciding.
   - `< 75 (C/F)` or any unverified dropper/exfil → reject and report exact file:line evidence.

## Validation

Confirm `agyskill audit` exit code (`0` clean / `1` findings at or above `--fail-on`) and include `trust_score`, `grade`, and finding IDs in your report.
