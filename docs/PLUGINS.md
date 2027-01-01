# Plugins, Antigravity Marketplace & Multi-IDE Guide

`antigravity-skillkit` ships **native Google Antigravity plugin support** via root `plugin.json` (`name: "skillkit"`, `displayName: "SkillKit"`, bundled 1:1 logo `assets/logo.svg`, zero brand-prefix conflict per official Marketplace naming rules).

## 1. Install Directly with `agy` CLI

```bash
# Validate strictly with the official Google Antigravity CLI
agy plugin validate --strict .

# Install SkillKit natively into Antigravity App / IDE / CLI
agy plugin install .

# Verify installation
agy plugin list
```

## 2. Build Modular Profile Plugins (`agyskill bundle`)

Generate lean, standalone plugin folders directly from canonical `skills/` (zero duplicated Markdown in git):

| Profile | Plugin Output | Skills | Est. Always-On Tokens | Hook Included |
| --- | --- | ---: | ---: | --- |
| `core` | `agy-core-pack` | 6 | `384` | Optional (`--with-hook`) |
| `security` | `agy-security-pack` | 6 | `430` | Optional (`--with-hook`) |
| `ml` | `agy-ml-pack` | 6 | `393` | Optional (`--with-hook`) |
| `ship` | `agy-ship-pack` | 6 | `378` | Optional (`--with-hook`) |
| `writer` | `agy-writer-pack` | 5 | `314` | Optional (`--with-hook`) |
| `all` | `agy-all-pack` | 18 | `1,205` | Optional (`--with-hook`) |

```bash
agyskill bundle --profile security --out dist/agy-security-pack --with-hook
agy plugin validate --strict dist/agy-security-pack
agyskill audit dist/agy-security-pack --fail-on high
```

## 3. Submit to Official Marketplaces (Manual Confirmation Required)

### Google Antigravity Plugin Marketplace
- **Official guide:** https://antigravity.google/docs/build-plugins
- **Partner intake form:** https://forms.gle/2EX5RFYPoJe1UgxR9 *(submitted for `SkillKit`)*
- **Checklist:** `name: "skillkit"` (does not start with `Antigravity`/`Gemini`/`Claude`/`Cursor`), `displayName: "SkillKit"`, `version`, `description`, `logo: "assets/logo.svg"`, `suggestedPrompts`, `author`, `README.md`, and `agy plugin validate --strict .` exiting `0`.

### GitHub Actions Marketplace (`action.yml`)
- **Live listing (`v0.4.1`):** https://github.com/marketplace/actions/antigravity-skillkit-agyskill *(categories: `security`, `code-quality`)*
1. Open https://github.com/rudra496/antigravity-skillkit/releases/tag/v0.4.1 → **Edit release**.
2. Check **Publish this Action to the GitHub Marketplace** (validates `action.yml` metadata: `name`, `108`-char `description`, `branding.icon: shield`, `branding.color: blue`, `README.md`).
3. Choose categories **Security** (primary) and **Code quality** (secondary), then save.

## 4. Export to Other AI Coding Agents

```bash
agyskill export . --target cursor -o .cursor/rules/skillkit.mdc
agyskill export . --target windsurf -o .windsurfrules
agyskill export . --target codex -o AGENTS.md
agyskill export . --target claude -o CLAUDE.md
agyskill export . --target json -o skills-index.json
```
