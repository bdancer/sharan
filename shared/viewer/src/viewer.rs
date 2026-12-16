//! One photo or video on the whole screen: grows out of its small picture and back, swipe, zoom, details, the film
//! strip, and the actions.
use crate::days;
use crate::editor::{After, Editor};
use crate::look::{self, medium, night, semi, BLACK};
use crate::pictures::Look;
use crate::shelf::Shelf;
use crate::video::Video;
use library::decode;
use library::index::{details, Item};
use library::load::{Job, Size};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ui::anim::{glide, Anim};
use ui::sys::{ms, now};
use ui::{cover, fade, icon, Align, Canvas, Gesture, Gestures, Phase, Rect, Tex, Touch, WHITE, WHOLE};

/// Between two photos while swiping.
const GAP: f32 = 16.0;
/// From one small picture of the film strip to the next.
const FILM: f32 = 33.0;
const PLAY: f32 = 76.0;
/// The film strip's top edge.
fn film_y(w: f32, h: f32) -> f32 {
    h - if look::wide(w) { 64.0 } else { 150.0 }
}
/// Photos the editor can open: not videos, and not HEIC, which the phone can't decode yet
fn editable(item: &Item) -> bool {
    let heic =
        item.path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("heic") || e.eq_ignore_ascii_case("heif"));
    !item.video && !heic
}
/// The actions: at the bottom, or at the top right of a wide screen, where they leave the photo free.
fn bar(w: f32, h: f32) -> Rect {
    if look::wide(w) {
        Rect::new(w - 376.0, look::top(w), 360.0, 66.0)
    } else {
        look::bar(w, h)
    }
}
/// How far above and below the time of a video a finger still means it: 120 pixels of the screen in all.
const TIME_REACH: f32 = 22.5;
/// A tap waits this long for a second one before it counts.
const TAP_NS: i64 = 280_000_000;

/// How much larger than fitted, and where the middle went.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Zoom {
    z: f32,
    x: f32,
    y: f32,
}
const FITTED: Zoom = Zoom { z: 1.0, x: 0.0, y: 0.0 };
impl Zoom {
    fn place(&self, base: Rect) -> Rect {
        let (cx, cy) = base.center();
        Rect::around(cx + self.x, cy + self.y, base.w * self.z, base.h * self.z)
    }
    /// `by` times larger, around the point `x`, `y`.
    fn by(&self, by: f32, most: f32, x: f32, y: f32, base: Rect) -> Zoom {
        let z = (self.z * by).clamp(1.0, most);
        let (cx, cy) = base.center();
        let keep = |p: f32, c: f32, o: f32| p - c - (p - c - o) / self.z * z;
        Zoom { z, x: keep(x, cx, self.x), y: keep(y, cy, self.y) }
    }
    /// No empty stripe beside a picture that is larger than the screen.
    fn within(&self, base: Rect, w: f32, h: f32) -> Zoom {
        let side = |size: f32, screen: f32| ((size * self.z - screen) / 2.0).max(0.0);
        let (sx, sy) = (side(base.w, w), side(base.h, h));
        Zoom { z: self.z, x: self.x.clamp(-sx, sx), y: self.y.clamp(-sy, sy) }
    }
    fn to(self, b: Zoom, k: f32) -> Zoom {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Zoom { z: m(self.z, b.z), x: m(self.x, b.x), y: m(self.y, b.y) }
    }
}
/// The largest place for a picture of this shape (width / height).
fn fitted(aspect: f32, w: f32, h: f32) -> Rect {
    let (pw, ph) = if aspect > w / h { (w, w / aspect) } else { (h * aspect, h) };
    Rect::around(w / 2.0, h / 2.0, pw, ph)
}
/// What of the picture (`size` pixels, shown at `r`, `scale` pixels per unit) is on the screen, and how many eighths of
/// the full size are enough for it.
fn sharp_part(r: Rect, size: (u32, u32), w: f32, h: f32, scale: f32) -> (decode::Rect, u32) {
    let (kx, ky) = (size.0 as f32 / r.w, size.1 as f32 / r.h);
    let side = |from: f32, to: f32, k: f32, all: u32| {
        // a little more than is seen, in steps: a tiny move needs nothing new
        let a = ((from.max(0.0) * k) as u32).min(all.saturating_sub(1)) / 32 * 32;
        let b = (((to.max(0.0) * k) as u32).div_ceil(32) * 32).clamp(a + 1, all.max(a + 1));
        (a, b - a)
    };
    let (x, pw) = side(-r.x, w - r.x, kx, size.0);
    let (y, ph) = side(-r.y, h - r.y, ky, size.1);
    (decode::Rect { x, y, w: pw, h: ph }, ((scale / kx * 8.0).ceil() as u32).clamp(1, 8))
}

#[derive(Clone, Copy, PartialEq)]
enum Grab {
    None,
    Pages,
    Pull,
    Info,
    Zoomed,
    Film,
    Seek,
}

