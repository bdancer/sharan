//! Which photos and videos there are, newest first. The list of the last run is there at once;
//! `scan` then compares it with the folders and opens only files that are new or changed.
use crate::write_atomic;
use std::{
    collections::HashMap,
    ffi::{CString, OsStr},
    fs::{self, File},
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        Arc,
    },
    time::{Duration, Instant},
};

const PHOTOS: [&str; 7] = ["jpg", "jpeg", "png", "webp", "gif", "heic", "heif"];
const VIDEOS: [&str; 6] = ["mp4", "m4v", "mov", "3gp", "webm", "mkv"];

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Item {
    pub path: PathBuf,
    pub size: u64,
    /// last change of the file in ns since 1970
    pub mtime: i64,
    /// when it was taken, or else changed: seconds since 1970 on the wall clock of that place,
    /// so `when / 86400` is the day
    pub when: i64,
    pub video: bool,
    pub meta: Meta,
}

/// What has to be read from the file itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Meta {
    /// wall clock, 0 = not known
    pub taken: i64,
    /// as shown, after turning. 0 = not known
    pub width: u32,
    pub height: u32,
    /// EXIF, 1 to 8
    pub orientation: u8,
    /// 0 for photos and where the length is not known
    pub millis: u32,
}

/// The folders to look in. /run/media holds the memory cards.
pub fn roots(home: &Path) -> Vec<PathBuf> {
    ["Pictures", "Videos", "android_storage/DCIM", "android_storage/Pictures", "android_storage/Movies", "/run/media"]
        .iter()
        .map(|d| home.join(d))
        .collect()
}

pub struct Index {
    roots: Vec<PathBuf>,
    cache: PathBuf,
    items: Vec<Arc<Item>>,
}

impl Index {
    /// The list of the last run, without looking at any folder.
    pub fn open(roots: Vec<PathBuf>, cache: PathBuf) -> Index {
        // a missing or broken cache only means that all files are read again
        let mut items = fs::read(&cache).ok().and_then(|b| read_cache(&b)).unwrap_or_default();
        sort(&mut items);
        Index { roots, cache, items }
    }

    pub fn items(&self) -> &[Arc<Item>] {
        &self.items
    }

    /// Compares with the folders. True: the list is different now.
    pub fn scan(&mut self) -> bool {
        self.scan_and_watch(None)
    }

    /// Scans now, then after every change in the folders, on a thread that lives as long as the
    /// app. `changed` gets the list after the first scan in any case, then whenever it is different.
    pub fn follow(mut self, changed: impl Fn(Vec<Arc<Item>>) + Send + 'static) -> io::Result<()> {
        let watch = Watch::new()?;
        let mut first = true;
        std::thread::Builder::new().name("index".into()).spawn(move || loop {
            if self.scan_and_watch(Some(&watch)) | std::mem::take(&mut first) {
                changed(self.items.clone());
            }
            if watch.wait().is_err() {
                return;
            }
        })?;
        Ok(())
    }

    fn scan_and_watch(&mut self, watch: Option<&Watch>) -> bool {
        let mut found = Vec::new();
        for root in &self.roots {
            if let Some(w) = watch.filter(|_| !root.exists()) {
                // it can come later, as Android's folders do
                if let Some(a) = root.ancestors().find(|a| a.exists()) {
                    w.add(a, libc::IN_CREATE | libc::IN_MOVED_TO);
                }
            }
            walk(root, watch, &mut found);
        }
        let old: HashMap<&Path, &Arc<Item>> = self.items.iter().map(|i| (&*i.path, i)).collect();
        let (mut items, mut new) = (Vec::with_capacity(found.len()), Vec::new());
        for f in found {
            match old.get(&*f.path) {
                Some(o) if (o.size, o.mtime) == (f.size, f.mtime) => items.push((*o).clone()),
                _ => new.push(f),
            }
        }
        if new.is_empty() && items.len() == self.items.len() {
            return false;
        }
        items.extend(read_new(new));
        sort(&mut items);
        self.items = items;
        let _ = write_atomic(&self.cache, &write_cache(&self.items), false);
        true
    }
}

fn sort(items: &mut [Arc<Item>]) {
    items.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| b.path.cmp(&a.path)));
}

/// Size and time of change of a regular file.
pub(crate) fn stat(path: &Path) -> io::Result<(u64, i64)> {
    let m = fs::symlink_metadata(path)?;
    if !m.is_file() {
        return Err(io::Error::other("not a file"));
    }
    Ok((m.len(), m.mtime() * 1_000_000_000 + m.mtime_nsec()))
}

