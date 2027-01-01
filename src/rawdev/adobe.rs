//! Adobe Color: a raw's colour as Lightroom's default profile draws it, from the profile files of the
//! user's own Adobe installation (Lightroom, Camera Raw or the free DNG Converter), read where Adobe
//! puts them. Nothing of Adobe's is copied or comes with Emba.
//!
//! The order is the DNG specification's (chapter 6): white-balanced camera RGB → linear ProPhoto by the
//! forward matrices, mixed for the light's colour temperature → the camera profile's hue/saturation map
//! → exposure → its look table → Adobe Color's own table → the base curve → Adobe Color's curve.
//! The base curve isn't in the files: [`KNOTS`] are LightCraft's measurement of it
//! (`default_tone_model.rs`, MIT OR Apache-2.0), as is the layout of the table in the `.xmp`.
//!
//! Checked on 24 A7 V raws against Lightroom's own previews of them: median ΔE2000 1.25, 90th
//! percentile 3.2.

use anyhow::{Context, Result, bail};
use craft_raw::profile::HsvTable;
use std::path::{Path, PathBuf};

type M3 = [[f64; 3]; 3];

/// Stops each camera's unedited photos sit above its bare profile in Lightroom, measured on its previews.
/// Adobe keeps these inside Camera Raw, so a camera that isn't listed is refused rather than guessed.
const BASELINE_EV: [(&str, f32); 1] = [("ILCE-7M5", 0.35)];

/// The base curve: linear ProPhoto output at 12 points evenly spaced in stops from [`DARKEST`] to white.
const KNOTS: [f64; 12] = [
    0.0,
    8.133183e-4,
    3.366455e-3,
    7.031622e-3,
    1.633029e-2,
    3.958236e-2,
    9.053161e-2,
    1.968403e-1,
    3.887485e-1,
    6.233585e-1,
    8.545124e-1,
    1.0,
];
const DARKEST: f64 = -8.965784;
/// Adobe Color's own curve, 8-bit display values.
const CURVE: [(f64, f64); 7] = [(0.0, 0.0), (22.0, 16.0), (40.0, 35.0), (127.0, 127.0), (224.0, 230.0), (240.0, 246.0), (255.0, 255.0)];

const PROPHOTO_TO_XYZ: M3 = [[0.7976749, 0.1351917, 0.0313534], [0.2880402, 0.7118741, 0.0000857], [0.0, 0.0, 0.82521]];
/// XYZ D50 → D65 (Bradford), and XYZ D65 → linear sRGB.
const D50_TO_D65: M3 = [[0.9555766, -0.0230393, 0.0631636], [-0.0282895, 1.0099416, 0.0210077], [0.0122982, -0.0204830, 1.3299098]];
const XYZ_TO_SRGB: M3 = [[3.2404542, -1.5371385, -0.4985314], [-0.9692660, 1.8760108, 0.0415560], [0.0556434, -0.2040259, 1.0572252]];

/// Adobe Color for one photo: its camera, at its white balance.
pub struct Look {
    to_prophoto: [[f32; 3]; 3],
    hue_sat: Option<HsvTable>,
    exposure: f32,
    looks: Vec<HsvTable>,
    /// The two curves in one, sampled at the square of evenly spaced steps.
    curve: Vec<f32>,
    to_srgb: [[f32; 3]; 3],
}

/// Where Adobe's installers put Camera Raw's files (`EMBA_ADOBE_PROFILES` overrides).
fn root() -> Option<PathBuf> {
    let known = [r"C:\ProgramData\Adobe\CameraRaw", "/Library/Application Support/Adobe/CameraRaw"];
    std::env::var_os("EMBA_ADOBE_PROFILES").map(PathBuf::from).into_iter().chain(known.map(PathBuf::from)).find(|p| p.is_dir())
}

