//! Pictures on several threads, the wanted ones first. Thumbnails are kept on disk.
use crate::{
    decode::{self, Rect},
    edits::{self, Edit},
    index::Item,
    write_atomic,
};
use image::RgbaImage;
use std::{
    collections::{HashSet, VecDeque},
    fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
};

/// Short side of a thumbnail: one of three columns on the 1032 pixel wide screen.
pub const THUMB: u32 = 344;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Size {
    Thumb,
    /// the whole picture for the screen
    Screen,
    /// the same without its edit, for the editor
    Plain,
    /// a part, at this many eighths of the full size: of the edited picture, if the photo is edited
    Part(Rect, u32),
}

pub type Job = (Arc<Item>, Size);

struct Shared {
    work: Mutex<Work>,
    wake: Condvar,
    cache: PathBuf,
    screen: (u32, u32),
    edits: edits::Shared,
    done: Box<dyn Fn(Job, io::Result<RgbaImage>) + Send + Sync>,
}

#[derive(Default)]
struct Work {
    wanted: VecDeque<Job>,
    running: Vec<Job>,
    closed: bool,
}

pub struct Loader(Arc<Shared>);

impl Loader {
    /// `done` gets each picture on the thread that made it. `cache` is a folder of our own, kept
    /// below about `limit` bytes. Pictures are drawn with the photo's edit in `edits`.
    pub fn new(
        cache: PathBuf,
        limit: u64,
        screen: (u32, u32),
        threads: usize,
        edits: edits::Shared,
        done: impl Fn(Job, io::Result<RgbaImage>) + Send + Sync + 'static,
    ) -> Loader {
        keep_memory();
        let shared = Arc::new(Shared { work: Mutex::default(), wake: Condvar::new(), cache, screen, edits, done: Box::new(done) });
        for _ in 0..threads {
            let s = shared.clone();
            std::thread::spawn(move || s.run());
        }
        let s = shared.clone();
        std::thread::spawn(move || trim(&s.cache, limit));
        Loader(shared)
    }

    /// Everything that is needed now, the most urgent first. It replaces the last list: what is
    /// not in it any more and has not begun is dropped. Leave out what you already have; what is
    /// being made right now is not begun twice.
    pub fn want(&self, jobs: impl IntoIterator<Item = Job>) {
        let mut w = self.0.lock();
        w.wanted = jobs.into_iter().filter(|j| !w.running.contains(j)).collect();
        self.0.wake.notify_all();
    }

    /// The photo was deleted or moved, or its edit changes: its thumbnail goes too. Call it before the edit changes.
    pub fn forget(&self, item: &Item) {
        let _ = fs::remove_file(self.0.cache.join(cache_name(item, self.0.edit(item).as_ref())));
    }

    /// Removes the thumbnails of everything but these photos, on a thread of its own: of photos that were deleted
    /// while no program of ours ran, or before thumbnails were named as they are now.
    pub fn keep_only(&self, items: &[Arc<Item>]) {
        let (dir, keep) = (self.0.cache.clone(), items.iter().map(|i| cache_name(i, self.0.edit(i).as_ref())).collect());
        std::thread::spawn(move || sweep(&dir, &keep));
    }
}

