#!/usr/bin/env python3
"""Zero-dependency Python AST SAST & lightweight taint auditor.

Detects: SQL injection, command injection (os.system / shell=True),
insecure deserialization (pickle / unsafe yaml.load), eval/exec,
weak hashing (md5/sha1), potential SSRF, hardcoded secrets, and
tainted argument flow into risky sinks.
"""
from __future__ import annotations

import argparse
import ast
import json
import re
import sys
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import List, Set

SECRET_RE = re.compile(
    r"(AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{22,}|"
    r"sk-ant-[A-Za-z0-9\-_]{20,}|sk-[A-Za-z0-9]{32,}|AIza[0-9A-Za-z\-_]{35})"
)
SKIP_DIRS = {".git", "__pycache__", ".venv", "venv", "node_modules", "target", "dist", "build"}
SEVERITY_RANK = {"LOW": 1, "MEDIUM": 2, "HIGH": 3, "CRITICAL": 4}


@dataclass
class Finding:
    rule_id: str
    severity: str
    category: str
    file: str
    line: int
    message: str
    snippet: str
    remediation: str


class ASTSecurityVisitor(ast.NodeVisitor):
    def __init__(self, file_path: str, source: str) -> None:
        self.file_path = file_path
        self.lines = source.splitlines()
        self.findings: List[Finding] = []
        self.tainted: Set[str] = set()

    def _snippet(self, lineno: int) -> str:
        return self.lines[lineno - 1].strip()[:140] if 1 <= lineno <= len(self.lines) else ""

    def _ignored(self, lineno: int) -> bool:
        return "sast:ignore" in self._snippet(lineno)

    def _add(self, rule_id: str, severity: str, category: str, line: int, message: str, remediation: str) -> None:
        if self._ignored(line):
            return
        self.findings.append(
            Finding(
                rule_id=rule_id,
                severity=severity,
                category=category,
                file=self.file_path,
                line=line,
                message=message,
                snippet=self._snippet(line),
                remediation=remediation,
            )
        )

    def _expr_tainted(self, node: ast.AST) -> bool:
        return any(isinstance(n, ast.Name) and n.id in self.tainted for n in ast.walk(node))

    def visit_FunctionDef(self, node: ast.FunctionDef) -> None:
        saved = set(self.tainted)
        for arg in list(node.args.args) + list(node.args.kwonlyargs):
            self.tainted.add(arg.arg)
        self.generic_visit(node)
        self.tainted = saved

    visit_AsyncFunctionDef = visit_FunctionDef

    def visit_Assign(self, node: ast.Assign) -> None:
        if self._expr_tainted(node.value):
            for tgt in node.targets:
                if isinstance(tgt, ast.Name):
                    self.tainted.add(tgt.id)
        self.generic_visit(node)

    def visit_Constant(self, node: ast.Constant) -> None:
        if isinstance(node.value, str) and SECRET_RE.search(node.value):
            self._add(
                "SEC-001",
                "CRITICAL",
                "Hardcoded Secret",
                node.lineno,
                "String literal matches a known API key or access token pattern.",
                "Move credential to environment variables or a secret manager and rotate the key.",
            )

    def visit_Call(self, node: ast.Call) -> None:
        func = node.func
        # 1. SQL injection via dynamic execute()
        if isinstance(func, ast.Attribute) and func.attr in ("execute", "executemany"):
            if node.args:
                arg0 = node.args[0]
                is_dynamic = isinstance(arg0, (ast.JoinedStr, ast.BinOp)) or (
                    isinstance(arg0, ast.Call)
                    and isinstance(arg0.func, ast.Attribute)
                    and arg0.func.attr == "format"
                )
                if is_dynamic:
                    self._add(
                        "SQLI-001",
                        "CRITICAL",
                        "SQL Injection",
                        node.lineno,
                        "Dynamic SQL string construction passed to execute().",
                        "Use parameterized queries: cursor.execute('SELECT ... WHERE id = ?', (user_id,))",
                    )

        # 2. os.system()
        if isinstance(func, ast.Attribute) and isinstance(func.value, ast.Name):
            mod, attr = func.value.id, func.attr
            if mod == "os" and attr == "system":
                self._add(
                    "CMDI-001",
                    "HIGH",
                    "Command Injection",
                    node.lineno,
                    "Direct os.system invocation uses a shell.",
                    "Replace with subprocess.run([cmd, arg], shell=False, check=True).",
                )
            elif mod == "pickle" and attr in ("load", "loads"):
                self._add(
                    "DESER-001",
                    "CRITICAL",
                    "Insecure Deserialization",
                    node.lineno,
                    f"pickle.{attr}() executes arbitrary code on untrusted input.",
                    "Use json.loads() or a schema-validated format.",
                )
            elif mod == "yaml" and attr == "load":
                has_safe = any(
                    kw.arg == "Loader"
                    and "SafeLoader" in ast.unparse(kw.value)
                    for kw in node.keywords
                )
                if not has_safe:
                    self._add(
                        "DESER-002",
                        "HIGH",
                        "Unsafe YAML Load",
                        node.lineno,
                        "yaml.load() called without SafeLoader.",
                        "Replace with yaml.safe_load(stream).",
                    )
            elif mod == "hashlib" and attr in ("md5", "sha1"):
                usedforsecurity_false = any(
                    kw.arg == "usedforsecurity"
                    and isinstance(kw.value, ast.Constant)
                    and kw.value.value is False
                    for kw in node.keywords
                )
                if not usedforsecurity_false:
                    self._add(
                        "CRYPTO-001",
                        "MEDIUM",
                        "Weak Cryptography",
                        node.lineno,
                        f"hashlib.{attr}() is cryptographically broken for security checks.",
                        "Use hashlib.sha256() (or Argon2id/scrypt for passwords).",
                    )
            elif mod == "requests" and attr in ("get", "post", "put", "delete", "head"):
                if node.args and self._expr_tainted(node.args[0]) and not isinstance(node.args[0], ast.Constant):
                    self._add(
                        "SSRF-001",
                        "MEDIUM",
                        "Potential SSRF",
                        node.lineno,
                        f"requests.{attr}() receives a tainted URL variable.",
                        "Validate scheme/host against an allowlist and block private/loopback/metadata IPs.",
                    )

        # 3. subprocess.*(..., shell=True)
        if isinstance(func, ast.Attribute) and func.attr in ("run", "Popen", "call", "check_output", "check_call"):
            for kw in node.keywords:
                if kw.arg == "shell" and isinstance(kw.value, ast.Constant) and kw.value.value is True:
                    self._add(
                        "CMDI-002",
                        "HIGH",
                        "Command Injection",
                        node.lineno,
                        f"subprocess.{func.attr}() invoked with shell=True.",
                        "Pass an argument list with shell=False.",
                    )

        # 4. eval() / exec()
        if isinstance(func, ast.Name) and func.id in ("eval", "exec"):
            self._add(
                "CODE-001",
                "HIGH",
                "Dynamic Code Execution",
                node.lineno,
                f"Direct call to {func.id}() can execute arbitrary Python code.",
                "Use ast.literal_eval() for literals or explicit dispatch tables.",
            )

        # 5. tempfile.mktemp()
        if isinstance(func, ast.Attribute) and func.attr == "mktemp":
            self._add(
                "RACE-001",
                "MEDIUM",
                "Insecure Temp File",
                node.lineno,
                "mktemp() has a TOCTOU race condition.",
                "Use tempfile.NamedTemporaryFile() or tempfile.mkstemp().",
            )

        self.generic_visit(node)


