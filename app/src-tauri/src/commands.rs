use std::path::PathBuf;

use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use tauri::State;

use jee_booster_core::attempts::{
    AttemptDeleteResult, AttemptReview, AttemptSummary, CreateMultiTestRequest, CreateTestRequest,
    ExamAttempt, RevisionRequest, SaveResponseResult,
};
use jee_booster_core::browse::{
    BrowseFilter, BrowsePage, QuestionDetail, ReportEntry,
    browse_questions as core_browse_questions, question_detail as core_question_detail,
    report_question as core_report_question, reported_question_ids, reports,
    unreport_question as core_unreport_question,
};
use jee_booster_core::chapters::{ChapterEntry, chapters, rank_chapters};
use jee_booster_core::collections::{CollectionEntry, collections as core_collections};
use jee_booster_core::coverage::{
    CoverageProgress, progress, reset_coverage as core_reset_coverage,
};
use jee_booster_core::custom_import::{
    CustomImportPreview, CustomImportResult,
    import_custom_questions as core_import_custom_questions,
    preview_custom_import as core_preview_custom_import,
};
use jee_booster_core::import::{self, ImportPreview, ImportResult};
use jee_booster_core::mistakes::{BookmarkEntry, MistakeEntry};
use jee_booster_core::mode::Mode;
use jee_booster_core::multi_selection::{
    MultiSelectionPlan, MultiSelectionRequest, select_multi as core_select_multi,
};
use jee_booster_core::practice::{
    PracticeCheckResult, PracticeConfig, PracticeItemQuestion, PracticeQuestion,
    PracticeSessionView,
};
use jee_booster_core::scope::{Eligibility, Scope};
use jee_booster_core::selection::{SelectionPlan, SelectionRequest};
use jee_booster_core::settings::{ImportProgressResult, ProgressExport, SettingsSnapshot};
use jee_booster_core::subjects::{SubjectOverview, subjects_overview};
use jee_booster_core::weak::{WeakChapter, weak_chapters};
use jee_booster_core::{
    CoreError, Meta, attempt_summary as core_attempt_summary, begin_attempt as core_begin_attempt,
    check_practice_answer as core_check_practice_answer,
    create_multi_test as core_create_multi_test,
    create_revision_attempt as core_create_revision_attempt, create_test as core_create_test, db,
    delete_attempt as core_delete_attempt, discard_attempt as core_discard_attempt,
    end_practice_session as core_end_practice_session, export_progress as core_export_progress,
    get_exam_attempt as core_get_exam_attempt, history, import_progress as core_import_progress,
    list_bookmarks as core_list_bookmarks, list_mistakes as core_list_mistakes,
    mark_question_visited as core_mark_question_visited,
    next_practice_question as core_next_practice_question, practice_item_question,
    practice_session, preview_import, reset_student_data as core_reset_student_data,
    review_attempt as core_review_attempt, revision_question_ids,
    save_response as core_save_response, set_bookmark as core_set_bookmark,
    set_question_mark as core_set_question_mark, set_setting, settings,
    start_practice as core_start_practice, submit_attempt as core_submit_attempt,
};

