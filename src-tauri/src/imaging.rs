//! Probe images, crop them and write the result back to disk.

use std::fs;
use std::path::{Path, PathBuf};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use img_parts::ImageEXIF;
use img_parts::ImageICC;
use serde::{Deserialize, Serialize};

use crate::jpeg_meta::{self, JpegInfo};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfo {
    pub path: String,
    pub dir: String,
    pub name: String,
    pub stem: String,
    pub ext: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub file_size: u64,
    pub oriented: bool,
    pub jpeg: Option<JpegInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub path: String,
    pub info: Option<ImageInfo>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputSpec {
    /// "beside" (next to the source) or "folder" (a chosen directory).
    pub mode: String,
    pub folder: Option<String>,
    /// Already-expanded suffix inserted before the extension, may be empty.
    pub suffix: String,
    pub overwrite: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRequest {
    pub path: String,
    pub crop: Crop,
    pub output: OutputSpec,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    pub out_path: String,
    pub bytes: u64,
    pub width: u32,
    pub height: u32,
    pub warnings: Vec<String>,
}

fn format_of(path: &Path) -> Result<ImageFormat, String> {
    let reader = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    match reader.format() {
        Some(f @ (ImageFormat::Jpeg | ImageFormat::Png)) => Ok(f),
        Some(f) => Err(format!(
            "unsupported format {:?} (only JPEG and PNG for now)",
            f
        )),
        None => Err("not a recognised image".into()),
    }
}

pub fn probe(path: &str) -> Result<ImageInfo, String> {
    let p = Path::new(path);
    let meta = fs::metadata(p).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a file".into());
    }
    let format = format_of(p)?;
    let reader = ImageReader::open(p)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let (mut w, mut h) = decoder.dimensions();
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let oriented = !matches!(orientation, Orientation::NoTransforms);
    if matches!(
        orientation,
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    ) {
        std::mem::swap(&mut w, &mut h);
    }

    let jpeg = if format == ImageFormat::Jpeg {
        // Headers live in the first few hundred KB; read a bounded prefix.
        let bytes = read_prefix(p, 2 * 1024 * 1024)?;
        jpeg_meta::sniff(&bytes)
    } else {
        None
    };

    Ok(ImageInfo {
        path: path.to_string(),
        dir: p
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default(),
        name: p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        stem: p
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ext: p
            .extension()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default(),
        width: w,
        height: h,
        format: match format {
            ImageFormat::Jpeg => "jpeg",
            _ => "png",
        }
        .into(),
        file_size: meta.len(),
        oriented,
        jpeg,
    })
}

fn read_prefix(p: &Path, max: usize) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let f = fs::File::open(p).map_err(|e| e.to_string())?;
    let mut buf = Vec::with_capacity(max.min(1 << 20));
    f.take(max as u64)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    Ok(buf)
}

/// Decode with EXIF orientation applied, so pixel coordinates match what the
/// webview displays.
pub fn load_oriented(path: &Path) -> Result<(DynamicImage, Orientation, ImageFormat), String> {
    let format = format_of(path)?;
    let reader = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    img.apply_orientation(orientation);
    Ok((img, orientation, format))
}

pub fn save_crop(req: &SaveRequest) -> Result<SaveResult, String> {
    let src = Path::new(&req.path);
    let (img, orientation, format) = load_oriented(src)?;
    let (iw, ih) = (img.width(), img.height());
    let c = req.crop;
    if c.w == 0 || c.h == 0 || c.x + c.w > iw || c.y + c.h > ih {
        return Err(format!(
            "crop {}x{} at {},{} is outside the {}x{} image",
            c.w, c.h, c.x, c.y, iw, ih
        ));
    }
    let cropped = img.crop_imm(c.x, c.y, c.w, c.h);
    drop(img);

    let out_path = resolve_output(src, &req.output)?;
    let mut warnings = Vec::new();

    let bytes: Vec<u8> = match format {
        ImageFormat::Jpeg => {
            let src_bytes = fs::read(src).map_err(|e| e.to_string())?;
            let info = jpeg_meta::sniff(&src_bytes);
            let encoded = encode_jpeg(&cropped, info.as_ref())?;
            attach_jpeg_metadata(&src_bytes, encoded, orientation, &info, &mut warnings)
        }
        _ => {
            let mut buf = Vec::new();
            let enc = PngEncoder::new_with_quality(
                &mut buf,
                CompressionType::Default,
                FilterType::Adaptive,
            );
            cropped.write_with_encoder(enc).map_err(|e| e.to_string())?;
            buf
        }
    };

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, &bytes).map_err(|e| format!("write {}: {}", out_path.display(), e))?;

    Ok(SaveResult {
        out_path: out_path.to_string_lossy().into_owned(),
        bytes: bytes.len() as u64,
        width: c.w,
        height: c.h,
        warnings,
    })
}

