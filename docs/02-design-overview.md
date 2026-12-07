# JEE Booster — Design Overview

**Status:** Draft for approval  
**Document version:** 0.1  
**Scope:** Architecture and decisions, not a line-by-line technical design

---

## 1. Goals and non-goals

### Goals

- Native offline desktop app for Windows and macOS.
- Realistic NTA-style CBT experience.
- Chapter-wise, Mini Mock and Custom test generation with JEE-proportional weights.
- Strict per-mode no-repeat coverage.
- LaTeX-native question rendering with source-image fallback.
- Extensible content pipeline for new years, collections and subjects.
- Simple student installation and future content updates.
- Testable architecture: every code module has unit tests.

### Non-goals for this release

- Mathematics and Chemistry **at launch** (planned in P11/P12).
- In-app content admin panel, question editor, OCR re-runs, or answer/LaTeX correction (build-time tools only).
- JEE Advanced MSQ, teacher/classroom mode, cloud accounts, browser deployment.
- Difficulty prediction or difficulty filters.
- Automated removal of dark watermarks that overlap diagrams.

---

## 2. System architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        Tauri desktop app                    │
│                                                             │
│  ┌─────────────────────┐      ┌──────────────────────────┐  │
│  │ React + TypeScript  │      │ Rust core crate          │  │
│  │ Vite SPA            │◄────►│ - SQLite repositories    │  │
│  │ - Builder           │ IPC  │ - Coverage engine        │  │
│  │ - Exam UI           │      │ - Selection engine       │  │
│  │ - Practice          │      │ - Scoring                │  │
│  │ - Results / Review  │      │ - Content-pack import    │  │
│  │ - Settings          │      │ - Migrations / backups   │  │
│  └─────────────────────┘      └────────────┬─────────────┘  │
│                                            │                │
│                                  ┌─────────▼─────────┐      │
│                                  │ SQLite database   │      │
│                                  │ content + student │      │
│                                  └─────────┬─────────┘      │
│                                            │                │
│                                  ┌─────────▼─────────┐      │
│                                  │ Local assets      │      │
│                                  │ figures, sources  │      │
│                                  └───────────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### Build-time pipeline (not shipped)

```
PDFs → structure parser → OpenAI vision OCR → figure crops
     → watermark cleanup → validation/QA → content pack (.jeepack)
```

### Why this split

- **Rust core** keeps database, selection, coverage and scoring logic strongly typed, fast and unit-testable.
- **React frontend** handles presentation and interaction; it receives view models, not raw answer data during tests.
- **Python pipeline** is build-time only, keeping the shipped app free of Python/OCR dependencies.
- **Single SQLite database** simplifies backup, export and content updates.
- **Content packs** make new content additive without replacing student data.

---

## 3. Technology stack

| Layer | Choice |
|---|---|
| Desktop shell | Tauri v2 |
| Frontend | React 19 + TypeScript + Vite |
| Styling | CSS custom properties and component CSS; NTA light theme |
| Math | KaTeX + `marked` + DOMPurify, vendored locally |
| Domain core | Rust crate using `rusqlite`, `serde`, `zip`, `sha2` |
| Database | SQLite, WAL mode, foreign keys enabled |
| Frontend tests | Vitest + React Testing Library |
| Rust tests | `cargo test` with in-memory/temp SQLite |
| Python pipeline tests | `pytest` |
| Manual review tool | FastAPI + static HTML/JS (`tools/`, build-time only) |
| UI integration | Component tests + manual release checklist | Vitest + Testing Library |
| Builds | GitHub Actions: macOS universal `.dmg`, Windows x64 `.msi`/`.exe` |

---

## 4. Data architecture

### 4.1 One database, two logical domains

`jee-booster.sqlite` lives in the OS app-data directory.

**Content tables** are imported and versioned.  
**Student tables** are written by the app and never overwritten by content updates.

### 4.2 Content tables

| Table | Key columns |
|---|---|
| `subjects` | `id`, `code`, `name`, `is_active`, `sort_order` |
| `subject_weights` | `exam`, `subject_id`, `weight` |
| `chapters` | `id`, `subject_id`, `name`, `slug`, `class_level`, `sort_order`, `syllabus_version`, `is_removed` |
| `collections` | `id`, `subject_id`, `exam`, `year`, `title`, `kind` (`yearly`, `topical`, `subject_expansion`, `custom`, `theoretical`, `experiments`, `circuits`), `source_pdf`, `source_sha256`, `pipeline_version`, `imported_at` |
| `sources` | `id`, `collection_id`, `file_path`, `sha256`, `ocr_model`, `ocr_version` |
| `questions` | `id`, `subject_id`, `chapter_id`, `collection_id`, `qno`, `type` (`mcq`, `msq`, `numerical`), `stem_md`, `origin` (`bundled`, `pack`, `user`), `status` (`active`, `retired`, `excluded`), `official_status` (`normal`, `bonus`, `dropped`), `test_eligible`, `practice_eligible`, `revision`, `content_hash`, `duplicate_cluster_id`, `duplicate_of`, `solution_url`, `solution_md`, `source_image`, `source_page`, `ocr_status`, `created_at`, `updated_at` |
| `question_options` | `question_id`, `label`, `text_md`, `is_correct`, `sort_order` |
| `question_answers` | `question_id`, `kind` (`exact`, `range`, `text`), `exact_value`, `min_value`, `max_value`, `tolerance`, `text_value`, `note` |
| `question_chapters` | `question_id`, `chapter_id`, `is_primary` |
| `question_figures` | `id`, `question_id`, `path`, `width`, `height`, `alt`, `sort_order` |
| `question_links` | `question_id`, `kind` (`video`, `solution`, `source`), `url`, `label` |
| `blueprints` | `id`, `subject_id`, `exam`, `name`, `effective_year` |
| `blueprint_weights` | `blueprint_id`, `chapter_id`, `weight` |
| `removed_topics` | `collection_id`, `qno`, `reason` |
| `duplicate_clusters` | `id`, `canonical_question_id`, `match_score`, `status` (`resolved`, `review`), `reason` |
| `content_packs` | `id`, `version`, `subject`, `year`, `pack_type`, `manifest_json`, `imported_at`, `status` |
| `content_meta` | `key`, `value` |

### 4.3 Student tables