/// The details of one file.
struct Info {
    path: PathBuf,
    title: String,
    rows: Vec<(&'static str, String)>,
}

pub struct Viewer {
    all: Vec<Arc<Item>>,
    /// Without the deleted ones.
    items: Vec<Arc<Item>>,
    at: usize,
    revision: u32,
    grow: Anim,
    /// Where the picture was when it began to go back, and how dark the rest was.
    leaving: Option<(Rect, f32)>,
    slide: Anim,
    zoom: Zoom,
    zoom_from: Zoom,
    zooming: Anim,
    speed: (f32, f32),
    pull: (Anim, Anim),
    controls: Anim,
    info: Anim,
    info_h: f32,
    rows: Option<Info>,
    /// Which small picture is in the middle.
    film: Anim,
    film_speed: f32,
    grab: Grab,
    gestures: Gestures,
    tap: Option<i64>,
    video: Option<Video>,
    /// Turned to fill the screen, without anything else on it.
    full: bool,
    /// While a finger moves along the time: where it is, 0 to 1.
    seek: Option<f32>,
    sharp: Option<(Job, decode::Rect)>,
    /// Edit was tapped.
    editor: Option<Editor>,
    /// Save as Copy in the details, where it was drawn last.
    copy_at: Rect,
    screen: (f32, f32),
    /// Pixels per unit.
    scale: f32,
    shown: Rect,
    last: i64,
}
impl Viewer {
    /// Opens at the photo with this path, or at the first one. It grows out of the `home` given to `draw`.
    pub fn open(items: Vec<Arc<Item>>, path: &Path) -> Viewer {
        let at = items.iter().position(|i| i.path == path).unwrap_or(0);
        let mut grow = Anim::at(0.0);
        grow.go(1.0, 240.0, now());
        Viewer {
            items: items.clone(),
            all: items,
            at,
            revision: 0,
            grow,
            leaving: None,
            slide: Anim::at(0.0),
            zoom: FITTED,
            zoom_from: FITTED,
            zooming: Anim::at(1.0),
            speed: (0.0, 0.0),
            pull: (Anim::at(0.0), Anim::at(0.0)),
            controls: Anim::at(1.0),
            info: Anim::at(0.0),
            info_h: 340.0,
            rows: None,
            film: Anim::at(at as f32),
            film_speed: 0.0,
            grab: Grab::None,
            gestures: Gestures::default(),
            tap: None,
            video: None,
            full: false,
            seek: None,
            sharp: None,
            editor: None,
            copy_at: Rect::new(0.0, 0.0, 0.0, 0.0),
            screen: (387.0, 852.0),
            scale: 1.0,
            shown: Rect::new(0.0, 0.0, 0.0, 0.0),
            last: now(),
        }
    }
    /// The list has changed, or a photo is completely written that was not yet when the viewer opened.
    pub fn set_items(&mut self, items: Vec<Arc<Item>>) {
        self.all = items;
        self.revision = 0;
    }
    pub fn current(&self) -> Option<&Arc<Item>> {
        self.items.get(self.at)
    }
    /// It has gone back to its place: drop it.
    pub fn closed(&self) -> bool {
        self.leaving.is_some() && !self.grow.moving(now())
    }
    /// Nothing behind it can be seen.
    pub fn covers(&self) -> bool {
        if self.editor.is_some() {
            return true;
        }
        self.leaving.is_none() && self.pull.1.to <= 0.0 && !self.pull.1.moving(now()) && !self.grow.moving(now())
    }
    /// The app went out of sight.
    pub fn pause(&mut self) {
        if let Some(v) = self.video.as_mut().filter(|v| v.playing) {
            v.play(false);
        }
    }
    /// Frames of the video so far, for measurements.
    pub fn video_frames(&self) -> u32 {
        self.video.as_ref().map_or(0, |v| v.frames)
    }
    pub fn leave(&mut self) {
        if self.leaving.is_none() {
            self.leaving = Some((self.shown, self.dark()));
            self.grow.go(0.0, 240.0, now());
            (self.video, self.full) = (None, false);
        }
    }
    fn dark(&self) -> f32 {
        1.0 - (self.pull.1.value(now()) / 300.0).clamp(0.0, 0.9)
    }

    fn sync(&mut self, shelf: &mut Shelf) {
        if self.revision == shelf.revision {
            return;
        }
        self.revision = shelf.revision;
        let was = self.current().map(|i| i.path.clone());
        self.items = shelf.visible(&self.all);
        let find = |p: &Option<PathBuf>| p.as_ref().and_then(|p| self.items.iter().position(|i| i.path == *p));
        // what Undo brought back may come into the list a moment later: it stays asked for until then
        if let Some(i) = find(&shelf.restored) {
            shelf.restored = None;
            self.go(i, -1.0);
        } else if let Some(i) = find(&was) {
            if i != self.at {
                (self.at, self.film) = (i, Anim::at(i as f32));
            }
        } else if self.items.is_empty() {
            self.leave();
        } else {
            let n = self.items.len() - 1;
            self.go(self.at.min(n), if self.at > n { -1.0 } else { 1.0 });
        }
    }
    /// To another picture, which comes from the right (1), the left (-1) or is there at once (0).
    fn go(&mut self, i: usize, from: f32) {
        let t = now();
        self.at = i;
        self.slide = Anim::at(self.slide.value(t) + from * (self.screen.0 + GAP));
        self.slide.go(0.0, 240.0, t);
        if self.grab != Grab::Film {
            self.film.go(i as f32, 220.0, t);
        }
        (self.zoom, self.zooming, self.sharp) = (FITTED, Anim::at(1.0), None);
        (self.video, self.full, self.seek) = (None, false, None);
    }
    fn zoom_now(&self) -> Zoom {
        self.zoom_from.to(self.zoom, self.zooming.value(now()))
    }
    fn zoom_to(&mut self, z: Zoom, time: f32) {
        self.zoom_from = self.zoom_now();
        self.zoom = z;
        self.zooming = Anim::at(0.0);
        self.zooming.go(1.0, time, now());
    }

