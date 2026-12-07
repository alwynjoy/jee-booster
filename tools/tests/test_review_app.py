import pytest
from fastapi.testclient import TestClient

from tools.review_app import QUESTIONS_PATH, _apply_override, _summary, app

if not QUESTIONS_PATH.exists():
    pytest.skip(
        "review-app fixtures require a local generated content pack",
        allow_module_level=True,
    )

client = TestClient(app)


def test_stats_endpoint():
    data = client.get("/api/stats").json()
    assert data["total"] == 2187
    assert data["needsReview"] >= 0
    assert data["cropReview"] >= 0


def test_priority_queue_is_non_empty():
    data = client.get("/api/questions?filter=figures&limit=5").json()
    assert data["total"] > 0
    assert len(data["items"]) <= 5
    assert data["items"][0]["figureCount"] > 0


def test_figure_filters():
    figures = client.get("/api/questions?filter=figures&limit=5").json()
    assert figures["total"] > 0
    assert figures["items"][0]["figureCount"] > 0

    flagged = client.get("/api/questions?filter=figure_issues&limit=50").json()
    assert flagged["total"] > 0
    assert "figureIssues" in flagged["items"][0]


def test_multipage_filter():
    data = client.get("/api/questions?filter=multipage&limit=20").json()
    assert data["total"] >= 3
    assert all(item["spanPages"] > 1 for item in data["items"])


def test_chapter_options_are_source_specific():
    rank = client.get("/api/question/phy:c11:kinematics:001").json()
    rank_displays = {chapter["display"] for chapter in rank["chapters"]}
    assert "Units & Measurement" not in rank_displays
    assert "Modern Physics Part 1" in rank_displays

    yearly = client.get("/api/question/phy:c7:001").json()
    yearly_displays = {chapter["display"] for chapter in yearly["chapters"]}
    assert "Modern Physics" in yearly_displays
    assert "Modern Physics Part 1" not in yearly_displays


def test_question_endpoint_has_pages():
    listing = client.get("/api/questions?filter=all&limit=1").json()
    qid = listing["items"][0]["id"]
    data = client.get(f"/api/question/{qid}").json()
    assert data["question"]["id"] == qid
    assert data["pageUrls"]
    assert data["chapters"]


def test_apply_override_fields():
    question = {"id": "q1", "stem_md": "old", "regions": []}
    _apply_override(
        question,
        {"stem_md": "new", "regions": [{"page": 1, "box": [0, 0, 1, 1]}], "reviewed": True},
    )
    assert question["stem_md"] == "new"
    assert question["regions"][0]["page"] == 1
    assert question["reviewed"] is True


def test_summary_shape():
    question = {
        "id": "phy:c7:001",
        "source": "c7",
        "qno": 1,
        "chapter": "Kinematics",
        "type": "mcq",
        "ocr_status": "ok",
        "crop_status": "ok",
        "crop_issues": [],
        "issues": [],
        "review_priority": "ok",
        "reviewed": False,
        "source_image": "assets/source/x.webp",
    }
    summary = _summary(question)
    assert summary["id"] == "phy:c7:001"
    assert summary["sourceImage"].startswith("/api/asset/")