fn walk(dir: &Path, watch: Option<&Watch>, found: &mut Vec<Item>) {
    // watch first, then read: nothing can slip in between
    if let Some(w) = watch {
        w.add(dir, libc::IN_CREATE | libc::IN_CLOSE_WRITE | libc::IN_DELETE | libc::IN_MOVE | libc::IN_DELETE_SELF | libc::IN_MOVE_SELF);
    }
    if dir.join(".nomedia").exists() {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Ok(kind) = entry.file_type() else { continue };
        if name.as_bytes().starts_with(b".") {
            continue;
        }
        if kind.is_dir() {
            walk(&entry.path(), watch, found);
        } else if kind.is_file() {
            let Some(video) = is_video(&name) else { continue };
            let Ok(m) = entry.metadata() else { continue };
            let mtime = m.mtime() * 1_000_000_000 + m.mtime_nsec();
            found.push(Item { path: entry.path(), size: m.len(), mtime, video, ..Item::default() });
        }
    }
}

/// None: neither a photo nor a video.
pub(crate) fn is_video(name: &OsStr) -> Option<bool> {
    let ext = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    if VIDEOS.contains(&&*ext) {
        Some(true)
    } else {
        PHOTOS.contains(&&*ext).then_some(false)
    }
}

/// Opens the new files, on several threads.
pub(crate) fn read_new(mut new: Vec<Item>) -> Vec<Arc<Item>> {
    let next = AtomicUsize::new(0);
    let read = || {
        let mut metas = Vec::new();
        while let Some(i) = new.get(next.fetch_add(1, Relaxed)) {
            let meta = if i.video { video_meta(&i.path) } else { photo_meta(&i.path) };
            // a file that can't be read is listed all the same
            metas.push((&i.path, meta.unwrap_or(Meta { orientation: 1, ..Meta::default() })));
        }
        metas
    };
    let metas: HashMap<PathBuf, Meta> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..8.min(new.len())).map(|_| s.spawn(read)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap_or_default()).map(|(p, m)| (p.clone(), m)).collect()
    });
    new.drain(..)
        .map(|mut i| {
            i.meta = metas.get(&i.path).copied().unwrap_or_default();
            i.when = when(i.mtime, i.meta.taken);
            Arc::new(i)
        })
        .collect()
}

fn when(mtime: i64, taken: i64) -> i64 {
    if taken != 0 {
        taken
    } else {
        local(mtime.div_euclid(1_000_000_000))
    }
}

/// Seconds since 1970 to the same on this phone's wall clock.
pub fn local(unix: i64) -> i64 {
    // SAFETY: plain numbers and a pointer that may be null; the zone name in `tm` is not used
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&unix, &mut tm);
        unix + tm.tm_gmtoff
    }
}

// ---------- the cache file: little endian, in the order of Item ----------
const MAGIC: &[u8; 8] = b"gallery1";

fn write_cache(items: &[Arc<Item>]) -> Vec<u8> {
    let mut b = MAGIC.to_vec();
    for i in items {
        let (p, m) = (i.path.as_os_str().as_bytes(), &i.meta);
        b.extend((p.len() as u32).to_le_bytes());
        b.extend(p);
        b.extend(i.size.to_le_bytes());
        b.extend(i.mtime.to_le_bytes());
        b.extend(m.taken.to_le_bytes());
        b.extend(m.width.to_le_bytes());
        b.extend(m.height.to_le_bytes());
        b.extend(m.millis.to_le_bytes());
        b.extend([m.orientation, i.video as u8]);
    }
    b
}

fn read_cache(b: &[u8]) -> Option<Vec<Arc<Item>>> {
    fn take<const N: usize>(b: &mut &[u8]) -> Option<[u8; N]> {
        let (head, rest) = b.split_first_chunk::<N>()?;
        *b = rest;
        Some(*head)
    }
    let mut b = b.strip_prefix(MAGIC)?;
    let mut items = Vec::new();
    while !b.is_empty() {
        let len = u32::from_le_bytes(take(&mut b)?) as usize;
        let (path, rest) = b.split_at_checked(len)?;
        b = rest;
        let (size, mtime) = (u64::from_le_bytes(take(&mut b)?), i64::from_le_bytes(take(&mut b)?));
        let taken = i64::from_le_bytes(take(&mut b)?);
        let [width, height, millis] = [take(&mut b)?, take(&mut b)?, take(&mut b)?].map(u32::from_le_bytes);
        let [orientation, video] = take(&mut b)?;
        let meta = Meta { taken, width, height, orientation, millis };
        let path = Path::new(OsStr::from_bytes(path)).into();
        items.push(Arc::new(Item { path, size, mtime, when: when(mtime, taken), video: video != 0, meta }));
    }
    Some(items)
}

