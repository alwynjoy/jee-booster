# Data

`seed.jeepack` is included in this repository and is bundled into the desktop
app. It contains the generated Physics question bank: 2,187 questions across 33
chapters, 12 sources and 779 figures. The app imports it into the local SQLite
database on first launch.

The following are **not** committed:

- JEE question-bank PDFs (`qbank/`)
- OCR page renders and cache files
- intermediate `data/content/` extraction output
- manual-review overrides
- Rank Booster answer-key artifacts

Those are copyrighted source material or intermediate output from the private
content pipeline. Rebuilding the pack from scratch requires the original PDFs.

## Local development

`tauri dev` automatically uses `data/seed.jeepack` when present. An alternative
pack can be supplied explicitly:

```bash
JEE_BOOSTER_SEED_PACK=/absolute/path/to/seed.jeepack npm run tauri dev
```

Additional packs can be installed from **Settings → Content pack**.

## Credits

The bundled Physics bank is derived from the free curated JEE Physics PYQ set by
**Eduniti — Physics by Mohit Goenka (IIT Kharagpur)**. Special thanks to Mohit
Goenka Sir and the Eduniti team.
