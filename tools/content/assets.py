"""Source/question image cropping and asset output."""

from __future__ import annotations

from pathlib import Path

import pymupdf
from PIL import Image

from tools.ocr.watermark import clean_watermark


def render_page_pil(pdf_path: Path, page_number: int, *, dpi: int = 160) -> Image.Image:
    doc = pymupdf.open(pdf_path)
    try:
        page = doc[page_number - 1]
        pix = page.get_pixmap(dpi=dpi)
        return Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
    finally:
        doc.close()


def _crop(
    page_image: Image.Image,
    box: tuple[float, float, float, float],
    *,
    pad: int = 6,
) -> Image.Image | None:
    x0, y0, x1, y1 = box
    if not (0 <= x0 < x1 <= 1 and 0 <= y0 < y1 <= 1):
        return None
    width, height = page_image.size
    left = max(0, int(x0 * width) - pad)
    top = max(0, int(y0 * height) - pad)
    right = min(width, int(x1 * width) + pad)
    bottom = min(height, int(y1 * height) + pad)
    if right <= left or bottom <= top:
        return None
    return page_image.crop((left, top, right, bottom))


def stitch(images: list[Image.Image], *, gap: int = 14) -> Image.Image:
    if not images:
        raise ValueError("no images to stitch")
    if len(images) == 1:
        return images[0]
    width = max(image.width for image in images)
    height = sum(image.height for image in images) + gap * (len(images) - 1)
    canvas = Image.new("RGB", (width, height), "white")
    y = 0
    for image in images:
        canvas.paste(image, (0, y))
        y += image.height + gap
    return canvas


def crop_question_source(
    pdf_path: Path,
    page_regions: list[tuple[int, list[tuple[float, float, float, float]]]],
    *,
    dpi: int = 160,
) -> Image.Image | None:
    """Crop and stack all regions belonging to one question."""
    page_images = {
        page: render_page_pil(pdf_path, page, dpi=dpi)
        for page, _regions in page_regions
    }
    return crop_question_source_from_pages(page_images, page_regions)


def crop_question_source_from_pages(
    page_images: dict[int, Image.Image],
    page_regions: list[tuple[int, list[tuple[float, float, float, float]]]],
) -> Image.Image | None:
    """Crop/stack using already-rendered page images."""
    pieces: list[Image.Image] = []
    for page_number, regions in page_regions:
        page_image = page_images.get(page_number)
        if page_image is None:
            continue
        valid = [box for box in regions if _crop(page_image, box)]
        if not valid:
            pieces.append(page_image)
            continue
        for box in valid:
            piece = _crop(page_image, box)
            if piece is not None:
                pieces.append(piece)
    if not pieces:
        return None
    return stitch(pieces)


def save_webp(image: Image.Image, path: Path, *, quality: int = 92) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    cleaned, _stats = clean_watermark(image)
    cleaned.save(path, format="WEBP", quality=quality, method=6)
