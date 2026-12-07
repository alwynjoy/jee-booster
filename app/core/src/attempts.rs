use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::coverage::{record_selected, release_attempt, reserve_questions};
use crate::error::{CoreError, Result};
use crate::import::resolve_asset_path;
use crate::mode::{Mode, QuestionType};
use crate::multi_selection::{MultiSelectionRequest, select_multi};
use crate::selection::{SelectionRequest, select};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkingScheme {
    pub mcq_correct: f64,
    pub mcq_incorrect: f64,
    pub numerical_correct: f64,
    pub numerical_incorrect: f64,
    pub msq_correct: f64,
    pub msq_incorrect: f64,
}

impl Default for MarkingScheme {
    fn default() -> Self {
        Self::jee()
    }
}

impl MarkingScheme {
    pub fn jee() -> Self {
        Self {
            mcq_correct: 4.0,
            mcq_incorrect: -1.0,
            numerical_correct: 4.0,
            numerical_incorrect: 0.0,
            msq_correct: 4.0,
            msq_incorrect: 0.0,
        }
    }

    pub fn practice() -> Self {
        Self {
            mcq_correct: 4.0,
            mcq_incorrect: 0.0,
            numerical_correct: 4.0,
            numerical_incorrect: 0.0,
            msq_correct: 4.0,
            msq_incorrect: 0.0,
        }
    }

    pub fn marks(self, q_type: QuestionType, correct: bool) -> f64 {
        match (q_type, correct) {
            (QuestionType::Mcq, true) => self.mcq_correct,
            (QuestionType::Mcq, false) => self.mcq_incorrect,
            (QuestionType::Numerical, true) => self.numerical_correct,
            (QuestionType::Numerical, false) => self.numerical_incorrect,
            (QuestionType::Msq, true) => self.msq_correct,
            (QuestionType::Msq, false) => self.msq_incorrect,
        }
    }

