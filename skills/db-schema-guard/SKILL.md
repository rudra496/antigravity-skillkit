---
name: db-schema-guard
description: >-
  Design safe zero-downtime SQL schema migrations, expand-and-contract rollouts,
  composite index audits, lock-timeout guards, and tested rollback plans for
  PostgreSQL, SQLite, and MySQL. Use when changing database tables, indexes,
  constraints, or slow relational queries.
---

# db-schema-guard

Treat every production `ALTER TABLE` as a live-traffic operation with a rollback path.

## Workflow

1. **Apply expand-and-contract for breaking changes:**
   - **Expand:** Add nullable column/table, dual-write from app code, backfill in bounded batches.
   - **Migrate reads:** Switch readers behind a feature flag and verify parity.
   - **Contract:** Drop legacy column/constraint only in a subsequent release after zero live reads.
2. **Prevent table locks & outages:**
   - Set `lock_timeout` and `statement_timeout` explicitly inside migrations.
   - Build PostgreSQL indexes with `CREATE INDEX CONCURRENTLY` outside a transaction block.
   - Add `NOT NULL` constraints safely via `CHECK (...) NOT VALID` → `VALIDATE CONSTRAINT` before tightening.
3. **Audit indexes & query plans:** Run `EXPLAIN (ANALYZE, BUFFERS)` checking sequential scans on large tables, column order in composite indexes (equality before range), and N+1 loops.
4. **Verify forward + rollback:** Execute `up` → smoke query → `down` → `up` against a clean disposable DB copy.

## Validation

Confirm migration runs cleanly from empty DB and seeded snapshot, and document rollback SQL explicitly.
