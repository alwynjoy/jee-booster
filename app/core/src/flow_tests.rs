use serde_json::json;

use crate::attempts::{
    CreateMultiTestRequest, CreateTestRequest, MarkingScheme, RevisionRequest, TestConfig,
    begin_attempt, create_multi_test, create_revision_attempt, create_test, delete_attempt,
    discard_attempt, get_exam_attempt, history, mark_question_visited, review_attempt,
    save_response, set_question_mark, submit_attempt,
};
use crate::chapters::chapters;
use crate::coverage::{coverage_rows, reserved_question_ids};
use crate::mistakes::{list_bookmarks, list_mistakes, revision_question_ids, set_bookmark};
use crate::mode::{Mode, QuestionType};
use crate::multi_selection::{MultiSelectionRequest, SubjectSelection};
use crate::practice::{
    check_practice_answer, end_practice_session, next_practice_question, practice_item_question,
    practice_session, start_practice,
};
use crate::selection::{ChapterAllocation, SelectionRequest};
use crate::settings::{
    export_progress, import_progress, reset_student_data, set_setting, settings,
};
use crate::test_support::{add_options, add_question, fixture, scope};

fn temp_assets() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn mini_request(count: usize) -> CreateTestRequest {
    CreateTestRequest {
        selection: SelectionRequest {
            mode: Mode::Mini,
            scope: scope(&["phy:mechanics"]),
            eligibility: crate::scope::Eligibility::Test,
            count,
            allocation: ChapterAllocation::Equal,
            type_mix: None,
            seed: 5,
        },
        config: TestConfig {
            duration_sec: Some(600),
            marking: MarkingScheme::jee(),
        },
    }
}

