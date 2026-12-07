use rusqlite::{Connection, params};
use serde::Serialize;

use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeakChapter {
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub subject_id: String,
    pub total: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub unattempted: usize,
    pub accuracy: f64,
    pub mistakes: i64,
}

/// Chapters ranked by attempted-answer accuracy from submitted papers.
pub fn weak_chapters(
    conn: &Connection,
    subject_id: Option<&str>,
    limit: usize,
) -> Result<Vec<WeakChapter>> {
    let mut sql = String::from(
        "SELECT q.subject_id, q.chapter_id, ch.name,
                COUNT(*) AS total,
                COALESCE(SUM(CASE WHEN aq.correct_at_time = 1 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN aq.correct_at_time = 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN aq.correct_at_time IS NULL THEN 1 ELSE 0 END), 0),
                COALESCE((
                    SELECT SUM(mh.wrong_count)
                    FROM mistake_history mh
                    JOIN questions mq ON mq.id = mh.question_id
                    WHERE mq.chapter_id = q.chapter_id
                ), 0) AS mistakes
         FROM attempt_questions aq
         JOIN attempts a ON a.id = aq.attempt_id AND a.status = 'submitted'
         JOIN questions q ON q.id = aq.question_id
         LEFT JOIN chapters ch ON ch.id = q.chapter_id",
    );
    if subject_id.is_some() {
        sql.push_str(" WHERE q.subject_id = ?1");
    }
    sql.push_str(
        " GROUP BY q.subject_id, q.chapter_id, ch.name
          HAVING SUM(CASE WHEN aq.correct_at_time IS NOT NULL THEN 1 ELSE 0 END) > 0
          ORDER BY (CAST(SUM(CASE WHEN aq.correct_at_time = 1 THEN 1 ELSE 0 END) AS REAL)
                    / SUM(CASE WHEN aq.correct_at_time IS NOT NULL THEN 1 ELSE 0 END)) ASC,
                   total DESC
          LIMIT ?",
    );

    let limit = limit.clamp(1, 100) as i64;
    let mut statement = conn.prepare(&sql)?;
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<WeakChapter> {
        let correct: i64 = row.get(4)?;
        let incorrect: i64 = row.get(5)?;
        let attempted = correct + incorrect;
        Ok(WeakChapter {
            subject_id: row.get(0)?,
            chapter_id: row.get(1)?,
            chapter_name: row.get(2)?,
            total: row.get::<_, i64>(3)? as usize,
            correct: correct as usize,
            incorrect: incorrect as usize,
            unattempted: row.get::<_, i64>(6)? as usize,
            accuracy: if attempted == 0 {
                0.0
            } else {
                correct as f64 / attempted as f64 * 100.0
            },
            mistakes: row.get(7)?,
        })
    };
    let mut chapters = Vec::new();
    match subject_id {
        Some(subject) => {
            let rows = statement.query_map(params![subject, limit], map_row)?;
            for row in rows {
                chapters.push(row?);
            }
        }
        None => {
            let rows = statement.query_map(params![limit], map_row)?;
            for row in rows {
                chapters.push(row?);
            }
        }
    }
    Ok(chapters)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attempts::{
        CreateTestRequest, MarkingScheme, TestConfig, create_test, save_response, submit_attempt,
    };
    use crate::mode::QuestionType;
    use crate::selection::{ChapterAllocation, SelectionRequest};
    use crate::test_support::{add_options, add_question, fixture, scope};

    #[test]
    fn weak_chapters_are_ranked_by_accuracy() {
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
        add_question(
            &conn,
            "phy:optics:001",
            "phy:optics",
            QuestionType::Mcq,
            "phy:col2020",
            2,
        );
        add_options(&conn, "phy:optics:001", &["A"]);
        let assets = tempfile::tempdir().unwrap();
        let request = CreateTestRequest {
            selection: SelectionRequest {
                mode: crate::mode::Mode::Mini,
                scope: scope(&["phy:mechanics", "phy:optics"]),
                eligibility: crate::scope::Eligibility::Test,
                count: 2,
                allocation: ChapterAllocation::Equal,
                type_mix: None,
                seed: 1,
            },
            config: TestConfig {
                duration_sec: None,
                marking: MarkingScheme::jee(),
            },
        };
        let exam = create_test(&conn, &request, "2026-01-01 10:00:00", assets.path()).unwrap();
        for question in &exam.questions {
            save_response(
                &conn,
                &exam.id,
                &question.id,
                Some(serde_json::json!("B")),
                "2026-01-01 10:01:00",
            )
            .unwrap();
        }
        submit_attempt(&conn, &exam.id, "2026-01-01 10:02:00").unwrap();
        let chapters = weak_chapters(&conn, Some("phy"), 10).unwrap();
        assert_eq!(chapters.len(), 2);
        assert!(chapters[0].accuracy <= chapters[1].accuracy);
        assert!(
            chapters
                .iter()
                .any(|chapter| chapter.chapter_id.as_deref() == Some("phy:optics"))
        );
    }
}
