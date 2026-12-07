"""Structured OCR output contract and validation."""

from __future__ import annotations

import re
from dataclasses import asdict, dataclass, field
from typing import Any

BBOX_SCHEMA: dict[str, Any] = {
    "type": "object",
    "properties": {
        "x0": {"type": "number", "minimum": 0, "maximum": 1},
        "y0": {"type": "number", "minimum": 0, "maximum": 1},
        "x1": {"type": "number", "minimum": 0, "maximum": 1},
        "y1": {"type": "number", "minimum": 0, "maximum": 1},
        "caption": {"type": "string"},
    },
    "required": ["x0", "y0", "x1", "y1", "caption"],
    "additionalProperties": False,
}

QUESTION_SCHEMA: dict[str, Any] = {
    "type": "object",
    "properties": {
        "number": {"type": "integer", "minimum": 1},
        "chapter": {"type": "string"},
        "type": {"type": "string", "enum": ["mcq", "msq", "numerical"]},
        "stem_md": {"type": "string"},
        "options": {
            "type": "object",
            "properties": {
                "A": {"type": "string"},
                "B": {"type": "string"},
                "C": {"type": "string"},
                "D": {"type": "string"},
            },
            "required": ["A", "B", "C", "D"],
            "additionalProperties": False,
        },
        "figures": {"type": "array", "items": BBOX_SCHEMA},
        "regions": {"type": "array", "items": BBOX_SCHEMA},
        "notes": {"type": "string"},
    },
    "required": [
        "number",
        "chapter",
        "type",
        "stem_md",
        "options",
        "figures",
        "regions",
        "notes",
    ],
    "additionalProperties": False,
}

PAGE_SCHEMA: dict[str, Any] = {
    "type": "object",
    "properties": {
        "questions": {"type": "array", "items": QUESTION_SCHEMA},
    },
    "required": ["questions"],
    "additionalProperties": False,
}


@dataclass(frozen=True)
class Box:
    x0: float
    y0: float
    x1: float
    y1: float
    caption: str = ""


@dataclass
class ExtractedQuestion:
    number: int
    chapter: str
    type: str
    stem_md: str
    options: dict[str, str] = field(default_factory=dict)
    figures: list[Box] = field(default_factory=list)
    regions: list[Box] = field(default_factory=list)
    notes: str = ""


@dataclass
class PageExtraction:
    questions: list[ExtractedQuestion] = field(default_factory=list)


@dataclass(frozen=True)
class ValidationIssue:
    question_number: int
    code: str
    message: str


def _box_from_dict(value: dict[str, Any]) -> Box:
    return Box(
        x0=float(value["x0"]),
        y0=float(value["y0"]),
        x1=float(value["x1"]),
        y1=float(value["y1"]),
        caption=str(value.get("caption", "")),
    )


def from_dict(payload: dict[str, Any]) -> PageExtraction:
    if not isinstance(payload, dict) or not isinstance(payload.get("questions"), list):
        raise ValueError("page payload must contain a questions array")

    questions: list[ExtractedQuestion] = []
    for raw in payload["questions"]:
        if not isinstance(raw, dict):
            raise ValueError("question entry must be an object")
        options = raw.get("options") or {}
        questions.append(
            ExtractedQuestion(
                number=int(raw["number"]),
                chapter=str(raw.get("chapter", "")).strip(),
                type=str(raw.get("type", "")).strip(),
                stem_md=str(raw.get("stem_md", "")).strip(),
                options={label: str(options.get(label, "")) for label in "ABCD"},
                figures=[_box_from_dict(box) for box in raw.get("figures", [])],
                regions=[_box_from_dict(box) for box in raw.get("regions", [])],
                notes=str(raw.get("notes", "")).strip(),
            )
        )
    return PageExtraction(questions=questions)


def to_dict(page: PageExtraction) -> dict[str, Any]:
    return {
        "questions": [
            {
                **asdict(question),
                "figures": [asdict(box) for box in question.figures],
                "regions": [asdict(box) for box in question.regions],
            }
            for question in page.questions
        ]
    }


def _latex_balanced(text: str) -> bool:
    if text.count("$") % 2 != 0:
        return False
    if text.count(r"\(") != text.count(r"\)"):
        return False
    if text.count(r"\[") != text.count(r"\]"):
        return False
    return True


def _box_valid(box: Box) -> bool:
    return 0 <= box.x0 < box.x1 <= 1 and 0 <= box.y0 < box.y1 <= 1


def validate_page(page: PageExtraction) -> list[ValidationIssue]:
    issues: list[ValidationIssue] = []
    seen: set[int] = set()

    for question in page.questions:
        number = question.number
        if number in seen:
            issues.append(ValidationIssue(number, "duplicate_number", "duplicate question number"))
        seen.add(number)

        if question.type not in {"mcq", "msq", "numerical"}:
            issues.append(ValidationIssue(number, "bad_type", f"unknown type {question.type!r}"))
        if not question.stem_md:
            issues.append(ValidationIssue(number, "empty_stem", "question stem is empty"))
        if not _latex_balanced(question.stem_md):
            issues.append(ValidationIssue(number, "latex_unbalanced", "stem has unbalanced LaTeX delimiters"))

        if question.type in {"mcq", "msq"}:
            empty = [label for label, text in question.options.items() if not text.strip()]
            if empty:
                issues.append(
                    ValidationIssue(
                        number,
                        "missing_options",
                        f"missing option text for {', '.join(empty)}",
                    )
                )
            for label, text in question.options.items():
                if not _latex_balanced(text):
                    issues.append(
                        ValidationIssue(
                            number,
                            "option_latex_unbalanced",
                            f"option {label} has unbalanced LaTeX delimiters",
                        )
                    )

        for box in [*question.figures, *question.regions]:
            if not _box_valid(box):
                issues.append(
                    ValidationIssue(number, "bad_box", "bounding box is outside 0..1 or inverted")
                )

    return issues


def completeness(page: PageExtraction) -> dict[str, int]:
    """Small summary used by the bake-off report."""
    return {
        "questions": len(page.questions),
        "mcq": sum(1 for q in page.questions if q.type == "mcq"),
        "msq": sum(1 for q in page.questions if q.type == "msq"),
        "numerical": sum(1 for q in page.questions if q.type == "numerical"),
        "with_figures": sum(1 for q in page.questions if q.figures),
        "with_regions": sum(1 for q in page.questions if q.regions),
        "issues": len(validate_page(page)),
    }


def normalize_option_labels(text: str) -> str:
    """Best-effort normalization for option text; useful in tests/diagnostics."""
    return re.sub(r"\s+", " ", text).strip()
