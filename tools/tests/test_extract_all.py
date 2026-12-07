import pytest

from tools.content.extract_all import PageOutcome, chapter_hints
from tools.content.sources import SOURCE_BY_SLUG


@pytest.mark.skipif(
    not SOURCE_BY_SLUG["c7"].pdf_path.exists(),
    reason="private qbank not present",
)
def test_chapter_hints_for_sources_with_index():
    hints = chapter_hints(SOURCE_BY_SLUG["c7"])
    assert "Units Dimensions Errors & Vectors" in hints[4]
    assert "Work Power Energy" in hints[4]
    assert 5 in hints


def test_page_outcome_shape():
    outcome = PageOutcome("c7", 4, "gpt-6-luna", 10, 0, 0.0012, False)
    assert outcome.questions == 10
    assert outcome.error == ""
