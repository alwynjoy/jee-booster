# JEE Booster — Feature List

**Product:** Offline JEE Physics question-bank, test simulator, and practice app  
**Platforms:** Windows 10/11, macOS (Intel + Apple Silicon)  
**Status:** Draft for approval  
**Document version:** 0.1

---

## 1. Product goals

1. Give students a realistic JEE Main-style computer-based test experience.
2. Cover every Physics PYQ in the supplied qbank, with chapter-wise and full-syllabus preparation.
3. Make full-syllabus tests follow actual JEE chapter weightage by default, while letting students change the weighting.
4. Guarantee fresh questions: no repeat until every eligible question in that mode and scope has been covered.
5. Work fully offline, with simple installer distribution and a content-pack path for future questions.
6. Be extensible to Mathematics, new years, new collections, and later JEE Advanced question types.

## 2. Initial content scope

### Included

| Source | Questions | Notes |
|---|---:|---|
| C1 — JEE Main 2019 | 406 | Chapter headings, per-chapter answer keys |
| C2 — JEE Main 2023 Top 200 | 200 | |
| C3 — JEE Main 2024 Top 200 | 200 | |
| C4 — JEE Main 2022 Top 200 | 200 | Communication Systems and removed-topic questions excluded |
| C5 — JEE Main 2025 Top 200 | 200 | |
| C6 — JEE Main 2021 Top 200 | 200 | |
| C7 — JEE Main 2020 Top 100 | 100 | |
| C8 — JEE Main 2026 Top 200 | 200 | |
| C9 — Theoretical 2020–2023 | 141 | |
| C11 — Rank Booster | 260 | Answer key + written solutions included; 16 chapters |
| C14 — Experiments & Instruments | 30 | Tagged Experimental Skills |
| C15 — Circuits 2020–2026 | 50 | Classified into Capacitors / Current / EMI / Semiconductors |
| **Total ready** | **2,187** | |

### Deferred

- **C13 Top 100 Graphical** — video screenshots and handwritten answer key; deferred.
- **C10 HCV** — excluded by request.

### Physics chapter taxonomy

Units & Measurement, Kinematics, Laws of Motion, Work Power Energy, COM & Collision, Rotational Motion, Gravitation, Mechanical Properties of Solids, Fluid Mechanics, SHM, Thermal Properties, KTG & Thermodynamics, Waves, Electrostatics, Capacitors, Current Electricity, Moving Charges & Magnetism, EMI, Alternating Current, Ray Optics, Wave Optics, EM Waves, Semiconductors, Modern Physics, Experimental Skills.

### Rank Booster taxonomy

The Rank Booster collection has its own 16-chapter grouping: Kinematics; Laws of Motion; Work, Energy, Power, COM & Collision; Rotational Motion; Gravitation; Solids & Fluids; SHM & Wave Motion; Thermal Properties & Heat Transfer; KTG & Thermodynamics; Electrostatics; Capacitors; Current Electricity; Moving Charges & Magnetism; Ray Optics; Modern Physics Part 1; Modern Physics Part 2.

## 3. Question-bank features

- One question per record, rendered as Markdown + LaTeX.
- Separate A–D options rendered with KaTeX.
- MCQ, multiple-correct (MSQ) and numerical question types.
- Written solution text where available, rendered as Markdown + LaTeX.
- Figures cropped from source PDFs and cleaned.
- Original source image retained for fallback.
- Source metadata: collection, year, question number, chapter, type.
- Video solution link attached where available.
- Answer payload supports exact values, inclusive ranges, and tolerances.
- Official question status: normal, bonus, or dropped.
- Separate `test_eligible` and `practice_eligible` flags:
  - normal questions are eligible for both;
  - bonus questions with a verified answer are test-eligible using the corrected answer;
  - dropped questions are excluded from timed tests but may remain reviewable/practiceable.
- Removed-topic questions excluded from tests by default.
- Cross-PDF deduplication across all collections and years:
  - exact and near-duplicate text detection;
  - figure perceptual-hash matching;
  - answer/option signatures;
  - duplicate clusters with one canonical question;
  - non-canonical copies retained for provenance but excluded from tests;
  - manual review queue for medium-confidence matches.
- New content packs run the same dedupe pipeline on import.
- Stable question IDs so coverage, bookmarks and history survive content updates.
- Automatic source-image fallback for flagged or failed OCR.
- Searchable read-only question bank through an in-app Question Browser.

## 4. Test builder

### 4.1 Mode 1 — Mini Mock

Short full-syllabus test.

