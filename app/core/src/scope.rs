use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::Result;
use crate::mode::QuestionType;

/// Whether a selection is for a timed test or for practice/review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Eligibility {
    Test,
    Practice,
}

/// Builder scope. Empty lists mean "no restriction".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Scope {
    pub subject_id: Option<String>,
    pub chapters: Vec<String>,
    pub collections: Vec<String>,
    pub years: Vec<i64>,
    pub types: Vec<QuestionType>,
    /// Removed topics and removed chapters are excluded unless explicitly allowed.
    pub include_removed: bool,
    /// Questions already used by the current practice session or builder preview.
    pub exclude_question_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EligibleQuestion {
    pub id: String,
    pub chapter_id: Option<String>,
    pub chapter_name: Option<String>,
    pub q_type: QuestionType,
    pub duplicate_cluster_id: Option<String>,
}

pub(crate) struct Filters {
    pub sql: String,
    pub params: Vec<Value>,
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

/// Build SQL filters shared by selection, reset and progress queries.
pub(crate) fn scope_filters(scope: &Scope, eligibility: Eligibility) -> Filters {
    let mut filters = Filters::new();

    match eligibility {
        Eligibility::Test => filters.and("q.test_eligible = 1"),
        Eligibility::Practice => filters.and("q.practice_eligible = 1"),
    }

    if let Some(subject_id) = &scope.subject_id {
        let placeholder = filters.placeholder(Value::Text(subject_id.clone()));
        filters.and(format!("q.subject_id = {placeholder}"));
    }

    if !scope.chapters.is_empty() {
        let list = filters.text_list(&scope.chapters);
        filters.and(format!("q.chapter_id IN ({list})"));
    }

    if !scope.collections.is_empty() {
        let list = filters.text_list(&scope.collections);
        filters.and(format!(
            "(q.collection_id IN ({list}) OR q.origin = 'user')"
        ));
    }

    if !scope.years.is_empty() {
        let list = filters.int_list(&scope.years);
        filters.and(format!(
            "q.collection_id IN (SELECT id FROM collections WHERE year IN ({list}))"
        ));
    }

    if !scope.types.is_empty() {
        let types: Vec<String> = scope
            .types
            .iter()
            .map(|q_type| q_type.as_str().to_string())
            .collect();
        let list = filters.text_list(&types);
        filters.and(format!("q.type IN ({list})"));
    }

    if !scope.exclude_question_ids.is_empty() {
        let list = filters.text_list(&scope.exclude_question_ids);
        filters.and(format!("q.id NOT IN ({list})"));
    }

    if !scope.include_removed {
        filters.and(
            "NOT EXISTS (
                SELECT 1 FROM removed_topics rt
                WHERE rt.collection_id = q.collection_id AND rt.qno = q.qno
            )",
        );
        filters.and(
            "NOT EXISTS (
                SELECT 1 FROM chapters ch
                WHERE ch.id = q.chapter_id AND ch.is_removed = 1
            )",
        );
        filters.and(
            "NOT EXISTS (
                SELECT 1 FROM question_chapters qc
                JOIN chapters ch ON ch.id = qc.chapter_id
                WHERE qc.question_id = q.id AND ch.is_removed = 1
            )",
        );
    }

    filters
}

const ELIGIBLE_BASE: &str = "
    q.status = 'active'
    AND q.duplicate_of IS NULL
    AND EXISTS (SELECT 1 FROM question_answers a WHERE a.question_id = q.id)
";

/// All questions matching the scope, before coverage and reservation filtering.
pub fn eligible_questions(
    conn: &Connection,
    scope: &Scope,
    eligibility: Eligibility,
) -> Result<Vec<EligibleQuestion>> {
    let filters = scope_filters(scope, eligibility);
    let sql = format!(
        "SELECT q.id, q.chapter_id, ch.name, q.type, q.duplicate_cluster_id
         FROM questions q
         LEFT JOIN chapters ch ON ch.id = q.chapter_id
         WHERE {ELIGIBLE_BASE}
         {filters_sql}
         ORDER BY q.id",
        filters_sql = filters.sql
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(filters.params.iter()), |row| {
        let type_text: String = row.get(3)?;
        let q_type = type_text.parse().map_err(|error: crate::CoreError| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(EligibleQuestion {
            id: row.get(0)?,
            chapter_id: row.get(1)?,
            chapter_name: row.get(2)?,
            q_type,
            duplicate_cluster_id: row.get(4)?,
        })
    })?;
    let mut questions = Vec::new();
    for row in rows {
        questions.push(row?);
    }
    Ok(questions)
}

pub fn eligible_question_ids(
    conn: &Connection,
    scope: &Scope,
    eligibility: Eligibility,
) -> Result<Vec<String>> {
    Ok(eligible_questions(conn, scope, eligibility)?
        .into_iter()
        .map(|question| question.id)
        .collect())
}
