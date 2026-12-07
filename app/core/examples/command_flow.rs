//! P6 end-to-end command flow against the real seed pack.
//!
//! Run from `app/`:
//!   cargo run -p jee-booster-core --example command_flow

use std::path::PathBuf;

use jee_booster_core::{
    BrowseFilter, ChapterAllocation, CreateTestRequest, Eligibility, MarkingScheme, Mode,
    PracticeConfig, Result, Scope, SelectionRequest, TestConfig, TypeMix, browse_questions,
    check_practice_answer, create_test, db, export_progress, history as list_history, import,
    list_bookmarks, list_mistakes, report_question, review_attempt, save_response, set_bookmark,
    start_practice, submit_attempt,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("command flow failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let pack = std::env::var("JEE_BOOSTER_SEED_PACK")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/seed.jeepack")
        });
    if !pack.exists() {
        return Err(jee_booster_core::CoreError::InvalidData(
            "seed pack not found; set JEE_BOOSTER_SEED_PACK".into(),
        ));
    }
    let assets = tempfile::tempdir()?;
    let conn = db::open_in_memory()?;
    import::import_pack(&conn, &pack, assets.path())?;

    let scope = Scope {
        subject_id: Some("phy".to_string()),
        ..Default::default()
    };
    let request = CreateTestRequest {
        selection: SelectionRequest {
            mode: Mode::Mini,
            scope: scope.clone(),
            eligibility: Eligibility::Test,
            count: 5,
            allocation: ChapterAllocation::Weighted(jee_booster_core::jee_physics_weights()),
            type_mix: Some(TypeMix::new(0.8, 0.2, 0.0)),
            seed: 2026,
        },
        config: TestConfig {
            duration_sec: Some(600),
            marking: MarkingScheme::jee(),
        },
    };

    let exam = create_test(&conn, &request, "2026-01-01 10:00:00", assets.path())?;
    println!(
        "created {} attempt {} with {} questions (remaining {}s)",
        exam.mode,
        exam.id,
        exam.questions.len(),
        exam.remaining_sec.unwrap_or(0)
    );
    let exam_json = serde_json::to_string(&exam)?;
    if exam_json.contains("solution") || exam_json.contains("isCorrect") {
        return Err(jee_booster_core::CoreError::InvalidData(
            "exam view leaked answers".into(),
        ));
    }

    for question in &exam.questions {
        let response = match question.q_type {
            jee_booster_core::QuestionType::Numerical => serde_json::json!("1"),
            jee_booster_core::QuestionType::Msq => serde_json::json!(["B"]),
            jee_booster_core::QuestionType::Mcq => serde_json::json!("B"),
        };
        save_response(
            &conn,
            &exam.id,
            &question.id,
            Some(response),
            "2026-01-01 10:01:00",
        )?;
    }

    let summary = submit_attempt(&conn, &exam.id, "2026-01-01 10:05:00")?;
    println!(
        "submitted: score {:.1}/{:.1}, correct {}, incorrect {}, unattempted {}, accuracy {:.1}%",
        summary.score,
        summary.max_score,
        summary.correct,
        summary.incorrect,
        summary.unattempted,
        summary.accuracy
    );

    let review = review_attempt(&conn, &exam.id, "2026-01-01 10:06:00", assets.path())?;
    println!(
        "review: {} questions, first answer {:?}",
        review.questions.len(),
        review.questions[0].answer.letters
    );
    println!(
        "history: {} attempt(s)",
        list_history(&conn, "2026-01-01 10:07:00")?.len()
    );

    let practice = start_practice(
        &conn,
        &PracticeConfig {
            scope: scope.clone(),
            allocation: ChapterAllocation::Equal,
            seed: 7,
        },
        "2026-01-01 11:00:00",
        assets.path(),
    )?;
    let checked = check_practice_answer(
        &conn,
        &practice.session_id,
        &practice.question.id,
        Some(serde_json::json!("B")),
        "2026-01-01 11:01:00",
        assets.path(),
    )?;
    println!(
        "practice: {} correct={} coverage_recorded={} answer={:?}",
        checked.question.id, checked.correct, checked.coverage_recorded, checked.answer.letters
    );

    let first = exam.questions[0].id.clone();
    set_bookmark(&conn, &first, true)?;
    println!(
        "bookmarks: {}, mistakes: {}",
        list_bookmarks(&conn, Some("phy"))?.len(),
        list_mistakes(&conn, Some("phy"))?.len()
    );

    let browse = browse_questions(
        &conn,
        &BrowseFilter {
            search: Some("capacitor".into()),
            subject_id: Some("phy".into()),
            limit: 3,
            ..Default::default()
        },
    )?;
    println!(
        "browser: {} matches; first {:?}",
        browse.total,
        browse.items.first().map(|q| &q.id)
    );
    if let Some(first) = browse.items.first() {
        report_question(&conn, &first.id, "Example report", "2026-01-01 12:00:00")?;
    }

    let export_path = assets.path().join("progress.json");
    let exported = export_progress(&conn, &export_path)?;
    println!(
        "exported progress: {} tables, {} attempts",
        exported.tables.len(),
        exported.tables.get("attempts").map_or(0, Vec::len)
    );

    println!("command flow ok");
    Ok(())
}