/// Keeps up to 64 MB of freed memory for the next picture. Without this the system takes it back
/// and hands it out again cleared, page by page: 9 of 79 ms for a portrait photo. `malloc_trim`
/// gives it back, for an app that goes to the background.
pub fn keep_memory() {
    // SAFETY: both only set numbers inside the allocator
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 32 << 20);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 64 << 20);
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        let mut w = self.0.lock();
        w.closed = true;
        w.wanted.clear();
        self.0.wake.notify_all();
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Work> {
        // nothing in here can be left half done
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self) {
        let mut w = self.lock();
        while !w.closed {
            let Some(job) = w.wanted.pop_front() else {
                w = self.wake.wait(w).unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            w.running.push(job.clone());
            drop(w);
            // a decoder that panics on a strange file must not take the thread with it
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.make(&job)));
            let mut now = self.lock();
            now.running.retain(|j| *j != job);
            drop(now);
            (self.done)(job, made.unwrap_or_else(|_| Err(io::Error::other("the decoder failed"))));
            w = self.lock();
        }
    }

    fn edit(&self, item: &Item) -> Option<Edit> {
        edits::lock(&self.edits).get(item).cloned()
    }

    fn make(&self, (item, size): &Job) -> io::Result<RgbaImage> {
        let edit = if item.video || *size == Size::Plain { None } else { self.edit(item) };
        // a crop is shown larger than the whole picture: so many more pixels are decoded for it
        let more = edit.as_ref().map_or(1.0, |e| 1.0 / (e.crop[2] - e.crop[0]).min(e.crop[3] - e.crop[1]).max(0.25));
        match (*size, edit) {
            (Size::Screen | Size::Plain, edit) => {
                // a wide picture is seen larger when the phone is turned
                let (w, h) = self.screen;
                let turned = item.meta.width > item.meta.height;
                let (w, h) = if turned { (h, w) } else { (w, h) };
                let image = decode::fit(item, ((w as f32 * more) as u32, (h as f32 * more) as u32))?;
                Ok(match edit {
                    Some(e) => e.draw_whole(&image),
                    None => image,
                })
            }
            (Size::Part(rect, eighths), None) => decode::part(item, rect, eighths),
            (Size::Part(rect, eighths), Some(e)) => part(item, &e, rect, eighths),
            (Size::Thumb, edit) => {
                let file = self.cache.join(cache_name(item, edit.as_ref()));
                if let Ok(image) = fs::read(&file).and_then(|b| decode::jpeg(&b, 1, (u32::MAX, u32::MAX), None)) {
                    return Ok(image);
                }
                let image = decode::thumb(item, (THUMB as f32 * more) as u32)?;
                let image = match edit {
                    Some(e) => small(&e.draw_whole(&image)),
                    None => image,
                };
                // a full disk only means that it is made again next time
                let _ = decode::to_jpeg(&image, 85).and_then(|b| write_atomic(&file, &b, false));
                Ok(image)
            }
        }
    }
}

/// A part of an edited photo: `rect` is in the pixels of the edited picture at full size.
fn part(item: &Item, e: &Edit, rect: Rect, eighths: u32) -> io::Result<RgbaImage> {
    let (w, h) = (item.meta.width, item.meta.height);
    let (ew, eh) = e.size(w, h);
    let out =
        [rect.x as f32 / ew as f32, rect.y as f32 / eh as f32, (rect.x + rect.w) as f32 / ew as f32, (rect.y + rect.h) as f32 / eh as f32];
    let aspect = w as f32 / h as f32;
    let from = e.needs(aspect, out.map(|v| v.clamp(0.0, 1.0)));
    let px = |a: f32, b: f32, n: u32| ((a * n as f32).floor() as u32, ((b * n as f32).ceil() as u32).clamp(1, n));
    let ((x0, x1), (y0, y1)) = (px(from[0], from[2], w), px(from[1], from[3], h));
    let src = decode::part(item, Rect { x: x0, y: y0, w: x1.saturating_sub(x0).max(1), h: y1.saturating_sub(y0).max(1) }, eighths)?;
    // what was decoded, exactly, in parts of the original
    let k = eighths as f32 / 8.0;
    let got = [
        x0 as f32 / w as f32,
        y0 as f32 / h as f32,
        x0 as f32 / w as f32 + src.width() as f32 / k / w as f32,
        y0 as f32 / h as f32 + src.height() as f32 / k / h as f32,
    ];
    let size = |n: u32| ((n as f32 * k).ceil() as u32).max(1);
    Ok(e.draw(&src, got, aspect, out, (size(rect.w), size(rect.h))))
}

/// An edited thumbnail, made small again: its short side `THUMB`.
fn small(image: &RgbaImage) -> RgbaImage {
    let (w, h) = image.dimensions();
    let k = THUMB as f32 / w.min(h) as f32;
    if k >= 1.0 {
        return image.clone();
    }
    image::imageops::thumbnail(image, ((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1))
}

/// A changed photo gets another name, so an old thumbnail is never shown for it, and so does a changed edit. The name is
/// the same with every version of the compiler: FNV-1a over the path, the size, the time of change and the edit.
fn cache_name(item: &Item, edit: Option<&Edit>) -> String {
    let text = edit.map(Edit::text).unwrap_or_default();
    let bytes = item.path.as_os_str().as_bytes().iter().copied().chain(item.size.to_le_bytes()).chain(item.mtime.to_le_bytes());
    let bytes = bytes.chain(text.into_bytes());
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}.jpg")
}

