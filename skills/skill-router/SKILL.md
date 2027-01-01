---
name: skill-router
description: >-
  Audit SkillBloat token overhead, detect overlapping trigger descriptions via
  TF-IDF cosine similarity, route prompts with BM25 + TF-IDF + Naive Bayes, and
  evaluate trigger accuracy using strict Leave-One-Out CV. Use when designing,
  pruning, optimizing, or benchmarking SKILL.md collections.
---

# skill-router

Prevent **SkillBloat** (baseline context burn) and **trigger collisions** (skills misfiring on overlapping prompts).

## Workflow

1. **Measure progressive-disclosure token budget:**
   ```bash
   agyskill budget "<skills-root>" --context-limit 128000
   ```
   Target limits:
   - Each skill frontmatter (`name` + `description`): **≤ 120 est. tokens**.
   - Each `SKILL.md` body: **≤ 2,500 est. tokens** (push deep guides to `references/`).
   - Total always-on frontmatter across mounted skills: **≤ 2,000 est. tokens**.
2. **Detect colliding YAML trigger descriptions:**
   ```bash
   agyskill collide "<skills-root>" --threshold 0.25
   ```
   Sharpen any colliding pair (`MEDIUM`/`HIGH`) by naming **explicit negative boundaries** (*"Do not use for X; use Y instead"*).
3. **Evaluate real routing quality (zero leakage):**
   Create a labeled JSON array (`[{"prompt":"...","expected":"skill-name"}]`, 5+ varied prompts per skill) and run:
   ```bash
   agyskill eval evals/triggers.json --path "<skills-root>"
   ```
   Review `BM25 only`, `TF-IDF Cosine only`, `Multinomial NB only`, and `Ensemble` ablation metrics alongside OOD rejection rate, `Top-1`, `Top-3`, `MRR`, `Macro-F1`, and misclassified prompts.
4. **Validate manifests, export rules & verify links:**
   ```bash
   agyskill validate "<repo-root>"
   agyskill export "<repo-root>" --target cursor
   ```

## Validation

Confirm `0` validation errors, inspect colliding pairs above `0.25`, and record before/after `eval` metrics whenever editing any `SKILL.md` frontmatter.
