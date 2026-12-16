//! What the pages and the viewer share: the pictures, favorites and albums, Recently Deleted, and what is drawn
//! above everything: the message at the bottom, the choice of an album and a question before something is deleted.
use crate::bus;
use crate::look::{self, semi};
use crate::pictures::Pictures;
use crate::sheet::{Choice, Sheet};
use library::edits::{self, Edit, Edits};
use library::index::{local, Item};
use library::store::{Album, Store};
use library::trash::{self, Found, Trash};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ui::anim::Anim;
use ui::sys::{clock, now};
use ui::{fade, icon, Align, Canvas, Gesture, Gestures, Phase, Rect, Touch};

/// How long Undo stays after a delete. The photos are in Recently Deleted after that.
const UNDO_NS: i64 = 4_500_000_000;
/// From so many photos on, Delete asks first.
const ASK_FROM: usize = 10;
/// The height of a question.
const QUESTION: f32 = 172.0;

struct Toast {
    text: String,
    /// What the button brings back: the photos in Recently Deleted, and where the first of them was.
    undo: Option<(Vec<Arc<Item>>, PathBuf)>,
    until: i64,
}

/// What a look into the Recently Deleted folders found, and `moved` when it began.
type Looked = (u32, Found);

/// What a question is about.
enum Ask {
    /// To Recently Deleted.
    Delete,
    /// Out of Recently Deleted, for good.
    Remove,
}
struct Question {
    ask: Ask,
    items: Vec<Arc<Item>>,
    up: Anim,
    /// Where it was drawn last, for touches: the sheet, Yes and Cancel.
    at: [Rect; 3],
}
/// "12 Photos", "1 Video", "3 Items"
fn what(items: &[Arc<Item>]) -> String {
    let word = match items.iter().filter(|i| i.video).count() {
        0 => "Photo",
        n if n == items.len() => "Video",
        _ => "Item",
    };
    look::count(items.len(), word)
}
/// Seconds since 1970.
fn today_s() -> i64 {
    clock(0) / 1_000_000_000
}

