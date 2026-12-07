"""Prototype figure cropping and pale/pink watermark cleanup."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

import numpy as np
import pymupdf
from PIL import Image


@dataclass(frozen=True)
class CleanupStats:
    pixels: int
    lightened: int


def clean_watermark(image: Image.Image) -> tuple[Image.Image, CleanupStats]:
    """Whitening pale-gray and pink-tinted watermark pixels.

    Dark linework and labels are preserved. This is intentionally conservative:
    it removes near-white/pale pixels and pink pixels, not arbitrary gray art.
    """
    rgb = np.array(image.convert("RGB"), dtype=np.int16)
    red, green, blue = rgb[:, :, 0], rgb[:, :, 1], rgb[:, :, 2]
    maximum = np.maximum(np.maximum(red, green), blue)
    minimum = np.minimum(np.minimum(red, green), blue)
    luminance = 0.299 * red + 0.587 * green + 0.114 * blue

    pale = (luminance > 205) & ((maximum - minimum) < 20)
    pink = (red > green + 6) & (red > blue + 6) & (red > 170) & (luminance > 150)
    mask = pale | pink

    output = rgb.copy()
    output[mask] = 255
    return Image.fromarray(output.astype(np.uint8), mode="RGB"), CleanupStats(
        pixels=rgb.shape[0] * rgb.shape[1],
        lightened=int(mask.sum()),
    )


def crop_page_region(
    pdf_path: Path,
    page_number: int,
    bbox: tuple[float, float, float, float],
    *,
    dpi: int = 200,
) -> Image.Image:
    """Crop a normalized 0..1 bbox from a PDF page."""
    doc = pymupdf.open(pdf_path)
    try:
        page = doc[page_number - 1]
        width, height = page.rect.width, page.rect.height
        x0, y0, x1, y1 = bbox
        rect = pymupdf.Rect(x0 * width, y0 * height, x1 * width, y1 * height)
        pix = page.get_pixmap(clip=rect, dpi=dpi)
        return Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
    finally:
        doc.close()


def clean_figure(
    pdf_path: Path,
    page_number: int,
    bbox: tuple[float, float, float, float],
    *,
    dpi: int = 200,
) -> tuple[Image.Image, CleanupStats]:
    return clean_watermark(crop_page_region(pdf_path, page_number, bbox, dpi=dpi))
