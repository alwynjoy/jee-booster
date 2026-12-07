use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::error::{CoreError, Result};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackManifest {
    schema_version: u32,
    pack_format: String,
    pack_version: String,
    pack_id: String,
    subject: String,
    counts: PackCounts,
    #[serde(default)]
    retire: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct PackCounts {
    questions: usize,
}

#[derive(Debug, Deserialize)]
struct PackAnswer {
    kind: String,
    #[serde(default)]
    letters: Vec<String>,
    exact: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    tolerance: Option<f64>,
    text: Option<String>,
    #[serde(default)]
    note: String,
    #[serde(rename = "officialStatus", default)]
    official_status: String,
}

#[derive(Debug, Deserialize)]
struct PackFigure {
    path: String,
    #[serde(default)]
    caption: String,
}

#[derive(Debug, Deserialize)]
struct PackQuestion {
    id: String,
    #[serde(default = "default_subject")]
    subject: String,
    source: String,
    source_title: String,
    source_kind: String,
    exam: String,
    year: Option<i64>,
    qno: i64,
    chapter_display: String,
    chapter_slug: String,
    #[serde(rename = "type")]
    q_type: String,
    stem_md: String,
    options: HashMap<String, String>,
    answer: Option<PackAnswer>,
    #[serde(default)]
    solution_md: String,
    #[serde(default)]
    solution_url: String,
    #[serde(default)]
    ocr_status: String,
    #[serde(default)]
    test_eligible: bool,
    #[serde(default)]
    practice_eligible: bool,
    #[serde(default)]
    source_image: String,
    #[serde(default)]
    figure_assets: Vec<PackFigure>,
    #[serde(default)]
    page: i64,
    #[serde(default)]
    reviewed: bool,
    #[serde(default)]
    crop_status: String,
    #[serde(default)]
    crop_issues: Vec<String>,
    #[serde(default)]
    figure_status: String,
    #[serde(default)]
    figure_issues: Vec<String>,
    #[serde(default)]
    content_hash: String,
    #[serde(default)]
    duplicate_cluster_id: Option<String>,
    #[serde(default)]
    duplicate_of: String,
}

struct Pack {
    manifest: PackManifest,
    questions: Vec<PackQuestion>,
    asset_names: HashSet<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub pack_id: String,
    pub version: String,
    pub questions: usize,
    pub new_questions: usize,
    pub updated_questions: usize,
    pub unchanged_questions: usize,
    pub retired_questions: usize,
    pub duplicates: usize,
    pub needs_review: usize,
    pub test_eligible: usize,
    pub assets: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub pack_id: String,
    pub version: String,
    pub new_questions: usize,
    pub updated_questions: usize,
    pub unchanged_questions: usize,
    pub retired_questions: usize,
    pub assets: usize,
}

fn read_zip_entry(archive: &mut ZipArchive<File>, name: &str) -> Result<String> {
    let mut entry = archive
        .by_name(name)
        .map_err(|_| CoreError::InvalidData(format!("pack is missing {name}")))?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    Ok(text)
}

fn validate_asset_path(path: &str) -> Result<()> {
    if !path.starts_with("assets/") {
        return Err(CoreError::InvalidData(format!(
            "asset path must start with assets/: {path}"
        )));
    }
    let relative = &path["assets/".len()..];
    if relative.is_empty() {
        return Err(CoreError::InvalidData("empty asset path".into()));
    }
    let parsed = Path::new(relative);
    if parsed.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return Err(CoreError::InvalidData(format!("unsafe asset path: {path}")));
    }
    Ok(())
}

/// Resolve a pack-relative asset path against the installed assets root.
pub fn resolve_asset_path(assets_root: &Path, stored_path: &str) -> Result<PathBuf> {
    validate_asset_path(stored_path)?;
    Ok(assets_root.join(&stored_path["assets/".len()..]))
}