    fn base(&self, item: &Arc<Item>, shelf: &Shelf) -> Rect {
        let known = shelf.size(item);
        let mut aspect = known.map_or(0.75, |(w, h)| w as f32 / h as f32);
        for size in [Size::Thumb, Size::Screen].iter().filter(|_| known.is_none()) {
            if let Look::Ready(t, _) = shelf.pics.look(&(item.clone(), *size)) {
                aspect = t.w as f32 / t.h as f32;
            }
        }
        fitted(aspect, self.screen.0, self.screen.1)
    }
    /// Until one pixel of the photo is two of the screen.
    fn most(&self, shelf: &Shelf, item: &Item, base: Rect) -> f32 {
        (2.0 * shelf.size(item).unwrap_or_default().0 as f32 / (base.w * self.scale)).clamp(4.0, 24.0)
    }

    /// `home` is the place and corner of the small picture that the current one belongs to, if it can be seen.
    /// True: something moves.
    pub fn draw(&mut self, c: &mut Canvas, shelf: &mut Shelf, home: Option<(Rect, f32)>) -> bool {
        let t = now();
        shelf.dark = true;
        if self.screen != (c.w, c.h) {
            // the phone was turned: the whole picture first
            (self.zoom, self.zooming, self.sharp, self.speed) = (FITTED, Anim::at(1.0), None, (0.0, 0.0));
        }
        (self.screen, self.scale) = ((c.w, c.h), c.scale);
        self.sync(shelf);
        shelf.editing = self.editor.is_some();
        if let Some(e) = &mut self.editor {
            shelf.dark = true;
            let (moving, after) = e.draw(c, shelf);
            if after == After::Closed {
                // the photo may have another shape now
                (self.editor, self.sharp, self.zoom, self.zooming) = (None, None, FITTED, Anim::at(1.0));
                shelf.editing = false;
                return true;
            }
            return moving;
        }
        let moving = self.step(shelf, t);
        let k = self.grow.value(t);
        let dark = self.leaving.map_or(self.dark(), |l| l.1) * k;
        c.rect(c.whole(), 0.0, fade(BLACK, dark));
        let Some(item) = self.current().cloned() else { return moving };
        if let Some(v) = self.video.as_ref().filter(|v| v.playing) {
            shelf.wake_at(t + v.rest());
        }
        if let Some(Err(e)) = self.video.as_mut().map(|v| v.step(c)) {
            eprintln!("{}: {e}", item.path.display());
            (self.video, self.controls) = (None, Anim::at(1.0));
            shelf.say("The Video Couldn't Be Played");
        }

        let slide = self.slide.value(t);
        let zoom = self.zoom_now();
        let mut r = zoom.place(self.base(&item, shelf));
        let still = !self.zooming.moving(t) && self.grab == Grab::None && self.speed == (0.0, 0.0) && slide == 0.0;
        self.want(shelf, &item, r, still);

        let (px, py) = (self.pull.0.value(t), self.pull.1.value(t));
        if py > 0.0 {
            let s = 1.0 - 0.35 * (py / (c.h * 0.6)).min(1.0);
            let (cx, cy) = r.center();
            r = Rect::around(cx + px, cy + py, r.w * s, r.h * s);
        }
        r.x += slide;
        if let Some((from, _)) = self.leaving {
            r = from;
        } else {
            self.shown = r;
        }
        let (mut corner, mut strength) = (0.0, 1.0);
        if k < 1.0 {
            match home {
                Some((h, round)) => (r, corner) = (h.to(r, k), round * (1.0 - k)),
                None => (r, strength) = (r.grow(-0.08 * r.w * (1.0 - k)), k),
            }
        }
        for side in [-1, 1] {
            let x = side as f32 * (c.w + GAP) + slide;
            if let Some(next) = self.beside(side).filter(|_| x.abs() < c.w && k == 1.0) {
                let b = self.base(next, shelf);
                picture(c, shelf, next, Rect::new(b.x + x, b.y, b.w, b.h), 0.0, 1.0);
            }
        }
        if let Some(tex) = self.video.as_ref().and_then(|v| v.tex.as_ref()) {
            self.draw_video(c, tex, &item, r, strength);
        } else {
            picture(c, shelf, &item, r, corner, strength);
            if let Some((job, p)) = self.sharp.as_ref().filter(|_| zoom.z > 1.0) {
                if let (Look::Ready(tex, a), Some((w, h))) = (shelf.pics.look(job), shelf.size(&item)) {
                    let (kx, ky) = (r.w / w as f32, r.h / h as f32);
                    let part = Rect::new(r.x + p.x as f32 * kx, r.y + p.y as f32 * ky, p.w as f32 * kx, p.h as f32 * ky);
                    c.picture(tex, WHOLE, part, 0.0, fade(WHITE, a));
                }
            }
        }

        // the controls leave at once when the picture does
        let there = if self.leaving.is_some() { 0.0 } else { k * (1.0 - (py / 60.0).clamp(0.0, 1.0)) };
        let a = self.controls.value(t) * there;
        if item.video && !self.full && slide.abs() < 1.0 {
            let playing = self.video.as_ref().is_some_and(|v| v.playing);
            let a = if playing { a } else { there };
            c.rect(Rect::around(c.w / 2.0, c.h / 2.0, PLAY, PLAY), PLAY / 2.0, fade(BLACK, 0.6 * a));
            let i = if playing { icon::PLAYER_PAUSE_FILLED } else { icon::PLAYER_PLAY_FILLED };
            c.icon(i, c.w / 2.0, c.h / 2.0, 34.0, fade(WHITE, a));
        }
        if a > 0.0 && !self.full {
            self.draw_controls(c, shelf, &item, a);
        }
        let edited = shelf.edit_of(&item).is_some();
        self.draw_info(c, &item, edited);
        let anims = [self.grow, self.slide, self.zooming, self.pull.0, self.pull.1, self.controls, self.info, self.film];
        moving || anims.iter().any(|a| a.moving(t))
    }
    fn beside(&self, by: i64) -> Option<&Arc<Item>> {
        usize::try_from(self.at as i64 + by).ok().and_then(|i| self.items.get(i))
    }

