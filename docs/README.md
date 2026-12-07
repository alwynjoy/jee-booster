# JEE Booster — Documentation

## Documents

| Document | Purpose |
|---|---|
| [01-feature-list.md](01-feature-list.md) | Feature inventory, scope, defaults and acceptance criteria |
| [02-design-overview.md](02-design-overview.md) | Architecture, data model, pipeline, coverage logic and decisions |
| [03-manual-qa-checklist.md](03-manual-qa-checklist.md) | Release-candidate manual QA gate |

Internal phase plans, phase reviews and the manual content-review guide are kept
outside the public repository.

## Fixed decisions

- Tauri v2 desktop app for Windows and macOS
- NTA-style light CBT interface
- Four test modes: Mini Mock, Chapter-wise, Custom, Rank Booster
- Practice mode and Review Mistakes/Bookmarks as separate areas
- No difficulty tagging or difficulty filters
- No named exam-year presets
- Per-mode no-repeat coverage
- Default JEE chapter weightage, switchable to Equal or Custom
- LaTeX rendering with source-image fallback
- OpenAI OCR at build time only
- Watermark removal best-effort
- Single SQLite database with content and student tables
- Installer updates plus `.jeepack` content packs
- Single student profile per installation
- Future subjects: Mathematics, then Chemistry
- Cross-PDF dedupe with canonical questions
- Manual release QA checklist; no browser automation dependency
- Rank Booster is a separate mode with its own coverage cycle
- OpenAI key lives in `.env` for build-time OCR only
