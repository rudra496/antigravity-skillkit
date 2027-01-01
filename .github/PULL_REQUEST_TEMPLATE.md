## Summary
- What changed and why:

## Verification Checklist
- [ ] `cargo test --locked --manifest-path rust-cli/Cargo.toml`
- [ ] `agyskill validate .` (0 errors)
- [ ] `agyskill audit . --exclude tests --fail-on high` (0 findings)
- [ ] `agyskill eval evals/triggers.json --path .` (metrics checked)
- [ ] `python -m unittest tests/test_scripts.py`
- [ ] `node tests/test_guard_hook.js`
- [ ] License/attribution verified (no third-party code copied without SPDX credit)