fn seed_three_questions(conn: &rusqlite::Connection) {
    add_question(
        conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(conn, "phy:mechanics:001", &["B"]);
    add_question(
        conn,
        "phy:mechanics:002",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        2,
    );
    add_options(conn, "phy:mechanics:002", &["A"]);
    add_question(
        conn,
        "phy:mechanics:003",
        "phy:mechanics",
        QuestionType::Numerical,
        "phy:col2020",
        3,
    );
}

#[test]
fn paper_places_section_a_before_section_b() {
    let conn = fixture();
    for index in 1..=6 {
        add_question(
            &conn,
            &format!("phy:mechanics:{index:03}"),
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            index,
        );
    }
    for index in 7..=12 {
        add_question(
            &conn,
            &format!("phy:mechanics:{index:03}"),
            "phy:mechanics",
            QuestionType::Numerical,
            "phy:col2020",
            index,
        );
    }
    let assets = temp_assets();
    let exam = create_test(
        &conn,
        &mini_request(12),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    let sections: Vec<&str> = exam
        .questions
        .iter()
        .map(|question| question.section.as_str())
        .collect();
    assert_eq!(
        sections,
        vec!["A"; 6]
            .into_iter()
            .chain(vec!["B"; 6])
            .collect::<Vec<_>>()
    );
}

#[test]
fn exam_hides_answers_then_scores_reviews_and_records_coverage() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();

    let attempt = create_test(
        &conn,
        &mini_request(3),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    assert_eq!(attempt.questions.len(), 3);
    let sections: Vec<&str> = attempt
        .questions
        .iter()
        .map(|question| question.section.as_str())
        .collect();
    assert_eq!(sections, vec!["A", "A", "B"]);
    assert_eq!(attempt.remaining_sec, Some(600));
    assert!(!attempt.expired);
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM attempt_questions", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap(),
        3
    );
    assert_eq!(reserved_question_ids(&conn, Mode::Mini).unwrap().len(), 3);

    let serialized = serde_json::to_string(&attempt).unwrap();
    assert!(!serialized.contains("solution"));
    assert!(!serialized.contains("isCorrect"));
    assert!(!serialized.contains("correctAnswer"));

    assert!(
        review_attempt(&conn, &attempt.id, "2026-01-01 10:01:00", assets.path()).is_err(),
        "active attempts must not expose answers"
    );

    save_response(
        &conn,
        &attempt.id,
        "phy:mechanics:001",
        Some(json!("B")),
        "2026-01-01 10:01:00",
    )
    .unwrap();
    save_response(
        &conn,
        &attempt.id,
        "phy:mechanics:002",
        Some(json!("B")),
        "2026-01-01 10:02:00",
    )
    .unwrap();
    save_response(
        &conn,
        &attempt.id,
        "phy:mechanics:003",
        Some(json!("1")),
        "2026-01-01 10:03:00",
    )
    .unwrap();

    let resumed =
        get_exam_attempt(&conn, &attempt.id, "2026-01-01 10:05:00", assets.path()).unwrap();
    assert_eq!(resumed.remaining_sec, Some(300));
    assert_eq!(resumed.questions[0].response, Some(json!("B")));

    set_question_mark(&conn, &attempt.id, "phy:mechanics:001", true).unwrap();
    set_bookmark(&conn, "phy:mechanics:001", true).unwrap();
    let summary = submit_attempt(&conn, &attempt.id, "2026-01-01 10:10:00").unwrap();
    assert_eq!(summary.score, 7.0);
    assert_eq!(summary.max_score, 12.0);
    assert_eq!(summary.correct, 2);
    assert_eq!(summary.incorrect, 1);
    assert_eq!(summary.unattempted, 0);
    assert!((summary.accuracy - 66.666).abs() < 0.01);
    assert_eq!(summary.used_sec, 600);

    let coverage = coverage_rows(&conn, Mode::Mini).unwrap();
    assert_eq!(coverage.len(), 3);
    assert!(
        coverage
            .iter()
            .all(|row| row.cycle == 1 && row.seen_count == 1)
    );
    assert!(reserved_question_ids(&conn, Mode::Mini).unwrap().is_empty());

    let mistakes = list_mistakes(&conn, Some("phy")).unwrap();
    assert_eq!(mistakes.len(), 1);
    assert_eq!(mistakes[0].question_id, "phy:mechanics:002");
    assert_eq!(mistakes[0].wrong_count, 1);

    let review = review_attempt(&conn, &attempt.id, "2026-01-01 10:11:00", assets.path()).unwrap();
    assert_eq!(review.questions.len(), 3);
    let first = review
        .questions
        .iter()
        .find(|question| question.question.id == "phy:mechanics:001")
        .unwrap();
    assert!(first.question.marked);
    assert!(first.bookmarked);
    let second = review
        .questions
        .iter()
        .find(|question| question.question.id == "phy:mechanics:002")
        .unwrap();
    assert_eq!(second.correct, Some(false));
    assert_eq!(second.answer.letters, vec!["A"]);
    assert_eq!(second.marks, -1.0);

    assert_eq!(history(&conn, "2026-01-01 10:12:00").unwrap().len(), 1);
    assert!(!discard_attempt(&conn, &attempt.id).unwrap());
}

#[test]
fn invalid_responses_are_rejected() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();
    let attempt = create_test(
        &conn,
        &mini_request(1),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    let question = &attempt.questions[0];
    if question.q_type == QuestionType::Mcq {
        assert!(
            save_response(
                &conn,
                &attempt.id,
                &question.id,
                Some(json!("Z")),
                "2026-01-01 10:01:00"
            )
            .is_err()
        );
    } else {
        assert!(
            save_response(
                &conn,
                &attempt.id,
                &question.id,
                Some(json!("not-a-number")),
                "2026-01-01 10:01:00"
            )
            .is_err()
        );
    }
}

#[test]
fn training_flow_handles_msq_exact_set_and_unattempted_questions() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:004",
        "phy:mechanics",
        QuestionType::Msq,
        "phy:col2020",
        4,
    );
    add_options(&conn, "phy:mechanics:004", &["B", "C"]);
    add_question(
        &conn,
        "phy:mechanics:005",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        5,
    );
    add_options(&conn, "phy:mechanics:005", &["D"]);
    let assets = temp_assets();
    let attempt = create_test(
        &conn,
        &mini_request(2),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    let msq = attempt
        .questions
        .iter()
        .find(|question| question.q_type == QuestionType::Msq)
        .unwrap();
    save_response(
        &conn,
        &attempt.id,
        &msq.id,
        Some(json!(["C", "B"])),
        "2026-01-01 10:01:00",
    )
    .unwrap();
    let summary = submit_attempt(&conn, &attempt.id, "2026-01-01 10:02:00").unwrap();
    assert_eq!(summary.correct, 1);
    assert_eq!(summary.unattempted, 1);
    assert_eq!(summary.score, 4.0);
    assert_eq!(summary.accuracy, 100.0);
}

