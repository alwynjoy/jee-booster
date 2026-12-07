use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{CoreError, Result};
use crate::import::{chapter_id, subject_info};
use crate::mode::{Mode, QuestionType};

#[derive(Debug, Clone, Deserialize)]
struct CustomQuestion {
    subject: String,
    chapter: String,
    #[serde(rename = "type")]
    q_type: String,
    stem_md: String,
    #[serde(default)]
    options: HashMap<String, String>,
    answer: Value,
    #[serde(default)]
    modes: Vec<String>,
    #[serde(default)]
    solution_md: String,
    #[serde(default)]
    solution_url: String,
    #[serde(default)]
    figure_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomRowResult {
    pub row: usize,
    pub id: String,
    pub subject: String,
    pub chapter: String,
    pub modes: Vec<String>,
    pub errors: Vec<String>,
    pub duplicate: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomImportPreview {
    pub source: String,
    pub rows: Vec<CustomRowResult>,
    pub valid_count: usize,
    pub error_count: usize,
    pub duplicate_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomImportResult {
    pub imported: usize,
    pub skipped_duplicates: usize,
    pub ids: Vec<String>,
}

fn parse_questions(path: &Path) -> Result<Vec<CustomQuestion>> {
    let text = fs::read_to_string(path)?;
    if path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
    {
        return parse_csv(&text);
    }
    if text.trim_start().starts_with('[') {
        return Ok(serde_json::from_str(&text)?);
    }
    let mut questions = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        questions.push(
            serde_json::from_str(line)
                .map_err(|error| CoreError::InvalidData(format!("line {}: {error}", index + 1)))?,
        );
    }
    Ok(questions)
}

fn parse_csv(text: &str) -> Result<Vec<CustomQuestion>> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| CoreError::InvalidData(format!("CSV header: {error}")))?
        .clone();
    let mut questions = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|error| CoreError::InvalidData(format!("CSV row: {error}")))?;
        let value = |name: &str| {
            headers
                .iter()
                .position(|header| header.eq_ignore_ascii_case(name))
                .and_then(|index| record.get(index))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let options = ["A", "B", "C", "D"]
            .into_iter()
            .filter_map(|label| {
                let value = value(&format!("option_{}_md", label.to_lowercase()));
                (!value.is_empty()).then_some((label.to_string(), value))
            })
            .collect();
        let answer_text = value("answer");
        let answer = if value("type").eq_ignore_ascii_case("numerical") {
            serde_json::json!(answer_text)
        } else if answer_text.contains(',') {
            Value::Array(
                answer_text
                    .split(',')
                    .map(|letter| Value::String(letter.trim().to_uppercase()))
                    .collect(),
            )
        } else {
            serde_json::json!(answer_text)
        };
        let list = |value: String| -> Vec<String> {
            value
                .split(['|', ';'])
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_string)
                .collect()
        };
        questions.push(CustomQuestion {
            subject: value("subject"),
            chapter: value("chapter"),
            q_type: value("type"),
            stem_md: value("stem_md"),
            options,
            answer,
            modes: list(value("modes")),
            solution_md: value("solution_md"),
            solution_url: value("solution_url"),
            figure_paths: list(value("figure_paths")),
        });
    }
    Ok(questions)
}

