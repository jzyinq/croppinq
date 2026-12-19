//! `preview://` scheme: serves original image bytes (so the webview shows the
//! real pixels) and small cached thumbnails for the filmstrip.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use percent_encoding::percent_decode_str;
use tauri::http::{Response, StatusCode, Uri};

type Cache = Mutex<HashMap<(PathBuf, u32), (SystemTime, Arc<Vec<u8>>)>>;
static THUMBS: LazyLock<Cache> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn serve(uri: &Uri) -> Response<Vec<u8>> {
    let raw = uri.path().trim_start_matches('/');
    let path = PathBuf::from(percent_decode_str(raw).decode_utf8_lossy().into_owned());
    let thumb: Option<u32> = uri
        .query()
        .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("thumb=")))
        .and_then(|v| v.parse().ok());

    let result = match thumb {
        Some(size) => thumbnail(&path, size.clamp(32, 1024)).map(|b| (b, "image/jpeg")),
        None => std::fs::read(&path)
            .map(|b| (b, content_type(&path)))
            .map_err(|e| e.to_string()),
    };

    match result {
        Ok((body, ct)) => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", ct)
            .header("Access-Control-Allow-Origin", "*")
            .header("Cache-Control", "no-cache")
            .body(body)
            .unwrap(),
        Err(e) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header("Content-Type", "text/plain")
            .header("Access-Control-Allow-Origin", "*")
            .body(e.into_bytes())
            .unwrap(),
    }
}

fn content_type(p: &Path) -> &'static str {
    match p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "application/octet-stream",
    }
}

fn thumbnail(path: &Path, size: u32) -> Result<Vec<u8>, String> {
    let mtime = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map_err(|e| e.to_string())?;
    let key = (path.to_path_buf(), size);
    if let Some((t, bytes)) = THUMBS.lock().unwrap().get(&key)
        && *t == mtime
    {
        return Ok(bytes.as_ref().clone());
    }
    let (img, _, _) = crate::imaging::load_oriented(path)?;
    let small = img.thumbnail(size, size).to_rgb8();
    let mut buf = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 82);
    small.write_with_encoder(enc).map_err(|e| e.to_string())?;
    let arc = Arc::new(buf);
    let mut cache = THUMBS.lock().unwrap();
    if cache.len() > 512 {
        cache.clear();
    }
    cache.insert(key, (mtime, arc.clone()));
    Ok(arc.as_ref().clone())
}
