#!/usr/bin/env python3
"""Unit tests for all 4 bundled zero-dependency Python scripts (v0.3.0)."""
from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


sast = load_module("sast_audit", ROOT / "skills" / "sast-audit" / "scripts" / "sast_audit.py")
ml = load_module("ml_metrics", ROOT / "skills" / "ml-eval-lab" / "scripts" / "ml_metrics.py")
slop = load_module("slop_check", ROOT / "skills" / "prose-de-slop" / "scripts" / "slop_check.py")
ci = load_module("ci_audit", ROOT / "skills" / "docker-ci-hardener" / "scripts" / "ci_audit.py")


class TestSastAudit(unittest.TestCase):
    def test_detects_vulns_and_two_hop_sqli(self) -> None:
        sample = "\n".join([
            "import os, pickle, hashlib, subprocess, yaml, requests, jwt",
            "def route(user_id, url, fname, cur, tok):",
            "    sql = 'SELECT * FROM users WHERE id = %s' % user_id",
            "    cur.execute(sql)",
            "    os.system('echo ' + user_id)",
            "    subprocess.run('ls', shell=True)",
            "    pickle.loads(b'x')",
            "    yaml.load('a: 1')",
            "    hashlib.md5(b'pw')",
            "    requests.get(url, verify=False)",
            "    jwt.decode(tok, options={'verify_signature': False}, algorithms=['none'])",
            "    return open(fname).read()",
        ])
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "vuln.py"
            p.write_text(sample, encoding="utf-8")
            findings = sast.audit_file(p)
            ids = {f.rule_id for f in findings}
        for expected in (
            "SQLI-001", "CMDI-001", "CMDI-002", "DESER-001", "DESER-002",
            "CRYPTO-001", "SSRF-001", "TLS-001", "JWT-001", "JWT-002", "PATH-001",
        ):
            self.assertIn(expected, ids)
        sarif = json.loads(sast.render_sarif(findings))
        self.assertEqual(sarif["version"], "2.1.0")
        self.assertGreaterEqual(len(sarif["runs"][0]["results"]), 11)

    def test_clean_code_has_no_findings(self) -> None:
        sample = "\n".join([
            "import hashlib, subprocess, yaml",
            "from pathlib import Path",
            "def ok(cur, uid, base, name):",
            "    cur.execute('SELECT id FROM users WHERE id = ?', (uid,))",
            "    subprocess.run(['echo', 'hi'], shell=False, check=True)",
            "    yaml.load('a: 1', Loader=yaml.SafeLoader)",
            "    safe_p = (Path(base) / name).resolve()",
            "    _ = safe_p",
            "    return hashlib.sha256(b'pw').hexdigest()",
        ])
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "clean.py"
            p.write_text(sample, encoding="utf-8")
            self.assertEqual(sast.audit_file(p), [])


class TestMlMetrics(unittest.TestCase):
    def test_perfect_predictions(self) -> None:
        res = ml.evaluate([0, 0, 0, 1, 1, 1], [0.05, 0.1, 0.2, 0.8, 0.9, 0.95], n_boot=100)
        self.assertEqual(res["roc_auc"], 1.0)
        self.assertEqual(res["pr_auc"], 1.0)
        self.assertEqual(res["f1"], 1.0)
        self.assertLess(res["brier"], 0.03)
        self.assertLess(res["ece"], 0.12)

    def test_ties_and_bootstrap_deterministic(self) -> None:
        yt = [0, 1, 0, 1, 0, 1]
        yp = [0.5, 0.5, 0.5, 0.5, 0.5, 0.5]
        r1 = ml.evaluate(yt, yp, n_boot=100, seed=7)
        r2 = ml.evaluate(yt, yp, n_boot=100, seed=7)
        self.assertEqual(r1["roc_auc"], 0.5)
        self.assertEqual(r1["roc_auc_ci95"], r2["roc_auc_ci95"])


class TestSlopCheck(unittest.TestCase):
    def test_flags_slop_and_passes_clean_prose(self) -> None:
        bad = "In today's fast-paced world, let's delve into this game-changing paradigm shift! It's not just a tool, it's revolutionary. Moreover, seamlessly leverage it.\u200b"
        good = "We measured latency across 96 prompts. Median query time stayed under 0.1 ms, and all 18 out-of-domain queries abstained cleanly."
        rb = slop.analyze(bad)
        rg = slop.analyze(good)
        self.assertEqual(rb["verdict"], "SLOPPY")
        self.assertGreaterEqual(rb["slop_terms"], 4)
        self.assertEqual(rb["invisible_chars"], 1)
        self.assertEqual(rg["verdict"], "CLEAN")
        self.assertEqual(rg["score"], 100.0)


class TestCiAudit(unittest.TestCase):
    def test_detects_workflow_and_dockerfile_issues(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            wf = root / ".github" / "workflows"
            wf.mkdir(parents=True)
            (wf / "bad.yml").write_text(
                "on: pull_request_target\npermissions: write-all\njobs:\n  b:\n    steps:\n      - uses: foo/bar@main\n      - run: echo ${{ github.event.pull_request.head.sha }}\n",
                encoding="utf-8",
            )
            (root / "Dockerfile").write_text(
                "FROM python:latest\nENV API_KEY=demo123\nRUN chmod 777 /app\n",
                encoding="utf-8",
            )
            _, findings = ci.scan_root(root)
            ids = {f.rule_id for f in findings}
        for exp in ("GHA-002", "GHA-003", "GHA-005", "DKR-001", "DKR-002", "DKR-003", "DKR-004"):
            self.assertIn(exp, ids)


if __name__ == "__main__":
    unittest.main()
