# JEE Booster — App

Offline Tauri desktop application for JEE Physics CBT and practice.

**Current status:** P9 complete — results, review, history, mistakes, bookmarks and progress backup.

## Stack

- Tauri v2 desktop shell
- React 19 + TypeScript + Vite
- Rust core crate (`core/`) with SQLite (`rusqlite`)
- Vitest + Testing Library
- No browser-automation dependency

## Content

A `seed.jeepack` is bundled with the app and imported into SQLite at launch. The import is transactional, validates asset paths and dedupe references, and is skipped when the content version is already current. It can be previewed/imported through:

- `preview_content_pack`
- `import_content_pack`

Older databases are snapshotted with `VACUUM INTO` under `backups/` before migrations run.

## Coverage and selection

The Rust core implements per-mode no-repeat coverage and weighted selection:

- `mini`, `chapter`, `custom`, `rank_booster`, `practice` ledgers
- minimum-cycle selection with LRU and cross-mode preference
- cap instead of borrowing from a higher cycle
- reservation/release for active attempts
- largest-remainder chapter quotas with exhaustion redistribution
- MCQ/numerical/MSQ type quotas with shift fallback
- per-mode reset that preserves history
- JEE Physics blueprint weights

Walkthrough with a local seed pack:

```bash
JEE_BOOSTER_SEED_PACK=/path/to/seed.jeepack cargo run -p jee-booster-core --example coverage_walkthrough
```

## Command layer

`src/lib/commands.ts` mirrors every Tauri command with TypeScript DTOs. The contract covers metadata, chapters, coverage, preview/create/resume/submit/review, practice, mistakes, bookmarks, history, settings, coverage reset, progress export/import and content-pack import.

End-to-end command flow:

```bash
JEE_BOOSTER_SEED_PACK=/path/to/seed.jeepack cargo run -p jee-booster-core --example command_flow
```

Exam commands never include answers or solutions. Review/results commands reject active attempts.

## Exam and practice

Exam attempts support instructions, a wall-clock timer, auto-submit, Section A/B
palettes (Section A first), MCQ/MSQ/numerical input, figure zoom, autosaved
responses, visited state and marked-for-review state. Formula-heavy options use
a two-column grid and figures come before the choices. Exiting without
submitting releases the reserved questions and records no coverage. Practice
runs one question at a time with instant answer/solution reveal and separate
coverage.

## Content pack import

Settings → Content pack browses for a `.jeepack` file and shows a preview before
import: pack ID, version, new/updated/unchanged/retired questions, duplicates,
test-eligible questions and asset count. Importing upserts matching question IDs,
retires removed IDs, installs figures and keeps student progress by question ID.
The Home subject counts refresh after a successful import.

## Rendering

Question stems, options and solutions render Markdown with KaTeX maths. The
Question Browser opens a full review dialog from each card. Internal
`phy:…` question IDs are not shown anywhere in the UI.

## Screens

- `#/` — home with per-mode coverage
- `#/build` — mini / chapter / custom / Rank Booster chooser
- `#/build/mini`, `#/build/chapter`, `#/build/custom`, `#/build/rank` — live builders
- `#/browse` — rendered question search, filters, full-question review and local reports
- `#/settings` — storage paths, coverage reset and question import
- Home subject cards read live question/chapter counts from the database
- `#/test/<attemptId>` — timed NTA-style exam player
- `#/practice/<sessionId>` — one-question-at-a-time practice
- `#/results/<attemptId>` — scorecard and chapter breakdown
- `#/review/<attemptId>` — filtered question-wise review
- `#/history` — attempts, weak chapters, delete attempt and progress backup
- `#/mistakes`, `#/bookmarks` — revision queues

For development, a pack can be supplied with:

```bash
JEE_BOOSTER_SEED_PACK=/absolute/path/to/seed.jeepack npm run tauri dev
```

## Prerequisites

- Node.js 22+
- Rust stable
- Tauri platform prerequisites for macOS/Windows

## Run

```bash
cd app
npm install
npm run tauri dev
```

The app creates its local database and asset directory in the OS application data directory:

- macOS: `~/Library/Application Support/com.jeebooster.desktop/`
- Windows: `%APPDATA%\com.jeebooster.desktop\`

Files:

```
jee-booster.sqlite
backups/                  # pre-migration schema snapshots
assets/
content-image-status.json
```

## Test

```bash
npm run check
npm run test:coverage

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Package

```bash
npm run tauri build -- --debug   # local unsigned build
npm run tauri build              # release build
```

## Structure

```
app/
├── core/                 # Rust domain/database crate
│   ├── migrations/       # SQLite migrations
│   └── src/
├── src/                  # React frontend
│   ├── lib/commands.ts   # typed Tauri IPC wrappers
│   ├── lib/router.ts     # hash-route shell
│   └── styles/
├── src-tauri/            # Tauri shell and commands
└── public/
```

## P1 delivered

- Tauri v2 + React + TypeScript + Vite scaffold
- Rust workspace with `jee-booster-core`
- SQLite schema v1, WAL, foreign keys, migrations and rollback tests
- Scoped asset protocol + CSP with `asset:`, `http://asset.localhost` and `https://asset.localhost`
- Typed IPC wrapper and route shell
- NTA-inspired light design tokens
- Frontend tests, Rust tests, lint, typecheck and CI for macOS/Windows
- Asset-protocol diagnostic in the Home screen

## Credits

The Physics question bank is built from the free curated JEE Physics PYQ set by
**Eduniti — Physics by Mohit Goenka (IIT Kharagpur)**. Special thanks to Mohit
Goenka Sir and the Eduniti team.

## Docs

Project docs live in [`../docs`](../docs).
