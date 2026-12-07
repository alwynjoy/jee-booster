"""Assemble OCR pages, answer keys and assets into the P3 content dataset."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
from collections import Counter, defaultdict
from dataclasses import asdict
from pathlib import Path
from typing import Any

from tools.content.answers import AnswerValue, answer_for, load_answer_key
from tools.content.assets import (
    crop_question_source_from_pages,
    render_page_pil,
    save_webp,
)
from tools.content.crop_quality import evaluate_crop, evaluate_figures
from tools.content.dedupe import apply_duplicate_report, find_duplicates
from tools.content.sources import REPO_ROOT, SOURCES, Source
from tools.content.taxonomy import normalize_chapter
from tools.ocr.schema import Box, from_dict
from tools.structure.index_parser import page_links, parse_index_page


def _safe_id(value: str) -> str:
    return re.sub(r"[^a-zA-Z0-9_-]+", "_", value)


def _load_overrides() -> dict[str, dict]:
    path = REPO_ROOT / "data" / "review" / "overrides.json"
    if not path.exists():
        return {}
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
        return payload.get("questions", {})
    except Exception:
        return {}


def _load_page(source: Source, page: int) -> dict[str, Any] | None:
    terra = REPO_ROOT / "data" / "ocr_pages" / source.slug / f"{page:04d}.terra.json"
    normal = REPO_ROOT / "data" / "ocr_pages" / source.slug / f"{page:04d}.json"
    path = terra if terra.exists() else normal
    if not path.exists():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def _box_tuple(box: Box) -> tuple[float, float, float, float]:
    return (box.x0, box.y0, box.x1, box.y1)


def _merge_stems(stems: list[str]) -> str:
    unique: list[str] = []
    for stem in stems:
        stem = stem.strip()
        if not stem or stem in unique:
            continue
        if any(stem in existing for existing in unique):
            continue
        unique = [existing for existing in unique if existing not in stem]
        unique.append(stem)
    return " ".join(unique).strip()


def _merge_options(options_list: list[dict[str, str]]) -> dict[str, str]:
    def score(options: dict[str, str]) -> int:
        return sum(1 for value in options.values() if value.strip())

    best = max(options_list, key=score, default={"A": "", "B": "", "C": "", "D": ""})
    return {label: best.get(label, "") for label in "ABCD"}


def _figure_reference(text: str) -> bool:
    return bool(
        re.search(
            r"\b(figure|fig\.|graph|shown below|shown above|as shown|diagram)\b",
            text,
            re.IGNORECASE,
        )
    )


def _index_chapter_map(source: Source) -> dict[int, Any]:
    if source.slug not in {"c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9"}:
        return {}
    if not source.index_page:
        return {}
    rows = parse_index_page(source.pdf_path, source.index_page)
    mapping: dict[int, Any] = {}
    start = 1
    for row in rows:
        chapter = normalize_chapter(row.name)
        for qno in range(start, start + row.count):
            mapping[qno] = chapter
        start += row.count
    return mapping


def _normalize_question(
    source: Source,
    raw_question: dict[str, Any],
    page: int,
    chapter_hint: str,
) -> dict[str, Any] | None:
    qno = int(raw_question["number"])
    chapter = normalize_chapter(
        raw_question.get("chapter", "") or chapter_hint,
        kind=source.kind,
        default=source.default_chapter,
    )
    if chapter.slug == "unclassified" and source.default_chapter:
        chapter = normalize_chapter(source.default_chapter, kind=source.kind)

    options = {
        label: str((raw_question.get("options") or {}).get(label, "") or "")
        for label in "ABCD"
    }
    qtype = raw_question.get("type", "mcq")
    if qtype not in {"mcq", "msq", "numerical"}:
        qtype = "mcq"
    if not any(options.values()) and qtype in {"mcq", "msq"}:
        qtype = "numerical"

    return {
        "qno": qno,
        "chapter": chapter,
        "chapter_display": chapter.display,
        "chapter_slug": chapter.slug,
        "type": qtype,
        "stem_md": str(raw_question.get("stem_md", "")).strip(),
        "options": options,
        "figures": [
            {
                "page": page,
                "box": _box_tuple(box),
                "caption": box.caption,
            }
            for box in (
                from_dict({"questions": [raw_question]}).questions[0].figures
                if raw_question.get("figures")
                else []
            )
        ],
        "regions": [
            {"page": page, "box": _box_tuple(box)}
            for box in (
                from_dict({"questions": [raw_question]}).questions[0].regions
                if raw_question.get("regions")
                else []
            )
        ],
        "page": page,
        "notes": raw_question.get("notes", ""),
    }


def _merge_group(items: list[dict[str, Any]]) -> dict[str, Any]:
    ordered = sorted(items, key=lambda item: (item["page"], item["qno"]))
    stems = [item["stem_md"] for item in ordered]
    options = _merge_options([item["options"] for item in ordered])
    types = [item["type"] for item in ordered]
    if any(any(item["options"].values()) for item in ordered):
        qtype = next((t for t in types if t in {"mcq", "msq"}), "mcq")
    elif "numerical" in types:
        qtype = "numerical"
    else:
        qtype = types[0]

    figures = [fig for item in ordered for fig in item["figures"]]
    regions = [region for item in ordered for region in item["regions"]]
    return {
        "qno": ordered[0]["qno"],
        "chapter": ordered[0]["chapter"],
        "chapter_display": ordered[0]["chapter_display"],
        "chapter_slug": ordered[0]["chapter_slug"],
        "type": qtype,
        "stem_md": _merge_stems(stems),
        "options": options,
        "figures": figures,
        "regions": regions,
        "page": ordered[0]["page"],
        "pages": sorted({item["page"] for item in ordered}),
        "notes": " ".join(
            item["notes"] for item in ordered if item.get("notes")
        ).strip(),
        "merged": len(ordered) > 1,
    }


def _answer_payload(value: AnswerValue | None) -> dict[str, Any] | None:
    if value is None:
        return None
    return {
        "kind": value.kind,
        "letters": [letter.upper() for letter in value.letters],
        "exact": value.exact_value,
        "min": value.min_value,
        "max": value.max_value,
        "tolerance": value.tolerance,
        "text": value.text_value,
        "raw": value.raw,
        "note": value.note,
        "officialStatus": value.official_status,
        "testEligible": value.test_eligible,
        "practiceEligible": value.practice_eligible,
    }


def _question_id(source: Source, question: dict[str, Any]) -> str:
    if source.numbering == "per_chapter":
        return (
            f"phy:{source.slug}:{question['chapter_slug']}:"
            f"{question['qno']:03d}"
        )
    return f"phy:{source.slug}:{question['qno']:03d}"


def build_source(source: Source) -> list[dict[str, Any]]:
    key = load_answer_key(source)
    overrides = _load_overrides()
    raw_questions: list[dict[str, Any]] = []
    page_models: dict[int, str] = {}
    page_costs: dict[int, float] = {}

    for page in source.question_pages:
        payload = _load_page(source, page)
        if not payload:
            continue
        page_models[page] = payload.get("model", "")
        page_costs[page] = float(payload.get("costStandardUsd", 0.0))
        try:
            extracted = from_dict(payload["extraction"])
        except Exception:
            continue
        for raw in extracted.questions:
            item = _normalize_question(
                source,
                {
                    "number": raw.number,
                    "chapter": raw.chapter,
                    "type": raw.type,
                    "stem_md": raw.stem_md,
                    "options": raw.options,
                    "figures": [
                        {
                            "x0": box.x0,
                            "y0": box.y0,
                            "x1": box.x1,
                            "y1": box.y1,
                            "caption": box.caption,
                        }
                        for box in raw.figures
                    ],
                    "regions": [
                        {
                            "x0": box.x0,
                            "y0": box.y0,
                            "x1": box.x1,
                            "y1": box.y1,
                            "caption": box.caption,
                        }
                        for box in raw.regions
                    ],
                    "notes": raw.notes,
                },
                page,
                "",
            )
            if item:
                raw_questions.append(item)

    grouped: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
    for item in raw_questions:
        group_key = (
            (item["chapter_slug"], item["qno"])
            if source.numbering == "per_chapter"
            else (item["qno"],)
        )
        grouped[group_key].append(item)

    merged = [_merge_group(items) for items in grouped.values()]
    merged.sort(key=lambda item: (item["page"], item["qno"]))

    index_map = _index_chapter_map(source)
    for question in merged:
        if question["qno"] in index_map:
            chapter = index_map[question["qno"]]
            question["chapter"] = chapter
            question["chapter_display"] = chapter.display
            question["chapter_slug"] = chapter.slug

    page_link_map: dict[int, str] = {}
    for page in source.question_pages:
        try:
            links = page_links(source.pdf_path, page)
        except Exception:
            links = []
        chosen = next(
            (url for url in links if "youtu" in url or "solution" in url.lower()),
            links[0] if links else "",
        )
        page_link_map[page] = chosen

    page_images = {
        page: render_page_pil(source.pdf_path, page, dpi=160)
        for page in source.question_pages
    }

    output: list[dict[str, Any]] = []
    for question in merged:
        raw_answer = None
        if source.numbering == "per_chapter":
            raw_answer = key.by_chapter_qno.get(
                (question["chapter_slug"], question["qno"])
            )
            if raw_answer is None and (
                question["chapter_slug"],
                question["qno"],
            ) in key.solutions:
                raw_answer = key.solutions[
                    (question["chapter_slug"], question["qno"])
                ].raw
        else:
            raw_answer = key.by_qno.get(question["qno"])

        qtype = question["type"]
        options_present = any(question["options"].values())
        if source.slug == "c11":
            key_value = answer_for(
                key,
                chapter_slug=question["chapter_slug"],
                qno=question["qno"],
                numbering=source.numbering,
                question_type=qtype,
                kind=source.kind,
            )
            if key_value:
                if key_value.kind == "msq":
                    qtype = "msq"
                elif key_value.kind == "numerical":
                    qtype = "numerical"
                elif key_value.kind == "mcq" and options_present:
                    qtype = "mcq"
            question["type"] = qtype
        elif not options_present and source.slug != "c9":
            raw = (raw_answer or "").strip()
            if raw and not re.fullmatch(r"[a-dA-D]", raw) and not re.fullmatch(r"[1-4]", raw):
                qtype = "numerical"
                question["type"] = qtype

        answer = answer_for(
            key,
            chapter_slug=question["chapter_slug"],
            qno=question["qno"],
            numbering=source.numbering,
            question_type=qtype,
            kind=source.kind,
        )
        if source.slug == "c11":
            answer = key.solutions.get(
                (question["chapter_slug"], question["qno"]), answer
            )

        if answer is None:
            issues = ["missing_answer"]
        else:
            issues = []
            if answer.kind == "text":
                issues.append("text_answer")
            if qtype in {"mcq", "msq"}:
                missing = [label for label, value in question["options"].items() if not value.strip()]
                if missing:
                    issues.append("missing_options")
            if _figure_reference(question["stem_md"]) and not question["figures"]:
                issues.append("figure_missing")
            if question["merged"]:
                issues.append("merged_across_pages")

        question["answer"] = _answer_payload(answer)
        question["chapter"] = question["chapter_display"]
        question["solution_md"] = answer.solution_md if answer else ""
        question["solution_url"] = page_link_map.get(question["page"], "")
        question["page_models"] = {
            str(page): page_models.get(page, "") for page in question["pages"]
        }
        question["ocr_status"] = "ok" if not issues else "needs_review"
        question["issues"] = issues
        question["test_eligible"] = bool(
            answer
            and answer.test_eligible
            and "missing_options" not in issues
            and "text_answer" not in issues
            and qtype in {"mcq", "msq", "numerical"}
        )
        question["practice_eligible"] = bool(answer and answer.practice_eligible)
        question["id"] = _question_id(source, question)
        question["subject"] = "Physics"
        question["source"] = source.slug
        question["source_title"] = source.title
        question["source_kind"] = source.kind
        question["exam"] = source.exam
        question["year"] = source.year
        question["numbering"] = source.numbering

        override = overrides.get(question["id"])
        if override:
            for field in (
                "stem_md",
                "options",
                "type",
                "answer",
                "solution_md",
                "solution_url",
                "test_eligible",
                "practice_eligible",
                "issues",
                "ocr_status",
            ):
                if field in override:
                    question[field] = override[field]
            if "regions" in override:
                question["regions"] = override["regions"]
            if "figure_boxes" in override:
                question["figure_boxes"] = [
                    {
                        "page": item["page"],
                        "box": tuple(item["box"]),
                        "caption": item.get("caption", ""),
                    }
                    for item in override["figure_boxes"]
                ]
            question["reviewed"] = bool(override.get("reviewed"))
            if question.get("reviewed"):
                question["ocr_status"] = "ok"
                question["issues"] = []
        else:
            question["reviewed"] = False

        if not override or "figure_boxes" not in override:
            question["figure_boxes"] = [
                {
                    "page": figure["page"],
                    "box": figure["box"],
                    "caption": figure.get("caption", ""),
                }
                for figure in question.get("figures", [])
            ]

        page_regions = []
        for region in question["regions"]:
            page_regions.append((region["page"], [region["box"]]))
        if not page_regions:
            page_regions = [(question["page"], [])]
        source_image = crop_question_source_from_pages(page_images, page_regions)
        source_image_rel = ""
        if source_image is not None:
            filename = f"assets/source/{_safe_id(question['id'])}.webp"
            save_webp(source_image, REPO_ROOT / "data" / "content" / filename)
            source_image_rel = filename
        question["source_image"] = source_image_rel

        figure_assets: list[dict[str, str]] = []
        for index, figure in enumerate(question["figure_boxes"], start=1):
            box = figure["box"]
            if not (0 <= box[0] < box[2] <= 1 and 0 <= box[1] < box[3] <= 1):
                continue
            crop = crop_question_source_from_pages(
                page_images, [(figure["page"], [box])]
            )
            if crop is None:
                continue
            filename = (
                f"assets/figures/{_safe_id(question['id'])}_f{index}.webp"
            )
            save_webp(crop, REPO_ROOT / "data" / "content" / filename)
            figure_assets.append(
                {"path": filename, "caption": figure.get("caption", "")}
            )
        question["figure_assets"] = figure_assets
        crop_status, crop_issues = evaluate_crop(question)
        question["crop_status"] = crop_status
        question["crop_issues"] = crop_issues
        figure_status, figure_issues = evaluate_figures(
            question, REPO_ROOT / "data" / "content"
        )
        question["figure_status"] = figure_status
        question["figure_issues"] = figure_issues
        question["review_priority"] = (
            "needs_review"
            if question["ocr_status"] != "ok" or crop_status != "ok"
            else "ok"
        )

        output.append(question)

    return output


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", action="append", dest="sources")
    args = parser.parse_args()

    selected = [
        source for source in SOURCES if not args.sources or source.slug in set(args.sources)
    ]
    all_questions: list[dict[str, Any]] = []
    source_stats: dict[str, dict[str, Any]] = {}

    for source in selected:
        print(f"assembling {source.slug}...", flush=True)
        questions = build_source(source)
        all_questions.extend(questions)
        source_stats[source.slug] = {
            "title": source.title,
            "kind": source.kind,
            "year": source.year,
            "questions": len(questions),
            "ok": sum(1 for q in questions if q["ocr_status"] == "ok"),
            "needsReview": sum(1 for q in questions if q["ocr_status"] != "ok"),
            "testEligible": sum(1 for q in questions if q["test_eligible"]),
        }
        print(f"  {source.slug}: {len(questions)} questions", flush=True)

    dedupe = find_duplicates(all_questions)
    apply_duplicate_report(all_questions, dedupe)

    content_dir = REPO_ROOT / "data" / "content"
    content_dir.mkdir(parents=True, exist_ok=True)
    all_questions.sort(key=lambda q: (q["source"], q["page"], q["qno"]))
    with (content_dir / "questions.jsonl").open("w", encoding="utf-8") as handle:
        for question in all_questions:
            handle.write(json.dumps(question, ensure_ascii=False) + "\n")

    qa = {
        "total": len(all_questions),
        "ok": sum(1 for q in all_questions if q["ocr_status"] == "ok"),
        "needsReview": sum(1 for q in all_questions if q["ocr_status"] != "ok"),
        "cropReview": sum(
            1 for q in all_questions if q.get("crop_status") != "ok"
        ),
        "figureReview": sum(
            1 for q in all_questions if q.get("figure_status") == "needs_figure_review"
        ),
        "figureQuestions": sum(1 for q in all_questions if q.get("figure_assets")),
        "reviewPriority": sum(
            1 for q in all_questions if q.get("review_priority") != "ok"
        ),
        "testEligible": sum(1 for q in all_questions if q["test_eligible"]),
        "practiceEligible": sum(1 for q in all_questions if q["practice_eligible"]),
        "duplicateClusters": len(dedupe.clusters),
        "duplicates": len(dedupe.duplicate_of),
        "sources": source_stats,
        "chapters": dict(
            Counter(q["chapter_slug"] for q in all_questions).most_common()
        ),
        "issues": dict(
            Counter(
                issue for question in all_questions for issue in question.get("issues", [])
            ).most_common()
        ),
        "cropIssues": dict(
            Counter(
                issue
                for question in all_questions
                for issue in question.get("crop_issues", [])
            ).most_common()
        ),
        "figureIssues": dict(
            Counter(
                issue
                for question in all_questions
                for issue in question.get("figure_issues", [])
            ).most_common()
        ),
    }
    (content_dir / "qa_report.json").write_text(
        json.dumps(qa, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    (content_dir / "duplicates.json").write_text(
        json.dumps([asdict(cluster) for cluster in dedupe.clusters], indent=2) + "\n",
        encoding="utf-8",
    )
    print(json.dumps(qa, indent=2)[:3000])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
