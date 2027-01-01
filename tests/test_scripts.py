#!/usr/bin/env python3
"""Unit tests for bundled Python scripts (sast_audit.py and ml_metrics.py)."""
from __future__ import annotations

import importlib.util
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


class TestSastAudit(unittest.TestCase):
    def test_detects_vulns(self) -> None:
        sample = "\n".join([
            "import os, pickle, hashlib, subprocess, yaml, requests",
            "def route(user_id, url, cur):",
            "    cur.execute(f'SELECT * FROM users WHERE id = {user_id}')",
            "    os.system('echo ' + user_id)",
            "    subprocess.run('ls', shell=True)",
            "    pickle.loads(b'x')",
            "    yaml.load('a: 1')",
            "    hashlib.md5(b'pw')",
            "    requests.get(url)",
        ])
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "vuln.py"
            p.write_text(sample, encoding="utf-8")
            ids = {f.rule_id for f in sast.audit_file(p)}
        for expected in ("SQLI-001", "CMDI-001", "CMDI-002", "DESER-001", "DESER-002", "CRYPTO-001", "SSRF-001"):
            self.assertIn(expected, ids)

    def test_clean_code_has_no_findings(self) -> None:
        sample = "\n".join([
            "import hashlib, subprocess, yaml",
            "def ok(cur, uid):",
            "    cur.execute('SELECT id FROM users WHERE id = ?', (uid,))",
            "    subprocess.run(['echo', 'hi'], shell=False, check=True)",
            "    yaml.load('a: 1', Loader=yaml.SafeLoader)",
            "    return hashlib.sha256(b'pw').hexdigest()",
        ])
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "clean.py"
            p.write_text(sample, encoding="utf-8")
            findings = sast.audit_file(p)
        self.assertEqual(findings, [])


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


if __name__ == "__main__":
    unittest.main()