fn encode_jpeg(img: &DynamicImage, info: Option<&JpegInfo>) -> Result<Vec<u8>, String> {
    use jpeg_encoder::{ColorType, Encoder, QuantizationTableType, SamplingFactor};

    if img.width() > u16::MAX as u32 || img.height() > u16::MAX as u32 {
        return Err("crop larger than 65535px cannot be stored as JPEG".into());
    }
    let quality = info.map(|i| i.quality).unwrap_or(92);
    let mut buf = Vec::with_capacity(1 << 20);
    let mut enc = Encoder::new(&mut buf, quality);

    if let Some(i) = info {
        if let (Some(l), Some(c)) = (i.luma_table, i.chroma_table) {
            enc.set_quantization_tables(
                QuantizationTableType::Custom(Box::new(l)),
                QuantizationTableType::Custom(Box::new(c)),
            );
        }
        enc.set_sampling_factor(match (i.h_samp, i.v_samp) {
            (1, 1) => SamplingFactor::F_1_1,
            (2, 1) => SamplingFactor::F_2_1,
            (1, 2) => SamplingFactor::F_1_2,
            _ => SamplingFactor::F_2_2,
        });
        enc.set_progressive(i.progressive);
    }

    let (w, h) = (img.width() as u16, img.height() as u16);
    match img {
        DynamicImage::ImageLuma8(l) => enc.encode(l.as_raw(), w, h, ColorType::Luma),
        DynamicImage::ImageLumaA8(_)
        | DynamicImage::ImageLuma16(_)
        | DynamicImage::ImageLumaA16(_) => {
            enc.encode(img.to_luma8().as_raw(), w, h, ColorType::Luma)
        }
        DynamicImage::ImageRgb8(r) => enc.encode(r.as_raw(), w, h, ColorType::Rgb),
        _ => enc.encode(img.to_rgb8().as_raw(), w, h, ColorType::Rgb),
    }
    .map_err(|e| e.to_string())?;
    Ok(buf)
}

/// Copy EXIF + ICC from the source JPEG onto the freshly encoded one.
fn attach_jpeg_metadata(
    src_bytes: &[u8],
    encoded: Vec<u8>,
    orientation: Orientation,
    info: &Option<JpegInfo>,
    warnings: &mut Vec<String>,
) -> Vec<u8> {
    use img_parts::jpeg::Jpeg;
    let Ok(src) = Jpeg::from_bytes(src_bytes.to_vec().into()) else {
        return encoded;
    };
    let Ok(mut out) = Jpeg::from_bytes(encoded.clone().into()) else {
        return encoded;
    };
    if matches!(orientation, Orientation::NoTransforms) {
        out.set_exif(src.exif());
    } else if src.exif().is_some() {
        warnings.push(
            "EXIF dropped: source had an orientation tag that was baked into the pixels".into(),
        );
    }
    out.set_icc_profile(src.icc_profile());
    if info.as_ref().map(|i| i.mpf).unwrap_or(false) {
        warnings.push("Ultra HDR / MPF gain map not carried over (SDR output)".into());
    }
    out.encoder().bytes().to_vec()
}