| Table | Key columns |
|---|---|
| `profile` | `id`, `name`, `created_at` (single row in this release) |
| `attempts` | `id`, `mode` (`mini`, `chapter`, `custom`, `rank_booster`, `revision`), `config_json`, `started_at`, `submitted_at`, `duration_sec`, `score`, `max_score`, `status` (`active`, `submitted`, `abandoned`) |
| `attempt_questions` | `attempt_id`, `question_id`, `position`, `section`, `response_json`, `correct_at_time`, `marks_at_time`, `time_spent_sec` |
| `practice_sessions` | `id`, `config_json`, `started_at`, `last_active_at`, `ended_at` |
| `practice_items` | `id`, `session_id`, `question_id`, `response_json`, `checked_at`, `correct`, `coverage_recorded`, `mistake_recorded` |
| `mistake_events` | `id`, `source_type` (`attempt`, `practice`, `revision`), `source_id`, `question_id`, `created_at`, `UNIQUE(source_type, source_id, question_id)` |
| `coverage` | `mode` (`mini`, `chapter`, `custom`, `practice`), `question_id`, `seen_count`, `cycle`, `first_seen_at`, `last_seen_at` |
| `bookmarks` | `question_id`, `created_at` |
| `mistake_history` | `question_id`, `wrong_count`, `last_wrong_at` |
| `settings` | `key`, `value` |
| `schema_meta` | `user_version`, `content_version` |

### 4.4 Stable question IDs

Format:

```
<subject>:<collection>:<qno>
phy:jm2026t200:001
math:jm2027t200:014
chem:jm2027t200:003
usr:phy:<uuid>
```

- Re-imports upsert the same ID.
- Corrections increment `revision`.
- Retired questions remain in the table with `status = retired`.
- Coverage, bookmarks, mistakes and old attempts therefore survive content updates.
- If a source has no stable question number, a content-hash-based ID is used.
- User-authored questions use the `usr:` namespace and a stable UUID.

### 4.5 Attempt integrity

`attempt_questions` stores the response, correctness and marks **as they were at submission time**. Later corrections to a question do not rewrite historical results.

- `revision` attempts never write to `coverage`.
- Practice items are unique per `(session_id, question_id)`; re-checking updates the item rather than creating a duplicate.
- `mistake_events` are unique per `(source_type, source_id, question_id)`, so re-checking or reloading cannot double-count a mistake.
- `mistake_history` is updated only when a new mistake event is inserted.

### 4.6 Bonus, dropped and eligibility policy

| Official status | Answer available | `test_eligible` | `practice_eligible` |
|---|---|---|---|
| normal | yes | true | true |
| bonus | verified/corrected | true | true |
| bonus | no | false | false |
| dropped | verified/corrected | false | true (optional) |
| dropped | no | false | false |

- C1 “Bonus (3100 is correct answer)” becomes `official_status=bonus`, answer `3100`, `test_eligible=true`, with an answer note.
- Dropped questions with a known answer remain reviewable/practiceable but are excluded from timed tests.
- Imported and test-eligible counts are reported separately.

### 4.7 Local asset protocol and CSP

Imported `.jeepack` assets and source crops live under the app-data directory, outside the Vite bundle.

- Enable Tauri v2 `app.security.assetProtocol` with a scope limited to `<app-data>/assets/**`.
- Add **all** of these to CSP `img-src`:
  - `asset:`
  - `http://asset.localhost`
  - `https://asset.localhost`
- Tauri v2 default on Windows is `http://asset.localhost`; `https://asset.localhost` is used when `useHttpsScheme` is enabled. The CSP intentionally allows both so the app does not break if the scheme is changed.
- Keep `useHttpsScheme` at its default `false` for now.
- Resolve stored relative paths through `convertFileSrc`; do not hardcode the scheme in application code.
- Store only relative asset keys in SQLite; resolve them against the assets root at runtime.
- Reject resolved paths outside the assets root to prevent traversal.
- P1 includes the protocol/CSP configuration and packaged-build image smoke tests for default http, optional https, and macOS/Linux `asset://localhost`.
- P4 includes import/path-resolution tests and missing-asset fallback.

### 4.8 Revision and practice persistence

- Attempt modes: `mini`, `chapter`, `custom`, `revision`.
- `practice` is a separate session/item model, not a timed attempt.
- Revision attempts store `source` (`mistakes`, `bookmarks`, `manual`) and never write coverage.
- Practice items are unique per `(session_id, question_id)`.
- Re-checking a practice item updates it; it does not create a second mistake event.
- Mistake events are unique per source and question, making `mistake_history` idempotent.

---

## 5. Content pipeline

### 5.1 Steps

1. **Structure parser**
   - Index page → chapters, counts, page ranges.
   - Answer keys → answers, ranges, bonus/dropped notes.
   - Section headings → chapters for C1 and C11.
   - C11 Markdown answer key → answers, option letters, MSQ sets and written solutions.
   - Removed-topic lists.
   - Solution links from annotations/page text.

2. **OCR**
   - OpenAI vision model, page-level structured JSON.
   - Returns per-question number, chapter, type, stem, options, figure boxes, source regions, confidence.
   - LaTeX for all mathematics; no solving.
   - Cached per page hash.
   - Re-run per-question crops if page-level validation fails.

3. **Figure and fallback assets**
   - Crop figure boxes.
   - Remove light-gray/pink watermark pixels.
   - Save WebP.
   - Save a cleaned source crop for fallback.
   - Flag figures where cleaning removes significant dark pixels.

4. **Validation**
   - Exactly one answer per question.
   - MCQ has four options.
   - Numerical has no options.
   - Balanced LaTeX delimiters.
   - No empty/duplicate question numbers.
   - Figure-reference sanity.
   - Duplicate detection by normalized text hash + figure perceptual hash.
   - Flagged rows have `ocr_status = needs_review`.

5. **QA (build-time only)**
   - Contact sheets with source crop, rendered LaTeX and flags.
   - Build-time review screen/CLI to fix text, answers, chapters and figures.
   - Overrides stored separately and reapplied on rebuild.
   - Never shipped in the desktop app; no runtime OCR or editing.

6. **Pack build**
   - Emit `.jeepack` with manifest, JSONL content, assets and QA report.
   - Compute SHA-256 checksums.

### 5.2 OCR failure policy

- Text is shown by default only when `ocr_status = ok`.
- `needs_review` and `failed` render the source image automatically.
- “View original” is always available.
- This guarantees a usable question even when OCR is imperfect.

### 5.3 Watermark policy

- Prompt excludes logos, names, headers, footers, QR codes and page numbers.
- Figure crop cleaning targets pale/low-saturation and pink-tinted pixels.
- Black linework and dark shading are preserved.
- Best-effort only; dark overlapping watermarks are flagged, not inpainted.

