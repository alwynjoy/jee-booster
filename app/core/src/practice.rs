use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::attempts::{
    AnswerView, ExamQuestion, MarkingScheme, answer_view, loaded_question, new_id,
    normalize_response, score_question, timestamp,
};
use crate::coverage::record_selected;
use crate::error::{CoreError, Result};
use crate::mode::{Mode, QuestionType};
use crate::scope::{Eligibility, Scope};
use crate::selection::{ChapterAllocation, SelectionRequest, select};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PracticeConfig {
    pub scope: Scope,
    pub allocation: ChapterAllocation,
    pub seed: u64,
}

impl Default for PracticeConfig {
    fn default() -> Self {
        Self {
            scope: Scope::default(),
            allocation: ChapterAllocation::Equal,
            seed: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeQuestion {
    pub session_id: String,
    pub question: ExamQuestion,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeItemView {
    pub question_id: String,
    pub checked: bool,
    pub correct: Option<bool>,
    pub checked_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeSessionView {
    pub id: String,
    pub started_at: String,
    pub last_active_at: Option<String>,
    pub ended_at: Option<String>,
    pub items: Vec<PracticeItemView>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeItemQuestion {
    pub question: ExamQuestion,
    pub checked: bool,
    pub correct: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeCheckResult {
    pub session_id: String,
    pub question: ExamQuestion,
    pub correct: bool,
    pub marks: f64,
    pub answer: AnswerView,
    pub solution_md: String,
    pub solution_url: Option<String>,
    pub coverage_recorded: bool,
    pub mistake_recorded: bool,
    pub first_check: bool,
}

fn selection_request(config: &PracticeConfig, exclude: Vec<String>) -> SelectionRequest {
    SelectionRequest {
        mode: Mode::Practice,
        scope: Scope {
            exclude_question_ids: exclude,
            ..config.scope.clone()
        },
        eligibility: Eligibility::Practice,
        count: 1,
        allocation: config.allocation.clone(),
        type_mix: None,
        seed: config.seed,
    }
}

fn next_question(
    conn: &Connection,
    config: &PracticeConfig,
    exclude: Vec<String>,
) -> Result<Option<(String, i64)>> {
    let request = selection_request(config, exclude);
    let plan = select(conn, &request)?;
    Ok(plan
        .questions
        .first()
        .map(|question| (question.id.clone(), plan.min_cycle)))
}

fn insert_item(
    conn: &Connection,
    item_id: &str,
    session_id: &str,
    question_id: &str,
    cycle: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO practice_items
            (id, session_id, question_id, cycle_at_selection)
         VALUES (?1, ?2, ?3, ?4)",
        params![item_id, session_id, question_id, cycle],
    )?;
    Ok(())
}

pub fn start_practice(
    conn: &Connection,
    config: &PracticeConfig,
    now: &str,
    assets_root: &Path,
) -> Result<PracticeQuestion> {
    let Some((question_id, cycle)) = next_question(conn, config, Vec::new())? else {
        return Err(CoreError::InvalidData(
            "no practice questions matched this scope".into(),
        ));
    };
    let session_id = new_id(conn)?;
    let item_id = new_id(conn)?;
    let transaction = conn.unchecked_transaction()?;
    transaction.execute(
        "INSERT INTO practice_sessions (id, config_json, started_at, last_active_at)
         VALUES (?1, ?2, ?3, ?3)",
        params![session_id, serde_json::to_string(config)?, now],
    )?;
    insert_item(&transaction, &item_id, &session_id, &question_id, cycle)?;
    transaction.commit()?;

    let question = loaded_question(conn, &question_id, 1, None, assets_root)?;
    Ok(PracticeQuestion {
        session_id,
        question,
    })
}

pub fn next_practice_question(
    conn: &Connection,
    session_id: &str,
    now: &str,
    assets_root: &Path,
) -> Result<Option<PracticeQuestion>> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT config_json, ended_at FROM practice_sessions WHERE id = ?1",
            [session_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((config_json, ended_at)) = row else {
        return Err(CoreError::InvalidData(format!(
            "practice session not found: {session_id}"
        )));
    };
    if ended_at.is_some() {
        return Err(CoreError::InvalidData(format!(
            "practice session has ended: {session_id}"
        )));
    }
    let config: PracticeConfig = serde_json::from_str(&config_json)?;

    let existing = practice_question_ids(conn, session_id)?;
    let Some((question_id, cycle)) = next_question(conn, &config, existing)? else {
        return Ok(None);
    };

    let item_id = new_id(conn)?;
    insert_item(conn, &item_id, session_id, &question_id, cycle)?;
    conn.execute(
        "UPDATE practice_sessions SET last_active_at = ?2 WHERE id = ?1",
        params![session_id, now],
    )?;
    let position: i64 = conn.query_row(
        "SELECT COUNT(*) FROM practice_items WHERE session_id = ?1",
        [session_id],
        |row| row.get(0),
    )?;
    let question = loaded_question(conn, &question_id, position, None, assets_root)?;
    Ok(Some(PracticeQuestion {
        session_id: session_id.to_string(),
        question,
    }))
}

fn practice_question_ids(conn: &Connection, session_id: &str) -> Result<Vec<String>> {
    let mut statement =
        conn.prepare("SELECT question_id FROM practice_items WHERE session_id = ?1")?;
    let rows = statement.query_map([session_id], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(row?);
    }
    Ok(ids)
}

struct PracticeItemRow {
    response_json: Option<String>,
    checked_at: Option<String>,
    correct: Option<i32>,
    coverage_recorded: bool,
    mistake_recorded: bool,
    cycle_at_selection: i64,
    q_type: QuestionType,
    solution_md: String,
    solution_url: Option<String>,
}

fn practice_item_row(
    conn: &Connection,
    session_id: &str,
    question_id: &str,
) -> Result<PracticeItemRow> {
    conn.query_row(
        "SELECT pi.response_json, pi.checked_at, pi.correct,
                pi.coverage_recorded, pi.mistake_recorded, pi.cycle_at_selection,
                q.type, COALESCE(q.solution_md, ''), q.solution_url
         FROM practice_items pi
         JOIN questions q ON q.id = pi.question_id
         WHERE pi.session_id = ?1 AND pi.question_id = ?2",
        params![session_id, question_id],
        |row| {
            let type_text: String = row.get(6)?;
            let q_type = type_text.parse().map_err(|error: CoreError| {
                rusqlite::Error::FromSqlConversionFailure(
                    6,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;
            Ok(PracticeItemRow {
                response_json: row.get(0)?,
                checked_at: row.get(1)?,
                correct: row.get(2)?,
                coverage_recorded: row.get(3)?,
                mistake_recorded: row.get(4)?,
                cycle_at_selection: row.get(5)?,
                q_type,
                solution_md: row.get(7)?,
                solution_url: row.get(8)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| {
        CoreError::InvalidData(format!(
            "question {question_id} is not part of practice session {session_id}"
        ))
    })
}

pub fn practice_item_question(
    conn: &Connection,
    session_id: &str,
    question_id: &str,
    assets_root: &Path,
) -> Result<PracticeItemQuestion> {
    let (response_json, checked_at, correct, position): (
        Option<String>,
        Option<String>,
        Option<i32>,
        i64,
    ) = conn
        .query_row(
            "SELECT pi.response_json, pi.checked_at, pi.correct,
                    (SELECT COUNT(*) FROM practice_items earlier
                     WHERE earlier.session_id = pi.session_id
                       AND earlier.rowid <= pi.rowid)
             FROM practice_items pi
             WHERE pi.session_id = ?1 AND pi.question_id = ?2",
            params![session_id, question_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?
        .ok_or_else(|| {
            CoreError::InvalidData(format!(
                "question {question_id} is not part of practice session {session_id}"
            ))
        })?;
    let response = response_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;
    Ok(PracticeItemQuestion {
        question: loaded_question(conn, question_id, position, response, assets_root)?,
        checked: checked_at.is_some(),
        correct: correct.map(|value| value == 1),
    })
}

pub fn check_practice_answer(
    conn: &Connection,
    session_id: &str,
    question_id: &str,
    response: Option<Value>,
    now: &str,
    assets_root: &Path,
) -> Result<PracticeCheckResult> {
    let item = practice_item_row(conn, session_id, question_id)?;
    let response = if item.checked_at.is_some() {
        item.response_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?
    } else {
        normalize_response(item.q_type, response)?
    };
    let correct = item
        .correct
        .map(|value| value == 1)
        .unwrap_or_else(|| false);
    let first_check = item.checked_at.is_none();
    let mut coverage_recorded = item.coverage_recorded;
    let mut mistake_recorded = item.mistake_recorded;

    let (correct, marks) = if first_check {
        if response.is_none() || !crate::attempts::response_answered(&response) {
            return Err(CoreError::InvalidData(
                "enter an answer before checking".into(),
            ));
        }
        let scored = score_question(
            conn,
            question_id,
            item.q_type,
            &response,
            MarkingScheme::practice(),
        )?;
        let correct = scored.correct.unwrap_or(false);
        let marks = scored.marks;

        let transaction = conn.unchecked_transaction()?;
        transaction.execute(
            "UPDATE practice_items
             SET response_json = ?3, checked_at = ?4, correct = ?5,
                 coverage_recorded = 1, mistake_recorded = ?6
             WHERE session_id = ?1 AND question_id = ?2",
            params![
                session_id,
                question_id,
                response.as_ref().map(serde_json::to_string).transpose()?,
                now,
                correct as i32,
                (!correct) as i32
            ],
        )?;
        record_selected(
            &transaction,
            Mode::Practice,
            item.cycle_at_selection,
            &[question_id.to_string()],
            now,
        )?;
        if !correct {
            let event_id = format!("practice:{session_id}:{question_id}");
            let inserted = transaction.execute(
                "INSERT OR IGNORE INTO mistake_events
                    (id, source_type, source_id, question_id, created_at)
                 VALUES (?1, 'practice', ?2, ?3, ?4)",
                params![event_id, session_id, question_id, now],
            )?;
            if inserted > 0 {
                transaction.execute(
                    "INSERT INTO mistake_history (question_id, wrong_count, last_wrong_at)
                     VALUES (?1, 1, ?2)
                     ON CONFLICT(question_id) DO UPDATE SET
                        wrong_count = wrong_count + 1,
                        last_wrong_at = excluded.last_wrong_at",
                    params![question_id, now],
                )?;
            }
        }
        transaction.execute(
            "UPDATE practice_sessions SET last_active_at = ?2 WHERE id = ?1",
            params![session_id, now],
        )?;
        transaction.commit()?;
        coverage_recorded = true;
        mistake_recorded = !correct;
        (correct, marks)
    } else {
        (
            correct,
            MarkingScheme::practice().marks(item.q_type, correct),
        )
    };

    let position: i64 = conn.query_row(
        "SELECT COUNT(*) FROM practice_items
         WHERE session_id = ?1 AND rowid <= (
            SELECT rowid FROM practice_items WHERE session_id = ?1 AND question_id = ?2
         )",
        params![session_id, question_id],
        |row| row.get(0),
    )?;
    let question = loaded_question(conn, question_id, position, response, assets_root)?;
    Ok(PracticeCheckResult {
        session_id: session_id.to_string(),
        question,
        correct,
        marks,
        answer: answer_view(conn, question_id)?,
        solution_md: item.solution_md,
        solution_url: item.solution_url,
        coverage_recorded,
        mistake_recorded,
        first_check,
    })
}

pub fn practice_session(conn: &Connection, session_id: &str) -> Result<PracticeSessionView> {
    let (started_at, last_active_at, ended_at): (String, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT started_at, last_active_at, ended_at
             FROM practice_sessions WHERE id = ?1",
            [session_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| {
            CoreError::InvalidData(format!("practice session not found: {session_id}"))
        })?;
    let mut items = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT question_id, checked_at, correct
             FROM practice_items WHERE session_id = ?1 ORDER BY rowid",
        )?;
        let rows = statement.query_map([session_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<i32>>(2)?,
            ))
        })?;
        for row in rows {
            let (question_id, checked_at, correct) = row?;
            items.push(PracticeItemView {
                question_id,
                checked: checked_at.is_some(),
                correct: correct.map(|value| value == 1),
                checked_at,
            });
        }
    }
    Ok(PracticeSessionView {
        id: session_id.to_string(),
        started_at,
        last_active_at,
        ended_at,
        items,
    })
}

pub fn end_practice_session(conn: &Connection, session_id: &str, now: &str) -> Result<()> {
    let changed = conn.execute(
        "UPDATE practice_sessions SET ended_at = ?2, last_active_at = ?2
         WHERE id = ?1 AND ended_at IS NULL",
        params![session_id, now],
    )?;
    if changed == 0 {
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM practice_sessions WHERE id = ?1)",
            [session_id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(CoreError::InvalidData(format!(
                "practice session not found: {session_id}"
            )));
        }
    }
    Ok(())
}

#[allow(dead_code)]
pub fn practice_clock(conn: &Connection) -> Result<String> {
    timestamp(conn)
}
