# Build-time tools

These tools are **not shipped** in the desktop app. They produce the content
packs consumed by the app.

## Source material

The pipeline reads copyrighted JEE PDFs from `qbank/` and writes intermediate
output to `data/`. `qbank/` and the intermediate files are not part of this
repository, so the pipeline commands below only work when you have the source
material locally. `data/seed.jeepack` is committed and is the pack bundled into
the app. Tests that need the PDFs are skipped automatically when they are absent.

## Environment

Create/edit the repository root `.env`:

```bash
OPENAI_API_KEY=sk-...
OPENAI_MODEL=gpt-6-luna
OPENAI_ESCALATION_MODEL=gpt-6.1-terra
OPENAI_USE_BATCH=true
```

The key is used only by the build-time OCR pipeline. It is never bundled into
the Tauri app and is ignored by git.

## Rank Booster key

The Challenge 11 answer key is parsed into `data/rank_booster_key.json`:

```bash
python3 tools/rank_booster_key.py
```

Output: 260 answers across 16 chapters, including answer text, option letters
and written solutions.

Run tests:

```bash
python3 -m pytest tools/tests
```

## Install dependencies

```bash
python3 -m pip install -r tools/requirements.txt
```

## OCR bake-off (P2)

```bash
python3 -m tools.ocr.bakeoff
```

Artifacts:

```
data/ocr_cache/pages/...
data/ocr_cache/responses/...
data/ocr_bakeoff/report.json
data/ocr_bakeoff/<source>_p<page>_<model>.json
```

The bake-off uses GPT-6 Luna by default and runs Terra only on the C2 page-6
comparison. Total measured sample cost: **$0.0175 standard**.

## Full extraction (P3)

```bash
python3 -m tools.content.extract_all --workers 6 --budget 4.0
python3 -m tools.content.assemble
python3 -m tools.content.build_pack
```

Outputs:

```
data/ocr_pages/...
data/content/questions.jsonl
data/content/manifest.json
data/content/qa_report.json
data/content/duplicates.json
data/content/qa_contact_sheet.html
data/content/assets/...
data/seed.jeepack
```

After P3.5 manual review: 326 pages, 2,187 questions, 0 OCR/crop issues,
66 duplicates, 2,118 test-eligible, OCR cost **$0.366**, seed pack **62.1 MiB**.

## Manual review app

```bash
python3 -m tools.review_app --port 8765
```

Open `http://127.0.0.1:8765`.

- review priority / OCR / crop / figures / figure issues / multi-page / all
- drag question and figure crop boxes
- edit stem/options/answer/type/chapter/solution
- approve and regenerate assets
- saves overrides to `data/review/overrides.json`

Rebuild after review:

```bash
python3 -m tools.content.assemble
python3 -m tools.content.build_pack
```