def audit_file(path: Path) -> List[Finding]:
    try:
        source = path.read_text(encoding="utf-8", errors="replace")
        tree = ast.parse(source, filename=str(path))
    except SyntaxError as exc:
        return [
            Finding(
                rule_id="SYN-001",
                severity="LOW",
                category="Syntax Error",
                file=str(path).replace("\\", "/"),
                line=exc.lineno or 0,
                message=str(exc),
                snippet="",
                remediation="Fix Python syntax before security auditing.",
            )
        ]
    visitor = ASTSecurityVisitor(str(path).replace("\\", "/"), source)
    visitor.visit(tree)
    return visitor.findings


def collect_python_files(target: Path) -> List[Path]:
    if target.is_file():
        return [target] if target.suffix == ".py" else []
    files: List[Path] = []
    for p in sorted(target.rglob("*.py")):
        if not any(part in SKIP_DIRS for part in p.parts):
            files.append(p)
    return files


def main() -> int:
    parser = argparse.ArgumentParser(description="Zero-dependency Python AST SAST auditor.")
    parser.add_argument("target", type=Path, help="Python file or directory to scan.")
    parser.add_argument("--format", choices=["text", "json"], default="text")
    parser.add_argument("--fail-on", choices=["NONE", "LOW", "MEDIUM", "HIGH", "CRITICAL"], default="HIGH")
    args = parser.parse_args()

    files = collect_python_files(args.target)
    findings: List[Finding] = []
    for f in files:
        findings.extend(audit_file(f))
    findings.sort(key=lambda x: (-SEVERITY_RANK.get(x.severity, 0), x.file, x.line))

    if args.format == "json":
        print(json.dumps({"files_scanned": len(files), "findings": [asdict(f) for f in findings]}, indent=2))
    else:
        print(f"sast_audit  files={len(files)}  findings={len(findings)}")
        for f in findings:
            print(f"  [{f.severity:<8}] {f.rule_id} {f.file}:{f.line}  {f.message}")
            if f.snippet:
                print(f"             {f.snippet}")
            print(f"             fix: {f.remediation}")

    if args.fail_on != "NONE":
        threshold = SEVERITY_RANK[args.fail_on]
        if any(SEVERITY_RANK.get(f.severity, 0) >= threshold for f in findings):
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
