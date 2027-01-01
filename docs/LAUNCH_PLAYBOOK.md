# Honest Launch & Distribution Playbook

No repo goes viral from README keywords alone — organic traction comes from **solving a real pain point with runnable proof** and putting it where the right developers already read. Never buy stars, spam threads, or use star-exchange rings.

## 1. GitHub Repository SEO & Hygiene (live on `v0.4.1`)
- **Repository name:** `antigravity-skillkit` (`SkillKit` in `plugin.json`)
- **Homepage (GitHub Pages):** https://rudrasarker.is-a.dev/antigravity-skillkit/
- **Topics (20/20):** `antigravity`, `antigravity-skills`, `agent-skills`, `skill-md`, `ai-agents`, `ai-coding`, `claude-code`, `codex`, `cursor`, `windsurf`, `gemini-cli`, `security-scanner`, `prompt-injection`, `sarif`, `static-analysis`, `mlops`, `llm-evaluation`, `rust`, `developer-tools`, `mcp`
- **Community Health:** `100%` (`CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `SUPPORT.md`, `ROADMAP.md`, `CITATION.cff`, PR/Issue templates, starter Issues `#1`–`#3`, Discussions enabled).
- **Social preview:** Upload `docs/images/social-card.png` (`1280×640`) under Settings → Social preview.
- **Release `v0.4.1`:** Prebuilt Linux x86_64, macOS ARM64, and Windows x86_64 binaries + `SHA256SUMS.txt` attached via SHA-pinned Node 24 workflows.

## 2. Verified Active Awesome-List PR Targets (checked 2027-01-01)
| Target Repo | Stars | Fit & Exact Requirement |
| --- | ---: | --- |
| `LLMSecurity/awesome-agent-skills-security` | `336` | Exact bullseye (`## Tools & Frameworks` Markdown table row w/ GitHub stars badge; active commits < 6 mo) |
| `biTQ-m/awesome-antigravity-plugins` | `290` | Exact bullseye (`### Security audits` / `安全审计`, bilingual EN + `README_CN.md` parity, `🟢` tier icon, valid `plugin.json`) |
| `hashgraph-online/awesome-ai-plugins` | `1,394` | `Agent Skills` subsection under Community Plugins; one-sentence entry; run repo tests before PR |
| `heilcheng/awesome-agent-skills` | `6,553` | Weekly batch PR triage; run `npm run build` inside `website/` if editing catalog |

## 3. High-Signal Organic Launch Posts (lead with executed proof)
Copy-paste zero-slop drafts live in [`DRAFT_POSTS.md`](DRAFT_POSTS.md):
- **Hacker News (`Show HN`):** Lead with the SkillBloat + Trojan-Source/Lethal-Trifecta problem, 1-command malicious fixture audit, and honest `BM25` (`92.1%`) vs `Ensemble` (`91.3%`) LOO-CV numbers.
- **Reddit:** `r/LocalLLaMA`, `r/ChatGPTCoding`, `r/rust`, `r/cybersecurity` (follow each subreddit's self-promo rules).
- **Dev.to / Hashnode / Medium:** Engineering write-up on why mounting 40+ unverified `SKILL.md` packs degrades both security and baseline context.
- **X / LinkedIn:** 30-second terminal recording of `agyskill audit tests/fixtures/malicious-skill`, `agyskill doctor .`, `agyskill eval evals/triggers.json`, and Windows `install.ps1 -Profile core`.
