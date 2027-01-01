#!/usr/bin/env python3
"""Verify every local Markdown/HTML image and file link in README.md resolves."""
from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
readme = (ROOT / "README.md").read_text(encoding="utf-8")
targets = sorted(set(re.findall(r'(?:src="|\]\()([^"#)]+)', readme)))
missing = [
    t for t in targets
    if not t.startswith(("http://", "https://", "mailto:")) and not (ROOT / t).exists()
]
if missing:
    print("Missing README targets:", missing)
    sys.exit(1)
print(f"README local links verified: OK ({len([t for t in targets if not t.startswith(('http://','https://','mailto:'))])} local targets)")
