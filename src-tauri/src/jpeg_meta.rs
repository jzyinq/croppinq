//! Lightweight JPEG header sniffing: quantisation tables, chroma subsampling,
//! progressive flag, MPF presence. Used so a re-encoded crop can reproduce the
//! source file's exact quantisation (i.e. "match quality") instead of guessing.

use serde::Serialize;

/// Coefficient k in a DQT segment (zig-zag order) lands at natural index ZIGZAG[k].
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Annex K luminance table, natural order (IJG "quality 50" reference).
const STD_LUMA: [u16; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];

#[derive(Debug, Clone, Serialize)]
pub struct JpegInfo {
    /// IJG-scale quality estimated from the luma table (1..=100).
    pub quality: u8,
    pub progressive: bool,
    /// "4:4:4", "4:2:2", "4:2:0", "4:4:0" or "gray".
    pub subsampling: String,
    /// Multi-Picture Format APP2 present (Ultra HDR gain-map files have this).
    pub mpf: bool,
    #[serde(skip)]
    pub luma_table: Option<[u16; 64]>,
    #[serde(skip)]
    pub chroma_table: Option<[u16; 64]>,
    #[serde(skip)]
    pub h_samp: u8,
    #[serde(skip)]
    pub v_samp: u8,
}

pub fn sniff(data: &[u8]) -> Option<JpegInfo> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut tables: [Option<[u16; 64]>; 4] = [None, None, None, None];
    let mut progressive = false;
    let mut mpf = false;
    let mut comps: Vec<(u8, u8, u8)> = Vec::new(); // (h, v, tq)

    let mut i = 2usize;
    while i + 4 <= data.len() {
        if data[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = data[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if marker == 0xD8 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        if len < 2 || i + 2 + len > data.len() {
            break;
        }
        let seg = &data[i + 4..i + 2 + len];
        match marker {
            0xDB => {
                // one or more tables per segment
                let mut p = 0;
                while p < seg.len() {
                    let pq = seg[p] >> 4;
                    let tq = (seg[p] & 0x0F) as usize;
                    p += 1;
                    let mut t = [0u16; 64];
                    for k in 0..64 {
                        let v = if pq == 0 {
                            let v = *seg.get(p + k)? as u16;
                            v
                        } else {
                            u16::from_be_bytes([*seg.get(p + 2 * k)?, *seg.get(p + 2 * k + 1)?])
                        };
                        t[ZIGZAG[k]] = v;
                    }
                    p += if pq == 0 { 64 } else { 128 };
                    if tq < 4 {
                        tables[tq] = Some(t);
                    }
                }
            }
            0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE
            | 0xCF => {
                progressive = matches!(marker, 0xC2 | 0xC6 | 0xCA | 0xCE);
                let n = *seg.get(5)? as usize;
                for c in 0..n {
                    let b = 6 + c * 3;
                    let hv = *seg.get(b + 1)?;
                    comps.push((hv >> 4, hv & 0x0F, *seg.get(b + 2)?));
                }
            }
            0xE2 => {
                if seg.starts_with(b"MPF\0") {
                    mpf = true;
                }
            }
            0xDA => break, // start of scan: headers done
            _ => {}
        }
        i += 2 + len;
    }

    let (h_samp, v_samp, luma_tq) = comps.first().map(|c| (c.0, c.1, c.2)).unwrap_or((1, 1, 0));
    let luma_table = tables[luma_tq as usize].or(tables[0]);
    let chroma_table = comps
        .get(1)
        .and_then(|c| tables[c.2 as usize])
        .or(tables[1])
        .or(luma_table);

    let subsampling = if comps.len() == 1 {
        "gray".to_string()
    } else {
        match (h_samp, v_samp) {
            (1, 1) => "4:4:4",
            (2, 1) => "4:2:2",
            (1, 2) => "4:4:0",
            (2, 2) => "4:2:0",
            _ => "other",
        }
        .to_string()
    };

    Some(JpegInfo {
        quality: luma_table.map(estimate_quality).unwrap_or(90),
        progressive,
        subsampling,
        mpf,
        luma_table,
        chroma_table,
        h_samp,
        v_samp,
    })
}

/// Inverse of the IJG scaling: q = clamp((std * scale + 50) / 100), where
/// scale = 5000/Q for Q<50 and 200-2Q otherwise. We average the implied scale
/// over coefficients that were not clamped to 1.
fn estimate_quality(t: [u16; 64]) -> u8 {
    let mut sum = 0f64;
    let mut n = 0f64;
    for k in 0..64 {
        if t[k] > 1 {
            sum += (t[k] as f64 * 100.0 - 50.0) / STD_LUMA[k] as f64;
            n += 1.0;
        }
    }
    if n == 0.0 {
        return 100;
    }
    let scale = sum / n;
    let q = if scale <= 100.0 {
        (200.0 - scale) / 2.0
    } else {
        5000.0 / scale
    };
    q.round().clamp(1.0, 100.0) as u8
}
