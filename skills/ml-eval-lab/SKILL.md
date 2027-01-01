---
name: ml-eval-lab
description: >-
  Rigor checklist and zero-dependency metrics toolkit for machine learning and
  AI experiments: data-leakage prevention, group/temporal splits, calibration
  (Brier, ECE), ROC-AUC, PR-AUC, F1, bootstrap confidence intervals, baselines,
  and error slicing. Use when training, validating, or auditing ML models.
---

# ml-eval-lab

Treat any single headline accuracy number without leakage checks, baselines, and calibration as incomplete.

## Workflow

1. **Lock the split before touching features:**
   - Time-series / forecasting → strict chronological split or expanding-window CV.
   - Repeated subjects/entities → `GroupKFold` / entity-disjoint split.
   - Fit scalers, imputers, encoders, and feature selectors **strictly inside each train fold**.
2. **Beat a dumb baseline first:** Compare against majority-class, persistence, or linear/logistic baseline before tuning deep models.
3. **Compute full calibrated metrics (stdlib Python, zero deps):**
   ```bash
   python3 ./scripts/ml_metrics.py predictions.csv --label y_true --prob y_prob --threshold 0.5
   ```
   CSV expects header columns with binary labels (`0`/`1`) and predicted probabilities in `[0, 1]`.
4. **Report uncertainty & failure slices:**
   - Include bootstrap 95% CI for AUROC/F1 on small/medium datasets.
   - Slice errors by subgroup, class rarity, and boundary confidence (`0.4–0.6`).
   - Run **ablation** removing each added feature/component to prove net lift.
5. **Enforce reproducibility:** Pin random seeds, record data hash/row count, dependency versions, and train/val/test sizes.

## Script Reference

- [ml_metrics.py](./scripts/ml_metrics.py) — Computes ROC-AUC, PR-AUC, Brier score, ECE (10-bin), Precision/Recall/F1, LogLoss, and bootstrap 95% CI with zero third-party packages.

## Validation

Confirm metrics script exits `0`, report calibration (`Brier` + `ECE`) alongside discrimination (`ROC-AUC` + `PR-AUC`), and disclose every dataset limitation honestly.
