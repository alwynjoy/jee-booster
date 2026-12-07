from __future__ import annotations

import pymupdf
from PIL import Image, ImageDraw

from tools.ocr.watermark import clean_watermark, crop_page_region


def test_clean_watermark_removes_pale_and_pink_but_keeps_black():
    image = Image.new("RGB", (200, 100), "white")
    draw = ImageDraw.Draw(image)
    draw.line((10, 50, 190, 50), fill=(0, 0, 0), width=3)
    draw.rectangle((20, 20, 60, 35), fill=(210, 210, 210))
    draw.rectangle((80, 20, 120, 35), fill=(245, 205, 215))

    cleaned, stats = clean_watermark(image)

    assert cleaned.getpixel((100, 50)) == (0, 0, 0)
    assert cleaned.getpixel((40, 28)) == (255, 255, 255)
    assert cleaned.getpixel((100, 28)) == (255, 255, 255)
    assert stats.lightened > 0
    assert stats.pixels == 200 * 100


def test_crop_page_region(tmp_path):
    path = tmp_path / "figure.pdf"
    doc = pymupdf.open()
    page = doc.new_page(width=400, height=600)
    page.draw_rect(pymupdf.Rect(100, 100, 300, 300), color=(0, 0, 0), width=2)
    doc.save(path)
    doc.close()

    image = crop_page_region(path, 1, (0.25, 0.16, 0.75, 0.5), dpi=150)
    assert image.width > 100
    assert image.height > 100