// ---------- reading the head of a file ----------
fn photo_meta(path: &Path) -> io::Result<Meta> {
    let exif = read_exif(path)?;
    let (mut width, mut height) = exif.size;
    let field = |tag| exif.data.as_ref().and_then(|e| e.get_field(tag, exif::In::PRIMARY));
    let orientation = field(exif::Tag::Orientation).and_then(|f| f.value.get_uint(0)).filter(|o| (1..=8).contains(o)).unwrap_or(1) as u8;
    let taken = [exif::Tag::DateTimeOriginal, exif::Tag::DateTime]
        .into_iter()
        .filter_map(|t| match &field(t)?.value {
            exif::Value::Ascii(v) => exif_date(v.first()?),
            _ => None,
        })
        .next()
        .unwrap_or(0);
    if orientation >= 5 {
        (width, height) = (height, width);
    }
    Ok(Meta { taken, width, height, orientation, millis: 0 })
}

struct Head {
    /// as stored, before turning
    size: (u32, u32),
    data: Option<exif::Exif>,
}

fn read_exif(path: &Path) -> io::Result<Head> {
    let mut f = BufReader::new(File::open(path)?);
    if f.fill_buf()?.starts_with(&[0xff, 0xd8]) {
        return jpeg_head(&mut f);
    }
    // PNG and GIF have no EXIF worth a look; the others say their size in it or in their head
    let png = f.fill_buf()?.starts_with(b"\x89PNG");
    let data = if png { None } else { exif::Reader::new().read_from_container(&mut f).ok() };
    let size = image::ImageReader::open(path)?.with_guessed_format()?.into_dimensions().ok();
    let tag = |t| data.as_ref().and_then(|e: &exif::Exif| e.get_field(t, exif::In::PRIMARY)?.value.get_uint(0)).unwrap_or(0);
    let size = size.unwrap_or_else(|| (tag(exif::Tag::PixelXDimension), tag(exif::Tag::PixelYDimension)));
    Ok(Head { size, data })
}

/// The thumbnail inside the EXIF data, a JPEG of its own.
pub(crate) fn embedded_jpeg(path: &Path) -> Option<Vec<u8>> {
    let e = read_exif(path).ok()?.data?;
    let number = |t| Some(e.get_field(t, exif::In::THUMBNAIL)?.value.get_uint(0)? as usize);
    let (at, len) = (number(exif::Tag::JPEGInterchangeFormat)?, number(exif::Tag::JPEGInterchangeFormatLength)?);
    Some(e.buf().get(at..at.checked_add(len)?)?.to_vec())
}

/// Walks the JPEG's segments up to the picture size, without reading the picture.
fn jpeg_head(f: &mut BufReader<File>) -> io::Result<Head> {
    let mut data = None;
    f.seek_relative(2)?;
    loop {
        let mut h = [0; 4];
        f.read_exact(&mut h)?;
        while h[1] == 0xff {
            // fill bytes before a marker
            h.copy_within(1.., 0);
            f.read_exact(&mut h[3..])?;
        }
        let len = (u16::from_be_bytes([h[2], h[3]]) as usize).checked_sub(2);
        let (0xff, Some(len)) = (h[0], len) else { return Err(io::ErrorKind::InvalidData.into()) };
        match h[1] {
            0xc0..=0xcf if ![0xc4, 0xc8, 0xcc].contains(&h[1]) => {
                let mut s = [0; 5];
                f.read_exact(&mut s)?;
                let n = |i| u16::from_be_bytes([s[i], s[i + 1]]) as u32;
                return Ok(Head { size: (n(3), n(1)), data });
            }
            0xe1 if data.is_none() => {
                let mut seg = vec![0; len];
                f.read_exact(&mut seg)?;
                if seg.starts_with(b"Exif\0\0") {
                    data = exif::Reader::new().read_raw(seg.split_off(6)).ok();
                }
            }
            _ => f.seek_relative(len as i64)?,
        }
    }
}

