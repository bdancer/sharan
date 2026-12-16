//! Measures the library on the phone. It works only in the folders it is given.
//!
//!   library-bench make DIR COUNT         small photos for `start`, 100 in a folder
//!   library-bench start DIR WORK         first start without a cache, then the next one
//!   library-bench thumbs DIR WORK [N]    24 thumbnails on N threads, made and then from the cache
//!   library-bench screen FILE            one photo for the screen
//!   library-bench each DIR WORK          every file: what was found, its thumbnail (saved as WORK/NAME.jpg)
//!   library-bench part FILE              a screenful of it at full size, from top to bottom
//!
//! WORK is a folder for caches. Files are dropped from memory first where it says "from disk".
//! With `--features profile --profile profiling` start, thumbs and screen also write flame graphs, NAME.svg.
use image::RgbaImage;
use library::{
    decode::{self, Rect},
    index::{Index, Item},
    load::{Loader, Size},
};
use std::{
    env, fs, io,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};

const SCREEN: (u32, u32) = (1032, 2272);
pub type Res = Result<(), Box<dyn std::error::Error>>;

pub fn main() -> Res {
    library::load::keep_memory();
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(|a| &**a).collect::<Vec<_>>()[..] {
        ["make", dir, count] => make(Path::new(dir), count.parse()?),
        ["start", dir, work] => start(Path::new(dir), Path::new(work)),
        ["thumbs", dir, work] => thumbs(Path::new(dir), Path::new(work), 6),
        ["thumbs", dir, work, threads] => thumbs(Path::new(dir), Path::new(work), threads.parse()?),
        ["screen", file] => screen(Path::new(file)),
        ["each", dir, work] => each(Path::new(dir), Path::new(work)),
        ["part", file] => part(Path::new(file)),
        _ => Err("see the top of bench.rs for what it can do".into()),
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// The middle and the longest of several runs.
fn show(what: &str, mut runs: Vec<Duration>) {
    runs.sort();
    let max = runs.last().copied().unwrap_or_default();
    println!("{what:<44} {:7.1} ms   longest {:7.1}   {} runs", ms(runs[runs.len() / 2]), ms(max), runs.len());
}

fn repeat<T>(what: &str, times: usize, mut run: impl FnMut() -> Result<T, Box<dyn std::error::Error>>) -> Res {
    let mut all = Vec::new();
    for _ in 0..times {
        let t = Instant::now();
        run()?;
        all.push(t.elapsed());
    }
    show(what, all);
    Ok(())
}

fn memory() -> io::Result<()> {
    let status = fs::read_to_string("/proc/self/status")?;
    for line in status.lines().filter(|l| l.starts_with("VmHWM") || l.starts_with("VmRSS")) {
        println!("{line}");
    }
    Ok(())
}

#[cfg(feature = "profile")]
use ui::profile::{finish, start as profile};
#[cfg(not(feature = "profile"))]
fn profile() -> Res {
    Ok(())
}
#[cfg(not(feature = "profile"))]
fn finish(_: &Path) -> Res {
    Ok(())
}

/// Takes a file's content out of memory, so that the next read comes from the disk.
fn forget(path: &Path) -> io::Result<()> {
    let f = fs::File::open(path)?;
    // SAFETY: an advice about an open file; no memory is passed
    unsafe { libc::posix_fadvise(f.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    Ok(())
}

fn make(dir: &Path, count: u32) -> Res {
    let image = RgbaImage::from_fn(320, 240, |x, y| image::Rgba([x as u8, y as u8, (x * y / 64) as u8, 255]));
    let jpeg = decode::to_jpeg(&image, 85)?;
    for i in 0..count {
        let folder = dir.join(format!("{:03}", i / 100));
        fs::create_dir_all(&folder)?;
        let date = format!("{}:{:02}:{:02} 12:{:02}:{:02}\0", 2020 + i % 6, i / 6 % 12 + 1, i / 72 % 28 + 1, i % 60, i / 60 % 60);
        let mut exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x32\0\x02\0\0\0\x14\0\0\0\x1a\0\0\0\0".to_vec();
        exif.extend(date.bytes());
        let mut file = vec![0xff, 0xd8, 0xff, 0xe1, 0, exif.len() as u8 + 2];
        file.extend(exif);
        file.extend(&jpeg[2..]);
        fs::write(folder.join(format!("{i:05}.jpg")), file)?;
    }
    Ok(())
}

fn start(dir: &Path, work: &Path) -> Res {
    fs::create_dir_all(work)?;
    let cache = work.join("index");
    let open = || Index::open(vec![dir.into()], cache.clone());
    let mut first = Index::open(vec![dir.into()], work.join("not there"));
    for i in first.items() {
        forget(&i.path)?;
    }
    if cache.exists() {
        fs::remove_file(&cache)?;
    }
    profile()?;
    let t = Instant::now();
    first = open();
    first.scan();
    println!(
        "{} files, {} with a date and a size",
        first.items().len(),
        first.items().iter().filter(|i| i.meta.taken != 0 && i.meta.width > 0).count()
    );
    show("first start: scan and read every file", vec![t.elapsed()]);
    finish(&work.join("first-start.svg"))?;
    for i in first.items() {
        forget(&i.path)?;
    }
    fs::remove_file(&cache)?;
    let t = Instant::now();
    open().scan();
    show("the same, files from disk", vec![t.elapsed()]);

    profile()?;
    repeat("next start: the list from the cache", 50, || Ok(open()))?;
    let mut index = open();
    repeat("next start: compare with the folders", 50, || if index.scan() { Err("changed".into()) } else { Ok(()) })?;
    finish(&work.join("start.svg"))?;
    memory()?;
    Ok(())
}

/// All photos directly in the folder, as the index finds them.
fn items(dir: &Path) -> Result<Vec<Arc<Item>>, Box<dyn std::error::Error>> {
    let cache = env::temp_dir().join(format!("library-bench-{}", std::process::id()));
    let mut index = Index::open(vec![dir.into()], cache.clone());
    index.scan();
    fs::remove_file(cache)?;
    Ok(index.items().to_vec())
}

fn thumbs(dir: &Path, work: &Path, threads: usize) -> Res {
    let photos: Vec<_> = items(dir)?
        .into_iter()
        .filter(|i| i.path.file_name().is_some_and(|n| n.as_encoded_bytes().starts_with(b"photo")))
        .take(24)
        .collect();
    let first = photos.first().ok_or("no photo*.jpg in there")?.meta;
    println!("{} photos, {} x {}, {threads} threads", photos.len(), first.width, first.height);
    let cache: PathBuf = work.join("thumbs");
    fs::create_dir_all(&cache)?;
    let clear = || -> io::Result<()> {
        for path in fs::read_dir(&cache)?.flatten().map(|e| e.path()) {
            // only the thumbnails: sixteen digits and .jpg
            if path.file_name().is_some_and(|n| n.len() == 20) && path.extension().is_some_and(|e| e == "jpg") {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    };
    let run = || -> Res {
        let (tell, told) = mpsc::channel();
        let loader = Loader::new(cache.clone(), u64::MAX, SCREEN, threads, Default::default(), move |_, image| drop(tell.send(image)));
        loader.want(photos.iter().map(|p| (p.clone(), Size::Thumb)));
        for _ in &photos {
            told.recv()??;
        }
        Ok(())
    };
    let mut all = [Vec::new(), Vec::new()];
    profile()?;
    for (from_disk, times) in all.iter_mut().enumerate() {
        for _ in 0..10 {
            clear()?;
            if from_disk == 1 {
                photos.iter().try_for_each(|p| forget(&p.path))?;
            }
            let t = Instant::now();
            run()?;
            times.push(t.elapsed());
        }
    }
    let [memory_runs, disk_runs] = all;
    show("24 thumbnails made, files in memory", memory_runs);
    show("24 thumbnails made, files from disk", disk_runs);
    finish(&work.join("thumbs.svg"))?;
    profile()?;
    repeat("24 thumbnails from the cache", 50, run)?;
    finish(&work.join("thumbs-cached.svg"))?;
    memory()?;
    Ok(())
}

fn each(dir: &Path, work: &Path) -> Res {
    fs::create_dir_all(work)?;
    for item in items(dir)? {
        let name = item.path.file_name().unwrap_or_default().to_string_lossy();
        let t = Instant::now();
        let made = decode::thumb(&item, library::load::THUMB);
        let took = ms(t.elapsed());
        let m = item.meta;
        let shown = match &made {
            Ok(image) => format!("{:?}", image.dimensions()),
            Err(e) => e.to_string(),
        };
        println!(
            "{name:18} {:>5} x {:<5} turned {} {:6} ms long, taken {:10}: {took:6.1} ms, {shown}",
            m.width, m.height, m.orientation, m.millis, m.taken
        );
        println!("   {:?}", library::index::details(&item.path));
        if let Ok(image) = made {
            fs::write(work.join(format!("{name}.jpg")), decode::to_jpeg(&image, 90)?)?;
        }
    }
    Ok(())
}

fn one(file: &Path) -> Result<Arc<Item>, Box<dyn std::error::Error>> {
    let dir = file.parent().ok_or("give a full path")?;
    Ok(items(dir)?.into_iter().find(|i| i.path == file).ok_or("no such photo")?)
}

fn screen(file: &Path) -> Res {
    let item = one(file)?;
    let image = decode::fit(&item, SCREEN)?;
    println!("{} x {}, {:.1} MB, shown at {:?}", item.meta.width, item.meta.height, item.size as f64 / 1e6, image.dimensions());
    profile()?;
    repeat("one photo for the screen", 20, || Ok(decode::fit(&item, SCREEN)?))?;
    finish(Path::new("screen.svg"))?;
    for n in 1..=8 {
        let size = (item.meta.width * n / 8, item.meta.height * n / 8);
        repeat(&format!("at {n}/8"), 10, || Ok(decode::fit(&item, size)?))?;
    }
    let mut disk = Vec::new();
    for _ in 0..10 {
        forget(file)?;
        let t = Instant::now();
        decode::fit(&item, SCREEN)?;
        disk.push(t.elapsed());
    }
    show("the same, from disk", disk);
    memory()?;
    Ok(())
}

fn part(file: &Path) -> Res {
    let item = one(file)?;
    let (w, h) = (item.meta.width, item.meta.height);
    let all = Rect { x: 0, y: 0, w, h };
    repeat("the whole photo at full size", 5, || Ok(decode::part(&item, all, 8)?))?;
    let (pw, ph) = (SCREEN.0.min(w), SCREEN.1.min(h));
    for (what, y) in [("top", 0), ("middle", (h - ph) / 2), ("bottom", h - ph)] {
        let r = Rect { x: (w - pw) / 2, y, w: pw, h: ph };
        repeat(&format!("{pw} x {ph} at the {what}"), 10, || Ok(decode::part(&item, r, 8)?))?;
    }
    memory()?;
    Ok(())
}
