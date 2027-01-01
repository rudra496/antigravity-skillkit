---
name: prose-de-slop
description: >-
  Detect and strip AI-writing fingerprints, cliché buzzwords, inflated filler
  phrases, smart-quote artifacts, and invisible Unicode characters from drafts,
  docs, blog posts, and READMEs. Use when editing prose to read clearly,
  directly, and naturally.
---

# prose-de-slop

Cut padded phrasing until every sentence earns its space.

## Workflow

1. **Score the draft objectively (stdlib Python, zero deps):**
   ```bash
   python3 ./scripts/slop_check.py "<draft.md>" --format text
   ```
   (Use `python` on Windows; exits `1` if score drops below `--min-score`, default `70`.)
2. **Eliminate high-frequency tells:**
   - Buzzwords/inflation (*"delve"*, *"tapestry"*, *"game-changing"*, *"unlock your full potential"*, *"in today's fast-paced world"*).
   - Filler openers/closers (*"It's worth noting"*, *"Moreover"*, *"In conclusion"*, *"It's not just X, it's Y"*).
   - Invisible Unicode (ZWSP/ZWNJ/ZWJ) and pasted smart-typography artifacts.
3. **Tighten structure & voice:**
   - Replace vague adjectives with concrete numbers, verbs, and short clauses.
   - Vary sentence length naturally; cut stacked em-dashes and repetitive three-item lists.
   - Preserve exact technical terms, quotes, code blocks, and verified citations verbatim.
4. **Re-score after editing:** Verify score delta improved without altering factual meaning.

## Script Reference

- [slop_check.py](./scripts/slop_check.py) — Offline AI-cliché, burstiness, and artifact linter (score `0–100`).

## Validation

Show before/after `slop_check.py` scores, flagged term counts, and confirm zero factual edits drifted.
