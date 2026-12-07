use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::attempts::timestamp;
use crate::error::{CoreError, Result};

const PROGRESS_FORMAT: &str = "jee-booster-progress";
const PROGRESS_VERSION: u32 = 1;

const STUDENT_TABLES: &[(&str, &[&str])] = &[
    (
        "attempts",
        &[
            "id",
            "mode",
            "config_json",
            "started_at",
            "submitted_at",
            "duration_sec",
            "score",
            "max_score",
            "status",
        ],
    ),
    (
        "attempt_questions",
        &[
            "attempt_id",
            "question_id",
            "position",
            "section",
            "response_json",
            "correct_at_time",
            "marks_at_time",
            "time_spent_sec",
        ],
    ),
    (
        "practice_sessions",
        &[
            "id",
            "config_json",
            "started_at",
            "last_active_at",
            "ended_at",
        ],
    ),
    (
        "practice_items",
        &[
            "id",
            "session_id",
            "question_id",
            "response_json",
            "checked_at",
            "correct",
            "coverage_recorded",
            "mistake_recorded",
            "cycle_at_selection",
        ],
    ),
    (
        "coverage",
        &[
            "mode",
            "question_id",
            "seen_count",
            "cycle",
            "first_seen_at",
            "last_seen_at",
        ],
    ),
    ("bookmarks", &["question_id", "created_at"]),
    (
        "mistake_events",
        &[
            "id",
            "source_type",
            "source_id",
            "question_id",
            "created_at",
        ],
    ),
    (
        "mistake_history",
        &["question_id", "wrong_count", "last_wrong_at"],
    ),
];

/// Delete order is child-first; insert order is parent-first.
const DELETE_ORDER: &[&str] = &[
    "attempt_questions",
    "attempts",
    "practice_items",
    "practice_sessions",
    "mistake_events",
    "mistake_history",
    "bookmarks",
    "coverage",
];

const INSERT_ORDER: &[&str] = &[
    "attempts",
    "attempt_questions",
    "practice_sessions",
    "practice_items",
    "coverage",
    "bookmarks",
    "mistake_events",
    "mistake_history",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    pub settings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressExport {
    pub format: String,
    pub version: u32,
    pub exported_at: String,
    pub tables: BTreeMap<String, Vec<BTreeMap<String, Value>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgressResult {
    pub tables: BTreeMap<String, usize>,
    pub replaced: bool,
}

pub fn settings(conn: &Connection) -> Result<SettingsSnapshot> {
    let mut settings = BTreeMap::new();
    let mut statement = conn.prepare("SELECT key, value FROM settings ORDER BY key")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;
    for row in rows {
        let (key, value) = row?;
        settings.insert(key, value.unwrap_or_default());
    }
    Ok(SettingsSnapshot { settings })
}

pub fn set_setting(conn: &Connection, key: &str, value: Option<&str>) -> Result<()> {
    match value {
        Some(value) => {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [key, value],
            )?;
        }
        None => {
            conn.execute("DELETE FROM settings WHERE key = ?1", [key])?;
        }
    }
    Ok(())
}

pub fn export_progress(conn: &Connection, path: &Path) -> Result<ProgressExport> {
    let mut tables = BTreeMap::new();
    for (table, columns) in STUDENT_TABLES {
        let sql = format!(
            "SELECT {} FROM {table}",
            columns
                .iter()
                .map(|column| format!("\"{column}\""))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let mut statement = conn.prepare(&sql)?;
        let mut rows = statement.query([])?;
        let mut table_rows = Vec::new();
        while let Some(row) = rows.next()? {
            let mut record = BTreeMap::new();
            for (index, column) in columns.iter().enumerate() {
                record.insert((*column).to_string(), sql_to_json(row.get_ref(index)?)?);
            }
            table_rows.push(record);
        }
        tables.insert((*table).to_string(), table_rows);
    }
    let export = ProgressExport {
        format: PROGRESS_FORMAT.to_string(),
        version: PROGRESS_VERSION,
        exported_at: timestamp(conn)?,
        tables,
    };
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(&export)?)?;
    Ok(export)
}

pub fn import_progress(
    conn: &Connection,
    path: &Path,
    replace: bool,
) -> Result<ImportProgressResult> {
    let text = fs::read_to_string(path)?;
    let export: ProgressExport = serde_json::from_str(&text)?;
    if export.format != PROGRESS_FORMAT {
        return Err(CoreError::InvalidData(format!(
            "unsupported progress format: {}",
            export.format
        )));
    }
    if export.version != PROGRESS_VERSION {
        return Err(CoreError::InvalidData(format!(
            "unsupported progress version: {}",
            export.version
        )));
    }

    let transaction = conn.unchecked_transaction()?;
    if replace {
        for table in DELETE_ORDER {
            transaction.execute(&format!("DELETE FROM {table}"), [])?;
        }
    }
    let mut counts = BTreeMap::new();
    for table in INSERT_ORDER {
        let Some((_, columns)) = STUDENT_TABLES
            .iter()
            .find(|(candidate, _)| candidate == table)
        else {
            continue;
        };
        let rows = export.tables.get(*table).cloned().unwrap_or_default();
        let mut inserted = 0_usize;
        for row in rows {
            let mut values = Vec::new();
            for column in *columns {
                let value = row.get(*column).cloned().unwrap_or(Value::Null);
                values.push(json_to_sql(value)?);
            }
            let placeholders = (1..=columns.len())
                .map(|index| format!("?{index}"))
                .collect::<Vec<_>>()
                .join(", ");
            let column_sql = columns
                .iter()
                .map(|column| format!("\"{column}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let sql =
                format!("INSERT OR REPLACE INTO {table} ({column_sql}) VALUES ({placeholders})");
            transaction.execute(&sql, params_from_iter(values.iter()))?;
            inserted += 1;
        }
        counts.insert((*table).to_string(), inserted);
    }
    transaction.commit()?;
    Ok(ImportProgressResult {
        tables: counts,
        replaced: replace,
    })
}

pub fn reset_student_data(conn: &Connection) -> Result<()> {
    let transaction = conn.unchecked_transaction()?;
    for table in DELETE_ORDER {
        transaction.execute(&format!("DELETE FROM {table}"), [])?;
    }
    transaction.commit()?;
    Ok(())
}

fn sql_to_json(value: ValueRef<'_>) -> Result<Value> {
    match value {
        ValueRef::Null => Ok(Value::Null),
        ValueRef::Integer(value) => Ok(Value::from(value)),
        ValueRef::Real(value) => Ok(Value::from(value)),
        ValueRef::Text(value) => Ok(Value::String(String::from_utf8_lossy(value).into_owned())),
        ValueRef::Blob(_) => Err(CoreError::InvalidData(
            "student progress contains an unsupported blob".into(),
        )),
    }
}

fn json_to_sql(value: Value) -> Result<SqlValue> {
    match value {
        Value::Null => Ok(SqlValue::Null),
        Value::Bool(value) => Ok(SqlValue::Integer(i64::from(value))),
        Value::Number(number) => {
            if let Some(value) = number.as_i64() {
                Ok(SqlValue::Integer(value))
            } else if let Some(value) = number.as_f64() {
                Ok(SqlValue::Real(value))
            } else {
                Err(CoreError::InvalidData(format!(
                    "unsupported progress number: {number}"
                )))
            }
        }
        Value::String(value) => Ok(SqlValue::Text(value)),
        Value::Array(_) | Value::Object(_) => Err(CoreError::InvalidData(
            "student progress values must be scalar".into(),
        )),
    }
}
