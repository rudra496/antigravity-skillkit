# Honest Launch & Distribution Playbook

No repo goes viral purely from README keywords — virality comes from **solving a real pain point with runnable proof** and putting it where the right developers already read. Never buy stars, spam threads, or use star-exchange rings.

## 1. GitHub Repository SEO (set immediately on publish)
- **Repository name:** `antigravity-skillkit` (0 competing matches on 2027-01-01)
- **Description (≤ 160 chars):** `Zero-trust security scanner, SkillBloat token auditor, ML trigger router (Rust CLI), destructive-command hook & 12 universal 80/20 skills for Antigravity IDE.`
- **Topics (20 max):**
  `antigravity`, `antigravity-skills`, `agent-skills`, `skill-md`, `ai-agents`, `ai-coding`, `claude-code`, `codex`, `cursor`, `windsurf`, `gemini-cli`, `security-scanner`, `prompt-injection`, `sarif`, `static-analysis`, `mlops`, `llm-evaluation`, `rust`, `developer-tools`, `mcp`
- **Social preview:** Convert `docs/images/social-card.svg` to `1280×640` PNG and upload under Settings → Social preview.
- **GitHub Pages:** Enable Pages on `main` → `/docs`.
- **Release `v0.1.0`:** Attach Windows (`agyskill-windows-x86_64.exe`), Linux, and macOS binaries from CI so users don't even need Rust to try it.

## 2. High-Signal Organic Launch Posts (lead with executed proof)
- **Hacker News (`Show HN`):** Title: `Show HN: agyskill – Offline Rust scanner, token-budget & ML router for SKILL.md packs` — lead with the *LeaderboardCoup*/SkillBloat problem, 1-command test on a malicious fixture, and real LOO-CV numbers.
- **Reddit:** `r/LocalLLaMA`, `r/ChatGPTCoding`, `r/rust`, `r/cybersecurity` (follow each subreddit's self-promo rules; share technical breakdown + SARIF/fixture output, not hype).
- **Dev.to / Hashnode / Medium:** Write a short engineering post: *"Why Installing 40+ AI Agent Skills Breaks Context & Security — and How We Built a 100% Offline Rust Auditor"*.
- **X / LinkedIn:** 30-second screen recording showing `agyskill audit` catching a hidden ZWSP + remote shell dropper + `agyskill eval` LOO-CV output + Windows `install.ps1 -Profile core`.
- **Awesome Lists PRs (clean, non-spammy):** Submit a single factual entry to active MIT/Apache agent-skill Awesome lists once `v0.1.0` release binaries are live.
