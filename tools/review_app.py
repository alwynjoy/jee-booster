"""Local manual review server for OCR/crop corrections.

Run:
    python -m tools.review_app
    open http://127.0.0.1:8765

Edits are stored in data/review/overrides.json and applied by
`python -m tools.content.assemble` when the pack is rebuilt.
"""

from __future__ import annotations

import argparse
import json
import re
import threading
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import uvicorn
from fastapi import FastAPI, HTTPException
from fastapi.responses import FileResponse, HTMLResponse
from pydantic import BaseModel, Field

from tools.content.answers import normalize_answer
from tools.content.assets import (
    crop_question_source_from_pages,
    render_page_pil,
    save_webp,
)
from tools.content.crop_quality import evaluate_crop, evaluate_figures
from tools.content.sources import REPO_ROOT, SOURCE_BY_SLUG
from tools.content.taxonomy import (
    PHYSICS_CHAPTERS,
    RANK_BOOSTER_CHAPTERS,
    normalize_chapter,
)

CONTENT_DIR = REPO_ROOT / "data" / "content"
REVIEW_DIR = REPO_ROOT / "data" / "review"
OVERRIDES_PATH = REVIEW_DIR / "overrides.json"
PAGE_CACHE = REVIEW_DIR / "pages"
QUESTIONS_PATH = CONTENT_DIR / "questions.jsonl"

app = FastAPI(title="JEE Booster Review")
_lock = threading.Lock()


class BoxModel(BaseModel):
    page: int
    box: list[float] = Field(min_length=4, max_length=4)
    caption: str = ""


class ReviewSave(BaseModel):
    stem_md: str
    options: dict[str, str]
    type: str
    answer_raw: str
    chapter_display: str
    solution_md: str = ""
    regions: list[BoxModel] = Field(default_factory=list)
    figure_boxes: list[BoxModel] = Field(default_factory=list)
    approved: bool = False


def _load_questions() -> list[dict[str, Any]]:
    if not QUESTIONS_PATH.exists():
        return []
    return [
        json.loads(line)
        for line in QUESTIONS_PATH.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]


def _load_overrides() -> dict[str, dict[str, Any]]:
    if not OVERRIDES_PATH.exists():
        return {}
    try:
        return json.loads(OVERRIDES_PATH.read_text(encoding="utf-8")).get(
            "questions", {}
        )
    except Exception:
        return {}