### 5.4 Deduplication across PDFs

The same question may appear in a yearly set, the theoretical set, the circuits set, or a later content pack. Deduplication runs at ingest and after every pack import.

**Signals**
- normalized text hash
- MinHash/Jaccard similarity over stem tokens
- perceptual hash (pHash) of source crop and figures
- answer + option signature
- subject/chapter blocking to avoid cross-topic false positives

**Process**
1. Block candidates by subject and chapter.
2. Find exact hashes, near-text matches and perceptual-hash matches.
3. Create a duplicate cluster when at least two strong signals agree.
4. Choose one canonical question per cluster:
   - original-year source preferred;
   - valid OCR status;
   - complete answer/options;
   - best figure quality;
   - available video solution as a tie-breaker.
5. Mark other records `duplicate_of = canonical_id`.
6. Medium-confidence matches go to a manual QA queue; they are not automatically merged or ignored.
7. Non-canonical records remain for provenance and old attempts but are excluded from new-test selection.

**Guarantee**
- No new test can contain two questions from the same cluster.
- The release gate requires zero unresolved medium/high-similarity clusters.
- The dedupe report lists every cluster, match scores, canonical choice and unresolved cases.
- Coverage and dedupe work together: dedupe prevents duplicate content; coverage prevents repeating the canonical question across tests.

### 5.5 Rank Booster answer key and solutions

- Source: `qbank/JEE 2027 Challenges/Challenge 11_Rank Booster Questions Physics_AnswerKey.md`
- Parsed by `tools/rank_booster_key.py` into `data/rank_booster_key.json`.
- 260 answers across 16 chapters.
- Answer split: 185 MCQ, 69 numerical, 5 MSQ, 1 text.
- Each entry contains:
  - chapter number and title
  - question number
  - raw answer
  - answer type (`mcq`, `msq`, `numerical`, `text`)
  - option letters for MCQ/MSQ
  - written solution Markdown/LaTeX
- The P3 content pipeline joins this key to OCR-extracted C11 questions by `(chapter, qno)`.
- MCQ/MSQ answers map to option labels; numerical/text answers preserve their display form for scoring and review.
- Written solutions are stored in `questions.solution_md` and shown in review/practice.

### 5.6 OCR model and cost

**GPT-4.1 is multimodal** (text + image input), so it can do the task, but it is a poor value choice for this project: $2/M input and $8/M output, and it is marked deprecated. A full run would land around or above the $5 budget.

**Selected primary model: `gpt-6-luna`**

- Input modalities: text, image
- Structured outputs supported
- Pricing: $0.10/M input, $0.50/M output
- Reasoning effort: `none` for OCR transcription
- ~1,050,000 context window

**Escalation model: `gpt-6.1-terra`**

- Used only for pages that fail validation or need a second pass
- $1/M input, $5/M output

**Cost control**

- Use the Batch API for the full extraction: 50% lower than standard.
- P2 bake-off measured **7 pages / 58 questions** across C1, C2, C7, C9, C14 and C15:
  - 0 missing/extra printed labels
  - 0 schema validation issues
  - **$0.0175 standard**, **$0.0088 batch**
- Terra comparison on C2 page 6: same 8/8 questions, slightly nicer LaTeX typography (`\dfrac`, `\mathrm`), but **10× Luna's cost** ($0.0105 vs $0.0011).
- Approximate standard cost per page: **$0.001–$0.002**.
- 500 pages plus retries: comfortably under **$5**, typically **under $1**; Batch reduces this further.
- Page-level validation and retry only on failures prevents runaway cost.
- Cache responses by page hash; no duplicate API spend.

**P2 outcome**

- Luna is accepted as the primary model.
- Terra stays as escalation only.
- Figure bounding boxes are the weakest signal; P3 will prefer PDF image chunks and use model boxes as hints.
- Chapter labels and question types need normalization/cross-checks in P3.

**P3 result**

- 326 pages, 2,187 questions, 0 OCR errors.
- After P3.5 manual review: 2,187 accepted, 0 OCR/crop issues, 2,118 test-eligible, 2,187 practice-eligible.
- 66 duplicates in 59 clusters.
- 2,187 source images, 779 figure crops.
- 705 questions have figures; 15 figure flags accepted after visual review.
- Total OCR cost: **$0.366**.
- Seed pack: `data/seed.jeepack` (62.1 MiB).
- Remaining text-only answers are excluded from automatic scoring only where necessary.

**Configuration**

```
OPENAI_MODEL=gpt-6-luna
OPENAI_ESCALATION_MODEL=gpt-6.1-terra
OPENAI_USE_BATCH=true
```

### 5.7 Manual review & crop repair tool

The manual review tool is part of the build-time codebase, not a throwaway script. It is used before every content-pack release.

**Architecture**

- `tools/review_app.py` — local FastAPI server
- `tools/review_ui.html` — static HTML/JS review interface
- Binds only to `127.0.0.1`
- No React/Tauri dependency
- No student data access
- Reads `data/content/questions.jsonl`, PDFs and generated assets
- Writes `data/review/overrides.json`

**Review queues**

- review priority
- OCR issues
- crop issues
- with figures
- figure issues
- multi-page questions
- all questions

**Crop editor**

- full-page view with page tabs
- question-crop and figure-crop modes
- drag to draw new boxes
- per-box delete
- clear all boxes on the current page
- immediate source/figure regeneration on save

**Content editor**

- stem Markdown/LaTeX
- A–D options
- type
- raw answer
- chapter
- written solution
- approve / skip workflow

**Figure sanity heuristics**

- blank figure
- dense/halftone figure
- low resolution
- oversized/tiny figure box
- missing figure file

**Multi-page support**

- page set is derived from question page, crop regions and figure boxes
- filter for questions spanning more than one page
- source crop can stack regions from multiple pages

**Override model**

`data/review/overrides.json` stores:

- edited stem/options/type/answer/chapter/solution
- source-crop regions
- figure boxes
- approval state
- regenerated crop/figure issue state
- update timestamp

The rebuild pipeline applies overrides last, regenerates crops/figures, then recomputes QA. Chapter assignment is intentionally derived from source/index data, not from the review form, to prevent accidental chapter corruption.

**Security**

- localhost only
- asset path traversal checks
- no uploads
- no production-app route

**Testing**

- pytest covers review endpoints, filters, override application and figure/crop heuristics
- current suite: 85 tests

