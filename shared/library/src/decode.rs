//! Pictures as upright RGBA pixels. JPEG goes through the phone's libturbojpeg, which can decode
//! at 1/8, 2/8 ... of the size and only a part; PNG, WebP and GIF (first frame) through `image`;
//! video frames through the phone's own thumbnail program.
use crate::index::Item;
use image::{imageops, RgbaImage};
use std::{
    ffi::{c_char, c_int, c_void, CStr},
    fs, io,
    path::Path,
    process::{Child, Command, Stdio},
    sync::OnceLock,
    time::{Duration, Instant},
};

/// More pixels than this are never decoded at once: a file made to be huge would use up the memory, and the system
/// would end the app at every start. A real photo is far below it, because it is decoded small or in parts.
const MOST_PIXELS: u64 = 40_000_000;

/// Part of a photo in its own pixels, counted on the upright picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// The whole picture with its short side scaled down to `side`. Very long pictures get less.
pub fn thumb(item: &Item, side: u32) -> io::Result<RgbaImage> {
    let fit = |w: u32, h: u32| {
        let long = (w.max(h) as u64 * side as u64 / w.min(h).max(1) as u64).clamp(side as u64, side as u64 * 3) as u32;
        if w > h {
            (long, side)
        } else {
            (side, long)
        }
    };
    let image = match (embedded(item, side), item.meta.width) {
        (Some(image), _) => image,
        (None, 0) => decode(item, (side * 3, side * 3), None)?, // size not known
        _ => decode(item, fit(item.meta.width, item.meta.height), None)?,
    };
    let (w, h) = image.dimensions();
    let (fit_w, fit_h) = fit(w, h);
    let scale = (fit_w as f64 / w as f64).min(fit_h as f64 / h as f64);
    if scale >= 1.0 {
        return Ok(image);
    }
    let to = |n: u32| ((n as f64 * scale).round() as u32).max(1);
    Ok(imageops::thumbnail(&image, to(w), to(h)))
}

/// The small picture that cameras put into the head of the file, if it is large enough and shows
/// the same: some have black bars.
fn embedded(item: &Item, side: u32) -> Option<RgbaImage> {
    let (w, h) = (item.meta.width as f64, item.meta.height as f64);
    let image = jpeg(&crate::index::embedded_jpeg(&item.path)?, item.meta.orientation, (u32::MAX, u32::MAX), None).ok()?;
    let (iw, ih) = (image.width() as f64, image.height() as f64);
    (iw.min(ih) >= side as f64 * 0.95 && (iw * h / (ih * w) - 1.0).abs() < 0.02).then_some(image)
}

/// The whole picture, at least as large as it appears inside `screen` (up to twice that: the
/// graphics chip does the rest), but never larger than it is.
pub fn fit(item: &Item, screen: (u32, u32)) -> io::Result<RgbaImage> {
    decode(item, screen, None)
}

/// A part at `eighths`/8 of the full size, for zoom.
// ponytail: other formats than JPEG are decoded whole for each part
pub fn part(item: &Item, rect: Rect, eighths: u32) -> io::Result<RgbaImage> {
    decode(item, (0, 0), Some((rect, eighths.clamp(1, 8))))
}