impl Look {
    /// For a camera (its EXIF model) and as-shot white balance gains (green 1).
    pub fn load(model: &str, wb: [f32; 3]) -> Result<Look> {
        let model = model.trim();
        let ev = BASELINE_EV.iter().find(|(m, _)| m.eq_ignore_ascii_case(model)).map(|(_, ev)| *ev);
        let Some(ev) = ev else { bail!("Adobe Color hasn't been measured for the {model} yet, only the Sony A7 V (ILCE-7M5)") };
        let root = root().context(
            "Adobe's camera profiles aren't on this computer (Lightroom, Camera Raw or Adobe's free DNG Converter installs them)",
        )?;
        let folder = root.join("CameraProfiles").join("Adobe Standard");
        let want = format!("{model} adobe standard.dcp").to_lowercase();
        let file = std::fs::read_dir(&folder)
            .with_context(|| format!("reading {}", folder.display()))?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().ends_with(&format!(" {want}"))))
            .with_context(|| format!("Adobe has no profile for the {model} in {}", folder.display()))?;
        let dcp = craft_raw::dcp::read_dcp(&file)
            .map_err(anyhow::Error::from)
            .and_then(|b| craft_raw::dcp::parse_dcp(&b).map_err(|e| anyhow::anyhow!("{e}")));
        let c = dcp.with_context(|| format!("reading {}", file.display()))?.color;
        let xmp = root.join("Settings/Adobe/Profiles/Adobe Raw/Adobe Color.xmp");
        let table = xmp_table(&std::fs::read_to_string(&xmp).with_context(|| format!("reading {}", xmp.display()))?)
            .with_context(|| format!("reading {}", xmp.display()))?;
        let (Some(cm), Some(fm)) = (pair(c.color_matrix), pair(c.forward_matrix)) else {
            bail!("{} has no colour matrices", file.display())
        };
        let w = warm_share(&cm, wb);
        let [warm, cool] = c.profile.hue_sat_map;
        let looks = c.profile.look_table.into_iter().chain([table]).collect();
        Ok(Look {
            to_prophoto: single(mul(&inverse(&PROPHOTO_TO_XYZ).context("a matrix without an inverse")?, &mix(&fm, w))),
            hue_sat: between(warm, cool, w as f32),
            exposure: ev.exp2(),
            looks,
            curve: curve(),
            to_srgb: single(mul(&XYZ_TO_SRGB, &mul(&D50_TO_D65, &PROPHOTO_TO_XYZ))),
        })
    }

    /// Display sRGB (0…1) of white-balanced linear camera RGB (1 = the sensor's white).
    pub fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        let mut p = times(&self.to_prophoto, p.map(|v| v.min(1.0)));
        if let Some(t) = &self.hue_sat {
            p = through(t, p);
        }
        p = p.map(|v| v * self.exposure);
        for t in &self.looks {
            p = through(t, p);
        }
        times(&self.to_srgb, self.tone(p)).map(|v| {
            let v = v.clamp(0.0, 1.0);
            if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        })
    }

    /// A made-up camera's, with every kind of table (tests).
    #[cfg(test)]
    pub(crate) fn made_up() -> Look {
        let table = |h: usize, s: usize, v: usize, srgb_value: bool| HsvTable {
            hue_divisions: h,
            sat_divisions: s,
            val_divisions: v,
            srgb_value,
            data: (0..h * s * v)
                .map(|i| [((i * 37) % 21) as f32 - 10.0, 0.9 + ((i * 13) % 7) as f32 / 30.0, 0.95 + ((i * 11) % 5) as f32 / 40.0])
                .collect(),
        };
        Look {
            to_prophoto: [[0.75, 0.2, 0.05], [0.1, 0.85, 0.05], [0.02, 0.1, 0.88]],
            hue_sat: Some(table(12, 5, 1, false)),
            exposure: 1.3,
            looks: vec![table(9, 4, 3, false), table(6, 4, 5, true)],
            curve: curve(),
            to_srgb: single(mul(&XYZ_TO_SRGB, &mul(&D50_TO_D65, &PROPHOTO_TO_XYZ))),
        }
    }

    /// The same for the graphics card.
    pub(crate) fn for_card(&self) -> crate::compute::Profile {
        let table = |t: &HsvTable| crate::compute::Table {
            size: [t.hue_divisions, t.sat_divisions, t.val_divisions],
            srgb_value: t.srgb_value,
            data: t.data.clone(),
        };
        crate::compute::Profile {
            to_wide: self.to_prophoto,
            to_srgb: self.to_srgb,
            exposure: self.exposure,
            tables: self.hue_sat.iter().chain(&self.looks).map(table).collect(),
            before: self.hue_sat.is_some() as usize,
            curve: self.curve.clone(),
        }
    }

    /// The largest and smallest colours through the curve and the middle one in proportion, which holds hue.
    fn tone(&self, p: [f32; 3]) -> [f32; 3] {
        let p = p.map(|v| v.clamp(0.0, 1.0));
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        let at = |v: f32| {
            let f = v.sqrt() * (self.curve.len() - 1) as f32;
            let i = (f as usize).min(self.curve.len() - 2);
            self.curve[i] + (self.curve[i + 1] - self.curve[i]) * (f - i as f32)
        };
        let (a, b) = (at(lo), at(hi));
        p.map(|v| if hi - lo < 1e-9 { b } else { a + (b - a) * (v - lo) / (hi - lo) })
    }
}

