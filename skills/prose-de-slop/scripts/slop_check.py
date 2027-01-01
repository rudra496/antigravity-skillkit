#!/usr/bin/env python3
"""Zero-dependency prose de-slop & AI-fingerprint linter (offline)."""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Dict, List

SLOP_PHRASES = [
    "in today's fast-paced world",
    "in today’s fast-paced world",
    "it is worth noting",
    "it's worth noting",
    "game-changing",
    "game changer",
    "paradigm shift",
    "unlock your full potential",
    "elevate your",
    "cutting-edge",
    "revolutionary",
    "seamlessly",
    "delve into",
    "delve",
    "tapestry",
    "testament to",
    "realm of",
    "ever-evolving landscape",
    "navigate the complexities",
    "leverage",
    "holistic approach",
    "synergy",
    "in conclusion",
    "moreover",
    "furthermore",
    "embark on a journey",
    "foster",
    "underscore the importance",
    "pivotal role",
    "beacon of",
]

CONTRAST_RE = re.compile(r"\b(?:it's|it is)\s+not\s+just\s+[^.,;]{1,50},?\s+(?:it's|it is)\b", re.I)
SMART_CHARS = ("\u201c", "\u201d", "\u2018", "\u2019", "\u2026")
INVISIBLE_CHARS = ("\u200b", "\u200c", "\u200d", "\u2060", "\ufeff")


def strip_code_blocks(text: str) -> str:
    return re.sub(r"```[\s\S]*?```", " ", text)


def analyze(text: str) -> Dict[str, object]:
    prose = strip_code_blocks(text)
    lower = prose.lower()
    hits: List[Dict[str, object]] = []
    slop_count = 0
    for phrase in SLOP_PHRASES:
        pattern = r"\b" + re.escape(phrase) + r"\b"
        count = len(re.findall(pattern, lower))
        if count:
            hits.append({"phrase": phrase, "count": count})
            slop_count += count

    contrast_hits = len(CONTRAST_RE.findall(prose))
    smart_count = sum(prose.count(ch) for ch in SMART_CHARS)
    inv_count = sum(text.count(ch) for ch in INVISIBLE_CHARS)
    em_dashes = prose.count("—")

    words = re.findall(r"[A-Za-z0-9']+", prose)
    word_count = len(words)
    sentences = [s.strip() for s in re.split(r"[.!?]+", prose) if s.strip()]
    sent_lens = [len(s.split()) for s in sentences] or [0]
    avg_len = sum(sent_lens) / len(sent_lens)
    variance = sum((x - avg_len) ** 2 for x in sent_lens) / len(sent_lens)
    burstiness_std = variance ** 0.5

    # Score penalizes density (per 100 words), contrast formulas, and hidden chars
    density = (slop_count / max(1, word_count)) * 100.0
    penalty = (
        density * 8.0
        + contrast_hits * 12.0
        + inv_count * 10.0
        + max(0, em_dashes - 3) * 2.0
        + (smart_count * 0.5)
    )
    score = round(max(0.0, min(100.0, 100.0 - penalty)), 1)
    verdict = "CLEAN" if score >= 85 else ("REVIEW" if score >= 70 else "SLOPPY")

    return {
        "score": score,
        "verdict": verdict,
        "words": word_count,
        "sentences": len(sentences),
        "avg_sentence_words": round(avg_len, 1),
        "burstiness_std": round(burstiness_std, 1),
        "slop_terms": slop_count,
        "contrast_cliches": contrast_hits,
        "em_dashes": em_dashes,
        "smart_chars": smart_count,
        "invisible_chars": inv_count,
        "hits": hits,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Offline prose de-slop scorer.")
    parser.add_argument("input", nargs="?", default="-", help="File path or '-' for stdin.")
    parser.add_argument("--min-score", type=float, default=70.0)
    parser.add_argument("--format", choices=["text", "json"], default="text")
    args = parser.parse_args()

    raw = sys.stdin.read() if args.input == "-" else Path(args.input).read_text(encoding="utf-8")
    res = analyze(raw)
    if args.format == "json":
        print(json.dumps(res, indent=2))
    else:
        print(f"slop_check  score={res['score']}/100 ({res['verdict']})  words={res['words']}  avg_sent={res['avg_sentence_words']}  std={res['burstiness_std']}")
        print(f"  slop={res['slop_terms']}  contrast={res['contrast_cliches']}  em_dash={res['em_dashes']}  smart={res['smart_chars']}  invisible={res['invisible_chars']}")
        for h in res["hits"]:
            print(f"  - {h['phrase']} ({h['count']}x)")
    return 0 if float(res["score"]) >= args.min_score else 1


if __name__ == "__main__":
    sys.exit(main())