fn decode(item: &Item, fit: (u32, u32), part: Option<(Rect, u32)>) -> io::Result<RgbaImage> {
    if item.video {
        return video_frame(&item.path, fit);
    }
    let bytes = fs::read(&item.path)?;
    if bytes.starts_with(&[0xff, 0xd8]) {
        return jpeg(&bytes, item.meta.orientation, fit, part);
    }
    let size = image::ImageReader::new(io::Cursor::new(&bytes)).with_guessed_format()?.into_dimensions().map_err(io::Error::other)?;
    if size.0 as u64 * size.1 as u64 > MOST_PIXELS {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let image = image::load_from_memory(&bytes).map_err(io::Error::other)?;
    let see_through = image.color().has_alpha();
    let mut image = image.into_rgba8();
    if see_through {
        // on white, as most such pictures are made for paper-white pages
        for p in image.pixels_mut() {
            let a = p.0[3] as u32;
            p.0 = [0, 1, 2, 3].map(|i| if i == 3 { 255 } else { ((p.0[i] as u32 * a + 255 * (255 - a)) / 255) as u8 });
        }
    }
    let full = image.dimensions();
    image = turn(image, item.meta.orientation, Rect { x: 0, y: 0, w: full.0, h: full.1 });
    Ok(match part {
        None => image,
        Some((r, n)) => {
            let cut = imageops::crop_imm(&image, r.x, r.y, r.w, r.h).to_image();
            let to = |v: u32| (v * n).div_ceil(8).max(1);
            if n == 8 {
                cut
            } else {
                imageops::thumbnail(&cut, to(cut.width()), to(cut.height()))
            }
        }
    })
}

/// Cuts `r` (as stored) out of the picture and turns it upright.
fn turn(src: RgbaImage, orientation: u8, r: Rect) -> RgbaImage {
    if orientation <= 1 && (r.x, r.y, r.w, r.h) == (0, 0, src.width(), src.height()) {
        return src;
    }
    let stride = src.width() as isize;
    // start in the source, and its steps for one pixel right and one down in the result
    let (right, down) = (r.w as isize - 1, (r.h as isize - 1) * stride);
    let (start, dx, dy) = match orientation {
        2 => (right, -1, stride),
        3 => (right + down, -1, -stride),
        4 => (down, 1, -stride),
        5 => (0, stride, 1),
        6 => (down, -stride, 1),
        7 => (right + down, -stride, -1),
        8 => (right, stride, -1),
        _ => (0, 1, stride),
    };
    let start = start + r.y as isize * stride + r.x as isize;
    let (w, h) = if orientation >= 5 { (r.h, r.w) } else { (r.w, r.h) };
    let mut image = RgbaImage::new(w, h);
    let from = src.as_raw().as_chunks::<4>().0;
    let w = w as usize;
    // in small blocks, so that going down the source's columns stays inside the processor's cache
    const BLOCK: usize = 16;
    for (by, rows) in image.as_chunks_mut::<4>().0.chunks_mut(w * BLOCK).enumerate() {
        for bx in (0..w).step_by(BLOCK) {
            for (y, row) in rows.chunks_exact_mut(w).enumerate() {
                let mut s = start + (by * BLOCK + y) as isize * dy + bx as isize * dx;
                for px in &mut row[bx..(bx + BLOCK).min(w)] {
                    *px = from[s as usize];
                    s += dx;
                }
            }
        }
    }
    image
}

/// `r` counted on the upright picture of the stored size `w` x `h`, as stored. `turn` undone.
fn as_stored(r: Rect, orientation: u8, w: u32, h: u32) -> Rect {
    let Rect { x, y, w: rw, h: rh } = r;
    let (x, y, rw, rh) = if orientation >= 5 { (y, x, rh, rw) } else { (x, y, rw, rh) };
    Rect {
        x: if matches!(orientation, 2 | 3 | 7 | 8) { w - x - rw } else { x },
        y: if matches!(orientation, 3 | 4 | 6 | 7) { h - y - rh } else { y },
        w: rw,
        h: rh,
    }
}

// ---------- libturbojpeg ----------
type Handle = *mut c_void;
#[repr(C)]
struct Scale(c_int, c_int);
#[repr(C)]
#[derive(Clone, Copy)]
struct Region(c_int, c_int, c_int, c_int);
const QUALITY: c_int = 3;
const SUBSAMPLING: c_int = 4;
const WIDTH: c_int = 5;
const HEIGHT: c_int = 6;
const FAST_UPSAMPLE: c_int = 9;
const RGBA: c_int = 7;

macro_rules! turbo {
    ($($name:ident: fn($($t:ty),*) $(-> $r:ty)?;)*) => {
        #[allow(non_snake_case, reason = "the names of turbojpeg.h")]
        struct Turbo { $($name: unsafe extern "C" fn($($t),*) $(-> $r)?),* }
        fn turbo() -> io::Result<&'static Turbo> {
            static LIB: OnceLock<Option<Turbo>> = OnceLock::new();
            // SAFETY: the names and types are those of turbojpeg.h 3, and the library is never unloaded
            LIB.get_or_init(|| unsafe {
                let lib = libc::dlopen(c"libturbojpeg.so.0".as_ptr(), libc::RTLD_NOW);
                if lib.is_null() { return None; }
                Some(Turbo { $($name: {
                    let f = libc::dlsym(lib, concat!(stringify!($name), "\0").as_ptr() as *const c_char);
                    if f.is_null() { return None; }
                    std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($t),*) $(-> $r)?>(f)
                }),* })
            }).as_ref().ok_or_else(|| io::Error::other("libturbojpeg 3 is missing"))
        }
    };
}
turbo! {
    tj3Init: fn(c_int) -> Handle;
    tj3Destroy: fn(Handle);
    tj3Set: fn(Handle, c_int, c_int) -> c_int;
    tj3Get: fn(Handle, c_int) -> c_int;
    tj3GetErrorStr: fn(Handle) -> *const c_char;
    tj3GetErrorCode: fn(Handle) -> c_int;
    tj3DecompressHeader: fn(Handle, *const u8, usize) -> c_int;
    tj3SetScalingFactor: fn(Handle, Scale) -> c_int;
    tj3SetCroppingRegion: fn(Handle, Region) -> c_int;
    tj3Decompress8: fn(Handle, *const u8, usize, *mut u8, c_int, c_int) -> c_int;
    tj3Compress8: fn(Handle, *const u8, c_int, c_int, c_int, c_int, *mut *mut u8, *mut usize) -> c_int;
    tj3Free: fn(*mut c_void);
}

