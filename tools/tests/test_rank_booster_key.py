import json

import pytest

from tools.rank_booster_key import (
    classify_answer,
    parse_answer_key,
    to_json_dict,
    validate,
)

EXPECTED_COUNTS = [15, 15, 20, 15, 15, 15, 15, 15, 15, 20, 15, 20, 20, 15, 15, 15]
CHAPTER_TITLES = [
    "Kinematics",
    "Laws of Motion",
    "Work, Energy & Power",
    "Rotational Motion",
    "Gravitation",
    "Mechanical Properties of Solids & Fluids",
    "Simple Harmonic Motion",
    "Thermal Properties of Matter",
    "Kinetic Theory & Thermodynamics",
    "Electrostatics",
    "Capacitors",
    "Current Electricity",
    "Moving Charges & Magnetism",
    "Ray Optics",
    "Modern Physics — Part 1",
    "Modern Physics — Part 2",
]


def synthetic_markdown() -> str:
    lines: list[str] = []
    for chapter_no, (title, count) in enumerate(
        zip(CHAPTER_TITLES, EXPECTED_COUNTS, strict=True), start=1
    ):
        lines.append(f"## {chapter_no}. {title}")
        lines.append("")
        for qno in range(1, count + 1):
            if chapter_no == 1 and qno == 1:
                answer = "(a)"
                solution = "s_A=437.5"
            elif chapter_no == 4 and qno == 8:
                answer = "(a), (c), (d)"
                solution = "Multiple options are correct."
            else:
                answer = "(b)"
                solution = "Synthetic solution."
            lines.append(f"{qno}. **{answer}** {solution}")
        lines.append("")
    return "\n".join(lines)


@pytest.fixture(scope="module")
def key():
    return parse_answer_key(synthetic_markdown(), source="synthetic")


def test_parses_all_260_answers(key):
    assert key.total_questions == 260
    assert len(key.chapters) == 16


def test_chapter_counts_match_the_answer_grid(key):
    assert [chapter["count"] for chapter in key.chapters] == EXPECTED_COUNTS
    assert sum(EXPECTED_COUNTS) == 260


def test_chapter_numbering_and_titles(key):
    assert [chapter["number"] for chapter in key.chapters] == list(range(1, 17))
    assert key.chapters[0]["title"] == "Kinematics"
    assert key.chapters[-1]["title"] == "Modern Physics — Part 2"


def test_answer_pairs_are_unique(key):
    pairs = {(answer.chapter_no, answer.qno) for answer in key.answers}
    assert len(pairs) == 260


def test_first_answer_and_solution(key):
    first = key.answers[0]
    assert first.chapter_no == 1
    assert first.chapter == "Kinematics"
    assert first.qno == 1
    assert first.answer_raw == "(a)"
    assert first.answer_type == "mcq"
    assert first.answer_letters == ["a"]
    assert first.solution_md == "s_A=437.5"


def test_multiple_correct_answers_are_detected(key):
    rotational = [a for a in key.answers if a.chapter_no == 4]
    assert rotational[7].qno == 8
    assert rotational[7].answer_type == "msq"
    assert rotational[7].answer_letters == ["a", "c", "d"]


@pytest.mark.parametrize(
    "raw, expected_type, letters",
    [
        ("(a)", "mcq", ["a"]),
        ("(b) 2 Ω", "mcq", ["b"]),
        ("(a), (b), (d)", "msq", ["a", "b", "d"]),
        ("a+c+d", "msq", ["a", "c", "d"]),
        ("n = 2", "numerical", []),
        ("3 m/s", "numerical", []),
        ("≈ 7 fm", "numerical", []),
        ("SHM, motion is oscillatory", "text", []),
        ("inequality", "text", []),
    ],
)
def test_classify_answer(raw, expected_type, letters):
    answer_type, answer_letters = classify_answer(raw)
    assert answer_type == expected_type
    assert answer_letters == letters


def test_validation_has_no_errors(key):
    assert validate(key) == []


def test_json_shape(key):
    payload = to_json_dict(key)
    assert payload["totalQuestions"] == 260
    assert len(payload["answers"]) == 260
    assert payload["answers"][0]["chapterNo"] == 1
    assert payload["answers"][0]["solutionMd"]
    json.dumps(payload)
