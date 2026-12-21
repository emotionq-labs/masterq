//! MasterQ desktop GUI (Tauri). The frontend in `ui/` is plain HTML/JS; all audio work happens in
//! `masterq-core` via the commands below.
pub mod ops;

use masterq_core::Preset;
use ops::{Capabilities, Loaded, MasterRequest, MasterResult};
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
async fn load(path: PathBuf) -> Result<Loaded, String> {
    tauri::async_runtime::spawn_blocking(move || ops::load_path(&path))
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

/// Start the version an update has just installed.
#[tauri::command]
fn restart(app: AppHandle) {
    app.restart();
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            capabilities,
            load,
            master,
            restart
        ])
        .run(tauri::generate_context!())
        .expect("error while running MasterQ");
}