pub struct Shelf {
    pub pics: Pictures,
    store: io::Result<Store>,
    edits: edits::Shared,
    /// Where edited photos are written for the share menu.
    share_dir: PathBuf,
    /// The editor is open: the window stays upright.
    pub editing: bool,
    trash: Trash,
    /// Grows whenever favorites, albums or the deleted photos change.
    pub revision: u32,
    /// The photo that Undo brought back, for the viewer to go to, and until when: the list of photos has it a moment
    /// later.
    pub restored: Option<PathBuf>,
    restored_until: i64,
    /// Where Recently Deleted is looked for; none in the Camera, which only deletes.
    roots: Vec<PathBuf>,
    found: (Sender<Looked>, Receiver<Looked>),
    /// Grows with every photo that this program deletes, recovers or removes.
    moved: u32,
    question: Option<Question>,
    /// Something black fills the screen in this frame: light text in every theme.
    pub dark: bool,
    toast: Option<Toast>,
    toast_up: Anim,
    /// Where it was drawn last.
    toast_at: Rect,
    sheet: Option<Sheet>,
    gestures: Gestures,
    /// Our touches: they began on the message or while an album is chosen.
    ours: bool,
    fingers: u32,
    /// Messages from other threads.
    told: (Sender<String>, Receiver<String>),
    alarm: i64,
    /// Minute, and what stands beside the notch in it.
    status: (i64, String, String),
}
impl Shelf {
    /// `albums` is the file with favorites and albums, `cache` a folder of our own for thumbnails, `screen` the size
    /// in pixels. The edits are in the file `edits` beside `albums`.
    pub fn new(albums: PathBuf, cache: PathBuf, screen: (u32, u32)) -> Shelf {
        // a file that cannot be read stays as it is: favorites then cannot be changed, instead of being lost
        let edits = Edits::open(albums.with_file_name("edits")).unwrap_or_else(|e| {
            eprintln!("edits: {e}");
            Edits::default()
        });
        let edits = Arc::new(Mutex::new(edits));
        let store = Store::open(albums);
        if let Err(e) = &store {
            eprintln!("favorites and albums: {e}");
        }
        Shelf {
            pics: Pictures::new(cache.clone(), screen, edits.clone()),
            store,
            edits,
            share_dir: cache.with_file_name("share"),
            editing: false,
            trash: Trash::default(),
            revision: 1,
            restored: None,
            restored_until: 0,
            roots: vec![],
            found: channel(),
            moved: 0,
            question: None,
            dark: false,
            toast: None,
            toast_up: Anim::at(0.0),
            toast_at: Rect::new(0.0, 0.0, 0.0, 0.0),
            sheet: None,
            gestures: Gestures::default(),
            ours: false,
            fingers: 0,
            told: channel(),
            alarm: 0,
            status: (0, String::new(), String::new()),
        }
    }
    pub fn visible(&self, items: &[Arc<Item>]) -> Vec<Arc<Item>> {
        self.trash.visible(items)
    }
    pub fn is_favorite(&self, path: &Path) -> bool {
        self.store.as_ref().is_ok_and(|s| s.favorites().contains(path))
    }
    pub fn albums(&self) -> &[Album] {
        self.store.as_ref().map_or(&[], |s| s.albums())
    }
    /// How the window should be turned, like the phone: `held::turned`, but upright as the keyboard while a name is typed,
    /// and while a photo is edited.
    pub fn turned(&self) -> usize {
        if self.editing || self.sheet.as_ref().is_some_and(Sheet::naming) {
            0
        } else {
            crate::held::turned()
        }
    }
    pub fn edit_of(&self, item: &Item) -> Option<Edit> {
        if item.video {
            return None;
        }
        edits::lock(&self.edits).get(item).cloned()
    }
    /// The size of the photo as it is shown, edited, in pixels; None if it is not known.
    pub fn size(&self, item: &Item) -> Option<(u32, u32)> {
        let (w, h) = (item.meta.width, item.meta.height);
        (w > 0 && h > 0).then(|| self.edit_of(item).map_or((w, h), |e| e.size(w, h)))
    }
    /// The photo's edit from now on: all its pictures are made again. False: it could not be saved.
    pub fn set_edit(&mut self, item: &Arc<Item>, edit: Edit) -> bool {
        self.pics.forget(item);
        let done = edits::lock(&self.edits).set(item, edit);
        self.revision += 1;
        if let Err(e) = &done {
            eprintln!("edits: {e}");
            self.say("Couldn't Be Saved");
        }
        done.is_ok()
    }
    /// Writes the edited photo beside the original, as a photo of its own for every app.
    pub fn save_copy(&mut self, item: &Arc<Item>) {
        let Some(edit) = self.edit_of(item) else { return };
        let item = item.clone();
        self.outside(Some("Saved as a Copy"), "The Copy Couldn't Be Saved", move || {
            edits::save_copy(&item, &edit).map(drop).map_err(|e| format!("{}: {e}", item.path.display()))
        });
    }
    /// Today on the wall clock, in days since 1970.
    pub fn today(&self) -> i64 {
        local(clock(0) / 1_000_000_000) / 86_400
    }

