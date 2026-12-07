"""Crop-quality heuristics for the manual review queue."""

from __future__ import annotations

from pathlib import Path

from PIL import Image


def _area(box: tuple[float, float, float, float]) -> float:
    x0, y0, x1, y1 = box
    return max(0.0, x1 - x0) * max(0.0, y1 - y0)


def evaluate_figures(question: dict, content_dir: Path) -> tuple[str, list[str]]:
    """Check figure assets for blank/dense crops and bad boxes."""
    assets = question.get("figure_assets") or []
    boxes = question.get("figure_boxes") or []
    if not assets:
        return "no_figures", []

    issues: list[str] = []
    for index, asset in enumerate(assets):
        path = content_dir / asset.get("path", "")
        if not path.exists():
            issues.append("missing_figure_file")
            continue
        try:
            image = Image.open(path).convert("L")
        except Exception:
            issues.append("unreadable_figure")
            continue
        width, height = image.size
        pixels = list(image.getdata())
        ink = sum(1 for value in pixels if value < 220) / max(1, len(pixels))
        if width < 80 or height < 40:
            issues.append("low_resolution_figure")
        if ink < 0.004:
            issues.append("blank_figure")
        if ink > 0.35:
            issues.append("dense_figure")
        if index < len(boxes):
            box = tuple(boxes[index]["box"])
            area = _area(box)
            if area > 0.15:
                issues.append("large_figure_box")
            if area < 0.002:
                issues.append("tiny_figure_box")
        else:
            issues.append("missing_figure_box")

    return ("needs_figure_review" if issues else "ok"), sorted(set(issues))



def evaluate_crop(question: dict) -> tuple[str, list[str]]:
    """Return (crop_status, crop_issues) for a question record."""
    regions = question.get("regions") or []
    figure_boxes = question.get("figure_boxes") or []
    issues: list[str] = []

    if not regions:
        issues.append("full_page_fallback")
        return "needs_crop_review", issues

    boxes = [tuple(region["box"]) for region in regions if region.get("box")]
    pages = {region.get("page") for region in regions}
    if len(pages) > 2:
        issues.append("multi_page_crop")

    valid = [
        box
        for box in boxes
        if 0 <= box[0] < box[2] <= 1 and 0 <= box[1] < box[3] <= 1
    ]
    if len(valid) != len(boxes):
        issues.append("invalid_box")

    if valid:
        union_area = sum(_area(box) for box in valid)
        max_area = max(_area(box) for box in valid)
        if union_area > 0.35 or max_area > 0.30:
            issues.append("large_crop")
        if any(_area(box) < 0.004 for box in valid):
            issues.append("tiny_crop")
    else:
        issues.append("no_valid_box")

    if len(regions) > 6:
        issues.append("too_many_regions")

    if question.get("issues") and "figure_missing" in question["issues"]:
        issues.append("figure_missing")

    if not figure_boxes and question.get("figure_assets"):
        issues.append("figure_boxes_missing")

    return ("needs_crop_review" if issues else "ok"), issues
