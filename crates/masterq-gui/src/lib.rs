//! MasterQ desktop GUI (Tauri). The frontend in `ui/` is plain HTML/JS; all audio work happens in
//! `masterq-core` via the commands below.
pub mod ops;

use masterq_core::Preset;
use ops::{Capabilities, Failure, Loaded, MasterRequest, MasterResult};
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
async fn load(app: AppHandle, path: PathBuf) -> Result<Loaded, Failure> {
    tauri::async_runtime::spawn_blocking(move || {
        ops::load_path(&path, |p| {
            let _ = app.emit("load://progress", p);
        })
    })
    .await
    .map_err(|e| Failure::Other(e.to_string()))?
}

/// Raw bytes (see [`ops::pcm`]), not JSON: a track is tens of megabytes.
#[tauri::command]
async fn pcm(path: PathBuf) -> Result<tauri::ipc::Response, Failure> {
    tauri::async_runtime::spawn_blocking(move || ops::pcm(&path))
        .await
        .map_err(|e| Failure::Other(e.to_string()))?
        .map(tauri::ipc::Response::new)
}

#[tauri::command]
async fn master(app: AppHandle, args: MasterArgs) -> Result<MasterResult, Failure> {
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
    .map_err(|e| Failure::Other(e.to_string()))?
}

/// Start the version an update has just installed.
#[tauri::command]
fn restart(app: AppHandle) {
    app.restart();
}

/// Only an installed app may replace itself. On macOS the updater replaces the folder of an unbundled
/// executable, so an update under `cargo run` would wipe `target/debug`.
fn is_installed() -> bool {
    if cfg!(target_os = "macos") {
        std::env::current_exe().is_ok_and(|exe| ops::in_app_bundle(&exe))
    } else {
        tauri::utils::platform::bundle_type().is_some()
    }
}

pub fn run() {
    let mut builder = tauri::Builder::default();
    if is_installed() {
        // Without the plugin the frontend finds no `updater` API and hides the update controls.
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            capabilities,
            load,
            pcm,
            master,
            restart
        ])
        .run(tauri::generate_context!())
        .expect("error while running MasterQ");
}