fn load_pack(pack_path: &Path) -> Result<Pack> {
    let file = File::open(pack_path)?;
    let mut archive = ZipArchive::new(file)?;
    let manifest: PackManifest =
        serde_json::from_str(&read_zip_entry(&mut archive, "manifest.json")?)?;

    if manifest.schema_version != 1 {
        return Err(CoreError::InvalidData(format!(
            "unsupported pack schema version {}",
            manifest.schema_version
        )));
    }
    if manifest.pack_format != "jeepack" {
        return Err(CoreError::InvalidData(format!(
            "unsupported pack format {}",
            manifest.pack_format
        )));
    }

    let content = read_zip_entry(&mut archive, "content.jsonl")?;
    let mut questions = Vec::new();
    for (line_index, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let question: PackQuestion = serde_json::from_str(line).map_err(|error| {
            CoreError::InvalidData(format!(
                "content.jsonl line {} is invalid: {error}",
                line_index + 1
            ))
        })?;
        questions.push(question);
    }

    if manifest.counts.questions != questions.len() {
        return Err(CoreError::InvalidData(format!(
            "manifest says {} questions but content has {}",
            manifest.counts.questions,
            questions.len()
        )));
    }

    let asset_names: HashSet<String> = archive
        .file_names()
        .filter(|name| name.starts_with("assets/"))
        .map(str::to_owned)
        .collect();

    let mut ids = HashSet::new();
    for question in &questions {
        if !ids.insert(question.id.clone()) {
            return Err(CoreError::InvalidData(format!(
                "duplicate question id in pack: {}",
                question.id
            )));
        }
        if question.id.is_empty()
            || question.stem_md.trim().is_empty()
            || question.chapter_slug.is_empty()
            || !matches!(question.q_type.as_str(), "mcq" | "msq" | "numerical")
        {
            return Err(CoreError::InvalidData(format!(
                "invalid question record: {}",
                question.id
            )));
        }
        if question.answer.is_none() {
            return Err(CoreError::InvalidData(format!(
                "question has no answer: {}",
                question.id
            )));
        }
        if !question.source_image.is_empty() {
            validate_asset_path(&question.source_image)?;
            if !asset_names.contains(&question.source_image) {
                return Err(CoreError::InvalidData(format!(
                    "missing source asset {} for {}",
                    question.source_image, question.id
                )));
            }
        }
        for figure in &question.figure_assets {
            validate_asset_path(&figure.path)?;
            if !asset_names.contains(&figure.path) {
                return Err(CoreError::InvalidData(format!(
                    "missing figure asset {} for {}",
                    figure.path, question.id
                )));
            }
        }
    }

    for question in &questions {
        if question.duplicate_of.is_empty() {
            continue;
        }
        if question.duplicate_of == question.id {
            return Err(CoreError::InvalidData(format!(
                "question cannot duplicate itself: {}",
                question.id
            )));
        }
    }

    Ok(Pack {
        manifest,
        questions,
        asset_names,
    })
}

/// Duplicate targets may live in this pack or already in the installed bank.
fn validate_duplicate_targets(
    questions: &[PackQuestion],
    existing: &HashMap<String, String>,
) -> Result<()> {
    let mut known: HashSet<&str> = existing.keys().map(String::as_str).collect();
    for question in questions {
        known.insert(question.id.as_str());
    }
    for question in questions {
        if !question.duplicate_of.is_empty() && !known.contains(question.duplicate_of.as_str()) {
            return Err(CoreError::InvalidData(format!(
                "duplicate target {} is missing for {}",
                question.duplicate_of, question.id
            )));
        }
    }
    Ok(())
}

fn existing_hashes(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut statement = conn.prepare("SELECT id, COALESCE(content_hash, '') FROM questions")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut map = HashMap::new();
    for row in rows {
        let (id, hash): (String, String) = row?;
        map.insert(id, hash);
    }
    Ok(map)
}

pub fn preview_import(conn: &Connection, pack_path: &Path) -> Result<ImportPreview> {
    let pack = load_pack(pack_path)?;
    let existing = existing_hashes(conn)?;
    validate_duplicate_targets(&pack.questions, &existing)?;
    let mut new_questions = 0;
    let mut updated_questions = 0;
    let mut unchanged_questions = 0;
    for question in &pack.questions {
        match existing.get(&question.id) {
            None => new_questions += 1,
            Some(hash) if hash == &question.content_hash && !question.content_hash.is_empty() => {
                unchanged_questions += 1
            }
            Some(_) => updated_questions += 1,
        }
    }
    let known: HashSet<&str> = existing.keys().map(String::as_str).collect();
    let retired_questions = pack
        .manifest
        .retire
        .iter()
        .filter(|id| known.contains(id.as_str()))
        .count();

    Ok(ImportPreview {
        pack_id: pack.manifest.pack_id.clone(),
        version: pack.manifest.pack_version.clone(),
        questions: pack.questions.len(),
        new_questions,
        updated_questions,
        unchanged_questions,
        retired_questions,
        duplicates: pack
            .questions
            .iter()
            .filter(|question| !question.duplicate_of.is_empty())
            .count(),
        needs_review: pack
            .questions
            .iter()
            .filter(|question| question.ocr_status != "ok")
            .count(),
        test_eligible: pack
            .questions
            .iter()
            .filter(|question| question.test_eligible)
            .count(),
        assets: pack.asset_names.len(),
    })
}

