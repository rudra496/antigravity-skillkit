#!/usr/bin/env python3
"""Zero-dependency Python AST SAST & multi-hop taint auditor (v0.2.0).

Detects: SQL injection (incl. tainted variable hop & % formatting),
command injection (os.system / shell=True), insecure deserialization
(pickle / unsafe yaml.load), eval/exec, weak hashing (md5/sha1),
TLS certificate verification disabled, weak JWT config, path traversal hints, potential SSRF,
hardcoded secrets, and insecure temp files. Supports text, JSON & SARIF 2.1.0.
"""
from __future__ import annotations

import argparse
import ast
import json
import re
import sys
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Dict, List, Set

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
        self.dynamic_sql_vars: Set[str] = set()
        self.path_validated: Set[str] = set()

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

    def _is_dynamic_sql_expr(self, node: ast.AST) -> bool:
        if isinstance(node, ast.JoinedStr):
            return True
        if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Add, ast.Mod)):
            return True
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr == "format":
            return True
        return False

    def visit_FunctionDef(self, node: ast.FunctionDef) -> None:
        saved_t = set(self.tainted)
        saved_s = set(self.dynamic_sql_vars)
        saved_p = set(self.path_validated)
        for arg in list(node.args.args) + list(node.args.kwonlyargs):
            self.tainted.add(arg.arg)
        self.generic_visit(node)
        self.tainted, self.dynamic_sql_vars, self.path_validated = saved_t, saved_s, saved_p

    visit_AsyncFunctionDef = visit_FunctionDef

    def visit_Assign(self, node: ast.Assign) -> None:
        is_t = self._expr_tainted(node.value)
        is_dyn_sql = self._is_dynamic_sql_expr(node.value) and self._expr_tainted(node.value)
        is_resolved = isinstance(node.value, ast.Call) and isinstance(node.value.func, ast.Attribute) and node.value.func.attr == "resolve"
        for tgt in node.targets:
            if isinstance(tgt, ast.Name):
                if is_t:
                    self.tainted.add(tgt.id)
                if is_dyn_sql:
                    self.dynamic_sql_vars.add(tgt.id)
                if is_resolved:
                    self.path_validated.add(tgt.id)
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

    def visit_Dict(self, node: ast.Dict) -> None:
        for k, v in zip(node.keys, node.values):
            if (
                isinstance(k, ast.Constant)
                and k.value == "verify_signature"
                and isinstance(v, ast.Constant)
                and v.value is False
            ):
                self._add(
                    "JWT-001",
                    "CRITICAL",
                    "Weak JWT Verification",
                    k.lineno,
                    "JWT verify_signature disabled in options dictionary.",
                    "Always keep verify_signature=True and pin an explicit algorithm allowlist.",
                )
        self.generic_visit(node)

    def visit_Call(self, node: ast.Call) -> None:
        func = node.func

        # 1. SQL injection (direct expression OR 2-hop tainted variable)
        if isinstance(func, ast.Attribute) and func.attr in ("execute", "executemany") and node.args:
            arg0 = node.args[0]
            hop_hit = isinstance(arg0, ast.Name) and arg0.id in self.dynamic_sql_vars
            if self._is_dynamic_sql_expr(arg0) or hop_hit:
                self._add(
                    "SQLI-001",
                    "CRITICAL",
                    "SQL Injection",
                    node.lineno,
                    "Dynamic SQL string construction passed to execute().",
                    "Use parameterized queries: cursor.execute('SELECT ... WHERE id = ?', (user_id,))",
                )

        # 2. Module.attr checks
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
                    kw.arg == "Loader" and "SafeLoader" in ast.unparse(kw.value)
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
                non_sec = any(
                    kw.arg == "usedforsecurity"
                    and isinstance(kw.value, ast.Constant)
                    and kw.value.value is False
                    for kw in node.keywords
                )
                if not non_sec:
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
                for kw in node.keywords:
                    if kw.arg == "verify" and isinstance(kw.value, ast.Constant) and kw.value.value is False:
                        self._add(
                            "TLS-001",
                            "HIGH",
                            "Disabled TLS Verification",
                            node.lineno,
                            f"requests.{attr}() disables TLS certificate verification.",
                            "Enable TLS verification and supply a valid CA bundle if needed.",
                        )
            elif mod == "jwt" and attr == "decode":
                for kw in node.keywords:
                    if kw.arg == "algorithms" and "none" in ast.unparse(kw.value).lower():
                        self._add(
                            "JWT-002",
                            "CRITICAL",
                            "Weak JWT Algorithm",
                            node.lineno,
                            "JWT decode allows algorithm 'none'.",
                            "Restrict algorithms strictly to strong asymmetric/HMAC schemes (e.g. ['RS256']).",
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

        # 5. Path traversal heuristic: open(tainted_unvalidated)
        if isinstance(func, ast.Name) and func.id == "open" and node.args:
            arg0 = node.args[0]
            if (
                isinstance(arg0, ast.Name)
                and arg0.id in self.tainted
                and arg0.id not in self.path_validated
            ):
                self._add(
                    "PATH-001",
                    "MEDIUM",
                    "Potential Path Traversal",
                    node.lineno,
                    "open() consumes a tainted path variable without prior resolve() boundary check.",
                    "Resolve path and assert target.is_relative_to(allowed_base).",
                )

        # 6. tempfile.mktemp()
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


def render_sarif(findings: List[Finding]) -> str:
    seen: Dict[str, dict] = {}
    results = []
    for f in findings:
        level = "error" if f.severity in ("CRITICAL", "HIGH") else ("warning" if f.severity == "MEDIUM" else "note")
        if f.rule_id not in seen:
            seen[f.rule_id] = {
                "id": f.rule_id,
                "name": f.category,
                "shortDescription": {"text": f.message},
                "defaultConfiguration": {"level": level},
            }
        results.append({
            "ruleId": f.rule_id,
            "level": level,
            "message": {"text": f"{f.message} Fix: {f.remediation}"},
            "locations": [{
                "physicalLocation": {
                    "artifactLocation": {"uri": f.file},
                    "region": {"startLine": max(1, f.line)},
                }
            }],
        })
    return json.dumps({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {"name": "sast_audit.py", "version": "0.2.0", "rules": list(seen.values())}},
            "results": results,
        }],
    }, indent=2)


def collect_python_files(target: Path) -> List[Path]:
    if target.is_file():
        return [target] if target.suffix == ".py" else []
    return [p for p in sorted(target.rglob("*.py")) if not any(part in SKIP_DIRS for part in p.parts)]


def main() -> int:
    parser = argparse.ArgumentParser(description="Zero-dependency Python AST SAST auditor (v0.2.0).")
    parser.add_argument("target", type=Path, help="Python file or directory to scan.")
    parser.add_argument("--format", choices=["text", "json", "sarif"], default="text")
    parser.add_argument("--fail-on", choices=["NONE", "LOW", "MEDIUM", "HIGH", "CRITICAL"], default="HIGH")
    args = parser.parse_args()

    files = collect_python_files(args.target)
    findings: List[Finding] = []
    for f in files:
        findings.extend(audit_file(f))
    findings.sort(key=lambda x: (-SEVERITY_RANK.get(x.severity, 0), x.file, x.line))

    if args.format == "json":
        print(json.dumps({"files_scanned": len(files), "findings": [asdict(f) for f in findings]}, indent=2))
    elif args.format == "sarif":
        print(render_sarif(findings))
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