#[test]
fn practice_check_is_idempotent_and_write_coverage_once() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let config = crate::practice::PracticeConfig {
        scope: scope(&["phy:mechanics"]),
        allocation: ChapterAllocation::Equal,
        seed: 3,
    };

    let start = start_practice(&conn, &config, "2026-01-01 10:00:00", assets.path()).unwrap();
    assert_eq!(start.question.id, "phy:mechanics:001");
    let serialized = serde_json::to_string(&start.question).unwrap();
    assert!(!serialized.contains("solution"));

    let result = check_practice_answer(
        &conn,
        &start.session_id,
        &start.question.id,
        Some(json!("B")),
        "2026-01-01 10:01:00",
        assets.path(),
    )
    .unwrap();
    assert!(result.correct);
    assert!(result.coverage_recorded);
    assert!(!result.mistake_recorded);
    assert_eq!(result.answer.letters, vec!["B"]);

    let repeated = check_practice_answer(
        &conn,
        &start.session_id,
        &start.question.id,
        Some(json!("A")),
        "2026-01-01 10:02:00",
        assets.path(),
    )
    .unwrap();
    assert!(repeated.correct);
    assert!(!repeated.first_check);
    assert_eq!(coverage_rows(&conn, Mode::Practice).unwrap().len(), 1);
    assert_eq!(
        coverage_rows(&conn, Mode::Practice).unwrap()[0].seen_count,
        1
    );

    let next = next_practice_question(
        &conn,
        &start.session_id,
        "2026-01-01 10:03:00",
        assets.path(),
    )
    .unwrap();
    assert!(next.is_none(), "single-question scope is exhausted");

    let session = practice_session(&conn, &start.session_id).unwrap();
    assert_eq!(session.items.len(), 1);
    assert!(session.items[0].checked);
    assert_eq!(session.items[0].correct, Some(true));
    end_practice_session(&conn, &start.session_id, "2026-01-01 10:04:00").unwrap();
    assert!(
        next_practice_question(
            &conn,
            &start.session_id,
            "2026-01-01 10:05:00",
            assets.path()
        )
        .is_err()
    );
}

#[test]
fn wrong_practice_answer_records_one_mistake() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let config = crate::practice::PracticeConfig {
        scope: scope(&["phy:mechanics"]),
        ..Default::default()
    };
    let start = start_practice(&conn, &config, "2026-01-01 10:00:00", assets.path()).unwrap();
    let result = check_practice_answer(
        &conn,
        &start.session_id,
        &start.question.id,
        Some(json!("A")),
        "2026-01-01 10:01:00",
        assets.path(),
    )
    .unwrap();
    assert!(!result.correct);
    assert!(result.mistake_recorded);
    check_practice_answer(
        &conn,
        &start.session_id,
        &start.question.id,
        None,
        "2026-01-01 10:02:00",
        assets.path(),
    )
    .unwrap();
    let mistakes = list_mistakes(&conn, None).unwrap();
    assert_eq!(mistakes.len(), 1);
    assert_eq!(mistakes[0].wrong_count, 1);
}

#[test]
fn revision_attempt_never_writes_coverage() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let revision = create_revision_attempt(
        &conn,
        &RevisionRequest {
            source: "mistakes".into(),
            question_ids: vec!["phy:mechanics:001".into()],
            marking: MarkingScheme::jee(),
        },
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    save_response(
        &conn,
        &revision.id,
        "phy:mechanics:001",
        Some(json!("B")),
        "2026-01-01 10:01:00",
    )
    .unwrap();
    let summary = submit_attempt(&conn, &revision.id, "2026-01-01 10:02:00").unwrap();
    assert_eq!(summary.mode, Mode::Revision);
    assert!(coverage_rows(&conn, Mode::Revision).unwrap().is_empty());
    assert!(coverage_rows(&conn, Mode::Mini).unwrap().is_empty());
}

