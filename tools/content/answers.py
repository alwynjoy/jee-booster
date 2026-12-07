"""Answer-key loading and normalization."""

from __future__ import annotations

import json
import math
import re
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path

import pymupdf

from tools.content.sources import REPO_ROOT, Source
from tools.content.taxonomy import normalize_chapter, normalize_key

LETTER_RE = re.compile(r"\(([a-dA-D])\)")
NUMBER_RE = re.compile(r"-?\d+(?:\.\d+)?")
C1_HEADING_RE = re.compile(r"^(.+?)\s*[–-]\s*JEE Main 2019\s*$", re.MULTILINE)
C1_INLINE_RE = re.compile(r"^(\d{1,3})\.[ \t]*([A-Za-z0-9].*)$", re.MULTILINE)
Q_LINE_RE = re.compile(r"^(\d{1,3})\.?$")


@dataclass
class AnswerValue:
    raw: str
    kind: str  # mcq | msq | numerical | text
    letters: list[str]
    exact_value: float | None = None
    min_value: float | None = None
    max_value: float | None = None
    tolerance: float | None = None
    text_value: str | None = None
    official_status: str = "normal"
    test_eligible: bool = True
    practice_eligible: bool = True
    note: str = ""
    solution_md: str = ""


@dataclass
class AnswerKey:
    by_qno: dict[int, str]
    by_chapter_qno: dict[tuple[str, int], str]
    solutions: dict[tuple[str, int], AnswerValue]


def _clean_block(lines: list[str]) -> str:
    text = " ".join(line.strip() for line in lines if line.strip())
    text = re.sub(r"\s+", " ", text).strip()
    return text


def parse_inline_answers(text: str) -> dict[int, str]:
    answers: dict[int, str] = {}
    for match in C1_INLINE_RE.finditer(text):
        answers[int(match.group(1))] = match.group(2).strip()
    return answers


def parse_block_answers(
    text: str, max_qno: int, *, page_number: int | None = None
) -> dict[int, str]:
    """Parse a 'Q / ANS' layout.

    Dotted lines (``1.``) are question starts. A bare number is treated as a
    question start when it fills a gap between neighbouring dotted questions
    (some source PDFs omit the dot).
    """
    lines = [line.strip() for line in text.splitlines()]
    answers: dict[int, str] = {}

    dotted: list[tuple[int, int]] = []
    for index, line in enumerate(lines):
        match = re.fullmatch(r"(\d{1,3})\.", line)
        if match:
            number = int(match.group(1))
            if 1 <= number <= max_qno:
                dotted.append((index, number))
    if not dotted:
        return answers

    first_question_index = min(index for index, _ in dotted)
    positions = list(dotted)
    for number in range(1, max_qno + 1):
        if any(value == number for _index, value in positions):
            continue
        candidates = [
            index
            for index, line in enumerate(lines)
            if line == str(number)
            and index > first_question_index
            and not (page_number is not None and number == page_number and index < first_question_index)
        ]
        if not candidates:
            continue
        previous = max(
            (pos for pos in positions if pos[1] < number), default=None
        )
        following = min(
            (pos for pos in positions if pos[1] > number), default=None
        )
        if (
            previous
            and following
            and previous[1] == number - 1
            and following[1] == number + 1
            and previous[0] < candidates[0] < following[0]
        ):
            positions.append((candidates[0], number))

    positions.sort()
    for position, (index, number) in enumerate(positions):
        end = positions[position + 1][0] if position + 1 < len(positions) else len(lines)
        body = [
            line
            for line in lines[index + 1 : end]
            if line
            and not re.search(
                r"ANSWER KEY|FILL YOUR ANSWER|Solution Link", line, re.I
            )
            and not line.startswith(("Q", "ANS", "TOP ", "JEE "))
        ]
        if body:
            value = _clean_answer_text(_clean_block(body))
            if value:
                answers[number] = value

    return answers


