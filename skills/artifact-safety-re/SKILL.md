---
name: artifact-safety-re
description: >-
  Authorized static triage and supply-chain inspection for compiled binaries,
  packages, APKs, WASM, Electron ASARs, wheels, and obfuscated JS bundles
  (hashes, metadata, imports, certificates, strings, SBOM, YARA). Use strictly
  on owned or authorized artifacts for security review, debugging, or
  interoperability — never to bypass license controls or Terms of Service.
---

# artifact-safety-re

Inspect shipped artifacts statically from cheapest metadata outward before running any dynamic analysis.

## Scope Guardrail

Only inspect software, binaries, or packages that you **own, maintain, or have explicit authorization to analyze**. Do **not** extract credentials/OAuth tokens, defeat DRM/access controls, or violate vendor Terms of Service.

## Workflow

1. **Identify & hash (immutable evidence):** Record file path, byte size, SHA-256 hash, container format, architecture, and compiler/packer signature (`file`, `Get-FileHash`, or `rea` MCP `inspect_artifact`).
2. **Metadata & supply-chain surface:**
   - Inspect imports, exports, dynamic libraries, code-signing certificates, hardening flags (`ASLR`, `DEP`, `CFG`, `PIE`, `RELRO`), and embedded manifest/SBOM entries.
   - Check package archives (`.whl`, `.nupkg`, `.asar`, `.apk`, `.vsix`) for unexpected install hooks, postinstall scripts, or obfuscated payloads.
3. **Strings & indicator extraction:** Extract ASCII/UTF-16 strings, URLs, domains, registry keys, IPC endpoints, and YARA matches; separate benign SDK strings from suspicious behavior.
4. **Targeted deep dive (if authorized):** Decompile/inspect only the specific entrypoint, parser, or IPC boundary tied to the question (e.g., via Ghidra, JADX, Rizin, WABT, or `rea` CLI/MCP).
5. **Document findings cleanly:** Tie every claim to exact offset, symbol, hash, or tool output; label inferences separately from verified facts.

## Validation

Confirm SHA-256 digest matches the inspected artifact and verify dynamic analysis (if any) ran strictly in an isolated sandbox.
