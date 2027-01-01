#!/usr/bin/env python3
"""Zero-dependency Dockerfile & GitHub Actions security auditor (offline)."""
from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import List

SEV_RANK = {"LOW": 1, "MEDIUM": 2, "HIGH": 3, "CRITICAL": 4}
SKIP_DIRS = {".git", "node_modules", "target", ".venv", "venv", "__pycache__"}

UNTRUSTED_EXPR_RE = re.compile(
    r"\$\{\{\s*github\.event\.(?:issue|pull_request|comment|review|discussion)\.(?:title|body|head\.ref)"
)
USES_TAG_RE = re.compile(r"^\s*-?\s*uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)@([^\s#]+)")
SHA40_RE = re.compile(r"^[0-9a-f]{40}$")


@dataclass
class Finding:
    rule_id: str
    severity: str
    file: str
    line: int
    message: str


def audit_workflow(path: Path, rel: str) -> List[Finding]:
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    out: List[Finding] = []

    has_permissions = any(re.match(r"^\s*permissions\s*:", ln) for ln in lines)
    if not has_permissions:
        out.append(Finding("GHA-001", "MEDIUM", rel, 1, "Missing explicit top-level 'permissions:' (defaults may be overly broad)."))

    has_prt = "pull_request_target" in text
    has_head_co = "pull_request.head.sha" in text or "pull_request.head.ref" in text
    if has_prt and has_head_co:
        out.append(Finding("GHA-002", "CRITICAL", rel, 1, "pull_request_target combined with untrusted PR head checkout enables pwn-request RCE."))

    for i, ln in enumerate(lines, start=1):
        if "ci:ignore" in ln:
            continue
        if re.search(r"permissions\s*:\s*write-all", ln):
            out.append(Finding("GHA-003", "HIGH", rel, i, "Overly broad 'permissions: write-all' granted."))
        if UNTRUSTED_EXPR_RE.search(ln):
            out.append(Finding("GHA-004", "HIGH", rel, i, "Untrusted GitHub event expression interpolated directly; route via env: variable."))
        m = USES_TAG_RE.match(ln)
        if m:
            action, ref = m.group(1), m.group(2)
            if ref in ("main", "master", "latest"):
                out.append(Finding("GHA-005", "HIGH", rel, i, f"Action {action}@{ref} tracks mutable branch/latest."))
            elif not SHA40_RE.match(ref) and not action.startswith(("actions/", "dtolnay/")):
                out.append(Finding("GHA-006", "LOW", rel, i, f"Third-party action {action}@{ref} not pinned to a 40-char commit SHA."))
    return out


def audit_dockerfile(path: Path, rel: str) -> List[Finding]:
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    out: List[Finding] = []
    has_user = False

    for i, ln in enumerate(lines, start=1):
        st = ln.strip()
        if not st or st.startswith("#") or "ci:ignore" in st:
            continue
        if re.match(r"^FROM\s+\S+:latest(\s|$)", st, re.I):
            out.append(Finding("DKR-001", "MEDIUM", rel, i, "Base image uses mutable ':latest' tag; pin version or digest."))
        if re.match(r"^USER\s+(?!root(\s|$)|0(\s|$))\S+", st, re.I):
            has_user = True
        if re.match(r"^ENV\s+.*(SECRET|TOKEN|PASSWORD|API_KEY)=", st, re.I):
            out.append(Finding("DKR-002", "HIGH", rel, i, "Potential secret embedded in Dockerfile ENV layer."))
        if re.search(r"chmod\s+777\b", st):
            out.append(Finding("DKR-003", "MEDIUM", rel, i, "World-writable chmod 777 inside container image."))

    if not has_user:
        out.append(Finding("DKR-004", "MEDIUM", rel, 1, "No non-root USER instruction found; container defaults to root."))
    return out


def scan_root(root: Path) -> tuple[int, List[Finding]]:
    findings: List[Finding] = []
    scanned = 0
    if root.is_file():
        name = root.name.lower()
        rel = root.name
        if name.startswith("dockerfile"):
            return 1, audit_dockerfile(root, rel)
        return 1, audit_workflow(root, rel)

    for p in sorted(root.rglob("*")):
        if not p.is_file() or any(part in SKIP_DIRS for part in p.parts):
            continue
        rel = str(p.relative_to(root)).replace("\\", "/")
        low = p.name.lower()
        if low == "dockerfile" or low.startswith("dockerfile.") or low.endswith(".dockerfile"):
            scanned += 1
            findings.extend(audit_dockerfile(p, rel))
        elif ".github/workflows/" in rel and (low.endswith(".yml") or low.endswith(".yaml")):
            scanned += 1
            findings.extend(audit_workflow(p, rel))

    findings.sort(key=lambda f: (-SEV_RANK.get(f.severity, 0), f.file, f.line))
    return scanned, findings


def main() -> int:
    parser = argparse.ArgumentParser(description="Offline Dockerfile & GitHub Actions security auditor.")
    parser.add_argument("target", nargs="?", default=".", type=Path)
    parser.add_argument("--format", choices=["text", "json"], default="text")
    parser.add_argument("--fail-on", choices=["NONE", "LOW", "MEDIUM", "HIGH", "CRITICAL"], default="HIGH")
    args = parser.parse_args()

    scanned, findings = scan_root(args.target)
    if args.format == "json":
        print(json.dumps({"files_scanned": scanned, "findings": [asdict(f) for f in findings]}, indent=2))
    else:
        print(f"ci_audit  files={scanned}  findings={len(findings)}")
        for f in findings:
            print(f"  [{f.severity:<8}] {f.rule_id} {f.file}:{f.line}  {f.message}")

    if args.fail_on != "NONE":
        thr = SEV_RANK[args.fail_on]
        if any(SEV_RANK.get(f.severity, 0) >= thr for f in findings):
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