/// "2026:12:05 14:05:59" to seconds on the wall clock.
fn exif_date(s: &[u8]) -> Option<i64> {
    let d = exif::DateTime::from_ascii(s).ok()?;
    let ok = d.year >= 1900 && (1..=12).contains(&d.month) && (1..=31).contains(&d.day) && d.hour < 24 && d.minute < 60 && d.second < 61;
    ok.then(|| days(d.year as i64, d.month as i64, d.day as i64) * 86400 + d.hour as i64 * 3600 + d.minute as i64 * 60 + d.second as i64)
}

/// Days from 1970-01-01 to a date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + doy - 719468
}

/// MP4 and its relatives: size, length and date from the `moov` box. Others (WebM, MKV): nothing.
// ponytail: no length for WebM and MKV, read their EBML head if people have such files
fn video_meta(path: &Path) -> io::Result<Meta> {
    let mut f = File::open(path)?;
    let mut meta = Meta { orientation: 1, ..Meta::default() };
    let Some(moov) = find_moov(&mut f)? else { return Ok(meta) };
    for (kind, b) in boxes(&moov) {
        if kind == b"mvhd" {
            let (created, scale, length) =
                if b.first() == Some(&1) { (be(b, 4, 8), be(b, 20, 4), be(b, 24, 8)) } else { (be(b, 4, 4), be(b, 12, 4), be(b, 16, 4)) };
            meta.millis = (length.saturating_mul(1000) / scale.max(1)) as u32;
            // counted from 1904; some cameras leave it empty
            let unix = created as i64 - 2_082_844_800;
            if unix > 946_684_800 {
                meta.taken = local(unix);
            }
        }
        if kind == b"trak" {
            for (_, b) in boxes(b).filter(|(k, _)| *k == b"tkhd") {
                let m = if b.first() == Some(&1) { 52 } else { 40 };
                let (w, h) = (be(b, m + 36, 4) as u32 >> 16, be(b, m + 40, 4) as u32 >> 16);
                if w > 0 && h > 0 {
                    // the matrix starts with zero when the video is turned to its side
                    (meta.width, meta.height) = if be(b, m, 4) == 0 { (h, w) } else { (w, h) };
                }
            }
        }
    }
    Ok(meta)
}

fn find_moov(f: &mut File) -> io::Result<Option<Vec<u8>>> {
    let (end, mut at) = (f.metadata()?.len(), 0u64);
    while at + 8 <= end {
        let mut h = [0; 16];
        f.seek(SeekFrom::Start(at))?;
        let got = f.read(&mut h)?;
        let (mut size, mut head) = (be(&h, 0, 4), 8);
        if size == 1 && got == 16 {
            (size, head) = (be(&h, 8, 8), 16);
        }
        if &h[4..8] == b"moov" && (head..64 << 20).contains(&size) {
            let mut moov = Vec::new();
            f.seek(SeekFrom::Start(at + head))?;
            f.take(size - head).read_to_end(&mut moov)?;
            return Ok(Some(moov));
        }
        if size < head {
            break;
        }
        at = at.saturating_add(size);
    }
    Ok(None)
}

/// A big-endian number of `n` bytes, 0 beyond the end.
fn be(b: &[u8], at: usize, n: usize) -> u64 {
    b.get(at..at + n).map_or(0, |s| s.iter().fold(0, |v, &x| (v << 8) | x as u64))
}

fn boxes(mut b: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let size = be(b, 0, 4) as usize;
        let (this, rest) = b.split_at_checked(size.max(8))?;
        b = rest;
        Some((&this[4..8], &this[8..]))
    })
}

/// For the details page. Empty or 0 = not known.
#[derive(Debug, Default, PartialEq)]
pub struct Details {
    pub camera: String,
    /// seconds
    pub exposure: f64,
    pub aperture: f64,
    pub iso: u32,
    /// mm, as on a 35 mm camera
    pub focal_length: u32,
    /// degrees north and east
    pub place: Option<(f64, f64)>,
}

