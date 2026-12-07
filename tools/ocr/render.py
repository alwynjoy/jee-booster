"""PDF page rendering and on-disk caching for the OCR pipeline."""

from __future__ import annotations

import base64
import hashlib
from dataclasses import dataclass
from pathlib import Path

import pymupdf

from tools.ocr.config import REPO_ROOT


@dataclass(frozen=True)
class PageImage:
    pdf_path: Path
    page_number: int
    dpi: int
    jpeg: bytes
    width: int
    height: int
    sha256: str

    def data_url(self) -> str:
        encoded = base64.b64encode(self.jpeg).decode("ascii")
        return f"data:image/jpeg;base64,{encoded}"


def _pdf_digest(pdf_path: Path) -> str:
    return hashlib.sha256(pdf_path.read_bytes()).hexdigest()


def cache_path(pdf_path: Path, page_number: int, dpi: int) -> Path:
    digest = _pdf_digest(pdf_path)[:16]
    return (
        REPO_ROOT
        / "data"
        / "ocr_cache"
        / "pages"
        / digest
        / f"{page_number:04d}_{dpi}.jpg"
    )


def render_page_image(
    pdf_path: Path,
    page_number: int,
    *,
    dpi: int = 150,
    jpeg_quality: int = 92,
) -> PageImage:
    """Render a 1-based PDF page to JPEG bytes."""
    if page_number < 1:
        raise ValueError("page_number must be 1-based")

    doc = pymupdf.open(pdf_path)
    try:
        if page_number > doc.page_count:
            raise ValueError(f"page {page_number} out of range for {pdf_path.name}")
        page = doc[page_number - 1]
        pix = page.get_pixmap(dpi=dpi)
        jpeg = pix.tobytes("jpeg", jpg_quality=jpeg_quality)
    finally:
        doc.close()

    return PageImage(
        pdf_path=pdf_path,
        page_number=page_number,
        dpi=dpi,
        jpeg=jpeg,
        width=pix.width,
        height=pix.height,
        sha256=hashlib.sha256(jpeg).hexdigest(),
    )


def get_page_image(
    pdf_path: Path,
    page_number: int,
    *,
    dpi: int = 150,
    use_cache: bool = True,
) -> PageImage:
    """Load a cached page image or render and persist it."""
    path = cache_path(pdf_path, page_number, dpi)
    if use_cache and path.exists():
        jpeg = path.read_bytes()
        doc = pymupdf.open(pdf_path)
        try:
            page = doc[page_number - 1]
            pix = page.get_pixmap(dpi=dpi)
            width, height = pix.width, pix.height
        finally:
            doc.close()
        return PageImage(
            pdf_path=pdf_path,
            page_number=page_number,
            dpi=dpi,
            jpeg=jpeg,
            width=width,
            height=height,
            sha256=hashlib.sha256(jpeg).hexdigest(),
        )

    image = render_page_image(pdf_path, page_number, dpi=dpi)
    if use_cache:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(image.jpeg)
    return image
