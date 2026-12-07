use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

use crate::error::{CoreError, Result};
use crate::models::Meta;

pub const SCHEMA_VERSION: i64 = 9;

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_initial.sql"),
    include_str!("../migrations/002_review_metadata.sql"),
    include_str!("../migrations/003_coverage_indexes.sql"),
    include_str!("../migrations/004_practice_cycle.sql"),
    include_str!("../migrations/005_question_reports.sql"),
    include_str!("../migrations/006_exam_state.sql"),
    include_str!("../migrations/007_section_order.sql"),
    include_str!("../migrations/008_question_modes.sql"),
    include_str!("../migrations/009_remove_abandoned_attempts.sql"),
];

/// Open a file-backed SQLite database and apply migrations.
///
/// If the database already contains an older schema, a consistent snapshot is
/// written to `backups/` before any migration runs.
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            CoreError::InvalidData(format!(
                "could not create database directory {}: {err}",
                parent.display()
            ))
        })?;
    }

    let existed = path.exists();
    let conn = Connection::open(path)?;
    configure(&conn, true)?;
    if existed {
        backup_before_migration(&conn, path)?;
    }
    migrate(&conn)?;
    Ok(conn)
}

/// Snapshot an existing database before applying pending migrations.
///
/// Returns the backup path when a backup was required.
pub fn backup_before_migration(conn: &Connection, path: &Path) -> Result<Option<PathBuf>> {
    let version = schema_version(conn)?;
    let target = MIGRATIONS.len() as i64;
    if version == 0 || version >= target {
        return Ok(None);
    }

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let backup_dir = parent.join("backups");
    fs::create_dir_all(&backup_dir)?;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| CoreError::InvalidData(format!("system clock error: {err}")))?
        .as_millis();
    let destination = backup_dir.join(format!("jee-booster-schema-v{version}-{stamp}.sqlite"));

    // VACUUM INTO produces a transactionally consistent copy, including WAL data.
    conn.execute("VACUUM INTO ?1", [destination.to_string_lossy().as_ref()])
        .map_err(|err| {
            CoreError::Migration(format!(
                "could not back up schema v{version} to {}: {err}",
                destination.display()
            ))
        })?;

    prune_backups(&backup_dir, 5)?;
    Ok(Some(destination))
}

fn prune_backups(directory: &Path, keep: usize) -> Result<()> {
    let mut backups: Vec<PathBuf> = fs::read_dir(directory)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with("jee-booster-schema-v") && name.ends_with(".sqlite")
                })
        })
        .collect();
    backups.sort();
    while backups.len() > keep {
        let oldest = backups.remove(0);
        fs::remove_file(oldest)?;
    }
    Ok(())
}

/// Open an in-memory SQLite database and apply migrations.
pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    configure(&conn, false)?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn schema_version(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA user_version", [], |row| row.get(0))?)
}

pub fn migrate(conn: &Connection) -> Result<()> {
    apply_migrations(conn, MIGRATIONS)
}

/// Apply migrations in order. Each migration is transactional.
pub fn apply_migrations(conn: &Connection, migrations: &[&str]) -> Result<()> {
    let mut version = schema_version(conn)?;
    let target = migrations.len() as i64;

    while version < target {
        let index = version as usize;
        let tx = conn.unchecked_transaction()?;

        tx.execute_batch(migrations[index]).map_err(|err| {
            CoreError::Migration(format!("migration {} failed: {err}", version + 1))
        })?;

        tx.pragma_update(None, "user_version", version + 1)?;
        tx.commit()?;
        version += 1;
    }

    Ok(())
}

pub fn metadata(conn: &Connection) -> Result<Meta> {
    let question_count = conn.query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))?;
    Ok(Meta { question_count })
}

