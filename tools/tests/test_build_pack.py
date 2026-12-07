from __future__ import annotations

import json

from PIL import Image

from tools.content.build_pack import _contact_sheet, _load_questions


def test_load_questions_jsonl(tmp_path):
    path = tmp_path / "questions.jsonl"
    path.write_text(json.dumps({"id": "q1"}) + "\n", encoding="utf-8")
    assert _load_questions(tmp_path) == [{"id": "q1"}]


def test_contact_sheet_renders_flagged_question(tmp_path):
    (tmp_path / "assets" / "source").mkdir(parents=True)
    Image.new("RGB", (20, 20), "white").save(
        tmp_path / "assets" / "source" / "q1.webp"
    )
    question = {
        "id": "q1",
        "source": "c7",
        "qno": 1,
        "chapter": "Kinematics",
        "type": "mcq",
        "stem_md": "A particle moves.",
        "options": {"A": "1", "B": "2", "C": "3", "D": "4"},
        "answer": {"kind": "mcq", "letters": ["A"]},
        "ocr_status": "needs_review",
        "issues": ["figure_missing"],
        "source_image": "assets/source/q1.webp",
    }
    path = _contact_sheet([question], tmp_path)
    html = path.read_text(encoding="utf-8")
    assert "q1" in html
    assert "figure_missing" in html
    assert "assets/source/q1.webp" in html
