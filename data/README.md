# Data

This directory is intentionally empty in the public repository.

The following are **not committed**:

- JEE question-bank PDFs (`qbank/`)
- OCR page renders and cache files
- extracted `questions.jsonl`
- cropped source images and figures
- QA reports and contact sheets
- manual-review overrides
- generated `seed.jeepack`
- Rank Booster answer-key artifacts

They contain copyrighted material, large binary assets or generated output from a private content pipeline.

## Local development

The app can start with an empty bank. Supply a seed pack explicitly when you have one:

```bash
JEE_BOOSTER_SEED_PACK=/absolute/path/to/seed.jeepack npm run tauri dev
```

`tauri dev` also falls back to `data/seed.jeepack` when that file exists locally.

Custom questions can be imported from **Settings → Import questions** using JSON, JSONL or CSV.