    /// What goes on without a finger.
    fn step(&mut self, shelf: &mut Shelf, t: i64) -> bool {
        let dt = (ms(t - self.last) as f32 / 1000.0).clamp(0.0, 0.05);
        self.last = t;
        if self.tap.is_some_and(|at| t - at >= TAP_NS) {
            self.tap = None;
            self.controls.go(1.0 - self.controls.to, 160.0, t);
        }
        if let Some(item) = self.current().cloned().filter(|_| self.speed != (0.0, 0.0)) {
            let ((dx, vx), (dy, vy)) = (glide(self.speed.0, dt), glide(self.speed.1, dt));
            let base = self.base(&item, shelf);
            let z = Zoom { x: self.zoom.x + dx, y: self.zoom.y + dy, ..self.zoom }.within(base, self.screen.0, self.screen.1);
            // at the edge in both directions: over
            self.speed = if z == self.zoom && dt > 0.0 { (0.0, 0.0) } else { (vx, vy) };
            self.zoom = z;
        }
        if self.film_speed != 0.0 {
            let (d, v) = glide(self.film_speed, dt);
            self.film_speed = v;
            self.scrub(d);
            if self.film_speed == 0.0 {
                self.film.go(self.at as f32, 220.0, t);
            }
        }
        self.tap.is_some() || self.speed != (0.0, 0.0) || self.film_speed != 0.0
    }
    /// Moves the film strip by so many pictures; the one in the middle is shown.
    fn scrub(&mut self, by: f32) {
        let end = self.items.len().saturating_sub(1) as f32;
        let to = (self.film.value(now()) + by).clamp(0.0, end);
        if to == 0.0 || to == end {
            self.film_speed = 0.0;
        }
        if to.round() as usize != self.at {
            self.go(to.round() as usize, 0.0);
            self.slide = Anim::at(0.0);
        }
        self.film = Anim::at(to);
    }
    /// In the order of what is missed most.
    fn want(&mut self, shelf: &mut Shelf, item: &Arc<Item>, r: Rect, still: bool) {
        let size = shelf.size(item).unwrap_or_default();
        let pics = &mut shelf.pics;
        if !pics.want((item.clone(), Size::Screen)) {
            pics.want((item.clone(), Size::Thumb));
        }
        if let Some((job, _)) = &self.sharp {
            pics.want(job.clone());
        }
        if still && self.zoom.z > 1.01 && !item.video && size.0 > 0 {
            let (part, eighths) = sharp_part(r, size, self.screen.0, self.screen.1, self.scale);
            let job = (item.clone(), Size::Part(part, eighths));
            let better = match pics.look(&(item.clone(), Size::Screen)) {
                Look::Ready(t, _) => size.0 * eighths / 8 > t.w as u32,
                _ => false,
            };
            if better && pics.want(job.clone()) {
                self.sharp = Some((job, part));
            }
        }
        for next in [1, -1].into_iter().filter_map(|d| self.beside(d)) {
            pics.want((next.clone(), Size::Screen));
        }
        // the small pictures, from the middle outwards
        let middle = self.film.value(now()).round() as i64 - self.at as i64;
        for next in (0..8).flat_map(|d| [middle + d, middle - d]).filter_map(|d| self.beside(d)) {
            pics.want((next.clone(), Size::Thumb));
        }
    }

    fn draw_video(&self, c: &mut Canvas, tex: &Tex, item: &Item, r: Rect, strength: f32) {
        let turn = match item.meta.orientation {
            3 => 2,
            6 => 1,
            8 => 3,
            _ => 0,
        };
        let (r, turn) = if self.full && r.w > r.h && !look::wide(c.w) { (fitted(r.h / r.w, c.w, c.h), turn + 1) } else { (r, turn) };
        c.picture(tex, cover(tex.w, tex.h, r.w / r.h, turn, false), r, 0.0, fade(WHITE, strength));
    }

