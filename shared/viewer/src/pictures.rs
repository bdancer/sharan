//! Decoded pictures on the graphics chip: what the frame needs is loaded, what no frame needs goes when room is short.
use library::edits;
use library::index::Item;
use library::load::{Job, Loader};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use ui::sys::{ms, now};
use ui::{Tex, Upload};

/// Bytes on the graphics chip. All the thumbnails of a full screen with five columns are 35 MB.
const ROOM: usize = 100 << 20;
/// Bytes copied to the graphics chip with one frame: 1 ms.
const STEP: usize = 5 << 19;
const FADE_MS: f64 = 120.0;
const START: u64 = 20;

struct Slot {
    tex: Option<Tex>,
    /// The frame that used it last.
    used: u64,
    since: i64,
}
pub enum Look<'a> {
    /// And how strongly to draw it: it fades in.
    Ready(&'a Tex, f32),
    Waiting,
    /// The file cannot be shown.
    Failed,
}

pub struct Pictures {
    loader: Loader,
    came: Receiver<(Job, io::Result<image::RgbaImage>)>,
    have: HashMap<Job, Slot>,
    uploads: VecDeque<(Job, Upload)>,
    /// What this frame misses, the most urgent first, and what the loader was told last.
    missing: Vec<Job>,
    asked: Vec<Job>,
    frame: u64,
}
impl Pictures {
    /// `cache` is a folder of our own for thumbnails, `screen` the size in pixels. Pictures are drawn with the edits.
    pub fn new(cache: PathBuf, screen: (u32, u32), edits: edits::Shared) -> Pictures {
        let (tell, came) = channel();
        let loader = Loader::new(cache, 512 << 20, screen, 6, edits, move |job, picture| {
            let _ = tell.send((job, picture)); // nobody listens any more when the app closes
            ui::wake();
        });
        Pictures { loader, came, have: HashMap::new(), uploads: VecDeque::new(), missing: vec![], asked: vec![], frame: 0 }
    }
    /// Before the frame is drawn.
    pub fn begin(&mut self) {
        self.frame += 1;
        self.missing.clear();
        while let Ok((job, picture)) = self.came.try_recv() {
            match picture {
                Ok(p) => {
                    let (w, h) = (p.width() as i32, p.height() as i32);
                    self.uploads.push_back((job, Upload::new(w, h, p.into_raw())));
                }
                // the camera has not written it yet: `replace` in the viewer asks for it again
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(_) => {
                    self.have.insert(job, Slot { tex: None, used: self.frame, since: 0 });
                }
            }
        }
        // at the start nothing moves yet that a long frame could hold up
        let mut budget = if self.frame <= START { usize::MAX } else { STEP };
        while let Some((_, up)) = self.uploads.front_mut().filter(|_| budget > 0) {
            if up.step(&mut budget) {
                if let Some((job, up)) = self.uploads.pop_front() {
                    self.have.insert(job, Slot { tex: Some(up.done()), used: self.frame, since: now() });
                }
            }
        }
    }
    /// This frame, or one soon, needs it. The order of the calls is the order of loading. True: it is there.
    pub fn want(&mut self, job: Job) -> bool {
        if let Some(s) = self.have.get_mut(&job) {
            s.used = self.frame;
            return true;
        }
        if !self.uploads.iter().any(|u| u.0 == job) {
            self.missing.push(job);
        }
        false
    }
    pub fn look(&self, job: &Job) -> Look<'_> {
        match self.have.get(job) {
            None => Look::Waiting,
            Some(Slot { tex: None, .. }) => Look::Failed,
            Some(Slot { tex: Some(t), since, .. }) => Look::Ready(t, (ms(now() - since) / FADE_MS).min(1.0) as f32),
        }
    }
    /// The photo was deleted or moved: none of its pictures is kept, here or in the folder of thumbnails.
    pub fn forget(&mut self, item: &Item) {
        self.have.retain(|job, _| *job.0 != *item);
        self.loader.forget(item);
    }
    /// The pictures of these photos are made again: another app changed their edits.
    pub fn redo(&mut self, again: impl Fn(&Item) -> bool) {
        self.have.retain(|job, _| !again(&job.0));
    }
    /// Removes the thumbnails of everything but these photos from the folder.
    pub fn keep_only(&self, items: &[Arc<Item>]) {
        self.loader.keep_only(items);
    }
    /// A picture from elsewhere, until the file itself can be read.
    pub fn put(&mut self, job: Job, tex: Tex) {
        self.have.insert(job, Slot { tex: Some(tex), used: self.frame, since: 0 });
    }
    /// After the last `want` of the frame. True: the next frame has something to do.
    pub fn end(&mut self) -> bool {
        self.ask();
        let size = |s: &Slot| s.tex.as_ref().map_or(0, |t| (t.w * t.h * 4) as usize);
        let mut sum: usize = self.have.values().map(size).sum();
        if sum > ROOM {
            let mut old: Vec<(u64, Job)> = self.have.iter().filter(|s| s.1.used < self.frame).map(|s| (s.1.used, s.0.clone())).collect();
            old.sort_by_key(|o| o.0);
            for (_, job) in old {
                if sum <= ROOM {
                    break;
                }
                sum -= self.have.remove(&job).as_ref().map_or(0, size);
            }
        }
        !self.uploads.is_empty() || self.have.values().any(|s| s.used == self.frame && ms(now() - s.since) < FADE_MS)
    }
    /// Tells the loader what is missing. Only the app's start calls it before the first frame.
    pub fn ask(&mut self) {
        if self.missing != self.asked {
            self.loader.want(self.missing.iter().cloned());
            self.asked.clone_from(&self.missing);
        }
    }
}
