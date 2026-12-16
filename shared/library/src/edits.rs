//! Edits of photos: crop, straighten, turn, mirror, light and color. The photo itself is never changed: its edit is a
//! few lines in one small text file of ours, beside the albums, and every picture of the photo is drawn with them.
//! The graphics chip draws the same in the editor (shared/ui, gl.rs): the two must stay line by line alike.
//!
//! The file: a head line, then for each photo a `*` line with its path, size and time of change, and one line below
//! it for each value that is not the original's:
//!
//!   gallery edits 1
//!   */home/defaultuser/Pictures/Camera/20261214_132512.jpg 4386112 1765715112000000000
//!   crop 0.06 0.08 0.94 0.9
//!   angle -2.5
//!   light 0.2
//!   filter warm 0.8
//!
//! Size and time find a photo again that another app has renamed, and one in Recently Deleted. Lines this version does
//! not know are kept as they are: an older app never takes away what a newer one wrote.
use crate::decode::{self, Rect};
use crate::index::Item;
use crate::{trash, write_atomic};
use image::RgbaImage;
use std::{
    ffi::OsString,
    fs, io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

const HEAD: &[u8] = b"gallery edits 1";

/// The names of `Edit::adjust`, in the file and in this order.
pub const ADJUST: [&str; 8] = ["light", "contrast", "highlights", "shadows", "color", "warmth", "tint", "vignette"];
/// Each filter is a set of the same adjustments, at full strength.
pub const FILTERS: [(&str, [f32; 8]); 6] = [
    ("vivid", [0.0, 0.2, 0.0, 0.0, 0.4, 0.0, 0.0, 0.0]),
    ("warm", [0.05, 0.0, 0.0, 0.0, 0.1, 0.4, 0.05, 0.0]),
    ("cool", [0.05, 0.0, 0.0, 0.0, -0.1, -0.4, 0.0, 0.0]),
    ("fade", [0.1, -0.5, -0.2, 0.4, -0.35, 0.0, 0.0, 0.0]),
    ("mono", [0.0, 0.1, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0]),
    ("noir", [-0.1, 0.7, 0.0, -0.3, -1.0, 0.0, 0.0, 0.35]),
];
/// The whole picture: left, top, right, bottom.
pub const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// The smallest crop, of the width or height.
const SMALLEST: f32 = 0.05;

/// What is done to one photo. The default is the original.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    /// What is kept, 0 to 1 of the turned and straightened picture (its frame): left, top, right, bottom.
    pub crop: [f32; 4],
    /// Straightened by so many degrees clockwise, -45 to 45.
    pub angle: f32,
    /// Quarters clockwise.
    pub turn: u8,
    /// Mirrored left to right, before it is turned.
    pub mirror: bool,
    /// -1 to 1 each, 0 is the original, in the order of `ADJUST`.
    pub adjust: [f32; 8],
    /// One of `FILTERS`, and how strongly, 0 to 1.
    pub filter: Option<(usize, f32)>,
    /// Lines of a newer version.
    pub other: Vec<String>,
}
impl Default for Edit {
    fn default() -> Edit {
        Edit { crop: WHOLE, angle: 0.0, turn: 0, mirror: false, adjust: [0.0; 8], filter: None, other: vec![] }
    }
}

/// A number as short as it can be written: 0.2, -2.5, 1.
fn num(v: f32) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