    fn draw_controls(&mut self, c: &mut Canvas, shelf: &mut Shelf, item: &Arc<Item>, a: f32) {
        let (w, h) = (c.w, c.h);
        // on a row of pixels: no line between the two
        let shade = ((look::top(w) + 46.0) * c.scale).round() / c.scale;
        c.rect(Rect::new(0.0, 0.0, w, shade), 0.0, fade(BLACK, 0.78 * a));
        c.gradient(Rect::new(0.0, shade, w, 60.0), fade(BLACK, 0.78 * a), fade(BLACK, 0.0));
        let film_y = film_y(w, h);
        c.gradient(Rect::new(0.0, film_y - 80.0, w, h - film_y + 80.0), fade(BLACK, 0.0), fade(BLACK, 0.6 * a));
        shelf.draw_status(c, a);
        look::round_button(c, night(), look::back(w), icon::CHEVRON_LEFT, a);
        let day = days::short(item.when.div_euclid(86_400), shelf.today());
        let mut place = format!("{}, {} of {}", days::clock(item.when), look::grouped(self.at + 1), look::grouped(self.items.len()));
        if shelf.edit_of(item).is_some() {
            place += ", Edited";
        }
        c.text(&day, 72.0, look::top(w) + 13.0, semi(16.0), Align::Left, fade(night().on, a));
        c.text(&place, 72.0, look::top(w) + 33.0, medium(13.0), Align::Left, fade(night().sub, a));

        // on a wide screen the details would lie on the film strip and the actions, and upright a message lies on the
        // film strip: these make room
        let a = if look::wide(w) { a * (1.0 - self.info.value(now())) } else { a };
        let film_a = if look::wide(w) { a } else { a * (1.0 - shelf.message()) };
        let film = self.film.value(now());
        let reach = (w / 2.0 / FILM) as usize + 1;
        let first = (film as usize).saturating_sub(reach);
        for (i, small) in self.items.iter().enumerate().skip(first).take(2 * reach + 2) {
            let r = Rect::new(w / 2.0 - 15.0 + (i as f32 - film) * FILM, film_y, 30.0, 44.0);
            let near = (1.0 - (i as f32 - film).abs()).max(0.0);
            c.rect(r, 6.0, fade(night().chip, film_a));
            if let Look::Ready(tex, s) = shelf.pics.look(&(small.clone(), Size::Thumb)) {
                c.picture(tex, cover(tex.w, tex.h, 30.0 / 44.0, 0, false), r, 6.0, fade(WHITE, film_a * s * (0.65 + 0.35 * near)));
            }
            if near > 0.0 {
                c.ring(r.grow(2.0), 8.0, 2.0, fade(WHITE, film_a * near));
            }
        }
        if let Some(v) = &self.video {
            let (at, length) = v.time();
            let k = self.seek.unwrap_or(at as f32 / length.max(1) as f32).clamp(0.0, 1.0);
            let bar = time_bar(w, h);
            let y = bar.center().1;
            let white = fade(night().on, a);
            c.text(&look::length((k * length as f32) as i64), 18.0, y, semi(13.0), Align::Left, white);
            c.rect(Rect::around(bar.center().0, y, bar.w, 4.0), 2.0, fade(WHITE, 0.3 * a));
            c.rect(Rect::new(bar.x, y - 2.0, bar.w * k, 4.0), 2.0, fade(night().accent, a));
            c.rect(Rect::around(bar.x + bar.w * k, y, 16.0, 16.0), 8.0, white);
            c.text(&look::length(length), bar.x + bar.w + 14.0, y, semi(13.0), Align::Left, white);
            c.icon(icon::ARROWS_MAXIMIZE, w - 32.0, y, 22.0, white);
        }
        let on = shelf.is_favorite(&item.path);
        let heart = if on { (icon::HEART_FILLED, night().bad) } else { (icon::HEART, night().on) };
        let mut list = vec![(icon::SHARE_2, "Share", night().on), (heart.0, "Favorite", heart.1)];
        if editable(item) {
            list.push((icon::ADJUSTMENTS, "Edit", night().on));
        }
        list.extend([(icon::INFO_CIRCLE, "Details", night().on), (icon::TRASH, "Delete", night().bad)]);
        look::actions(c, night(), &list, bar(w, h), a);
    }

    fn draw_info(&mut self, c: &mut Canvas, item: &Arc<Item>, edited: bool) {
        let k = self.info.value(now());
        if k <= 0.0 {
            return;
        }
        if self.rows.as_ref().is_none_or(|r| r.path != item.path) {
            self.rows = Some(describe(item));
        }
        let Some(info) = &self.rows else { return };
        let row = if look::wide(c.w) { 36.0 } else { 44.0 };
        // an edited photo can be saved as a photo of its own, for other apps
        let copy = if edited { 52.0 } else { 0.0 };
        self.info_h = 24.0 + 26.0 + 12.0 + row * info.rows.len() as f32 + row + copy;
        let top = c.h - self.info_h * k;
        let (x, w) = look::middle(c.w);
        c.rect(Rect::new(x, top, w, self.info_h + 30.0), 24.0, night().sheet);
        let (x, w) = (x + 18.0, w - 36.0);
        c.text(&info.title, x, top + 37.0, semi(19.0), Align::Left, night().on);
        for (i, (name, value)) in info.rows.iter().enumerate() {
            let y = top + 62.0 + row * i as f32;
            c.rect(Rect::new(x, y, w, 1.0), 0.0, night().line);
            let used = c.text(name, x, y + row / 2.0, medium(15.0), Align::Left, night().sub);
            let value = look::fit(c, value, medium(15.0), w - 16.0 - used);
            c.text(&value, x + w, y + row / 2.0, medium(15.0), Align::Right, night().on);
        }
        self.copy_at = if edited {
            let y = top + 62.0 + row * info.rows.len() as f32 + 6.0;
            look::chip(c, "Save as Copy", x, y, false, (night().chip, night().on))
        } else {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        };
    }

