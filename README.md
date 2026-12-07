# JEE Booster

Offline JEE Physics CBT and practice app built with Tauri, React and Rust.

## Features

- Chapter-weighted Mini Mock, Chapter-wise and Custom tests
- Rank Booster mode with its own collection and coverage cycle
- Per-mode no-repeat coverage with caps, pass resets and LRU rollover
- NTA-style timed exam: palette, Section A/B, timer, resume and auto-submit
- MCQ, MSQ and numerical questions with KaTeX rendering
- Practice mode with instant answer and solution checks
- Results, question-wise review, history, mistakes and bookmarks
- Progress export/import
- Settings-based `.jeepack` content pack import
- Multi-subject framework for Physics, Mathematics and Chemistry
- Local-only data; no telemetry or runtime network calls

## Stack

- Tauri v2
- React 19 + TypeScript + Vite
- Rust core with SQLite
- KaTeX, marked and DOMPurify
- Python build-time content tools

## Repository layout

```text
app/        Desktop app, React frontend, Rust core
data/       Ignored content assets; see data/README.md
docs/       Product, design and manual QA documents
tools/      Build-time extraction, OCR, crop and pack tooling
```

## Development

Prerequisites:

- Node.js 22+
- Rust stable
- Tauri platform prerequisites

```bash
cd app
npm install
npm run tauri dev
```

Run tests:

```bash
cd app
npm run check
cargo test --workspace

cd ..
python -m pytest tools/tests -q
```

## Content

`data/seed.jeepack` is included and bundled into the app. It contains the
generated Physics question bank: 2,187 questions across 33 chapters, 12 sources
and 779 figures, imported into SQLite on first launch.

Source PDFs (`qbank/`), OCR caches and intermediate extraction output are not
included because they are copyrighted or large pipeline artifacts.

You can install additional packs from **Settings → Content pack**, or point the
app at an alternative pack:

```bash
JEE_BOOSTER_SEED_PACK=/absolute/path/to/seed.jeepack npm run tauri dev
```

See [data/README.md](data/README.md) for details.

## Documentation

- [Feature list](docs/01-feature-list.md)
- [Design overview](docs/02-design-overview.md)
- [Manual QA checklist](docs/03-manual-qa-checklist.md)

## Credits

The Physics question bank is built from the free curated JEE Physics PYQ set by
**Eduniti — Physics by Mohit Goenka (IIT Kharagpur)**.

Special thanks to **Mohit Goenka Sir** and the Eduniti team.

- YouTube: [@mohitgoenka99](https://www.youtube.com/@mohitgoenka99)
- Instagram: [@mohitgoenka_iitkgp](https://www.instagram.com/mohitgoenka_iitkgp/)

The MIT license covers the application code. Question content remains the
property of Eduniti and the original exam sources.

## License

MIT. See [LICENSE](LICENSE).