def _parse_numeric(raw: str) -> tuple[float | None, float | None, float | None, str | None]:
    """Best-effort numeric normalization.

    Returns (exact, min, max, text_value). Ranges return min/max and no exact.
    Multi-part or symbolic answers return text_value.
    """
    raw = raw.replace("−", "-").replace("–", "-")
    raw = re.sub(r"[×x]10([⁰¹²³⁴⁵⁶⁷⁸⁹⁻]+)", r"x10^\1", raw)
    raw = raw.replace("×", "x")
    raw = raw.translate(str.maketrans("⁰¹²³⁴⁵⁶⁷⁸⁹⁻", "0123456789-"))
    raw = raw.replace("\\left", "").replace("\\right", "")
    raw = raw.replace("$", "").replace("\\,", " ").strip()

    # Multi-part answers are not safely auto-scored.
    if ";" in raw or raw.count(",") >= 2:
        return None, None, None, raw

    range_match = re.search(
        r"(-?\d+(?:\.\d+)?)\s*-\s*(-?\d+(?:\.\d+)?)", raw
    )
    if range_match:
        return (
            None,
            float(range_match.group(1)),
            float(range_match.group(2)),
            None,
        )

    # Scientific notation: 5.28x10^8, 2x10^-7.
    sci = re.search(
        r"(-?\d+(?:\.\d+)?)\s*x\s*10\s*\^?\s*\{?\s*(-?\d+)\s*\}?",
        raw,
        re.IGNORECASE,
    )
    if sci:
        return float(sci.group(1)) * 10 ** int(sci.group(2)), None, None, None

    # Simple fraction: 31/20, 1/sqrt(2), 6sqrt(2).
    equation = raw.split("=")[-1].strip() if "=" in raw else raw
    eq = equation.replace(" ", "")
    eq = eq.replace("\\sqrt", "sqrt").replace("√", "sqrt")
    frac = re.fullmatch(r"(-?\d+(?:\.\d+)?)/(\d+(?:\.\d+)?)", eq)
    if frac:
        return float(Fraction(int(frac.group(1)), int(frac.group(2)))), None, None, None
    root_frac = re.fullmatch(r"1/sqrt\(?(\d+(?:\.\d+)?)\)?", eq, re.IGNORECASE)
    if root_frac:
        return 1 / math.sqrt(float(root_frac.group(1))), None, None, None
    coeff_root = re.fullmatch(
        r"(-?\d+(?:\.\d+)?)\*?sqrt\(?(\d+(?:\.\d+)?)\)?", eq, re.IGNORECASE
    )
    if coeff_root:
        return (
            float(coeff_root.group(1)) * math.sqrt(float(coeff_root.group(2))),
            None,
            None,
            None,
        )

    number = NUMBER_RE.search(raw)
    if number:
        return float(number.group(0)), None, None, None

    return None, None, None, raw or None


def _clean_answer_text(text: str) -> str:
    text = re.sub(
        r"(EDUNITI APP|CLICK FOR VIDEO SOLUTION|CLICK FOR SOLUTION|"
        r"\bCLICK\b|Solution Link\s*-\s*\S+|50 Circuit Based Questions|"
        r"TOP \d+ Questions|JEE (?:MAIN|\d{4})[^\n]*)",
        " ",
        text,
        flags=re.IGNORECASE,
    )
    return re.sub(r"\s+", " ", text).strip()


def _letters_from_raw(raw: str) -> list[str]:
    letters = [match.lower() for match in LETTER_RE.findall(raw)]
    if letters:
        return letters
    if re.fullmatch(r"[a-dA-D]", raw.strip()):
        return [raw.strip().lower()]
    parts = [part.strip() for part in re.split(r"\s*[,+]\s*", raw) if part.strip()]
    if len(parts) > 1 and all(re.fullmatch(r"[a-dA-D]", p) for p in parts):
        return [p.lower() for p in parts]
    if len(parts) > 1 and all(re.fullmatch(r"[1-4]", p) for p in parts):
        return [chr(ord("a") + int(p) - 1) for p in parts]
    return []