impl Edit {
    pub fn is_original(&self) -> bool {
        *self == Edit::default()
    }
    /// Only the place and shape are changed, not the light or color.
    pub fn plain_look(&self) -> bool {
        self.look() == [0.0; 8]
    }
    /// The adjustments with the filter's, as they are drawn.
    pub fn look(&self) -> [f32; 8] {
        let mut v = self.adjust;
        if let Some((f, k)) = self.filter {
            v.iter_mut().zip(FILTERS[f].1).for_each(|(v, f)| *v = (*v + f * k).clamp(-1.0, 1.0));
        }
        v
    }
    /// Its lines in the file, without the photo's.
    pub fn text(&self) -> String {
        let mut out = String::new();
        if self.crop != WHOLE {
            out += &format!("crop {}\n", self.crop.map(num).join(" "));
        }
        if self.angle != 0.0 {
            out += &format!("angle {}\n", num(self.angle));
        }
        if !self.turn.is_multiple_of(4) {
            out += &format!("turn {}\n", self.turn % 4);
        }
        if self.mirror {
            out += "mirror\n";
        }
        for (name, v) in ADJUST.iter().zip(self.adjust).filter(|a| a.1 != 0.0) {
            out += &format!("{name} {}\n", num(v));
        }
        if let Some((f, k)) = self.filter {
            out += &format!("filter {} {}\n", FILTERS[f].0, num(k));
        }
        self.other.iter().for_each(|l| out += &format!("{l}\n"));
        out
    }
    /// One line of the file. What does not make sense is passed over; what is not known is kept.
    fn read(&mut self, line: &str) {
        let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
        let n: Vec<f32> = rest.split_whitespace().map_while(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
        match (name, n.as_slice()) {
            ("crop", &[a, b, c, d]) if a >= 0.0 && b >= 0.0 && c <= 1.0 && d <= 1.0 && c - a >= SMALLEST && d - b >= SMALLEST => {
                self.crop = [a, b, c, d]
            }
            ("angle", &[a]) => self.angle = a.clamp(-45.0, 45.0),
            ("turn", &[t]) => self.turn = (t as i64).rem_euclid(4) as u8,
            ("mirror", []) => self.mirror = true,
            ("filter", _) => {
                match rest.split_once(' ').and_then(|(f, k)| Some((FILTERS.iter().position(|x| x.0 == f)?, k.parse::<f32>().ok()?))) {
                    Some((f, k)) => self.filter = Some((f, f32::clamp(k, 0.0, 1.0))),
                    None => self.other.push(line.into()),
                }
            }
            (name, &[v]) if ADJUST.contains(&name) => {
                self.adjust[ADJUST.iter().position(|a| *a == name).unwrap_or(0)] = v.clamp(-1.0, 1.0);
            }
            ("crop" | "angle" | "turn" | "mirror", _) => {}
            _ if !line.is_empty() => self.other.push(line.into()),
            _ => {}
        }
    }

    // ---------- the place: where each point of the edited picture comes from ----------

    /// Width / height of the frame: the original picture (`aspect` wide) turned.
    pub fn frame_aspect(&self, aspect: f32) -> f32 {
        if self.turn % 2 == 1 {
            1.0 / aspect
        } else {
            aspect
        }
    }
    /// Width / height of the edited picture.
    pub fn aspect(&self, aspect: f32) -> f32 {
        let c = self.crop;
        self.frame_aspect(aspect) * (c[2] - c[0]) / (c[3] - c[1])
    }
    /// The edited picture of a `w` x `h` photo, in pixels.
    pub fn size(&self, w: u32, h: u32) -> (u32, u32) {
        let (fw, fh) = if self.turn % 2 == 1 { (h, w) } else { (w, h) };
        let c = self.crop;
        let side = |k: f32, n: u32| ((k * n as f32).round() as u32).max(1);
        (side(c[2] - c[0], fw), side(c[3] - c[1], fh))
    }
    /// A point of the edited picture (0 to 1) in the frame.
    pub fn in_frame(&self, (s, t): (f32, f32)) -> (f32, f32) {
        let c = self.crop;
        (c[0] + s * (c[2] - c[0]), c[1] + t * (c[3] - c[1]))
    }
    /// Where a point of the frame (0 to 1, or beyond) lies on the original picture of shape `aspect`, 0 to 1 inside it.
    pub fn source(&self, aspect: f32, (fx, fy): (f32, f32)) -> (f32, f32) {
        let a = self.frame_aspect(aspect);
        // in units of the frame's height, around its middle: the angle turns it back
        let (x, y) = ((fx - 0.5) * a, fy - 0.5);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (qx, qy) = ((x * cos + y * sin) / a + 0.5, -x * sin + y * cos + 0.5);
        let (mx, my) = match self.turn % 4 {
            1 => (qy, 1.0 - qx),
            2 => (1.0 - qx, 1.0 - qy),
            3 => (1.0 - qy, qx),
            _ => (qx, qy),
        };
        (if self.mirror { 1.0 - mx } else { mx }, my)
    }
    /// The corners of a part of the edited picture (0 to 1: left, top, right, bottom) on the original, 0 to 1: top left,
    /// top right, bottom right, bottom left.
    pub fn corners(&self, aspect: f32, part: [f32; 4]) -> [[f32; 2]; 4] {
        [(part[0], part[1]), (part[2], part[1]), (part[2], part[3]), (part[0], part[3])].map(|p| {
            let (u, v) = self.source(aspect, self.in_frame(p));
            [u, v]
        })
    }
    /// The smallest part of the original (0 to 1) that the part of the edited picture needs.
    pub fn needs(&self, aspect: f32, part: [f32; 4]) -> [f32; 4] {
        let c = self.corners(aspect, part);
        let lo = |i: usize| c.iter().map(|p| p[i]).fold(1.0f32, f32::min).max(0.0);
        let hi = |i: usize| c.iter().map(|p| p[i]).fold(0.0f32, f32::max).min(1.0);
        [lo(0), lo(1), hi(0).max(lo(0)), hi(1).max(lo(1))]
    }
    /// The crop lies on the picture everywhere.
    pub fn fits(&self, aspect: f32, crop: [f32; 4]) -> bool {
        let e = Edit { crop, ..self.clone() };
        let inside = |v: f32| (-1e-4..=1.0 + 1e-4).contains(&v);
        e.corners(aspect, WHOLE).iter().all(|p| inside(p[0]) && inside(p[1]))
    }
    /// As near to `wanted` as the picture allows, on the way from `ok`, which fits.
    pub fn fit(&self, aspect: f32, ok: [f32; 4], wanted: [f32; 4]) -> [f32; 4] {
        if self.fits(aspect, wanted) {
            return wanted;
        }
        let at = |k: f32| [0, 1, 2, 3].map(|i| ok[i] + (wanted[i] - ok[i]) * k);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..20 {
            let k = (lo + hi) / 2.0;
            if self.fits(aspect, at(k)) {
                lo = k
            } else {
                hi = k
            }
        }
        at(lo)
    }
    /// The crop `wanted`, made smaller around its middle until it lies on the straightened picture; towards the middle
    /// of the frame if even that is not enough.
    pub fn shrink(&self, aspect: f32, wanted: [f32; 4]) -> [f32; 4] {
        let (cx, cy) = ((wanted[0] + wanted[2]) / 2.0, (wanted[1] + wanted[3]) / 2.0);
        let (hw, hh) = ((wanted[2] - wanted[0]) / 2.0 * 0.001, (wanted[3] - wanted[1]) / 2.0 * 0.001);
        let tiny = if self.fits(aspect, [cx - hw, cy - hh, cx + hw, cy + hh]) { (cx, cy) } else { (0.5, 0.5) };
        self.fit(aspect, [tiny.0 - hw, tiny.1 - hh, tiny.0 + hw, tiny.1 + hh], wanted)
    }
    /// The view turned a quarter clockwise.
    pub fn turned(&self) -> Edit {
        let c = self.crop;
        Edit { turn: (self.turn + 1) % 4, crop: [1.0 - c[3], c[0], 1.0 - c[1], c[2]], ..self.clone() }
    }
    /// The view mirrored left to right.
    pub fn mirrored(&self) -> Edit {
        let c = self.crop;
        Edit {
            mirror: !self.mirror,
            turn: (4 - self.turn % 4) % 4,
            angle: -self.angle,
            crop: [1.0 - c[2], c[1], 1.0 - c[0], c[3]],
            ..self.clone()
        }
    }

    // ---------- the pixels ----------

    /// Draws the part `out` (0 to 1 of the edited picture: left, top, right, bottom) at `w` x `h` pixels. `src` is the
    /// part `from` (0 to 1 of the upright original, same order) of an original of shape `aspect`.
    pub fn draw(&self, src: &RgbaImage, from: [f32; 4], aspect: f32, out: [f32; 4], (w, h): (u32, u32)) -> RgbaImage {
        let look = Look::new(self.look());
        let (sw, sh) = (src.width() as f32, src.height() as f32);
        let px = src.as_raw().as_chunks::<4>().0;
        let at = |x: i64, y: i64| px[(y.clamp(0, sh as i64 - 1) * sw as i64 + x.clamp(0, sw as i64 - 1)) as usize];
        let row = |j: u32, line: &mut [[u8; 4]]| {
            let t = out[1] + (j as f32 + 0.5) / h as f32 * (out[3] - out[1]);
            for (i, p) in line.iter_mut().enumerate() {
                let s = out[0] + (i as f32 + 0.5) / w as f32 * (out[2] - out[0]);
                let (u, v) = self.source(aspect, self.in_frame((s, t)));
                // the middle of the source's pixels, and the four around the point
                let x = (u - from[0]) / (from[2] - from[0]) * sw - 0.5;
                let y = (v - from[1]) / (from[3] - from[1]) * sh - 0.5;
                let (x0, y0) = (x.floor(), y.floor());
                let (kx, ky) = (x - x0, y - y0);
                let (x0, y0) = (x0 as i64, y0 as i64);
                let [a, b, c, d] = [at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1)];
                let mix = |n: usize| {
                    let top = a[n] as f32 + (b[n] as f32 - a[n] as f32) * kx;
                    let low = c[n] as f32 + (d[n] as f32 - c[n] as f32) * kx;
                    (top + (low - top) * ky) / 255.0
                };
                let rgb = look.color([mix(0), mix(1), mix(2)], (s, t));
                *p = [rgb[0], rgb[1], rgb[2], 255];
            }
        };
        let mut image = RgbaImage::new(w, h);
        // a large picture on all the processor's cores, in blocks of rows
        let threads = if w as u64 * h as u64 > 1 << 20 { std::thread::available_parallelism().map_or(1, |n| n.get()).min(8) } else { 1 };
        let per = (h as usize).div_ceil(threads).max(1);
        std::thread::scope(|s| {
            for (n, block) in image.as_chunks_mut::<4>().0.chunks_mut(w as usize * per).enumerate() {
                let row = &row;
                s.spawn(move || block.chunks_mut(w as usize).zip((n * per) as u32..).for_each(|(l, j)| row(j, l)));
            }
        });
        image
    }
    /// The whole edited picture of a whole picture, with as many pixels as `src` has for it.
    pub fn draw_whole(&self, src: &RgbaImage) -> RgbaImage {
        let aspect = src.width() as f32 / src.height() as f32;
        self.draw(src, WHOLE, aspect, WHOLE, self.size(src.width(), src.height()))
    }
}

