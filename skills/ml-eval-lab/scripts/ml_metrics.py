#!/usr/bin/env python3
"""Zero-dependency binary ML evaluation & calibration metrics CLI.

Computes: Accuracy, Precision, Recall, F1, Specificity, LogLoss, Brier Score,
ECE (Expected Calibration Error), ROC-AUC (Mann-Whitney), PR-AUC (stepwise AP),
and deterministic percentile bootstrap 95% CI for ROC-AUC and F1.
"""
from __future__ import annotations

import argparse
import csv
import json
import math
import random
import sys
from pathlib import Path
from typing import Dict, List, Tuple


def clamp_prob(p: float) -> float:
    return min(1.0 - 1e-15, max(1e-15, p))


def confusion(y_true: List[int], y_prob: List[float], threshold: float) -> Tuple[int, int, int, int]:
    tp = fp = tn = fn = 0
    for y, p in zip(y_true, y_prob):
        pred = 1 if p >= threshold else 0
        if y == 1 and pred == 1:
            tp += 1
        elif y == 0 and pred == 1:
            fp += 1
        elif y == 0 and pred == 0:
            tn += 1
        else:
            fn += 1
    return tp, fp, tn, fn


def f1_score(y_true: List[int], y_prob: List[float], threshold: float) -> float:
    tp, fp, _, fn = confusion(y_true, y_prob, threshold)
    denom = 2 * tp + fp + fn
    return (2 * tp / denom) if denom > 0 else 0.0


def roc_auc(y_true: List[int], y_prob: List[float]) -> float:
    pos = [p for y, p in zip(y_true, y_prob) if y == 1]
    neg = [p for y, p in zip(y_true, y_prob) if y == 0]
    if not pos or not neg:
        return 0.5
    # Rank-based exact Mann-Whitney U with average ranks for ties
    pairs = sorted(((p, y) for y, p in zip(y_true, y_prob)), key=lambda x: x[0])
    n = len(pairs)
    rank_sum_pos = 0.0
    i = 0
    while i < n:
        j = i
        while j + 1 < n and pairs[j + 1][0] == pairs[i][0]:
            j += 1
        avg_rank = (i + j) / 2.0 + 1.0
        for k in range(i, j + 1):
            if pairs[k][1] == 1:
                rank_sum_pos += avg_rank
        i = j + 1
    np_ = float(len(pos))
    nn_ = float(len(neg))
    u = rank_sum_pos - np_ * (np_ + 1.0) / 2.0
    return u / (np_ * nn_)


def pr_auc(y_true: List[int], y_prob: List[float]) -> float:
    total_pos = sum(y_true)
    if total_pos == 0:
        return 0.0
    pairs = sorted(zip(y_prob, y_true), key=lambda x: -x[0])
    tp = fp = 0
    ap = 0.0
    for _, y in pairs:
        if y == 1:
            tp += 1
            ap += tp / (tp + fp)
        else:
            fp += 1
    return ap / total_pos


def brier_score(y_true: List[int], y_prob: List[float]) -> float:
    n = len(y_true)
    return sum((p - y) ** 2 for y, p in zip(y_true, y_prob)) / n if n else 0.0


def log_loss(y_true: List[int], y_prob: List[float]) -> float:
    n = len(y_true)
    if not n:
        return 0.0
    total = 0.0
    for y, p in zip(y_true, y_prob):
        cp = clamp_prob(p)
        total += -(y * math.log(cp) + (1 - y) * math.log(1.0 - cp))
    return total / n


def expected_calibration_error(y_true: List[int], y_prob: List[float], bins: int = 10) -> float:
    n = len(y_true)
    if not n:
        return 0.0
    ece = 0.0
    for b in range(bins):
        lo = b / bins
        hi = (b + 1) / bins
        idxs = [
            i for i, p in enumerate(y_prob)
            if (lo <= p < hi) or (b == bins - 1 and p == 1.0)
        ]
        if not idxs:
            continue
        conf = sum(y_prob[i] for i in idxs) / len(idxs)
        acc = sum(y_true[i] for i in idxs) / len(idxs)
        ece += (len(idxs) / n) * abs(acc - conf)
    return ece


def bootstrap_ci(
    y_true: List[int],
    y_prob: List[float],
    fn,
    n_boot: int = 400,
    seed: int = 42,
) -> Tuple[float, float]:
    n = len(y_true)
    if n < 2 or n_boot <= 0:
        val = fn(y_true, y_prob)
        return val, val
    rng = random.Random(seed)
    samples: List[float] = []
    for _ in range(n_boot):
        idxs = [rng.randrange(n) for _ in range(n)]
        yt = [y_true[i] for i in idxs]
        yp = [y_prob[i] for i in idxs]
        if len(set(yt)) < 2:
            continue
        samples.append(fn(yt, yp))
    if not samples:
        val = fn(y_true, y_prob)
        return val, val
    samples.sort()
    lo = samples[int(0.025 * (len(samples) - 1))]
    hi = samples[int(0.975 * (len(samples) - 1))]
    return lo, hi