fn json_string_list(values: &[String]) -> String {
    serde_json::to_string(values).unwrap_or_else(|_| "[]".to_string())
}

fn default_subject() -> String {
    "Physics".to_string()
}

pub(crate) fn subject_info(subject: &str) -> Result<(&'static str, &'static str, &'static str)> {
    match subject.trim().to_lowercase().as_str() {
        "physics" | "phy" => Ok(("phy", "physics", "Physics")),
        "mathematics" | "maths" | "math" => Ok(("math", "mathematics", "Mathematics")),
        "chemistry" | "chem" => Ok(("chem", "chemistry", "Chemistry")),
        other => Err(CoreError::InvalidData(format!(
            "unsupported subject in pack: {other}"
        ))),
    }
}

pub(crate) fn chapter_id(subject_id: &str, slug: &str) -> String {
    format!("{subject_id}:{slug}")
}

fn collection_id(subject_id: &str, source: &str) -> String {
    format!("{subject_id}:{source}")
}

fn insert_question(conn: &Connection, question: &PackQuestion, revision: i64) -> Result<()> {
    let answer = question.answer.as_ref().expect("validated answer");
    let (subject_id, _, _) = subject_info(&question.subject)?;
    let official_status = if answer.official_status.is_empty() {
        "normal"
    } else {
        answer.official_status.as_str()
    };
    conn.execute(
        "INSERT INTO questions (
            id, subject_id, chapter_id, collection_id, qno, type, stem_md, origin,
            status, official_status, test_eligible, practice_eligible, revision,
            content_hash, duplicate_cluster_id, duplicate_of, solution_url,
            solution_md, source_image, source_page, ocr_status, crop_status,
            crop_issues, figure_status, figure_issues, reviewed
        ) VALUES (
            ?1, ?24, ?2, ?3, ?4, ?5, ?6, 'pack',
            'active', ?7, ?8, ?9, ?10,
            ?11, ?12, ?13, ?14,
            ?15, ?16, ?17, ?18, ?19,
            ?20, ?21, ?22, ?23
        )",
        params![
            question.id,
            chapter_id(subject_id, &question.chapter_slug),
            collection_id(subject_id, &question.source),
            question.qno,
            question.q_type,
            question.stem_md,
            official_status,
            question.test_eligible as i32,
            question.practice_eligible as i32,
            revision,
            question.content_hash,
            question.duplicate_cluster_id.clone(),
            if question.duplicate_of.is_empty() {
                None
            } else {
                Some(question.duplicate_of.clone())
            },
            question.solution_url,
            question.solution_md,
            question.source_image,
            question.page,
            question.ocr_status,
            question.crop_status,
            json_string_list(&question.crop_issues),
            question.figure_status,
            json_string_list(&question.figure_issues),
            question.reviewed as i32,
            subject_id,
        ],
    )?;
    Ok(())
}

fn update_question(conn: &Connection, question: &PackQuestion) -> Result<()> {
    let answer = question.answer.as_ref().expect("validated answer");
    let (subject_id, _, _) = subject_info(&question.subject)?;
    let official_status = if answer.official_status.is_empty() {
        "normal"
    } else {
        answer.official_status.as_str()
    };
    conn.execute(
        "UPDATE questions SET
            subject_id = ?23, chapter_id = ?2, collection_id = ?3, qno = ?4, type = ?5,
            stem_md = ?6, official_status = ?7, test_eligible = ?8,
            practice_eligible = ?9, revision = revision + 1,
            content_hash = ?10, duplicate_cluster_id = ?11, duplicate_of = ?12,
            solution_url = ?13, solution_md = ?14, source_image = ?15,
            source_page = ?16, ocr_status = ?17, crop_status = ?18,
            crop_issues = ?19, figure_status = ?20, figure_issues = ?21,
            reviewed = ?22, updated_at = datetime('now')
        WHERE id = ?1",
        params![
            question.id,
            chapter_id(subject_id, &question.chapter_slug),
            collection_id(subject_id, &question.source),
            question.qno,
            question.q_type,
            question.stem_md,
            official_status,
            question.test_eligible as i32,
            question.practice_eligible as i32,
            question.content_hash,
            question.duplicate_cluster_id.clone(),
            if question.duplicate_of.is_empty() {
                None
            } else {
                Some(question.duplicate_of.clone())
            },
            question.solution_url,
            question.solution_md,
            question.source_image,
            question.page,
            question.ocr_status,
            question.crop_status,
            json_string_list(&question.crop_issues),
            question.figure_status,
            json_string_list(&question.figure_issues),
            question.reviewed as i32,
            subject_id,
        ],
    )?;
    Ok(())
}