/// The adjustments, ready for many pixels. The twin of `edit()` in gl.rs.
pub struct Look {
    v: [f32; 8],
    /// The tone curve, 0 to 1, in 1024 steps.
    curve: Vec<f32>,
}
impl Look {
    pub fn new(v: [f32; 8]) -> Look {
        Look { v, curve: (0..1024).map(|i| tone(i as f32 / 1023.0, &v)).collect() }
    }
    /// A color (0 to 1) at the point `(s, t)` of the edited picture (0 to 1), as bytes.
    pub fn color(&self, c: [f32; 3], (s, t): (f32, f32)) -> [u8; 3] {
        let [_, _, _, _, color, warmth, tint, vignette] = self.v;
        let c = [c[0] * (1.0 + 0.2 * warmth), c[1] * (1.0 - 0.15 * tint), c[2] * (1.0 - 0.2 * warmth)];
        let c = c.map(|x| self.curve[(x.clamp(0.0, 1.0) * 1023.0).round() as usize]);
        let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let d = (((s - 0.5) * 2.0).hypot((t - 0.5) * 2.0) / std::f32::consts::SQRT_2).min(1.0);
        let edge = 1.0 - 0.6 * vignette * smoothstep(0.35, 1.0, d);
        c.map(|x| (((l + (x - l) * (1.0 + color)) * edge).clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// Light, contrast, highlights and shadows, for one channel (0 to 1).
pub fn tone(x: f32, v: &[f32; 8]) -> f32 {
    let [light, contrast, highlights, shadows, ..] = *v;
    let mut x = x.clamp(0.0, 1.0).powf((-light).exp2());
    let s = x * x * (3.0 - 2.0 * x);
    x = if contrast >= 0.0 { x + (s - x) * contrast } else { x + (0.5 + (x - 0.5) * 0.5 - x) * -contrast };
    x += shadows * 0.25 * 6.75 * x * (1.0 - x) * (1.0 - x);
    x += highlights * 0.25 * 6.75 * x * x * (1.0 - x);
    x.clamp(0.0, 1.0)
}

/// Light, contrast and color for a picture that looks dark, bright, flat or pale: from a small copy of it, RGBA.
pub fn auto(px: &[u8]) -> [f32; 3] {
    let mut l: Vec<f32> =
        px.chunks_exact(4).map(|p| (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0).collect();
    if l.is_empty() {
        return [0.0; 3];
    }
    l.sort_by(f32::total_cmp);
    let at = |k: f32| l[((l.len() - 1) as f32 * k) as usize];
    let middle = at(0.5).clamp(0.02, 0.98);
    // the middle gray at 0.45: x^(2^-light) = 0.45
    let light = -(0.45f32.ln() / middle.ln()).log2();
    let contrast = (0.85 - (at(0.98) - at(0.02))) * 1.2;
    let chroma =
        px.chunks_exact(4).map(|p| (p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2])) as f32 / 255.0).sum::<f32>() / l.len() as f32;
    let color = (0.3 - chroma) * 0.8;
    let round = |v: f32, lo: f32, hi: f32| (v.clamp(lo, hi) * 100.0).round() / 100.0;
    [round(light, -0.6, 0.6), round(contrast, 0.0, 0.5), round(color, 0.0, 0.3)]
}

// ---------- the file ----------

struct Entry {
    path: PathBuf,
    size: u64,
    mtime: i64,
    edit: Edit,
}
impl Entry {
    /// The entry is this photo's: under its name, its name before a delete, or a name that is gone (it was renamed).
    fn of(&self, item: &Item) -> bool {
        (self.size, self.mtime) == (item.size, item.mtime)
            && (self.path == item.path || trash::origin(&item.path).is_some_and(|o| o.0 == self.path) || !self.path.exists())
    }
}

/// The edits of all photos. An unreadable file is never written: `Edits::default()` then shows no edits and saves none.
#[derive(Default)]
pub struct Edits {
    file: Option<PathBuf>,
    entries: Vec<Entry>,
}
/// One store for the program, shared with the threads that make pictures.
pub type Shared = Arc<Mutex<Edits>>;
pub fn lock(e: &Shared) -> MutexGuard<'_, Edits> {
    // nothing in here can be left half done
    e.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Edits {
    pub fn open(file: PathBuf) -> io::Result<Edits> {
        let entries = match fs::read(&file) {
            Ok(bytes) => parse(&bytes).ok_or(io::Error::new(io::ErrorKind::InvalidData, "not a list of edits"))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(e),
        };
        Ok(Edits { file: Some(file), entries })
    }
    /// Takes over what the other app changed. Every change begins with it. Returns the list before, if it was different.
    pub fn reload(&mut self) -> io::Result<Option<Edits>> {
        let Some(file) = self.file.clone() else { return Ok(None) };
        let new = Edits::open(file)?;
        let same = self.text() == new.text();
        let old = std::mem::replace(self, new);
        Ok((!same).then_some(old))
    }
    pub fn get(&self, item: &Item) -> Option<&Edit> {
        self.entries.iter().find(|e| e.of(item)).map(|e| &e.edit)
    }
    /// The photo's edit from now on; the original takes its entry away.
    pub fn set(&mut self, item: &Item, edit: Edit) -> io::Result<()> {
        self.reload()?;
        self.entries.retain(|e| !e.of(item));
        if !edit.is_original() {
            self.entries.push(Entry { path: item.path.clone(), size: item.size, mtime: item.mtime, edit });
        }
        self.save()
    }
    /// These photos were removed for good.
    pub fn forget(&mut self, items: &[Arc<Item>]) -> io::Result<()> {
        if !items.iter().any(|i| self.get(i).is_some()) {
            return Ok(());
        }
        self.reload()?;
        self.entries.retain(|e| !items.iter().any(|i| e.of(i)));
        self.save()
    }
    fn text(&self) -> Vec<u8> {
        let mut out = HEAD.to_vec();
        out.push(b'\n');
        for e in &self.entries {
            out.push(b'*');
            escape(e.path.as_os_str().as_bytes(), &mut out);
            out.extend(format!(" {} {}\n", e.size, e.mtime).as_bytes());
            out.extend(e.edit.text().as_bytes());
        }
        out
    }
    fn save(&self) -> io::Result<()> {
        let file = self.file.as_ref().ok_or_else(|| io::Error::other("the list of edits could not be read"))?;
        write_atomic(file, &self.text(), true)
    }
}

fn escape(text: &[u8], out: &mut Vec<u8>) {
    for &b in text {
        match b {
            b'\\' => out.extend(b"\\\\"),
            b'\n' => out.extend(b"\\n"),
            _ => out.push(b),
        }
    }
}
fn unescape(line: &[u8]) -> Option<Vec<u8>> {
    let (mut out, mut it) = (Vec::with_capacity(line.len()), line.iter());
    while let Some(&b) = it.next() {
        out.push(match b {
            b'\\' => match it.next()? {
                b'n' => b'\n',
                b'\\' => b'\\',
                _ => return None,
            },
            _ => b,
        });
    }
    Some(out)
}
fn parse(bytes: &[u8]) -> Option<Vec<Entry>> {
    let mut lines = bytes.strip_suffix(b"\n").unwrap_or(bytes).split(|&b| b == b'\n');
    if lines.next()? != HEAD {
        return None;
    }
    let mut entries: Vec<Entry> = vec![];
    for line in lines {
        if let Some(head) = line.strip_prefix(b"*") {
            // the path may hold spaces: the two numbers are at the end
            let mut parts = head.rsplitn(3, |&b| b == b' ');
            let number = |p: Option<&[u8]>| std::str::from_utf8(p?).ok()?.parse::<i64>().ok();
            let (mtime, size) = (number(parts.next())?, number(parts.next())?);
            let path = OsString::from_vec(unescape(parts.next()?)?).into();
            entries.push(Entry { path, size: u64::try_from(size).ok()?, mtime, edit: Edit::default() });
        } else {
            entries.last_mut()?.edit.read(std::str::from_utf8(line).ok()?);
        }
    }
    Some(entries)
}

// ---------- the edited photo as a file ----------

/// The edited photo at full size as a file, and its extension: a JPEG stays a JPEG and gets the original's EXIF data,
/// upright; a PNG stays a PNG; anything else becomes a JPEG.
// ponytail: decoded whole on one go, so photos over 40 million pixels are refused (decode.rs); in tiles if needed
pub fn export(item: &Item, edit: &Edit) -> io::Result<(Vec<u8>, &'static str)> {
    let (w, h) = (item.meta.width, item.meta.height);
    let (src, from, aspect) = if w > 0 && h > 0 {
        let aspect = w as f32 / h as f32;
        let from = edit.needs(aspect, WHOLE);
        let px = |a: f32, b: f32, n: u32| ((a * n as f32).floor() as u32, ((b * n as f32).ceil() as u32).min(n));
        let ((x0, x1), (y0, y1)) = (px(from[0], from[2], w), px(from[1], from[3], h));
        let part = decode::part(item, Rect { x: x0, y: y0, w: (x1 - x0).max(1), h: (y1 - y0).max(1) }, 8)?;
        // what was decoded, exactly
        let got =
            [x0 as f32 / w as f32, y0 as f32 / h as f32, (x0 + part.width()) as f32 / w as f32, (y0 + part.height()) as f32 / h as f32];
        (part, got, aspect)
    } else {
        let whole = decode::fit(item, (u32::MAX, u32::MAX))?;
        let aspect = whole.width() as f32 / whole.height() as f32;
        (whole, WHOLE, aspect)
    };
    // the pixels of the original, from those of the part
    let full = ((src.width() as f32 / (from[2] - from[0])).round() as u32, (src.height() as f32 / (from[3] - from[1])).round() as u32);
    let image = edit.draw(&src, from, aspect, WHOLE, edit.size(full.0, full.1));
    let bytes = fs::read(&item.path)?;
    if bytes.starts_with(b"\x89PNG") {
        let mut out = io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image).to_rgb8().write_to(&mut out, image::ImageFormat::Png).map_err(io::Error::other)?;
        return Ok((out.into_inner(), "png"));
    }
    let jpeg = decode::to_jpeg(&image, 92)?;
    let exif = bytes.starts_with(&[0xff, 0xd8]).then(|| upright_exif(&bytes, image.dimensions())).flatten();
    Ok(match exif {
        // right after the start: SOI, APP1, then the rest
        Some(app1) => ([&jpeg[..2], &app1, &jpeg[2..]].concat(), "jpg"),
        None => (jpeg, "jpg"),
    })
}

/// The EXIF segment (APP1) of a JPEG, with the orientation set to upright, the new size, and without its small
/// picture, which would show the original.
fn upright_exif(jpeg: &[u8], (w, h): (u32, u32)) -> Option<Vec<u8>> {
    let mut at = 2;
    let segment = loop {
        let (marker, len) = (*jpeg.get(at + 1)?, u16::from_be_bytes([*jpeg.get(at + 2)?, *jpeg.get(at + 3)?]) as usize);
        if jpeg[at] != 0xff || marker == 0xda || len < 2 {
            return None;
        }
        let body = jpeg.get(at + 4..at + 2 + len)?;
        if marker == 0xe1 && body.starts_with(b"Exif\0\0") {
            break body;
        }
        at += 2 + len;
    };
    let mut tiff = segment[6..].to_vec();
    let big = tiff.starts_with(b"MM");
    let get = |t: &[u8], at: usize, n: usize| -> Option<u32> {
        let b = t.get(at..at + n)?;
        Some(if big { b.iter().fold(0, |v, &x| (v << 8) | x as u32) } else { b.iter().rev().fold(0, |v, &x| (v << 8) | x as u32) })
    };
    let put = |t: &mut [u8], at: usize, n: usize, v: u32| -> Option<()> {
        let b = t.get_mut(at..at + n)?;
        for (i, x) in b.iter_mut().enumerate() {
            *x = (v >> (8 * if big { n - 1 - i } else { i })) as u8;
        }
        Some(())
    };
    // the first list of tags: orientation, the place of the EXIF tags, and the next list (the small picture) cut off
    let ifd0 = get(&tiff, 4, 4)? as usize;
    let count = get(&tiff, ifd0, 2)? as usize;
    let mut exif_ifd = None;
    for i in 0..count {
        let e = ifd0 + 2 + 12 * i;
        match get(&tiff, e, 2)? {
            0x0112 => put(&mut tiff, e + 8, 2, 1)?,
            0x8769 => exif_ifd = Some(get(&tiff, e + 8, 4)? as usize),
            _ => {}
        }
    }
    put(&mut tiff, ifd0 + 2 + 12 * count, 4, 0)?;
    if let Some(ifd) = exif_ifd {
        for i in 0..get(&tiff, ifd, 2)? as usize {
            let e = ifd + 2 + 12 * i;
            let size = match get(&tiff, e, 2)? {
                0xa002 => w,
                0xa003 => h,
                _ => continue,
            };
            // a short or a long number
            if get(&tiff, e + 2, 2)? == 3 {
                put(&mut tiff, e + 8, 2, size.min(65535))?;
            } else {
                put(&mut tiff, e + 8, 4, size)?;
            }
        }
    }
    let len = u16::try_from(tiff.len() + 8).ok()?;
    Some([&[0xff, 0xe1][..], &len.to_be_bytes(), b"Exif\0\0", &tiff].concat())
}

/// Writes the edited photo beside the original, under a name of its own ("-edited"), never over another file. It
/// keeps the original's time, so it sorts next to it. Returns where it is.
pub fn save_copy(item: &Item, edit: &Edit) -> io::Result<PathBuf> {
    let (bytes, ext) = export(item, edit)?;
    let stem = item.path.file_stem().unwrap_or_default().to_owned();
    let names = (1..1000).map(|n| {
        let mut name = stem.clone();
        name.push(if n == 1 { "-edited".to_string() } else { format!("-edited-{n}") });
        name.push(".");
        name.push(ext);
        item.path.with_file_name(name)
    });
    for to in names {
        match fs::File::create_new(&to) {
            Ok(mut f) => {
                let written = io::Write::write_all(&mut f, &bytes).and_then(|_| f.sync_all());
                if let Err(e) = written {
                    let _ = fs::remove_file(&to);
                    return Err(e);
                }
                let when = std::time::UNIX_EPOCH + std::time::Duration::from_nanos(item.mtime.max(0) as u64);
                let _ = f.set_modified(when); // only the order of the photos depends on it
                return Ok(to);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Writes the edited photos into `dir` for the share menu, under their own names, and returns where each one is.
/// What the last shares left there goes once it is an hour old.
pub fn for_sharing(dir: &Path, photos: &[(Arc<Item>, Edit)]) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    for e in fs::read_dir(dir)?.flatten() {
        if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < old) {
            let _ = fs::remove_file(e.path());
        }
    }
    let mut out: Vec<PathBuf> = vec![];
    for (item, edit) in photos {
        let (bytes, ext) = export(item, edit)?;
        let stem = item.path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        // two photos of the same name from two folders
        let name = |n: usize| dir.join(if n == 1 { format!("{stem}.{ext}") } else { format!("{stem}-{n}.{ext}") });
        let to = (1..).map(name).find(|p| !out.contains(p)).unwrap_or_else(|| name(0));
        write_atomic(&to, &bytes, false)?;
        out.push(to);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Meta;

    fn item(path: &Path, size: u64, mtime: i64) -> Item {
        Item { path: path.into(), size, mtime, ..Default::default() }
    }
    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
    }

    #[test]
    fn the_file_keeps_everything_and_finds_photos_again() {
        let dir = crate::test_dir("edits");
        let file = dir.join("edits");
        let _ = fs::remove_file(&file);
        let (a, b) = (dir.join("a b.jpg"), dir.join("odd\\n\n.jpg"));
        fs::write(&a, "a").unwrap();
        let (ia, ib) = (item(&a, 4386112, 1_765_715_112_000_000_001), item(&b, 9, 5));
        let edit =
            Edit { crop: [0.06, 0.08, 0.94, 0.9], angle: -2.5, adjust: [0.2, 0.1, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0], ..Default::default() };
        let mut e = Edits::open(file.clone()).unwrap();
        e.set(&ia, edit.clone()).unwrap();
        e.set(&ib, Edit { turn: 3, mirror: true, filter: Some((1, 0.8)), ..Default::default() }).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        let first =
            format!("gallery edits 1\n*{} 4386112 1765715112000000001\ncrop 0.06 0.08 0.94 0.9\nangle -2.5\nlight 0.2\n", a.display());
        assert!(text.starts_with(&first), "{text}");
        assert!(text.ends_with("turn 3\nmirror\nfilter warm 0.8\n"), "{text}");

        // a newer version's lines stay, and a value out of its range is held inside it
        fs::write(&file, text.clone() + "sharpen 0.5\nfilter dreamy 1\nlight 7\n").unwrap();
        let mut e = Edits::open(file.clone()).unwrap();
        let got = e.get(&ib).unwrap().clone();
        assert_eq!(
            (got.other.clone(), got.adjust[0], got.filter),
            (vec!["sharpen 0.5".to_string(), "filter dreamy 1".into()], 1.0, Some((1, 0.8)))
        );
        assert_eq!(e.get(&ia), Some(&edit));
        // another file under the same name has no edit
        assert!(e.get(&item(&a, 4386112, 7)).is_none());
        e.set(&ia, Edit { angle: 1.0, ..edit.clone() }).unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("sharpen 0.5\nfilter dreamy 1\n"));

        // renamed by another app: found by size and time, as the old name is gone; the original takes the entry away
        let moved = dir.join("moved.jpg");
        fs::rename(&a, &moved).unwrap();
        let im = item(&moved, ia.size, ia.mtime);
        assert_eq!(e.get(&im).map(|x| x.angle), Some(1.0));
        e.set(&im, Edit::default()).unwrap();
        assert!(e.get(&im).is_none() && e.get(&ia).is_none() && Edits::open(file.clone()).unwrap().entries.len() == 1);
        fs::remove_file(&moved).unwrap();

        // something else is never overwritten
        fs::write(&file, "something else\n").unwrap();
        assert!(Edits::open(file.clone()).is_err() && e.set(&ia, edit.clone()).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"something else\n");
        assert!(Edits::default().set(&ia, edit).is_err());
        fs::remove_file(&file).unwrap();
    }

    #[test]
    fn edits_go_along_to_recently_deleted_and_back() {
        let dir = crate::test_dir("edits-trash");
        let file = dir.join("edits");
        let _ = fs::remove_file(&file);
        let path = dir.join("p.jpg");
        fs::write(&path, "photo").unwrap();
        let (size, mtime) = crate::index::stat(&path).unwrap();
        let photo = Arc::new(item(&path, size, mtime));
        let mut e = Edits::open(file.clone()).unwrap();
        let edit = Edit { adjust: [0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
        e.set(&photo, edit.clone()).unwrap();
        // a new photo takes the name while the old one is deleted: it has no edit, the deleted one keeps it
        let mut trash = trash::Trash::default();
        let deleted = trash.delete(vec![photo.clone()], 1_800_000_000).remove(0).1.unwrap().unwrap();
        fs::write(&path, "new photo").unwrap();
        let (s2, m2) = crate::index::stat(&path).unwrap();
        assert!(e.get(&item(&path, s2, m2)).is_none());
        assert_eq!(e.get(&deleted), Some(&edit));
        fs::remove_file(&path).unwrap();
        // back under another name: still edited; removed for good: the entry goes
        let back = trash.recover(std::slice::from_ref(&deleted)).remove(0).1.unwrap();
        assert_eq!(e.get(&item(&back, size, mtime)), Some(&edit));
        let again = trash.delete(vec![Arc::new(item(&back, size, mtime))], 1_800_000_100).remove(0).1.unwrap().unwrap();
        trash.remove(std::slice::from_ref(&again));
        e.forget(std::slice::from_ref(&again)).unwrap();
        assert!(Edits::open(file.clone()).unwrap().entries.is_empty());
        fs::remove_file(&file).unwrap();
    }

    #[test]
    fn place_turn_and_mirror() {
        let a = 4.0 / 3.0;
        let e = Edit::default();
        assert!(near(e.source(a, (0.25, 0.75)), (0.25, 0.75)));
        // a quarter clockwise: the top left of the view was the bottom left of the original
        let t = e.turned();
        assert_eq!(t.frame_aspect(a), 0.75);
        assert!(near(t.source(a, (0.0, 0.0)), (0.0, 1.0)) && near(t.source(a, (1.0, 0.0)), (0.0, 0.0)));
        assert!(near(e.mirrored().source(a, (0.1, 0.2)), (0.9, 0.2)));
        // turning four times, or mirroring twice, is the original; the crop goes along
        let c = Edit { crop: [0.1, 0.2, 0.5, 0.9], angle: 3.0, ..Default::default() };
        let four = c.turned().turned().turned().turned();
        let same = |e: &Edit| e.crop.iter().zip(c.crop).all(|(x, y)| (x - y).abs() < 1e-6) && Edit { crop: c.crop, ..e.clone() } == c;
        assert!(same(&four) && same(&c.mirrored().mirrored()));
        // the view turned shows the same points: what was at the top left of the crop is now at its top right
        let p = c.source(a, c.in_frame((0.0, 0.0)));
        assert!(near(c.turned().source(a, c.turned().in_frame((1.0, 0.0))), p));
        let m = c.turned().mirrored();
        assert!(near(m.source(a, m.in_frame((0.0, 0.0))), p));
        // straightened: the corners of the frame lie outside the picture, so a whole crop does not fit
        let s = Edit { angle: 10.0, ..Default::default() };
        assert!(!s.fits(a, WHOLE) && s.fits(a, [0.2, 0.2, 0.8, 0.8]));
        let k = s.shrink(a, WHOLE);
        assert!(s.fits(a, k) && k[2] - k[0] > 0.7 && ((k[0] + k[2]) / 2.0 - 0.5).abs() < 1e-3, "{k:?}");
        assert_eq!(Edit { crop: [0.0, 0.0, 0.5, 1.0], ..Default::default() }.size(4000, 3000), (2000, 3000));
        assert_eq!(Edit { crop: [0.0, 0.0, 0.5, 1.0], turn: 1, ..Default::default() }.size(4000, 3000), (1500, 4000));
    }

    #[test]
    fn light_and_color() {
        let none = [0.0; 8];
        assert!((0..=10).all(|i| (tone(i as f32 / 10.0, &none) - i as f32 / 10.0).abs() < 1e-6));
        let with = |i: usize, v: f32| {
            let mut a = [0.0; 8];
            a[i] = v;
            a
        };
        // ends stay, the middle moves the right way
        for (i, v, up) in [(0, 0.5, true), (0, -0.5, false), (3, 0.5, true), (2, -0.5, false)] {
            let a = with(i, v);
            let x = if i == 2 { 0.7 } else { 0.4 };
            assert!(tone(0.0, &a) == 0.0 && tone(1.0, &a) == 1.0 && (tone(x, &a) > x) == up, "{i} {v}");
        }
        assert!(tone(0.2, &with(1, 0.5)) < 0.2 && tone(0.8, &with(1, 0.5)) > 0.8 && tone(0.2, &with(1, -0.5)) > 0.2);
        let gray = Look::new(with(4, -1.0)).color([0.8, 0.2, 0.1], (0.5, 0.5));
        assert!(gray[0] == gray[1] && gray[1] == gray[2]);
        let warm = Look::new(with(5, 1.0)).color([0.5, 0.5, 0.5], (0.5, 0.5));
        assert!(warm[0] > warm[1] && warm[1] > warm[2]);
        let v = Look::new(with(7, 1.0));
        assert!(v.color([0.5; 3], (0.0, 0.0))[0] < 80 && v.color([0.5; 3], (0.5, 0.5))[0] == 128);
        // a filter at half strength is half of its adjustments, on top of the user's own
        let e = Edit { adjust: with(0, 0.1), filter: Some((4, 0.5)), ..Default::default() };
        assert_eq!((e.look()[0], e.look()[4], e.look()[1]), (0.1, -0.5, 0.05));
    }

    #[test]
    fn auto_brightens_the_dark_and_steepens_the_flat() {
        let picture = |f: &dyn Fn(usize) -> u8| (0..64 * 64).flat_map(|i| [f(i), f(i), f(i), 255]).collect::<Vec<u8>>();
        let dark = auto(&picture(&|i| (i % 50) as u8));
        let bright = auto(&picture(&|i| 200 + (i % 50) as u8));
        let flat = auto(&picture(&|i| 100 + (i % 40) as u8));
        let fine = auto(&picture(&|i| (i % 256) as u8));
        assert!(dark[0] > 0.3 && bright[0] < -0.3 && flat[1] > 0.3 && fine[1] == 0.0, "{dark:?} {bright:?} {flat:?} {fine:?}");
        assert!(dark[2] > 0.0 && auto(&[]) == [0.0; 3]);
    }

    #[test]
    fn drawn_pixels_follow_the_place() {
        // the left half red, the right half blue
        let src = RgbaImage::from_fn(200, 100, |x, _| image::Rgba(if x < 100 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }));
        let left = Edit { crop: [0.0, 0.0, 0.5, 1.0], ..Default::default() }.draw_whole(&src);
        assert_eq!(left.dimensions(), (100, 100));
        assert!(left.pixels().all(|p| p.0 == [255, 0, 0, 255]));
        let turned = Edit::default().turned().draw_whole(&src);
        assert_eq!(turned.dimensions(), (100, 200));
        // turned clockwise: the left half is at the top now
        assert_eq!((turned.get_pixel(50, 10).0, turned.get_pixel(50, 190).0), ([255, 0, 0, 255], [0, 0, 255, 255]));
        let mirrored = Edit::default().mirrored().draw_whole(&src);
        assert_eq!(mirrored.get_pixel(10, 50).0, [0, 0, 255, 255]);
        // a part of the edited picture from a part of the original
        let e = Edit { crop: [0.5, 0.0, 1.0, 1.0], ..Default::default() };
        let from = e.needs(2.0, WHOLE);
        assert!(near((from[0], from[2]), (0.5, 1.0)));
        let half = image::imageops::crop_imm(&src, 100, 0, 100, 100).to_image();
        assert!(e.draw(&half, from, 2.0, WHOLE, (50, 50)).pixels().all(|p| p.0 == [0, 0, 255, 255]));
    }

    #[test]
    fn a_saved_copy_is_upright_with_its_exif() {
        let dir = crate::test_dir("edits-copy");
        let path = dir.join("shot.jpg");
        let src = RgbaImage::from_fn(64, 32, |x, _| image::Rgba([(x * 4) as u8, 90, 30, 255]));
        // EXIF in Motorola order: orientation 6, a link to the EXIF tags with the size, and a second list
        let mut tiff = b"MM\0\x2a\0\0\0\x08\0\x02".to_vec();
        tiff.extend([0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0]);
        tiff.extend([0x87, 0x69, 0, 4, 0, 0, 0, 1, 0, 0, 0, 38]);
        tiff.extend([0, 0, 0, 60]);
        tiff.extend([0, 1, 0xa0, 0x02, 0, 4, 0, 0, 0, 1, 0, 0, 0, 64, 0, 0, 0, 0]);
        tiff.resize(80, 0);
        let app1 = [&[0xff, 0xe1][..], &((tiff.len() + 8) as u16).to_be_bytes(), b"Exif\0\0", &tiff].concat();
        let jpeg = decode::to_jpeg(&src, 95).unwrap();
        fs::write(&path, [&jpeg[..2], &app1, &jpeg[2..]].concat()).unwrap();
        let (size, mtime) = crate::index::stat(&path).unwrap();
        // turned by its EXIF: 32 x 64 upright
        let it = Item {
            path: path.clone(),
            size,
            mtime,
            meta: Meta { width: 32, height: 64, orientation: 6, ..Default::default() },
            ..Default::default()
        };
        let edit = Edit { crop: [0.0, 0.0, 1.0, 0.5], ..Default::default() };
        let copy = save_copy(&it, &edit).unwrap();
        assert_eq!(copy, dir.join("shot-edited.jpg"));
        let bytes = fs::read(&copy).unwrap();
        let exif = exif::Reader::new().read_from_container(&mut io::Cursor::new(&bytes)).unwrap();
        let tag = |t| exif.get_field(t, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0));
        assert_eq!((tag(exif::Tag::Orientation), tag(exif::Tag::PixelXDimension)), (Some(1), Some(32)));
        assert!(exif.fields().all(|f| f.ifd_num == exif::In::PRIMARY));
        let back = decode::jpeg(&bytes, 1, (u32::MAX, u32::MAX), None).unwrap();
        assert_eq!(back.dimensions(), (32, 32));
        // never over another file
        assert_eq!(save_copy(&it, &edit).unwrap(), dir.join("shot-edited-2.jpg"));
        assert_eq!(fs::metadata(&copy).unwrap().modified().unwrap(), std::time::UNIX_EPOCH + std::time::Duration::from_nanos(mtime as u64));
        let shared = for_sharing(&dir.join("share"), &[(Arc::new(it), edit)]).unwrap();
        assert_eq!(shared, [dir.join("share/shot.jpg")]);
        for f in [copy, dir.join("shot-edited-2.jpg"), shared[0].clone(), path] {
            fs::remove_file(f).unwrap();
        }
    }
}
