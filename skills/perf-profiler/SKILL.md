---
name: perf-profiler
description: >-
  Measure-first performance profiling and bottleneck optimization for backend
  APIs, SQL queries, Node/Python services, frontend Core Web Vitals (LCP/INP/CLS),
  and memory leaks. Use when investigating slow endpoints, high CPU/RAM, bundle
  bloat, or sluggish UI rendering.
---

# perf-profiler

Never optimize by intuition — establish a reproducible baseline, isolate the single dominant bottleneck, patch it, then prove the delta.

## Workflow

1. **Capture baseline metric first:** Record p50/p95/p99 latency, throughput, peak RSS/heap, bundle size, or Web Vitals (`LCP`, `INP`, `CLS`) with exact input size and hardware context.
2. **Locate the dominant cost center:**
   - **CPU/Runtime:** Flamegraph / `cProfile` / `py-spy` / Node `--cpu-prof` / `cargo flamegraph`.
   - **Database:** `EXPLAIN ANALYZE` for sequential scans, N+1 query loops, missing composite indexes, unbounded `SELECT *`.
   - **Memory:** Heap snapshot diff across repeated operations to isolate retained closures, caches, or event listeners.
   - **Frontend/LCP:** Check render-blocking CSS/JS, unoptimized hero images, missing `preload`/`fetchpriority`, layout shifts, and oversized bundles.
3. **Apply the single highest-leverage fix:** Prefer algorithmic/query/I/O elimination over micro-optimizing cold loops.
4. **Re-measure under identical conditions:** Compare before vs after side-by-side and confirm correctness tests still pass.

## Validation

Report baseline value, post-fix value, absolute/percentage delta, and verified test status. Never cite estimated speedups as measured numbers.
