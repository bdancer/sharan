//! The choice of an album, and the name of a new one.
use crate::look::{self, medium, semi, theme};
use library::index::Item;
use library::store::Album;
use std::sync::Arc;
use ui::anim::Anim;
use ui::keyboard::{commit, Key, Keyboard, Kind};
use ui::sys::now;
use ui::{fade, icon, Align, Canvas, Gesture, Rect};

const ROW: f32 = 56.0;
const HEAD: f32 = 66.0;
/// Below the last row, above the edge of the screen.
const FOOT: f32 = 30.0;
/// The whole sheet while a name is typed.
const NAMING: f32 = 224.0;

struct Naming {
    text: String,
    /// What the keyboard may still change.
    open: String,
    /// The month of the first photo: a name without typing.
    idea: String,
    keyboard: Keyboard,
    /// How much of the screen the keyboard covers, in units.
    covered: Anim,
    no_keyboard: bool,
}
impl Naming {
    fn new(idea: String) -> Naming {
        Naming {
            text: String::new(),
            open: String::new(),
            idea,
            keyboard: Keyboard::open("", Kind::Words),
            covered: Anim::at(0.0),
            no_keyboard: false,
        }
    }
    fn name(&self) -> String {
        (self.text.clone() + &self.open).trim().to_owned()
    }
    /// True: Enter was pressed.
    fn listen(&mut self, c: &Canvas) -> bool {
        let (mut enter, mut changed) = (false, false);
        while let Ok(k) = self.keyboard.keys.try_recv() {
            match k {
                Key::Commit(s, start, length) => {
                    self.open.clear();
                    commit(&mut self.text, &s, start, length);
                    changed = true;
                }
                Key::Preedit(s) => self.open = s,
                Key::Backspace => changed = self.text.pop().is_some(),
                Key::Enter => enter = true,
                Key::Top(y) => self.covered.go((c.h - y as f32 / c.scale).clamp(0.0, c.h * 0.6), 200.0, now()),
                Key::Hidden => self.covered.go(0.0, 200.0, now()),
                Key::Failed(why) => {
                    eprintln!("keyboard: {why}");
                    self.no_keyboard = true;
                }
            }
        }
        if changed {
            self.keyboard.text(&self.text);
        }
        enter
    }
}
/// What the user decided.
pub enum Choice {
    Open,
    Album(String),
    Nothing,
}
pub struct Sheet {
    pub photos: Vec<Arc<Item>>,
    naming: Option<Naming>,
    up: Anim,
    scroll: f32,
    /// Where it was drawn last, for touches.
    at: Rect,
    buttons: [Rect; 3],
}
impl Sheet {
    /// Without photos it only asks for the name of a new album.
    pub fn new(photos: Vec<Arc<Item>>) -> Sheet {
        let none = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut s = Sheet { naming: None, up: Anim::at(0.0), scroll: 0.0, at: none, buttons: [none; 3], photos };
        if s.photos.is_empty() {
            s.ask_name();
        }
        s.up.go(1.0, 240.0, now());
        s
    }
    fn ask_name(&mut self) {
        let day = self.photos.first().map_or(library::index::local(ui::sys::clock(0) / 1_000_000_000), |p| p.when) / 86_400;
        self.naming = Some(Naming::new(crate::days::month(day)));
    }
    /// The keyboard is open. It stands upright, so the app should as well.
    pub fn naming(&self) -> bool {
        self.naming.is_some()
    }
    pub fn draw(&mut self, c: &mut Canvas, albums: &[Album]) -> (bool, Choice) {
        let t = now();
        if self.naming.as_mut().is_some_and(|n| n.listen(c)) {
            if let Some(name) = self.named() {
                return (true, Choice::Album(name));
            }
        }
        let k = self.up.value(t);
        c.rect(c.whole(), 0.0, [0.0, 0.0, 0.0, 0.5 * k]);
        let full = HEAD + ROW * (albums.len() + 1) as f32 + FOOT;
        let (height, covered) = match &self.naming {
            Some(n) => (NAMING, n.covered.value(t)),
            None => (full.min(c.h * 0.7), 0.0),
        };
        self.scroll = self.scroll.clamp(0.0, (full - height).max(0.0));
        let (left, w) = look::middle(c.w);
        self.at = Rect::new(left, c.h - (height + covered) * k, w, c.h);
        let (top, left, right) = (self.at.y, left + 18.0, left + w - 18.0);
        c.rect(self.at, 24.0, theme().sheet);
        let title = if self.naming.is_some() { "New Album" } else { "Add to Album" };
        c.text(title, left, top + 37.0, semi(19.0), Align::Left, theme().on);
        if self.naming.is_some() {
            self.draw_naming(c, top);
            return (self.up.moving(t) || self.naming.as_ref().is_some_and(|n| n.covered.moving(t)), Choice::Open);
        }
        c.clip(Some(Rect::new(self.at.x, top + HEAD, w, c.h - top - HEAD)));
        let mut y = top + HEAD - self.scroll;
        c.icon(icon::PLUS, left + 12.0, y + ROW / 2.0, 24.0, theme().on);
        c.text("New Album", left + 36.0, y + ROW / 2.0, medium(16.0), Align::Left, theme().on);
        for a in albums {
            y += ROW;
            if y > c.h {
                break;
            }
            c.rect(Rect::new(left, y, w - 36.0, 1.0), 0.0, theme().line);
            c.icon(icon::LIBRARY_PHOTO, left + 12.0, y + ROW / 2.0, 22.0, theme().sub);
            let used = c.text(&look::grouped(a.photos.len()), right, y + ROW / 2.0, medium(15.0), Align::Right, theme().sub);
            let name = look::fit(c, &a.name, medium(16.0), w - 84.0 - used);
            c.text(&name, left + 36.0, y + ROW / 2.0, medium(16.0), Align::Left, theme().on);
        }
        c.clip(None);
        (self.up.moving(t), Choice::Open)
    }
    fn draw_naming(&mut self, c: &mut Canvas, top: f32) {
        let Some(n) = &self.naming else { return };
        let (left, right) = (self.at.x + 18.0, self.at.x + self.at.w - 18.0);
        let field = Rect::new(left, top + HEAD - 4.0, right - left, 52.0);
        let (x, y) = (field.x + 16.0, field.center().1);
        c.rect(field, 16.0, theme().chip);
        c.ring(field, 16.0, 2.0, theme().accent);
        c.clip(Some(Rect::new(x, field.y, field.w - 28.0, field.h)));
        let style = medium(16.0);
        let (w, open) = (c.width(&n.text, style), c.width(&n.open, style));
        // the end of a long name stays in sight
        let x = x - (w + open - field.w + 32.0).max(0.0);
        c.text(&n.text, x, y, style, Align::Left, theme().on);
        c.text(&n.open, x + w, y, style, Align::Left, theme().on);
        if open > 0.0 {
            c.rect(Rect::new(x + w, y + 11.0, open, 1.0), 0.0, theme().sub);
        }
        if w + open == 0.0 {
            c.text("Name", x + 4.0, y, style, Align::Left, theme().sub);
        }
        c.rect(Rect::new(x + w + open + 1.0, y - 10.0, 1.5, 20.0), 0.0, theme().accent);
        c.clip(None);
        if n.no_keyboard {
            c.text("The keyboard didn't open.", left, top + 130.0, medium(13.0), Align::Left, theme().sub);
        }
        let row = top + NAMING - 70.0;
        let ready = !n.name().is_empty();
        let create = (if ready { theme().accent } else { fade(theme().accent, 0.4) }, theme().on_accent);
        let idea = n.idea.clone();
        self.buttons[0] = look::chip(c, "Create", right, row, true, create);
        self.buttons[1] = look::chip(c, "Cancel", self.buttons[0].x - 8.0, row, true, (theme().chip, theme().on));
        self.buttons[2] = look::chip(c, &idea, left, row, false, (theme().chip, theme().on));
    }
    fn named(&self) -> Option<String> {
        self.naming.as_ref().map(Naming::name).filter(|n| !n.is_empty())
    }
    pub fn gesture(&mut self, g: Gesture, albums: &[Album]) -> Choice {
        match g {
            Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) => {
                if let Some(n) = &mut self.naming {
                    let hit = |r: &Rect| r.grow(3.0).has(x, y);
                    if hit(&self.buttons[2]) {
                        (n.text, n.open) = (n.idea.clone(), String::new());
                        n.keyboard.text(&n.text);
                    } else if hit(&self.buttons[0]) {
                        return self.named().map_or(Choice::Open, Choice::Album);
                    } else if hit(&self.buttons[1]) || !self.at.has(x, y) {
                        return Choice::Nothing;
                    }
                    return Choice::Open;
                }
                if !self.at.has(x, y) {
                    return Choice::Nothing;
                }
                let row = (y - self.at.y - HEAD + self.scroll) / ROW;
                if row < 0.0 || y < self.at.y + HEAD {
                    return Choice::Open;
                }
                if row < 1.0 {
                    self.ask_name();
                    return Choice::Open;
                }
                albums.get(row as usize - 1).map_or(Choice::Open, |a| Choice::Album(a.name.clone()))
            }
            // ponytail: no gliding, the list is short
            Gesture::Drag { dy, .. } => {
                self.scroll -= dy;
                Choice::Open
            }
            Gesture::Fling(_, vy) if vy > 700.0 && self.scroll <= 0.0 => Choice::Nothing,
            _ => Choice::Open,
        }
    }
}
