from tools.content.dedupe import apply_duplicate_report, find_duplicates


def question(qid, stem, answer="A", chapter="kinematics", year=2020):
    return {
        "id": qid,
        "subject": "Physics",
        "chapter_slug": chapter,
        "year": year,
        "stem_md": stem,
        "options": {"A": "1", "B": "2", "C": "3", "D": "4"},
        "answer": {"kind": "mcq", "letters": [answer]},
        "ocr_status": "ok",
        "test_eligible": True,
        "practice_eligible": True,
        "solution_md": "",
    }


def test_identical_questions_cluster():
    questions = [
        question("a", "A ball is thrown vertically upward with speed u. Find the maximum height."),
        question("b", "A ball is thrown vertically upward with speed u. Find the maximum height."),
    ]
    result = find_duplicates(questions)
    assert len(result.duplicate_of) == 1
    assert len(result.clusters) == 1
    apply_duplicate_report(questions, result)
    assert sum(1 for q in questions if q["test_eligible"]) == 1
    assert any(q.get("duplicate_of") for q in questions)


def test_different_numeric_values_do_not_cluster():
    questions = [
        question("a", "A ball is thrown upward with speed 10 m/s. Find the maximum height."),
        question("b", "A ball is thrown upward with speed 20 m/s. Find the maximum height."),
    ]
    result = find_duplicates(questions)
    assert result.duplicate_of == {}


def test_different_answer_does_not_cluster():
    questions = [
        question("a", "A ball is thrown upward with speed 10 m/s. Find the maximum height."),
        question(
            "b",
            "A ball is thrown upward with speed 10 m/s. Find the maximum height.",
            answer="B",
        ),
    ]
    result = find_duplicates(questions)
    assert result.duplicate_of == {}