---

## 6. Content packs and updates

### 6.1 Pack format

```
manifest.json
content.jsonl
assets/
qa_report.json
```

`manifest.json` includes:

- pack ID and version
- schema version and minimum app version
- subject, exam, year, collection
- pack type: `yearly`, `topical`, `subject_expansion`, `custom`
- question/asset counts
- SHA-256 checksums
- retire/replace lists

### 6.2 Pack types

| Type | Purpose |
|---|---|
| `yearly` | A new year’s PYQ collection |
| `topical` | Additional questions for one or more chapters |
| `subject_expansion` | A new subject or a large subject update |
| `custom` | User/teacher-authored questions, including CSV/JSON imports |

Multiple packs can target the same subject and chapter. Questions are additive; a pack never replaces the bank.

### 6.3 Import flow

1. Validate manifest, schema, zip entries, asset paths, counts and duplicate references. Per-file SHA-256 enforcement is planned for P10.
2. Stage assets into a temporary directory inside the assets root.
3. Begin SQLite transaction.
4. Upsert chapters, collections, questions, options, answers, figures, links and dedupe metadata.
5. Cross-PDF dedupe is computed by the build pipeline; import validates cluster/`duplicate_of` references and stores the canonical assignment.
6. Mark retired questions.
7. Copy staged assets into the assets root.
8. Validate asset existence and answer completeness.
9. Update content version and pack registry.
10. Commit; roll back entirely on failure.
11. Before upgrading an older schema, write a consistent `VACUUM INTO` backup under `backups/`.

### 6.4 Delivery

- Installer bundles a `seed.jeepack`.
- First launch imports the seed.
- App update imports a newer bundled pack automatically.
- Settings → Content Packs allows manual `.jeepack` import.
- Content packs are additive; student data is untouched.

### 6.5 Corrections and removals

- Same stable ID + higher revision = correction.
- `status = retired` = removed from new tests.
- Old attempts and reviews still resolve the question.
- Pack can include an explicit retire list.

### 6.6 P4 result

The final 62.1 MiB seed pack was imported by the packaged app using the bundled resource:

| Check | Result |
|---|---:|
| Schema version | 2 |
| Questions | 2,187 |
| Chapters | 33 |
| Collections | 12 |
| Options | 8,748 |
| Answers | 2,187 |
| Figures | 779 |
| Video links | 1,624 |
| Assets copied | 2,967 |
| Content packs | 1 |
| Import errors | 0 |
| Second launch | `seed pack already current` |
| Question revisions after re-import | 1 |

The app also resolves a real imported `assets/...` path, renders it through the scoped asset protocol, and records `{"ok":true}` in `content-image-status.json`.

---

## 7. Chapter taxonomy and blueprints

- Every subject has its own chapter tree.
- Questions have one primary chapter and optional secondary chapter tags.
- Blueprints store chapter weights per subject/exam/effective year.
- Initial Physics weights are averaged from actual papers 2019–2026, one vote per year.
- Removed chapters/topics are excluded from weights.
- C15 questions are classified into existing circuit chapters.
- Experimental Skills is a first-class chapter with a 3.0% allocation.
- Students can choose JEE Weightage, Equal or Custom weights in the builder.
- Blueprint weights sum to exactly 100%; rounding adjustments are applied by largest remainder.

Approximate initial Physics weights (25 chapters):

| Chapter | Weight |
|---|---:|
| Modern Physics | 8.0% |
| Ray Optics | 6.0% |
| Current Electricity | 5.8% |
| Electrostatics | 5.6% |
| Moving Charges & Magnetism | 5.6% |
| Rotational Motion | 5.0% |
| Units & Measurement | 4.4% |
| KTG & Thermodynamics | 4.3% |
| EMI | 4.3% |
| Capacitors | 4.1% |
| Kinematics | 4.1% |
| Semiconductors | 3.8% |
| Wave Optics | 3.7% |
| Fluid Mechanics | 3.7% |
| Work Power Energy | 3.3% |
| Gravitation | 3.3% |
| SHM | 3.3% |
| Waves | 3.1% |
| Laws of Motion | 2.7% |
| COM & Collision | 2.7% |
| AC | 2.7% |
| EM Waves | 2.7% |
| Thermal Properties | 2.6% |
| Mechanical Properties of Solids | 2.2% |
| Experimental Skills | 3.0% |
| **Total** | **100.0%** |

### 7.1 Multi-subject architecture

The schema is subject-agnostic from the first release.

- `subjects` rows for Physics, Mathematics and Chemistry.
- Each subject has its own chapter tree, blueprint weights and collections.
- `subject_weights` defines default mixed-test allocation; JEE-style tests start with equal subject weight.
- Test builder: subject chips at the top; chapter selection, type mix and weightage are scoped to the chosen subject(s).
- Mixed test: allocate total questions across subjects, then chapter weights within each subject.
- Exam UI: subject tabs; each subject has Section A (MCQ) and Section B (numerical).
- Coverage: question IDs include the subject; the per-mode ledger works unchanged. A mixed test’s scope includes all selected subjects.
- Results: subject-wise and chapter-wise breakdowns.
- Adding a subject is a data/taxonomy operation, not a schema migration.

### 7.2 Adding more questions to a subject

Supported through two additive paths:

1. **Official yearly/topical packs** — new PDFs processed through the ingestion pipeline.
2. **Custom pack/CSV/JSON import** — bulk content prepared externally and imported into the app.

There is no in-app question editor. Corrections, LaTeX fixes, chapter remapping and OCR re-runs happen in the build-time Python/QA tools. The app is read-only for question content.

Custom question import fields:

```
subject, chapter, type, stem_md,
option_a_md … option_d_md, answer,
answer_values, year, solution_url,
figure_paths, tags
```

Validation before commit:

- subject and chapter exist
- MCQ has four options; numerical has none
- answer exists and is compatible with type
- LaTeX delimiters balanced
- figure paths resolve
- duplicate fingerprint check

Custom questions use `usr:` IDs, live in a `My Questions` collection, and participate in chapter selection, weights, coverage, practice and review exactly like bundled questions. User content can be exported separately from progress.

### 7.3 Chemistry rendering

- KaTeX `mhchem` for formulae, reactions, arrows and states.
- Organic structures and complex diagrams remain cleaned figures.
- OCR prompt extended for reaction conditions, subscripts, superscripts and chemical notation.
- Chemistry-specific QA samples.

### 7.4 Mathematics rendering