use crate::state::{AppPaths, AppState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

impl From<CoreError> for ApiError {
    fn from(error: CoreError) -> Self {
        let code = match &error {
            CoreError::Sqlite(_) => "database",
            CoreError::Io(_) => "io",
            CoreError::Json(_) => "json",
            CoreError::Zip(_) => "zip",
            CoreError::Migration(_) => "migration",
            CoreError::InvalidData(_) => "invalid_data",
        };
        Self::new(code, error.to_string())
    }
}

impl From<std::io::Error> for ApiError {
    fn from(error: std::io::Error) -> Self {
        Self::new("io", error.to_string())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        Self::new("json", error.to_string())
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(error: rusqlite::Error) -> Self {
        Self::new("database", error.to_string())
    }
}

fn open(state: &AppState) -> Result<Connection, ApiError> {
    Ok(db::open(&state.db_path)?)
}

fn now(conn: &Connection) -> Result<String, ApiError> {
    Ok(conn.query_row("SELECT datetime('now')", [], |row| row.get(0))?)
}

#[tauri::command]
pub fn get_meta(state: State<'_, AppState>) -> Result<Meta, ApiError> {
    let conn = open(&state)?;
    Ok(db::metadata(&conn)?)
}

#[tauri::command]
pub fn get_app_paths(state: State<'_, AppState>) -> AppPaths {
    AppPaths {
        data_dir: state.data_dir.to_string_lossy().into_owned(),
    }
}

#[tauri::command]
pub fn preview_content_pack(
    path: String,
    state: State<'_, AppState>,
) -> Result<ImportPreview, ApiError> {
    let conn = open(&state)?;
    Ok(preview_import(&conn, &PathBuf::from(path))?)
}

#[tauri::command]
pub fn import_content_pack(
    path: String,
    state: State<'_, AppState>,
) -> Result<ImportResult, ApiError> {
    let conn = open(&state)?;
    Ok(import::import_pack(
        &conn,
        &PathBuf::from(path),
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn list_rank_chapters(state: State<'_, AppState>) -> Result<Vec<ChapterEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(rank_chapters(&conn)?)
}

#[tauri::command]
pub fn list_collections(
    subject_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<CollectionEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(core_collections(&conn, subject_id.as_deref())?)
}

#[tauri::command]
pub fn browse_questions(
    filter: BrowseFilter,
    state: State<'_, AppState>,
) -> Result<BrowsePage, ApiError> {
    let conn = open(&state)?;
    let mut page = core_browse_questions(&conn, &filter)?;
    for item in &mut page.items {
        if let Some(path) = item.source_image.as_deref()
            && let Ok(resolved) = import::resolve_asset_path(&state.assets_dir, path)
        {
            item.source_image = Some(resolved.to_string_lossy().into_owned());
        }
    }
    Ok(page)
}

#[tauri::command]
pub fn get_question_detail(
    question_id: String,
    state: State<'_, AppState>,
) -> Result<QuestionDetail, ApiError> {
    let conn = open(&state)?;
    Ok(core_question_detail(
        &conn,
        &question_id,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn report_question(
    question_id: String,
    reason: String,
    state: State<'_, AppState>,
) -> Result<(), ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_report_question(&conn, &question_id, &reason, &now)?)
}

#[tauri::command]
pub fn unreport_question(
    question_id: String,
    state: State<'_, AppState>,
) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    Ok(core_unreport_question(&conn, &question_id)?)
}

#[tauri::command]
pub fn list_reported_questions(state: State<'_, AppState>) -> Result<Vec<String>, ApiError> {
    let conn = open(&state)?;
    Ok(reported_question_ids(&conn)?)
}

#[tauri::command]
pub fn list_question_reports(state: State<'_, AppState>) -> Result<Vec<ReportEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(reports(&conn)?)
}

#[tauri::command]
pub fn list_subjects(state: State<'_, AppState>) -> Result<Vec<SubjectOverview>, ApiError> {
    let conn = open(&state)?;
    Ok(subjects_overview(&conn)?)
}

#[tauri::command]
pub fn list_chapters(
    subject_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ChapterEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(chapters(&conn, subject_id.as_deref())?)
}

#[tauri::command]
pub fn preview_test(
    request: SelectionRequest,
    state: State<'_, AppState>,
) -> Result<SelectionPlan, ApiError> {
    let conn = open(&state)?;
    Ok(jee_booster_core::select(&conn, &request)?)
}

#[tauri::command]
pub fn get_coverage_progress(
    mode: Mode,
    scope: Scope,
    eligibility: Option<Eligibility>,
    state: State<'_, AppState>,
) -> Result<CoverageProgress, ApiError> {
    let conn = open(&state)?;
    let eligibility = eligibility.unwrap_or(if mode == Mode::Practice {
        Eligibility::Practice
    } else {
        Eligibility::Test
    });
    Ok(progress(&conn, mode, &scope, eligibility)?)
}

#[tauri::command]
pub fn preview_multi_test(
    request: MultiSelectionRequest,
    state: State<'_, AppState>,
) -> Result<MultiSelectionPlan, ApiError> {
    let conn = open(&state)?;
    Ok(core_select_multi(&conn, &request)?)
}

#[tauri::command]
pub fn create_multi_test(
    request: CreateMultiTestRequest,
    state: State<'_, AppState>,
) -> Result<ExamAttempt, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_create_multi_test(
        &conn,
        &request,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn create_test(
    request: CreateTestRequest,
    state: State<'_, AppState>,
) -> Result<ExamAttempt, ApiError> {
    create_test_at(&state, &request)
}

fn create_test_at(state: &AppState, request: &CreateTestRequest) -> Result<ExamAttempt, ApiError> {
    let conn = open(state)?;
    let now = now(&conn)?;
    Ok(core_create_test(&conn, request, &now, &state.assets_dir)?)
}

#[tauri::command]
pub fn create_revision_attempt(
    request: RevisionRequest,
    state: State<'_, AppState>,
) -> Result<ExamAttempt, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_create_revision_attempt(
        &conn,
        &request,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn begin_attempt(attempt_id: String, state: State<'_, AppState>) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_begin_attempt(&conn, &attempt_id, &now)?)
}

#[tauri::command]
pub fn set_question_mark(
    attempt_id: String,
    question_id: String,
    marked: bool,
    state: State<'_, AppState>,
) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    Ok(core_set_question_mark(
        &conn,
        &attempt_id,
        &question_id,
        marked,
    )?)
}

#[tauri::command]
pub fn mark_question_visited(
    attempt_id: String,
    question_id: String,
    state: State<'_, AppState>,
) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    Ok(core_mark_question_visited(
        &conn,
        &attempt_id,
        &question_id,
    )?)
}

#[tauri::command]
pub fn get_exam_attempt(
    attempt_id: String,
    state: State<'_, AppState>,
) -> Result<ExamAttempt, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_get_exam_attempt(
        &conn,
        &attempt_id,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn save_response(
    attempt_id: String,
    question_id: String,
    response: Option<Value>,
    state: State<'_, AppState>,
) -> Result<SaveResponseResult, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_save_response(
        &conn,
        &attempt_id,
        &question_id,
        response,
        &now,
    )?)
}

#[tauri::command]
pub fn submit_attempt(
    attempt_id: String,
    state: State<'_, AppState>,
) -> Result<AttemptSummary, ApiError> {
    submit_attempt_at(&state, &attempt_id)
}

fn submit_attempt_at(state: &AppState, attempt_id: &str) -> Result<AttemptSummary, ApiError> {
    let conn = open(state)?;
    let now = now(&conn)?;
    Ok(core_submit_attempt(&conn, attempt_id, &now)?)
}

#[tauri::command]
pub fn get_attempt_results(
    attempt_id: String,
    state: State<'_, AppState>,
) -> Result<AttemptSummary, ApiError> {
    let conn = open(&state)?;
    let status: String = conn
        .query_row(
            "SELECT status FROM attempts WHERE id = ?1",
            [&attempt_id],
            |row| row.get(0),
        )
        .map_err(CoreError::from)?;
    if status != "submitted" {
        return Err(ApiError::new(
            "not_submitted",
            "results are only available after submission",
        ));
    }
    let now = now(&conn)?;
    Ok(core_attempt_summary(&conn, &attempt_id, &now)?)
}

#[tauri::command]
pub fn review_attempt(
    attempt_id: String,
    state: State<'_, AppState>,
) -> Result<AttemptReview, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_review_attempt(
        &conn,
        &attempt_id,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn delete_attempt(
    attempt_id: String,
    state: State<'_, AppState>,
) -> Result<AttemptDeleteResult, ApiError> {
    let conn = open(&state)?;
    Ok(core_delete_attempt(&conn, &attempt_id)?)
}

#[tauri::command]
pub fn discard_attempt(attempt_id: String, state: State<'_, AppState>) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    Ok(core_discard_attempt(&conn, &attempt_id)?)
}

#[tauri::command]
pub fn list_history(state: State<'_, AppState>) -> Result<Vec<AttemptSummary>, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(history(&conn, &now)?)
}

#[tauri::command]
pub fn start_practice(
    config: PracticeConfig,
    state: State<'_, AppState>,
) -> Result<PracticeQuestion, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_start_practice(
        &conn,
        &config,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn next_practice_question(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<Option<PracticeQuestion>, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_next_practice_question(
        &conn,
        &session_id,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn get_practice_item(
    session_id: String,
    question_id: String,
    state: State<'_, AppState>,
) -> Result<PracticeItemQuestion, ApiError> {
    let conn = open(&state)?;
    Ok(practice_item_question(
        &conn,
        &session_id,
        &question_id,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn check_practice_answer(
    session_id: String,
    question_id: String,
    response: Option<Value>,
    state: State<'_, AppState>,
) -> Result<PracticeCheckResult, ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_check_practice_answer(
        &conn,
        &session_id,
        &question_id,
        response,
        &now,
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn get_practice_session(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<PracticeSessionView, ApiError> {
    let conn = open(&state)?;
    Ok(practice_session(&conn, &session_id)?)
}

#[tauri::command]
pub fn end_practice_session(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<(), ApiError> {
    let conn = open(&state)?;
    let now = now(&conn)?;
    Ok(core_end_practice_session(&conn, &session_id, &now)?)
}

#[tauri::command]
pub fn list_mistakes(
    subject_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<MistakeEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(core_list_mistakes(&conn, subject_id.as_deref())?)
}

#[tauri::command]
pub fn list_bookmarks(
    subject_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<BookmarkEntry>, ApiError> {
    let conn = open(&state)?;
    Ok(core_list_bookmarks(&conn, subject_id.as_deref())?)
}

#[tauri::command]
pub fn set_bookmark(
    question_id: String,
    bookmarked: bool,
    state: State<'_, AppState>,
) -> Result<bool, ApiError> {
    let conn = open(&state)?;
    Ok(core_set_bookmark(&conn, &question_id, bookmarked)?)
}

#[tauri::command]
pub fn list_revision_questions(
    source: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, ApiError> {
    let conn = open(&state)?;
    Ok(revision_question_ids(&conn, &source)?)
}

#[tauri::command]
pub fn list_weak_chapters(
    subject_id: Option<String>,
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<WeakChapter>, ApiError> {
    let conn = open(&state)?;
    Ok(weak_chapters(
        &conn,
        subject_id.as_deref(),
        limit.unwrap_or(8),
    )?)
}

#[tauri::command]
pub fn reset_coverage(
    mode: Mode,
    scope: Scope,
    state: State<'_, AppState>,
) -> Result<usize, ApiError> {
    let conn = open(&state)?;
    Ok(core_reset_coverage(&conn, mode, &scope)?)
}

#[tauri::command]
pub fn preview_custom_import(
    path: String,
    state: State<'_, AppState>,
) -> Result<CustomImportPreview, ApiError> {
    let conn = open(&state)?;
    Ok(core_preview_custom_import(&conn, &PathBuf::from(path))?)
}

#[tauri::command]
pub fn import_custom_questions(
    path: String,
    state: State<'_, AppState>,
) -> Result<CustomImportResult, ApiError> {
    let conn = open(&state)?;
    Ok(core_import_custom_questions(
        &conn,
        &PathBuf::from(path),
        &state.assets_dir,
    )?)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<SettingsSnapshot, ApiError> {
    let conn = open(&state)?;
    Ok(settings(&conn)?)
}

#[tauri::command]
pub fn update_setting(
    key: String,
    value: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), ApiError> {
    let conn = open(&state)?;
    Ok(set_setting(&conn, &key, value.as_deref())?)
}

#[tauri::command]
pub fn export_progress(
    path: String,
    state: State<'_, AppState>,
) -> Result<ProgressExport, ApiError> {
    let conn = open(&state)?;
    Ok(core_export_progress(&conn, &PathBuf::from(path))?)
}

#[tauri::command]
pub fn import_progress(
    path: String,
    replace: bool,
    state: State<'_, AppState>,
) -> Result<ImportProgressResult, ApiError> {
    let conn = open(&state)?;
    Ok(core_import_progress(&conn, &PathBuf::from(path), replace)?)
}

#[tauri::command]
pub fn report_frontend_error(
    message: String,
    stack: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), ApiError> {
    use std::io::Write;
    let path = state.data_dir.join("frontend-errors.log");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| ApiError::new("clock", error.to_string()))?
        .as_millis();
    writeln!(file, "[{now}] {message}")?;
    if let Some(stack) = stack {
        writeln!(file, "{stack}")?;
    }
    Ok(())
}

fn validate_external_url(url: &str) -> Result<&str, ApiError> {
    let url = url.trim();
    let allowed = url.starts_with("https://") || url.starts_with("http://");
    if !allowed || url.len() > 2048 || url.chars().any(|ch| ch.is_control()) {
        return Err(ApiError::new(
            "invalid_url",
            "Only http and https links can be opened.",
        ));
    }
    Ok(url)
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), ApiError> {
    let url = validate_external_url(&url)?;
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("rundll32.exe");
        command.args(["url.dll,FileProtocolHandler", url]);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    command.spawn().map_err(ApiError::from)?;
    Ok(())
}

#[tauri::command]
pub fn reset_student_data(confirm: bool, state: State<'_, AppState>) -> Result<(), ApiError> {
    if !confirm {
        return Err(ApiError::new(
            "confirmation_required",
            "student data reset requires confirmation",
        ));
    }
    let conn = open(&state)?;
    Ok(core_reset_student_data(&conn)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jee_booster_core::attempts::{MarkingScheme, TestConfig};
    use jee_booster_core::scope::{Eligibility, Scope};
    use jee_booster_core::selection::{ChapterAllocation, SelectionRequest};
    use serde_json::json;

    fn test_state() -> (tempfile::TempDir, AppState) {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("jee-booster.sqlite");
        let conn = db::open(&db_path).unwrap();
        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO chapters (id, subject_id, name, slug)
             VALUES ('phy:mechanics', 'phy', 'Mechanics', 'mechanics')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO collections (id, subject_id, exam, year, title, kind)
             VALUES ('phy:col2020', 'phy', 'JEE Main', 2020, 'JEE Main 2020', 'yearly')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO questions
                (id, subject_id, chapter_id, collection_id, qno, type, stem_md,
                 test_eligible, practice_eligible)
             VALUES ('phy:mechanics:001', 'phy', 'phy:mechanics', 'phy:col2020', 1, 'mcq',
                     'A question', 1, 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO question_answers (question_id, kind, text_value)
             VALUES ('phy:mechanics:001', 'text', 'B')",
            [],
        )
        .unwrap();
        for (index, (label, correct)) in [("A", 0), ("B", 1), ("C", 0), ("D", 0)]
            .into_iter()
            .enumerate()
        {
            conn.execute(
                "INSERT INTO question_options
                    (question_id, label, text_md, is_correct, sort_order)
                 VALUES ('phy:mechanics:001', ?1, ?2, ?3, ?4)",
                rusqlite::params![label, format!("Option {label}"), correct, index as i64],
            )
            .unwrap();
        }
        let assets_dir = dir.path().join("assets");
        std::fs::create_dir_all(&assets_dir).unwrap();
        let state = AppState {
            db_path,
            data_dir: dir.path().to_path_buf(),
            assets_dir,
        };
        (dir, state)
    }

    #[test]
    fn command_flow_creates_submits_and_reviews_an_attempt() {
        let (_dir, state) = test_state();
        let request = CreateTestRequest {
            selection: SelectionRequest {
                mode: Mode::Mini,
                scope: Scope {
                    subject_id: Some("phy".into()),
                    chapters: vec!["phy:mechanics".into()],
                    ..Default::default()
                },
                eligibility: Eligibility::Test,
                count: 1,
                allocation: ChapterAllocation::Equal,
                type_mix: None,
                seed: 1,
            },
            config: TestConfig {
                duration_sec: Some(600),
                marking: MarkingScheme::jee(),
            },
        };

        let exam = create_test_at(&state, &request).unwrap();
        assert_eq!(exam.questions.len(), 1);
        let serialized = serde_json::to_string(&exam).unwrap();
        assert!(!serialized.contains("solution"));
        assert!(!serialized.contains("isCorrect"));

        let conn = open(&state).unwrap();
        let current = now(&conn).unwrap();
        assert!(
            core_review_attempt(&conn, &exam.id, &current, &state.assets_dir).is_err(),
            "active attempt review must not expose answers"
        );
        core_save_response(
            &conn,
            &exam.id,
            "phy:mechanics:001",
            Some(json!("B")),
            &current,
        )
        .unwrap();
        drop(conn);

        let summary = submit_attempt_at(&state, &exam.id).unwrap();
        assert_eq!(summary.score, 4.0);
        assert_eq!(summary.correct, 1);

        let conn = open(&state).unwrap();
        let current = now(&conn).unwrap();
        let review = core_review_attempt(&conn, &exam.id, &current, &state.assets_dir).unwrap();
        assert_eq!(review.questions[0].answer.letters, vec!["B"]);
        assert_eq!(review.questions[0].correct, Some(true));
    }

    #[test]
    fn external_url_validation_rejects_non_http_links() {
        assert!(validate_external_url("https://youtu.be/abc").is_ok());
        assert!(validate_external_url("http://example.com").is_ok());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("file:///tmp/test").is_err());
        assert!(validate_external_url("https://example.com/\nbad").is_err());
    }

    #[test]
    fn api_errors_are_typed_and_serializable() {
        let error = ApiError::from(CoreError::InvalidData("bad request".into()));
        assert_eq!(error.code, "invalid_data");
        let payload = serde_json::to_value(&error).unwrap();
        assert_eq!(payload["code"], "invalid_data");
        assert_eq!(payload["message"], "invalid data: bad request");
    }

    fn invoke(
        webview: &tauri::WebviewWindow<tauri::test::MockRuntime>,
        cmd: &str,
        body: Value,
    ) -> Result<Value, Value> {
        let response = tauri::test::get_ipc_response(
            webview,
            tauri::webview::InvokeRequest {
                cmd: cmd.to_string(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "tauri://localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: tauri::test::INVOKE_KEY.to_string(),
            },
        )?;
        Ok(response.deserialize::<Value>().unwrap())
    }

    #[test]
    fn ipc_flow_dispatches_real_commands_without_exposing_answers() {
        let (_dir, state) = test_state();
        let app = tauri::test::mock_builder()
            .manage(state)
            .invoke_handler(tauri::generate_handler![
                create_test,
                save_response,
                submit_attempt,
                review_attempt,
                list_chapters,
                get_attempt_results
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();

        let response = invoke(&webview, "list_chapters", json!({"subjectId": "phy"})).unwrap();
        assert_eq!(response.as_array().unwrap().len(), 1);
        assert_eq!(response[0]["name"], "Mechanics");

        let exam = invoke(
            &webview,
            "create_test",
            json!({
                "request": {
                    "selection": {
                        "mode": "mini",
                        "scope": {
                            "subjectId": "phy",
                            "chapters": ["phy:mechanics"],
                            "collections": [],
                            "years": [],
                            "types": [],
                            "includeRemoved": false,
                            "excludeQuestionIds": []
                        },
                        "eligibility": "test",
                        "count": 1,
                        "allocation": "equal",
                        "typeMix": null,
                        "seed": 1
                    },
                    "config": {
                        "durationSec": 600,
                        "marking": {
                            "mcqCorrect": 4,
                            "mcqIncorrect": -1,
                            "numericalCorrect": 4,
                            "numericalIncorrect": 0,
                            "msqCorrect": 4,
                            "msqIncorrect": 0
                        }
                    }
                }
            }),
        )
        .unwrap();
        let attempt_id = exam["id"].as_str().unwrap().to_string();
        assert_eq!(exam["questions"].as_array().unwrap().len(), 1);
        assert!(exam["questions"][0].get("solutionMd").is_none());
        assert!(exam["questions"][0].get("isCorrect").is_none());

        let error = invoke(
            &webview,
            "get_attempt_results",
            json!({"attemptId": attempt_id}),
        )
        .unwrap_err();
        assert_eq!(error["code"], "not_submitted");

        let response = invoke(
            &webview,
            "save_response",
            json!({
                "attemptId": attempt_id,
                "questionId": "phy:mechanics:001",
                "response": "B"
            }),
        )
        .unwrap();
        assert_eq!(response["answered"], true);

        let summary = invoke(&webview, "submit_attempt", json!({"attemptId": attempt_id})).unwrap();
        assert_eq!(summary["correct"], 1);

        let review = invoke(&webview, "review_attempt", json!({"attemptId": attempt_id})).unwrap();
        assert_eq!(review["questions"][0]["answer"]["letters"][0], "B");
    }
}