/// The thumbnails in the folder: only files that we made, with their time and size.
fn thumbnails(dir: &Path) -> impl Iterator<Item = (std::time::SystemTime, u64, PathBuf)> {
    let ours = |name: &str| name.len() == 20 && name.ends_with(".jpg") && name.as_bytes()[..16].iter().all(u8::is_ascii_hexdigit);
    let files = fs::read_dir(dir).into_iter().flatten().flatten().filter(move |e| ours(&e.file_name().to_string_lossy()));
    files.filter_map(|e| e.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len(), e.path()))))
}

/// Removes the thumbnails whose names are not in `keep`.
fn sweep(dir: &Path, keep: &HashSet<String>) {
    for (_, _, path) in thumbnails(dir) {
        if !path.file_name().is_some_and(|n| keep.contains(&*n.to_string_lossy())) {
            let _ = fs::remove_file(path);
        }
    }
}

/// Removes the oldest thumbnails until nine tenths of the limit are left.
// ponytail: runs once per start, so the folder can be larger until the next one; and oldest means
// made first, not used last
fn trim(dir: &Path, limit: u64) {
    let mut files: Vec<_> = thumbnails(dir).collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    if total <= limit {
        return;
    }
    files.sort();
    for (_, len, path) in files {
        if total <= limit / 10 * 9 {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn order_cancel_and_cache() {
        let dir = crate::test_dir("load");
        let cache = dir.join("cache");
        let items: Vec<_> = (0..4u32)
            .map(|i| {
                let path = dir.join(format!("{i}.jpg"));
                let image = RgbaImage::from_pixel(1000 + i, 700, image::Rgba([200, 50 * i as u8, 0, 255]));
                fs::write(&path, decode::to_jpeg(&image, 90).unwrap()).unwrap();
                let (size, mtime) = crate::index::stat(&path).unwrap();
                let meta = crate::index::Meta { width: 1000 + i, height: 700, orientation: 1, ..Default::default() };
                Arc::new(Item { path, size, mtime, meta, ..Default::default() })
            })
            .collect();
        let (tell, told) = mpsc::channel();
        let (go, gate) = mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let edits = edits::Shared::default();
        let loader = Loader::new(cache.clone(), u64::MAX, (1032, 2272), 1, edits.clone(), move |(item, _), image| {
            tell.send((item.meta.width - 1000, image.unwrap().dimensions())).unwrap();
            gate.lock().unwrap().recv().unwrap();
        });
        let next = || told.recv_timeout(Duration::from_secs(5)).unwrap();
        loader.want([(items[2].clone(), Size::Thumb)]);
        assert_eq!(next(), (2, (492, 344)));
        // the only thread is held up now: 0 never begins, as the second list does not have it
        loader.want([(items[0].clone(), Size::Thumb), (items[1].clone(), Size::Thumb)]);
        loader.want([(items[3].clone(), Size::Thumb), (items[1].clone(), Size::Screen)]);
        (0..4).for_each(|_| go.send(()).unwrap());
        assert_eq!([next().0, next().0], [3, 1]);
        assert!(told.recv_timeout(Duration::from_millis(200)).is_err());

        let made = |i: usize| cache.join(cache_name(&items[i], None)).exists();
        assert!(made(2) && made(3) && !made(0));
        let (bystander, old) = (cache.join("not ours.jpg"), cache.join("0123456789abcdef.jpg"));
        [&bystander, &old].iter().for_each(|f| fs::write(f, "x").unwrap());
        // a deleted photo's thumbnail goes with it, and at the next start those of photos that are not there any more
        loader.forget(&items[3]);
        assert!(!made(3) && made(2));
        sweep(&cache, &HashSet::from([cache_name(&items[2], None)]));
        assert!(made(2) && !old.exists() && bystander.exists());
        trim(&cache, 1);
        assert!(!made(2) && bystander.exists());
        // the name must stay the same for good, or the thumbnails made so far are lost
        let fixed = Item { path: "/home/a.jpg".into(), size: 3, mtime: 5, ..Default::default() };
        assert_eq!(cache_name(&fixed, None), "55282996dd69d0ae.jpg");
        assert_ne!(cache_name(&fixed, Some(&Edit { angle: 1.0, ..Default::default() })), "55282996dd69d0ae.jpg");
        drop(edits);
    }
}
