from __future__ import annotations

import pymupdf
from PIL import Image

from tools.content.assets import crop_question_source_from_pages, render_page_pil, stitch


def test_stitch_stacks_images():
    first = Image.new("RGB", (100, 40), "white")
    second = Image.new("RGB", (80, 30), "white")
    result = stitch([first, second], gap=10)
    assert result.size == (100, 80)


def test_render_and_crop_question_source(tmp_path):
    path = tmp_path / "page.pdf"
    doc = pymupdf.open()
    page = doc.new_page(width=400, height=600)
    page.draw_rect(pymupdf.Rect(50, 100, 350, 300), color=(0, 0, 0), width=2)
    doc.save(path)
    doc.close()

    page_image = render_page_pil(path, 1, dpi=150)
    cropped = crop_question_source_from_pages(
        {1: page_image}, [(1, [(0.1, 0.15, 0.9, 0.55)])]
    )
    assert cropped is not None
    assert cropped.width < page_image.width
    assert cropped.height < page_image.height