- KaTeX for equations, matrices, vectors, limits, integrals and coordinate geometry.
- Graph/geometry figures cropped and cleaned.
- Maths-specific QA samples.

---

## 8. Coverage engine

### 8.1 Model

Coverage is per mode:

```
coverage(mode, question_id, seen_count, cycle, first_seen_at, last_seen_at)
```

Modes: `mini`, `chapter`, `custom`, `rank_booster`, `practice`. Revision attempts never write coverage.

`cycle` is the coverage scheduling pass for the question in that mode. It normally increments by one when the question is served, but a manual reset may advance it to start a fresh pass.  
`cycle = 0` or no row means unseen.  
`seen_count` is the authoritative total number of times the question has been served.  
`last_seen_at` is used for least-recently-seen ordering and cross-mode preference.

**Coverage rows are append/update only. Rollover and reset never delete rows.**

### 8.2 Eligibility

Eligible questions are determined by the current builder scope:

- chapters
- collections
- years
- type
- removed-topic inclusion
- `test_eligible` questions only
- `duplicate_of IS NULL` (non-canonical duplicates excluded)
- weak chapters
- video/diagram filters

### 8.3 Selection rule

1. Compute the effective cycle for every eligible question:  
   `effective_cycle = coverage.cycle` if a row exists, otherwise `0`.
2. Let `min_cycle` be the minimum effective cycle in the current scope.
3. The candidate pool is every eligible question at `min_cycle`.
4. If the candidate pool is smaller than the requested count:
   - cap the test at the candidate-pool size;
   - show a warning;
   - do not borrow questions from a higher cycle.
5. Select from the candidate pool, ordered by:
   - cross-mode preference: questions not seen in other modes first;
   - `last_seen_at` ascending (least recently seen);
   - deterministic random tie-break.
6. On submission or practice reveal, for each selected question:
   - `cycle = min_cycle + 1`
   - `seen_count = seen_count + 1`
   - `first_seen_at = COALESCE(first_seen_at, now)`
   - `last_seen_at = now`
7. A new exposure pass is reached naturally when every question at `min_cycle` has been served. There is no global cycle reset and no row deletion.
8. Newly imported questions have no coverage row, are treated as cycle `0`, and therefore enter before any repeat.

This preserves `seen_count` and `last_seen_at` across rollovers, so least-recently-seen ordering and cross-mode preference remain valid forever.

### 8.4 Reservations

- Creating a test reserves its questions in `attempt_questions` with an active attempt.
- Active reservations are excluded from other tests in the same mode.
- On submit, coverage is written.
- On discard/abandon, reservations are released.
- On crash/reload, the active attempt is resumable.

### 8.5 Weighted allocation

- Chapter quotas are computed with largest-remainder allocation.
- If a chapter lacks unseen questions, its quota is redistributed to chapters with unseen questions.
- MCQ/numerical quotas are allocated next; if a type is insufficient, the split shifts with a warning.
- The actual distribution is previewed before starting.

### 8.6 Reset

- Per-mode reset with confirmation.
- Reset does **not** delete coverage rows.
- It sets every eligible question in the current scope to `cycle = max(cycle) + 1`, preserving `seen_count`, `first_seen_at` and `last_seen_at`.
- Unseen questions remain at effective cycle `0` and are still selected first.
- The next selection starts a fresh exposure pass for that scope without losing LRU or cross-mode history.
- Reset does not delete attempts, mistakes or bookmarks.
- A separate “Erase all student data” action may delete coverage, but only as a full data wipe with explicit confirmation.

### 8.7 P5 result

The coverage/selection engine is implemented in Rust with no UI dependency:

| Module | Responsibility |
|---|---|
| `mode.rs` | Mode and question-type enums |
| `scope.rs` | Scope filters and eligibility queries |
| `coverage.rs` | Ledger writes, reset, progress and reservations |
| `selection.rs` | Min-cycle pool, allocation, type mix and plan preview |
| `blueprints.rs` | JEE Physics weights, equal weights and validation |

Verified against the real seed pack:

```text
imported 2187 questions from 0.1.0
mini pass 1: min_cycle=0 selected=10 warnings=[]
  types: mcq=7, numerical=3
  after pass: seen=10 unseen=2108 percent=0.47%
mini pass 2: selected=10 repeats=0 min_cycle=0
reset mini: advanced 10 rows without deleting history
revision coverage writes: 0
rank booster: selected=5 min_cycle=0 warnings=[]
walkthrough ok
```

Schema v3 adds `idx_coverage_question`; the real app database migrated from v2 to v3 with an automatic pre-migration backup and all 2,187 questions preserved.

---

## 9. Test engine

### 9.1 Modes

- `mini` — full-syllabus short test
- `chapter` — selected chapters
- `custom` — full filter control
- `rank_booster` — C11 Rank Booster collection only, own 16-chapter taxonomy and coverage cycle
- `revision` — mistakes/bookmarks/manual reattempt, no fresh coverage
- `practice` — untimed, instant check, persisted as practice sessions/items

### 9.2 Test lifecycle

1. Builder validates scope and previews allocation.
2. `create_test` command:
   - builds eligible pool
   - computes quotas
   - applies coverage
   - reserves questions
   - persists attempt
3. Exam UI loads question view models (no answers/solutions).
4. Responses autosave through `save_response`.
5. Submit:
   - scores each response
   - writes correctness/marks at time
   - updates coverage for mini/chapter/custom only
   - writes mistake events idempotently
   - marks attempt submitted
6. Results/review load correct answers and solutions.

### 9.3 Scoring

- MCQ: +4 correct, −1 incorrect, 0 unattempted.
- MSQ (Rank Booster multiple-correct): +4 only for the exact correct set, 0 otherwise for v1.
- Numerical: +4 correct, 0 incorrect.
- Numerical answers support:
  - exact value
  - inclusive range (`min_value`–`max_value`)
  - tolerance
- Selection uses `test_eligible`, not a blanket bonus/dropped rule:
  - normal questions are eligible;
  - bonus questions with a verified/corrected answer are eligible;
  - dropped questions are excluded from timed tests;
  - `practice_eligible` can allow dropped questions in practice/review.
- Custom marking scheme is stored with the attempt.
- Revision attempts follow the configured marking but never update fresh-test coverage.

### 9.4 Timer and resume

- Attempt stores `started_at` and duration.
- Remaining time is computed from wall clock, not a local interval.
- Auto-submit at zero.
- Reload/resume restores answers, palette state and remaining time.

### 9.5 P8 exam and practice result