struct Jpeg(&'static Turbo, Handle);
impl Drop for Jpeg {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and not used again
        unsafe { (self.0.tj3Destroy)(self.1) }
    }
}
impl Jpeg {
    fn new(kind: c_int) -> io::Result<Jpeg> {
        let t = turbo()?;
        // SAFETY: takes a number only
        let h = unsafe { (t.tj3Init)(kind) };
        if h.is_null() {
            Err(io::ErrorKind::OutOfMemory.into())
        } else {
            Ok(Jpeg(t, h))
        }
    }
    /// A warning (a damaged or cut off photo) still gives a picture.
    fn check(&self, result: c_int) -> io::Result<()> {
        // SAFETY: the handle is open
        if result == 0 || unsafe { (self.0.tj3GetErrorCode)(self.1) } == 0 {
            return Ok(());
        }
        // SAFETY: the text lives in the handle until its next call; it is copied before
        let text = unsafe { CStr::from_ptr((self.0.tj3GetErrorStr)(self.1)) };
        Err(io::Error::other(text.to_string_lossy().into_owned()))
    }
}

/// How many eighths of `w` x `h` are enough to fill `fit`. Three percent less will do.
fn eighths(w: u32, h: u32, fit: (u32, u32)) -> u32 {
    let scale = (fit.0 as f64 / w as f64).min(fit.1 as f64 / h as f64);
    ((scale * 8.0 * 0.97).ceil() as u32).clamp(1, 8)
}