**Default:**
- 10 questions / 25 minutes
- All chapters
- JEE chapter weightage
- 80% MCQ + 20% numerical
- All years
- Any available question

**Student controls:**
- Time available, with question count auto-calculated at 2.5 min/question
- Question count directly
- Duration
- Chapter scope: all chapters or exclude chapters
- Weightage: JEE Weightage / Equal / Custom sliders
- Question type: JEE mix / MCQ only / Numerical only
- Weak-chapter focus
- Live coverage and chapter-distribution preview
- Pool-size and insufficiency warnings

### 4.2 Mode 2 — Chapter-wise

**Student controls:**
- Multi-chapter selector grouped by Class 11 / 12
- Search chapters
- Available question count per chapter
- Number of questions
- Duration
- Weightage: JEE within selected chapters / Equal / Custom
- MCQ / numerical mix
- Exam or Practice toggle
- Live per-chapter allocation preview

### 4.3 Mode 3 — Custom

**Scope**
- Multi-chapter selection
- Collections: Yearly PYQs, Theoretical, Experiments, Circuits, Rank Booster
- Year range: 2019–2026
- Include/exclude removed-topic questions

**Composition**
- Total questions
- Allocation: JEE weights / Equal / Manual per-chapter counts
- Per-chapter steppers
- “Distribute by JEE weights” and “Distribute equally” actions
- Remaining-question counter
- Availability warnings
- MCQ / numerical split
- Question order: Random / Chapter-grouped / Year-wise

**Focus filters**
- Weak chapters
- Only questions with video solutions
- Only questions with diagrams
- Only questions without diagrams

> Review-specific filters (previously incorrect, bookmarked) live in the separate Review area, not in fresh test generation.

**Timing and marking**
- Timed or untimed
- Duration
- JEE marking (+4 / −1 MCQ, +4 / 0 numerical)
- Practice marking (+4 / 0)
- Custom marking

**Preview**
- Available pool
- Chapter distribution
- Type split
- Estimated duration
- Insufficiency and coverage warnings

### 4.4 Mode 4 — Rank Booster

A separate mode built exclusively from the Rank Booster collection.

- 260 questions, grouped into its own 16 chapters
- Chapter selection across the Rank Booster taxonomy
- Question count and duration
- MCQ / MSQ / numerical mix
- Weightage: Equal / JEE-style within the selected Rank Booster chapters / Custom
- Own no-repeat coverage cycle
- Exam or Practice
- Written solutions available after submission/check
- Never mixed with yearly/test-builder questions unless the student uses Custom

### 4.5 No named presets

There are no “JEE Main 2025” or “JEE Main 2024” preset cards. The four modes above are the only test entry points.

### 4.6 Future subject support

The schema, content packs and test engine are subject-agnostic from day one. Physics ships first; Mathematics and Chemistry are added as content packs and subject blueprints without schema rewrites.

- Subject selector for Physics / Mathematics / Chemistry.
- Separate chapter taxonomy and weight blueprint per subject.
- Mixed-subject Mini Mock: equal subject allocation by default, chapter weights within each subject.
- Custom subject counts and per-subject question allocation.
- Subject tabs and per-subject Section A / Section B in the exam interface.
- Coverage remains per mode; question IDs are subject-scoped, so Physics, Maths and Chemistry coverage do not interfere.
- Adding a subject requires data and taxonomy, not a new application architecture.

## 5. No-repeat coverage

- Coverage is tracked **per mode**: Mini Mock, Chapter-wise, Custom, Rank Booster, Practice.
- Coverage is evaluated against the **currently selected scope**.
- A question is not repeated until every eligible question in that mode and scope has been covered.
- When a scope is exhausted, a new exposure pass starts automatically, preferring questions seen longest ago.
- Coverage rows are never deleted during rollover; `seen_count` and `last_seen_at` are preserved so least-recently-seen and cross-mode preference keep working.
- Newly imported questions are treated as unseen and enter before any repeat.
- Cross-mode preference avoids questions seen in other modes where possible.
- If fewer unseen questions exist than requested, the test is **capped**, with a clear warning; it never silently repeats.
- Weighted allocation redistributes to chapters that still have unseen questions.
- The actual distribution is shown before the test starts.
- A “Reset coverage” action starts a fresh exposure pass for the selected scope without deleting history.
- Coverage progress is visible in the builder and settings.
- Coverage is updated on test submission; in-progress questions are reserved and released if the attempt is discarded.
- Practice coverage updates when a question is revealed/checked.
- Review Mistakes and Bookmarks intentionally reuse questions and do not affect fresh-test coverage.