def evaluate(
    y_true: List[int],
    y_prob: List[float],
    threshold: float = 0.5,
    bins: int = 10,
    n_boot: int = 400,
    seed: int = 42,
) -> Dict[str, object]:
    if not y_true or len(y_true) != len(y_prob):
        raise ValueError("y_true and y_prob must be non-empty lists of equal length.")
    tp, fp, tn, fn = confusion(y_true, y_prob, threshold)
    n = len(y_true)
    prec = tp / (tp + fp) if (tp + fp) else 0.0
    rec = tp / (tp + fn) if (tp + fn) else 0.0
    spec = tn / (tn + fp) if (tn + fp) else 0.0
    f1 = f1_score(y_true, y_prob, threshold)
    auc = roc_auc(y_true, y_prob)
    ap = pr_auc(y_true, y_prob)
    brier = brier_score(y_true, y_prob)
    ll = log_loss(y_true, y_prob)
    ece = expected_calibration_error(y_true, y_prob, bins=bins)
    auc_lo, auc_hi = bootstrap_ci(y_true, y_prob, roc_auc, n_boot=n_boot, seed=seed)
    f1_lo, f1_hi = bootstrap_ci(
        y_true, y_prob, lambda yt, yp: f1_score(yt, yp, threshold), n_boot=n_boot, seed=seed
    )
    return {
        "n": n,
        "positives": sum(y_true),
        "prevalence": round(sum(y_true) / n, 4),
        "threshold": threshold,
        "accuracy": round((tp + tn) / n, 4),
        "precision": round(prec, 4),
        "recall": round(rec, 4),
        "specificity": round(spec, 4),
        "f1": round(f1, 4),
        "f1_ci95": [round(f1_lo, 4), round(f1_hi, 4)],
        "roc_auc": round(auc, 4),
        "roc_auc_ci95": [round(auc_lo, 4), round(auc_hi, 4)],
        "pr_auc": round(ap, 4),
        "brier": round(brier, 4),
        "log_loss": round(ll, 4),
        "ece": round(ece, 4),
        "confusion": {"tp": tp, "fp": fp, "tn": tn, "fn": fn},
    }


def load_csv(path: Path, label_col: str, prob_col: str) -> Tuple[List[int], List[float]]:
    yt: List[int] = []
    yp: List[float] = []
    with path.open("r", encoding="utf-8", newline="") as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            y = int(float(row[label_col]))
            p = float(row[prob_col])
            if y not in (0, 1):
                raise ValueError(f"Expected binary label 0/1, got {y}")
            if not (0.0 <= p <= 1.0):
                raise ValueError(f"Expected probability in [0,1], got {p}")
            yt.append(y)
            yp.append(p)
    return yt, yp


def main() -> int:
    parser = argparse.ArgumentParser(description="Zero-dependency binary ML metrics & calibration CLI.")
    parser.add_argument("csv_path", type=Path)
    parser.add_argument("--label", default="y_true")
    parser.add_argument("--prob", default="y_prob")
    parser.add_argument("--threshold", type=float, default=0.5)
    parser.add_argument("--bins", type=int, default=10)
    parser.add_argument("--boot", type=int, default=400)
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--format", choices=["text", "json"], default="text")
    args = parser.parse_args()

    yt, yp = load_csv(args.csv_path, args.label, args.prob)
    res = evaluate(yt, yp, threshold=args.threshold, bins=args.bins, n_boot=args.boot, seed=args.seed)

    if args.format == "json":
        print(json.dumps(res, indent=2))
    else:
        print(f"ml_metrics  n={res['n']}  pos={res['positives']} ({res['prevalence']*100:.1f}%)  thr={res['threshold']}")
        print(f"  ROC-AUC   : {res['roc_auc']:.4f}  95% CI {res['roc_auc_ci95']}")
        print(f"  PR-AUC    : {res['pr_auc']:.4f}")
        print(f"  F1        : {res['f1']:.4f}  95% CI {res['f1_ci95']}  (P={res['precision']:.4f} R={res['recall']:.4f})")
        print(f"  Brier     : {res['brier']:.4f}  LogLoss={res['log_loss']:.4f}  ECE={res['ece']:.4f}")
        print(f"  Confusion : {res['confusion']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