pub fn details(path: &Path) -> Details {
    use exif::{In, Tag, Value};
    let Some(e) = read_exif(path).ok().and_then(|h| h.data) else { return Details::default() };
    let value = |t| e.get_field(t, In::PRIMARY).map(|f| &f.value);
    let text = |t| match value(t) {
        Some(Value::Ascii(v)) => v.first().map_or(String::new(), |s| String::from_utf8_lossy(s).trim().into()),
        _ => String::new(),
    };
    let ratio = |t, i: usize| match value(t) {
        Some(Value::Rational(v)) => v.get(i).map(|r| r.to_f64()).filter(|v| v.is_finite()),
        _ => None,
    };
    let number = |t| value(t).and_then(|v| v.get_uint(0)).unwrap_or(0);
    let angle = |t, side, minus| {
        let a = ratio(t, 0)? + ratio(t, 1)? / 60.0 + ratio(t, 2)? / 3600.0;
        Some(if text(side) == minus { -a } else { a })
    };
    let (make, model) = (text(Tag::Make), text(Tag::Model));
    Details {
        camera: if model.starts_with(&make) { model } else { format!("{make} {model}").trim().into() },
        exposure: ratio(Tag::ExposureTime, 0).unwrap_or(0.0),
        aperture: ratio(Tag::FNumber, 0).unwrap_or(0.0),
        iso: number(Tag::PhotographicSensitivity),
        focal_length: number(Tag::FocalLengthIn35mmFilm),
        place: angle(Tag::GPSLatitude, Tag::GPSLatitudeRef, "S").zip(angle(Tag::GPSLongitude, Tag::GPSLongitudeRef, "W")),
    }
}

// ---------- inotify ----------
struct Watch(File);

impl Watch {
    fn new() -> io::Result<Watch> {
        // SAFETY: no memory is passed
        match unsafe { libc::inotify_init1(libc::IN_CLOEXEC) } {
            -1 => Err(io::Error::last_os_error()),
            // SAFETY: new, open, and nobody else has it
            fd => Ok(Watch(unsafe { File::from_raw_fd(fd) })),
        }
    }

    /// Adding a folder again changes nothing.
    fn add(&self, dir: &Path, events: u32) {
        if let Ok(dir) = CString::new(dir.as_os_str().as_bytes()) {
            // SAFETY: `dir` ends with a zero and is only read during the call
            unsafe { libc::inotify_add_watch(self.0.as_raw_fd(), dir.as_ptr(), events | libc::IN_ONLYDIR | libc::IN_MASK_ADD) };
        }
    }