fn resolve_output(src: &Path, spec: &OutputSpec) -> Result<PathBuf, String> {
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or("crop".into());
    let ext = src
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir: PathBuf = match spec.mode.as_str() {
        "folder" => match &spec.folder {
            Some(f) if !f.trim().is_empty() => PathBuf::from(f),
            _ => return Err("no output folder chosen".into()),
        },
        _ => src
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    let file = |s: &str| {
        if ext.is_empty() {
            format!("{stem}{}{s}", spec.suffix)
        } else {
            format!("{stem}{}{s}.{ext}", spec.suffix)
        }
    };
    let mut out = dir.join(file(""));
    if same_file(&out, src) {
        return Err("output would overwrite the source file; add a suffix or pick a folder".into());
    }
    if out.exists() && !spec.overwrite {
        let mut n = 1;
        loop {
            let cand = dir.join(file(&format!(" ({n})")));
            if !cand.exists() {
                out = cand;
                break;
            }
            n += 1;
        }
    }
    Ok(out)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEAM: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/steam_q90_420.jpg"
    );

    /// Fresh, empty temp dir per test: tests run in parallel, so they must not share one.
    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("croppinq-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn spec(mode: &str, folder: Option<&Path>, suffix: &str, overwrite: bool) -> OutputSpec {
        OutputSpec {
            mode: mode.into(),
            folder: folder.map(|f| f.to_string_lossy().into_owned()),
            suffix: suffix.into(),
            overwrite,
        }
    }

    fn roundtrip(src: &str, name: &str) -> (JpegInfo, JpegInfo, Vec<u8>) {
        let dir = tmp(name);
        let info = probe(src).expect("probe");
        let crop = Crop {
            x: 7,
            y: 5,
            w: info.width / 2 + 3,
            h: info.height / 2 + 1,
        };
        let res = save_crop(&SaveRequest {
            path: src.into(),
            crop,
            output: OutputSpec {
                mode: "folder".into(),
                folder: Some(dir.to_string_lossy().into()),
                suffix: "_t".into(),
                overwrite: false,
            },
        })
        .expect("save");
        assert_eq!((res.width, res.height), (crop.w, crop.h));
        let out = fs::read(&res.out_path).unwrap();
        let a = jpeg_meta::sniff(&fs::read(src).unwrap()).unwrap();
        let b = jpeg_meta::sniff(&out).unwrap();
        let outinfo = probe(&res.out_path).unwrap();
        assert_eq!((outinfo.width, outinfo.height), (crop.w, crop.h));
        (a, b, out)
    }

    #[test]
    fn steam_jpeg_keeps_quant_and_subsampling() {
        // The fixture is committed, so a missing file is a failure, not a skip.
        assert!(Path::new(STEAM).exists(), "missing fixture {STEAM}");
        let (a, b, _) = roundtrip(STEAM, "steam");
        assert_eq!(
            a.luma_table, b.luma_table,
            "luma quant table must match source"
        );
        assert_eq!(
            a.chroma_table, b.chroma_table,
            "chroma quant table must match source"
        );
        assert_eq!(a.subsampling, b.subsampling);
        assert_eq!(a.progressive, b.progressive);
        assert_eq!(a.quality, b.quality);
    }

    /// Needs a local Ultra HDR screenshot that isn't in the repo (too big / personal), so it is
    /// skipped by default. Run with `cargo test -- --ignored` on the Windows dev machine.
    #[test]
    #[ignore = "needs a local Ultra HDR screenshot"]
    fn nvidia_ultrahdr_keeps_icc_444() {
        let src = r"H:\GameDVR\S.T.A.L.K.E.R. 2  Heart of Chornobyl\S.T.A.L.K.E.R. 2  Heart of Chornobyl Screenshot 2026.10.10 - 21.40.02.19.jpg";
        assert!(Path::new(src).exists(), "sample not found: {src}");
        let (a, b, out) = roundtrip(src, "hdr");
        assert!(a.mpf, "source should be an MPF/Ultra HDR file");
        assert_eq!(a.subsampling, "4:4:4");
        assert_eq!(b.subsampling, "4:4:4");
        assert_eq!(a.luma_table, b.luma_table);
        use img_parts::ImageICC;
        let j = img_parts::jpeg::Jpeg::from_bytes(out.into()).unwrap();
        assert!(
            j.icc_profile().is_some(),
            "ICC profile must be carried over"
        );
    }

    // ---- output path resolution ----

    #[test]
    fn beside_mode_adds_suffix_next_to_source() {
        let dir = tmp("beside");
        let src = dir.join("shot.jpg");
        fs::copy(STEAM, &src).unwrap();
        let out = resolve_output(&src, &spec("beside", None, "_16x9", false)).unwrap();
        assert_eq!(out, dir.join("shot_16x9.jpg"));
    }

    #[test]
    fn existing_output_gets_numbered_unless_overwrite() {
        let dir = tmp("numbered");
        let src = dir.join("shot.jpg");
        fs::copy(STEAM, &src).unwrap();
        fs::write(dir.join("shot_c.jpg"), b"x").unwrap();
        fs::write(dir.join("shot_c (1).jpg"), b"x").unwrap();

        let s = spec("beside", None, "_c", false);
        assert_eq!(
            resolve_output(&src, &s).unwrap(),
            dir.join("shot_c (2).jpg")
        );

        let s = spec("beside", None, "_c", true);
        assert_eq!(resolve_output(&src, &s).unwrap(), dir.join("shot_c.jpg"));
    }

    #[test]
    fn never_overwrites_the_source() {
        let dir = tmp("nosrc");
        let src = dir.join("shot.jpg");
        fs::copy(STEAM, &src).unwrap();
        // empty suffix next to the original = the source itself, even with overwrite on
        assert!(resolve_output(&src, &spec("beside", None, "", true)).is_err());
        assert!(resolve_output(&src, &spec("folder", Some(&dir), "", true)).is_err());
    }

    #[test]
    fn folder_mode_keeps_filename_and_needs_a_folder() {
        let dir = tmp("folder");
        let src = dir.join("shot.jpg");
        fs::copy(STEAM, &src).unwrap();
        let outdir = dir.join("out");
        assert_eq!(
            resolve_output(&src, &spec("folder", Some(&outdir), "", false)).unwrap(),
            outdir.join("shot.jpg")
        );
        assert!(resolve_output(&src, &spec("folder", None, "", false)).is_err());
        assert!(resolve_output(&src, &spec("folder", Some(Path::new("  ")), "", false)).is_err());
    }

    // ---- save_crop ----

    #[test]
    fn png_crop_is_pixel_exact() {
        let dir = tmp("png");
        let src = dir.join("grad.png");
        let img = image::RgbaImage::from_fn(64, 48, |x, y| {
            image::Rgba([(x * 4) as u8, (y * 5) as u8, (x ^ y) as u8, 255])
        });
        img.save(&src).unwrap();

        let crop = Crop {
            x: 10,
            y: 7,
            w: 33,
            h: 20,
        };
        let res = save_crop(&SaveRequest {
            path: src.to_string_lossy().into(),
            crop,
            output: spec("beside", None, "_t", false),
        })
        .unwrap();
        assert_eq!(Path::new(&res.out_path), dir.join("grad_t.png"));

        let out = image::open(&res.out_path).unwrap().to_rgba8();
        let expected = image::imageops::crop_imm(&img, crop.x, crop.y, crop.w, crop.h).to_image();
        assert_eq!(out.dimensions(), (33, 20));
        assert!(out == expected, "PNG crop must be lossless");
    }

    #[test]
    fn crop_outside_image_is_rejected_and_writes_nothing() {
        let dir = tmp("oob");
        let src = dir.join("shot.jpg");
        fs::copy(STEAM, &src).unwrap();
        let info = probe(&src.to_string_lossy()).unwrap();
        for crop in [
            Crop {
                x: 0,
                y: 0,
                w: 0,
                h: 10,
            },
            Crop {
                x: 1,
                y: 0,
                w: info.width,
                h: 10,
            },
            Crop {
                x: 0,
                y: info.height - 5,
                w: 10,
                h: 10,
            },
        ] {
            let req = SaveRequest {
                path: src.to_string_lossy().into(),
                crop,
                output: spec("beside", None, "_x", false),
            };
            assert!(save_crop(&req).is_err(), "{crop:?} should be rejected");
        }
        assert!(!dir.join("shot_x.jpg").exists());
    }

    #[test]
    fn paths_with_spaces_and_non_ascii_work() {
        let dir = tmp("unicode").join("zrzuty ekranu ż");
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("Zrzut ekranu 2026 – ąę.jpg");
        fs::copy(STEAM, &src).unwrap();
        let res = save_crop(&SaveRequest {
            path: src.to_string_lossy().into(),
            crop: Crop {
                x: 0,
                y: 0,
                w: 32,
                h: 32,
            },
            output: spec("beside", None, "_1x1", false),
        })
        .unwrap();
        assert_eq!(
            Path::new(&res.out_path),
            dir.join("Zrzut ekranu 2026 – ąę_1x1.jpg")
        );
        assert!(Path::new(&res.out_path).exists());
    }

    #[test]
    fn probe_reports_size_and_rejects_non_images() {
        let info = probe(STEAM).unwrap();
        assert_eq!(info.format, "jpeg");
        assert!(info.width > 0 && info.height > 0);
        assert!(info.jpeg.is_some());

        let dir = tmp("probe");
        let txt = dir.join("notes.jpg");
        fs::write(&txt, b"definitely not a jpeg").unwrap();
        assert!(probe(&txt.to_string_lossy()).is_err());
        assert!(probe(&dir.join("missing.jpg").to_string_lossy()).is_err());
        assert!(jpeg_meta::sniff(b"not a jpeg").is_none());
    }
}
