mod commands;
mod state;

use std::fs;
use std::path::PathBuf;

use tauri::Manager;

use jee_booster_core::{db, import};

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let assets_dir = data_dir.join("assets");
            fs::create_dir_all(&assets_dir)?;

            let db_path = data_dir.join("jee-booster.sqlite");
            let conn = db::open(&db_path)?;

            let seed_path = std::env::var("JEE_BOOSTER_SEED_PACK")
                .ok()
                .map(PathBuf::from)
                .or_else(|| {
                    app.path()
                        .resource_dir()
                        .ok()
                        .map(|dir| dir.join("seed.jeepack"))
                        .filter(|path| path.exists())
                })
                .or_else(|| {
                    let fallback =
                        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/seed.jeepack");
                    fallback.exists().then_some(fallback)
                });

            if let Some(seed_path) = seed_path {
                match import::import_seed_if_needed(&conn, &seed_path, &assets_dir) {
                    Ok(Some(result)) => eprintln!(
                        "seed pack imported: {} new, {} updated, {} unchanged",
                        result.new_questions, result.updated_questions, result.unchanged_questions
                    ),
                    Ok(None) => eprintln!("seed pack already current"),
                    Err(error) => eprintln!("seed pack import failed: {error}"),
                }
            } else {
                eprintln!("no seed pack found; starting with an empty bank");
            }
            drop(conn);

            app.manage(AppState {
                db_path,
                data_dir,
                assets_dir,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_meta,
            commands::get_app_paths,
            commands::preview_content_pack,
            commands::import_content_pack,
            commands::list_subjects,
            commands::list_chapters,
            commands::list_collections,
            commands::list_rank_chapters,
            commands::browse_questions,
            commands::get_question_detail,
            commands::report_question,
            commands::unreport_question,
            commands::list_reported_questions,
            commands::list_question_reports,
            commands::preview_test,
            commands::preview_multi_test,
            commands::create_multi_test,
            commands::get_coverage_progress,
            commands::create_test,
            commands::create_revision_attempt,
            commands::begin_attempt,
            commands::set_question_mark,
            commands::mark_question_visited,
            commands::get_exam_attempt,
            commands::save_response,
            commands::submit_attempt,
            commands::get_attempt_results,
            commands::review_attempt,
            commands::delete_attempt,
            commands::discard_attempt,
            commands::list_history,
            commands::start_practice,
            commands::next_practice_question,
            commands::get_practice_item,
            commands::check_practice_answer,
            commands::get_practice_session,
            commands::end_practice_session,
            commands::list_mistakes,
            commands::list_bookmarks,
            commands::set_bookmark,
            commands::list_revision_questions,
            commands::list_weak_chapters,
            commands::reset_coverage,
            commands::preview_custom_import,
            commands::import_custom_questions,
            commands::get_settings,
            commands::update_setting,
            commands::export_progress,
            commands::import_progress,
            commands::reset_student_data,
            commands::report_frontend_error,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running JEE Booster");
}