fn configure(conn: &Connection, file_backed: bool) -> Result<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.busy_timeout(Duration::from_secs(5))?;

    if file_backed {
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn table_exists(conn: &Connection, name: &str) -> bool {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            [name],
            |row| row.get::<_, bool>(0),
        )
        .unwrap_or(false)
    }

    #[test]
    fn migrates_empty_database() {
        let conn = open_in_memory().expect("in-memory database");

        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
        for table in [
            "subjects",
            "chapters",
            "questions",
            "question_answers",
            "coverage",
            "practice_items",
            "mistake_events",
            "attempts",
        ] {
            assert!(table_exists(&conn, table), "missing table {table}");
        }
    }

    #[test]
    fn migrate_is_idempotent() {
        let conn = open_in_memory().expect("in-memory database");
        migrate(&conn).expect("second migration run");
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn coverage_lookup_index_exists() {
        let conn = open_in_memory().expect("in-memory database");
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM sqlite_master
                    WHERE type = 'index' AND name = 'idx_coverage_question'
                )",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(exists);
    }

    #[test]
    fn section_order_migration_reorders_existing_attempts() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn, false).unwrap();
        apply_migrations(&conn, &MIGRATIONS[..6]).unwrap();
        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
            [],
        )
        .unwrap();
        for (id, q_type) in [("phy:q:1", "mcq"), ("phy:q:2", "numerical")] {
            conn.execute(
                "INSERT INTO questions (id, subject_id, type, stem_md)
                 VALUES (?1, 'phy', ?2, 'question')",
                [id, q_type],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO attempts (id, mode, started_at) VALUES ('a1', 'mini', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO attempt_questions (attempt_id, question_id, position)
             VALUES ('a1', 'phy:q:2', 1), ('a1', 'phy:q:1', 2)",
            [],
        )
        .unwrap();

        apply_migrations(&conn, MIGRATIONS).unwrap();
        let first: String = conn
            .query_row(
                "SELECT question_id FROM attempt_questions WHERE attempt_id = 'a1' AND position = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(first, "phy:q:1");
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn exam_state_columns_exist() {
        let conn = open_in_memory().expect("in-memory database");
        let attempt_columns: Vec<String> = conn
            .prepare("PRAGMA table_info(attempts)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        let question_columns: Vec<String> = conn
            .prepare("PRAGMA table_info(attempt_questions)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        assert!(attempt_columns.iter().any(|column| column == "begun"));
        for column in ["marked_for_review", "visited"] {
            assert!(question_columns.iter().any(|value| value == column));
        }
    }

    #[test]
    fn review_metadata_columns_exist() {
        let conn = open_in_memory().expect("in-memory database");
        let columns: Vec<String> = conn
            .prepare("PRAGMA table_info(questions)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        for column in ["crop_status", "figure_status", "reviewed"] {
            assert!(columns.iter().any(|value| value == column));
        }
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let conn = open_in_memory().expect("in-memory database");

        let result = conn.execute(
            "INSERT INTO chapters (id, subject_id, name, slug)
             VALUES ('c1', 'missing-subject', 'Chapter', 'chapter')",
            [],
        );

        assert!(result.is_err(), "foreign key should reject orphan chapter");
    }

    #[test]
    fn metadata_reports_empty_database() {
        let conn = open_in_memory().expect("in-memory database");
        let meta = metadata(&conn).expect("metadata");

        assert_eq!(meta.question_count, 0);
    }

    #[test]
    fn failed_migration_rolls_back() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn, false).unwrap();

        let migrations = [
            "CREATE TABLE good (id INTEGER PRIMARY KEY);",
            "CREATE TABLE broken (id INTEGER PRIMARY KEY;",
        ];

        let result = apply_migrations(&conn, &migrations);

        assert!(result.is_err());
        assert_eq!(schema_version(&conn).unwrap(), 1);
        assert!(table_exists(&conn, "good"));
        assert!(!table_exists(&conn, "broken"));
    }

    #[test]
    fn file_database_uses_wal_and_creates_parent() {
        let dir = tempfile::tempdir().unwrap();
        let path: PathBuf = dir.path().join("nested").join("jee-booster.sqlite");

        let conn = open(&path).expect("file database");
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();

        assert_eq!(mode.to_lowercase(), "wal");
        assert!(path.exists());
    }

    #[test]
    fn backup_is_created_before_migration() {
        let dir = tempfile::tempdir().unwrap();
        let path: PathBuf = dir.path().join("jee-booster.sqlite");

        let conn = Connection::open(&path).unwrap();
        configure(&conn, true).unwrap();
        apply_migrations(&conn, &MIGRATIONS[..1]).unwrap();
        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
            [],
        )
        .unwrap();
        assert_eq!(schema_version(&conn).unwrap(), 1);
        drop(conn);

        let conn = open(&path).expect("migrate to current schema");
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);

        let backups: Vec<PathBuf> = fs::read_dir(dir.path().join("backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(backups.len(), 1, "expected exactly one migration backup");

        let backup = Connection::open(&backups[0]).unwrap();
        assert_eq!(schema_version(&backup).unwrap(), 1);
        let subjects: i64 = backup
            .query_row("SELECT COUNT(*) FROM subjects", [], |row| row.get(0))
            .unwrap();
        assert_eq!(subjects, 1, "backup should contain pre-migration data");
    }

    #[test]
    fn rank_booster_attempt_and_solution_text_are_supported() {
        let conn = open_in_memory().expect("in-memory database");
        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO questions (id, subject_id, type, stem_md, solution_md)
             VALUES ('phy:rank:1', 'phy', 'mcq', 'A rank booster question', 'A written solution')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO attempts (id, mode, started_at)
             VALUES ('a1', 'rank_booster', datetime('now'))",
            [],
        )
        .unwrap();

        let solution: String = conn
            .query_row(
                "SELECT solution_md FROM questions WHERE id = 'phy:rank:1'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(solution, "A written solution");
    }

    #[test]
    fn new_question_is_unique_and_answer_range_is_stored() {
        let conn = open_in_memory().expect("in-memory database");
        conn.execute(
            "INSERT INTO subjects (id, code, name) VALUES ('phy', 'physics', 'Physics')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO questions (id, subject_id, type, stem_md)
             VALUES ('phy:test:1', 'phy', 'numerical', 'A question')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO question_answers
                (question_id, kind, min_value, max_value, tolerance)
             VALUES ('phy:test:1', 'range', 266, 267, 0)",
            [],
        )
        .unwrap();

        let (min, max): (f64, f64) = conn
            .query_row(
                "SELECT min_value, max_value FROM question_answers WHERE question_id = 'phy:test:1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();

        assert_eq!((min, max), (266.0, 267.0));
    }
}
