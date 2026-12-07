use rusqlite::{Connection, params};
use serde::Serialize;

use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterEntry {
    pub id: String,
    pub subject_id: String,
    pub name: String,
    pub slug: String,
    pub class_level: Option<i64>,
    pub sort_order: i64,
    pub is_removed: bool,
    pub question_count: i64,
    pub test_eligible_count: i64,
    pub practice_eligible_count: i64,
}

pub fn chapters(conn: &Connection, subject_id: Option<&str>) -> Result<Vec<ChapterEntry>> {
    let sql = match subject_id {
        Some(_) => {
            "SELECT ch.id, ch.subject_id, ch.name, ch.slug, ch.class_level,
                    ch.sort_order, ch.is_removed,
                    COUNT(q.id),
                    COALESCE(SUM(CASE WHEN q.test_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN q.practice_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0)
             FROM chapters ch
             LEFT JOIN questions q ON q.chapter_id = ch.id
             WHERE ch.subject_id = ?1
             GROUP BY ch.id
             ORDER BY ch.sort_order, ch.name"
        }
        None => {
            "SELECT ch.id, ch.subject_id, ch.name, ch.slug, ch.class_level,
                    ch.sort_order, ch.is_removed,
                    COUNT(q.id),
                    COALESCE(SUM(CASE WHEN q.test_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN q.practice_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0)
             FROM chapters ch
             LEFT JOIN questions q ON q.chapter_id = ch.id
             GROUP BY ch.id
             ORDER BY ch.sort_order, ch.name"
        }
    };
    let mut statement = conn.prepare(sql)?;
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<ChapterEntry> {
        Ok(ChapterEntry {
            id: row.get(0)?,
            subject_id: row.get(1)?,
            name: row.get(2)?,
            slug: row.get(3)?,
            class_level: row.get(4)?,
            sort_order: row.get(5)?,
            is_removed: row.get(6)?,
            question_count: row.get(7)?,
            test_eligible_count: row.get(8)?,
            practice_eligible_count: row.get(9)?,
        })
    };
    let mut entries = Vec::new();
    match subject_id {
        Some(subject_id) => {
            let rows = statement.query_map([subject_id], map_row)?;
            for row in rows {
                entries.push(row?);
            }
        }
        None => {
            let rows = statement.query_map(params![], map_row)?;
            for row in rows {
                entries.push(row?);
            }
        }
    }
    Ok(entries)
}

/// Chapters that contain explicitly Rank-Booster-tagged user questions.
pub fn rank_chapters(conn: &Connection) -> Result<Vec<ChapterEntry>> {
    let mut statement = conn.prepare(
        "SELECT ch.id, ch.subject_id, ch.name, ch.slug, ch.class_level,
                ch.sort_order, ch.is_removed, COUNT(q.id),
                COALESCE(SUM(CASE WHEN q.test_eligible = 1 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN q.practice_eligible = 1 THEN 1 ELSE 0 END), 0)
         FROM question_modes qm
         JOIN questions q ON q.id = qm.question_id
         JOIN chapters ch ON ch.id = q.chapter_id
         WHERE qm.mode = 'rank_booster'
         GROUP BY ch.id
         ORDER BY ch.sort_order, ch.name",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ChapterEntry {
            id: row.get(0)?,
            subject_id: row.get(1)?,
            name: row.get(2)?,
            slug: row.get(3)?,
            class_level: row.get(4)?,
            sort_order: row.get(5)?,
            is_removed: row.get(6)?,
            question_count: row.get(7)?,
            test_eligible_count: row.get(8)?,
            practice_eligible_count: row.get(9)?,
        })
    })?;
    let mut chapters = Vec::new();
    for row in rows {
        chapters.push(row?);
    }
    Ok(chapters)
}
