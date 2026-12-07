from tools.content.crop_quality import evaluate_crop


def test_full_page_fallback_is_flagged():
    status, issues = evaluate_crop({"regions": [], "figure_boxes": []})
    assert status == "needs_crop_review"
    assert "full_page_fallback" in issues


def test_normal_crop_is_ok():
    question = {
        "regions": [{"page": 1, "box": (0.1, 0.1, 0.45, 0.3)}],
        "figure_boxes": [],
        "issues": [],
    }
    assert evaluate_crop(question) == ("ok", [])


def test_large_crop_is_flagged():
    question = {
        "regions": [{"page": 1, "box": (0.05, 0.05, 0.95, 0.65)}],
        "figure_boxes": [],
        "issues": [],
    }
    status, issues = evaluate_crop(question)
    assert status == "needs_crop_review"
    assert "large_crop" in issues


def test_missing_figure_box_is_flagged():
    question = {
        "regions": [{"page": 1, "box": (0.1, 0.1, 0.45, 0.3)}],
        "figure_boxes": [],
        "issues": ["figure_missing"],
    }
    status, issues = evaluate_crop(question)
    assert status == "needs_crop_review"
    assert "figure_missing" in issues
