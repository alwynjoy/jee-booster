use rusqlite::Connection;
use serde::Serialize;

use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectOverview {
    pub id: String,
    pub code: String,
    pub name: String,
    pub is_active: bool,
    pub question_count: i64,
    pub chapter_count: i64,
    pub installed: bool,
}

/// Subject list and live counts from the local database.
///
/// New subjects appear automatically when their content pack inserts rows in
/// `subjects`, `chapters` and `questions`.
pub fn subjects_overview(conn: &Connection) -> Result<Vec<SubjectOverview>> {
    let mut statement = conn.prepare(
        "SELECT s.id, s.code, s.name, s.is_active,
                (SELECT COUNT(*) FROM questions q
                 WHERE q.subject_id = s.id AND q.status = 'active'),
                (SELECT COUNT(*) FROM chapters ch
                 WHERE ch.subject_id = s.id AND ch.is_removed = 0)
         FROM subjects s
         ORDER BY s.sort_order, s.name",
    )?;
    let rows = statement.query_map([], |row| {
        let question_count: i64 = row.get(4)?;
        Ok(SubjectOverview {
            id: row.get(0)?,
            code: row.get(1)?,
            name: row.get(2)?,
            is_active: row.get(3)?,
            question_count,
            chapter_count: row.get(5)?,
            installed: question_count > 0,
        })
    })?;
    let mut subjects = Vec::new();
    for row in rows {
        subjects.push(row?);
    }
    Ok(subjects)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode::QuestionType;
    use crate::test_support::{add_question, fixture};

    #[test]
    fn subject_counts_follow_actual_rows() {
        let conn = fixture();
        add_question(
            &conn,
            "phy:mechanics:001",
            "phy:mechanics",
            QuestionType::Mcq,
            "phy:col2020",
            1,
        );
        let subjects = subjects_overview(&conn).unwrap();
        let physics = subjects.iter().find(|subject| subject.id == "phy").unwrap();
        assert_eq!(physics.question_count, 1);
        assert_eq!(
            physics.chapter_count, 2,
            "fixture has two non-removed chapters"
        );
        assert!(physics.installed);

        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('math', 'mathematics', 'Mathematics')",
            [],
        )
        .unwrap();
        let subjects = subjects_overview(&conn).unwrap();
        let maths = subjects
            .iter()
            .find(|subject| subject.id == "math")
            .unwrap();
        assert_eq!(maths.question_count, 0);
        assert!(!maths.installed);
    }
}
