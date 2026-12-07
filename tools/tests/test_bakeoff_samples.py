import pytest

from tools.ocr.bakeoff import CHALLENGES, SAMPLES

if not CHALLENGES.exists():
    pytest.skip("private qbank not present", allow_module_level=True)


def test_samples_cover_all_required_sources():
    assert {sample.source for sample in SAMPLES} == {
        "C1",
        "C2",
        "C7",
        "C9",
        "C14",
        "C15",
    }
    for sample in SAMPLES:
        assert (CHALLENGES / sample.pdf_name).exists()
        assert sample.page >= 1
