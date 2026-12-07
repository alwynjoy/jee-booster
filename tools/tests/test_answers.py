from __future__ import annotations

import pytest

from tools.content.answers import (
    load_answer_key,
    normalize_answer,
    parse_block_answers,
    parse_inline_answers,
)
from tools.content.sources import SOURCE_BY_SLUG

HAS_CONTENT = SOURCE_BY_SLUG["c2"].pdf_path.exists()


def test_inline_answers_ignore_index_footer():
    parsed = parse_inline_answers("1. c\n2. b\n3. d\n12.\nINDEX\n")
    assert parsed == {1: "c", 2: "b", 3: "d"}


def test_block_answers_recover_missing_dot_and_multiline_dropped():
    text = """31
Q
ANS
1.
4
30.
2
31
2
Q
ANS
32.
3
"""
    parsed = parse_block_answers(text, 40, page_number=31)
    assert parsed[1] == "4"
    assert parsed[30] == "2"
    assert parsed[31] == "2"
    assert parsed[32] == "3"


def test_block_answers_does_not_read_page_number_as_question():
    parsed = parse_block_answers("ANSWER KEY\n35\nQ\nANS\n1.\n4\n", 200, page_number=35)
    assert parsed == {1: "4"}


def test_normalize_mcq_and_msq():
    assert normalize_answer("(a)", question_type="mcq").letters == ["a"]
    assert normalize_answer("2", question_type="mcq").letters == ["b"]
    assert normalize_answer("(a), (c), (d)", question_type="mcq").kind == "msq"
    assert normalize_answer("1,2,4", question_type="mcq").kind == "msq"


def test_normalize_numeric_variants():
    assert normalize_answer("n=2", question_type="numerical").exact_value == 2
    assert normalize_answer("3 m/s", question_type="numerical").exact_value == 3
    assert normalize_answer("1/√2", question_type="numerical").exact_value == pytest.approx(
        0.7071, abs=1e-4
    )
    assert normalize_answer(
        "5.28×10⁸ Pa", question_type="numerical"
    ).exact_value == pytest.approx(5.28e8)
    ranged = normalize_answer("266-267", question_type="numerical")
    assert ranged.min_value == 266
    assert ranged.max_value == 267


def test_bonus_and_dropped_status():
    bonus = normalize_answer("Bonus (3100 is correct answer)", question_type="numerical")
    assert bonus.official_status == "bonus"
    assert bonus.exact_value == 3100
    assert bonus.test_eligible is True

    dropped = normalize_answer("Dropped (Correct Answer is 32)", question_type="numerical")
    assert dropped.official_status == "dropped"
    assert dropped.exact_value == 32
    assert dropped.test_eligible is False
    assert dropped.practice_eligible is True


def test_watermark_text_is_not_an_answer():
    value = normalize_answer("CLICK FOR SOLUTION", question_type="mcq")
    assert value.test_eligible is False
    assert value.kind == "text"


@pytest.mark.skipif(not HAS_CONTENT, reason="private qbank not present")
def test_actual_answer_keys_cover_expected_counts():
    expected = {
        "c2": 200,
        "c3": 200,
        "c4": 200,
        "c5": 200,
        "c6": 200,
        "c7": 100,
        "c8": 200,
        "c9": 141,
        "c14": 30,
        "c15": 50,
    }
    for slug, count in expected.items():
        key = load_answer_key(SOURCE_BY_SLUG[slug])
        assert len(key.by_qno) == count, slug


@pytest.mark.skipif(not HAS_CONTENT, reason="private qbank not present")
def test_c1_key_counts_and_bonus():
    key = load_answer_key(SOURCE_BY_SLUG["c1"])
    assert len(key.by_chapter_qno) == 406
    assert key.by_chapter_qno[("units", 11)] == "Bonus (3100 is correct answer)"


@pytest.mark.skipif(not HAS_CONTENT, reason="private qbank not present")
def test_c11_key_includes_solutions():
    key = load_answer_key(SOURCE_BY_SLUG["c11"])
    assert len(key.solutions) == 260
    first = key.solutions[("kinematics", 1)]
    assert first.solution_md