pub(crate) fn jpeg(bytes: &[u8], orientation: u8, fit: (u32, u32), part: Option<(Rect, u32)>) -> io::Result<RgbaImage> {
    let j = Jpeg::new(1)?;
    let (t, h) = (j.0, j.1);
    // SAFETY: the handle is open, `bytes` goes with its length, and `image` has exactly the size that
    // the scale and the region set just before give; the library refuses a region it can't do
    unsafe {
        j.check((t.tj3DecompressHeader)(h, bytes.as_ptr(), bytes.len()))?;
        let (w, ht) = ((t.tj3Get)(h, WIDTH) as u32, (t.tj3Get)(h, HEIGHT) as u32);
        if w == 0 || ht == 0 || w > 65500 || ht > 65500 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let n = match part {
            Some((_, n)) => n,
            None => eighths(w, ht, if orientation >= 5 { (fit.1, fit.0) } else { fit }),
        };
        // it only knows the fractions in their shortest form
        let cut = 1 << n.trailing_zeros().min(3);
        j.check((t.tj3SetScalingFactor)(h, Scale((n / cut) as c_int, (8 / cut) as c_int)))?;
        let (sw, sh) = ((w * n).div_ceil(8), (ht * n).div_ceil(8));
        // what to decode, and what to keep of that
        let mut whole = Rect { x: 0, y: 0, w: sw, h: sh };
        let mut keep = whole;
        if let Some((r, n)) = part {
            let (uw, uh) = if orientation >= 5 { (ht, w) } else { (w, ht) };
            let (x, y) = (r.x.min(uw - 1), r.y.min(uh - 1));
            let r = as_stored(Rect { x, y, w: r.w.clamp(1, uw - x), h: r.h.clamp(1, uh - y) }, orientation, w, ht);
            let (x, y) = (r.x * n / 8, r.y * n / 8);
            let right = ((r.x + r.w) * n).div_ceil(8);
            // the left edge has to lie on a compressed block (16 pixels at most at full size; 32 for 4:1:1)
            let block = match (t.tj3Get)(h, SUBSAMPLING) {
                0 | 3 | 4 => n,
                1 | 2 => 2 * n,
                _ => 4 * n,
            };
            let left = x / block * block;
            whole = Rect { x: left, y, w: right - left, h: ((r.y + r.h) * n).div_ceil(8) - y };
            keep = Rect { x: x - left, y: 0, w: right - x, h: whole.h };
            j.check((t.tj3SetCroppingRegion)(h, Region(left as c_int, y as c_int, whole.w as c_int, whole.h as c_int)))?;
        } else {
            (t.tj3Set)(h, FAST_UPSAMPLE, 1);
        }
        if whole.w as u64 * whole.h as u64 > MOST_PIXELS {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut image = RgbaImage::new(whole.w, whole.h);
        j.check((t.tj3Decompress8)(h, bytes.as_ptr(), bytes.len(), image.as_mut_ptr(), whole.w as c_int * 4, RGBA))?;
        Ok(turn(image, orientation, keep))
    }
}

pub fn to_jpeg(image: &RgbaImage, quality: i32) -> io::Result<Vec<u8>> {
    let j = Jpeg::new(0)?;
    let (t, h) = (j.0, j.1);
    let (mut out, mut len) = (std::ptr::null_mut(), 0);
    // SAFETY: `image` is `w` x `ht` pixels of 4 bytes; `out` is the library's memory of `len` bytes,
    // copied and then given back
    unsafe {
        (t.tj3Set)(h, QUALITY, quality);
        (t.tj3Set)(h, SUBSAMPLING, 2);
        let (w, ht) = (image.width() as c_int, image.height() as c_int);
        let result = j.check((t.tj3Compress8)(h, image.as_ptr(), w, w * 4, ht, RGBA, &mut out, &mut len));
        let bytes = if out.is_null() { Vec::new() } else { std::slice::from_raw_parts(out, len).to_vec() };
        (t.tj3Free)(out as *mut c_void);
        result.map(|_| bytes)
    }
}

/// A picture from a video, through the phone's own program (about 0.1 s). It knows H.264, VP8,
/// VP9, AV1 and MPEG-4, but not HEVC.
fn video_frame(path: &Path, fit: (u32, u32)) -> io::Result<RgbaImage> {
    let out = std::env::temp_dir().join(format!("frame-{}-{:?}.jpg", std::process::id(), std::thread::current().id()));
    let run = Command::new("/usr/bin/thumbnaild-video")
        .args(["--width", &fit.0.to_string(), "--height", &fit.1.to_string(), "--output"])
        .args([&out, path])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .and_then(|mut child| wait_at_most(&mut child, Duration::from_secs(5)));
    let bytes = fs::read(&out);
    let _ = fs::remove_file(&out);
    match (run?, bytes) {
        (true, Ok(b)) if !b.is_empty() => jpeg(&b, 1, fit, None),
        _ => Err(io::ErrorKind::Unsupported.into()),
    }
}

/// Waits for the program to end. False: it took longer and was stopped; a file that it hangs on must not hold up the
/// thread for good.
fn wait_at_most(child: &mut Child, time: Duration) -> io::Result<bool> {
    let end = Instant::now() + time;
    while child.try_wait()?.is_none() {
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_hangs_is_stopped() {
        let start = Instant::now();
        let mut hangs = Command::new("sleep").arg("30").spawn().unwrap();
        assert!(!wait_at_most(&mut hangs, Duration::from_millis(50)).unwrap() && start.elapsed() < Duration::from_secs(5));
        assert!(wait_at_most(&mut Command::new("true").spawn().unwrap(), Duration::from_secs(5)).unwrap());
    }
    /// A picture that says it is huge is refused before any memory is taken for it.
    #[test]
    fn a_huge_picture_is_refused() {
        // a PNG of 60,000 x 60,000 pixels with nothing in it
        let png: [u8; 65] = [
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 234, 96, 0, 0, 234, 96, 8, 6, 0, 0, 0, 128, 210, 117, 66,
            0, 0, 0, 8, 73, 68, 65, 84, 120, 156, 3, 0, 0, 0, 0, 1, 72, 6, 137, 210, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        let path = crate::test_dir("decode").join("huge.png");
        fs::write(&path, png).unwrap();
        let item = Item { path, meta: crate::index::Meta { orientation: 1, ..Default::default() }, ..Default::default() };
        assert_eq!(fit(&item, (1032, 2272)).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    /// Every orientation, and cutting a part, against the plain definition of EXIF's numbers.
    #[test]
    fn turning() {
        let (w, h) = (70, 130);
        let src = RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 7, 255]));
        let all = Rect { x: 0, y: 0, w, h };
        for o in 1..=8u8 {
            let up = match o {
                1 => src.clone(),
                2 => imageops::flip_horizontal(&src),
                3 => imageops::rotate180(&src),
                4 => imageops::flip_vertical(&src),
                5 => imageops::rotate90(&imageops::flip_vertical(&src)),
                6 => imageops::rotate90(&src),
                7 => imageops::rotate90(&imageops::flip_horizontal(&src)),
                _ => imageops::rotate270(&src),
            };
            assert!(turn(src.clone(), o, all) == up, "orientation {o}");
            let r = Rect { x: 5, y: 11, w: 23, h: 40 };
            let cut = imageops::crop_imm(&up, r.x, r.y, r.w, r.h).to_image();
            assert!(turn(src.clone(), o, as_stored(r, o, w, h)) == cut, "part with orientation {o}");
        }
    }

    /// A part must show the same place as the whole picture.
    #[test]
    fn jpeg_parts() {
        let src = RgbaImage::from_fn(800, 600, |x, y| image::Rgba([(x / 4) as u8, (y / 4) as u8, 90, 255]));
        let bytes = to_jpeg(&src, 95).unwrap();
        for o in 1..=8 {
            for n in [2, 3, 8] {
                let full = (if o >= 5 { 600 } else { 800 }, if o >= 5 { 800 } else { 600 });
                let whole = jpeg(&bytes, o, (full.0 * n / 8, full.1 * n / 8), None).unwrap();
                let r = Rect { x: 104, y: 200, w: 300, h: 160 };
                let p = jpeg(&bytes, o, (0, 0), Some((r, n))).unwrap();
                assert_eq!(p.dimensions(), ((r.w * n).div_ceil(8), r.h * n / 8));
                for (x, y) in [(0, 0), (p.width() - 1, 0), (p.width() / 2, p.height() - 1)] {
                    let (a, b) = (p.get_pixel(x, y).0, whole.get_pixel(r.x * n / 8 + x, r.y * n / 8 + y).0);
                    assert!((0..3).all(|c| a[c].abs_diff(b[c]) < 6), "{o} {n} {x},{y}: {a:?} {b:?}");
                }
            }
        }
        // beyond the edge: cut off, not a crash
        let r = Rect { x: 700, y: 500, w: 5000, h: 5000 };
        assert_eq!(jpeg(&bytes, 1, (0, 0), Some((r, 8))).unwrap().dimensions(), (100, 100));
        assert!(jpeg(&bytes[..300], 1, (100, 100), None).is_err() || jpeg(b"\xff\xd8\xff", 1, (9, 9), None).is_err());
    }

    #[test]
    fn sizes() {
        assert_eq!(eighths(4096, 3072, (1032, 2272)), 2);
        assert_eq!(eighths(3072, 4096, (1032, 2272)), 3);
        assert_eq!(eighths(640, 480, (1032, 2272)), 8);
    }
}
