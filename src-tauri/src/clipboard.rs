//! Reading the system clipboard: lists of copied files (Explorer / file
//! manager "Copy"), plain text (image paths) and raw image pixels (screenshot
//! tools). Pasted pixels are
//! written to a PNG in the temp folder so the rest of the app can treat them as
//! an ordinary file on disk.
//!
//! The command wrappers in `lib.rs` are sync on purpose: Tauri runs sync
//! commands on the main thread, which GTK's clipboard requires.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Paths of files currently on the clipboard. Empty when there are none or the
/// platform isn't supported (the UI then falls back to pasted text).
pub fn file_paths() -> Vec<String> {
    #[cfg(windows)]
    {
        return clipboard_win::get_clipboard(clipboard_win::formats::FileList).unwrap_or_default();
    }
    #[cfg(target_os = "linux")]
    {
        use gtk::{gdk, glib};
        if !gtk::is_initialized_main_thread() {
            return Vec::new();
        }
        return gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD)
            .wait_for_uris()
            .iter()
            .filter_map(|uri| glib::filename_from_uri(uri).ok())
            .filter_map(|(path, _host)| path.into_os_string().into_string().ok())
            .collect();
    }
    #[allow(unreachable_code)]
    Vec::new()
}

/// Plain text on the clipboard. `None` when there is none or the platform isn't
/// supported. The webview can't be relied on for this: WebKitGTK rejects
/// `navigator.clipboard.readText()`.
pub fn text() -> Option<String> {
    #[cfg(windows)]
    {
        return clipboard_win::get_clipboard_string().ok();
    }
    #[cfg(target_os = "linux")]
    {
        use gtk::gdk;
        if !gtk::is_initialized_main_thread() {
            return None;
        }
        return gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD)
            .wait_for_text()
            .map(Into::into);
    }
    #[allow(unreachable_code)]
    None
}

/// If the clipboard holds an image (not a file), save it as a PNG in the temp
/// folder and return its path. `Ok(None)` when there is no image.
pub fn save_image() -> Result<Option<String>, String> {
    let Some(png) = image_as_png()? else {
        return Ok(None);
    };
    let dir = std::env::temp_dir().join("croppinq");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Can't create {}: {e}", dir.display()))?;
    let path = write_unique(&dir, &png)?;
    Ok(Some(path.to_string_lossy().into_owned()))
}

/// The clipboard image as PNG bytes. Prefers PNG data the source already
/// offers (kept byte-for-byte, alpha included); otherwise converts.
fn image_as_png() -> Result<Option<Vec<u8>>, String> {
    #[cfg(windows)]
    {
        use clipboard_win::formats::{Bitmap, RawData};
        // Snipping Tool, browsers etc. register a "PNG" format next to CF_DIB.
        if let Some(fmt) = clipboard_win::register_format("PNG") {
            if let Ok(bytes) = clipboard_win::get_clipboard::<Vec<u8>, _>(RawData(fmt.get())) {
                if bytes.starts_with(PNG_MAGIC) {
                    return Ok(Some(bytes));
                }
            }
        }
        // PrtScn and most other apps: CF_DIB, which clipboard-win hands back as a BMP file.
        return match clipboard_win::get_clipboard::<Vec<u8>, _>(Bitmap) {
            Ok(bmp) if !bmp.is_empty() => bmp_to_png(&bmp).map(Some),
            _ => Ok(None),
        };
    }
    #[cfg(target_os = "linux")]
    {
        use gtk::gdk;
        if !gtk::is_initialized_main_thread() {
            return Ok(None);
        }
        let cb = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
        if let Some(sel) = cb.wait_for_contents(&gdk::Atom::intern("image/png")) {
            let bytes = sel.data();
            if bytes.starts_with(PNG_MAGIC) {
                return Ok(Some(bytes));
            }
        }
        // Any other image type GTK can read (image/bmp, image/jpeg, …).
        return match cb.wait_for_image() {
            Some(pixbuf) => pixbuf
                .save_to_bufferv("png", &[])
                .map(Some)
                .map_err(|e| format!("Can't convert the clipboard image: {e}")),
            None => Ok(None),
        };
    }
    #[allow(unreachable_code)]
    Ok(None)
}

#[cfg(any(windows, test))]
fn bmp_to_png(bmp: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::load_from_memory_with_format(bmp, image::ImageFormat::Bmp)
        .map_err(|e| format!("Can't read the clipboard image: {e}"))?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| format!("Can't convert the clipboard image: {e}"))?;
    Ok(out.into_inner())
}

/// Writes `pasted-YYYY-MM-DD_HHMMSS.png` (UTC), adding ` (n)` if it exists.
fn write_unique(dir: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let stem = format!("pasted-{}", utc_stamp(secs));
    for n in 0..1000 {
        let name = if n == 0 {
            format!("{stem}.png")
        } else {
            format!("{stem} ({n}).png")
        };
        let path = dir.join(name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                use std::io::Write;
                f.write_all(bytes)
                    .map_err(|e| format!("Can't write {}: {e}", path.display()))?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Can't write {}: {e}", path.display())),
        }
    }
    Err("Too many pasted images with the same timestamp".into())
}

/// Unix seconds → `YYYY-MM-DD_HHMMSS` in UTC (civil-from-days, no date crate needed).
fn utc_stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02}_{:02}{:02}{:02}",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamp_formats_dates() {
        assert_eq!(utc_stamp(0), "1970-01-01_000000");
        assert_eq!(utc_stamp(951_782_400), "2000-02-29_000000");
        assert_eq!(utc_stamp(1_797_495_382), "2026-12-17_081622");
    }

    #[test]
    fn write_unique_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("croppinq-paste-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = write_unique(&dir, b"one").unwrap();
        let b = write_unique(&dir, b"two").unwrap();
        assert_ne!(a, b);
        assert_eq!(std::fs::read(&a).unwrap(), b"one");
        assert_eq!(std::fs::read(&b).unwrap(), b"two");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bmp_converts_to_identical_png_pixels() {
        let src =
            image::RgbImage::from_fn(5, 3, |x, y| image::Rgb([x as u8 * 40, y as u8 * 80, 7]));
        let mut bmp = std::io::Cursor::new(Vec::new());
        src.write_to(&mut bmp, image::ImageFormat::Bmp).unwrap();
        let png = bmp_to_png(bmp.get_ref()).unwrap();
        assert!(png.starts_with(PNG_MAGIC));
        let back = image::load_from_memory(&png).unwrap().to_rgb8();
        assert_eq!(back, src);
    }
}