**Example:** Chapter-wise Kinematics has 42 questions. A 20-question test is followed by a 22-question test. Only then does Kinematics start its next exposure pass. Other chapters are unaffected.

## 6. Exam interface

- NTA-style light interface: white question panel, blue accents, top exam bar, timer.
- Section A (MCQ) and Section B (numerical).
- Question palette with statuses:
  - Not visited
  - Not answered
  - Answered
  - Marked for review
  - Answered and marked for review
- Timer with warning state in the final minutes.
- Auto-submit at zero.
- Save & Next, Clear Response, Mark for Review & Next, Previous.
- MCQ option selection with clear selected state.
- Numerical keypad and input validation.
- Figure zoom/lightbox.
- Question metadata: chapter, source/year, type.
- Instructions screen before starting.
- Submit confirmation with answered/unanswered/marked summary.
- Resume after app close or crash using the persisted attempt start time.
- Keyboard navigation for options and primary actions.
- Responsive layout; collapsible palette on narrow windows.
- Automatic source-image rendering when OCR status requires fallback.
- No answer or solution is shown during an exam.

## 7. Practice mode

- Separate entry point.
- Chapter-wise selection.
- One question at a time.
- Untimed.
- Check answer instantly.
- Show correct answer, answer values, video solution and source image.
- Navigate next/previous.
- Coverage tracked separately.
- No negative marking.
- Bookmark and report-question actions.
- Weak-chapter suggestions based on practice and exam accuracy.
- Practice sessions and individual items persist locally.
- Re-checking the same practice item does not double-count mistakes or coverage.

## 8. Results and review

- Score and maximum marks.
- Correct, incorrect, unattempted counts.
- Accuracy percentage.
- Time used and average time per question.
- Chapter-wise performance table.
- Question palette coloured by correctness.
- Question-wise review:
  - Question text and LaTeX
  - Figures
  - Your answer
  - Correct answer
  - Video solution
  - Written solution (when available, e.g. Rank Booster)
  - Source collection/year/question number
  - “View original” source image
- Filter review by all / correct / incorrect / unattempted / marked.
- Reattempt incorrect questions through a dedicated **Revision** attempt.
- Save/bookmark questions from review.
- Retain the correct answer and marking scheme at the time of the attempt.

## 9. Mistakes and bookmarks

- Automatic mistake notebook from incorrect exam and practice answers.
- Mistake events are idempotent per attempt/session item; re-checking a question does not inflate the count.
- Bookmark/unbookmark questions from test, review and practice.
- Review pages list mistakes and bookmarks by chapter.
- Launch a **Revision** session from selected mistakes/bookmarks.
- Revision attempts are labelled and never update fresh-test coverage.
- Revision sources are stored: mistakes, bookmarks, or manual selection.

## 10. History and progress

- Single local student profile per installation.
- Attempt history: date, mode, chapters, score, accuracy, duration.
- Mode tags distinguish Mini Mock, Chapter-wise, Custom, Practice and Revision.
- Resume an active attempt.
- Review any completed attempt.
- Practice sessions and items are persisted and resumable.
- Export progress as a JSON file.
- Import progress on another machine.
- Coverage summary per mode.
- Reset coverage per mode with confirmation.
- Reset all student data with confirmation.

## 11. Content management and future updates

### Content packs

- `.jeepack` zip format.
- Additive upserts by stable question ID.
- Corrections keep the same ID and increment revision.
- Retired questions remain resolvable for old attempts but are excluded from new tests.
- Pack manifest includes schema version, app minimum version, subject, pack type, counts, checksums.
- Pack types: yearly collection, topical collection, subject expansion, custom/user pack.
- Multiple packs can target the same subject and year; the bank grows without replacing existing questions.
- Import preview: new, updated, retired, duplicates, errors.
- Transactional import with rollback on failure.
- Asset copy and existence validation.
- Bundled seed pack on first run.
- Newer bundled pack auto-imports on app update.
- Student/teacher can import an extra pack from Settings → Content Packs.

### Adding more questions to a subject

Two supported paths:

1. **Official expansion packs**
   - New year, new collection, or additional topical questions.
   - Built through the same PDF ingestion pipeline.
   - Subject, chapter, answer, figure and solution metadata validated before packing.

2. **Custom question import**
   - Import a CSV/JSON/JSONL file plus optional figure images.
   - Required fields: subject, chapter, type, stem, answer, explicit `modes`; optional options, figures, solution link, year.
