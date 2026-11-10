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
                Ok(info) => ProbeResult { path: p, info: Some(info), error: None },
                Err(e) => ProbeResult { path: p, info: None, error: Some(e) },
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

/// Paths of files currently on the clipboard (Explorer "Copy"). Windows only;
/// other platforms return an empty list and the UI falls back to pasted text.
#[tauri::command]
fn clipboard_paths() -> Vec<String> {
    #[cfg(windows)]
    {
        let list: Vec<String> =
            clipboard_win::get_clipboard(clipboard_win::formats::FileList).unwrap_or_default();
        return list;
    }
    #[allow(unreachable_code)]
    Vec::new()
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
        .invoke_handler(tauri::generate_handler![probe_images, save_crop, clipboard_paths])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
