use rusqlite::{Connection, params};
use serde::Serialize;

use crate::Result;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionEntry {
    pub id: String,
    pub subject_id: String,
    pub title: String,
    pub kind: String,
    pub year: Option<i64>,
    pub question_count: i64,
    pub test_eligible_count: i64,
}

pub fn collections(conn: &Connection, subject_id: Option<&str>) -> Result<Vec<CollectionEntry>> {
    let sql = match subject_id {
        Some(_) => {
            "SELECT c.id, c.subject_id, c.title, c.kind, c.year,
                    COUNT(q.id),
                    COALESCE(SUM(CASE WHEN q.test_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0)
             FROM collections c
             LEFT JOIN questions q ON q.collection_id = c.id
             WHERE c.subject_id = ?1
             GROUP BY c.id
             ORDER BY c.year DESC, c.title"
        }
        None => {
            "SELECT c.id, c.subject_id, c.title, c.kind, c.year,
                    COUNT(q.id),
                    COALESCE(SUM(CASE WHEN q.test_eligible = 1
                        AND q.status = 'active' AND q.duplicate_of IS NULL
                        THEN 1 ELSE 0 END), 0)
             FROM collections c
             LEFT JOIN questions q ON q.collection_id = c.id
             GROUP BY c.id
             ORDER BY c.year DESC, c.title"
        }
    };
    let mut statement = conn.prepare(sql)?;
    let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<CollectionEntry> {
        Ok(CollectionEntry {
            id: row.get(0)?,
            subject_id: row.get(1)?,
            title: row.get(2)?,
            kind: row.get(3)?,
            year: row.get(4)?,
            question_count: row.get(5)?,
            test_eligible_count: row.get(6)?,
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
