from __future__ import annotations

import pymupdf
import pytest

from tools.structure.index_parser import (
    chapter_ranges,
    parse_answer_pairs,
    parse_c1_answer_key,
    parse_index_text,
    question_label_numbers,
)


def test_parse_c1_style_index_without_dots():
    text = """1
Kinematics
15
4
2.
Laws of Motion
15
6
25.
FILL YOUR ANSWER
33
26.
"""
    rows = parse_index_text(text)
    assert [(r.number, r.name, r.count) for r in rows] == [
        (1, "Kinematics", 15),
        (2, "Laws of Motion", 15),
    ]


def test_parse_dotted_index_and_ranges():
    text = """1.
Units Dimensions Errors & Vectors
8
4
2.
Kinematics
7
5
3.
Laws of Motion
2
6
"""
    rows = parse_index_text(text)
    assert [r.count for r in rows] == [8, 7, 2]
    ranges = chapter_ranges(rows)
    assert ranges["Units Dimensions Errors & Vectors"] == (1, 8)
    assert ranges["Kinematics"] == (9, 15)
    assert ranges["Laws of Motion"] == (16, 17)


def test_parse_answer_pairs():
    text = """Q
ANS
1.
4
2.
220
3.
Dropped
"""
    assert parse_answer_pairs(text) == {1: "4", 2: "220", 3: "Dropped"}


def test_parse_c1_answer_key():
    text = "1. c\n2. b\n3. Bonus (3100 is correct answer)\n"
    assert parse_c1_answer_key(text) == {
        1: "c",
        2: "b",
        3: "Bonus (3100 is correct answer)",
    }


def test_question_label_numbers_from_synthetic_pdf(tmp_path):
    path = tmp_path / "labels.pdf"
    doc = pymupdf.open()
    page = doc.new_page(width=400, height=600)
    page.insert_text((50, 100), "1. first", fontsize=12)
    page.insert_text((50, 200), "2. second", fontsize=12)
    page.insert_text((50, 300), "3. third", fontsize=12)
    doc.save(path)
    doc.close()

    assert question_label_numbers(path, 1) == [1, 2, 3]