fn mul(a: &M3, b: &M3) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn mix(m: &[M3; 2], w: f64) -> M3 {
    std::array::from_fn(|i| std::array::from_fn(|j| m[0][i][j] * w + m[1][i][j] * (1.0 - w)))
}

fn single(m: M3) -> [[f32; 3]; 3] {
    m.map(|r| r.map(|v| v as f32))
}

fn times(m: &[[f32; 3]; 3], p: [f32; 3]) -> [f32; 3] {
    m.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2])
}

fn inverse(m: &M3) -> Option<M3> {
    let co = |i: usize, j: usize| {
        let (a, b, c, d) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
        m[a][c] * m[b][d] - m[a][d] * m[b][c]
    };
    let det: f64 = (0..3).map(|j| m[0][j] * co(0, j)).sum();
    (det.abs() > 1e-12).then(|| std::array::from_fn(|i| std::array::from_fn(|j| co(j, i) / det)))
}

fn pair(m: [Option<M3>; 2]) -> Option<[M3; 2]> {
    let [a, b] = m;
    Some([a?, b?])
}

/// How much of the profile's warm half (tungsten, 2850 K) the photo's light takes, 0…1; the rest is
/// its daylight half (6500 K). Mixed in inverse temperature, and found by repetition because the
/// matrix that says how warm the light is depends on it.
fn warm_share(cm: &[M3; 2], wb: [f32; 3]) -> f64 {
    let neutral = wb.map(|v| 1.0 / (v as f64).max(1e-3));
    let mut w = 0.5;
    for _ in 0..30 {
        let Some(inv) = inverse(&mix(cm, w)) else { return w };
        let xyz = inv.map(|r| (0..3).map(|i| r[i] * neutral[i]).sum::<f64>());
        let sum: f64 = xyz.iter().sum();
        // McCamy's temperature of a chromaticity.
        let n = (xyz[0] / sum - 0.3320) / (0.1858 - xyz[1] / sum);
        let kelvin = 449.0 * n.powi(3) + 3525.0 * n * n + 6823.3 * n + 5520.33;
        if !kelvin.is_finite() {
            return w;
        }
        w = (1.0 / kelvin.clamp(2850.0, 6500.0) - 1.0 / 6500.0) / (1.0 / 2850.0 - 1.0 / 6500.0);
    }
    w
}

fn between(warm: Option<HsvTable>, cool: Option<HsvTable>, w: f32) -> Option<HsvTable> {
    match (warm, cool) {
        (Some(mut a), Some(b)) if a.data.len() == b.data.len() => {
            for (x, y) in a.data.iter_mut().zip(&b.data) {
                for (x, y) in x.iter_mut().zip(y) {
                    *x = *x * w + y * (1.0 - w);
                }
            }
            Some(a)
        }
        (a, b) => a.or(b),
    }
}