The exam player is live at `#/test/<attemptId>`:

- Instructions gate before the timer starts.
- Section A/B tabs and a sticky NTA-style palette.
- MCQ, MSQ and numerical input with an on-screen keypad.
- Figure zoom and source-image fallback.
- Autosaved responses, visited state and marked-for-review state.
- Auto-submit at zero and a pre-submit summary.
- Submitted scorecard; full review remains P9.

Practice is live at `#/practice` and `#/practice/<sessionId>`:

- Chapter-scoped sessions.
- One question at a time with instant check.
- Correct answer, written/video solution and separate practice coverage.
- Checked items and sessions persist; re-checking is idempotent.
- Saved-session resume card.

Paper order is always Section A (MCQ/MSQ) first, then Section B (numerical). Figures render before choices, formula-heavy options use a two-column grid, choices are always last, and the manual source-image toggle was removed. Exiting without submitting opens an in-app confirmation dialog and then releases reservations without writing coverage or mistakes, so those questions return to the pool.

Migration v6 adds `attempts.begun`, `attempt_questions.marked_for_review` and `attempt_questions.visited`. Migration v7 reorders existing attempts to Section A before Section B. The real app database migrated from v6 to v7 with a pre-migration backup and all 2,187 questions preserved.

### 9.6 P9 results and history result

- `#/results/<attemptId>` scorecard with chapter breakdown and weak chapters.
- `#/review/<attemptId>` with all/correct/incorrect/unattempted/marked filters.
- Correct answer, your answer, written solution and external video solution.
- Bookmark/unbookmark and **Reattempt incorrect** → Revision.
- `#/history`, `#/mistakes`, `#/bookmarks` with resume/result/review links.
- Multi-select mistakes/bookmarks → Revision.
- Progress export/import UI.
- Review payload carries `marked`, `visited` and `bookmarked`.
- Weak chapters are ranked from submitted-attempt accuracy.
- History can delete an attempt: unique questions return to unseen, shared coverage is decremented, and attempt mistakes are removed.
- Abandoned attempts are deleted immediately and never appear in history.

---

## 10. Frontend architecture

### 10.1 Routes / screens

| Route | Screen |
|---|---|
| `/` | Home dashboard, coverage summary, quick links |
| `/build/mini` | Mini Mock builder |
| `/build/chapter` | Chapter-wise builder |
| `/build/custom` | Custom builder |
| `/test/:attemptId` | Exam interface |
| `/practice` | Practice setup and session |
| `/results/:attemptId` | Results |
| `/review/:attemptId` | Question-wise review |
| `/history` | Attempt history |
| `/mistakes` | Mistake notebook |
| `/bookmarks` | Bookmarked questions |
| `/browse` | Read-only Question Browser with search/filter/report |
| `/settings` | Content packs, coverage, export/import, data reset |

There is no in-app admin or content-editing route.

### 10.2 State management

- Server state comes from Rust commands.
- Exam session state is a reducer/store with unit tests:
  - current question
  - responses
  - palette statuses
  - timer
  - submit state
- No direct database access from React components; all data goes through typed command wrappers.

### 10.3 Design system

- NTA light CBT:
  - white question surface
  - light gray chrome
  - blue primary actions
  - green/red/purple palette statuses
  - clear typography hierarchy
- Design tokens for colours, spacing, radii, shadows and typography.
- Components: buttons, inputs, chapter chips, steppers, palette cells, modals, progress bars, math block, figure viewer.
- Responsive at laptop and small-window widths.
- Keyboard focus and ARIA labels.

### 10.4 P6 command layer result

The Rust/Tauri command layer now covers the complete student flow:

| Area | Commands |
|---|---|
| Content | metadata, chapters, coverage progress, pack preview/import |
| Test | preview, create, resume, save response, submit, results, review, discard |
| Revision | revision-source IDs and revision attempts |
| Practice | start, next, check, session state, end |
| Student data | mistakes, bookmarks, history, settings |
| Maintenance | coverage reset, progress export/import, student-data reset |

All commands return `camelCase` DTOs and a typed `ApiError { code, message }`. Exam DTOs contain no answers or solutions; review and results reject active attempts.

End-to-end mock flow against the real seed pack:

```text
created mini attempt 437ed65b81d59053b93075a6ecb0cb02 with 5 questions (remaining 600s)
submitted: score 1.0/20.0, correct 1, incorrect 4, unattempted 0, accuracy 20.0%
review: 5 questions, first answer ["B"]
history: 1 attempt(s)
practice: phy:c5:141 correct=false coverage_recorded=true answer=["C"]
bookmarks: 1, mistakes: 5
exported progress: 8 tables, 1 attempts
command flow ok
```

Schema v4 adds `practice_items.cycle_at_selection`. The real app database migrated from v3 with a pre-migration backup and all 2,187 questions preserved.

### 10.5 P7 builder UI result

The design system now covers the complete test-entry flow:

| Route | Screen |
|---|---|
| `#/` | Home and per-mode coverage dashboard |
| `#/build` | Mode chooser |
| `#/build/mini` | Mini Mock builder |
| `#/build/chapter` | Chapter-wise builder |
| `#/build/custom` | Custom builder with manual allocation |
| `#/build/rank` | Rank Booster builder with 16-chapter scope |
| `#/browse` | Read-only Question Browser |
| `#/settings` | Storage and coverage-reset shell |

Builders preview through the real Rust selection command: coverage, chapter distribution, type split and warnings all come from the engine. Rank Booster is fixed to `phy:c11` and keeps its independent coverage cycle. The fresh yearly modes exclude the Rank Booster collection.

The Question Browser renders Markdown with KaTeX maths, opens a full question/option/answer review dialog, and hides internal `phy:…` IDs from the UI. It adds local reports; migration v5 adds `question_reports`. The real app database migrated from v4 to v5 with all 2,187 questions preserved.

```text
seed pack already current
schema 5
2,187 questions
question_reports table present
```

---

## 11. Rendering pipeline

1. Sanitize Markdown/HTML with DOMPurify.
2. Render Markdown with GFM tables.
3. Run KaTeX auto-render on `$...$`, `$$...$$`, `\(...\)`, `\[...\]`.
4. When the Chemistry pack is installed, enable the KaTeX `mhchem` extension for `\ce{...}` reactions and formulae.
5. Render figures as local assets.
6. If `ocr_status != ok` or the user requests it, render the cleaned source image instead.
7. Never fetch remote assets at runtime.

---

## 12. Security and privacy