    pub fn maximum(self, q_type: QuestionType) -> f64 {
        match q_type {
            QuestionType::Mcq => self.mcq_correct,
            QuestionType::Numerical => self.numerical_correct,
            QuestionType::Msq => self.msq_correct,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TestConfig {
    pub duration_sec: Option<i64>,
    pub marking: MarkingScheme,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTestRequest {
    pub selection: SelectionRequest,
    #[serde(default)]
    pub config: TestConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionRequest {
    pub source: String,
    pub question_ids: Vec<String>,
    #[serde(default)]
    pub marking: MarkingScheme,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptDeleteResult {
    pub attempt_id: String,
    pub mode: Mode,
    pub questions: usize,
    pub coverage_removed: usize,
    pub coverage_decremented: usize,
    pub mistakes_removed: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMultiTestRequest {
    pub selection: MultiSelectionRequest,
    #[serde(default)]
    pub config: TestConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamOption {
    pub label: String,
    pub text_md: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamQuestion {
    pub id: String,
    pub position: i64,
    pub section: String,
    pub q_type: QuestionType,
    pub stem_md: String,
    pub options: Vec<ExamOption>,
    pub figures: Vec<String>,
    pub source_image: Option<String>,
    pub subject_id: String,
    pub subject_name: String,
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub source_title: Option<String>,
    pub year: Option<i64>,
    pub qno: Option<i64>,
    pub ocr_status: String,
    pub response: Option<Value>,
    pub marked: bool,
    pub visited: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamAttempt {
    pub id: String,
    pub mode: Mode,
    pub started_at: String,
    pub duration_sec: Option<i64>,
    pub remaining_sec: Option<i64>,
    pub expired: bool,
    pub begun: bool,
    pub questions: Vec<ExamQuestion>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResponseResult {
    pub saved_at: String,
    pub answered: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectResult {
    pub subject_id: String,
    pub subject_name: String,
    pub total: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub unattempted: usize,
    pub score: f64,
    pub max_score: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterResult {
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub total: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub unattempted: usize,
    pub score: f64,
    pub max_score: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptSummary {
    pub id: String,
    pub mode: Mode,
    pub status: String,
    pub started_at: String,
    pub submitted_at: Option<String>,
    pub duration_sec: Option<i64>,
    pub used_sec: i64,
    pub score: f64,
    pub max_score: f64,
    pub total: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub unattempted: usize,
    pub accuracy: f64,
    pub subjects: Vec<SubjectResult>,
    pub chapters: Vec<ChapterResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerView {
    pub kind: String,
    pub letters: Vec<String>,
    pub exact: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub tolerance: Option<f64>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewQuestion {
    pub question: ExamQuestion,
    pub correct: Option<bool>,
    pub marks: f64,
    pub answer: AnswerView,
    pub solution_md: String,
    pub solution_url: Option<String>,
    pub bookmarked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptReview {
    pub summary: AttemptSummary,
    pub questions: Vec<ReviewQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum StoredAttemptConfig {
    Test {
        selection: Box<SelectionRequest>,
        config: Box<TestConfig>,
        min_cycle: i64,
    },
    MultiTest {
        selection: Box<MultiSelectionRequest>,
        config: Box<TestConfig>,
        min_cycles: std::collections::BTreeMap<String, i64>,
    },
    Revision {
        source: String,
        marking: MarkingScheme,
    },
}

impl StoredAttemptConfig {
    fn marking(&self) -> MarkingScheme {
        match self {
            StoredAttemptConfig::Test { config, .. } => config.marking,
            StoredAttemptConfig::MultiTest { config, .. } => config.marking,
            StoredAttemptConfig::Revision { marking, .. } => *marking,
        }
    }

    fn duration_sec(&self) -> Option<i64> {
        match self {
            StoredAttemptConfig::Test { config, .. } => config.duration_sec,
            StoredAttemptConfig::MultiTest { config, .. } => config.duration_sec,
            StoredAttemptConfig::Revision { .. } => None,
        }
    }

    fn min_cycle(&self) -> i64 {
        match self {
            StoredAttemptConfig::Test { min_cycle, .. } => *min_cycle,
            StoredAttemptConfig::MultiTest { min_cycles, .. } => {
                min_cycles.values().copied().min().unwrap_or(0)
            }
            StoredAttemptConfig::Revision { .. } => 0,
        }
    }
}

pub(crate) fn timestamp(conn: &Connection) -> Result<String> {
    Ok(conn.query_row("SELECT datetime('now')", [], |row| row.get(0))?)
}

pub(crate) fn new_id(conn: &Connection) -> Result<String> {
    Ok(conn.query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))?)
}

fn section_for(q_type: QuestionType) -> &'static str {
    match q_type {
        QuestionType::Numerical => "B",
        QuestionType::Mcq | QuestionType::Msq => "A",
    }
}

fn section_order(q_type: QuestionType) -> u8 {
    match q_type {
        QuestionType::Numerical => 1,
        QuestionType::Mcq | QuestionType::Msq => 0,
    }
}

pub(crate) fn loaded_question(
    conn: &Connection,
    question_id: &str,
    position: i64,
    response: Option<Value>,
    assets_root: &Path,
) -> Result<ExamQuestion> {
    let row = conn
        .query_row(
            "SELECT q.type, q.stem_md, q.chapter_id, ch.name, c.title, c.year,
                    q.qno, q.source_image, q.ocr_status, q.subject_id,
                    COALESCE(s.name, q.subject_id)
             FROM questions q
             LEFT JOIN chapters ch ON ch.id = q.chapter_id
             LEFT JOIN collections c ON c.id = q.collection_id
             LEFT JOIN subjects s ON s.id = q.subject_id
             WHERE q.id = ?1",
            [question_id],
            |row| {
                let type_text: String = row.get(0)?;
                Ok((
                    type_text,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<i64>>(5)?,
                    row.get::<_, Option<i64>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                ))
            },
        )
        .optional()?;
    let Some((
        type_text,
        stem_md,
        chapter_id,
        chapter_name,
        source_title,
        year,
        qno,
        source_image,
        ocr_status,
        subject_id,
        subject_name,
    )) = row
    else {
        return Err(CoreError::InvalidData(format!(
            "question not found: {question_id}"
        )));
    };
    let q_type: QuestionType = type_text.parse()?;

    let mut options = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT label, text_md FROM question_options
             WHERE question_id = ?1 ORDER BY sort_order, label",
        )?;
        let rows = statement.query_map([question_id], |row| {
            Ok(ExamOption {
                label: row.get(0)?,
                text_md: row.get(1)?,
            })
        })?;
        for option in rows {
            options.push(option?);
        }
    }

    let mut figures = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT path FROM question_figures
             WHERE question_id = ?1 ORDER BY sort_order, id",
        )?;
        let rows = statement.query_map([question_id], |row| row.get::<_, String>(0))?;
        for path in rows {
            let path = path?;
            let resolved = resolve_asset_path(assets_root, &path)?;
            figures.push(resolved.to_string_lossy().into_owned());
        }
    }
    let source_image = source_image.and_then(|path| {
        resolve_asset_path(assets_root, &path)
            .ok()
            .map(|resolved| resolved.to_string_lossy().into_owned())
    });

    Ok(ExamQuestion {
        id: question_id.to_string(),
        position,
        section: section_for(q_type).to_string(),
        q_type,
        stem_md,
        options,
        figures,
        source_image,
        subject_id,
        subject_name,
        chapter_id,
        chapter_name,
        source_title,
        year,
        qno,
        ocr_status,
        response,
        marked: false,
        visited: false,
    })
}

fn attempt_status(conn: &Connection, attempt_id: &str) -> Result<(String, String, String)> {
    conn.query_row(
        "SELECT mode, status, config_json FROM attempts WHERE id = ?1",
        [attempt_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .optional()?
    .ok_or_else(|| CoreError::InvalidData(format!("attempt not found: {attempt_id}")))
}

fn parse_config(config_json: &str) -> Result<StoredAttemptConfig> {
    Ok(serde_json::from_str(config_json)?)
}

fn insert_attempt(
    conn: &Connection,
    id: &str,
    mode: Mode,
    config: &StoredAttemptConfig,
    now: &str,
    max_score: f64,
) -> Result<()> {
    let duration = config.duration_sec();
    conn.execute(
        "INSERT INTO attempts
            (id, mode, config_json, started_at, duration_sec, score, max_score, status, begun)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, 'active', 0)",
        params![
            id,
            mode.as_str(),
            serde_json::to_string(config)?,
            now,
            duration,
            max_score
        ],
    )?;
    Ok(())
}

pub fn create_test(
    conn: &Connection,
    request: &CreateTestRequest,
    now: &str,
    assets_root: &Path,
) -> Result<ExamAttempt> {
    if matches!(request.selection.mode, Mode::Revision | Mode::Practice) {
        return Err(CoreError::InvalidData(
            "use the revision or practice command for this mode".into(),
        ));
    }
    let plan = select(conn, &request.selection)?;
    if plan.selected_count == 0 {
        return Err(CoreError::InvalidData(
            "no eligible questions matched this scope".into(),
        ));
    }

    let attempt_id = new_id(conn)?;
    let min_cycle = plan.min_cycle;
    let mut questions = plan.questions;
    // NTA order: Section A (MCQ/MSQ) first, then Section B (numerical).
    // The stable sort preserves the coverage/LRU order inside each section.
    questions.sort_by_key(|question| section_order(question.q_type));
    let question_ids: Vec<String> = questions
        .iter()
        .map(|question| question.id.clone())
        .collect();
    let max_score: f64 = questions
        .iter()
        .map(|question| request.config.marking.maximum(question.q_type))
        .sum();
    let config = StoredAttemptConfig::Test {
        selection: Box::new(request.selection.clone()),
        config: Box::new(request.config.clone()),
        min_cycle,
    };

    let transaction = conn.unchecked_transaction()?;
    insert_attempt(
        &transaction,
        &attempt_id,
        request.selection.mode,
        &config,
        now,
        max_score,
    )?;
    reserve_questions(&transaction, &attempt_id, &question_ids)?;
    transaction.commit()?;

    get_exam_attempt(conn, &attempt_id, now, assets_root)
}

pub fn create_multi_test(
    conn: &Connection,
    request: &CreateMultiTestRequest,
    now: &str,
    assets_root: &Path,
) -> Result<ExamAttempt> {
    let plan = select_multi(conn, &request.selection)?;
    if plan.selected_count == 0 {
        return Err(CoreError::InvalidData(
            "no eligible questions matched this scope".into(),
        ));
    }
    let attempt_id = new_id(conn)?;
    let subject_order: std::collections::HashMap<&str, usize> = request
        .selection
        .subjects
        .iter()
        .enumerate()
        .map(|(index, subject)| (subject.subject_id.as_str(), index))
        .collect();
    let mut questions = plan.questions;
    questions.sort_by_key(|question| {
        let subject_index = question
            .subject_id
            .as_deref()
            .and_then(|id| subject_order.get(id).copied())
            .unwrap_or(usize::MAX);
        (subject_index, section_order(question.q_type))
    });
    let question_ids: Vec<String> = questions
        .iter()
        .map(|question| question.id.clone())
        .collect();
    let max_score: f64 = questions
        .iter()
        .map(|question| request.config.marking.maximum(question.q_type))
        .sum();
    let min_cycles = plan
        .subjects
        .iter()
        .map(|subject| (subject.subject_id.clone(), subject.min_cycle))
        .collect();
    let config = StoredAttemptConfig::MultiTest {
        selection: Box::new(request.selection.clone()),
        config: Box::new(request.config.clone()),
        min_cycles,
    };
    let transaction = conn.unchecked_transaction()?;
    insert_attempt(
        &transaction,
        &attempt_id,
        request.selection.mode,
        &config,
        now,
        max_score,
    )?;
    reserve_questions(&transaction, &attempt_id, &question_ids)?;
    transaction.commit()?;
    get_exam_attempt(conn, &attempt_id, now, assets_root)
}

pub fn create_revision_attempt(
    conn: &Connection,
    request: &RevisionRequest,
    now: &str,
    assets_root: &Path,
) -> Result<ExamAttempt> {
    let mut seen = HashSet::new();
    let mut ordered_ids = Vec::new();
    let mut max_score = 0.0;
    for id in &request.question_ids {
        if !seen.insert(id.clone()) {
            return Err(CoreError::InvalidData(format!(
                "duplicate revision question: {id}"
            )));
        }
        let row: Option<(bool, String)> = conn
            .query_row(
                "SELECT practice_eligible = 1 AND status <> 'excluded', type
                 FROM questions WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((eligible, type_text)) = row else {
            return Err(CoreError::InvalidData(format!(
                "question is not available for revision: {id}"
            )));
        };
        if !eligible {
            return Err(CoreError::InvalidData(format!(
                "question is not available for revision: {id}"
            )));
        }
        let q_type: QuestionType = type_text.parse()?;
        max_score += request.marking.maximum(q_type);
        ordered_ids.push((id.clone(), section_order(q_type)));
    }
    ordered_ids.sort_by_key(|(_, order)| *order);
    let ids: Vec<String> = ordered_ids.into_iter().map(|(id, _)| id).collect();
    if ids.is_empty() {
        return Err(CoreError::InvalidData(
            "revision needs at least one question".into(),
        ));
    }

    let attempt_id = new_id(conn)?;
    let config = StoredAttemptConfig::Revision {
        source: request.source.clone(),
        marking: request.marking,
    };
    let transaction = conn.unchecked_transaction()?;
    insert_attempt(
        &transaction,
        &attempt_id,
        Mode::Revision,
        &config,
        now,
        max_score,
    )?;
    let mut statement = transaction.prepare(
        "INSERT INTO attempt_questions (attempt_id, question_id, position)
         VALUES (?1, ?2, ?3)",
    )?;
    for (index, id) in ids.iter().enumerate() {
        statement.execute(params![attempt_id, id, index as i64 + 1])?;
    }
    drop(statement);
    transaction.commit()?;

    get_exam_attempt(conn, &attempt_id, now, assets_root)
}

pub fn get_exam_attempt(
    conn: &Connection,
    attempt_id: &str,
    now: &str,
    assets_root: &Path,
) -> Result<ExamAttempt> {
    let (mode_text, status, config_json) = attempt_status(conn, attempt_id)?;
    if status != "active" {
        return Err(CoreError::InvalidData(format!(
            "attempt is not active: {attempt_id}"
        )));
    }
    let mode: Mode = mode_text.parse()?;
    let config = parse_config(&config_json)?;
    let started_at: String = conn.query_row(
        "SELECT started_at FROM attempts WHERE id = ?1",
        [attempt_id],
        |row| row.get(0),
    )?;
    let begun: bool = conn.query_row(
        "SELECT begun = 1 FROM attempts WHERE id = ?1",
        [attempt_id],
        |row| row.get(0),
    )?;
    let duration = config.duration_sec();
    let remaining_sec = duration.map(|duration| {
        let elapsed: i64 = conn
            .query_row(
                "SELECT CAST(ROUND((julianday(?2) - julianday(?1)) * 86400) AS INTEGER)",
                params![started_at, now],
                |row| row.get(0),
            )
            .unwrap_or(0);
        (duration - elapsed).max(0)
    });

    let mut questions = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT question_id, position, response_json, marked_for_review, visited
             FROM attempt_questions WHERE attempt_id = ?1 ORDER BY position",
        )?;
        let rows = statement.query_map([attempt_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, bool>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })?;
        for row in rows {
            let (question_id, position, response_json, marked, visited) = row?;
            let response = response_json
                .map(|json| serde_json::from_str::<Value>(&json))
                .transpose()?;
            let mut question =
                loaded_question(conn, &question_id, position, response, assets_root)?;
            question.marked = marked;
            question.visited = visited;
            questions.push(question);
        }
    }

    Ok(ExamAttempt {
        id: attempt_id.to_string(),
        mode,
        started_at,
        duration_sec: duration,
        remaining_sec,
        expired: remaining_sec.is_some_and(|remaining| remaining <= 0),
        begun,
        questions,
    })
}

pub fn begin_attempt(conn: &Connection, attempt_id: &str, now: &str) -> Result<bool> {
    let (_, status, _) = attempt_status(conn, attempt_id)?;
    if status != "active" {
        return Err(CoreError::InvalidData(format!(
            "attempt is not active: {attempt_id}"
        )));
    }
    let changed = conn.execute(
        "UPDATE attempts SET begun = 1, started_at = ?2
         WHERE id = ?1 AND begun = 0",
        params![attempt_id, now],
    )?;
    Ok(changed > 0)
}

pub fn mark_question_visited(
    conn: &Connection,
    attempt_id: &str,
    question_id: &str,
) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE attempt_questions SET visited = 1
         WHERE attempt_id = ?1 AND question_id = ?2
           AND EXISTS (SELECT 1 FROM attempts WHERE id = ?1 AND status = 'active')",
        params![attempt_id, question_id],
    )?;
    Ok(changed > 0)
}

pub fn set_question_mark(
    conn: &Connection,
    attempt_id: &str,
    question_id: &str,
    marked: bool,
) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE attempt_questions SET marked_for_review = ?3
         WHERE attempt_id = ?1 AND question_id = ?2
           AND EXISTS (SELECT 1 FROM attempts WHERE id = ?1 AND status = 'active')",
        params![attempt_id, question_id, marked as i32],
    )?;
    Ok(changed > 0)
}

pub fn save_response(
    conn: &Connection,
    attempt_id: &str,
    question_id: &str,
    response: Option<Value>,
    now: &str,
) -> Result<SaveResponseResult> {
    let (_, status, _) = attempt_status(conn, attempt_id)?;
    if status != "active" {
        return Err(CoreError::InvalidData(format!(
            "attempt is not active: {attempt_id}"
        )));
    }
    let q_type_text: Option<String> = conn
        .query_row(
            "SELECT q.type
             FROM attempt_questions aq JOIN questions q ON q.id = aq.question_id
             WHERE aq.attempt_id = ?1 AND aq.question_id = ?2",
            params![attempt_id, question_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(q_type_text) = q_type_text else {
        return Err(CoreError::InvalidData(format!(
            "question {question_id} is not part of attempt {attempt_id}"
        )));
    };
    let q_type: QuestionType = q_type_text.parse()?;
    let normalized = normalize_response(q_type, response)?;
    conn.execute(
        "UPDATE attempt_questions SET response_json = ?3, visited = 1
         WHERE attempt_id = ?1 AND question_id = ?2",
        params![
            attempt_id,
            question_id,
            normalized.as_ref().map(serde_json::to_string).transpose()?
        ],
    )?;
    Ok(SaveResponseResult {
        saved_at: now.to_string(),
        answered: response_answered(&normalized),
    })
}

fn labels() -> [&'static str; 4] {
    ["A", "B", "C", "D"]
}

pub(crate) fn normalize_response(
    q_type: QuestionType,
    response: Option<Value>,
) -> Result<Option<Value>> {
    let Some(response) = response else {
        return Ok(None);
    };
    if response.is_null() {
        return Ok(None);
    }
    match q_type {
        QuestionType::Mcq => {
            let label = response
                .as_str()
                .ok_or_else(|| CoreError::InvalidData("MCQ response must be a label".into()))?;
            let label = label.trim().to_ascii_uppercase();
            if !labels().contains(&label.as_str()) {
                return Err(CoreError::InvalidData(format!(
                    "invalid MCQ label: {label}"
                )));
            }
            Ok(Some(Value::String(label)))
        }
        QuestionType::Msq => {
            let values = response.as_array().ok_or_else(|| {
                CoreError::InvalidData("MSQ response must be a label array".into())
            })?;
            let mut seen = HashSet::new();
            let mut normalized = Vec::new();
            for value in values {
                let label = value
                    .as_str()
                    .ok_or_else(|| CoreError::InvalidData("MSQ labels must be strings".into()))?
                    .trim()
                    .to_ascii_uppercase();
                if !labels().contains(&label.as_str()) {
                    return Err(CoreError::InvalidData(format!(
                        "invalid MSQ label: {label}"
                    )));
                }
                if seen.insert(label.clone()) {
                    normalized.push(Value::String(label));
                }
            }
            normalized.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
            if normalized.is_empty() {
                Ok(None)
            } else {
                Ok(Some(Value::Array(normalized)))
            }
        }
        QuestionType::Numerical => {
            let text = match response {
                Value::Number(number) => number.to_string(),
                Value::String(text) => text.trim().to_string(),
                _ => {
                    return Err(CoreError::InvalidData(
                        "numerical response must be a number or numeric string".into(),
                    ));
                }
            };
            if text.is_empty() {
                return Ok(None);
            }
            if text.parse::<f64>().is_err() {
                return Err(CoreError::InvalidData(format!(
                    "invalid numerical response: {text}"
                )));
            }
            Ok(Some(Value::String(text)))
        }
    }
}

pub(crate) fn response_answered(response: &Option<Value>) -> bool {
    match response {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) => !text.trim().is_empty(),
        Some(Value::Array(values)) => !values.is_empty(),
        Some(Value::Number(_)) => true,
        Some(Value::Bool(value)) => *value,
        Some(Value::Object(map)) => !map.is_empty(),
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AnswerRow {
    kind: String,
    exact_value: Option<String>,
    min_value: Option<f64>,
    max_value: Option<f64>,
    tolerance: Option<f64>,
    text_value: Option<String>,
}

pub(crate) fn load_answer(conn: &Connection, question_id: &str) -> Result<AnswerRow> {
    conn.query_row(
        "SELECT kind, exact_value, min_value, max_value, tolerance, text_value
         FROM question_answers WHERE question_id = ?1",
        [question_id],
        |row| {
            Ok(AnswerRow {
                kind: row.get(0)?,
                exact_value: row.get(1)?,
                min_value: row.get(2)?,
                max_value: row.get(3)?,
                tolerance: row.get(4)?,
                text_value: row.get(5)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| CoreError::InvalidData(format!("missing answer for {question_id}")))
}

pub(crate) fn answer_view(conn: &Connection, question_id: &str) -> Result<AnswerView> {
    let answer = load_answer(conn, question_id)?;
    Ok(AnswerView {
        kind: answer.kind,
        letters: correct_letters(conn, question_id)?,
        exact: answer.exact_value.and_then(|value| value.parse().ok()),
        min: answer.min_value,
        max: answer.max_value,
        tolerance: answer.tolerance,
        text: answer.text_value,
    })
}

fn correct_letters(conn: &Connection, question_id: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT label FROM question_options
         WHERE question_id = ?1 AND is_correct = 1 ORDER BY label",
    )?;
    let rows = statement.query_map([question_id], |row| row.get::<_, String>(0))?;
    let mut letters = Vec::new();
    for row in rows {
        letters.push(row?);
    }
    Ok(letters)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Scored {
    pub(crate) correct: Option<bool>,
    pub(crate) marks: f64,
}

pub(crate) fn score_question(
    conn: &Connection,
    question_id: &str,
    q_type: QuestionType,
    response: &Option<Value>,
    marking: MarkingScheme,
) -> Result<Scored> {
    if !response_answered(response) {
        return Ok(Scored {
            correct: None,
            marks: 0.0,
        });
    }
    let correct = match q_type {
        QuestionType::Mcq => {
            let expected = correct_letters(conn, question_id)?;
            let Some(expected) = expected.first() else {
                return Err(CoreError::InvalidData(format!(
                    "no correct option for {question_id}"
                )));
            };
            response.as_ref().and_then(Value::as_str) == Some(expected.as_str())
        }
        QuestionType::Msq => {
            let expected: HashSet<String> =
                correct_letters(conn, question_id)?.into_iter().collect();
            let actual: HashSet<String> = response
                .as_ref()
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            !expected.is_empty() && expected == actual
        }
        QuestionType::Numerical => {
            let answer = load_answer(conn, question_id)?;
            let text = response.as_ref().and_then(Value::as_str).unwrap_or("");
            let value: f64 = text
                .parse()
                .map_err(|_| CoreError::InvalidData(format!("invalid numerical answer: {text}")))?;
            match answer.kind.as_str() {
                "range" => {
                    let min_ok = answer.min_value.is_none_or(|min| value >= min);
                    let max_ok = answer.max_value.is_none_or(|max| value <= max);
                    min_ok && max_ok
                }
                "exact" => {
                    let expected: f64 = answer
                        .exact_value
                        .as_deref()
                        .unwrap_or("")
                        .parse()
                        .map_err(|_| {
                            CoreError::InvalidData(format!(
                                "invalid exact answer for {question_id}"
                            ))
                        })?;
                    let tolerance = answer.tolerance.unwrap_or(0.0);
                    (value - expected).abs() <= tolerance + f64::EPSILON
                }
                "text" => answer
                    .text_value
                    .as_deref()
                    .is_some_and(|expected| expected.trim() == text.trim()),
                _ => false,
            }
        }
    };
    Ok(Scored {
        correct: Some(correct),
        marks: marking.marks(q_type, correct),
    })
}

fn submit_mistake(conn: &Connection, attempt_id: &str, question_id: &str, now: &str) -> Result<()> {
    let event_id = format!("{attempt_id}:{question_id}");
    let inserted = conn.execute(
        "INSERT OR IGNORE INTO mistake_events
            (id, source_type, source_id, question_id, created_at)
         VALUES (?1, 'attempt', ?2, ?3, ?4)",
        params![event_id, attempt_id, question_id, now],
    )?;
    if inserted > 0 {
        conn.execute(
            "INSERT INTO mistake_history (question_id, wrong_count, last_wrong_at)
             VALUES (?1, 1, ?2)
             ON CONFLICT(question_id) DO UPDATE SET
                wrong_count = wrong_count + 1,
                last_wrong_at = excluded.last_wrong_at",
            params![question_id, now],
        )?;
    }
    Ok(())
}

pub fn submit_attempt(conn: &Connection, attempt_id: &str, now: &str) -> Result<AttemptSummary> {
    let (mode_text, status, config_json) = attempt_status(conn, attempt_id)?;
    if status == "submitted" {
        return attempt_summary(conn, attempt_id, now);
    }
    if status != "active" {
        return Err(CoreError::InvalidData(format!(
            "attempt cannot be submitted: {attempt_id}"
        )));
    }
    let mode: Mode = mode_text.parse()?;
    let config = parse_config(&config_json)?;
    let marking = config.marking();

    let transaction = conn.unchecked_transaction()?;
    let mut score = 0.0;
    let mut max_score = 0.0;
    let mut covered = Vec::new();
    {
        let mut statement = transaction.prepare(
            "SELECT aq.question_id, q.type, aq.response_json, q.subject_id
             FROM attempt_questions aq
             JOIN questions q ON q.id = aq.question_id
             WHERE aq.attempt_id = ?1 ORDER BY aq.position",
        )?;
        let rows = statement.query_map([attempt_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        let mut scored = Vec::new();
        for row in rows {
            let (question_id, type_text, response_json, subject_id) = row?;
            let q_type: QuestionType = type_text.parse()?;
            let response = response_json
                .map(|json| serde_json::from_str::<Value>(&json))
                .transpose()?;
            let result = score_question(&transaction, &question_id, q_type, &response, marking)?;
            score += result.marks;
            max_score += marking.maximum(q_type);
            covered.push((question_id.clone(), subject_id));
            scored.push((question_id, result));
        }
        let mut update = transaction.prepare(
            "UPDATE attempt_questions
             SET correct_at_time = ?3, marks_at_time = ?4
             WHERE attempt_id = ?1 AND question_id = ?2",
        )?;
        for (question_id, result) in &scored {
            update.execute(params![
                attempt_id,
                question_id,
                result.correct.map(|correct| correct as i32),
                result.marks
            ])?;
            if result.correct == Some(false) {
                submit_mistake(&transaction, attempt_id, question_id, now)?;
            }
        }
        drop(update);
    }
    transaction.execute(
        "UPDATE attempts
         SET status = 'submitted', submitted_at = ?2, score = ?3, max_score = ?4
         WHERE id = ?1",
        params![attempt_id, now, score, max_score],
    )?;
    if mode.writes_coverage() {
        match &config {
            StoredAttemptConfig::MultiTest { min_cycles, .. } => {
                let mut groups: std::collections::HashMap<String, Vec<String>> =
                    std::collections::HashMap::new();
                for (question_id, subject_id) in &covered {
                    groups
                        .entry(subject_id.clone())
                        .or_default()
                        .push(question_id.clone());
                }
                for (subject_id, ids) in groups {
                    let min_cycle = min_cycles.get(&subject_id).copied().unwrap_or(0);
                    record_selected(&transaction, mode, min_cycle, &ids, now)?;
                }
            }
            _ => {
                let ids: Vec<String> = covered
                    .iter()
                    .map(|(question_id, _)| question_id.clone())
                    .collect();
                record_selected(&transaction, mode, config.min_cycle(), &ids, now)?;
            }
        }
    }
    transaction.commit()?;

    attempt_summary(conn, attempt_id, now)
}

pub fn discard_attempt(conn: &Connection, attempt_id: &str) -> Result<bool> {
    release_attempt(conn, attempt_id)
}

/// Delete an attempt and undo its contributed coverage/mistakes.
///
/// Questions that were only served by this attempt become unseen. Questions
/// shared with another submitted attempt keep coverage, with `seen_count`
/// reduced by one.
pub fn delete_attempt(conn: &Connection, attempt_id: &str) -> Result<AttemptDeleteResult> {
    let (mode_text, status, _) = attempt_status(conn, attempt_id)?;
    let mode: Mode = mode_text.parse()?;
    let question_ids: Vec<String> = {
        let mut statement =
            conn.prepare("SELECT question_id FROM attempt_questions WHERE attempt_id = ?1")?;
        let rows = statement.query_map([attempt_id], |row| row.get::<_, String>(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        ids
    };

    let transaction = conn.unchecked_transaction()?;
    let mut coverage_removed = 0_usize;
    let mut coverage_decremented = 0_usize;
    if status == "submitted" && mode.writes_coverage() {
        for question_id in &question_ids {
            let other_attempts: i64 = transaction.query_row(
                "SELECT COUNT(*)
                 FROM attempt_questions aq
                 JOIN attempts a ON a.id = aq.attempt_id
                 WHERE aq.question_id = ?1 AND a.mode = ?2
                   AND a.status = 'submitted' AND a.id <> ?3",
                params![question_id, mode.as_str(), attempt_id],
                |row| row.get(0),
            )?;
            if other_attempts == 0 {
                coverage_removed += transaction.execute(
                    "DELETE FROM coverage WHERE mode = ?1 AND question_id = ?2",
                    params![mode.as_str(), question_id],
                )?;
            } else {
                let changed = transaction.execute(
                    "UPDATE coverage SET seen_count = seen_count - 1
                     WHERE mode = ?1 AND question_id = ?2 AND seen_count > 0",
                    params![mode.as_str(), question_id],
                )?;
                coverage_decremented += changed;
                transaction.execute(
                    "DELETE FROM coverage WHERE mode = ?1 AND question_id = ?2
                       AND seen_count <= 0",
                    params![mode.as_str(), question_id],
                )?;
            }
        }
    }

    let mistake_questions: Vec<String> = {
        let mut statement = transaction.prepare(
            "SELECT DISTINCT question_id FROM mistake_events
             WHERE source_type = 'attempt' AND source_id = ?1",
        )?;
        let rows = statement.query_map([attempt_id], |row| row.get::<_, String>(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        ids
    };
    let mistakes_removed = transaction.execute(
        "DELETE FROM mistake_events WHERE source_type = 'attempt' AND source_id = ?1",
        [attempt_id],
    )?;
    for question_id in &mistake_questions {
        let remaining: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM mistake_events WHERE question_id = ?1",
            [question_id],
            |row| row.get(0),
        )?;
        if remaining == 0 {
            transaction.execute(
                "DELETE FROM mistake_history WHERE question_id = ?1",
                [question_id],
            )?;
        } else {
            let last: Option<String> = transaction.query_row(
                "SELECT MAX(created_at) FROM mistake_events WHERE question_id = ?1",
                [question_id],
                |row| row.get(0),
            )?;
            transaction.execute(
                "UPDATE mistake_history SET wrong_count = ?2, last_wrong_at = ?3
                 WHERE question_id = ?1",
                params![question_id, remaining, last],
            )?;
        }
    }

    transaction.execute("DELETE FROM attempts WHERE id = ?1", [attempt_id])?;
    transaction.commit()?;
    Ok(AttemptDeleteResult {
        attempt_id: attempt_id.to_string(),
        mode,
        questions: question_ids.len(),
        coverage_removed,
        coverage_decremented,
        mistakes_removed,
    })
}

pub fn attempt_summary(conn: &Connection, attempt_id: &str, now: &str) -> Result<AttemptSummary> {
    let (mode_text, status, config_json) = attempt_status(conn, attempt_id)?;
    let mode: Mode = mode_text.parse()?;
    let marking = parse_config(&config_json)?.marking();
    let (started_at, submitted_at, duration_sec, stored_score, stored_max): (
        String,
        Option<String>,
        Option<i64>,
        Option<f64>,
        Option<f64>,
    ) = conn.query_row(
        "SELECT started_at, submitted_at, duration_sec, score, max_score
         FROM attempts WHERE id = ?1",
        [attempt_id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        },
    )?;
    let used_sec: i64 = conn.query_row(
        "SELECT CAST(ROUND((julianday(COALESCE(?2, ?3)) - julianday(?1)) * 86400) AS INTEGER)",
        params![started_at, submitted_at, now],
        |row| row.get(0),
    )?;

    let mut total = 0_usize;
    let mut correct = 0_usize;
    let mut incorrect = 0_usize;
    let mut unattempted = 0_usize;
    let mut chapters: BTreeMap<String, ChapterResult> = BTreeMap::new();
    let mut subjects: BTreeMap<String, SubjectResult> = BTreeMap::new();
    {
        let mut statement = conn.prepare(
            "SELECT q.chapter_id, ch.name, aq.correct_at_time, aq.marks_at_time, q.type,
                    q.subject_id, COALESCE(s.name, q.subject_id)
             FROM attempt_questions aq
             JOIN questions q ON q.id = aq.question_id
             LEFT JOIN chapters ch ON ch.id = q.chapter_id
             LEFT JOIN subjects s ON s.id = q.subject_id
             WHERE aq.attempt_id = ?1",
        )?;
        let rows = statement.query_map([attempt_id], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<i32>>(2)?,
                row.get::<_, Option<f64>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        for row in rows {
            let (
                chapter_id,
                chapter_name,
                correct_at_time,
                marks,
                type_text,
                subject_id,
                subject_name,
            ) = row?;
            total += 1;
            match correct_at_time {
                Some(1) => correct += 1,
                Some(0) => incorrect += 1,
                _ => unattempted += 1,
            }
            let key = chapter_id
                .clone()
                .unwrap_or_else(|| "unassigned".to_string());
            let entry = chapters
                .entry(key.clone())
                .or_insert_with(|| ChapterResult {
                    chapter_id: chapter_id.clone(),
                    chapter_name: chapter_name.clone(),
                    total: 0,
                    correct: 0,
                    incorrect: 0,
                    unattempted: 0,
                    score: 0.0,
                    max_score: 0.0,
                });
            entry.total += 1;
            match correct_at_time {
                Some(1) => entry.correct += 1,
                Some(0) => entry.incorrect += 1,
                _ => entry.unattempted += 1,
            }
            entry.score += marks.unwrap_or(0.0);
            let q_type: QuestionType = type_text.parse()?;
            entry.max_score += marking.maximum(q_type);

            let subject = subjects
                .entry(subject_id.clone())
                .or_insert_with(|| SubjectResult {
                    subject_id,
                    subject_name,
                    total: 0,
                    correct: 0,
                    incorrect: 0,
                    unattempted: 0,
                    score: 0.0,
                    max_score: 0.0,
                });
            subject.total += 1;
            match correct_at_time {
                Some(1) => subject.correct += 1,
                Some(0) => subject.incorrect += 1,
                _ => subject.unattempted += 1,
            }
            subject.score += marks.unwrap_or(0.0);
            subject.max_score += marking.maximum(q_type);
        }
    }

    let attempted = correct + incorrect;
    let mut subject_results: Vec<SubjectResult> = subjects.into_values().collect();
    subject_results.sort_by_key(|subject| match subject.subject_id.as_str() {
        "phy" => 0,
        "math" => 1,
        "chem" => 2,
        _ => 9,
    });
    Ok(AttemptSummary {
        id: attempt_id.to_string(),
        mode,
        status,
        started_at,
        submitted_at,
        duration_sec,
        used_sec: used_sec.max(0),
        score: stored_score.unwrap_or(0.0),
        max_score: stored_max.unwrap_or(0.0),
        total,
        correct,
        incorrect,
        unattempted,
        accuracy: if attempted == 0 {
            0.0
        } else {
            (correct as f64 / attempted as f64) * 100.0
        },
        subjects: subject_results,
        chapters: chapters.into_values().collect(),
    })
}

pub fn review_attempt(
    conn: &Connection,
    attempt_id: &str,
    now: &str,
    assets_root: &Path,
) -> Result<AttemptReview> {
    let (_, status, _) = attempt_status(conn, attempt_id)?;
    if status != "submitted" {
        return Err(CoreError::InvalidData(
            "answers and solutions are only available after submission".into(),
        ));
    }
    let summary = attempt_summary(conn, attempt_id, now)?;
    let mut questions = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT aq.question_id, aq.position, aq.response_json,
                    aq.correct_at_time, aq.marks_at_time,
                    q.solution_md, q.solution_url,
                    aq.marked_for_review, aq.visited,
                    EXISTS (SELECT 1 FROM bookmarks b WHERE b.question_id = q.id)
             FROM attempt_questions aq
             JOIN questions q ON q.id = aq.question_id
             WHERE aq.attempt_id = ?1 ORDER BY aq.position",
        )?;
        let rows = statement.query_map([attempt_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<i32>>(3)?,
                row.get::<_, Option<f64>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, bool>(7)?,
                row.get::<_, bool>(8)?,
                row.get::<_, bool>(9)?,
            ))
        })?;
        for row in rows {
            let (
                question_id,
                position,
                response_json,
                correct_at_time,
                marks,
                solution_md,
                solution_url,
                marked,
                visited,
                bookmarked,
            ) = row?;
            let response = response_json
                .map(|json| serde_json::from_str::<Value>(&json))
                .transpose()?;
            let mut question =
                loaded_question(conn, &question_id, position, response, assets_root)?;
            question.marked = marked;
            question.visited = visited;
            let answer_row = load_answer(conn, &question_id)?;
            let letters = correct_letters(conn, &question_id)?;
            questions.push(ReviewQuestion {
                question,
                correct: correct_at_time.map(|value| value == 1),
                marks: marks.unwrap_or(0.0),
                answer: AnswerView {
                    kind: answer_row.kind,
                    letters,
                    exact: answer_row.exact_value.and_then(|value| value.parse().ok()),
                    min: answer_row.min_value,
                    max: answer_row.max_value,
                    tolerance: answer_row.tolerance,
                    text: answer_row.text_value,
                },
                solution_md: solution_md.unwrap_or_default(),
                solution_url,
                bookmarked,
            });
        }
    }
    Ok(AttemptReview { summary, questions })
}

pub fn history(conn: &Connection, now: &str) -> Result<Vec<AttemptSummary>> {
    let ids: Vec<String> = {
        let mut statement =
            conn.prepare("SELECT id FROM attempts ORDER BY started_at DESC, id DESC")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row?);
        }
        ids
    };
    let mut summaries = Vec::new();
    for id in ids {
        summaries.push(attempt_summary(conn, &id, now)?);
    }
    Ok(summaries)
}

#[allow(dead_code)]
pub fn clock(conn: &Connection) -> Result<String> {
    timestamp(conn)
}
