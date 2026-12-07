"""Build the P3 seed content pack and QA artifacts."""

from __future__ import annotations

import argparse
import html
import json
import random
import zipfile
from datetime import datetime, timezone
from pathlib import Path

from tools.content.sources import REPO_ROOT


def _load_questions(content_dir: Path) -> list[dict]:
    path = content_dir / "questions.jsonl"
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def _ocr_cost() -> float:
    total = 0.0
    for path in (REPO_ROOT / "data" / "ocr_pages").glob("*/*.json"):
        try:
            payload = json.loads(path.read_text(encoding="utf-8"))
            total += float(payload.get("costStandardUsd", 0.0))
        except Exception:
            continue
    return round(total, 6)


def _contact_sheet(questions: list[dict], content_dir: Path) -> Path:
    flagged = [q for q in questions if q["ocr_status"] != "ok"]
    rest = [q for q in questions if q["ocr_status"] == "ok"]
    random.seed(7)
    sample = flagged + random.sample(rest, min(60, len(rest)))
    rows = []
    for question in sample:
        source_img = content_dir / question["source_image"] if question["source_image"] else None
        image_html = (
            f'<img src="{source_img.relative_to(content_dir).as_posix()}" alt="source">'
            if source_img and source_img.exists()
            else "<p class=missing>No source image</p>"
        )
        options = "<br>".join(
            f"<b>{label}.</b> {html.escape(text)}"
            for label, text in question["options"].items()
            if text.strip()
        )
        answer = question.get("answer") or {}
        rows.append(
            "<article class=card>"
            f"<header><span>{html.escape(question['id'])}</span>"
            f"<span>{html.escape(question['source'])} · {question['qno']} · "
            f"{html.escape(question['chapter'])} · {question['type']}</span></header>"
            f"<div class=grid><div>{image_html}</div><div>"
            f"<p class=stem>{html.escape(question['stem_md'])}</p>"
            f"<p class=options>{options}</p>"
            f"<p class=answer>Answer: {html.escape(json.dumps(answer, ensure_ascii=False))}</p>"
            f"<p class=status>{question['ocr_status']} · issues: "
            f"{html.escape(', '.join(question.get('issues', [])))}</p>"
            "</div></div></article>"
        )

    page = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>P3 QA contact sheet</title>
<style>
body {{ font-family: system-ui, sans-serif; background:#f3f6fb; color:#142033; margin:24px; }}
h1 {{ font-size:22px; }}
.card {{ background:#fff; border:1px solid #dbe4f0; border-radius:14px; padding:14px; margin:16px 0; }}
header {{ display:flex; justify-content:space-between; gap:12px; color:#5b6b85; font-size:12px; font-weight:700; }}
.grid {{ display:grid; grid-template-columns: minmax(240px, 380px) 1fr; gap:16px; margin-top:10px; }}
img {{ width:100%; border:1px solid #dbe4f0; border-radius:8px; background:#fff; }}
.stem, .options {{ white-space:pre-wrap; line-height:1.45; }}
.options {{ background:#f7f9fc; padding:10px; border-radius:8px; }}
.answer {{ font-size:12px; color:#1d5bb8; }}
.status {{ font-size:12px; color:#8a5a00; }}
.missing {{ color:#b42318; }}
</style></head><body>
<h1>P3 QA contact sheet — {len(sample)} questions</h1>
<p>Flagged questions are shown first, then a random sample of accepted questions.</p>
{''.join(rows)}
</body></html>"""
    path = content_dir / "qa_contact_sheet.html"
    path.write_text(page, encoding="utf-8")
    return path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=REPO_ROOT / "data" / "seed.jeepack")
    args = parser.parse_args()

    content_dir = REPO_ROOT / "data" / "content"
    questions = _load_questions(content_dir)
    qa = json.loads((content_dir / "qa_report.json").read_text(encoding="utf-8"))
    duplicates = json.loads((content_dir / "duplicates.json").read_text(encoding="utf-8"))

    errors: list[str] = []
    ids = [q["id"] for q in questions]
    if len(ids) != len(set(ids)):
        errors.append("duplicate question IDs")
    if len(questions) != 2187:
        errors.append(f"expected 2187 questions, found {len(questions)}")
    for question in questions:
        image = content_dir / question["source_image"] if question.get("source_image") else None
        if image and not image.exists():
            errors.append(f"missing source image: {question['id']}")
        if not question.get("answer"):
            errors.append(f"missing answer: {question['id']}")
        for figure in question.get("figure_assets", []):
            if not (content_dir / figure["path"]).exists():
                errors.append(f"missing figure: {question['id']}")

    if errors:
        for error in errors[:20]:
            print(f"error: {error}")
        return 1

    manifest = {
        "schemaVersion": 1,
        "packFormat": "jeepack",
        "packVersion": "0.1.0",
        "packId": "seed-physics-0.1.0",
        "subject": "Physics",
        "generatedAt": datetime.now(timezone.utc).isoformat(),
        "counts": {
            "questions": len(questions),
            "testEligible": qa["testEligible"],
            "needsReview": qa["needsReview"],
            "duplicates": len({q["duplicate_of"] for q in questions if q.get("duplicate_of")}),
            "sources": len(qa["sources"]),
            "chapters": len(qa["chapters"]),
            "sourceImages": sum(1 for q in questions if q["source_image"]),
            "figures": sum(len(q.get("figure_assets", [])) for q in questions),
        },
        "sources": qa["sources"],
        "chapters": qa["chapters"],
        "issues": qa["issues"],
        "duplicateClusters": len(duplicates),
        "ocrCostUsd": _ocr_cost(),
        "files": {
            "content": "content.jsonl",
            "assets": "assets/",
            "qa": "qa_report.json",
        },
    }
    (content_dir / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    contact_sheet = _contact_sheet(questions, content_dir)
    print(f"contact sheet: {contact_sheet}")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(args.output, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
        archive.write(content_dir / "manifest.json", "manifest.json")
        archive.write(content_dir / "questions.jsonl", "content.jsonl")
        archive.write(content_dir / "qa_report.json", "qa_report.json")
        archive.write(content_dir / "duplicates.json", "duplicates.json")
        for path in sorted((content_dir / "assets").rglob("*")):
            if path.is_file():
                archive.write(path, path.relative_to(content_dir).as_posix())

    print(json.dumps(manifest, indent=2)[:2500])
    print(f"wrote {args.output} ({args.output.stat().st_size / 1024 / 1024:.1f} MiB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
