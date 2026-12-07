from __future__ import annotations

import pymupdf
import pytest

from tools.ocr.render import cache_path, get_page_image, render_page_image


@pytest.fixture
def sample_pdf(tmp_path):
    path = tmp_path / "sample.pdf"
    doc = pymupdf.open()
    page = doc.new_page(width=400, height=600)
    page.insert_text((40, 80), "1. A particle moves with constant velocity.", fontsize=12)
    page.insert_text((40, 110), "2. Find the acceleration.", fontsize=12)
    doc.save(path)
    doc.close()
    return path


def test_render_page_image(sample_pdf):
    image = render_page_image(sample_pdf, 1, dpi=150)
    assert image.page_number == 1
    assert image.width > 400
    assert image.height > 600
    assert image.jpeg.startswith(b"\xff\xd8")
    assert image.data_url().startswith("data:image/jpeg;base64,")


def test_page_cache(sample_pdf, monkeypatch, tmp_path):
    monkeypatch.setattr("tools.ocr.render.REPO_ROOT", tmp_path)
    path = cache_path(sample_pdf, 1, 150)
    assert not path.exists()

    first = get_page_image(sample_pdf, 1, dpi=150)
    assert path.exists()
    second = get_page_image(sample_pdf, 1, dpi=150)

    assert first.sha256 == second.sha256
    assert second.jpeg == first.jpeg


def test_out_of_range_page(sample_pdf):
    with pytest.raises(ValueError):
        render_page_image(sample_pdf, 2)
