---
name: docker-ci-hardener
description: >-
  Audit and harden Dockerfiles and GitHub Actions YAML workflows for supply-chain
  and least-privilege security: non-root users, pinned base images, write-all
  token permissions, pull_request_target injection, and unpinned action tags.
  Use when writing, reviewing, or hardening CI/CD and container builds.
---

# docker-ci-hardener

Lock down build pipelines before secrets ever touch a runner.

## Workflow

1. **Run the bundled offline CI/Dockerfile auditor (stdlib Python, zero deps):**
   ```bash
   python3 ./scripts/ci_audit.py "<repo-root>" --format text
   ```
   (Use `python` on Windows; exits `1` on HIGH/CRITICAL findings.)
2. **Harden GitHub Actions workflows:**
   - Declare explicit top-level `permissions: contents: read` (never `write-all`).
   - Avoid `pull_request_target` combined with checking out untrusted PR code (`github.event.pull_request.head.sha`).
   - Pass untrusted expressions (`github.event.issue.title`, PR bodies) through `env:` variables rather than interpolating directly inside `run:` shell lines.
   - Pin third-party actions to full 40-char commit SHAs in sensitive/release pipelines.
3. **Harden Dockerfiles:**
   - Use multi-stage builds, pin major/minor tags (or `@sha256:` digests — never `:latest`), and drop to a non-root `USER`.
   - Never pass secrets in `ENV`/`ARG` layers or `COPY .env`.
4. **Verify build & audit pass:** Re-run `ci_audit.py` and confirm container runs non-root (`id`).

## Script Reference

- [ci_audit.py](./scripts/ci_audit.py) — Scans `Dockerfile*` and `.github/workflows/*.yml` statically with zero dependencies.

## Validation

Confirm `ci_audit.py` exits `0` with `0` HIGH/CRITICAL findings and workflows keep minimal `permissions:`.