- No accounts, no telemetry, no runtime network calls.
- All student data is local.
- OCR is a build-time process; page images may be sent to OpenAI during content preparation only.
- The shipped app has no OCR, content editor, or answer/LaTeX correction capability.
- Content packs are validated before import.
- SQLite is opened only by the app process.
- Answers are not exposed to the exam UI until submission.
- Local data is not tamper-proof against a technically determined user; this is a study app, not a high-stakes proctoring system.

---

## 13. Testing strategy

**Policy: every code module must have unit tests. No feature is complete without tests.**

### 13.1 Layers

| Layer | Test type | Tools |
|---|---|---|
| Rust domain (coverage, selection, scoring, IDs, validation) | Unit tests | `cargo test` |
| Rust repositories and migrations | Integration tests with temp SQLite | `cargo test` |
| Content-pack import | Integration tests with fixture packs and rollback cases | `cargo test` |
| Python parsers (index, answer key, links, taxonomy) | Unit tests with text fixtures | `pytest` |
| OCR orchestration | Unit tests with a mocked provider; cache tests | `pytest` |
| Figure cropping and watermark cleaning | Unit tests with synthetic images | `pytest` |
| Pack builder | Golden-file tests | `pytest` |
| React utilities and reducers | Unit tests | Vitest |
| React components | Behaviour tests | Vitest + Testing Library |
| Manual review app | Endpoint/filter/override tests | pytest + FastAPI TestClient |
| Full UI and packaged flows | Manual release QA | Checklist |
| Installer smoke | Manual/CI smoke | Platform runners |

### 13.2 Required test cases

**Coverage**
- unseen selection
- minimum-cycle selection
- partial pass: selected rows move to `min_cycle + 1`, remaining rows stay at `min_cycle`
- scope exhaustion → next exposure pass
- cap when insufficient at the minimum cycle
- rollover preserves `seen_count` and `last_seen_at`
- newly imported questions at cycle 0
- cross-mode preference after rollover
- reservation and release
- reset advances cycle without deleting rows
- reset isolation per mode

**Selection**
- largest-remainder allocation
- JEE/equal/custom weights
- blueprint weights sum to 100.0% including Experimental Skills
- redistribution when a chapter is exhausted
- MCQ/numerical quota shifting
- removed-topic exclusion
- `test_eligible` exclusion
- non-canonical duplicate exclusion
- never select two questions from one duplicate cluster
- dedupe cluster exclusion
- no-answer exclusion
- stable random seed
- multi-subject allocation and per-subject chapter weights
- mixed-subject coverage isolation

**Scoring**
- MCQ correct/incorrect/unattempted
- MSQ exact-set scoring
- numerical exact value
- numerical inclusive range
- numerical tolerance
- custom marking
- bonus with verified answer is test-eligible
- dropped with known answer is practice-only
- stored correctness at attempt time
- revision attempt uses configured marking

**Database**
- migrations from empty and previous schema
- upsert by stable ID
- revision increments
- retire and resolve old attempt
- content import transaction rollback
- asset missing failure
- backup creation
- custom user-question IDs and origin
- subject/taxonomy expansion without schema rewrite
- practice session/item persistence
- re-checking a practice item is idempotent
- mistake event uniqueness
- revision attempt does not write coverage
- canonical/duplicate assignment across collections
- content-pack import runs dedupe

**Pipeline**
- index count parsing
- answer-key parsing including bonus/dropped/ranges
- question-number gaps
- multi-column question grouping
- LaTeX validation
- watermark removal on synthetic pink/gray images
- OCR confidence → fallback status
- exact duplicate across two PDFs
- near duplicate with OCR variation
- similar stem with different numerical values is not merged
- duplicate with shuffled options is clustered
- duplicate with different source images is clustered by text/answer
- dedupe report lists unresolved medium-confidence clusters
- C11 Markdown key parses 260 answers across 16 chapters
- C11 MCQ/MSQ/numerical/text classification
- C11 written solutions join correctly to OCR questions
- custom CSV/JSON import validation
- chemistry reaction/`mhchem` transcription sample

**Frontend**
- answer selection and clearing
- palette status transitions
- timer and auto-submit
- navigation and mark-for-review
- numerical keypad validation
- result filtering
- content-pack import preview
- custom question import preview
- read-only Question Browser search/filter/report
- packaged-build image from app-data assets renders through `convertFileSrc`
- CSP allows `asset:`, `http://asset.localhost` and `https://asset.localhost`
- default Windows http asset URL and optional `useHttpsScheme` https URL both render
- non-scoped files are blocked
- missing asset fallback
- subject tabs and section grouping
- chemistry `mhchem` rendering
- accessibility labels

### 13.3 Quality gates