#[test]
fn bookmarks_and_revision_sources_are_listed() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    assert!(set_bookmark(&conn, "phy:mechanics:001", true).unwrap());
    let bookmarks = list_bookmarks(&conn, Some("phy")).unwrap();
    assert_eq!(bookmarks.len(), 1);
    assert_eq!(bookmarks[0].question_id, "phy:mechanics:001");
    assert_eq!(
        revision_question_ids(&conn, "bookmarks").unwrap(),
        vec!["phy:mechanics:001"]
    );
    set_bookmark(&conn, "phy:mechanics:001", false).unwrap();
    assert!(list_bookmarks(&conn, None).unwrap().is_empty());
}

#[test]
fn settings_export_import_and_reset_round_trip() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    set_setting(&conn, "font_scale", Some("120")).unwrap();
    assert_eq!(
        settings(&conn).unwrap().settings.get("font_scale"),
        Some(&"120".to_string())
    );
    set_bookmark(&conn, "phy:mechanics:001", true).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("progress.json");
    let export = export_progress(&conn, &path).unwrap();
    assert_eq!(export.format, "jee-booster-progress");
    assert!(path.exists());
    assert_eq!(export.tables["bookmarks"].len(), 1);

    set_bookmark(&conn, "phy:mechanics:001", false).unwrap();
    assert!(list_bookmarks(&conn, None).unwrap().is_empty());
    let imported = import_progress(&conn, &path, true).unwrap();
    assert!(imported.replaced);
    assert_eq!(list_bookmarks(&conn, None).unwrap().len(), 1);

    reset_student_data(&conn).unwrap();
    assert!(list_bookmarks(&conn, None).unwrap().is_empty());
    let questions: i64 = conn
        .query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(questions, 1, "content must survive a student-data reset");
}

#[test]
fn chapter_counts_and_coverage_reset_are_exposed() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_question(
        &conn,
        "phy:mechanics:002",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        2,
    );
    let entries = chapters(&conn, Some("phy")).unwrap();
    let mechanics = entries
        .iter()
        .find(|entry| entry.id == "phy:mechanics")
        .unwrap();
    assert_eq!(mechanics.question_count, 2);
    assert_eq!(mechanics.test_eligible_count, 2);

    crate::coverage::record_selected(
        &conn,
        Mode::Mini,
        0,
        &["phy:mechanics:001".into()],
        "2026-01-01 10:00:00",
    )
    .unwrap();
    let advanced =
        crate::coverage::reset_coverage(&conn, Mode::Mini, &scope(&["phy:mechanics"])).unwrap();
    assert_eq!(advanced, 1);
    assert_eq!(coverage_rows(&conn, Mode::Mini).unwrap()[0].cycle, 2);
}

#[test]
fn exit_without_submitting_releases_questions_without_recording_them() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();
    let first = create_test(
        &conn,
        &mini_request(3),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    let first_ids: Vec<String> = first
        .questions
        .iter()
        .map(|question| question.id.clone())
        .collect();
    save_response(
        &conn,
        &first.id,
        &first.questions[0].id,
        Some(json!("B")),
        "2026-01-01 10:01:00",
    )
    .unwrap();

    assert!(discard_attempt(&conn, &first.id).unwrap());
    assert!(reserved_question_ids(&conn, Mode::Mini).unwrap().is_empty());
    assert!(coverage_rows(&conn, Mode::Mini).unwrap().is_empty());
    assert!(
        crate::mistakes::list_mistakes(&conn, None)
            .unwrap()
            .is_empty()
    );

    let second = create_test(
        &conn,
        &mini_request(3),
        "2026-01-01 10:02:00",
        assets.path(),
    )
    .unwrap();
    let second_ids: Vec<String> = second
        .questions
        .iter()
        .map(|question| question.id.clone())
        .collect();
    assert_eq!(second_ids, first_ids);
}