/// A colour through a hue/saturation/value table (tri-linear; light above 1 keeps its value).
fn through(t: &HsvTable, p: [f32; 3]) -> [f32; 3] {
    let p = p.map(|v| v.max(0.0));
    let (lo, v) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
    let d = v - lo;
    if v <= 0.0 {
        return p;
    }
    let h = if d <= 0.0 {
        0.0
    } else if v == p[0] {
        ((p[1] - p[2]) / d).rem_euclid(6.0)
    } else if v == p[1] {
        2.0 + (p[2] - p[0]) / d
    } else {
        4.0 + (p[0] - p[1]) / d
    };
    let s = d / v;
    let (nh, ns, nv) = (t.hue_divisions, t.sat_divisions, t.val_divisions);
    let part = |x: f32, n: usize| {
        let f = x.clamp(0.0, 1.0) * (n - 1) as f32;
        let i = (f as usize).min(n.saturating_sub(2));
        (i, f - i as f32)
    };
    let hf = h * nh as f32 / 6.0;
    let (h0, fh) = (hf as usize % nh, hf.fract());
    let (s0, fs) = part(s, ns);
    let axis = if t.srgb_value { if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.min(1.0).powf(1.0 / 2.4) - 0.055 } } else { v };
    let (v0, fv) = part(axis, nv);
    let mut q = [0f32; 3];
    for (vi, kv) in [(v0, 1.0 - fv), (v0 + 1, fv)] {
        for (hi, kh) in [(h0, 1.0 - fh), ((h0 + 1) % nh, fh)] {
            for (si, ks) in [(s0, 1.0 - fs), (s0 + 1, fs)] {
                let k = kv * kh * ks;
                if k > 0.0 {
                    let e = t.data[(vi * nh + hi) * ns + si];
                    (0..3).for_each(|c| q[c] += k * e[c]);
                }
            }
        }
    }
    let (h, s, v) = ((h + q[0] / 60.0).rem_euclid(6.0), (s * q[1]).min(1.0), if v <= 1.0 { (v * q[2]).min(1.0) } else { v });
    [5.0, 3.0, 1.0].map(|n: f32| {
        let k = (n + h).rem_euclid(6.0);
        v * (1.0 - s * k.min(4.0 - k).clamp(0.0, 1.0))
    })
}

