from __future__ import annotations

from PIL import Image

from tools.content.crop_quality import evaluate_figures


def make_image(path, color="white", size=(100, 80)):
    Image.new("RGB", size, color).save(path)


def test_blank_figure_is_flagged(tmp_path):
    path = tmp_path / "blank.webp"
    make_image(path)
    question = {
        "figure_assets": [{"path": "blank.webp"}],
        "figure_boxes": [{"page": 1, "box": [0.1, 0.1, 0.3, 0.3]}],
    }
    status, issues = evaluate_figures(question, tmp_path)
    assert status == "needs_figure_review"
    assert "blank_figure" in issues


def test_dense_and_large_box_are_flagged(tmp_path):
    path = tmp_path / "dark.webp"
    make_image(path, color="black", size=(400, 300))
    question = {
        "figure_assets": [{"path": "dark.webp"}],
        "figure_boxes": [{"page": 1, "box": [0.05, 0.05, 0.95, 0.95]}],
    }
    status, issues = evaluate_figures(question, tmp_path)
    assert status == "needs_figure_review"
    assert "dense_figure" in issues
    assert "large_figure_box" in issues


def test_normal_figure_is_ok(tmp_path):
    path = tmp_path / "line.webp"
    img = Image.new("RGB", (300, 200), "white")
    for x in range(20, 280):
        img.putpixel((x, 100), (0, 0, 0))
    img.save(path)
    question = {
        "figure_assets": [{"path": "line.webp"}],
        "figure_boxes": [{"page": 1, "box": [0.1, 0.1, 0.3, 0.3]}],
    }
    assert evaluate_figures(question, tmp_path) == ("ok", [])