fn replace_options(conn: &Connection, question: &PackQuestion, answer: &PackAnswer) -> Result<()> {
    conn.execute(
        "DELETE FROM question_options WHERE question_id = ?1",
        [&question.id],
    )?;
    for (index, label) in ["A", "B", "C", "D"].iter().enumerate() {
        let text = question.options.get(*label).cloned().unwrap_or_default();
        let correct = answer
            .letters
            .iter()
            .any(|letter| letter.eq_ignore_ascii_case(label));
        conn.execute(
            "INSERT INTO question_options (question_id, label, text_md, is_correct, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![question.id, label, text, correct as i32, index as i32],
        )?;
    }
    Ok(())
}

fn replace_answer(conn: &Connection, question: &PackQuestion, answer: &PackAnswer) -> Result<()> {
    conn.execute(
        "DELETE FROM question_answers WHERE question_id = ?1",
        [&question.id],
    )?;
    let (kind, exact, text): (&str, Option<String>, Option<String>) = match answer.kind.as_str() {
        "mcq" | "msq" => ("text", None, Some(answer.letters.join(","))),
        "numerical" if answer.min.is_some() || answer.max.is_some() => ("range", None, None),
        "range" => ("range", None, None),
        "numerical" => ("exact", answer.exact.map(|value| value.to_string()), None),
        _ => (
            "text",
            answer.exact.map(|value| value.to_string()),
            answer.text.clone(),
        ),
    };
    conn.execute(
        "INSERT INTO question_answers
         (question_id, kind, exact_value, min_value, max_value, tolerance, text_value, note)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            question.id,
            kind,
            exact,
            answer.min,
            answer.max,
            answer.tolerance,
            text,
            answer.note,
        ],
    )?;
    Ok(())
}

fn replace_figures(conn: &Connection, question: &PackQuestion) -> Result<()> {
    conn.execute(
        "DELETE FROM question_figures WHERE question_id = ?1",
        [&question.id],
    )?;
    for (index, figure) in question.figure_assets.iter().enumerate() {
        conn.execute(
            "INSERT INTO question_figures
             (id, question_id, path, width, height, alt, sort_order)
             VALUES (?1, ?2, ?3, NULL, NULL, ?4, ?5)",
            params![
                format!("{}:f{}", question.id, index + 1),
                question.id,
                figure.path,
                figure.caption,
                index as i32,
            ],
        )?;
    }
    Ok(())
}

fn replace_links(conn: &Connection, question: &PackQuestion) -> Result<()> {
    conn.execute(
        "DELETE FROM question_links WHERE question_id = ?1",
        [&question.id],
    )?;
    if !question.solution_url.trim().is_empty() {
        conn.execute(
            "INSERT INTO question_links (id, question_id, kind, url, label)
             VALUES (?1, ?2, 'video', ?3, 'Video solution')",
            params![
                format!("{}:video", question.id),
                question.id,
                question.solution_url,
            ],
        )?;
    }
    Ok(())
}

fn stage_assets(archive: &mut ZipArchive<File>, staging: &Path, pack: &Pack) -> Result<()> {
    for name in &pack.asset_names {
        if !name.starts_with("assets/") || name.ends_with('/') {
            continue;
        }
        validate_asset_path(name)?;
        let relative = &name["assets/".len()..];
        let target = staging.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut entry = archive.by_name(name)?;
        let mut output = File::create(&target)?;
        std::io::copy(&mut entry, &mut output)?;
        output.flush()?;
    }
    Ok(())
}

fn copy_staged_assets(staging: &Path, assets_root: &Path) -> Result<usize> {
    let mut count = 0;
    for entry in walkdir(staging)? {
        if entry.is_file() {
            let relative = entry.strip_prefix(staging).map_err(|error| {
                CoreError::InvalidData(format!("invalid staged asset path: {error}"))
            })?;
            let target = assets_root.join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&entry, &target)?;
            count += 1;
        }
    }
    Ok(count)
}

fn walkdir(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path);
            }
        }
    }
    Ok(files)
}

