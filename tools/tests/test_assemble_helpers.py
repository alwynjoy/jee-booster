import pytest

from tools.content.assemble import (
    _figure_reference,
    _index_chapter_map,
    _merge_options,
    _merge_stems,
    _normalize_question,
    _question_id,
)
from tools.content.sources import SOURCE_BY_SLUG


def test_merge_split_stems():
    merged = _merge_stems(
        [
            "Statement I : A cyclist is moving on an unbanked road.",
            "In the light of the above statements, choose the correct answer.",
        ]
    )
    assert "Statement I" in merged
    assert "In the light" in merged


def test_merge_options_prefers_complete_set():
    options = _merge_options(
        [
            {"A": "", "B": "", "C": "", "D": ""},
            {"A": "1", "B": "2", "C": "3", "D": "4"},
        ]
    )
    assert options["D"] == "4"


def test_figure_reference_detection():
    assert _figure_reference("As shown in the figure, find the force.")
    assert _figure_reference("The graph below shows velocity.")
    assert not _figure_reference("A ball is dropped from rest.")


@pytest.mark.skipif(
    not SOURCE_BY_SLUG["c7"].pdf_path.exists(),
    reason="private qbank not present",
)
def test_index_chapter_map_for_c7():
    mapping = _index_chapter_map(SOURCE_BY_SLUG["c7"])
    assert mapping[1].slug == "units"
    assert mapping[100].slug == "modern-physics"


def test_normalize_question_and_id():
    source = SOURCE_BY_SLUG["c7"]
    item = _normalize_question(
        source,
        {
            "number": 1,
            "chapter": "U&D, ERRORS & VECTORS",
            "type": "mcq",
            "stem_md": "Question",
            "options": {"A": "1", "B": "2", "C": "3", "D": "4"},
            "figures": [],
            "regions": [],
            "notes": "",
        },
        4,
        "",
    )
    assert item is not None
    assert item["chapter_slug"] == "units"
    assert _question_id(source, {"chapter_slug": "units", "qno": 1}) == "phy:c7:001"