    /// Waits for a change, then for 100 ms of quiet, but not longer than a second: copying a
    /// thousand photos must not mean a thousand scans.
    // ponytail: the events themselves are ignored and everything is compared again; take the
    // names from them if a scan ever gets slow
    fn wait(&self) -> io::Result<()> {
        let mut events = [0; 16384];
        let mut read = || match (&self.0).read(&mut events) {
            Err(e) if e.kind() != io::ErrorKind::Interrupted => Err(e),
            _ => Ok(()),
        };
        let mut poll = libc::pollfd { fd: self.0.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        read()?;
        let start = Instant::now();
        // SAFETY: one pollfd, as the count says
        while start.elapsed() < Duration::from_secs(1) && unsafe { libc::poll(&mut poll, 1, 100) } > 0 {
            read()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn dates() {
        assert_eq!(exif_date(b"1970:01:01 00:00:00"), Some(0));
        assert_eq!(exif_date(b"2026:12:12 16:05:09"), Some(1_797_091_509));
        assert_eq!(exif_date(b"2024:02:29 00:00:00"), Some(1_709_164_800));
        assert_eq!(exif_date(b"0000:00:00 00:00:00"), None);
        assert_eq!(exif_date(b"    :  :     :  :  "), None);
    }

    /// A JPEG head without a picture: turned, taken on 2026-11-`day`.
    fn jpeg(day: u8) -> Vec<u8> {
        let mut tiff = b"MM\0*\0\0\0\x08\0\x02\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\x01\x32\0\x02\0\0\0\x14\0\0\0\x26\0\0\0\0".to_vec();
        tiff.extend(format!("2026:11:{day:02} 10:20:30\0").bytes());
        let mut b = vec![0xff, 0xd8, 0xff, 0xe1, 0, tiff.len() as u8 + 8];
        b.extend(b"Exif\0\0");
        b.extend(tiff);
        b.extend([0xff, 0xff, 0xc0, 0, 11, 8, 0, 30, 0, 40, 1, 1, 0x11, 0]);
        b
    }

    #[test]
    fn reads_details() {
        // IFD0: make, model, pointers to the EXIF and the GPS part; then their numbers
        let mut t = b"MM\0*\0\0\0\x08".to_vec();
        let mut ifd = |entries: &[(u16, u16, u32, u32)]| {
            t.extend((entries.len() as u16).to_be_bytes());
            for &(tag, kind, count, value) in entries {
                t.extend(tag.to_be_bytes());
                t.extend(kind.to_be_bytes());
                t.extend(count.to_be_bytes());
                t.extend(value.to_be_bytes());
            }
            t.extend([0; 4]);
        };
        ifd(&[(0x10f, 2, 3, 0x41620000), (0x110, 2, 4, 0x41622000), (0x8769, 4, 1, 62), (0x8825, 4, 1, 116)]);
        ifd(&[(0x829a, 5, 1, 170), (0x829d, 5, 1, 178), (0x8827, 3, 1, 100 << 16), (0xa405, 3, 1, 24 << 16)]);
        ifd(&[(1, 2, 2, 0x53000000), (2, 5, 3, 186), (3, 2, 2, 0x45000000), (4, 5, 3, 186)]);
        for n in [1u32, 250, 18, 10, 42, 1, 30, 1, 36, 1] {
            t.extend(n.to_be_bytes());
        }
        let mut b = vec![0xff, 0xd8, 0xff, 0xe1, 0, t.len() as u8 + 8];
        b.extend(b"Exif\0\0");
        b.extend(t);
        b.extend([0xff, 0xc0, 0, 11, 8, 0, 30, 0, 40, 1, 1, 0x11, 0]);
        let file = crate::test_dir("details").join("a.jpg");
        fs::write(&file, b).unwrap();
        let place = 42.0 + 30.0 / 60.0 + 36.0 / 3600.0;
        let expected =
            Details { camera: "Ab".into(), exposure: 0.004, aperture: 1.8, iso: 100, focal_length: 24, place: Some((-place, place)) };
        assert_eq!(details(&file), expected);
    }

    #[test]
    fn scans_caches_and_follows() {
        let dir = crate::test_dir("index");
        let (photos, cache) = (dir.join("photos"), dir.join("cache"));
        for d in ["photos/a/b", "photos/.hidden", "photos/no"] {
            fs::create_dir_all(dir.join(d)).unwrap();
        }
        for (name, day) in [("one.jpg", 1), ("a/b/three.JPG", 3), (".hidden/x.jpg", 4), ("no/y.jpg", 5), ("z.txt", 6)] {
            fs::write(photos.join(name), jpeg(day)).unwrap();
        }
        fs::write(photos.join("no/.nomedia"), "").unwrap();
        fs::write(photos.join("broken.jpg"), "not a photo").unwrap();
        for left in [photos.join("two.jpg"), dir.join("later/four.jpg"), cache.clone()] {
            let _ = fs::remove_file(left);
        }
        let _ = fs::remove_dir(dir.join("later"));

        let roots = vec![photos.clone(), dir.join("later")];
        let mut i = Index::open(roots.clone(), cache.clone());
        assert!(i.items().is_empty() && i.scan() && !i.scan());
        let names = |l: &[Arc<Item>]| l.iter().map(|i| i.path.file_name().unwrap().to_str().unwrap().to_owned()).collect::<Vec<_>>();
        assert_eq!(names(i.items()), ["broken.jpg", "three.JPG", "one.jpg"]);
        assert_eq!(i.items()[1].meta, Meta { taken: 1_793_701_230, width: 30, height: 40, orientation: 6, millis: 0 });

        // the second start: the same list, and the scan finds nothing to read
        let mut again = Index::open(roots, cache.clone());
        assert_eq!(again.items(), i.items());
        assert!(!again.scan());

        let (tell, told) = mpsc::channel();
        again.follow(move |l| tell.send(l).unwrap()).unwrap();
        let next = || names(&told.recv_timeout(Duration::from_secs(5)).unwrap());
        // the first list comes although nothing is new, and the folders are watched from then on
        assert_eq!(next(), ["broken.jpg", "three.JPG", "one.jpg"]);
        fs::write(photos.join("two.jpg"), jpeg(2)).unwrap();
        assert_eq!(next(), ["broken.jpg", "three.JPG", "two.jpg", "one.jpg"]);
        fs::remove_file(photos.join("two.jpg")).unwrap();
        assert_eq!(next(), ["broken.jpg", "three.JPG", "one.jpg"]);
        // a folder that was not there at the start
        fs::create_dir(dir.join("later")).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        fs::write(dir.join("later/four.jpg"), jpeg(4)).unwrap();
        assert_eq!(next(), ["broken.jpg", "four.jpg", "three.JPG", "one.jpg"]);

        // a cut off cache is not used
        let bytes = fs::read(&cache).unwrap();
        assert!(read_cache(&bytes).is_some() && read_cache(&bytes[..bytes.len() - 3]).is_none());
    }
}