- `modes` is explicit per row; Rank Booster is never inferred automatically.
- Supported modes: `mini`, `chapter`, `custom`, `rank_booster`, `practice`.
   - Validation screen shows per-row errors before commit.
   - Imported questions go into a `My Questions` / custom collection.
   - Stable IDs use a `usr:` prefix.
   - Custom questions participate in chapter selection, weightage, coverage, practice and review like bundled questions.
   - User content can be exported separately from progress.

A lightweight in-app question editor is **not planned at this time**. Corrections, LaTeX fixes, chapter mapping and OCR re-runs are handled by the build-time Python/QA tools. The shipped app remains read-only for question content.

### Custom question format

The importer accepts:

- `subject`
- `chapter`
- `type` (`mcq` or `numerical`)
- `stem_md`
- `option_a_md` … `option_d_md`
- `answer`
- `answer_values`
- `year` (optional)
- `solution_url` (optional)
- `figure_paths` (optional)
- `tags` (optional)

Every row is validated for chapter existence, option completeness, answer presence and LaTeX sanity before import.

### New year workflow

1. Add PDF to `qbank/physics/<year>/`.
2. Run `tools/ingest.py`.
3. Review QA report.
4. Build `.jeepack`.
5. Import and test.
6. Release new installer or share the pack.

### New subject workflow

1. Add subject and chapter taxonomy.
2. Add blueprint weights.
3. Run the same ingest pipeline with `--subject mathematics` or `--subject chemistry`.
4. Validate the subject-specific OCR output and figures.
5. No schema rewrite.
6. Test builder gains subject tabs and mixed-subject allocation.
7. Ship as a subject content pack or a new installer.

### Chemistry-specific rendering

- KaTeX `mhchem` extension for reactions, arrows, states and formulae.
- Structured chemical equations and organic structures rendered as cleaned figures where LaTeX is insufficient.
- OCR prompt extended for reaction notation, subscripts, superscripts and reaction conditions.
- Chemistry chapter taxonomy and weight blueprint.

### Mathematics-specific rendering

- KaTeX for equations, matrices, vectors, limits, integrals and coordinate geometry.
- Graph and geometry figures cropped and cleaned.
- Maths chapter taxonomy and weight blueprint.

### Manual review & crop repair tool (build-time, part of the codebase)

A permanent build-time tool, not a temporary script. It is shipped in `tools/` and used before every content-pack release.

- Local FastAPI review server + static HTML/JS UI.
- Runs locally at `127.0.0.1:8765`.
- Reads the generated `questions.jsonl`, PDFs and assets.
- Review queues:
  - review priority
  - OCR issues
  - crop issues
  - questions with figures
  - figure sanity issues
  - multi-page questions
  - all questions
- Source thumbnails in the queue for fast visual scanning.
- Full-page view with page tabs.
- Question-crop and figure-crop modes.
- Drag-to-draw crop boxes; delete individual boxes; clear all boxes on a page.
- Edit stem, A–D options, type, raw answer, chapter and written solution.
- Approve a question and immediately regenerate its source/figure assets.
- Save corrections as reproducible overrides in `data/review/overrides.json`.
- Rebuild pipeline applies overrides, regenerates assets and recomputes QA.
- Figure sanity checks:
  - blank, dense, low-resolution, oversized/tiny and missing figure files
- Multi-page filter for split/merged questions.
- Chapter assignment is derived from source/index data and protected from accidental review-form corruption.
- Local-only: no upload, no student-data access.

### Build-time content QA (not shipped)

- Content version and pack manifest validation.
- Flagged-question review queue.
- Edit LaTeX/answer/chapter and approve.
- Re-run OCR for a single page or question.
- Export corrected overrides for rebuilds.
- Watermark before/after QA.
- Runs from `tools/`, never inside the desktop app.

### In-app content screens

- Settings → Content Packs: content version display, installed packs, import/validation report.
- Read-only Question Browser with search and filters.
- “Report question” action that stores a local flag for later build-time review.
- No in-app editing, OCR re-run, or answer correction.

## 12. Rendering

- Markdown with GFM tables.
- KaTeX for inline and display math.
- KaTeX `mhchem` for chemistry when the Chemistry pack is installed.
- LaTeX for stem, options and answer explanations.
- Figures rendered separately from text.
- Source-image fallback.
- HTML sanitization before rendering.
- Locally bundled KaTeX, mhchem, Markdown and sanitizer libraries for offline use.
- No external CDN dependency at runtime.

## 13. Watermark handling