    pub fn touch(&mut self, t: &Touch, shelf: &mut Shelf) {
        if let Some(e) = &mut self.editor {
            return e.touch(t);
        }
        if t.phase == Phase::Down {
            self.speed = (0.0, 0.0);
            self.film_speed = 0.0;
        }
        let Some(g) = self.gestures.touch(t) else { return };
        let Some(item) = self.current().cloned().filter(|_| self.leaving.is_none()) else { return };
        match g {
            Gesture::Tap(x, y) => self.tapped(x, y, false, &item, shelf),
            Gesture::DoubleTap(x, y) => self.tapped(x, y, true, &item, shelf),
            Gesture::Drag { x, y, dx, dy } => self.drag((x, y), (dx, dy), &item, shelf),
            Gesture::Pinch { x, y, dx, dy, by } if !self.full && self.info.to == 0.0 => {
                let base = self.base(&item, shelf);
                let z = self.zoom_now().by(by, self.most(shelf, &item, base), x, y, base);
                (self.zoom, self.zooming) = (Zoom { x: z.x + dx, y: z.y + dy, ..z }, Anim::at(1.0));
                (self.slide, self.pull) = (Anim::at(0.0), (Anim::at(0.0), Anim::at(0.0)));
                self.grab = Grab::Zoomed;
            }
            Gesture::Fling(vx, vy) => self.let_go(vx, vy, &item, shelf),
            _ => {}
        }
    }
    fn tapped(&mut self, x: f32, y: f32, twice: bool, item: &Arc<Item>, shelf: &mut Shelf) {
        let ((w, h), t) = (self.screen, now());
        if self.info.to > 0.0 {
            let (left, m) = look::middle(w);
            if self.copy_at.grow(4.0).has(x, y) {
                shelf.save_copy(item);
            } else if !Rect::new(left, h - self.info_h, m, self.info_h).has(x, y) {
                self.info.go(0.0, 240.0, t);
            }
            return;
        }
        if self.full {
            (self.full, self.controls) = (false, Anim::at(1.0));
            return;
        }
        let playing = self.video.as_ref().is_some_and(|v| v.playing);
        let controls = self.controls.to > 0.0;
        if item.video && (controls || !playing) && (x - w / 2.0).hypot(y - h / 2.0) < PLAY / 2.0 + 4.0 {
            return self.play(item, shelf);
        }
        if controls {
            if look::back(w).grow(6.0).has(x, y) {
                return self.leave();
            }
            let edit = editable(item);
            let n = if edit { 5 } else { 4 };
            if let Some(i) = look::action_at(bar(w, h), n, x, y) {
                return match if !edit && i > 1 { i + 1 } else { i } {
                    0 => shelf.share(std::slice::from_ref(item)),
                    1 => shelf.favorite(std::slice::from_ref(item)),
                    2 => self.editor = Some(Editor::open(item.clone(), shelf)),
                    3 => self.info.go(1.0, 240.0, t),
                    _ => shelf.delete(vec![item.clone()]),
                };
            }
            if self.video.is_some() && (y - time_bar(w, h).center().1).abs() < TIME_REACH {
                if x > w - 56.0 {
                    self.full = true;
                } else {
                    self.seek_to(x, true);
                    self.seek = None;
                }
                return;
            }
            if (film_y(w, h) - 6.0..film_y(w, h) + 50.0).contains(&y) {
                let i = (self.film.value(t) + (x - w / 2.0) / FILM).round();
                if i >= 0.0 && (i as usize) < self.items.len() && i as usize != self.at {
                    self.go(i as usize, if i as usize > self.at { 1.0 } else { -1.0 });
                }
                return;
            }
        }
        if !twice {
            self.tap = Some(t);
            return;
        }
        self.tap = None;
        let base = self.base(item, shelf);
        let z = self.zoom_now();
        self.zoom_to(if z.z > 1.01 { FITTED } else { z.by(2.4, self.most(shelf, item, base), x, y, base).within(base, w, h) }, 240.0);
    }
    fn play(&mut self, item: &Item, shelf: &mut Shelf) {
        match &mut self.video {
            Some(v) if v.playing => return v.play(false),
            Some(v) => v.play(true),
            None => match Video::open(&item.path) {
                Ok(v) => self.video = Some(v),
                Err(e) => {
                    eprintln!("{}: {e}", item.path.display());
                    return shelf.say("The Video Couldn't Be Played");
                }
            },
        }
        self.controls.go(0.0, 160.0, now());
    }
    /// The finger is at `x` on the time. While it moves the decoder only looks for key frames.
    fn seek_to(&mut self, x: f32, last: bool) {
        let bar = time_bar(self.screen.0, self.screen.1);
        let k = ((x - bar.x) / bar.w).clamp(0.0, 1.0);
        self.seek = Some(k);
        if let Some(v) = &mut self.video {
            let length = v.time().1;
            v.seek((k * length as f32) as i64, last);
        }
    }
    fn drag(&mut self, (x, y): (f32, f32), (dx, dy): (f32, f32), item: &Arc<Item>, shelf: &Shelf) {
        let ((w, h), t) = (self.screen, now());
        if self.grab == Grab::None && !self.full {
            let controls = self.controls.to > 0.0;
            self.grab = if self.info.to > 0.0 {
                Grab::Info
            } else if controls && (film_y(w, h) - 10.0..film_y(w, h) + 52.0).contains(&(y - dy)) {
                Grab::Film
            } else if controls && self.video.is_some() && (y - dy - time_bar(w, h).center().1).abs() < TIME_REACH {
                Grab::Seek
            } else if self.zoom.z > 1.01 {
                Grab::Zoomed
            } else if dx.abs() > dy.abs() {
                Grab::Pages
            } else if dy > 0.0 {
                Grab::Pull
            } else {
                Grab::Info
            };
        }
        match self.grab {
            Grab::None => {}
            Grab::Pages => {
                let at = self.slide.value(t);
                let edge = (self.at == 0 && at + dx > 0.0) || (self.at + 1 == self.items.len() && at + dx < 0.0);
                self.slide = Anim::at(at + if edge { dx * 0.3 } else { dx });
            }
            Grab::Pull => {
                let (px, py) = (self.pull.0.value(t), self.pull.1.value(t));
                self.pull = (Anim::at(px + dx), Anim::at((py + dy).max(0.0)));
            }
            Grab::Info => self.info = Anim::at((self.info.value(t) - dy / self.info_h).clamp(0.0, 1.0)),
            Grab::Zoomed => {
                let base = self.base(item, shelf);
                let z = self.zoom_now();
                self.zoom = Zoom { x: z.x + dx, y: z.y + dy, ..z }.within(base, w, h);
                self.zooming = Anim::at(1.0);
            }
            Grab::Film => self.scrub(-dx / FILM),
            Grab::Seek => self.seek_to(x, false),
        }
    }
    /// The last finger left.
    fn let_go(&mut self, vx: f32, vy: f32, item: &Arc<Item>, shelf: &Shelf) {
        let t = now();
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::None => {}
            Grab::Pages => {
                let at = self.slide.value(t);
                if (at < -60.0 || vx < -500.0) && vx < 200.0 && self.at + 1 < self.items.len() {
                    self.go(self.at + 1, 1.0);
                } else if (at > 60.0 || vx > 500.0) && vx > -200.0 && self.at > 0 {
                    self.go(self.at - 1, -1.0);
                } else {
                    self.slide.go(0.0, 240.0, t);
                }
            }
            Grab::Pull if (self.pull.1.value(t) > 90.0 || vy > 900.0) && vy > -200.0 => self.leave(),
            Grab::Pull => {
                self.pull.0.go(0.0, 240.0, t);
                self.pull.1.go(0.0, 240.0, t);
            }
            Grab::Info => {
                let open = if vy.abs() > 300.0 { vy < 0.0 } else { self.info.value(t) > 0.4 };
                self.info.go(if open { 1.0 } else { 0.0 }, 240.0, t);
            }
            Grab::Zoomed => {
                let z = self.zoom.within(self.base(item, shelf), self.screen.0, self.screen.1);
                if z != self.zoom {
                    self.zoom_to(z, 200.0);
                } else {
                    self.speed = (vx, vy);
                }
            }
            Grab::Film => {
                self.film_speed = -vx / FILM;
                if vx == 0.0 {
                    self.film.go(self.at as f32, 220.0, t);
                }
            }
            Grab::Seek => {
                let bar = time_bar(self.screen.0, self.screen.1);
                if let Some(k) = self.seek {
                    self.seek_to(bar.x + k * bar.w, true);
                }
                self.seek = None;
            }
        }
    }
}