def normalize_answer(raw: str, *, question_type: str = "") -> AnswerValue:
    original = raw.strip()
    official_status = "normal"
    note = ""

    bonus = re.search(r"Bonus\s*\((.*?)\)", original, re.IGNORECASE)
    dropped = re.search(r"Dropped\s*\((.*?)\)", original, re.IGNORECASE)
    if bonus:
        official_status = "bonus"
        note = bonus.group(1).strip()
        raw = note
    elif dropped:
        official_status = "dropped"
        note = dropped.group(1).strip()
        raw = note
    elif re.search(r"\bDropped\b", original, re.IGNORECASE):
        official_status = "dropped"
        note = original

    raw = raw.strip()
    raw = _clean_answer_text(raw)
    if not raw:
        return AnswerValue(
            raw=original,
            kind="text",
            letters=[],
            text_value=None,
            official_status=official_status,
            test_eligible=False,
            practice_eligible=False,
            note=note,
        )
    invalid_text = bool(
        re.search(
            r"EDUNITI|CLICK FOR SOLUTION|SOLUTION LINK|NO OPTION MATCH|CLICK FOR",
            raw,
            re.IGNORECASE,
        )
    )
    if invalid_text:
        return AnswerValue(
            raw=original,
            kind="text",
            letters=[],
            text_value=raw,
            official_status=official_status,
            test_eligible=False,
            practice_eligible=True,
            note=note,
        )

    letters = _letters_from_raw(raw)
    if question_type in {"mcq", "msq"} and not letters and re.fullmatch(r"[1-4]", raw):
        letters = [chr(ord("a") + int(raw) - 1)]
    if len(letters) > 1:
        kind = "msq"
    elif letters:
        kind = "mcq"
    else:
        kind = "numerical" if question_type == "numerical" else "text"

    exact = min_value = max_value = tolerance = None
    text_value = None
    if not letters:
        exact, min_value, max_value, text_value = _parse_numeric(raw)
        if exact is not None or min_value is not None:
            kind = "numerical"
        else:
            kind = "text"

    test_eligible = official_status != "dropped"
    practice_eligible = True
    if official_status == "dropped" and exact is None and min_value is None:
        practice_eligible = False

    return AnswerValue(
        raw=original,
        kind=kind,
        letters=letters,
        exact_value=exact,
        min_value=min_value,
        max_value=max_value,
        tolerance=tolerance,
        text_value=text_value,
        official_status=official_status,
        test_eligible=test_eligible,
        practice_eligible=practice_eligible,
        note=note,
    )


def _page_text(pdf_path: Path, page_number: int) -> str:
    doc = pymupdf.open(pdf_path)
    try:
        return doc[page_number - 1].get_text()
    finally:
        doc.close()


def _expected_count(source: Source) -> int:
    return {
        "c1": 406,
        "c2": 200,
        "c3": 200,
        "c4": 200,
        "c5": 200,
        "c6": 200,
        "c7": 100,
        "c8": 200,
        "c9": 141,
        "c11": 260,
        "c14": 30,
        "c15": 50,
    }[source.slug]


def load_answer_key(source: Source) -> AnswerKey:
    by_qno: dict[int, str] = {}
    by_chapter_qno: dict[tuple[str, int], str] = {}
    solutions: dict[tuple[str, int], AnswerValue] = {}

    if source.slug == "c11":
        path = REPO_ROOT / "data" / "rank_booster_key.json"
        payload = json.loads(path.read_text(encoding="utf-8"))
        for entry in payload["answers"]:
            chapter = normalize_chapter(entry["chapter"], kind="rank_booster")
            raw = entry["answerRaw"]
            value = normalize_answer(raw, question_type=entry["answerType"])
            value.solution_md = entry.get("solutionMd", "")
            key = (chapter.slug, entry["qno"])
            by_chapter_qno[key] = raw
            solutions[key] = value
        return AnswerKey(by_qno, by_chapter_qno, solutions)

    texts = [(page, _page_text(source.pdf_path, page)) for page in source.answer_pages]

    if source.slug == "c1":
        for _page, text in texts:
            heading = C1_HEADING_RE.search(text)
            chapter = (
                normalize_chapter(heading.group(1))
                if heading
                else normalize_chapter("")
            )
            for qno, raw in parse_inline_answers(text).items():
                by_chapter_qno[(chapter.slug, qno)] = raw
    elif source.slug == "c14":
        for _page, text in texts:
            for qno, raw in parse_inline_answers(text).items():
                by_qno[qno] = raw
    else:
        max_qno = _expected_count(source)
        for page, text in texts:
            by_qno.update(
                parse_block_answers(text, max_qno, page_number=page)
            )

    return AnswerKey(by_qno, by_chapter_qno, solutions)


def answer_for(
    key: AnswerKey,
    *,
    chapter_slug: str,
    qno: int,
    numbering: str,
    question_type: str,
    kind: str,
) -> AnswerValue | None:
    if numbering == "per_chapter":
        raw = key.by_chapter_qno.get((chapter_slug, qno))
        if raw is None and (chapter_slug, qno) in key.solutions:
            return key.solutions[(chapter_slug, qno)]
    else:
        raw = key.by_qno.get(qno)
    if raw is None:
        return None
    return normalize_answer(raw, question_type=question_type)
