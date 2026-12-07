"""Parse the Challenge 11 Rank Booster answer-key Markdown.

The output is a build-time JSON artifact that the content pipeline joins to
the OCR-extracted Rank Booster questions by (chapter, question number).
"""

from __future__ import annotations

import argparse
import json
import re
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable

CHAPTER_RE = re.compile(r"^## (\d+)\. (.+)$", re.MULTILINE)
QUESTION_RE = re.compile(r"^(\d+)\.\s+\*\*(.+?)\*\*\s*(.*)$", re.MULTILINE)
OPTION_RE = re.compile(r"\(([a-dA-D])\)")
LETTER_ONLY_RE = re.compile(r"^\(?([a-dA-D])\)?$")
NUMERIC_HINT_RE = re.compile(
    r"(?:\d|\\frac|\\sqrt|\\times|\\approx|\\infty|∞|×|≈|=)"
)


@dataclass(frozen=True)
class RankBoosterAnswer:
    chapter_no: int
    chapter: str
    qno: int
    answer_raw: str
    answer_type: str
    answer_letters: list[str]
    solution_md: str


@dataclass(frozen=True)
class RankBoosterKey:
    source: str
    total_questions: int
    chapters: list[dict[str, object]]
    answers: list[RankBoosterAnswer]


def classify_answer(answer_raw: str) -> tuple[str, list[str]]:
    """Classify an answer as mcq, msq, numerical or text.

    Returns (type, option letters). Option letters are lower-case.
    """
    raw = answer_raw.strip()

    if raw.lower().startswith(("shm", "inequality")):
        return "text", []

    letters = [match.lower() for match in OPTION_RE.findall(raw)]
    if len(letters) == 1:
        return "mcq", letters
    if len(letters) > 1:
        return "msq", letters

    # Some detailed answers use "a+c+d" without parentheses.
    plus_letters = [
        part.strip().lower()
        for part in re.split(r"\s*\+\s*", raw)
        if LETTER_ONLY_RE.fullmatch(part.strip())
    ]
    if len(plus_letters) > 1:
        return "msq", plus_letters
    if len(plus_letters) == 1:
        return "mcq", plus_letters

    if re.fullmatch(r"[a-dA-D]", raw):
        return "mcq", [raw.lower()]

    if NUMERIC_HINT_RE.search(raw):
        return "numerical", []
    return "text", []


def parse_answer_key(markdown: str, source: str = "") -> RankBoosterKey:
    chapters: list[dict[str, object]] = []
    answers: list[RankBoosterAnswer] = []

    matches = list(CHAPTER_RE.finditer(markdown))
    for index, match in enumerate(matches):
        chapter_no = int(match.group(1))
        chapter = match.group(2).strip()
        body_start = match.end()
        body_end = matches[index + 1].start() if index + 1 < len(matches) else len(markdown)
        body = markdown[body_start:body_end]

        questions = list(QUESTION_RE.finditer(body))
        chapters.append(
            {
                "number": chapter_no,
                "title": chapter,
                "count": len(questions),
            }
        )

        for question in questions:
            qno = int(question.group(1))
            answer_raw = question.group(2).strip()
            solution_md = question.group(3).strip()
            answer_type, answer_letters = classify_answer(answer_raw)
            answers.append(
                RankBoosterAnswer(
                    chapter_no=chapter_no,
                    chapter=chapter,
                    qno=qno,
                    answer_raw=answer_raw,
                    answer_type=answer_type,
                    answer_letters=answer_letters,
                    solution_md=solution_md,
                )
            )

    return RankBoosterKey(
        source=source,
        total_questions=len(answers),
        chapters=chapters,
        answers=answers,
    )


def to_json_dict(key: RankBoosterKey) -> dict[str, object]:
    return {
        "source": key.source,
        "totalQuestions": key.total_questions,
        "chapters": key.chapters,
        "answers": [
            {
                "chapterNo": answer.chapter_no,
                "chapter": answer.chapter,
                "qno": answer.qno,
                "answerRaw": answer.answer_raw,
                "answerType": answer.answer_type,
                "answerLetters": answer.answer_letters,
                "solutionMd": answer.solution_md,
            }
            for answer in key.answers
        ],
    }


def write_json(key: RankBoosterKey, output_path: Path) -> None:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(
        json.dumps(to_json_dict(key), indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def validate(key: RankBoosterKey) -> list[str]:
    errors: list[str] = []
    if key.total_questions != 260:
        errors.append(f"expected 260 questions, found {key.total_questions}")
    if len(key.chapters) != 16:
        errors.append(f"expected 16 chapters, found {len(key.chapters)}")

    seen: set[tuple[int, int]] = set()
    for answer in key.answers:
        key_pair = (answer.chapter_no, answer.qno)
        if key_pair in seen:
            errors.append(f"duplicate answer for chapter {answer.chapter_no} Q{answer.qno}")
        seen.add(key_pair)
        if not answer.solution_md:
            errors.append(f"missing solution for chapter {answer.chapter_no} Q{answer.qno}")

    return errors


def iter_answer_pairs(key: RankBoosterKey) -> Iterable[tuple[int, int, str]]:
    for answer in key.answers:
        yield answer.chapter_no, answer.qno, answer.answer_raw


def main() -> int:
    repo_root = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--input",
        type=Path,
        default=repo_root
        / "qbank"
        / "JEE 2027 Challenges"
        / "Challenge 11_Rank Booster Questions Physics_AnswerKey.md",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=repo_root / "data" / "rank_booster_key.json",
    )
    args = parser.parse_args()

    key = parse_answer_key(
        args.input.read_text(encoding="utf-8"),
        source=str(args.input.relative_to(repo_root))
        if args.input.is_relative_to(repo_root)
        else str(args.input),
    )
    errors = validate(key)
    if errors:
        for error in errors:
            print(f"error: {error}")
        return 1

    write_json(key, args.output)
    print(f"parsed {key.total_questions} answers across {len(key.chapters)} chapters")
    print(f"wrote {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
