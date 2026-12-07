"""Prototype parsers for the chapter index and answer-key text layouts."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

import pymupdf

INDEX_ROW_RE = re.compile(
    r"^(\d{1,2})\.?\s*\n([A-Za-z][^\n]{1,80})\n(\d{1,3})\n(\d{1,3})\s*$",
    re.MULTILINE,
)
ANSWER_PAIR_RE = re.compile(r"^(\d{1,3})\.\s*\n([^\n]+)", re.MULTILINE)
C1_ANSWER_RE = re.compile(r"^(\d{1,3})\.\s+([A-Za-z0-9].*)$", re.MULTILINE)


@dataclass(frozen=True)
class ChapterRow:
    number: int
    name: str
    count: int
    page: int


def parse_index_text(text: str) -> list[ChapterRow]:
    rows: list[ChapterRow] = []
    for match in INDEX_ROW_RE.finditer(text):
        number = int(match.group(1))
        name = match.group(2).strip()
        count = int(match.group(3))
        page = int(match.group(4))
        upper = name.upper()
        if "FILL YOUR ANSWER" in upper or "OFFICIAL ANSWER KEY" in upper:
            continue
        if count <= 0:
            continue
        rows.append(ChapterRow(number, name, count, page))
    return rows


def parse_index_page(pdf_path: Path, page_number: int) -> list[ChapterRow]:
    doc = pymupdf.open(pdf_path)
    try:
        return parse_index_text(doc[page_number - 1].get_text())
    finally:
        doc.close()


def chapter_ranges(rows: list[ChapterRow]) -> dict[str, tuple[int, int]]:
    """Cumulative global question ranges for a sequentially numbered paper."""
    ranges: dict[str, tuple[int, int]] = {}
    start = 1
    for row in rows:
        end = start + row.count - 1
        ranges[row.name] = (start, end)
        start = end + 1
    return ranges


def parse_answer_pairs(text: str) -> dict[int, str]:
    """Parse the common C2-C9 'Q / ANS' answer-key layout."""
    answers: dict[int, str] = {}
    for match in ANSWER_PAIR_RE.finditer(text):
        answers[int(match.group(1))] = match.group(2).strip()
    return answers


def parse_c1_answer_key(text: str) -> dict[int, str]:
    """Parse the C1 '1. c' answer-key layout."""
    answers: dict[int, str] = {}
    for match in C1_ANSWER_RE.finditer(text):
        answers[int(match.group(1))] = match.group(2).strip()
    return answers


def question_label_numbers(pdf_path: Path, page_number: int) -> list[int]:
    """Extract printed 'N.' labels from a PDF page without OCR.

    Used as an independent check on page-level OCR question counts.
    """
    doc = pymupdf.open(pdf_path)
    try:
        page = doc[page_number - 1]
        labels: list[tuple[float, float, int]] = []
        for word in page.get_text("words"):
            x0, y0, _x1, _y1, text = word[:5]
            match = re.fullmatch(r"(\d{1,3})\.", text)
            if not match:
                continue
            if y0 < 30 or y0 > 750:
                continue
            labels.append((y0, x0, int(match.group(1))))
        return [number for _y, _x, number in sorted(labels)]
    finally:
        doc.close()


def page_links(pdf_path: Path, page_number: int) -> list[str]:
    doc = pymupdf.open(pdf_path)
    try:
        return [
            link["uri"]
            for link in doc[page_number - 1].get_links()
            if link.get("uri")
        ]
    finally:
        doc.close()