- OCR prompt excludes EDUNITI names, logos, headers, footers, QR codes and page numbers.
- Figure crops tightly bounded.
- Light-gray and pink watermark pixels converted to white.
- Black linework, labels and dark shading preserved.
- Before/after QA contact sheets.
- Hard cases flagged rather than damaged.
- Original PDFs never modified.

## 14. Offline, privacy and reliability

- App runs fully offline.
- OCR uses OpenAI at build time only:
  - GPT-6 Luna primary
  - GPT-6.1 Terra escalation for failed pages
  - Batch API for the full run
  - measured cost under $5 for the full bank
- No student data leaves the machine.
- No telemetry.
- SQLite WAL mode.
- Automatic database backup before migrations.
- Transactional content imports.
- Crash-safe attempt persistence.

## 15. Distribution

- macOS universal `.dmg`.
- Windows x64 `.msi` / `.exe`.
- GitHub Actions build pipeline.
- Unsigned builds documented with Gatekeeper/SmartScreen instructions.
- Optional signing if certificates are provided.
- App updates via new installer or content pack.

## 16. Quality requirements

- **Every code module must have unit tests.**
- Core domain logic coverage target: ≥90% lines and branches.
- Database/repository tests use in-memory or temporary SQLite.
- OCR provider mocked in pipeline tests.
- Manual review app endpoints, figure filters and override application tested with pytest.
- Image cleaning tested with synthetic watermarked fixtures.
- React state/utility/component tests with Vitest and Testing Library.
- Manual release QA checklist for browser-level and packaged-app flows.
- CI gates: lint, typecheck, unit tests, integration tests, production build.
- No Playwright or browser-automation dependency.
- No feature is complete without tests and documentation updates.

## 17. Accessibility and UX

- Keyboard-operable buttons, options, palette and keypad.
- Visible focus states.
- Sufficient contrast for NTA-style colours.
- Font scaling without breaking layout.
- Screen-reader labels for palette statuses and options.
- Reduced-motion support.
- Clear error and warning messages.
- No destructive action without confirmation.

## 18. Performance targets

- App launch under 2 seconds on a typical laptop.
- Question navigation under 100 ms.
- Test generation under 300 ms for a 25-question test.
- Database queries indexed for subject, chapter, year, type and coverage.
- Content import progress feedback for large packs.
- Image assets compressed to WebP.

## 19. Future expansion roadmap

### Mathematics

- Subject taxonomy, weights and content pack.
- Mixed Physics + Maths tests with subject-level allocation.
- Maths-specific figure and LaTeX QA.

### Chemistry

- Subject taxonomy, weights and content pack.
- `mhchem` rendering, reaction/equation QA, organic-structure figures.
- Mixed Physics + Maths + Chemistry full-syllabus tests.

### More questions for every subject

- Official expansion packs for new years, new collections and additional topical questions.
- Custom CSV/JSON question import with images and answer validation.
- User-created questions in a `My Questions` collection.
- Multiple packs per subject; content grows additively.
- Coverage automatically treats newly imported questions as unseen.
- Read-only in-app Question Browser with a report-question flag.
- Corrections and OCR re-runs stay in build-time QA tools.

## 20. Out of scope for this release

- Mathematics and Chemistry content at launch (planned post-release).
- In-app content admin panel or question editor.
- In-app OCR re-runs or answer/LaTeX editing.
- JEE Advanced partial-marking scheme; C11 MSQ uses full-mark scoring.
- Teacher/classroom mode.
- Cloud sync or accounts.
- Auto-update server.
- Difficulty tagging or difficulty filters.
- C13 graphical collection.
- Browser-based deployment.

## 21. Acceptance criteria

A release is accepted when:

1. All 2,187 ready records are imported with an answer or explicit exclusion; the test-eligible count is reported separately.
2. C11 Rank Booster is fully included with its 260 answers and written solutions.
3. Mini Mock, Chapter-wise, Custom and Rank Booster tests generate correctly.
4. No-repeat coverage works per mode and scope, including cap and reset behaviour.
5. JEE/Equal/Custom weightage works, sums to 100%, and includes Experimental Skills.
6. Exam mode, timer, palette, keypad, submit and resume work.
7. Practice mode persists sessions/items and works with instant answer and written/video solution.
8. Results, review, history, mistakes, bookmarks and revision attempts work.
9. Content-pack import, correction, retirement and image assets work transactionally in packaged builds.
10. Watermark cleaning passes visual QA.
11. Cross-PDF dedupe report has zero unresolved medium/high-similarity clusters; no test can contain two questions from the same cluster.
12. macOS and Windows installers build successfully.
13. All unit and integration tests pass in CI, and the manual release QA checklist is completed.