- Rust: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`
- Frontend: ESLint, `tsc --noEmit`, `vitest run`, coverage threshold
- Python: Ruff/Black, `pytest`, coverage threshold
- Manual QA: release checklist for UI, timer, palette, keypad, asset rendering and installers
- Build: macOS and Windows installers
- Coverage target: ≥90% lines/branches for Rust core and Python parsers; ≥80% for UI utilities/components.

---

## 14. Build and release

### 14.1 Local build

```
npm install
npm run tauri dev
npm run tauri build
```

### 14.2 CI

GitHub Actions matrix:

- macOS: universal `.dmg`
- Windows: x64 `.msi`/`.exe`
- lint, typecheck, unit tests and integration tests on Linux/macOS
- artifact upload

### 14.3 Signing

- Unsigned first release, with install instructions for Gatekeeper and SmartScreen.
- Apple Developer ID and Windows code-signing can be added later with certificates.

---

## 15. Risks and mitigations

| Risk | Mitigation |
|---|---|
| OCR errors in dense math | Bake-off, validation, source-image fallback, build-time QA review |
| Multi-column/split questions | Page-level vision extraction + per-question retry + QA |
| Watermarks overlap diagrams | Best-effort cleaning, flagging, original retained |
| C11 written solutions/MSQ parsing | C11 key parser, 260/260 fixture tests |
| Large asset bundle | WebP compression, installer compression, pack updates |
| Cross-platform build friction | GitHub Actions, unsigned install docs |
| Coverage vs JEE weightage conflict | Redistribute and show actual distribution |
| Content corrections break history | Stable IDs, revisions, retire status, attempt-time correctness |
| Single-profile data loss | Export/import progress, backups before migrations |
| Unsigned app warnings | Documented install flow; optional signing later |
| Chemistry OCR and organic structures | Extended prompt, `mhchem`, figure fallback, chemistry QA samples |
| Custom import malformed rows | Per-row validation preview, transactional commit, clear error report |
| Multi-subject allocation bugs | Dedicated subject-allocation tests and explicit preview |
| Content-blur across subjects | Subject-scoped IDs and coverage queries |
| Duplicate question across PDFs | Multi-signal dedupe + canonical clusters + release QA gate |
| Near-duplicate false merge | Manual review queue for medium-confidence clusters |
| Manual crop edits corrupt metadata | Chapter fields ignored in overrides; asset/QA recomputation on rebuild |

---

## 16. Milestones

| Milestone | Deliverable |
|---|---|
| M0 | Approval of these documents |
| M1 | Tauri + React + Rust scaffold, SQLite schema, migrations, asset protocol/CSP, CI skeleton |
| M2 | OCR bake-off and prompt/model decision |
| M3 | Structure parser, answer-key parser, full OCR, QA report |
| M4 | Figure cropping, watermark cleaning, seed content pack |
| M5 | SQLite import, content packs, coverage engine, selection engine |
| M6 | NTA exam UI, practice, results, review, history |
| M7 | Mistakes, bookmarks, weak chapters, export/import |
| M8 | Windows/macOS installers, manual release QA, release candidate |
| M9 | Multi-subject foundation + Mathematics content |
| M10 | Chemistry content, `mhchem` rendering and QA |
| M11 | Official expansion packs + custom question import |
| M12 | Read-only Question Browser and report-question flag |

---

## 17. Decision log

| # | Decision | Reason |
|---|---|---|
| 1 | Tauri v2 desktop app, not browser | Easy distribution, native window, small footprint |
| 2 | Windows + macOS installers | Student distribution targets |
| 3 | React + TypeScript + Vite | Maintainable, testable UI |
| 4 | Rust core + SQLite | Strong typing, performance, testability, answer isolation |
| 5 | Single local SQLite DB | Simpler backup, export and content updates |
| 6 | Content packs + installers | New content without losing student data |
| 7 | Stable question IDs | Coverage/history survive updates |
| 8 | OpenAI OCR: GPT-6 Luna primary, Terra escalation, Batch API | Best value under $5; measured ~$0.001–0.002/page |
| 9 | Text + LaTeX primary, source image fallback | Native feel with safety net |
| 10 | NTA light CBT interface | Real exam feel |
| 11 | Four test modes: Mini Mock, Chapter-wise, Custom, Rank Booster | User preference; no named presets |
| 12 | Mini Mock defaults to JEE weightage | Realistic full-syllabus practice |
| 13 | Weightage switchable to Equal/Custom | Student control |
| 14 | Per-mode no-repeat coverage | User requirement |
| 15 | Cap instead of silent repeat | Preserves coverage guarantee |
| 16 | No difficulty tagging | User preference |
| 17 | Review mistakes/bookmarks separate | Avoids conflict with no-repeat tests |
| 18 | C10 excluded, C13 deferred, C11 keyed and included | Content readiness |
| 19 | Single student profile | Simpler first release |
| 20 | Unit tests mandatory for every module | Quality requirement |
| 21 | Best-effort watermark removal | Source constraints |
| 22 | Physics first; Maths and Chemistry via packs | Future expansion without schema rewrite |
| 23 | MCQ + numerical now; MSQ for Rank Booster | C11 includes multiple-correct questions |
| 24 | 2,187 ready questions at launch | C1–C11, C14, C15 |
| 25 | Subject-agnostic schema and per-subject blueprints | Add Maths/Chemistry without rewrites |
| 26 | Additive yearly/topical/subject-expansion packs | Grow each subject’s bank over time |
| 27 | Custom CSV/JSON question import, no in-app editor | Bulk additions without shipping content-editing UI |
| 28 | Subject-level allocation before chapter weights | Correct mixed-subject tests |
| 29 | `mhchem` for Chemistry rendering | Proper reactions and formulae |
| 30 | User questions use `usr:` IDs | Stable coverage/bookmarks/history |
| 31 | Coverage rollover is append-only; never delete rows | Preserve `seen_count`/`last_seen_at` for LRU and cross-mode preference |
| 32 | Select from the minimum cycle in scope; cap when insufficient | Guarantees no-repeat in each mode/scope |
| 33 | Reset advances cycle instead of deleting coverage | Fresh pass with history intact |
| 34 | No in-app admin panel; QA/OCR re-runs in build-time tools | Keeps shipped app offline and simple |
| 35 | Read-only Question Browser + local report flag | Student can browse/report without editing content |
| 36 | Revision mode + practice session/item persistence | Correct coverage and idempotent mistake tracking |
| 37 | Numerical answers stored as exact/min/max/tolerance | Supports ranges and tolerance scoring |
| 38 | Experimental Skills weight = 3.0%; theory weights normalized to 97% | Blueprint sums to 100% with 25 chapters |
| 39 | `official_status` + `test_eligible`/`practice_eligible` | Bonus/dropped questions handled precisely |
| 40 | Tauri asset protocol scoped to app-data assets; CSP allows `asset:`, http and https localhost | Imported images render in packaged builds on all platforms |
| 41 | Cross-PDF dedupe with canonical clusters; non-canonical excluded from tests | Prevents the same question from multiple PDFs appearing twice |
| 42 | Release gate requires zero unresolved medium/high-similarity dedupe clusters | Makes the no-duplicate guarantee reviewable |
| 43 | No Playwright/WebdriverIO in v1; manual release QA checklist | Keeps test stack simple and avoids unsupported packaged-webview automation |
| 44 | C11 Rank Booster included with MD key + written solutions | 260 additional keyed questions |
| 45 | Separate Rank Booster test mode and coverage cycle | Keeps this collection independent from yearly pools |
| 46 | MSQ full-mark scoring for v1 | C11 contains multiple-correct questions |
| 47 | Manual review/crop tool is part of `tools/`, build-time only | Repeatable, testable content QA; never shipped in student app |
| 48 | Chapter assignment is not editable via review overrides | Prevents accidental chapter corruption |

---

## 18. Open items before coding

1. **Approval of these documents.**
2. Add `OPENAI_API_KEY` to the root `.env` (placeholder created).
3. ~~C11 answer keys~~ — supplied and parsed (260 answers, 16 chapters).
4. Optional Apple/Windows signing certificates.
5. Confirm the final list of Custom filters.
6. Confirm the subject expansion order: Mathematics first, Chemistry second.
