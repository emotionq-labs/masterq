//! masterq desktop GUI (Tauri). The frontend in `ui/` is plain HTML/JS; all audio work happens in
//! `masterq-core` via the commands below.
pub mod ops;

use masterq_core::Preset;
use ops::{Capabilities, MasterRequest, MasterResult, Recommended};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
struct Progress {
    index: usize,
    total: usize,
    file: String,
}

#[derive(Deserialize)]
struct MasterArgs {
    path: PathBuf,
    out_dir: Option<PathBuf>,
    preset: Preset,
    concat: bool,
    dry_run: bool,
}

#[tauri::command]
fn capabilities() -> Capabilities {
    ops::capabilities()
}

#[tauri::command]
async fn analyze(path: PathBuf) -> Result<Vec<masterq_core::Analysis>, String> {
    tauri::async_runtime::spawn_blocking(move || ops::analyze_path(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn recommend(path: PathBuf, goal: String) -> Result<Recommended, String> {
    tauri::async_runtime::spawn_blocking(move || ops::recommend_path(&path, &goal))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn master(app: AppHandle, args: MasterArgs) -> Result<MasterResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let req = MasterRequest {
            path: args.path,
            out_dir: args.out_dir,
            preset: args.preset,
            concat: args.concat,
            dry_run: args.dry_run,
        };
        ops::master_path(&req, |index, total, file| {
            let _ = app.emit(
                "master://progress",
                Progress {
                    index,
                    total,
                    file: file.to_string(),
                },
            );
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            capabilities,
            analyze,
            recommend,
            master
        ])
        .run(tauri::generate_context!())
        .expect("error while running masterq");
}
