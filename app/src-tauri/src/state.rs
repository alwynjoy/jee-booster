use std::path::PathBuf;

use serde::Serialize;

pub struct AppState {
    pub db_path: PathBuf,
    pub data_dir: PathBuf,
    pub assets_dir: PathBuf,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPaths {
    pub data_dir: String,
}
