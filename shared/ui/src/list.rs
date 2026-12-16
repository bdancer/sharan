//! A page made of rows in rounded cards: what settings and choices look like. An app describes the rows (`Item`), the list
//! draws them, scrolls, and says what was pressed as `Event`. `A` is whatever the app wants to hear then.
use crate::anim::{glide, Anim};
use crate::icon::{self, Icon};
use crate::keyboard::{commit, Key, Keyboard, Kind as Keys};
use crate::sys::{ms, now};
use crate::theme::{get as theme, Theme};
use crate::{fade, Align, Canvas, Color, Gesture, Phase, Rect, Style, Tex, Touch, Weight, WHITE, WHOLE};
use std::collections::HashMap;
use std::sync::Arc;

pub const fn semi(size: f32) -> Style {
    (size, Weight::Semibold)
}
pub const fn medium(size: f32) -> Style {
    (size, Weight::Medium)
}

/// What happens on the right side of a row, and when it is pressed.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind<A> {
    /// Nothing, it only tells.
    Info,
    /// A button.
    Tap(A),
    /// A button for what cannot be undone.
    Danger(A),
    /// Opens another page.
    Open(A),
    /// Opens another app.
    Away(A),
    Switch(bool, A),
    /// One of several.
    Choice(bool, A),
    /// From 0 to 1; `steps` places, 0 for any.
    Slide(f32, u32, A),
    /// Parts of a whole, in their colors.
    Bar(Vec<(f32, Color)>),
    /// A line to type into, known by this name. The title is the hint.
    Field(&'static str, Keys),
}
/// A small picture: rows are made on other threads, so it only becomes one of the graphics chip when it is drawn.
pub struct Picture {
    /// Two with the same name are the same picture.
    pub name: String,
    pub w: i32,
    pub h: i32,
    /// RGBA, rows from the top.
    pub px: Vec<u8>,
}
impl PartialEq for Picture {
    fn eq(&self, other: &Picture) -> bool {
        self.name == other.name
    }
}
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}x{}", self.name, self.w, self.h)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row<A> {
    /// On a tile of this color; without a color on the theme's own.
    pub icon: Option<(Icon, Option<Color>)>,
    /// Instead of the icon.
    pub picture: Option<Arc<Picture>>,
    pub title: String,
    /// Smaller, below the title, as many lines as it needs.
    pub note: String,
    /// On the right.
    pub value: String,
    pub kind: Kind<A>,
}
impl<A> Row<A> {
    pub fn new(title: impl Into<String>, kind: Kind<A>) -> Row<A> {
        Row { icon: None, picture: None, title: title.into(), note: String::new(), value: String::new(), kind }
    }
    pub fn icon(mut self, i: Icon, c: Option<Color>) -> Row<A> {
        self.icon = Some((i, c));
        self
    }
    pub fn picture(mut self, p: Option<Arc<Picture>>) -> Row<A> {
        self.picture = p;
        self
    }
    pub fn note(mut self, s: impl Into<String>) -> Row<A> {
        self.note = s.into();
        self
    }
    pub fn value(mut self, s: impl Into<String>) -> Row<A> {
        self.value = s.into();
        self
    }
}
/// A sample to choose, two beside each other: its colors and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile<A> {
    pub name: String,
    pub back: Color,
    pub on: Color,
    pub dots: [Color; 3],
    pub chosen: bool,
    pub act: A,
}
/// A picture to choose, beside others, with its name below.
#[derive(Clone, Debug, PartialEq)]
pub struct Thumb<A> {
    pub name: String,
    /// Without one it is the icon.
    pub picture: Option<Arc<Picture>>,
    pub icon: Icon,
    pub chosen: bool,
    pub act: A,
}
/// Rows that follow each other share a card.
#[derive(Clone, Debug, PartialEq)]
pub enum Item<A> {
    Heading(String),
    /// Small text on the page itself. It ends a card.
    Note(String),
    Row(Row<A>),
    Tiles(Vec<Tile<A>>),
    /// All beside each other, each this wide and tall.
    Thumbs((f32, f32), Vec<Thumb<A>>),
    /// What the page is about, large and in the middle.
    Picture(Arc<Picture>),
}
impl<A> From<Row<A>> for Item<A> {
    fn from(r: Row<A>) -> Item<A> {
        Item::Row(r)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event<A> {
    Act(A),
    /// A slider is at this place; `true` when the finger left it.
    Slide(A, f32, bool),
    /// The text of this field changed.
    Typed(&'static str),
    /// Enter was pressed in it.
    Enter(&'static str),
}

const GUTTER: f32 = 18.0;
const ROW: f32 = 52.0;
const LINE: f32 = 17.0;
const TITLE: Style = medium(16.0);
const VALUE: Style = medium(15.0);
const SMALL: Style = medium(13.0);
const HEADING: Style = semi(14.0);
const NAME: Style = semi(25.0);
const CORNER: f32 = 16.0;
const TILE: f32 = 48.0;
const HEAD: f32 = 72.0;
/// The notch ends at 24.75 upright; what scrolls is cut here.
const TOP: f32 = 44.0;
/// The field for searching, with the space around it.
const SEARCH: f32 = 80.0;
/// How long a finger rests on a row before that shows: one that scrolls should not make rows flash.
const PRESS_MS: f64 = 90.0;

#[derive(Default)]
struct Place {
    y: f32,
    h: f32,
    lines: Vec<String>,
    /// Both as short as their room.
    title: String,
    value: String,
    /// The first and the last of a card.
    first: bool,
    last: bool,
}
#[derive(Default)]
struct Text {
    said: String,
    /// What the keyboard may still change.
    open: String,
    /// A password is shown in letters.
    plain: bool,
}
struct Focus {
    name: &'static str,
    keyboard: Keyboard,
    failed: bool,
}

pub struct List<A> {
    pub title: String,
    items: Vec<Item<A>>,
    places: Vec<Place>,
    /// The size of the canvas that `places` are for.
    size: (f32, f32),
    bottom: f32,
    scroll: f32,
    speed: f32,
    last: i64,
    /// Where the finger wants the list, and when: drawn as it was two refreshes before the picture is seen, so that it
    /// moves evenly however the touches fall between the pictures.
    pull: Vec<(i64, f32)>,
    /// There is a page to go back to.
    pub back: bool,
    /// A field for searching stays at the bottom; its text is named "search".
    search: Option<String>,
    texts: HashMap<&'static str, Text>,
    focus: Option<Focus>,
    covered: Anim,
    /// The row under the finger, where it came down, and when.
    press: Option<(usize, f32, f32, i64)>,
    /// The slider that a finger has, and where it is.
    slide: Option<(usize, f32)>,
    /// The switch that was pressed last, on its way.
    flip: Option<(usize, Anim)>,
    /// The pictures that were drawn, by their names.
    drawn: HashMap<String, Tex>,
}

impl<A: Clone + PartialEq> List<A> {
    pub fn new(title: impl Into<String>) -> List<A> {
        List {
            title: title.into(),
            items: vec![],
            places: vec![],
            size: (0.0, 0.0),
            bottom: 0.0,
            scroll: 0.0,
            pull: Vec::new(),
            speed: 0.0,
            last: 0,
            back: true,
            search: None,
            texts: HashMap::new(),
            focus: None,
            covered: Anim::at(0.0),
            press: None,
            slide: None,
            flip: None,
            drawn: HashMap::new(),
        }
    }
    pub fn searching(mut self, hint: &str) -> List<A> {
        self.search = Some(hint.into());
        self
    }
    /// Takes new rows; `false` if they are the same as before and nothing has to be drawn.
    pub fn set(&mut self, items: Vec<Item<A>>) -> bool {
        if items == self.items || self.slide.is_some() {
            return false;
        }
        self.items = items;
        self.size = (0.0, 0.0);
        (self.press, self.flip) = (None, None);
        true
    }
    pub fn items(&self) -> &[Item<A>] {
        &self.items
    }
    /// What was typed into a field.
    pub fn text(&self, name: &str) -> String {
        self.texts.get(name).map_or(String::new(), |t| t.said.clone() + &t.open)
    }
    pub fn set_text(&mut self, name: &'static str, s: &str) {
        self.texts.insert(name, Text { said: s.into(), ..Text::default() });
    }
    /// The keyboard is open. It stands upright, so the app should as well.
    pub fn typing(&self) -> bool {
        self.focus.is_some()
    }
    /// Puts the keyboard away.
    pub fn rest(&mut self) {
        if self.focus.take().is_some() {
            self.covered.go(0.0, 200.0, now());
        }
    }
    pub fn to_top(&mut self) {
        (self.scroll, self.speed) = (0.0, 0.0);
    }
    /// A slider has the finger: the page must not move away under it.
    pub fn busy(&self) -> bool {
        self.slide.is_some()
    }
    /// The finger was on a switch, but what it stands for did not change.
    pub fn unflip(&mut self) {
        self.flip = None;
    }

    /// Finds the place of every row. Only new rows and another size need it.
    fn place(&mut self, c: &mut Canvas) {
        let w = card(c.w).1;
        self.size = (c.w, c.h);
        self.places.clear();
        let mut y = top(c.w) + if self.back { 50.0 } else { 37.0 };
        let is_row = |i: Option<&Item<A>>| matches!(i, Some(Item::Row(_)));
        for (n, item) in self.items.iter().enumerate() {
            let before = n.checked_sub(1).and_then(|n| self.items.get(n));
            let after = self.items.get(n + 1);
            let mut p = Place { y, ..Place::default() };
            match item {
                Item::Heading(_) => p.h = 40.0,
                Item::Note(s) => {
                    p.lines = wrap(c, s, SMALL, w - 2.0 * GUTTER);
                    p.h = 10.0 + LINE * p.lines.len() as f32 + if is_row(after) { 14.0 } else { 0.0 };
                }
                Item::Tiles(t) => p.h = (TILE + 8.0) * t.len().div_ceil(2) as f32,
                Item::Thumbs((_, h), _) => p.h = h + 26.0,
                Item::Picture(_) => p.h = HEAD + 24.0,
                Item::Row(r) => {
                    (p.first, p.last) = (!is_row(before), !is_row(after));
                    let room = w - indent(r) - GUTTER - side(&r.kind);
                    p.value = fit(c, &r.value, VALUE, room * 0.62);
                    let value = if p.value.is_empty() { 0.0 } else { c.width(&p.value, VALUE) + 10.0 };
                    p.title = fit(c, &r.title, TITLE, room - value);
                    if !r.note.is_empty() {
                        p.lines = wrap(c, &r.note, SMALL, room);
                    }
                    let text = if p.lines.is_empty() { ROW } else { 46.0 + LINE * p.lines.len() as f32 };
                    p.h = text
                        + match r.kind {
                            Kind::Slide(..) => 34.0,
                            Kind::Bar(_) => 20.0,
                            _ => 0.0,
                        };
                }
            }
            y += p.h;
            self.places.push(p);
        }
        self.bottom = y + if self.search.is_some() { SEARCH + 8.0 } else { 34.0 };
    }
    /// How far the page can be scrolled.
    fn most(&self, covered: f32) -> f32 {
        (self.bottom - self.size.1 + covered).max(0.0)
    }

    /// Hears the keyboard. Call it before `draw`, until it has nothing more.
    pub fn listen(&mut self, c: &Canvas) -> Option<Event<A>> {
        let f = self.focus.as_mut()?;
        let text = self.texts.entry(f.name).or_default();
        let (name, mut typed, mut rest, mut enter) = (f.name, false, false, false);
        while let Ok(k) = f.keyboard.keys.try_recv() {
            match k {
                Key::Commit(s, start, length) => {
                    text.open.clear();
                    commit(&mut text.said, &s, start, length);
                    f.keyboard.text(&text.said);
                    typed = true;
                }
                Key::Preedit(s) => (text.open, typed) = (s, true),
                Key::Backspace => {
                    typed |= text.said.pop().is_some();
                    f.keyboard.text(&text.said);
                }
                Key::Enter => (enter, rest) = (true, true),
                Key::Top(y) => self.covered.go((c.h - y as f32 / c.scale).clamp(0.0, c.h * 0.6), 200.0, now()),
                Key::Hidden => rest = true,
                Key::Failed(why) => {
                    eprintln!("keyboard: {why}");
                    f.failed = true;
                }
            }
        }
        if rest {
            self.rest();
        }
        if enter {
            return Some(Event::Enter(name));
        }
        typed.then_some(Event::Typed(name))
    }

    /// Draws the page `x` units away from its place. True: something is moving.
    pub fn draw(&mut self, c: &mut Canvas, x: f32) -> bool {
        let t = crate::frame_time();
        if let Some(&(last, to)) = self.pull.last() {
            let at = t - 2 * 1_000_000_000 / 90; // the picture is drawn up to two refreshes before it is seen
            let i = self.pull.partition_point(|p| p.0 <= at);
            self.scroll = match (i.checked_sub(1).map(|j| self.pull[j]), self.pull.get(i)) {
                (Some(a), Some(b)) => a.1 + (b.1 - a.1) * ((at - a.0) as f32 / (b.0 - a.0).max(1) as f32),
                (None, Some(b)) => b.1,
                _ => to,
            };
            if at > last {
                self.pull.clear();
            }
        }
        if self.size != (c.w, c.h) {
            self.place(c);
        }
        let covered = self.covered.value(t);
        let most = self.most(covered);
        if self.speed != 0.0 {
            let (way, left) = glide(self.speed, (ms(t - self.last) as f32 / 1e3).min(0.05));
            self.scroll -= way;
            self.speed = if self.scroll <= 0.0 || self.scroll >= most { 0.0 } else { left };
        }
        self.last = t;
        self.scroll = self.scroll.clamp(0.0, most);
        if let (Some(f), true) = (&self.focus, self.covered.moving(t)) {
            // what is typed into stays in sight above the keyboard
            let at = self.items.iter().position(|i| matches!(i, Item::Row(Row { kind: Kind::Field(n, _), .. }) if *n == f.name));
            if let Some(p) = at.and_then(|i| self.places.get(i)) {
                self.scroll = self.scroll.max(p.y + p.h - (c.h - covered - 16.0)).clamp(0.0, most);
            }
        }
        // drawn on whole pixels: letters always are, cards and lines are not, and between pixels they would shake apart
        let exact = self.scroll;
        self.scroll = (exact * c.scale).round() / c.scale;
        let k = theme();
        let whole = c.whole();
        c.rect(Rect { x: whole.x + x, ..whole }, 0.0, k.page);
        let cut = Rect::new(whole.x + x, if wide(c.w) { 0.0 } else { TOP }, whole.w, whole.h);
        c.clip(Some(cut));
        let (left, w) = card(c.w);
        let aside = if wide(c.w) && self.back { 44.0 } else { 0.0 };
        let name = fit(c, &self.title, NAME, w - aside);
        c.text(&name, x + left + aside, top(c.w) + if self.back { 22.0 } else { 12.0 } - self.scroll, NAME, Align::Left, k.on);
        let first = self.places.partition_point(|p| p.y + p.h - self.scroll < cut.y);
        for i in first..self.places.len() {
            if self.places[i].y - self.scroll > c.h {
                break;
            }
            let want = match &self.items[i] {
                Item::Row(r) => r.picture.as_slice(),
                Item::Picture(p) => std::slice::from_ref(p),
                _ => &[],
            };
            let more = if let Item::Thumbs(_, t) = &self.items[i] { t.as_slice() } else { &[] };
            for p in want.iter().chain(more.iter().filter_map(|t| t.picture.as_ref())) {
                if !self.drawn.contains_key(&p.name) {
                    self.drawn.insert(p.name.clone(), Tex::rgba(p.w, p.h, &p.px));
                }
            }
            self.draw_item(c, i, (x + left, w), &k, t);
        }
        c.clip(None);
        // what leaves at the top and at the bottom fades away
        let soft =
            |c: &mut Canvas, y: f32, up: f32, down: f32| c.gradient(Rect::new(cut.x, y, cut.w, 10.0), fade(k.page, up), fade(k.page, down));
        if self.scroll > 0.0 && !wide(c.w) {
            soft(c, cut.y, 1.0, 0.0);
        }
        if self.search.is_some() {
            soft(c, search_place(c.w, c.h, covered).y - 18.0, 0.0, 1.0);
        }
        if self.back {
            let b = back_button(c.w);
            let b = Rect { x: b.x + x, ..b };
            c.rect(b, b.w / 2.0, k.chip);
            c.icon(icon::CHEVRON_LEFT, b.center().0 - 1.0, b.center().1, 21.0, k.accent);
        }
        if let Some(hint) = &self.search {
            let r = search_place(c.w, c.h, covered);
            let r = Rect { x: r.x + x, ..r };
            c.rect(Rect::new(x + whole.x, r.y - 8.0, whole.w, c.h), 0.0, k.page);
            c.rect(r, 12.0, k.sheet);
            c.icon(icon::SEARCH, r.x + GUTTER + 8.0, r.center().1, 20.0, k.sub);
            self.draw_text(c, "search", hint, Keys::Words, Rect { x: r.x + 26.0, w: r.w - 26.0, ..r }, &k);
        }
        let waits = self.press.is_some_and(|p| ms(t - p.3) < PRESS_MS);
        self.scroll = exact;
        self.speed != 0.0 || !self.pull.is_empty() || self.covered.moving(t) || self.flip.is_some_and(|f| f.1.moving(t)) || waits
    }
    fn draw_item(&self, c: &mut Canvas, i: usize, (x, w): (f32, f32), k: &Theme, t: i64) {
        let p = &self.places[i];
        let y = p.y - self.scroll;
        let r = match &self.items[i] {
            Item::Heading(s) => {
                let s = fit(c, s, HEADING, w - 2.0 * GUTTER); // a name in it may be long
                c.text(&s, x + GUTTER, y + 26.0, HEADING, Align::Left, k.sub);
                return;
            }
            Item::Note(_) => return lines(c, &p.lines, x + GUTTER, y + 16.0, k.sub),
            Item::Tiles(tiles) => {
                for (n, tile) in tiles.iter().enumerate() {
                    draw_tile(c, tile, tile_place(n, x, y, w), k);
                }
                return;
            }
            Item::Thumbs(size, thumbs) => {
                for (n, thumb) in thumbs.iter().enumerate() {
                    self.draw_thumb(c, thumb, thumb_place(n, thumbs.len(), (x, y, w), *size), k);
                }
                return;
            }
            Item::Picture(p) => return self.draw_picture(c, p, Rect::around(x + w / 2.0, y + 8.0 + HEAD / 2.0, HEAD, HEAD), 0.0),
            Item::Row(r) => r,
        };
        draw_card(c, Rect::new(x, y, w, p.h), (p.first, p.last), k.chip);
        let right = x + w - GUTTER;
        let inner = x + indent(r);
        if !p.first {
            c.rect(Rect::new(inner, y, x + w - inner, 0.75), 0.0, k.line);
        }
        if !matches!(r.kind, Kind::Info | Kind::Bar(_) | Kind::Slide(..) | Kind::Field(..))
            && self.press.is_some_and(|(at, _, _, since)| at == i && ms(t - since) >= PRESS_MS)
        {
            c.rect(Rect::new(x, y, w, p.h).grow(-4.0), 12.0, fade(k.on, 0.1));
        }
        let center = y + p.h / 2.0;
        // a row with more than its title has the title at the top
        let alone = p.lines.is_empty() && !matches!(r.kind, Kind::Slide(..) | Kind::Bar(_));
        let middle = if alone { center } else { y + ROW / 2.0 - 2.0 };
        if let Some(p) = &r.picture {
            self.draw_picture(c, p, Rect::around(x + GUTTER + 15.0, center, 32.0, 32.0), 0.0);
        } else if let Some((i, color)) = r.icon {
            let tile = Rect::around(x + GUTTER + 15.0, if matches!(r.kind, Kind::Slide(..)) { middle } else { center }, 30.0, 30.0);
            c.rect(tile, 8.2, color.unwrap_or(k.sheet));
            c.icon(i, tile.center().0, tile.center().1, 20.0, if color.is_some() { WHITE } else { k.on });
        }
        if let Kind::Field(name, keys) = r.kind {
            return self.draw_text(c, name, &r.title, keys, Rect::new(inner - GUTTER, y, right - inner + 2.0 * GUTTER, p.h), k);
        }
        let color = match r.kind {
            Kind::Tap(_) => k.accent,
            Kind::Danger(_) => k.bad,
            _ => k.on,
        };
        c.text(&p.title, inner, middle, TITLE, Align::Left, color);
        lines(c, &p.lines, inner, middle + 20.5, k.sub);
        c.text(&p.value, right - side(&r.kind), middle, VALUE, Align::Right, k.sub);
        let track = if k.light() { [0.0, 0.0, 0.0, 0.2] } else { fade(WHITE, 0.17) };
        let knob = |c: &mut Canvas, x: f32, y: f32, size: f32, color: Color| {
            c.rect(Rect::around(x, y + 0.75, size + 1.5, size + 1.5), size, [0.0, 0.0, 0.0, 0.22]);
            c.rect(Rect::around(x, y, size, size), size / 2.0, color);
        };
        match &r.kind {
            Kind::Open(_) => c.icon(icon::CHEVRON_RIGHT, right - 6.0, center, 20.0, k.sub),
            Kind::Away(_) => c.icon(icon::ARROW_UP_RIGHT, right - 7.0, center, 19.0, k.sub),
            Kind::Choice(true, _) => c.icon(icon::CHECK, right - 8.0, center, 22.0, k.accent),
            Kind::Switch(on, _) => {
                let at = self.flip.filter(|f| f.0 == i).map_or(*on as u8 as f32, |f| f.1.value(t));
                let pill = Rect::around(right - 23.0, center, 46.0, 28.0);
                c.rect(pill, 14.0, track);
                c.rect(pill, 14.0, fade(k.accent, at));
                if k.light() {
                    c.ring(pill, 14.0, 1.0, [0.0, 0.0, 0.0, 0.3 * (1.0 - at)]); // a pale pill on a pale card needs an edge
                }
                // a white knob cannot be seen on an accent that is nearly white itself: there it has the color of text on the accent
                let on = if crate::theme::contrast(WHITE, k.accent) < 1.6 { k.on_accent } else { WHITE };
                knob(c, pill.x + 14.0 + 18.0 * at, center, 20.0, [0, 1, 2, 3].map(|n| WHITE[n] + (on[n] - WHITE[n]) * at));
            }
            Kind::Slide(at, _, _) => {
                let at = self.slide.filter(|s| s.0 == i).map_or(*at, |s| s.1);
                let line = slider(inner, right, y + p.h);
                let (end, middle) = (line.x + line.w * at, line.center().1);
                c.rect(Rect::new(line.x - 12.0, middle - 2.5, line.w + 24.0, 5.0), 2.5, track);
                c.rect(Rect::new(line.x - 12.0, middle - 2.5, line.w * at + 12.0, 5.0), 2.5, k.accent);
                knob(c, end, middle, 23.0, WHITE);
            }
            Kind::Bar(parts) => {
                let line = Rect::new(inner, y + p.h - 24.0, right - inner, 8.0);
                c.rect(line, 4.0, track);
                // from the last to the first, each from the left edge: only the outer ends are round then
                let mut end: f32 = parts.iter().map(|p| p.0).sum();
                for (part, color) in parts.iter().rev() {
                    c.rect(Rect { w: (line.w * end.min(1.0)).max(8.0), ..line }, 4.0, *color);
                    end -= part;
                }
            }
            _ => {}
        }
    }
    fn draw_picture(&self, c: &mut Canvas, p: &Picture, r: Rect, corner: f32) {
        if let Some(tex) = self.drawn.get(&p.name) {
            c.picture(tex, WHOLE, r, corner, WHITE);
        }
    }
    fn draw_thumb(&self, c: &mut Canvas, thumb: &Thumb<A>, r: Rect, k: &Theme) {
        c.rect(r, 12.0, k.chip);
        match &thumb.picture {
            Some(p) => self.draw_picture(c, p, r, 12.0),
            None => c.icon(thumb.icon, r.center().0, r.center().1, 24.0, k.sub),
        }
        let (width, color) = if thumb.chosen { (2.5, k.accent) } else { (1.0, k.line) };
        c.ring(r, 12.0, width, color);
        let name = fit(c, &thumb.name, medium(12.0), r.w + 6.0);
        c.text(&name, r.center().0, r.y + r.h + 13.0, medium(12.0), Align::Center, if thumb.chosen { k.on } else { k.sub });
    }
    /// A line to type into, inside of `r`.
    fn draw_text(&self, c: &mut Canvas, name: &str, hint: &str, keys: Keys, r: Rect, k: &Theme) {
        let (x, y, right) = (r.x + GUTTER, r.center().1, r.x + r.w - GUTTER);
        let none = Text::default();
        let text = self.texts.get(name).unwrap_or(&none);
        let focus = self.focus.as_ref().filter(|f| f.name == name);
        let secret = keys == Keys::Secret;
        let hide = |s: &str| if secret && !text.plain { "•".repeat(s.chars().count()) } else { s.to_owned() };
        let (all, more) = (hide(&text.said) + &hide(&text.open), c.width(&hide(&text.open), TITLE));
        let room = right - x - 30.0;
        if all.is_empty() {
            let hint = fit(c, hint, TITLE, room);
            c.text(&hint, x + if focus.is_some() { 4.0 } else { 0.0 }, y, TITLE, Align::Left, k.sub);
        }
        // the end of a long text stays in sight
        let ends = all.char_indices().map(|(i, _)| &all[i..]).find(|s| c.width(s, TITLE) <= room).unwrap_or("").to_owned();
        let end = x + c.text(&ends, x, y, TITLE, Align::Left, k.on);
        if let Some(f) = focus {
            let from = (end - more).max(x);
            c.rect(Rect::new(from, y + 11.0, end - from, 1.0), 0.0, k.sub);
            c.rect(Rect::new(end + 1.0, y - 10.0, 1.5, 20.0), 0.0, k.accent);
            if f.failed {
                c.text("The keyboard didn't open.", right - 30.0, y, SMALL, Align::Right, k.bad);
            }
        }
        if secret && !all.is_empty() {
            c.icon(if text.plain { icon::EYE_OFF } else { icon::EYE }, right - 10.0, y, 21.0, k.sub);
        } else if !all.is_empty() && focus.is_some() {
            c.icon(icon::X, right - 10.0, y, 19.0, k.sub);
        }
    }

    /// The row at this height of the screen.
    fn row_at(&self, y: f32) -> Option<usize> {
        let y = y + self.scroll;
        let i = self.places.partition_point(|p| p.y + p.h <= y);
        self.places.get(i).filter(|p| p.y <= y).map(|_| i)
    }
    fn kind(&self, i: usize) -> Option<&Kind<A>> {
        match self.items.get(i) {
            Some(Item::Row(r)) => Some(&r.kind),
            _ => None,
        }
    }
    /// Every touch, before its gesture: for what shows at once.
    pub fn touch(&mut self, t: &Touch) {
        match t.phase {
            Phase::Down => {
                // a finger that stops the scrolling presses nothing
                let moved = std::mem::take(&mut self.speed) != 0.0;
                let below = self.size.1 - self.covered.value(now()) - if self.search.is_some() { SEARCH } else { 0.0 };
                self.press = self.row_at(t.y).filter(|_| !moved && t.y < below).map(|i| (i, t.x, t.y, now()));
            }
            Phase::Cancel => self.press = None,
            _ => {}
        }
    }
    /// What a gesture means here. One that moves sideways belongs to the page stack unless `busy()` says so afterwards.
    pub fn gesture(&mut self, c: &Canvas, g: Gesture) -> Option<Event<A>> {
        let (left, w) = card(c.w);
        match g {
            Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) => {
                let field = search_place(c.w, c.h, self.covered.value(now()));
                if self.search.is_some() && y >= field.y - 6.0 {
                    return self.tap_field("search", Keys::Words, x > field.x + field.w - 46.0);
                }
                let Some((i, ..)) = self.press.take() else {
                    self.rest(); // beside everything
                    return None;
                };
                if let Some(Item::Tiles(tiles)) = self.items.get(i) {
                    let top = self.places[i].y - self.scroll;
                    let hit = tiles.iter().enumerate().find(|(n, _)| tile_place(*n, left, top, w).has(x, y));
                    return hit.map(|(_, t)| Event::Act(t.act.clone()));
                }
                if let Some(Item::Thumbs(size, thumbs)) = self.items.get(i) {
                    let at = (left, self.places[i].y - self.scroll, w);
                    // the name below counts as well
                    let below = |r: Rect| Rect { h: r.h + 24.0, ..r };
                    let hit = thumbs.iter().enumerate().find(|(n, _)| below(thumb_place(*n, thumbs.len(), at, *size)).has(x, y));
                    return hit.map(|(_, t)| Event::Act(t.act.clone()));
                }
                let Some(kind) = self.kind(i).cloned() else {
                    self.rest();
                    return None;
                };
                match kind {
                    Kind::Switch(on, act) => {
                        // it moves at once; the next rows tell whether it stays there
                        let mut a = Anim::at(on as u8 as f32);
                        a.go(!on as u8 as f32, 160.0, now());
                        self.flip = Some((i, a));
                        Some(Event::Act(act))
                    }
                    Kind::Tap(a) | Kind::Danger(a) | Kind::Open(a) | Kind::Away(a) | Kind::Choice(_, a) => {
                        self.rest();
                        Some(Event::Act(a))
                    }
                    Kind::Field(name, keys) => self.tap_field(name, keys, x > left + w - 46.0),
                    Kind::Slide(_, steps, a) => {
                        let line = self.line(i, c.w)?;
                        let at = step((x - line.x) / line.w, steps);
                        (y > line.y).then(|| self.let_go(i, at, a))
                    }
                    Kind::Info | Kind::Bar(..) => {
                        self.rest();
                        None
                    }
                }
            }
            Gesture::Drag { x, dx, dy, .. } => {
                if let (None, Some((i, _, py, _)), true) = (self.slide, self.press, dx.abs() > dy.abs()) {
                    let on = self.line(i, c.w).is_some_and(|l| py > l.y);
                    self.slide = on.then_some((i, -1.0)); // not there yet
                }
                self.press = None;
                let Some((i, was)) = self.slide else {
                    let most = self.most(self.covered.value(now()));
                    let from = self.pull.last().map_or(self.scroll, |p| p.1);
                    self.pull.push((now(), (from - dy).clamp(0.0, most)));
                    if self.pull.len() > 16 {
                        self.pull.remove(0);
                    }
                    return None;
                };
                let (line, Some(Kind::Slide(_, steps, a))) = (self.line(i, c.w)?, self.kind(i)) else { return None };
                let (at, a) = (step((x - line.x) / line.w, *steps), a.clone());
                self.slide = Some((i, at));
                (was != at).then_some(Event::Slide(a, at, false))
            }
            Gesture::Fling(_, vy) => {
                self.press = None;
                if let Some((i, at)) = self.slide.take() {
                    let Some(Kind::Slide(_, _, a)) = self.kind(i).cloned() else { return None };
                    return Some(self.let_go(i, at, a));
                }
                self.pull.clear(); // it glides on from where it is seen
                self.speed = if vy.abs() > 40.0 { vy } else { 0.0 };
                None
            }
            _ => None,
        }
    }
    /// The slider stays there until the new rows say where it is.
    fn let_go(&mut self, i: usize, at: f32, a: A) -> Event<A> {
        if let Some(Item::Row(Row { kind: Kind::Slide(is, ..), .. })) = self.items.get_mut(i) {
            *is = at;
        }
        Event::Slide(a, at, true)
    }
    fn tap_field(&mut self, name: &'static str, keys: Keys, at_end: bool) -> Option<Event<A>> {
        let text = self.texts.entry(name).or_default();
        if at_end && keys == Keys::Secret && !text.said.is_empty() {
            text.plain = !text.plain;
            return None;
        }
        match &self.focus {
            Some(f) if f.name == name => {
                if !at_end {
                    return None;
                }
                *text = Text::default();
                f.keyboard.text("");
                Some(Event::Typed(name))
            }
            _ => {
                self.focus = Some(Focus { name, keyboard: Keyboard::open(&text.said, keys), failed: false });
                None
            }
        }
    }
    /// Where the slider of this row is touched.
    fn line(&self, i: usize, w: f32) -> Option<Rect> {
        let (Some(Item::Row(r)), p, (x, width)) = (self.items.get(i), self.places.get(i)?, card(w)) else { return None };
        matches!(r.kind, Kind::Slide(..)).then(|| slider(x + indent(r), x + width - GUTTER, p.y + p.h - self.scroll))
    }
}

/// The button at the top left is there.
pub fn back_at(w: f32, x: f32, y: f32) -> bool {
    back_button(w).grow(12.0).has(x, y)
}
fn back_button(w: f32) -> Rect {
    let (x, y) = if wide(w) { (card(w).0 + 16.0, 34.0) } else { (30.0, 24.0) };
    Rect::around(x, y, 32.0, 32.0)
}
fn search_place(w: f32, h: f32, covered: f32) -> Rect {
    let (x, m) = card(w);
    Rect::new(x, h - covered - if covered > 0.0 { 56.0 } else { 64.0 }, m, 48.0)
}
fn lines(c: &mut Canvas, l: &[String], x: f32, y: f32, color: Color) {
    for (n, line) in l.iter().enumerate() {
        c.text(line, x, y + LINE * n as f32, SMALL, Align::Left, color);
    }
}
/// Only the outer corners of a card are round.
fn draw_card(c: &mut Canvas, r: Rect, (first, last): (bool, bool), color: Color) {
    if first && last {
        return c.rect(r, CORNER, color);
    }
    let (head, foot) = (if first { CORNER } else { 0.0 }, if last { CORNER } else { 0.0 });
    // a row reaches a unit under the next one: two soft edges that meet between pixels (while scrolling) would leave a
    // darker line across the card
    let under = if last { 0.0 } else { 1.0 };
    c.rect(Rect::new(r.x, r.y + head, r.w, r.h - head - foot + under), 0.0, color);
    let round = Rect { h: 2.0 * CORNER, ..r };
    if first {
        c.rect(round, CORNER, color);
    }
    if last {
        c.rect(Rect { y: r.y + r.h - 2.0 * CORNER, ..round }, CORNER, color);
    }
}
fn draw_tile<A>(c: &mut Canvas, tile: &Tile<A>, r: Rect, k: &Theme) {
    c.rect(r, 12.0, tile.back);
    let (width, color) = if tile.chosen { (2.5, k.accent) } else { (1.0, k.line) };
    c.ring(r, 12.0, width, color);
    // up to the dots; a name that is a little too long is written a size smaller before it is cut
    let room = r.w - 50.0;
    let style = if c.width(&tile.name, SMALL) > room { medium(12.0) } else { SMALL };
    let name = fit(c, &tile.name, style, room);
    c.text(&name, r.x + 12.0, r.center().1, style, Align::Left, tile.on);
    for (d, color) in tile.dots.iter().enumerate() {
        c.rect(Rect::around(r.x + r.w - 32.0 + 10.0 * d as f32, r.center().1, 7.0, 7.0), 3.5, *color);
    }
}
fn step(at: f32, steps: u32) -> f32 {
    let at = at.clamp(0.0, 1.0);
    match steps {
        0 | 1 => at,
        n => (at * (n - 1) as f32).round() / (n - 1) as f32,
    }
}
fn slider(left: f32, right: f32, bottom: f32) -> Rect {
    Rect::new(left + 12.0, bottom - 46.0, right - left - 24.0, 40.0)
}
fn tile_place(n: usize, x: f32, y: f32, w: f32) -> Rect {
    let each = (w - 8.0) / 2.0;
    Rect::new(x + (each + 8.0) * (n % 2) as f32, y + (TILE + 8.0) * (n / 2) as f32, each, TILE)
}
fn thumb_place(n: usize, of: usize, (x, y, w): (f32, f32, f32), size: (f32, f32)) -> Rect {
    let between = ((w - of as f32 * size.0) / (of.max(2) - 1) as f32).min(16.0);
    Rect::new(x + (size.0 + between) * n as f32, y, size.0, size.1)
}
/// Where the text of a row begins, from the left edge of its card.
fn indent<A>(r: &Row<A>) -> f32 {
    GUTTER + if r.icon.is_some() || r.picture.is_some() { 42.0 } else { 0.0 }
}
/// The width of what stands at the right end.
fn side<A>(k: &Kind<A>) -> f32 {
    match k {
        Kind::Open(_) | Kind::Away(_) => 20.0,
        Kind::Switch(..) => 58.0,
        Kind::Choice(..) => 30.0,
        _ => 0.0,
    }
}
/// The phone lies on its side.
pub fn wide(w: f32) -> bool {
    w > 500.0
}
/// Where a page begins, below the notch.
fn top(w: f32) -> f32 {
    if wide(w) {
        12.0
    } else {
        TOP
    }
}
/// Left edge and width of the cards.
pub fn card(w: f32) -> (f32, f32) {
    let m = (w - 2.0 * GUTTER).min(600.0);
    ((w - m) / 2.0, m)
}

/// The text, or as much of its beginning as fits.
pub fn fit(c: &mut Canvas, s: &str, style: Style, width: f32) -> String {
    if s.is_empty() || c.width(s, style) <= width {
        return s.into();
    }
    let all: Vec<char> = s.chars().collect();
    let short = |n: usize| all[..n].iter().collect::<String>().trim_end().to_owned() + "…";
    // halving: a long text would be measured once for every letter otherwise
    let (mut fits, mut not) = (0, all.len());
    while not - fits > 1 {
        let half = (fits + not) / 2;
        if c.width(&short(half), style) <= width {
            fits = half
        } else {
            not = half
        }
    }
    short(fits)
}
/// The lines of a text.
pub fn wrap(c: &mut Canvas, s: &str, style: Style, width: f32) -> Vec<String> {
    broken(s, |line| c.width(line, style) <= width)
}
fn broken(s: &str, mut fits: impl FnMut(&str) -> bool) -> Vec<String> {
    let mut lines = vec![];
    for part in s.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if line.is_empty() || fits(&longer) {
                line = longer
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()))
            }
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_and_steps() {
        let five = |s: &str| broken(s, |l| l.chars().count() <= 5);
        assert_eq!(five("ab cd ef\nsupercalifragilistic x"), ["ab cd", "ef", "supercalifragilistic", "x"]);
        assert_eq!(five(""), [""]);
        assert_eq!([step(0.4, 3), step(0.2, 3), step(0.3, 0), step(-1.0, 5), step(7.0, 2)], [0.5, 0.0, 0.3, 0.0, 1.0]);
    }
    #[test]
    fn rows_that_are_the_same_need_no_drawing() {
        let mut l = List::new("x");
        let rows = || vec![Item::from(Row::new("a", Kind::Switch(true, 1)))];
        assert!(l.set(rows()) && !l.set(rows()) && l.set(vec![]));
        l.set_text("a", "b");
        assert_eq!((l.text("a"), l.text("c")), ("b".into(), String::new()));
    }
}