#[test]
fn mixed_subject_test_keeps_subject_order_and_subject_results() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    conn.execute(
        "INSERT INTO subjects (id, code, name, sort_order)
         VALUES ('math', 'mathematics', 'Mathematics', 1)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO chapters (id, subject_id, name, slug)
         VALUES ('math:algebra', 'math', 'Algebra', 'algebra')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO collections (id, subject_id, exam, title, kind)
         VALUES ('math:m1', 'math', 'JEE Main', 'Maths Practice', 'yearly')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO questions
            (id, subject_id, chapter_id, collection_id, qno, type, stem_md,
             test_eligible, practice_eligible)
         VALUES ('math:algebra:001', 'math', 'math:algebra', 'math:m1', 1, 'mcq',
                 'A maths question', 1, 1)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO question_answers (question_id, kind, text_value)
         VALUES ('math:algebra:001', 'text', 'A')",
        [],
    )
    .unwrap();
    add_options(&conn, "math:algebra:001", &["A"]);

    let assets = temp_assets();
    let request = CreateMultiTestRequest {
        selection: MultiSelectionRequest {
            mode: Mode::Mini,
            subjects: vec![
                SubjectSelection {
                    subject_id: "phy".into(),
                    chapters: vec!["phy:mechanics".into()],
                    weight: 1.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
                SubjectSelection {
                    subject_id: "math".into(),
                    chapters: vec!["math:algebra".into()],
                    weight: 1.0,
                    allocation: ChapterAllocation::Equal,
                    type_mix: None,
                },
            ],
            count: 2,
            eligibility: Some(crate::scope::Eligibility::Test),
            seed: 1,
        },
        config: TestConfig {
            duration_sec: Some(600),
            marking: MarkingScheme::jee(),
        },
    };
    let exam = create_multi_test(&conn, &request, "2026-01-01 10:00:00", assets.path()).unwrap();
    assert_eq!(exam.questions.len(), 2);
    assert_eq!(exam.questions[0].subject_id, "phy");
    assert_eq!(exam.questions[1].subject_id, "math");
    assert!(
        exam.questions
            .iter()
            .all(|question| question.section == "A")
    );

    for question in &exam.questions {
        let response = if question.subject_id == "phy" {
            "B"
        } else {
            "A"
        };
        save_response(
            &conn,
            &exam.id,
            &question.id,
            Some(json!(response)),
            "2026-01-01 10:01:00",
        )
        .unwrap();
    }
    let summary = submit_attempt(&conn, &exam.id, "2026-01-01 10:02:00").unwrap();
    assert_eq!(summary.correct, 2);
    assert_eq!(summary.subjects.len(), 2);
    assert_eq!(summary.subjects[0].subject_id, "phy");
    assert_eq!(summary.subjects[1].subject_id, "math");
    assert_eq!(summary.score, 8.0);
}

#[test]
fn deleting_an_attempt_restores_unseen_questions_and_removes_mistakes() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let exam = create_test(
        &conn,
        &mini_request(1),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    save_response(
        &conn,
        &exam.id,
        "phy:mechanics:001",
        Some(json!("A")),
        "2026-01-01 10:01:00",
    )
    .unwrap();
    submit_attempt(&conn, &exam.id, "2026-01-01 10:02:00").unwrap();
    assert_eq!(coverage_rows(&conn, Mode::Mini).unwrap().len(), 1);
    assert_eq!(list_mistakes(&conn, None).unwrap().len(), 1);

    let result = delete_attempt(&conn, &exam.id).unwrap();
    assert_eq!(result.questions, 1);
    assert_eq!(result.coverage_removed, 1);
    assert_eq!(result.mistakes_removed, 1);
    assert!(coverage_rows(&conn, Mode::Mini).unwrap().is_empty());
    assert!(list_mistakes(&conn, None).unwrap().is_empty());
    assert!(history(&conn, "2026-01-01 10:03:00").unwrap().is_empty());
}

