from __future__ import annotations

import pytest

from tools.ocr.schema import (
    Box,
    ExtractedQuestion,
    PageExtraction,
    completeness,
    from_dict,
    to_dict,
    validate_page,
)


def page_with(question: ExtractedQuestion) -> PageExtraction:
    return PageExtraction(questions=[question])


def mcq(**overrides):
    data = {
        "number": 1,
        "chapter": "Kinematics",
        "type": "mcq",
        "stem_md": "A particle moves with $v=2t$.",
        "options": {"A": "$1$", "B": "$2$", "C": "$3$", "D": "$4$"},
        "figures": [],
        "regions": [],
        "notes": "",
    }
    data.update(overrides)
    return data


def test_valid_page_has_no_issues():
    page = from_dict({"questions": [mcq()]})
    assert validate_page(page) == []
    assert completeness(page)["mcq"] == 1


def test_missing_mcq_option_is_flagged():
    page = from_dict({"questions": [mcq(options={"A": "1", "B": "", "C": "3", "D": "4"})]})
    issues = validate_page(page)
    assert [issue.code for issue in issues] == ["missing_options"]


def test_numerical_question_allows_empty_options():
    page = from_dict(
        {
            "questions": [
                mcq(
                    type="numerical",
                    stem_md="Find the value of $n$.",
                    options={"A": "", "B": "", "C": "", "D": ""},
                )
            ]
        }
    )
    assert validate_page(page) == []


def test_unbalanced_latex_is_flagged():
    page = from_dict({"questions": [mcq(stem_md="A particle with $v=2t")]})
    assert [issue.code for issue in validate_page(page)] == ["latex_unbalanced"]


def test_invalid_box_is_flagged():
    page = from_dict(
        {
            "questions": [
                mcq(
                    figures=[
                        {
                            "x0": 0.8,
                            "y0": 0.1,
                            "x1": 0.2,
                            "y1": 0.3,
                            "caption": "bad",
                        }
                    ]
                )
            ]
        }
    )
    assert [issue.code for issue in validate_page(page)] == ["bad_box"]


def test_duplicate_number_is_flagged():
    payload = {"questions": [mcq(number=1), mcq(number=1)]}
    page = from_dict(payload)
    assert "duplicate_number" in [issue.code for issue in validate_page(page)]


def test_round_trip():
    payload = {"questions": [mcq(figures=[{"x0": 0.1, "y0": 0.2, "x1": 0.3, "y1": 0.4, "caption": "fig"}])]}
    page = from_dict(payload)
    assert to_dict(page)["questions"][0]["figures"][0]["caption"] == "fig"


def test_bad_payload_raises():
    with pytest.raises(ValueError):
        from_dict({"notQuestions": []})
