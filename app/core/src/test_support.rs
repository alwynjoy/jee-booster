use rusqlite::{Connection, params};

use crate::db::open_in_memory;
use crate::mode::QuestionType;

/// Minimal content fixture: one subject, three chapters and two collections.
///
/// `phy:removed` is marked as a removed chapter. Tests add their own questions.
pub(crate) fn fixture() -> Connection {
    let conn = open_in_memory().expect("in-memory database");
    conn.execute(
        "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
        [],
    )
    .unwrap();
    for (id, name, slug, removed) in [
        ("phy:mechanics", "Mechanics", "mechanics", 0),
        ("phy:optics", "Optics", "optics", 0),
        ("phy:removed", "Removed Topic", "removed", 1),
    ] {
        conn.execute(
            "INSERT INTO chapters (id, subject_id, name, slug, is_removed)
             VALUES (?1, 'phy', ?2, ?3, ?4)",
            params![id, name, slug, removed],
        )
        .unwrap();
    }
    for (id, year, title) in [
        ("phy:col2020", 2020, "JEE Main 2020"),
        ("phy:col2021", 2021, "JEE Main 2021"),
    ] {
        conn.execute(
            "INSERT INTO collections (id, subject_id, exam, year, title, kind)
             VALUES (?1, 'phy', 'JEE Main', ?2, ?3, 'yearly')",
            params![id, year, title],
        )
        .unwrap();
    }
    conn
}

/// Add an eligible question with a valid answer row.
pub(crate) fn add_question(
    conn: &Connection,
    id: &str,
    chapter_id: &str,
    q_type: QuestionType,
    collection_id: &str,
    qno: i64,
) {
    conn.execute(
        "INSERT INTO questions
            (id, subject_id, chapter_id, collection_id, qno, type, stem_md,
             test_eligible, practice_eligible)
         VALUES (?1, 'phy', ?2, ?3, ?4, ?5, ?6, 1, 1)",
        params![
            id,
            chapter_id,
            collection_id,
            qno,
            q_type.as_str(),
            format!("Question {id}")
        ],
    )
    .unwrap();
    let (kind, text_value, exact_value) = match q_type {
        QuestionType::Numerical => ("exact", None, Some("1".to_string())),
        QuestionType::Mcq | QuestionType::Msq => ("text", Some("B".to_string()), None),
    };
    conn.execute(
        "INSERT INTO question_answers
            (question_id, kind, exact_value, text_value)
         VALUES (?1, ?2, ?3, ?4)",
        params![id, kind, exact_value, text_value],
    )
    .unwrap();
}

pub(crate) fn add_options(conn: &Connection, id: &str, correct: &[&str]) {
    for (index, label) in ["A", "B", "C", "D"].iter().enumerate() {
        conn.execute(
            "INSERT INTO question_options
                (question_id, label, text_md, is_correct, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                label,
                format!("Option {label}"),
                correct.contains(label) as i32,
                index as i32
            ],
        )
        .unwrap();
    }
}

pub(crate) fn set_eligibility(conn: &Connection, id: &str, test: bool, practice: bool) {
    conn.execute(
        "UPDATE questions SET test_eligible = ?2, practice_eligible = ?3 WHERE id = ?1",
        params![id, test as i32, practice as i32],
    )
    .unwrap();
}

pub(crate) fn set_duplicate_of(conn: &Connection, id: &str, canonical: &str) {
    conn.execute(
        "UPDATE questions SET duplicate_of = ?2 WHERE id = ?1",
        params![id, canonical],
    )
    .unwrap();
}

pub(crate) fn set_cluster(conn: &Connection, id: &str, cluster: &str) {
    conn.execute(
        "UPDATE questions SET duplicate_cluster_id = ?2 WHERE id = ?1",
        params![id, cluster],
    )
    .unwrap();
}

pub(crate) fn add_coverage(
    conn: &Connection,
    mode: &str,
    question_id: &str,
    cycle: i64,
    seen_count: i64,
    seen_at: &str,
) {
    conn.execute(
        "INSERT INTO coverage
            (mode, question_id, cycle, seen_count, first_seen_at, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![mode, question_id, cycle, seen_count, seen_at],
    )
    .unwrap();
}

pub(crate) fn add_active_attempt(conn: &Connection, id: &str, mode: &str) {
    conn.execute(
        "INSERT INTO attempts (id, mode, started_at, status)
         VALUES (?1, ?2, '2026-01-01 10:00:00', 'active')",
        params![id, mode],
    )
    .unwrap();
}

pub(crate) fn scope(chapters: &[&str]) -> crate::scope::Scope {
    crate::scope::Scope {
        subject_id: Some("phy".to_string()),
        chapters: chapters.iter().map(|id| (*id).to_string()).collect(),
        ..Default::default()
    }
}