pub fn import_pack(
    conn: &Connection,
    pack_path: &Path,
    assets_root: &Path,
) -> Result<ImportResult> {
    let preview = preview_import(conn, pack_path)?;
    let pack = load_pack(pack_path)?;

    fs::create_dir_all(assets_root)?;
    let staging = tempfile::Builder::new()
        .prefix(".import-")
        .tempdir_in(assets_root)?;

    let file = File::open(pack_path)?;
    let mut archive = ZipArchive::new(file)?;
    stage_assets(&mut archive, staging.path(), &pack)?;

    let transaction = conn.unchecked_transaction()?;
    transaction.execute_batch("PRAGMA defer_foreign_keys = ON;")?;

    let mut subjects = HashSet::new();
    let mut chapters = HashSet::new();
    let mut collections = HashSet::new();
    for question in &pack.questions {
        let (subject_id, subject_code, subject_name) = subject_info(&question.subject)?;
        if subjects.insert(subject_id) {
            transaction.execute(
                "INSERT INTO subjects (id, code, name, sort_order)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                    code = excluded.code, name = excluded.name",
                params![
                    subject_id,
                    subject_code,
                    subject_name,
                    match subject_id {
                        "phy" => 0,
                        "math" => 1,
                        "chem" => 2,
                        _ => 9,
                    }
                ],
            )?;
        }
        if chapters.insert((subject_id, question.chapter_slug.clone())) {
            let id = chapter_id(subject_id, &question.chapter_slug);
            transaction.execute(
                "INSERT OR IGNORE INTO chapters
                 (id, subject_id, name, slug, sort_order, syllabus_version)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5)",
                params![
                    id,
                    subject_id,
                    question.chapter_display,
                    question.chapter_slug,
                    pack.manifest.pack_version,
                ],
            )?;
        }
        if collections.insert((subject_id, question.source.clone())) {
            let id = collection_id(subject_id, &question.source);
            transaction.execute(
                "INSERT INTO collections
                 (id, subject_id, exam, year, title, kind, pipeline_version, imported_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, datetime('now'))
                 ON CONFLICT(id) DO UPDATE SET
                    exam = excluded.exam, year = excluded.year,
                    title = excluded.title, kind = excluded.kind,
                    pipeline_version = excluded.pipeline_version,
                    imported_at = excluded.imported_at",
                params![
                    id,
                    subject_id,
                    question.exam,
                    question.year,
                    question.source_title,
                    question.source_kind,
                    pack.manifest.pack_version,
                ],
            )?;
        }
    }

    let existing = existing_hashes(&transaction)?;
    let mut new_questions = 0;
    let mut updated_questions = 0;
    let mut unchanged_questions = 0;
    for question in &pack.questions {
        let answer = question.answer.as_ref().expect("validated answer");
        match existing.get(&question.id) {
            Some(hash) if hash == &question.content_hash && !question.content_hash.is_empty() => {
                unchanged_questions += 1;
                continue;
            }
            Some(_) => {
                update_question(&transaction, question)?;
                updated_questions += 1;
            }
            None => {
                insert_question(&transaction, question, 1)?;
                new_questions += 1;
            }
        }
        replace_options(&transaction, question, answer)?;
        replace_answer(&transaction, question, answer)?;
        replace_figures(&transaction, question)?;
        replace_links(&transaction, question)?;
    }

    let retired_questions = pack
        .manifest
        .retire
        .iter()
        .filter(|id| existing.contains_key(*id))
        .count();
    for id in &pack.manifest.retire {
        transaction.execute(
            "UPDATE questions SET status = 'retired' WHERE id = ?1",
            [id],
        )?;
    }

    let manifest_json = serde_json::to_string(&pack.manifest)?;
    transaction.execute(
        "INSERT INTO content_packs
         (id, version, subject, year, pack_type, manifest_json, imported_at, status)
         VALUES (?1, ?2, ?3, NULL, 'seed', ?4, datetime('now'), 'installed')
         ON CONFLICT(id) DO UPDATE SET
            version = excluded.version, subject = excluded.subject,
            manifest_json = excluded.manifest_json,
            imported_at = excluded.imported_at, status = 'installed'",
        params![
            pack.manifest.pack_id,
            pack.manifest.pack_version,
            pack.manifest.subject,
            manifest_json,
        ],
    )?;
    transaction.execute(
        "INSERT INTO content_meta (key, value) VALUES ('content_version', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [&pack.manifest.pack_version],
    )?;
    transaction.execute(
        "INSERT INTO content_meta (key, value) VALUES ('pack_id', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [&pack.manifest.pack_id],
    )?;
    transaction.commit()?;

    let assets = copy_staged_assets(staging.path(), assets_root)?;
    drop(staging);

    Ok(ImportResult {
        pack_id: preview.pack_id,
        version: preview.version,
        new_questions,
        updated_questions,
        unchanged_questions,
        retired_questions,
        assets,
    })
}

