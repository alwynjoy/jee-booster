//! P5 coverage/selection walkthrough against the real seed pack.
//!
//! Run from `app/`:
//!   cargo run -p jee-booster-core --example coverage_walkthrough
//!
//! The example is intentionally read-only on the repository: it imports into
//! an isolated in-memory database and a temporary assets directory.

use std::path::PathBuf;

use jee_booster_core::{
    ChapterAllocation, Eligibility, Mode, Scope, SelectionRequest, TypeMix, db, import,
    jee_physics_weights, progress, record_selected, reset_coverage, select,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("walkthrough failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> jee_booster_core::Result<()> {
    let pack = std::env::var("JEE_BOOSTER_SEED_PACK")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/seed.jeepack")
        });
    if !pack.exists() {
        return Err(jee_booster_core::CoreError::InvalidData(
            "seed pack not found; set JEE_BOOSTER_SEED_PACK".into(),
        ));
    }
    let assets = tempfile::tempdir()?;
    let conn = db::open_in_memory()?;
    let imported = import::import_pack(&conn, &pack, assets.path())?;
    println!(
        "imported {} questions from {}",
        imported.new_questions, imported.version
    );

    let scope = Scope {
        subject_id: Some("phy".to_string()),
        ..Default::default()
    };

    let mut request = SelectionRequest {
        mode: Mode::Mini,
        scope: scope.clone(),
        eligibility: Eligibility::Test,
        count: 10,
        allocation: ChapterAllocation::Weighted(jee_physics_weights()),
        type_mix: Some(TypeMix::new(0.7, 0.3, 0.0)),
        seed: 2026,
    };

    let first = select(&conn, &request)?;
    println!(
        "mini pass 1: min_cycle={} selected={} warnings={:?}",
        first.min_cycle, first.selected_count, first.warnings
    );
    for chapter in first.chapters.iter().filter(|chapter| chapter.selected > 0) {
        println!(
            "  {:28} selected={} available={} weight={:.1}",
            chapter.chapter_id, chapter.selected, chapter.available, chapter.weight
        );
    }
    println!(
        "  types: {}",
        first
            .types
            .iter()
            .filter(|entry| entry.selected > 0)
            .map(|entry| format!("{}={}", entry.q_type, entry.selected))
            .collect::<Vec<_>>()
            .join(", ")
    );

    let first_ids: Vec<String> = first
        .questions
        .iter()
        .map(|question| question.id.clone())
        .collect();
    record_selected(
        &conn,
        Mode::Mini,
        first.min_cycle,
        &first_ids,
        "2026-01-01 10:00:00",
    )?;
    let after_first = progress(&conn, Mode::Mini, &scope, Eligibility::Test)?;
    println!(
        "  after pass: seen={} unseen={} percent={:.2}%",
        after_first.seen, after_first.unseen, after_first.percent
    );

    request.seed = 2027;
    let second = select(&conn, &request)?;
    let repeats = second
        .questions
        .iter()
        .filter(|question| first_ids.contains(&question.id))
        .count();
    println!(
        "mini pass 2: selected={} repeats={} min_cycle={}",
        second.selected_count, repeats, second.min_cycle
    );
    if repeats != 0 {
        return Err(jee_booster_core::CoreError::InvalidData(
            "walkthrough repeated a question before scope exhaustion".into(),
        ));
    }

    let reset_rows = reset_coverage(&conn, Mode::Mini, &scope)?;
    println!("reset mini: advanced {reset_rows} rows without deleting history");

    let revision = record_selected(
        &conn,
        Mode::Revision,
        first.min_cycle,
        &first_ids,
        "2026-01-02 10:00:00",
    )?;
    println!("revision coverage writes: {revision}");

    let rank_request = SelectionRequest {
        mode: Mode::RankBooster,
        scope: Scope {
            subject_id: Some("phy".to_string()),
            collections: vec!["phy:c11".to_string()],
            ..Default::default()
        },
        eligibility: Eligibility::Test,
        count: 5,
        allocation: ChapterAllocation::Equal,
        type_mix: None,
        seed: 11,
    };
    let rank = select(&conn, &rank_request)?;
    println!(
        "rank booster: selected={} min_cycle={} warnings={:?}",
        rank.selected_count, rank.min_cycle, rank.warnings
    );

    println!("walkthrough ok");
    Ok(())
}
