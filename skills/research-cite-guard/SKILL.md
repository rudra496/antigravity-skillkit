---
name: research-cite-guard
description: >-
  Evidence-first academic and technical fact-checking ensuring zero hallucinated
  references, verified DOIs and HTTP 200 URLs, primary-source quote matching,
  claim-to-evidence ledgers, and explicit separation of facts versus estimates.
  Use for literature reviews, manuscripts, benchmarks, or citation audits.
---

# research-cite-guard

Never cite a paper, statistic, version number, or URL from memory — every claim binds to an inspected source.

## Workflow

1. **Verify every reference directly:**
   - Open the publisher page, official documentation, or scholarly record directly; confirm **title, author list, year, venue, and DOI** match verbatim.
   - Check HTTP status (`200`) and publication status (watch for retractions, corrections, or expressions of concern).
2. **Build a Claim-to-Source Ledger:** Map each quantitative claim (`N`, metric, effect size, date, version) to exact source section/table/page; keep direct quotes verbatim.
3. **Separate evidence tiers clearly:**
   - **Measured / Primary:** Observed directly in tool output, code run, or primary paper table.
   - **Author-reported:** Attributed explicitly (*"per README"*, *"reported in [X]"*).
   - **Unverified / Inference:** Flag openly as needing verification — never present as fact.
4. **Hunt counter-evidence & limitations:** Record conflicting findings, small sample sizes, missing calibration/uncertainty, or scope limits honestly.

## Validation

Confirm `0` orphan citations (every in-text reference resolves to a verified bibliography entry and vice versa) and zero unverified numeric claims.