#[test]
fn deleting_a_shared_attempt_keeps_coverage_but_decrements_it() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let first = create_test(
        &conn,
        &mini_request(1),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    save_response(
        &conn,
        &first.id,
        "phy:mechanics:001",
        Some(json!("B")),
        "2026-01-01 10:01:00",
    )
    .unwrap();
    submit_attempt(&conn, &first.id, "2026-01-01 10:02:00").unwrap();
    let second = create_test(
        &conn,
        &mini_request(1),
        "2026-01-01 10:03:00",
        assets.path(),
    )
    .unwrap();
    save_response(
        &conn,
        &second.id,
        "phy:mechanics:001",
        Some(json!("B")),
        "2026-01-01 10:04:00",
    )
    .unwrap();
    submit_attempt(&conn, &second.id, "2026-01-01 10:05:00").unwrap();
    assert_eq!(coverage_rows(&conn, Mode::Mini).unwrap()[0].seen_count, 2);

    let result = delete_attempt(&conn, &first.id).unwrap();
    assert_eq!(result.coverage_removed, 0);
    assert_eq!(result.coverage_decremented, 1);
    let rows = coverage_rows(&conn, Mode::Mini).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].seen_count, 1);

    delete_attempt(&conn, &second.id).unwrap();
    assert!(coverage_rows(&conn, Mode::Mini).unwrap().is_empty());
}

#[test]
fn deleting_an_active_attempt_releases_reservations_without_history() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();
    let exam = create_test(
        &conn,
        &mini_request(2),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    assert!(!reserved_question_ids(&conn, Mode::Mini).unwrap().is_empty());
    delete_attempt(&conn, &exam.id).unwrap();
    assert!(reserved_question_ids(&conn, Mode::Mini).unwrap().is_empty());
    assert!(history(&conn, "2026-01-01 10:01:00").unwrap().is_empty());
}

#[test]
fn begin_mark_visit_and_saved_responses_are_persisted() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();
    let attempt = create_test(
        &conn,
        &mini_request(3),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    assert!(!attempt.begun);
    assert!(!attempt.questions[0].marked);
    assert!(!attempt.questions[0].visited);

    assert!(begin_attempt(&conn, &attempt.id, "2026-01-01 10:01:00").unwrap());
    set_question_mark(&conn, &attempt.id, &attempt.questions[0].id, true).unwrap();
    mark_question_visited(&conn, &attempt.id, &attempt.questions[1].id).unwrap();
    save_response(
        &conn,
        &attempt.id,
        &attempt.questions[0].id,
        Some(json!("B")),
        "2026-01-01 10:02:00",
    )
    .unwrap();

    let resumed =
        get_exam_attempt(&conn, &attempt.id, "2026-01-01 10:03:00", assets.path()).unwrap();
    assert!(resumed.begun);
    assert_eq!(resumed.remaining_sec, Some(480));
    assert!(resumed.questions[0].marked);
    assert!(resumed.questions[0].visited);
    assert!(resumed.questions[1].visited);
    assert_eq!(resumed.questions[0].response, Some(json!("B")));
}

#[test]
fn practice_item_view_can_be_resumed_after_check() {
    let conn = fixture();
    add_question(
        &conn,
        "phy:mechanics:001",
        "phy:mechanics",
        QuestionType::Mcq,
        "phy:col2020",
        1,
    );
    add_options(&conn, "phy:mechanics:001", &["B"]);
    let assets = temp_assets();
    let config = crate::practice::PracticeConfig {
        scope: scope(&["phy:mechanics"]),
        ..Default::default()
    };
    let start = start_practice(&conn, &config, "2026-01-01 10:00:00", assets.path()).unwrap();

    let item = practice_item_question(&conn, &start.session_id, &start.question.id, assets.path())
        .unwrap();
    assert!(!item.checked);
    assert_eq!(item.question.options.len(), 4);

    check_practice_answer(
        &conn,
        &start.session_id,
        &start.question.id,
        Some(json!("B")),
        "2026-01-01 10:01:00",
        assets.path(),
    )
    .unwrap();
    let checked =
        practice_item_question(&conn, &start.session_id, &start.question.id, assets.path())
            .unwrap();
    assert!(checked.checked);
    assert_eq!(checked.correct, Some(true));
    assert_eq!(checked.question.response, Some(json!("B")));
}

#[test]
fn attempt_expiry_is_reported_from_wall_clock() {
    let conn = fixture();
    seed_three_questions(&conn);
    let assets = temp_assets();
    let attempt = create_test(
        &conn,
        &mini_request(1),
        "2026-01-01 10:00:00",
        assets.path(),
    )
    .unwrap();
    let expired =
        get_exam_attempt(&conn, &attempt.id, "2026-01-01 10:11:00", assets.path()).unwrap();
    assert_eq!(expired.remaining_sec, Some(0));
    assert!(expired.expired);
}