pub fn import_seed_if_needed(
    conn: &Connection,
    pack_path: &Path,
    assets_root: &Path,
) -> Result<Option<ImportResult>> {
    if !pack_path.exists() {
        return Ok(None);
    }
    let file = File::open(pack_path)?;
    let mut archive = ZipArchive::new(file)?;
    let manifest: PackManifest =
        serde_json::from_str(&read_zip_entry(&mut archive, "manifest.json")?)?;
    let current: Option<String> = conn
        .query_row(
            "SELECT value FROM content_meta WHERE key = 'content_version'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if current.as_deref() == Some(manifest.pack_version.as_str()) {
        return Ok(None);
    }
    import_pack(conn, pack_path, assets_root).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use serde_json::Value;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn sample_question(version: &str, hash: &str) -> Value {
        serde_json::json!({
            "id": "phy:c7:001",
            "subject": "Physics",
            "source": "c7",
            "source_title": "JEE Main 2020 Top 100",
            "source_kind": "yearly",
            "exam": "JEE Main",
            "year": 2020,
            "qno": 1,
            "chapter": "Units & Measurement",
            "chapter_display": "Units & Measurement",
            "chapter_slug": "units",
            "type": "mcq",
            "stem_md": format!("A question {version}"),
            "options": {"A": "1", "B": "2", "C": "3", "D": "4"},
            "answer": {
                "kind": "mcq",
                "letters": ["B"],
                "exact": null,
                "min": null,
                "max": null,
                "tolerance": null,
                "text": null,
                "raw": "2",
                "note": "",
                "officialStatus": "normal",
                "testEligible": true,
                "practiceEligible": true
            },
            "solution_md": "",
            "solution_url": "https://youtu.be/x",
            "ocr_status": "ok",
            "issues": [],
            "test_eligible": true,
            "practice_eligible": true,
            "source_image": "assets/source/phy_c7_001.webp",
            "figure_assets": [],
            "page": 4,
            "reviewed": true,
            "crop_status": "ok",
            "crop_issues": [],
            "figure_status": "no_figures",
            "figure_issues": [],
            "content_hash": hash,
            "duplicate_cluster_id": "",
            "duplicate_of": ""
        })
    }

    fn write_pack(
        path: &Path,
        records: &[Value],
        version: &str,
        retire: Vec<String>,
        include_asset: bool,
    ) -> Result<()> {
        write_pack_with_extra(path, records, version, retire, include_asset, &[])
    }

    fn write_pack_with_extra(
        path: &Path,
        records: &[Value],
        version: &str,
        retire: Vec<String>,
        include_asset: bool,
        extra_assets: &[(&str, &[u8])],
    ) -> Result<()> {
        let file = File::create(path)?;
        let mut zip = zip::ZipWriter::new(file);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let manifest = serde_json::json!({
            "schemaVersion": 1,
            "packFormat": "jeepack",
            "packVersion": version,
            "packId": "test-pack",
            "subject": "Physics",
            "counts": {"questions": records.len()},
            "retire": retire
        });
        zip.start_file("manifest.json", options)?;
        zip.write_all(serde_json::to_string(&manifest)?.as_bytes())?;
        zip.start_file("content.jsonl", options)?;
        for record in records {
            zip.write_all(serde_json::to_string(record)?.as_bytes())?;
            zip.write_all(b"\n")?;
        }
        if include_asset {
            zip.start_file("assets/source/phy_c7_001.webp", options)?;
            zip.write_all(b"fake-webp")?;
        }
        for (name, bytes) in extra_assets {
            zip.start_file(*name, options)?;
            zip.write_all(bytes)?;
        }
        zip.finish()?;
        Ok(())
    }

    #[test]
    fn imports_previews_and_reimports_idempotently() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();

        let preview = preview_import(&conn, &pack_path).unwrap();
        assert_eq!(preview.new_questions, 1);
        assert_eq!(preview.updated_questions, 0);

        let result = import_pack(&conn, &pack_path, &assets).unwrap();
        assert_eq!(result.new_questions, 1);
        assert!(assets.join("source/phy_c7_001.webp").exists());

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        let revision: i64 = conn
            .query_row(
                "SELECT revision FROM questions WHERE id = 'phy:c7:001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revision, 1);

        let again = import_pack(&conn, &pack_path, &assets).unwrap();
        assert_eq!(again.unchanged_questions, 1);
        let revision: i64 = conn
            .query_row(
                "SELECT revision FROM questions WHERE id = 'phy:c7:001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revision, 1);
    }

    #[test]
    fn correction_increments_revision() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();

        write_pack(
            &pack_path,
            &[sample_question("v2", "hash-v2")],
            "1.0.1",
            vec![],
            true,
        )
        .unwrap();
        let result = import_pack(&conn, &pack_path, &assets).unwrap();
        assert_eq!(result.updated_questions, 1);
        let (revision, stem): (i64, String) = conn
            .query_row(
                "SELECT revision, stem_md FROM questions WHERE id = 'phy:c7:001'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(revision, 2);
        assert_eq!(stem, "A question v2");
    }

    #[test]
    fn retire_marks_question_retired() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();

        write_pack(&pack_path, &[], "1.0.1", vec!["phy:c7:001".into()], false).unwrap();
        let result = import_pack(&conn, &pack_path, &assets).unwrap();
        assert_eq!(result.retired_questions, 1);
        let status: String = conn
            .query_row(
                "SELECT status FROM questions WHERE id = 'phy:c7:001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(status, "retired");
    }

    #[test]
    fn missing_asset_is_rejected_before_db_change() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            false,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();
        let error = import_pack(&conn, &pack_path, &assets).unwrap_err();
        assert!(format!("{error}").contains("missing source asset"));
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn range_answer_is_imported() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        let mut question = sample_question("v1", "hash-v1");
        question["type"] = serde_json::json!("numerical");
        question["options"] = serde_json::json!({"A":"","B":"","C":"","D":""});
        question["answer"] = serde_json::json!({
            "kind":"range","letters":[],"exact":null,"min":266.0,"max":267.0,
            "tolerance":null,"text":null,"raw":"266-267","note":"",
            "officialStatus":"normal","testEligible":true,"practiceEligible":true
        });
        write_pack(&pack_path, &[question], "1.0.0", vec![], true).unwrap();
        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();
        let (kind, min, max): (String, f64, f64) = conn
            .query_row(
                "SELECT kind, min_value, max_value FROM question_answers WHERE question_id = 'phy:c7:001'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(kind, "range");
        assert_eq!((min, max), (266.0, 267.0));
    }

    #[test]
    fn duplicate_cluster_metadata_is_imported() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");

        let mut canonical = sample_question("v1", "hash-v1");
        canonical["duplicate_cluster_id"] = serde_json::json!("dup-0001");

        let mut duplicate = canonical.clone();
        duplicate["id"] = serde_json::json!("phy:c7:002");
        duplicate["qno"] = serde_json::json!(2);
        duplicate["stem_md"] = serde_json::json!("A duplicate question");
        duplicate["content_hash"] = serde_json::json!("hash-v2");
        duplicate["duplicate_of"] = serde_json::json!("phy:c7:001");
        duplicate["source_image"] = serde_json::json!("");

        write_pack(&pack_path, &[canonical, duplicate], "1.0.0", vec![], true).unwrap();
        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();

        let (cluster, duplicate_of): (Option<String>, Option<String>) = conn
            .query_row(
                "SELECT duplicate_cluster_id, duplicate_of FROM questions
                 WHERE id = 'phy:c7:002'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(cluster.as_deref(), Some("dup-0001"));
        assert_eq!(duplicate_of.as_deref(), Some("phy:c7:001"));

        let canonical_duplicate: Option<String> = conn
            .query_row(
                "SELECT duplicate_of FROM questions WHERE id = 'phy:c7:001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(canonical_duplicate.is_none());
    }

    #[test]
    fn imports_a_mathematics_subject_pack() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("math.jeepack");
        let assets = dir.path().join("assets");
        let mut question = sample_question("v1", "math-hash");
        question["id"] = serde_json::json!("math:algebra:001");
        question["subject"] = serde_json::json!("Mathematics");
        question["chapter"] = serde_json::json!("Algebra");
        question["chapter_display"] = serde_json::json!("Algebra");
        question["chapter_slug"] = serde_json::json!("algebra");
        question["source"] = serde_json::json!("m1");
        question["source_title"] = serde_json::json!("Maths Practice");
        question["source_image"] = serde_json::json!("");
        write_pack(&pack_path, &[question], "1.0.0", vec![], false).unwrap();

        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();
        let (subject_id, chapter_id, collection_id): (String, String, String) = conn
            .query_row(
                "SELECT q.subject_id, q.chapter_id, q.collection_id
                 FROM questions q WHERE q.id = 'math:algebra:001'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(subject_id, "math");
        assert_eq!(chapter_id, "math:algebra");
        assert_eq!(collection_id, "math:m1");
        let name: String = conn
            .query_row("SELECT name FROM subjects WHERE id = 'math'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, "Mathematics");
    }

    #[test]
    fn imports_a_chemistry_subject_pack() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("chem.jeepack");
        let assets = dir.path().join("assets");
        let mut question = sample_question("v1", "chem-hash");
        question["id"] = serde_json::json!("chem:organic:001");
        question["subject"] = serde_json::json!("Chemistry");
        question["chapter_display"] = serde_json::json!("Organic Chemistry");
        question["chapter_slug"] = serde_json::json!("organic");
        question["source"] = serde_json::json!("ch1");
        question["source_title"] = serde_json::json!("Chemistry Practice");
        question["source_image"] = serde_json::json!("");
        write_pack(&pack_path, &[question], "1.0.0", vec![], false).unwrap();

        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();
        let (subject_id, chapter_id, collection_id): (String, String, String) = conn
            .query_row(
                "SELECT q.subject_id, q.chapter_id, q.collection_id
                 FROM questions q WHERE q.id = 'chem:organic:001'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(subject_id, "chem");
        assert_eq!(chapter_id, "chem:organic");
        assert_eq!(collection_id, "chem:ch1");
    }

    #[test]
    fn duplicate_can_reference_existing_bank_question() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();
        import_pack(&conn, &pack_path, &assets).unwrap();

        let mut follow_up = sample_question("v2", "hash-v2");
        follow_up["id"] = serde_json::json!("phy:c7:002");
        follow_up["qno"] = serde_json::json!(2);
        follow_up["source_image"] = serde_json::json!("");
        follow_up["duplicate_of"] = serde_json::json!("phy:c7:001");
        write_pack(&pack_path, &[follow_up], "1.0.1", vec![], false).unwrap();

        import_pack(&conn, &pack_path, &assets).unwrap();
        let duplicate_of: Option<String> = conn
            .query_row(
                "SELECT duplicate_of FROM questions WHERE id = 'phy:c7:002'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(duplicate_of.as_deref(), Some("phy:c7:001"));
    }

    #[test]
    fn duplicate_target_must_exist_in_pack() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        let mut question = sample_question("v1", "hash-v1");
        question["duplicate_of"] = serde_json::json!("phy:missing:999");
        write_pack(&pack_path, &[question], "1.0.0", vec![], true).unwrap();

        let conn = open_in_memory().unwrap();
        let error = import_pack(&conn, &pack_path, &assets).unwrap_err();
        assert!(format!("{error}").contains("duplicate target"));
    }

    #[test]
    fn unsafe_archive_asset_path_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack_with_extra(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
            &[("assets/../evil.webp", b"evil")],
        )
        .unwrap();

        let conn = open_in_memory().unwrap();
        let error = import_pack(&conn, &pack_path, &assets).unwrap_err();
        assert!(format!("{error}").contains("unsafe asset path"));
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
        assert!(!dir.path().join("evil.webp").exists());
        assert!(!assets.join("../evil.webp").exists());
    }

    #[test]
    fn resolve_asset_path_keeps_files_under_assets_root() {
        let root = Path::new("/tmp/jee-assets");
        let resolved = resolve_asset_path(root, "assets/source/one.webp").unwrap();
        assert_eq!(resolved, root.join("source/one.webp"));
        assert!(resolve_asset_path(root, "assets/../outside.webp").is_err());
        assert!(resolve_asset_path(root, "source/one.webp").is_err());
    }

    #[test]
    fn seed_import_is_skipped_when_version_is_current() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let assets = dir.path().join("assets");
        write_pack(
            &pack_path,
            &[sample_question("v1", "hash-v1")],
            "1.0.0",
            vec![],
            true,
        )
        .unwrap();
        let conn = open_in_memory().unwrap();
        let first = import_seed_if_needed(&conn, &pack_path, &assets).unwrap();
        assert!(first.is_some());
        let second = import_seed_if_needed(&conn, &pack_path, &assets).unwrap();
        assert!(second.is_none());
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let dir = tempfile::tempdir().unwrap();
        let pack_path = dir.path().join("pack.jeepack");
        let file = File::create(&pack_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        zip.start_file("manifest.json", options).unwrap();
        zip.write_all(
            br#"{"schemaVersion":99,"packFormat":"jeepack","packVersion":"1","packId":"x","subject":"Physics","counts":{"questions":0}}"#,
        )
        .unwrap();
        zip.start_file("content.jsonl", options).unwrap();
        zip.finish().unwrap();
        let conn = open_in_memory().unwrap();
        assert!(import_pack(&conn, &pack_path, dir.path()).is_err());
    }
}
