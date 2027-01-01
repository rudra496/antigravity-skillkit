# Google Antigravity Terms of Service & Legal Compliance

Last verified against live public documentation: **2027-01-01**.

| Official Source | Verified Status |
| --- | --- |
| `https://antigravity.google/terms` | HTTP 200 |
| `https://antigravity.google/docs/skills.md` | HTTP 200 |
| `https://antigravity.google/docs/plugins.md` | HTTP 200 |
| `https://antigravity.google/docs/hooks.md` | HTTP 200 |

## Permitted Customization Mechanisms (Used by This Repository)

Per Google Antigravity's Additional Terms of Service, configuring Antigravity through **supported customization and extension mechanisms** — including skills (`SKILL.md`), plugins (`plugin.json`), rules (`rules/AGENTS.md`), hooks (`hooks.json`), and declared configs (`skills.json`) — is explicitly permitted.

## Explicitly Prohibited Practices (Never Included Here)

This repository **strictly excludes**:
- Extracting or reusing Antigravity OAuth tokens, credentials, or entitlements in external tools.
- Modifying, patching, or bypassing the Antigravity runtime binary.
- Repurposing the Antigravity harness as a raw model proxy for external agent loops or inference backends.
- Sharing, pooling, or reselling individual user entitlements or quotas.
- Bundling pirated, leaked, or license-incompatible third-party skills/assets.

## User Responsibility

As stated in Google Antigravity's terms, contextual auxiliary skill files are provided **as-is with no warranties**; users are solely responsible for reviewing suitability and supervising execution in production environments. Always run `agyskill audit` and inspect scripts before installing any third-party skill.
