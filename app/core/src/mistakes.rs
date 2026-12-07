use rusqlite::{Connection, params};
use serde::Serialize;

use crate::error::{CoreError, Result};
use crate::mode::QuestionType;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeEntry {
    pub question_id: String,
    pub wrong_count: i64,
    pub last_wrong_at: Option<String>,
    pub stem_md: String,
    pub q_type: QuestionType,
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub source_title: Option<String>,
    pub year: Option<i64>,
    pub qno: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkEntry {
    pub question_id: String,
    pub created_at: String,
    pub stem_md: String,
    pub q_type: QuestionType,
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub source_title: Option<String>,
    pub year: Option<i64>,
    pub qno: Option<i64>,
}

type MistakeRow = (
    String,
    i64,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

type BookmarkRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

pub fn list_mistakes(conn: &Connection, subject_id: Option<&str>) -> Result<Vec<MistakeEntry>> {
    let mut sql = String::from(
        "SELECT mh.question_id, mh.wrong_count, mh.last_wrong_at, q.stem_md, q.type,
                q.chapter_id, ch.name, c.title, c.year, q.qno
         FROM mistake_history mh
         JOIN questions q ON q.id = mh.question_id
         LEFT JOIN chapters ch ON ch.id = q.chapter_id
         LEFT JOIN collections c ON c.id = q.collection_id",
    );
    if subject_id.is_some() {
        sql.push_str(" WHERE q.subject_id = ?1");
    }
    sql.push_str(" ORDER BY mh.wrong_count DESC, mh.last_wrong_at DESC, mh.question_id");

    let mut statement = conn.prepare(&sql)?;
    let mut rows = Vec::new();
    let mut collect = |result: rusqlite::Result<MistakeRow>| -> Result<()> {
        let (
            question_id,
            wrong_count,
            last_wrong_at,
            stem_md,
            q_type,
            chapter_id,
            chapter_name,
            source_title,
            year,
            qno,
        ) = result?;
        rows.push(MistakeEntry {
            question_id,
            wrong_count,
            last_wrong_at,
            stem_md,
            q_type: q_type.parse()?,
            chapter_id,
            chapter_name,
            source_title,
            year,
            qno,
        });
        Ok(())
    };

    if let Some(subject) = subject_id {
        let mapped = statement.query_map([subject], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
                row.get(9)?,
            ))
        })?;
        for row in mapped {
            collect(row)?;
        }
    } else {
        let mapped = statement.query_map(params![], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
                row.get(9)?,
            ))
        })?;
        for row in mapped {
            collect(row)?;
        }
    }
    Ok(rows)
}

pub fn list_bookmarks(conn: &Connection, subject_id: Option<&str>) -> Result<Vec<BookmarkEntry>> {
    let mut sql = String::from(
        "SELECT b.question_id, b.created_at, q.stem_md, q.type,
                q.chapter_id, ch.name, c.title, c.year, q.qno
         FROM bookmarks b
         JOIN questions q ON q.id = b.question_id
         LEFT JOIN chapters ch ON ch.id = q.chapter_id
         LEFT JOIN collections c ON c.id = q.collection_id",
    );
    if subject_id.is_some() {
        sql.push_str(" WHERE q.subject_id = ?1");
    }
    sql.push_str(" ORDER BY b.created_at DESC, b.question_id");

    let mut statement = conn.prepare(&sql)?;
    let mut rows = Vec::new();
    let mut collect = |result: rusqlite::Result<BookmarkRow>| -> Result<()> {
        let (
            question_id,
            created_at,
            stem_md,
            q_type,
            chapter_id,
            chapter_name,
            source_title,
            year,
            qno,
        ) = result?;
        rows.push(BookmarkEntry {
            question_id,
            created_at,
            stem_md,
            q_type: q_type.parse()?,
            chapter_id,
            chapter_name,
            source_title,
            year,
            qno,
        });
        Ok(())
    };

    if let Some(subject) = subject_id {
        let mapped = statement.query_map([subject], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
            ))
        })?;
        for row in mapped {
            collect(row)?;
        }
    } else {
        let mapped = statement.query_map(params![], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
            ))
        })?;
        for row in mapped {
            collect(row)?;
        }
    }
    Ok(rows)
}

pub fn set_bookmark(conn: &Connection, question_id: &str, bookmarked: bool) -> Result<bool> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM questions WHERE id = ?1)",
        [question_id],
        |row| row.get(0),
    )?;
    if !exists {
        return Err(CoreError::InvalidData(format!(
            "question not found: {question_id}"
        )));
    }
    if bookmarked {
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (question_id) VALUES (?1)",
            [question_id],
        )?;
    } else {
        conn.execute(
            "DELETE FROM bookmarks WHERE question_id = ?1",
            [question_id],
        )?;
    }
    Ok(bookmarked)
}

pub fn revision_question_ids(conn: &Connection, source: &str) -> Result<Vec<String>> {
    let sql = match source {
        "mistakes" => {
            "SELECT question_id FROM mistake_history ORDER BY last_wrong_at DESC, question_id"
        }
        "bookmarks" => "SELECT question_id FROM bookmarks ORDER BY created_at DESC, question_id",
        _ => {
            return Err(CoreError::InvalidData(format!(
                "revision source must be mistakes or bookmarks: {source}"
            )));
        }
    };
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map(params![], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(row?);
    }
    Ok(ids)
}
