mod clipboard;
mod imaging;
mod jpeg_meta;
mod protocol;

use imaging::{ProbeResult, SaveRequest, SaveResult};

#[tauri::command]
async fn probe_images(paths: Vec<String>) -> Vec<ProbeResult> {
    tauri::async_runtime::spawn_blocking(move || {
        paths
            .into_iter()
            .map(|p| match imaging::probe(&p) {
                Ok(info) => ProbeResult {
                    path: p,
                    info: Some(info),
                    error: None,
                },
                Err(e) => ProbeResult {
                    path: p,
                    info: None,
                    error: Some(e),
                },
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
async fn save_crop(req: SaveRequest) -> Result<SaveResult, String> {
    tauri::async_runtime::spawn_blocking(move || imaging::save_crop(&req))
        .await
        .map_err(|e| e.to_string())?
}

/// Paths of files copied in Explorer / the file manager (see `clipboard.rs`).
/// Sync on purpose: GTK's clipboard must be used from the main thread.
#[tauri::command]
fn clipboard_paths() -> Vec<String> {
    clipboard::file_paths()
}

/// Saves image pixels on the clipboard (a screenshot) as a PNG in the temp
/// folder and returns its path; `None` when the clipboard holds no image.
/// Sync for the same reason as `clipboard_paths`.
#[tauri::command]
fn clipboard_image() -> Result<Option<String>, String> {
    clipboard::save_image()
}

/// Plain text on the clipboard, which may be image paths; `None` without any.
/// Sync for the same reason as `clipboard_paths`.
#[tauri::command]
fn clipboard_text() -> Option<String> {
    clipboard::text()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("preview", |_ctx, request, responder| {
            let uri = request.uri().clone();
            std::thread::spawn(move || responder.respond(protocol::serve(&uri)));
        })
        .invoke_handler(tauri::generate_handler![
            probe_images,
            save_crop,
            clipboard_paths,
            clipboard_image,
            clipboard_text
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
