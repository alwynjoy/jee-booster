use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde::Serialize;

use crate::error::{CoreError, Result};
use crate::mode::Mode;
use crate::scope::{Eligibility, Scope, eligible_question_ids, eligible_questions};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterProgress {
    pub chapter_id: String,
    pub chapter_name: Option<String>,
    pub total: usize,
    pub seen: usize,
    pub unseen: usize,
    pub min_cycle: i64,
    pub max_cycle: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageProgress {
    pub mode: Mode,
    pub total: usize,
    pub seen: usize,
    pub unseen: usize,
    pub percent: f64,
    /// Lowest effective cycle in scope. Zero means unseen questions are waiting.
    pub min_cycle: i64,
    /// Highest stored cycle in this mode/scope. Advances after a reset.
    pub max_cycle: i64,
    pub chapters: Vec<ChapterProgress>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoverageRow {
    pub question_id: String,
    pub seen_count: i64,
    pub cycle: i64,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
}

/// Record a served batch. Selected questions move to `min_cycle + 1`; every
/// other row in the mode stays where it is.
///
/// Revision is a no-op; practice and fresh-test modes share this function.
pub fn record_selected(
    conn: &Connection,
    mode: Mode,
    min_cycle: i64,
    question_ids: &[String],
    seen_at: &str,
) -> Result<usize> {
    if !mode.writes_coverage() {
        return Ok(0);
    }
    if min_cycle < 0 {
        return Err(CoreError::InvalidData(format!(
            "coverage cycle cannot be negative: {min_cycle}"
        )));
    }
    if question_ids.is_empty() {
        return Ok(0);
    }

    // Callers that need an atomic batch (submit/practice-check) wrap this in
    // their own transaction; rusqlite transactions cannot be nested.
    let next_cycle = min_cycle + 1;
    let mut written = 0;
    {
        let mut statement = conn.prepare(
            "INSERT INTO coverage
                (mode, question_id, seen_count, cycle, first_seen_at, last_seen_at)
             VALUES (?1, ?2, 1, ?3, ?4, ?4)
             ON CONFLICT(mode, question_id) DO UPDATE SET
                seen_count = seen_count + 1,
                cycle = MAX(cycle, excluded.cycle),
                first_seen_at = COALESCE(first_seen_at, excluded.first_seen_at),
                last_seen_at = excluded.last_seen_at",
        )?;
        for question_id in question_ids {
            written +=
                statement.execute(params![mode.as_str(), question_id, next_cycle, seen_at])?;
        }
    }
    Ok(written)
}

/// Reset a mode/scope onto a fresh exposure pass without deleting history.
///
/// Existing rows are advanced to `max(cycle) + 1`. Unseen questions have no
/// row and therefore stay at effective cycle 0, so they are still selected
/// before repeats. `seen_count`, `first_seen_at` and `last_seen_at` are kept.
pub fn reset_coverage(conn: &Connection, mode: Mode, scope: &Scope) -> Result<usize> {
    if !mode.writes_coverage() {
        return Ok(0);
    }
    let eligibility = eligibility_for(mode);
    let ids = eligible_question_ids(conn, scope, eligibility)?;
    if ids.is_empty() {
        return Ok(0);
    }

    let transaction = conn.unchecked_transaction()?;
    let mut max_cycle = 0_i64;
    for chunk in ids.chunks(400) {
        let placeholders = placeholders(chunk.len(), 1);
        let sql = format!(
            "SELECT COALESCE(MAX(cycle), 0) FROM coverage
             WHERE mode = ?1 AND question_id IN ({placeholders})"
        );
        let mut values: Vec<rusqlite::types::Value> =
            vec![rusqlite::types::Value::Text(mode.as_str().to_string())];
        values.extend(chunk.iter().map(|id| id.clone().into()));
        let current: i64 =
            transaction.query_row(&sql, params_from_iter(values.iter()), |row| row.get(0))?;
        max_cycle = max_cycle.max(current);
    }

    let next_cycle = max_cycle + 1;
    let mut updated = 0;
    for chunk in ids.chunks(400) {
        let placeholders = placeholders(chunk.len(), 2);
        let sql = format!(
            "UPDATE coverage SET cycle = ?1
             WHERE mode = ?2 AND question_id IN ({placeholders})"
        );
        let mut values: Vec<rusqlite::types::Value> = vec![
            rusqlite::types::Value::Integer(next_cycle),
            rusqlite::types::Value::Text(mode.as_str().to_string()),
        ];
        values.extend(chunk.iter().map(|id| id.clone().into()));
        updated += transaction.execute(&sql, params_from_iter(values.iter()))?;
    }
    transaction.commit()?;
    Ok(updated)
}

pub fn coverage_rows(conn: &Connection, mode: Mode) -> Result<Vec<CoverageRow>> {
    let mut statement = conn.prepare(
        "SELECT question_id, seen_count, cycle, first_seen_at, last_seen_at
         FROM coverage WHERE mode = ?1 ORDER BY question_id",
    )?;
    let rows = statement.query_map([mode.as_str()], |row| {
        Ok(CoverageRow {
            question_id: row.get(0)?,
            seen_count: row.get(1)?,
            cycle: row.get(2)?,
            first_seen_at: row.get(3)?,
            last_seen_at: row.get(4)?,
        })
    })?;
    let mut coverage = Vec::new();
    for row in rows {
        coverage.push(row?);
    }
    Ok(coverage)
}

pub fn progress(
    conn: &Connection,
    mode: Mode,
    scope: &Scope,
    eligibility: Eligibility,
) -> Result<CoverageProgress> {
    let eligible = eligible_questions(conn, scope, eligibility)?;
    let rows: HashMap<String, CoverageRow> = coverage_rows(conn, mode)?
        .into_iter()
        .map(|row| (row.question_id.clone(), row))
        .collect();

    let mut total = 0_usize;
    let mut seen = 0_usize;
    let mut min_cycle = 0_i64;
    let mut max_cycle = 0_i64;
    let mut chapter_map: HashMap<String, ChapterProgress> = HashMap::new();

    for question in &eligible {
        total += 1;
        let row = rows.get(&question.id);
        let cycle = row.map(|row| row.cycle).unwrap_or(0);
        let was_seen = row.is_some_and(|row| row.seen_count > 0);
        if was_seen {
            seen += 1;
        }
        if total == 1 {
            min_cycle = cycle;
        } else {
            min_cycle = min_cycle.min(cycle);
        }
        max_cycle = max_cycle.max(cycle);

        let chapter_id = question
            .chapter_id
            .clone()
            .unwrap_or_else(|| "unassigned".to_string());
        let chapter = chapter_map
            .entry(chapter_id.clone())
            .or_insert_with(|| ChapterProgress {
                chapter_id,
                chapter_name: question.chapter_name.clone(),
                total: 0,
                seen: 0,
                unseen: 0,
                min_cycle: cycle,
                max_cycle: cycle,
            });
        chapter.total += 1;
        if was_seen {
            chapter.seen += 1;
        } else {
            chapter.unseen += 1;
        }
        chapter.min_cycle = chapter.min_cycle.min(cycle);
        chapter.max_cycle = chapter.max_cycle.max(cycle);
    }

    let mut chapters: Vec<ChapterProgress> = chapter_map.into_values().collect();
    chapters.sort_by(|left, right| left.chapter_id.cmp(&right.chapter_id));

    Ok(CoverageProgress {
        mode,
        total,
        seen,
        unseen: total - seen,
        percent: if total == 0 {
            0.0
        } else {
            (seen as f64 / total as f64) * 100.0
        },
        min_cycle,
        max_cycle,
        chapters,
    })
}

fn eligibility_for(mode: Mode) -> Eligibility {
    if mode == Mode::Practice {
        Eligibility::Practice
    } else {
        Eligibility::Test
    }
}

fn placeholders(count: usize, offset: usize) -> String {
    (0..count)
        .map(|index| format!("?{}", index + offset + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Questions reserved by active attempts in the same mode.
pub fn reserved_question_ids(conn: &Connection, mode: Mode) -> Result<HashSet<String>> {
    if !mode.uses_reservations() {
        return Ok(HashSet::new());
    }
    let mut statement = conn.prepare(
        "SELECT aq.question_id
         FROM attempt_questions aq
         JOIN attempts a ON a.id = aq.attempt_id
         WHERE a.status = 'active' AND a.mode = ?1",
    )?;
    let rows = statement.query_map([mode.as_str()], |row| row.get::<_, String>(0))?;
    let mut reserved = HashSet::new();
    for row in rows {
        reserved.insert(row?);
    }
    Ok(reserved)
}

/// Reserve questions for an active attempt. Positions are assigned in order.
pub fn reserve_questions(
    conn: &Connection,
    attempt_id: &str,
    question_ids: &[String],
) -> Result<usize> {
    let attempt: Option<(String, String)> = conn
        .query_row(
            "SELECT mode, status FROM attempts WHERE id = ?1",
            [attempt_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((mode_text, status)) = attempt else {
        return Err(CoreError::InvalidData(format!(
            "attempt not found: {attempt_id}"
        )));
    };
    if status != "active" {
        return Err(CoreError::InvalidData(format!(
            "attempt is not active: {attempt_id}"
        )));
    }
    let mode = Mode::from_str(&mode_text)?;
    if !mode.uses_reservations() {
        return Ok(0);
    }
    if question_ids.is_empty() {
        return Ok(0);
    }

    let placeholders = placeholders(question_ids.len(), 2);
    let conflict_sql = format!(
        "SELECT COUNT(*)
         FROM attempt_questions aq
         JOIN attempts a ON a.id = aq.attempt_id
         WHERE a.status = 'active'
           AND a.mode = ?1
           AND aq.attempt_id <> ?2
           AND aq.question_id IN ({placeholders})"
    );
    let mut values: Vec<rusqlite::types::Value> = vec![
        rusqlite::types::Value::Text(mode.as_str().to_string()),
        rusqlite::types::Value::Text(attempt_id.to_string()),
    ];
    values.extend(
        question_ids
            .iter()
            .map(|id| rusqlite::types::Value::Text(id.clone())),
    );
    let conflicts: i64 = conn.query_row(&conflict_sql, params_from_iter(values.iter()), |row| {
        row.get(0)
    })?;
    if conflicts > 0 {
        return Err(CoreError::InvalidData(format!(
            "{} question(s) are already reserved in {mode} mode",
            conflicts
        )));
    }

    let mut statement = conn.prepare(
        "INSERT INTO attempt_questions (attempt_id, question_id, position)
         VALUES (?1, ?2, ?3)",
    )?;
    for (index, question_id) in question_ids.iter().enumerate() {
        statement.execute(params![attempt_id, question_id, index as i64 + 1])?;
    }
    Ok(question_ids.len())
}

/// Release reservations when an attempt is discarded or abandoned.
pub fn release_attempt(conn: &Connection, attempt_id: &str) -> Result<bool> {
    let status: Option<String> = conn
        .query_row(
            "SELECT status FROM attempts WHERE id = ?1",
            [attempt_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(status) = status else {
        return Err(CoreError::InvalidData(format!(
            "attempt not found: {attempt_id}"
        )));
    };
    if status != "active" {
        return Ok(false);
    }

    conn.execute("DELETE FROM attempts WHERE id = ?1", [attempt_id])?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode::QuestionType;
    use crate::test_support::{add_active_attempt, add_coverage, add_question, fixture, scope};

    #[test]
    fn record_advances_cycle_and_keeps_first_seen() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        let ids = vec!["phy:mechanics:001".to_string()];

        assert_eq!(
            record_selected(&conn, Mode::Mini, 0, &ids, "2026-01-01 10:00:00").unwrap(),
            1
        );
        let rows = coverage_rows(&conn, Mode::Mini).unwrap();
        assert_eq!(rows[0].cycle, 1);
        assert_eq!(rows[0].seen_count, 1);
        assert_eq!(
            rows[0].first_seen_at.as_deref(),
            Some("2026-01-01 10:00:00")
        );

        record_selected(&conn, Mode::Mini, 1, &ids, "2026-01-02 10:00:00").unwrap();
        let rows = coverage_rows(&conn, Mode::Mini).unwrap();
        assert_eq!(rows[0].cycle, 2);
        assert_eq!(rows[0].seen_count, 2);
        assert_eq!(
            rows[0].first_seen_at.as_deref(),
            Some("2026-01-01 10:00:00")
        );
        assert_eq!(rows[0].last_seen_at.as_deref(), Some("2026-01-02 10:00:00"));
    }

    #[test]
    fn revision_never_writes_coverage() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        let ids = vec!["phy:mechanics:001".to_string()];

        assert_eq!(
            record_selected(&conn, Mode::Revision, 0, &ids, "2026-01-01 10:00:00").unwrap(),
            0
        );
        assert!(coverage_rows(&conn, Mode::Revision).unwrap().is_empty());
        assert_eq!(
            reset_coverage(&conn, Mode::Revision, &scope(&["phy:mechanics"])).unwrap(),
            0
        );
    }

    #[test]
    fn reset_advances_rows_without_deleting_history() {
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
        add_coverage(
            &conn,
            "mini",
            "phy:mechanics:001",
            1,
            3,
            "2026-01-01 10:00:00",
        );

        assert_eq!(
            reset_coverage(&conn, Mode::Mini, &scope(&["phy:mechanics"])).unwrap(),
            1
        );
        let rows = coverage_rows(&conn, Mode::Mini).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cycle, 2);
        assert_eq!(rows[0].seen_count, 3);
        assert_eq!(
            rows[0].first_seen_at.as_deref(),
            Some("2026-01-01 10:00:00")
        );
        assert_eq!(rows[0].last_seen_at.as_deref(), Some("2026-01-01 10:00:00"));

        assert_eq!(
            reset_coverage(&conn, Mode::Mini, &scope(&["phy:mechanics"])).unwrap(),
            1
        );
        assert_eq!(coverage_rows(&conn, Mode::Mini).unwrap()[0].cycle, 3);
    }

    #[test]
    fn reset_is_isolated_per_mode() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        add_coverage(
            &conn,
            "mini",
            "phy:mechanics:001",
            1,
            1,
            "2026-01-01 10:00:00",
        );
        add_coverage(
            &conn,
            "chapter",
            "phy:mechanics:001",
            4,
            2,
            "2026-01-02 10:00:00",
        );

        reset_coverage(&conn, Mode::Mini, &scope(&["phy:mechanics"])).unwrap();
        assert_eq!(coverage_rows(&conn, Mode::Mini).unwrap()[0].cycle, 2);
        assert_eq!(coverage_rows(&conn, Mode::Chapter).unwrap()[0].cycle, 4);
    }

    #[test]
    fn progress_reports_seen_and_unseen_by_chapter() {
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
        add_question(
            &conn,
            "phy:optics:001",
            "phy:optics",
            QuestionType::Mcq,
            "phy:col2020",
            3,
        );
        add_coverage(
            &conn,
            "mini",
            "phy:mechanics:001",
            1,
            1,
            "2026-01-01 10:00:00",
        );

        let progress = progress(
            &conn,
            Mode::Mini,
            &scope(&["phy:mechanics", "phy:optics"]),
            Eligibility::Test,
        )
        .unwrap();
        assert_eq!(progress.total, 3);
        assert_eq!(progress.seen, 1);
        assert_eq!(progress.unseen, 2);
        assert!((progress.percent - 33.333).abs() < 0.01);
        assert_eq!(progress.chapters.len(), 2);
        let mechanics = progress
            .chapters
            .iter()
            .find(|chapter| chapter.chapter_id == "phy:mechanics")
            .unwrap();
        assert_eq!(
            (mechanics.total, mechanics.seen, mechanics.unseen),
            (2, 1, 1)
        );
        assert_eq!(mechanics.min_cycle, 0);
        assert_eq!(mechanics.max_cycle, 1);
        assert_eq!(progress.max_cycle, 1);
    }

    #[test]
    fn reservations_exclude_and_release() {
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
        add_active_attempt(&conn, "attempt-1", "mini");

        assert_eq!(
            reserve_questions(&conn, "attempt-1", &["phy:mechanics:001".to_string()]).unwrap(),
            1
        );
        let reserved = reserved_question_ids(&conn, Mode::Mini).unwrap();
        assert!(reserved.contains("phy:mechanics:001"));
        assert!(!reserved.contains("phy:mechanics:002"));

        assert!(release_attempt(&conn, "attempt-1").unwrap());
        assert!(reserved_question_ids(&conn, Mode::Mini).unwrap().is_empty());
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM attempts WHERE id = 'attempt-1')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!exists);
        assert!(release_attempt(&conn, "attempt-1").is_err());
    }

    #[test]
    fn reservation_conflict_is_rejected() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        add_active_attempt(&conn, "attempt-1", "mini");
        add_active_attempt(&conn, "attempt-2", "mini");
        reserve_questions(&conn, "attempt-1", &["phy:mechanics:001".to_string()]).unwrap();

        let error =
            reserve_questions(&conn, "attempt-2", &["phy:mechanics:001".to_string()]).unwrap_err();
        assert!(matches!(error, CoreError::InvalidData(_)));
        assert!(error.to_string().contains("already reserved"));
    }

    #[test]
    fn practice_mode_uses_practice_eligibility_for_progress() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        conn.execute(
            "UPDATE questions SET test_eligible = 0, practice_eligible = 1 WHERE id = 'phy:mechanics:001'",
            [],
        )
        .unwrap();

        let test_progress = progress(
            &conn,
            Mode::Mini,
            &scope(&["phy:mechanics"]),
            Eligibility::Test,
        )
        .unwrap();
        let practice_progress = progress(
            &conn,
            Mode::Practice,
            &scope(&["phy:mechanics"]),
            Eligibility::Practice,
        )
        .unwrap();
        assert_eq!(test_progress.total, 0);
        assert_eq!(practice_progress.total, 1);
    }
}
