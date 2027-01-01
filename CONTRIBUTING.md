# Contributing

`antigravity-skillkit` follows the **80/20 rule**: small, sharp, tested skills over bloated prompt dumps.

## Pull Request Bar

1. Every skill MUST include valid YAML frontmatter (`name` matching folder, concise `description` ≤ 120 est. tokens with explicit negative boundaries if overlap is possible).
2. Body SHOULD stay ≤ 2,500 est. tokens; push large tables/manuals into `references/`.
3. Add **5 realistic trigger prompts** to `evals/triggers.json` for any new skill.
4. Keep scripts zero-dependency when feasible and cross-platform (Windows PowerShell/`cmd.exe` + macOS/Linux).
5. Run local checks before opening a PR:
   ```bash
   cargo test --locked --manifest-path rust-cli/Cargo.toml
   cargo run --manifest-path rust-cli/Cargo.toml -- validate .
   cargo run --manifest-path rust-cli/Cargo.toml -- audit . --exclude tests --fail-on high
   cargo run --manifest-path rust-cli/Cargo.toml -- collide . --threshold 0.25
   cargo run --manifest-path rust-cli/Cargo.toml -- eval evals/triggers.json --path .
   python3 -m unittest tests/test_scripts.py
   node tests/test_guard_hook.js
   ```
6. **Zero license laundering:** Original work under MIT only, or link upstream repos inside `registry/ecosystem.json` with accurate SPDX licenses and attribution.