/// A cubic through points that never turns back between them (Fritsch–Carlson).
fn smooth(points: &[(f64, f64)], x: f64) -> f64 {
    let n = points.len();
    let i = points.partition_point(|p| p.0 <= x).clamp(1, n - 1) - 1;
    let step = |k: usize| (points[k + 1].1 - points[k].1) / (points[k + 1].0 - points[k].0);
    let slope = |k: usize| {
        if k == 0 {
            return step(0);
        }
        if k == n - 1 {
            return step(n - 2);
        }
        let (a, b) = (step(k - 1), step(k));
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
    let (h, t) = (x1 - x0, ((x - x0) / (x1 - x0)).clamp(0.0, 1.0));
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * h * slope(i) + (3.0 * t2 - 2.0 * t3) * y1 + (t3 - t2) * h * slope(i + 1)
}

fn curve() -> Vec<f32> {
    const N: usize = 8192;
    let base: Vec<(f64, f64)> = KNOTS.iter().enumerate().map(|(i, y)| (DARKEST * (1.0 - i as f64 / 11.0), *y)).collect();
    let own = CURVE.map(|(x, y)| (x / 255.0, y / 255.0));
    (0..=N)
        .map(|i| {
            let x = (i as f64 / N as f64).powi(2);
            let y = if x.log2() < DARKEST { 0.0 } else { smooth(&base, x.log2()).clamp(0.0, 1.0) };
            let d = if y <= 0.0031308 { y * 12.92 } else { 1.055 * y.powf(1.0 / 2.4) - 0.055 };
            let d = smooth(&own, d).clamp(0.0, 1.0);
            (if d <= 0.04045 { d / 12.92 } else { ((d + 0.055) / 1.055).powf(2.4) }) as f32
        })
        .collect()
}

/// The look table in a profile's `.xmp` (`crs:LookTable` names the `crs:Table_…` that holds it):
/// base-85 text → a length and a zlib stream → five numbers (kind, version, hue, saturation and value
/// divisions), the table's floats, and how its value axis is encoded.
fn xmp_table(xmp: &str) -> Result<HsvTable> {
    const DIGITS: &[u8; 85] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?`'|()[]{}@%$#";
    const MOST: u64 = 16 << 20;
    let attribute = |name: &str| -> Option<&str> {
        let rest = &xmp[xmp.find(&format!("crs:{name}=\""))? + name.len() + 6..];
        rest.split('"').next()
    };
    let id = attribute("LookTable").context("no look table")?;
    let text = attribute(&format!("Table_{id}")).context("its look table is missing")?;
    let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
    let digits: Vec<u32> = text
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(|b| DIGITS.iter().position(|d| *d == b).map(|i| i as u32).context("its look table is damaged"))
        .collect::<Result<_>>()?;
    let mut packed = Vec::with_capacity(digits.len() / 5 * 4 + 4);
    for g in digits.chunks(5) {
        let v = g.iter().rev().fold(0u64, |v, d| v * 85 + *d as u64) as u32;
        packed.extend_from_slice(&v.to_le_bytes()[..g.len() - 1]);
    }
    let mut data = vec![];
    let stream = packed.get(4..).context("its look table is empty")?;
    std::io::Read::read_to_end(&mut std::io::Read::take(flate2::read::ZlibDecoder::new(stream), MOST), &mut data)
        .context("its look table is damaged")?;
    let words: Vec<[u8; 4]> = data.as_chunks::<4>().0.to_vec();
    if words.len() < 6 {
        bail!("its look table is too short");
    }
    let n = |i: usize| u32::from_le_bytes(words[i]) as u64;
    let values: Vec<f64> = words[5..words.len() - 1].iter().map(|w| f32::from_le_bytes(*w) as f64).collect();
    HsvTable::from_tags(&[n(2), n(3), n(4)], &values, n(words.len() - 1)).context("its look table is of a kind Emba doesn't know")
}

/// The camera's model name, as Adobe's profile files spell it.
pub fn camera(path: &Path) -> Option<String> {
    crate::lens::exif::read(path).and_then(|f| f.model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_rises_from_black_to_white_and_lifts_mid_grey() {
        let c = curve();
        assert_eq!((c[0], *c.last().expect("a curve")), (0.0, 1.0));
        assert!(c.windows(2).all(|w| w[1] >= w[0]));
        assert!(c[(0.18f32.sqrt() * 8192.0) as usize] > 0.2);
    }

    #[test]
    fn a_table_that_changes_nothing_gives_the_colour_back_and_a_turn_of_hue_turns_it() {
        let table = |e: [f64; 3]| HsvTable::from_tags(&[6, 2, 2], &e.repeat(24), 0).expect("a table");
        for p in [[0.2, 0.5, 0.9], [0.9, 0.1, 0.3], [0.4, 0.4, 0.4], [1.8, 0.6, 0.2], [0.0; 3]] {
            let q = through(&table([0.0, 1.0, 1.0]), p);
            assert!((0..3).all(|c| (p[c] - q[c]).abs() < 1e-5), "{p:?} → {q:?}");
        }
        let q = through(&table([120.0, 1.0, 1.0]), [0.8, 0.2, 0.2]);
        assert!((q[1] - 0.8).abs() < 1e-5 && (q[0] - 0.2).abs() < 1e-5, "red turned to green: {q:?}");
    }

    #[test]
    fn an_inverse_undoes_its_matrix() {
        let i = mul(&PROPHOTO_TO_XYZ, &inverse(&PROPHOTO_TO_XYZ).expect("an inverse"));
        assert!((0..3).all(|r| (0..3).all(|c| (i[r][c] - if r == c { 1.0 } else { 0.0 }).abs() < 1e-9)));
    }

    #[test]
    fn a_damaged_profile_and_an_unmeasured_camera_are_errors() {
        assert!(xmp_table("").is_err());
        assert!(xmp_table(r#"crs:LookTable="A" crs:Table_A="0000~""#).is_err());
        assert!(xmp_table(r#"crs:LookTable="A" crs:Table_A="0000000000""#).is_err());
        assert!(Look::load("NIKON Z 9", [2.0, 1.0, 1.5]).is_err());
    }
}
