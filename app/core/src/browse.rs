use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::attempts::{AnswerView, ExamQuestion, answer_view, loaded_question};
use crate::error::{CoreError, Result};
use crate::mode::QuestionType;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BrowseFilter {
    pub search: Option<String>,
    pub subject_id: Option<String>,
    pub chapters: Vec<String>,
    pub collections: Vec<String>,
    pub years: Vec<i64>,
    pub types: Vec<QuestionType>,
    /// `Some(true)` = only figures, `Some(false)` = only text-only questions.
    pub figures: Option<bool>,
    pub include_duplicates: bool,
    pub include_removed: bool,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowseQuestion {
    pub id: String,
    pub stem_md: String,
    pub q_type: QuestionType,
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub source_title: Option<String>,
    pub year: Option<i64>,
    pub qno: Option<i64>,
    pub source_image: Option<String>,
    pub figure_count: i64,
    pub has_answer: bool,
    pub is_reported: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowsePage {
    pub items: Vec<BrowseQuestion>,
    pub total: usize,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionDetail {
    pub question: ExamQuestion,
    pub answer: Option<AnswerView>,
    pub solution_md: String,
    pub solution_url: Option<String>,
    pub is_reported: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportEntry {
    pub question_id: String,
    pub reason: String,
    pub created_at: String,
}

struct Filters {
    sql: String,
    params: Vec<Value>,
}

impl Filters {
    fn new() -> Self {
        Self {
            sql: String::new(),
            params: Vec::new(),
        }
    }

    fn placeholder(&mut self, value: Value) -> String {
        self.params.push(value);
        format!("?{}", self.params.len())
    }

    fn and(&mut self, clause: impl AsRef<str>) {
        self.sql.push_str(" AND ");
        self.sql.push_str(clause.as_ref());
    }

    fn text_list(&mut self, values: &[String]) -> String {
        values
            .iter()
            .map(|value| self.placeholder(Value::Text(value.clone())))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn int_list(&mut self, values: &[i64]) -> String {
        values
            .iter()
            .map(|value| self.placeholder(Value::Integer(*value)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn build_filters(filter: &BrowseFilter) -> Filters {
    let mut filters = Filters::new();

    if let Some(subject_id) = &filter.subject_id {
        let placeholder = filters.placeholder(Value::Text(subject_id.clone()));
        filters.and(format!("q.subject_id = {placeholder}"));
    }
    if !filter.chapters.is_empty() {
        let list = filters.text_list(&filter.chapters);
        filters.and(format!("q.chapter_id IN ({list})"));
    }
    if !filter.collections.is_empty() {
        let list = filters.text_list(&filter.collections);
        filters.and(format!("q.collection_id IN ({list})"));
    }
    if !filter.years.is_empty() {
        let list = filters.int_list(&filter.years);
        filters.and(format!(
            "q.collection_id IN (SELECT id FROM collections WHERE year IN ({list}))"
        ));
    }
    if !filter.types.is_empty() {
        let types: Vec<String> = filter
            .types
            .iter()
            .map(|q_type| q_type.as_str().to_string())
            .collect();
        let list = filters.text_list(&types);
        filters.and(format!("q.type IN ({list})"));
    }
    if let Some(search) = filter.search.as_ref().map(|value| value.trim())
        && !search.is_empty()
    {
        let pattern = format!("%{}%", search.to_lowercase());
        let stem = filters.placeholder(Value::Text(pattern.clone()));
        let chapter = filters.placeholder(Value::Text(pattern.clone()));
        let id = filters.placeholder(Value::Text(pattern));
        filters.and(format!(
            "(LOWER(q.stem_md) LIKE {stem}
              OR LOWER(COALESCE(ch.name, '')) LIKE {chapter}
              OR LOWER(q.id) LIKE {id})"
        ));
    }
    match filter.figures {
        Some(true) => {
            filters.and("EXISTS (SELECT 1 FROM question_figures f WHERE f.question_id = q.id)")
        }
        Some(false) => {
            filters.and("NOT EXISTS (SELECT 1 FROM question_figures f WHERE f.question_id = q.id)")
        }
        None => {}
    }
    if !filter.include_duplicates {
        filters.and("q.duplicate_of IS NULL");
    }
    if !filter.include_removed {
        filters.and(
            "NOT EXISTS (
                SELECT 1 FROM removed_topics rt
                WHERE rt.collection_id = q.collection_id AND rt.qno = q.qno
            )",
        );
        filters.and(
            "NOT EXISTS (
                SELECT 1 FROM chapters removed
                WHERE removed.id = q.chapter_id AND removed.is_removed = 1
            )",
        );
    }

    filters
}

pub fn browse_questions(conn: &Connection, filter: &BrowseFilter) -> Result<BrowsePage> {
    let filters = build_filters(filter);
    let limit = filter.limit.clamp(1, 100);
    let offset = filter.offset;

    let total_sql = format!(
        "SELECT COUNT(*)
         FROM questions q
         LEFT JOIN chapters ch ON ch.id = q.chapter_id
         WHERE q.status = 'active' {filters_sql}",
        filters_sql = filters.sql
    );
    let total: i64 =
        conn.query_row(&total_sql, params_from_iter(filters.params.iter()), |row| {
            row.get(0)
        })?;

    let sql = format!(
        "SELECT q.id, q.stem_md, q.type, q.chapter_id, ch.name, c.title, c.year, q.qno,
                q.source_image,
                (SELECT COUNT(*) FROM question_figures f WHERE f.question_id = q.id),
                EXISTS (SELECT 1 FROM question_answers a WHERE a.question_id = q.id),
                EXISTS (SELECT 1 FROM question_reports r WHERE r.question_id = q.id)
         FROM questions q
         LEFT JOIN chapters ch ON ch.id = q.chapter_id
         LEFT JOIN collections c ON c.id = q.collection_id
         WHERE q.status = 'active' {filters_sql}
         ORDER BY q.id
         LIMIT ?{limit_index} OFFSET ?{offset_index}",
        filters_sql = filters.sql,
        limit_index = filters.params.len() + 1,
        offset_index = filters.params.len() + 2
    );
    let mut values = filters.params;
    values.push(Value::Integer(limit as i64));
    values.push(Value::Integer(offset as i64));
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values.iter()), |row| {
        let type_text: String = row.get(2)?;
        let q_type = type_text.parse().map_err(|error: CoreError| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(BrowseQuestion {
            id: row.get(0)?,
            stem_md: row.get(1)?,
            q_type,
            chapter_id: row.get(3)?,
            chapter_name: row.get(4)?,
            source_title: row.get(5)?,
            year: row.get(6)?,
            qno: row.get(7)?,
            source_image: row.get(8)?,
            figure_count: row.get(9)?,
            has_answer: row.get(10)?,
            is_reported: row.get(11)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(BrowsePage {
        items,
        total: total as usize,
        limit,
        offset,
    })
}

pub fn question_detail(
    conn: &Connection,
    question_id: &str,
    assets_root: &std::path::Path,
) -> Result<QuestionDetail> {
    let question = loaded_question(conn, question_id, 1, None, assets_root)?;
    let (solution_md, solution_url, is_reported): (Option<String>, Option<String>, bool) = conn
        .query_row(
            "SELECT q.solution_md, q.solution_url,
                    EXISTS (SELECT 1 FROM question_reports r WHERE r.question_id = q.id)
             FROM questions q WHERE q.id = ?1",
            [question_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
    Ok(QuestionDetail {
        answer: answer_view(conn, question_id).ok(),
        question,
        solution_md: solution_md.unwrap_or_default(),
        solution_url,
        is_reported,
    })
}

pub fn report_question(
    conn: &Connection,
    question_id: &str,
    reason: &str,
    created_at: &str,
) -> Result<()> {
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
    conn.execute(
        "INSERT INTO question_reports (question_id, reason, created_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(question_id) DO UPDATE SET
            reason = excluded.reason,
            created_at = excluded.created_at",
        rusqlite::params![question_id, reason, created_at],
    )?;
    Ok(())
}

pub fn unreport_question(conn: &Connection, question_id: &str) -> Result<bool> {
    Ok(conn.execute(
        "DELETE FROM question_reports WHERE question_id = ?1",
        [question_id],
    )? > 0)
}

pub fn reported_question_ids(conn: &Connection) -> Result<Vec<String>> {
    let mut statement =
        conn.prepare("SELECT question_id FROM question_reports ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(row?);
    }
    Ok(ids)
}

pub fn reports(conn: &Connection) -> Result<Vec<ReportEntry>> {
    let mut statement = conn.prepare(
        "SELECT question_id, reason, created_at FROM question_reports ORDER BY created_at DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(ReportEntry {
            question_id: row.get(0)?,
            reason: row.get(1)?,
            created_at: row.get(2)?,
        })
    })?;
    let mut entries = Vec::new();
    for row in rows {
        entries.push(row?);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mode::QuestionType;
    use crate::test_support::{add_options, add_question, fixture};

    #[test]
    fn search_filters_and_reports_work() {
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
            QuestionType::Numerical,
            "phy:col2021",
            2,
        );

        let page = browse_questions(
            &conn,
            &BrowseFilter {
                search: Some("option b".into()),
                subject_id: Some("phy".into()),
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.total, 0, "search is on stem text, not options");

        let page = browse_questions(
            &conn,
            &BrowseFilter {
                search: Some("question phy:mechanics".into()),
                subject_id: Some("phy".into()),
                types: vec![QuestionType::Mcq],
                limit: 10,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].id, "phy:mechanics:001");

        report_question(
            &conn,
            "phy:mechanics:001",
            "figure unclear",
            "2026-01-01 10:00:00",
        )
        .unwrap();
        assert_eq!(
            reported_question_ids(&conn).unwrap(),
            vec!["phy:mechanics:001"]
        );
        let page = browse_questions(&conn, &BrowseFilter::default()).unwrap();
        assert!(
            page.items
                .iter()
                .find(|item| item.id == "phy:mechanics:001")
                .unwrap()
                .is_reported
        );
        assert!(unreport_question(&conn, "phy:mechanics:001").unwrap());
        assert!(reported_question_ids(&conn).unwrap().is_empty());
    }

    #[test]
    fn question_detail_includes_options_and_answer() {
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
        let assets = tempfile::tempdir().unwrap();

        let detail = question_detail(&conn, "phy:mechanics:001", assets.path()).unwrap();
        assert_eq!(detail.question.options.len(), 4);
        assert_eq!(detail.answer.unwrap().letters, vec!["B"]);
        assert!(!detail.is_reported);
        assert!(detail.solution_md.is_empty());
    }

    #[test]
    fn figure_and_year_filters_apply() {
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
            "phy:optics:001",
            "phy:optics",
            QuestionType::Mcq,
            "phy:col2021",
            2,
        );
        conn.execute(
            "INSERT INTO question_figures (id, question_id, path)
             VALUES ('fig-1', 'phy:mechanics:001', 'assets/figures/one.webp')",
            [],
        )
        .unwrap();

        let page = browse_questions(
            &conn,
            &BrowseFilter {
                figures: Some(true),
                years: vec![2020],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].source_image, None);
        assert_eq!(page.items[0].figure_count, 1);
    }
}