def _write_overrides(overrides: dict[str, dict[str, Any]]) -> None:
    REVIEW_DIR.mkdir(parents=True, exist_ok=True)
    tmp = OVERRIDES_PATH.with_suffix(".tmp")
    tmp.write_text(
        json.dumps({"questions": overrides}, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    tmp.replace(OVERRIDES_PATH)


def _apply_override(question: dict[str, Any], override: dict[str, Any]) -> None:
    for field in (
        "stem_md",
        "options",
        "type",
        "chapter",
        "chapter_display",
        "chapter_slug",
        "answer",
        "solution_md",
        "solution_url",
        "test_eligible",
        "practice_eligible",
        "issues",
        "ocr_status",
        "reviewed",
        "crop_status",
        "crop_issues",
        "review_priority",
    ):
        if field in override:
            question[field] = override[field]
    if "regions" in override:
        question["regions"] = override["regions"]
    if "figure_boxes" in override:
        question["figure_boxes"] = override["figure_boxes"]


QUESTIONS = _load_questions()
OVERRIDES = _load_overrides()
for _question in QUESTIONS:
    if _question["id"] in OVERRIDES:
        _apply_override(_question, OVERRIDES[_question["id"]])

CHAPTER_OPTIONS = [
    {"display": chapter.display, "slug": chapter.slug}
    for chapter in [*PHYSICS_CHAPTERS, *RANK_BOOSTER_CHAPTERS]
]


def _chapter_options(kind: str) -> list[dict[str, str]]:
    chapters = RANK_BOOSTER_CHAPTERS if kind == "rank_booster" else PHYSICS_CHAPTERS
    return [{"display": chapter.display, "slug": chapter.slug} for chapter in chapters]

FIGURE_QUALITY: dict[str, tuple[str, list[str]]] = {
    question["id"]: evaluate_figures(question, CONTENT_DIR)
    for question in QUESTIONS
    if question.get("figure_assets")
}


def _summary(question: dict[str, Any]) -> dict[str, Any]:
    figure_status, figure_issues = FIGURE_QUALITY.get(
        question["id"], ("no_figures", [])
    )
    pages = sorted(
        {
            question.get("page", 0),
            *[item.get("page", 0) for item in question.get("regions", [])],
            *[item.get("page", 0) for item in question.get("figure_boxes", [])],
        }
        - {0}
    )
    return {
        "id": question["id"],
        "source": question["source"],
        "qno": question["qno"],
        "chapter": question["chapter"],
        "type": question["type"],
        "ocrStatus": question["ocr_status"],
        "cropStatus": question.get("crop_status", "unknown"),
        "cropIssues": question.get("crop_issues", []),
        "figureCount": len(question.get("figure_assets") or []),
        "figureStatus": figure_status,
        "figureIssues": figure_issues,
        "pages": pages,
        "spanPages": len(pages),
        "issues": question.get("issues", []),
        "reviewPriority": question.get("review_priority", "unknown"),
        "reviewed": question.get("reviewed", False),
        "sourceImage": f"/api/asset/{question['source_image']}",
    }


def _page_cache_path(source: str, page: int) -> Path:
    PAGE_CACHE.mkdir(parents=True, exist_ok=True)
    return PAGE_CACHE / f"{source}_{page:04d}.jpg"


def _page_url(source: str, page: int) -> str:
    return f"/api/page/{source}/{page}"


def _regenerate_assets(question: dict[str, Any], source) -> None:
    pages = sorted(
        {
            question["page"],
            *[item["page"] for item in question.get("regions", [])],
            *[item["page"] for item in question.get("figure_boxes", [])],
        }
    )
    page_images = {
        page: render_page_pil(source.pdf_path, page, dpi=160)
        for page in pages
        if page >= 1
    }

    def safe_id(value: str) -> str:
        return re.sub(r"[^a-zA-Z0-9_-]+", "_", value)

    page_regions = [
        (item["page"], [tuple(item["box"])]) for item in question.get("regions", [])
    ]
    if not page_regions:
        page_regions = [(question["page"], [])]
    source_image = crop_question_source_from_pages(page_images, page_regions)
    if source_image is not None:
        rel = f"assets/source/{safe_id(question['id'])}.webp"
        save_webp(source_image, CONTENT_DIR / rel)
        question["source_image"] = rel

    for old in question.get("figure_assets", []):
        try:
            (CONTENT_DIR / old["path"]).unlink(missing_ok=True)
        except Exception:
            pass
    figure_assets = []
    for index, figure in enumerate(question.get("figure_boxes", []), start=1):
        box = tuple(figure["box"])
        if not (0 <= box[0] < box[2] <= 1 and 0 <= box[1] < box[3] <= 1):
            continue
        crop = crop_question_source_from_pages(
            page_images, [(figure["page"], [box])]
        )
        if crop is None:
            continue
        rel = f"assets/figures/{safe_id(question['id'])}_f{index}.webp"
        save_webp(crop, CONTENT_DIR / rel)
        figure_assets.append(
            {"path": rel, "caption": figure.get("caption", "")}
        )
    question["figure_assets"] = figure_assets
    crop_status, crop_issues = evaluate_crop(question)
    question["crop_status"] = crop_status
    question["crop_issues"] = crop_issues


@app.get("/", response_class=HTMLResponse)
def index() -> str:
    return (Path(__file__).parent / "review_ui.html").read_text(encoding="utf-8")


@app.get("/api/stats")
def stats() -> dict[str, Any]:
    return {
        "total": len(QUESTIONS),
        "needsReview": sum(1 for q in QUESTIONS if q["ocr_status"] != "ok"),
        "cropReview": sum(1 for q in QUESTIONS if q.get("crop_status") != "ok"),
        "figureQuestions": sum(1 for q in QUESTIONS if q.get("figure_assets")),
        "figureReview": sum(
            1 for status, _ in FIGURE_QUALITY.values() if status != "ok"
        ),
        "multipage": sum(1 for q in QUESTIONS if _summary(q)["spanPages"] > 1),
        "priority": sum(
            1 for q in QUESTIONS if q.get("review_priority") == "needs_review"
        ),
        "reviewed": sum(1 for q in QUESTIONS if q.get("reviewed")),
    }


@app.get("/api/questions")
def questions(
    filter: str = "priority",
    source: str = "",
    limit: int = 200,
    offset: int = 0,
) -> dict[str, Any]:
    rows = QUESTIONS
    if source:
        rows = [q for q in rows if q["source"] == source]
    if filter == "priority":
        rows = [q for q in rows if q.get("review_priority") == "needs_review"]
    elif filter == "crop":
        rows = [q for q in rows if q.get("crop_status") != "ok"]
    elif filter == "ocr":
        rows = [q for q in rows if q["ocr_status"] != "ok"]
    elif filter == "figures":
        rows = [q for q in rows if q.get("figure_assets")]
    elif filter == "figure_issues":
        rows = [
            q
            for q in rows
            if FIGURE_QUALITY.get(q["id"], ("no_figures", []))[0]
            == "needs_figure_review"
        ]
    elif filter == "multipage":
        rows = [q for q in rows if _summary(q)["spanPages"] > 1]
    return {
        "total": len(rows),
        "offset": offset,
        "items": [_summary(q) for q in rows[offset : offset + limit]],
    }


@app.get("/api/question/{question_id}")
def question(question_id: str) -> dict[str, Any]:
    record = next((q for q in QUESTIONS if q["id"] == question_id), None)
    if not record:
        raise HTTPException(404, "question not found")
    pages = sorted(
        {
            record["page"],
            *[item["page"] for item in record.get("regions", [])],
            *[item["page"] for item in record.get("figure_boxes", [])],
        }
    )
    return {
        **_summary(record),
        "question": record,
        "pageUrls": {str(page): _page_url(record["source"], page) for page in pages},
        "figureUrls": [
            f"/api/asset/{figure['path']}"
            for figure in record.get("figure_assets", [])
        ],
        "chapters": _chapter_options(record.get("source_kind", "")),
    }


@app.get("/api/page/{source}/{page}")
def page_image(source: str, page: int):
    source_def = SOURCE_BY_SLUG.get(source)
    if not source_def:
        raise HTTPException(404, "source not found")
    path = _page_cache_path(source, page)
    if not path.exists():
        try:
            image = render_page_pil(source_def.pdf_path, page, dpi=150)
            image.save(path, "JPEG", quality=90)
        except Exception as error:
            raise HTTPException(404, f"page render failed: {error}") from error
    return FileResponse(path, media_type="image/jpeg")


@app.get("/api/asset/{path:path}")
def asset(path: str):
    resolved = (CONTENT_DIR / path).resolve()
    if not str(resolved).startswith(str(CONTENT_DIR.resolve())):
        raise HTTPException(403, "invalid asset")
    if not resolved.exists():
        raise HTTPException(404, "asset not found")
    return FileResponse(resolved)


@app.post("/api/question/{question_id}")
def save_question(question_id: str, payload: ReviewSave) -> dict[str, Any]:
    record = next((q for q in QUESTIONS if q["id"] == question_id), None)
    if not record:
        raise HTTPException(404, "question not found")

    chapter = normalize_chapter(
        payload.chapter_display, kind=record.get("source_kind", "")
    )
    qtype = payload.type if payload.type in {"mcq", "msq", "numerical"} else "mcq"
    if not any(payload.options.values()):
        qtype = "numerical"
    answer = (
        normalize_answer(payload.answer_raw, question_type=qtype)
        if payload.answer_raw.strip()
        else None
    )

    record.update(
        {
            "stem_md": payload.stem_md.strip(),
            "options": {label: payload.options.get(label, "") for label in "ABCD"},
            "type": qtype,
            "chapter": chapter.display,
            "chapter_display": chapter.display,
            "chapter_slug": chapter.slug,
            "answer": (
                {
                    "kind": answer.kind,
                    "letters": [letter.upper() for letter in answer.letters],
                    "exact": answer.exact_value,
                    "min": answer.min_value,
                    "max": answer.max_value,
                    "tolerance": answer.tolerance,
                    "text": answer.text_value,
                    "raw": answer.raw,
                    "note": answer.note,
                    "officialStatus": answer.official_status,
                    "testEligible": answer.test_eligible,
                    "practiceEligible": answer.practice_eligible,
                }
                if answer
                else None
            ),
            "solution_md": payload.solution_md.strip(),
            "regions": [item.model_dump() for item in payload.regions],
            "figure_boxes": [item.model_dump() for item in payload.figure_boxes],
            "reviewed": payload.approved,
        }
    )
    if payload.approved:
        record["ocr_status"] = "ok"
        record["issues"] = []
    else:
        record["ocr_status"] = "needs_review"

    record["test_eligible"] = bool(
        answer
        and answer.test_eligible
        and (qtype == "numerical" or any(record["options"].values()))
        and qtype in {"mcq", "msq", "numerical"}
    )
    record["practice_eligible"] = bool(answer and answer.practice_eligible)

    source = SOURCE_BY_SLUG[record["source"]]
    with _lock:
        _regenerate_assets(record, source)
        record["review_priority"] = (
            "needs_review"
            if record["ocr_status"] != "ok" or record.get("crop_status") != "ok"
            else "ok"
        )
        OVERRIDES[record["id"]] = {
            key: record[key]
            for key in (
                "stem_md",
                "options",
                "type",
                "chapter",
                "chapter_display",
                "chapter_slug",
                "answer",
                "solution_md",
                "solution_url",
                "test_eligible",
                "practice_eligible",
                "issues",
                "ocr_status",
                "reviewed",
                "regions",
                "figure_boxes",
                "crop_status",
                "crop_issues",
                "review_priority",
            )
            if key in record
        }
        OVERRIDES[record["id"]]["updatedAt"] = datetime.now(
            timezone.utc
        ).isoformat()
        _write_overrides(OVERRIDES)

    return {"ok": True, "question": record}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    print(f"Review app: http://127.0.0.1:{args.port}")
    uvicorn.run(app, host="127.0.0.1", port=args.port, log_level="info")


if __name__ == "__main__":
    main()