/// Where the time of a video is drawn, between its two numbers.
fn time_bar(w: f32, h: f32) -> Rect {
    Rect::new(66.0, film_y(w, h) - 40.0, w - 66.0 - 106.0, 24.0)
}
/// The best picture there is of it, filling the rectangle.
fn picture(c: &mut Canvas, shelf: &Shelf, item: &Arc<Item>, r: Rect, corner: f32, strength: f32) {
    let [screen, thumb] = [Size::Screen, Size::Thumb].map(|s| shelf.pics.look(&(item.clone(), s)));
    let mut draw = |tex: &Tex, a: f32| c.picture(tex, cover(tex.w, tex.h, r.w / r.h, 0, false), r, corner, fade(WHITE, a * strength));
    match (screen, thumb) {
        (Look::Ready(s, a), Look::Ready(t, _)) if a < 1.0 => {
            draw(t, 1.0);
            draw(s, a);
        }
        (Look::Ready(s, a), _) => draw(s, a),
        (_, Look::Ready(t, a)) => draw(t, a),
        (Look::Failed, _) => {
            let (x, y) = r.center();
            c.rect(r, corner, fade(night().sheet, strength));
            if r.w > 200.0 {
                let kind = item.path.extension().unwrap_or_default().to_string_lossy().to_uppercase();
                // in the middle of a video is the button that plays it
                let (what, dy) = if item.video { ("Video", 72.0) } else { ("Photo", 34.0) };
                if !item.video {
                    c.icon(icon::PHOTO_OFF, x, y - 26.0, 52.0, fade(night().sub, strength));
                }
                c.text(&format!("{kind} {what}"), x, y + dy, semi(17.0), Align::Center, fade(night().on, strength));
                c.text("No Preview for This Kind of File", x, y + dy + 24.0, medium(14.0), Align::Center, fade(night().sub, strength));
            }
        }
        _ => c.rect(r, corner, fade(night().sheet, strength)),
    }
}