fn stable_hash(text: &str) -> String {
    let mut first = 0xcbf2_9ce4_8422_2325_u64;
    let mut second = 0x9e37_79b9_7f4a_7c15_u64;
    for byte in text.as_bytes() {
        first ^= u64::from(*byte);
        first = first.wrapping_mul(0x0000_0100_0000_01b3);
        second = second.rotate_left(5) ^ u64::from(*byte);
        second = second.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{first:016x}{second:016x}")
}

fn slugify(value: &str) -> String {
    let slug: String = value
        .trim()
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect();
    slug.split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn normalize_options(options: &HashMap<String, String>) -> HashMap<String, String> {
    options
        .iter()
        .map(|(label, text)| (label.trim().to_uppercase(), text.trim().to_string()))
        .collect()
}

fn parse_letters(q_type: QuestionType, answer: &Value) -> Result<Vec<String>> {
    match q_type {
        QuestionType::Mcq | QuestionType::Msq => {
            let values: Vec<String> = match answer {
                Value::String(text) => text
                    .split(',')
                    .map(|part| part.trim().to_uppercase())
                    .filter(|part| !part.is_empty())
                    .collect(),
                Value::Array(values) => values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|part| part.trim().to_uppercase())
                    .collect(),
                _ => {
                    return Err(CoreError::InvalidData(
                        "MCQ/MSQ answer must be a label or label array".into(),
                    ));
                }
            };
            if values.is_empty()
                || values
                    .iter()
                    .any(|label| !["A", "B", "C", "D"].contains(&label.as_str()))
            {
                return Err(CoreError::InvalidData(
                    "MCQ/MSQ answer labels must be A–D".into(),
                ));
            }
            Ok(values)
        }
        QuestionType::Numerical => {
            let text = match answer {
                Value::Number(number) => number.to_string(),
                Value::String(text) => text.trim().to_string(),
                _ => {
                    return Err(CoreError::InvalidData(
                        "numerical answer must be a number".into(),
                    ));
                }
            };
            text.parse::<f64>()
                .map_err(|_| CoreError::InvalidData("invalid numerical answer".into()))?;
            Ok(Vec::new())
        }
    }
}

fn contract_key(question: &CustomQuestion, q_type: QuestionType, letters: &[String]) -> String {
    let options = normalize_options(&question.options);
    let mut option_text = options.into_iter().collect::<Vec<_>>();
    option_text.sort();
    format!(
        "{}|{}|{}|{:?}|{:?}",
        question.subject.trim().to_lowercase(),
        question.stem_md.trim(),
        q_type.as_str(),
        letters,
        option_text
    )
}

pub fn preview_custom_import(conn: &Connection, path: &Path) -> Result<CustomImportPreview> {
    let questions = parse_questions(path)?;
    let mut rows = Vec::new();
    let mut existing_hashes = HashSet::new();
    {
        let mut statement = conn.prepare("SELECT COALESCE(content_hash, '') FROM questions")?;
        let hashes = statement.query_map([], |row| row.get::<_, String>(0))?;
        for hash in hashes {
            let hash = hash?;
            if !hash.is_empty() {
                existing_hashes.insert(hash);
            }
        }
    }

    for (index, question) in questions.into_iter().enumerate() {
        let mut errors = Vec::new();
        let subject = match subject_info(&question.subject) {
            Ok(info) => Some(info),
            Err(error) => {
                errors.push(error.to_string());
                None
            }
        };
        if question.chapter.trim().is_empty() {
            errors.push("chapter is required".into());
        }
        let q_type = match question.q_type.parse::<QuestionType>() {
            Ok(q_type) => q_type,
            Err(error) => {
                errors.push(error.to_string());
                QuestionType::Mcq
            }
        };
        let letters = match parse_letters(q_type, &question.answer) {
            Ok(letters) => letters,
            Err(error) => {
                errors.push(error.to_string());
                Vec::new()
            }
        };
        if question.stem_md.trim().is_empty() {
            errors.push("stem_md is required".into());
        }
        let mut modes = Vec::new();
        for mode in &question.modes {
            match Mode::from_str(mode) {
                Ok(Mode::Revision) => errors.push("revision is not an import mode".into()),
                Ok(mode) => modes.push(mode.as_str().to_string()),
                Err(error) => errors.push(error.to_string()),
            }
        }
        if modes.is_empty() {
            errors.push("at least one explicit mode tag is required".into());
        }
        let options = normalize_options(&question.options);
        if matches!(q_type, QuestionType::Mcq | QuestionType::Msq) {
            for label in ["A", "B", "C", "D"] {
                if options
                    .get(label)
                    .map(|text| text.trim().is_empty())
                    .unwrap_or(true)
                {
                    errors.push(format!("option {label} is required"));
                }
            }
        }
        for figure in &question.figure_paths {
            if !Path::new(figure).exists() {
                errors.push(format!("figure not found: {figure}"));
            }
        }
        let key = contract_key(&question, q_type, &letters);
        let hash = stable_hash(&key);
        let id = format!("usr:{hash}");
        let duplicate = existing_hashes.contains(&hash);
        let row = CustomRowResult {
            row: index + 1,
            id: id.clone(),
            subject: subject
                .map(|info| info.2.to_string())
                .unwrap_or_else(|| question.subject.clone()),
            chapter: question.chapter.clone(),
            modes: modes.clone(),
            errors,
            duplicate,
        };
        rows.push(row);
    }

    let error_count = rows.iter().filter(|row| !row.errors.is_empty()).count();
    let duplicate_count = rows.iter().filter(|row| row.duplicate).count();
    Ok(CustomImportPreview {
        source: path.to_string_lossy().into_owned(),
        valid_count: rows.len().saturating_sub(error_count),
        rows,
        error_count,
        duplicate_count,
    })
}

pub fn import_custom_questions(
    conn: &Connection,
    path: &Path,
    assets_root: &Path,
) -> Result<CustomImportResult> {
    let questions = parse_questions(path)?;
    let preview = preview_custom_import(conn, path)?;
    if preview.error_count > 0 {
        return Err(CoreError::InvalidData(format!(
            "{} row(s) have validation errors",
            preview.error_count
        )));
    }

    // Rebuild valid rows with the same deterministic IDs.
    let mut valid_rows = Vec::new();
    for (index, question) in questions.into_iter().enumerate() {
        let (subject_id, subject_code, subject_name) = subject_info(&question.subject)?;
        let q_type = question.q_type.parse::<QuestionType>()?;
        let letters = parse_letters(q_type, &question.answer)?;
        let key = contract_key(&question, q_type, &letters);
        let hash = stable_hash(&key);
        let duplicate: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM questions WHERE content_hash = ?1)",
            [&hash],
            |row| row.get(0),
        )?;
        if duplicate {
            continue;
        }
        let chapter_slug = if question.chapter.contains(':') {
            question.chapter.trim().to_string()
        } else {
            slugify(&question.chapter)
        };
        valid_rows.push((
            index + 1,
            question,
            subject_id,
            subject_code,
            subject_name,
            q_type,
            letters,
            hash,
            chapter_slug,
        ));
    }

    let transaction = conn.unchecked_transaction()?;
    transaction.execute_batch("PRAGMA defer_foreign_keys = ON;")?;
    let mut ids = Vec::new();
    for (
        row,
        question,
        subject_id,
        subject_code,
        subject_name,
        q_type,
        letters,
        hash,
        chapter_slug,
    ) in valid_rows
    {
        let id = format!("usr:{hash}");
        transaction.execute(
            "INSERT INTO subjects (id, code, name, sort_order)
             VALUES (?1, ?2, ?3, 0)
             ON CONFLICT(id) DO UPDATE SET code = excluded.code, name = excluded.name",
            params![subject_id, subject_code, subject_name],
        )?;
        let chapter_id = chapter_id(subject_id, &chapter_slug);
        transaction.execute(
            "INSERT OR IGNORE INTO chapters (id, subject_id, name, slug)
             VALUES (?1, ?2, ?3, ?4)",
            params![chapter_id, subject_id, question.chapter, chapter_slug],
        )?;
        let collection_id = format!("usr:{subject_id}:import");
        transaction.execute(
            "INSERT OR IGNORE INTO collections (id, subject_id, exam, title, kind)
             VALUES (?1, ?2, 'Custom', 'My Questions', 'custom')",
            params![collection_id, subject_id],
        )?;
        transaction.execute(
            "INSERT INTO questions
                (id, subject_id, chapter_id, collection_id, type, stem_md, origin,
                 status, test_eligible, practice_eligible, revision, content_hash,
                 solution_md, solution_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'user', 'active', 1, 1, 1, ?7, ?8, ?9)",
            params![
                id,
                subject_id,
                chapter_id,
                collection_id,
                q_type.as_str(),
                question.stem_md,
                hash,
                question.solution_md,
                question.solution_url
            ],
        )?;
        let options = normalize_options(&question.options);
        for (order, label) in ["A", "B", "C", "D"].iter().enumerate() {
            let text = options.get(*label).cloned().unwrap_or_default();
            let correct = letters.iter().any(|letter| letter == label);
            transaction.execute(
                "INSERT INTO question_options
                    (question_id, label, text_md, is_correct, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, label, text, correct as i32, order as i32],
            )?;
        }
        if q_type == QuestionType::Numerical {
            let value = match &question.answer {
                Value::Number(number) => number.to_string(),
                Value::String(text) => text.trim().to_string(),
                _ => String::new(),
            };
            transaction.execute(
                "INSERT INTO question_answers (question_id, kind, exact_value)
                 VALUES (?1, 'exact', ?2)",
                params![id, value],
            )?;
        } else {
            transaction.execute(
                "INSERT INTO question_answers (question_id, kind, text_value)
                 VALUES (?1, 'text', ?2)",
                params![id, letters.join(",")],
            )?;
        }
        let mut seen_modes = HashSet::new();
        for mode in &question.modes {
            let mode = Mode::from_str(mode)?;
            if seen_modes.insert(mode.as_str()) {
                transaction.execute(
                    "INSERT INTO question_modes (question_id, mode) VALUES (?1, ?2)",
                    params![id, mode.as_str()],
                )?;
            }
        }
        for (index, figure) in question.figure_paths.iter().enumerate() {
            let source = PathBuf::from(figure);
            let extension = source
                .extension()
                .and_then(|extension| extension.to_str())
                .unwrap_or("png");
            let relative = format!("figures/usr_{hash}_{index}.{extension}");
            let target = assets_root.join(&relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&source, &target)?;
            transaction.execute(
                "INSERT INTO question_figures (id, question_id, path, sort_order)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    format!("{id}:f{index}"),
                    id,
                    format!("assets/{relative}"),
                    index as i32
                ],
            )?;
        }
        ids.push(id);
        let _ = row;
    }
    transaction.commit()?;
    Ok(CustomImportResult {
        skipped_duplicates: preview.duplicate_count,
        imported: ids.len(),
        ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::record_selected;
    use crate::db::open_in_memory;
    use crate::mode::Mode;
    use crate::selection::SelectionRequest;
    use crate::selection::select;

    fn write_json(path: &Path, modes: &str) {
        fs::write(
            path,
            format!(
                r#"[
                  {{"subject":"Physics","chapter":"Kinematics","type":"mcq",
                    "stem_md":"Imported rank question","options":{{"A":"one","B":"two","C":"three","D":"four"}},
                    "answer":"B","modes":[{modes}]}}
                ]"#
            ),
        )
        .unwrap();
    }

    #[test]
    fn imports_explicit_modes_and_respects_mode_filtering() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("questions.json");
        write_json(&path, "\"rank_booster\"");
        let assets = tempfile::tempdir().unwrap();
        let conn = open_in_memory().unwrap();
        let preview = preview_custom_import(&conn, &path).unwrap();
        assert_eq!(preview.valid_count, 1);
        assert_eq!(preview.error_count, 0);
        let result = import_custom_questions(&conn, &path, assets.path()).unwrap();
        assert_eq!(result.imported, 1);
        let modes: Vec<String> = {
            let mut statement = conn
                .prepare("SELECT mode FROM question_modes WHERE question_id = ?1")
                .unwrap();
            let rows = statement
                .query_map([&result.ids[0]], |row| row.get(0))
                .unwrap();
            rows.map(|row| row.unwrap()).collect()
        };
        assert_eq!(modes, vec!["rank_booster"]);

        let rank = select(
            &conn,
            &SelectionRequest {
                mode: Mode::RankBooster,
                scope: crate::scope::Scope {
                    subject_id: Some("phy".into()),
                    collections: vec!["phy:c11".into()],
                    ..Default::default()
                },
                eligibility: crate::scope::Eligibility::Test,
                count: 1,
                allocation: crate::selection::ChapterAllocation::Equal,
                type_mix: None,
                seed: 1,
            },
        )
        .unwrap();
        assert_eq!(rank.questions[0].id, result.ids[0]);

        let mini = select(
            &conn,
            &SelectionRequest {
                mode: Mode::Mini,
                scope: crate::scope::Scope {
                    subject_id: Some("phy".into()),
                    ..Default::default()
                },
                eligibility: crate::scope::Eligibility::Test,
                count: 1,
                allocation: crate::selection::ChapterAllocation::Equal,
                type_mix: None,
                seed: 1,
            },
        )
        .unwrap();
        assert_eq!(mini.selected_count, 0);
        let _ = record_selected;
    }

    #[test]
    fn duplicate_import_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("questions.json");
        write_json(&path, "\"custom\"");
        let assets = tempfile::tempdir().unwrap();
        let conn = open_in_memory().unwrap();
        import_custom_questions(&conn, &path, assets.path()).unwrap();
        let second = import_custom_questions(&conn, &path, assets.path()).unwrap();
        assert_eq!(second.imported, 0);
        assert_eq!(second.skipped_duplicates, 1);
    }

    #[test]
    fn rows_without_modes_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("questions.json");
        write_json(&path, "");
        let conn = open_in_memory().unwrap();
        let preview = preview_custom_import(&conn, &path).unwrap();
        assert_eq!(preview.valid_count, 0);
        assert!(
            preview.rows[0]
                .errors
                .iter()
                .any(|error| error.contains("mode"))
        );
        assert!(import_custom_questions(&conn, &path, dir.path()).is_err());
    }
}