    fn change(&mut self, f: impl FnOnce(&mut Store) -> io::Result<()>) -> bool {
        let done = match &mut self.store {
            Ok(s) => f(s),
            Err(e) => Err(io::Error::other(e.to_string())),
        };
        self.revision += 1;
        if let Err(e) = &done {
            eprintln!("favorites and albums: {e}");
            self.say("Couldn't Be Saved");
        }
        done.is_ok()
    }
    /// All of them are favorites already: then they are none any more.
    pub fn favorite(&mut self, items: &[Arc<Item>]) {
        let on = !items.iter().all(|i| self.is_favorite(&i.path));
        let paths: Vec<&Path> = items.iter().map(|i| &*i.path).collect();
        if self.change(|s| s.set_favorite(&paths, on)) {
            self.say(if on { "Added to Favorites" } else { "Removed from Favorites" });
        }
    }
    /// Moves the photos to Recently Deleted; many at once only after a question.
    pub fn delete(&mut self, items: Vec<Arc<Item>>) {
        if items.len() >= ASK_FROM {
            self.ask(Ask::Delete, items);
        } else {
            self.move_out(items);
        }
    }
    fn move_out(&mut self, items: Vec<Arc<Item>>) {
        let Some(first) = items.first().map(|i| i.path.clone()) else { return };
        let (mut there, mut bad) = (vec![], 0);
        for (item, moved) in self.trash.delete(items, today_s()) {
            match moved {
                Ok(moved) => {
                    self.pics.forget(&item);
                    there.extend(moved);
                }
                Err(e) => {
                    eprintln!("not deleted: {e}");
                    bad += 1;
                }
            }
        }
        self.changed();
        if bad > 0 {
            return self.say(&format!("{} Couldn't Be Deleted", look::count(bad, "Photo")));
        }
        let text = match there.len() {
            0 => return,
            1 => "Moved to Recently Deleted".into(),
            n => format!("{} Moved to Recently Deleted", look::grouped(n)),
        };
        self.toast = Some(Toast { text, undo: Some((there, first)), until: now() + UNDO_NS });
        self.toast_up.go(1.0, 240.0, now());
    }
    /// The photos in Recently Deleted, the last deleted first.
    pub fn deleted(&self) -> &[Arc<Item>] {
        self.trash.deleted()
    }
    /// Lists Recently Deleted in the folders below `roots`, now and whenever the app comes back, and removes for good
    /// what has been there for 30 days.
    pub fn look_for_deleted(&mut self, roots: Vec<PathBuf>) {
        self.roots = roots;
        self.look();
    }
    fn look(&mut self) {
        if self.roots.is_empty() {
            return;
        }
        let (roots, known, tell, moved) = (self.roots.clone(), self.deleted().to_vec(), self.found.0.clone(), self.moved);
        std::thread::spawn(move || {
            let _ = tell.send((moved, trash::look(&roots, today_s(), &known))); // nobody listens when the app closes
            ui::wake();
        });
    }
    /// Photos from Recently Deleted go back to where they were.
    pub fn recover(&mut self, items: &[Arc<Item>]) {
        let back = self.put_back(items);
        if !back.is_empty() {
            self.say(&if back.len() == 1 { "Recovered".into() } else { format!("{} Recovered", look::grouped(back.len())) });
        }
    }
    /// Where they are now.
    fn put_back(&mut self, items: &[Arc<Item>]) -> Vec<PathBuf> {
        let (mut back, mut bad) = (vec![], 0);
        for (item, to) in self.trash.recover(items) {
            match to {
                Ok(to) => {
                    self.pics.forget(&item);
                    back.push(to);
                }
                // it was recovered or removed meanwhile: nothing is missing
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    eprintln!("not recovered: {e}");
                    bad += 1;
                }
            }
        }
        self.changed();
        if bad > 0 {
            self.say(&format!("{} Couldn't Be Recovered", look::count(bad, "Photo")));
        }
        back
    }
    /// Asks, then removes photos in Recently Deleted for good.
    pub fn delete_now(&mut self, items: Vec<Arc<Item>>) {
        self.ask(Ask::Remove, items);
    }
    fn remove(&mut self, items: &[Arc<Item>]) {
        let done = self.trash.remove(items);
        let bad = done.iter().filter_map(|d| d.1.as_ref().err()).inspect(|e| eprintln!("not deleted: {e}")).count();
        let gone: Vec<Arc<Item>> = done.into_iter().filter(|d| d.1.is_ok()).map(|d| d.0).collect();
        self.gone_for_good(&gone);
        self.changed();
        self.say(&match (bad, gone.len()) {
            (0, 1) => "Deleted".into(),
            (0, n) => format!("{} Deleted", look::grouped(n)),
            _ => format!("{} Couldn't Be Deleted", look::count(bad, "Photo")),
        });
    }
    /// These were removed from Recently Deleted: their thumbnails go, and their places in favorites and albums.
    fn gone_for_good(&mut self, items: &[Arc<Item>]) {
        items.iter().for_each(|i| self.pics.forget(i));
        // a photo that has the name now keeps its marks
        let homes: Vec<PathBuf> = items.iter().filter_map(|i| Some(trash::origin(&i.path)?.0)).filter(|p| !p.exists()).collect();
        let homes: Vec<&Path> = homes.iter().map(|p| &**p).collect();
        let known = |p: &&Path| self.is_favorite(p) || self.albums().iter().any(|a| a.photos.contains(*p));
        if homes.iter().any(known) {
            self.change(|s| s.forget(&homes));
        }
        let forgot = edits::lock(&self.edits).forget(items);
        if let Err(e) = forgot {
            eprintln!("edits: {e}");
        }
    }
    /// A photo was moved by us: the pages show it, and a list of Recently Deleted that was begun before is too old.
    fn changed(&mut self) {
        self.moved += 1;
        self.revision += 1;
    }
    fn ask(&mut self, ask: Ask, items: Vec<Arc<Item>>) {
        if items.is_empty() {
            return;
        }
        let mut up = Anim::at(0.0);
        up.go(1.0, 240.0, now());
        self.question = Some(Question { ask, items, up, at: [Rect::new(0.0, 0.0, 0.0, 0.0); 3] });
    }
    /// The thumbnails of photos that are not there any more go: `all` is every photo there is.
    pub fn tidy(&self, all: &[Arc<Item>]) {
        self.pics.keep_only(&[all, self.deleted()].concat());
    }
    /// An edited photo is shared as it is shown: drawn at full size into a file of its own first.
    pub fn share(&mut self, items: &[Arc<Item>]) {
        let photos: Vec<(Arc<Item>, Option<Edit>)> = items.iter().map(|i| (i.clone(), self.edit_of(i))).collect();
        let dir = self.share_dir.clone();
        self.outside(None, "Sharing Didn't Work", move || {
            let edited: Vec<(Arc<Item>, Edit)> = photos.iter().filter_map(|(i, e)| Some((i.clone(), e.clone()?))).collect();
            let mut made = edits::for_sharing(&dir, &edited).map_err(|e| format!("sharing edited photos: {e}"))?.into_iter();
            let paths: Vec<PathBuf> =
                photos.iter().map(|(i, e)| if e.is_some() { made.next().unwrap_or_default() } else { i.path.clone() }).collect();
            bus::share(&paths)
        });
    }
    /// On a thread: says `done` when it worked, `failed` when not.
    fn outside(&mut self, done: Option<&'static str>, failed: &'static str, f: impl FnOnce() -> Result<(), String> + Send + 'static) {
        let tell = self.told.0.clone();
        std::thread::spawn(move || {
            let said = match f() {
                Ok(()) => done,
                Err(e) => {
                    eprintln!("{e}");
                    Some(failed)
                }
            };
            if let Some(text) = said {
                let _ = tell.send(text.into()); // nobody listens when the app closes
                ui::wake();
            }
        });
    }
    /// Opens the list of albums for these photos; without photos, only asks for a new album's name.
    pub fn choose_album(&mut self, items: Vec<Arc<Item>>) {
        self.sheet = Some(Sheet::new(items));
    }
    pub fn remove_from_album(&mut self, name: &str, items: &[Arc<Item>]) {
        let paths: Vec<&Path> = items.iter().map(|i| &*i.path).collect();
        if self.change(|s| s.remove_from_album(name, &paths)) {
            self.say(&format!("Removed from {name}"));
        }
    }
    pub fn remove_album(&mut self, name: &str) {
        if self.change(|s| s.remove_album(name)) {
            self.say("Album Removed, Photos Kept");
        }
    }
    /// How much of the message at the bottom is there, 0 to 1: what lies under it makes room.
    pub fn message(&self) -> f32 {
        self.toast.as_ref().map_or(0.0, |_| self.toast_up.value(now()))
    }
    /// A message at the bottom, for a moment.
    pub fn say(&mut self, text: &str) {
        self.toast = Some(Toast { text: text.into(), undo: None, until: now() + 1_600_000_000 });
        self.toast_up.go(1.0, 240.0, now());
    }

    /// First thing in every frame.
    pub fn begin(&mut self) {
        self.dark = false;
        self.pics.begin();
        while let Ok(text) = self.told.1.try_recv() {
            self.say(&text);
        }
        if self.restored_until <= now() {
            self.restored = None;
        }
        while let Ok((moved, found)) = self.found.1.try_recv() {
            self.gone_for_good(&found.expired);
            if moved == self.moved {
                self.trash.set_deleted(found.deleted);
                self.revision += 1;
            } else {
                self.look(); // something was deleted or recovered meanwhile
            }
        }
    }
    /// Nothing waits for the app to close any more: a deleted photo is in Recently Deleted at once.
    // ponytail: the Camera still calls this; it goes when that call does
    pub fn finish(&mut self) {}

    /// Last thing in every frame. True: something moves.
    pub fn draw(&mut self, c: &mut Canvas) -> bool {
        let mut moving = self.draw_sheet(c) | self.draw_question(c);
        let t = now();
        if self.toast.as_ref().is_some_and(|m| m.until <= t) && self.toast_up.to > 0.0 {
            self.toast_up.go(0.0, 240.0, t);
        }
        if self.toast_up.to == 0.0 && !self.toast_up.moving(t) {
            self.toast = None;
        }
        if let Some(m) = &self.toast {
            let (left, w) = look::middle(c.w);
            // It comes and goes in its place above the bar of actions, getting clearer: sliding up from the edge it would lie over
            // a bar that is on its way out
            let up = self.toast_up.value(t);
            let r = Rect::new(left + 12.0, c.h - 160.0 + 12.0 * (1.0 - up), w - 24.0, 56.0);
            self.toast_at = r;
            let l = self.colors();
            c.rect(r, 20.0, fade(l.chip, up));
            c.text(&m.text, r.x + 18.0, r.center().1, semi(15.0), Align::Left, fade(l.on, up));
            if m.undo.is_some() {
                look::chip(c, "Undo", r.x + r.w - 8.0, r.y + 8.0, true, (fade(l.accent, up), fade(l.on_accent, up)));
            }
        }
        moving |= self.toast_up.moving(t) | self.pics.end();
        if let Some(at) = self.toast.as_ref().map(|m| m.until) {
            self.wake_at(at);
        }
        moving
    }
    fn draw_question(&mut self, c: &mut Canvas) -> bool {
        let l = self.colors();
        let Some(q) = &mut self.question else { return false };
        let k = q.up.value(now());
        c.rect(c.whole(), 0.0, [0.0, 0.0, 0.0, 0.5 * k]);
        let (left, w) = look::middle(c.w);
        let top = c.h - QUESTION * k;
        q.at[0] = Rect::new(left, top, w, c.h);
        c.rect(q.at[0], 24.0, l.sheet);
        let (title, line) = match q.ask {
            Ask::Delete => (format!("Delete {}?", what(&q.items)), "They stay in Recently Deleted for 30 days."),
            Ask::Remove => (format!("Delete {} for Good?", what(&q.items)), "This can't be undone."),
        };
        c.text(&title, left + 18.0, top + 37.0, semi(19.0), Align::Left, l.on);
        c.text(line, left + 18.0, top + 68.0, look::medium(15.0), Align::Left, l.sub);
        q.at[1] = look::chip(c, "Delete", left + w - 18.0, top + QUESTION - 70.0, true, (l.chip, l.bad));
        q.at[2] = look::chip(c, "Cancel", q.at[1].x - 8.0, top + QUESTION - 70.0, true, (l.chip, l.on));
        q.up.moving(now())
    }
    /// A finger on a question.
    fn answer(&mut self, q: Question, g: Gesture) {
        let hit = |r: Rect, x: f32, y: f32| r.grow(3.0).has(x, y);
        match g {
            Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) if hit(q.at[1], x, y) => match q.ask {
                Ask::Delete => self.move_out(q.items),
                Ask::Remove => self.remove(&q.items),
            },
            Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) if hit(q.at[2], x, y) || !q.at[0].has(x, y) => {}
            Gesture::Fling(_, vy) if vy > 700.0 => {}
            _ => self.question = Some(q),
        }
    }
    fn draw_sheet(&mut self, c: &mut Canvas) -> bool {
        let Some(mut sheet) = self.sheet.take() else { return false };
        let (moving, choice) = sheet.draw(c, self.albums());
        self.chosen(sheet, choice) | moving
    }
    /// True: the sheet is gone.
    fn chosen(&mut self, sheet: Sheet, choice: Choice) -> bool {
        match choice {
            Choice::Open => self.sheet = Some(sheet),
            Choice::Nothing => {}
            Choice::Album(name) => {
                let paths: Vec<&Path> = sheet.photos.iter().map(|i| &*i.path).collect();
                if self.change(|s| s.add_to_album(&name, &paths)) {
                    self.say(&if paths.is_empty() { "Album Created".into() } else { format!("Added to {name}") });
                }
            }
        }
        self.sheet.is_none()
    }
    /// True: the touch was ours.
    pub fn touch(&mut self, t: &Touch) -> bool {
        if t.phase == Phase::Down {
            if self.fingers == 0 {
                let on_toast = self.toast.is_some() && self.toast_at.has(t.x, t.y);
                self.ours = self.sheet.is_some() || self.question.is_some() || on_toast;
            }
            self.fingers += 1;
        }
        if matches!(t.phase, Phase::Up | Phase::Cancel) {
            self.fingers = self.fingers.saturating_sub(1);
        }
        if !self.ours {
            return false;
        }
        let Some(g) = self.gestures.touch(t) else { return true };
        if let Some(q) = self.question.take() {
            self.answer(q, g);
        } else if let Some(mut sheet) = self.sheet.take() {
            let choice = sheet.gesture(g, self.albums());
            self.chosen(sheet, choice);
        } else if let (Gesture::Tap(x, _) | Gesture::DoubleTap(x, _), Some(m)) = (g, &mut self.toast) {
            if let Some((items, path)) = m.undo.take_if(|_| x > self.toast_at.x + self.toast_at.w - 105.0) {
                m.until = 0;
                // `dark`: the viewer is open, and it was its photo
                if self.put_back(&items).contains(&path) && self.dark {
                    (self.restored, self.restored_until) = (Some(path), now() + 1_000_000_000);
                }
            }
        }
        true
    }
    /// Draws a frame at that moment, when nothing else asks for one before.
    pub fn wake_at(&mut self, at: i64) {
        let t = now();
        // 50 ms: an end that is guessed anew with every frame needs no new thread each time
        if self.alarm > t && self.alarm <= at + 50_000_000 {
            return;
        }
        self.alarm = at.max(t + 1);
        let wait = Duration::from_nanos((at - t).max(0) as u64 + 1_000_000);
        std::thread::spawn(move || {
            std::thread::sleep(wait);
            ui::wake();
        });
    }

    fn colors(&self) -> ui::theme::Theme {
        if self.dark {
            look::night()
        } else {
            look::theme()
        }
    }
    /// The window is back in front: another app may have changed favorites, albums and edits.
    pub fn reload(&mut self) {
        if let Ok(Err(e)) = self.store.as_mut().map(Store::reload) {
            eprintln!("favorites and albums: {e}");
        }
        let mut e = edits::lock(&self.edits);
        match e.reload() {
            Ok(Some(old)) => self.pics.redo(|i| old.get(i) != e.get(i)),
            Ok(None) => {}
            Err(why) => eprintln!("edits: {why}"),
        }
        drop(e);
        self.revision += 1;
        self.look(); // the Camera may have deleted something
    }
    /// The time and the battery, beside the notch.
    pub fn draw_status(&mut self, c: &mut Canvas, strength: f32) {
        let wall = clock(0);
        let minute = wall / 60_000_000_000;
        if self.status.0 != minute {
            let battery = std::fs::read_to_string("/sys/class/power_supply/battery/capacity").unwrap_or_default();
            self.status = (minute, crate::days::clock(local(wall / 1_000_000_000)), battery.trim().to_owned());
        }
        self.wake_at(now() + (minute + 1) * 60_000_000_000 - wall);
        let color = ui::fade(self.colors().on, strength);
        c.text(&self.status.1, 18.0, 15.0, semi(15.0), Align::Left, color);
        if !self.status.2.is_empty() {
            c.icon(icon::BATTERY_3_FILLED, c.w - 26.0, 15.0, 17.0, color);
            c.text(&format!("{}%", self.status.2), c.w - 38.0, 15.0, semi(15.0), Align::Right, color);
        }
    }
}