/// The rows of the details. What is not known has no row.
fn describe(item: &Item) -> Info {
    let d = if item.video { Default::default() } else { details(&item.path) };
    let mut rows = vec![];
    if let Some((north, east)) = d.place {
        let side = |v: f64, plus: char, minus: char| format!("{:.4}° {}", v.abs(), if v < 0.0 { minus } else { plus });
        rows.push(("Place", format!("{}, {}", side(north, 'N', 'S'), side(east, 'E', 'W'))));
    }
    if !d.camera.is_empty() {
        rows.push(("Camera", d.camera));
    }
    let mut light = vec![];
    if d.exposure > 0.0 {
        light.push(if d.exposure < 0.4 { format!("1/{:.0} s", 1.0 / d.exposure) } else { format!("{:.1} s", d.exposure) });
    }
    if d.aperture > 0.0 {
        light.push(format!("f/{:.1}", d.aperture));
    }
    if d.iso > 0 {
        light.push(format!("ISO {}", d.iso));
    }
    if !light.is_empty() {
        rows.push(("Exposure", light.join(", ")));
    }
    if d.focal_length > 0 {
        rows.push(("Lens", format!("{} mm", d.focal_length)));
    }
    if item.meta.millis > 0 {
        rows.push(("Length", look::length(item.meta.millis as i64)));
    }
    let size = match item.size {
        s @ 0..100_000 => format!("{} KB", s.div_ceil(1000)),
        s => format!("{:.1} MB", s as f64 / 1e6),
    };
    let known = item.meta.width > 0;
    rows.push(("Size", if known { format!("{} × {}, {size}", item.meta.width, item.meta.height) } else { size }));
    rows.push(("File", item.path.file_name().unwrap_or_default().to_string_lossy().into_owned()));
    let day = item.when.div_euclid(86_400);
    let title = format!("{}, {}, {}", days::month_day(day), days::date(day).0, days::clock(item.when));
    Info { path: item.path.clone(), title, rows }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: (f32, f32) = (387.0, 852.0);

    #[test]
    fn zoom_keeps_the_point_under_the_finger() {
        let base = fitted(0.75, SCREEN.0, SCREEN.1);
        assert_eq!((base.w, base.h), (387.0, 516.0));
        let under = |z: Zoom, x: f32, y: f32| {
            let r = z.place(base);
            ((x - r.x) / r.w, (y - r.y) / r.h)
        };
        let a = FITTED.by(2.0, 8.0, 100.0, 300.0, base).by(1.5, 8.0, 100.0, 300.0, base);
        assert_eq!(a.z, 3.0);
        let (p, q) = (under(FITTED, 100.0, 300.0), under(a, 100.0, 300.0));
        assert!((p.0 - q.0).abs() < 1e-3 && (p.1 - q.1).abs() < 1e-3, "{p:?} {q:?}");
        // never smaller than fitted, never larger than allowed, never off the screen
        assert_eq!(a.by(0.01, 8.0, 0.0, 0.0, base).within(base, SCREEN.0, SCREEN.1), FITTED);
        assert_eq!(a.by(100.0, 8.0, 0.0, 0.0, base).z, 8.0);
        let far = Zoom { z: 2.0, x: 9999.0, y: -9999.0 }.within(base, SCREEN.0, SCREEN.1);
        let r = far.place(base);
        assert_eq!((r.x, r.y + r.h), (0.0, SCREEN.1));
    }
    #[test]
    fn only_the_visible_part_is_made_sharp() {
        let size = (3000, 4000);
        let base = fitted(0.75, SCREEN.0, SCREEN.1);
        let scale = 1032.0 / 387.0;
        // fitted: all of it, at 1032 of 3000 pixels
        assert_eq!(sharp_part(base, size, SCREEN.0, SCREEN.1, scale), (decode::Rect { x: 0, y: 0, w: 3000, h: 4000 }, 3));
        // four times larger: a quarter of the width, at full size
        let z = FITTED.by(4.0, 8.0, 193.5, 426.0, base);
        let (p, eighths) = sharp_part(z.place(base), size, SCREEN.0, SCREEN.1, scale);
        assert_eq!(eighths, 8);
        assert!((750..=814).contains(&p.w) && (1090..=1126).contains(&p.x), "{p:?}");
        assert!(p.x + p.w <= 3000 && p.y + p.h <= 4000);
    }
    #[test]
    fn nothing_lies_on_something_else() {
        for (w, h) in [SCREEN, (825.0, 387.0)] {
            let film = Rect::new(0.0, film_y(w, h), w, 44.0);
            let all = [look::back(w), bar(w, h), film, time_bar(w, h), Rect::around(w / 2.0, h / 2.0, PLAY, PLAY)];
            for (i, a) in all.iter().enumerate() {
                assert!(a.x >= 0.0 && a.y >= 28.0 && a.x + a.w <= w && a.y + a.h <= h - 16.0, "{a:?}");
                let apart = |b: &Rect| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(all[i + 1..].iter().all(apart), "{a:?}");
            }
        }
    }
    #[test]
    fn rows_of_a_plain_file() {
        let i = Item { path: "/x/shot.png".into(), size: 52_000, when: 20_799 * 86_400 + 52_800, ..Default::default() };
        let d = describe(&i);
        assert_eq!(d.title, "December 12, 2026, 14:40");
        assert_eq!(d.rows, vec![("Size", "52 KB".to_string()), ("File", "shot.png".into())]);
    }
}
