//! The photo editor: Crop, Adjust and Filters on the whole screen, with Undo, Redo, Hold to Compare and Reset. The
//! photo itself is never changed: Done keeps the edit in the shelf's list of edits, and every picture of the photo is
//! drawn with it from then on. It stays upright while the phone is turned.
use crate::days;
use crate::look::{self, medium, night, semi, BLACK};
use crate::pictures::Look;
use crate::shelf::Shelf;
use library::edits::{self, Edit, FILTERS, WHOLE};
use library::index::Item;
use library::load::{Job, Size};
use std::sync::Arc;
use ui::sys::now;
use ui::{fade, icon, Align, Canvas, Edited, Gesture, Gestures, Phase, Rect, Tex, Touch, WHITE};

/// How long "Back to the Original" offers Undo.
const UNDO_NS: i64 = 4_500_000_000;
/// From one round control of Adjust to the next, and from one degree of the straightening dial to the next.
const DIAL: f32 = 62.0;
const DEGREE: f32 = 6.2;
/// A filter's small picture, and from one to the next.
const FILTER: (f32, f32, f32) = (58.0, 72.0, 66.0);
const QUESTION: f32 = 172.0;
/// A finger this near a corner of the crop moves the corner.
const CORNER_REACH: f32 = 30.0;

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Crop,
    Adjust,
    Filters,
}
/// The shape of the crop: width / height in pixels, or None for any.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Free,
    Original,
    Square,
    FourThree,
    Wide,
}
const SHAPES: [(Shape, &str); 5] =
    [(Shape::Free, "Free"), (Shape::Original, "Original"), (Shape::Square, "Square"), (Shape::FourThree, "4:3"), (Shape::Wide, "16:9")];
const NAMES: [(&str, icon::Icon); 9] = [
    ("Auto", icon::WAND),
    ("Light", icon::BRIGHTNESS_HALF),
    ("Contrast", icon::CONTRAST),
    ("Highlights", icon::SUN_HIGH),
    ("Shadows", icon::SHADOW),
    ("Color", icon::DROPLET),
    ("Warmth", icon::TEMPERATURE),
    ("Tint", icon::COLOR_FILTER),
    ("Vignette", icon::VIGNETTE),
];

/// What the finger that is down holds.
#[derive(Clone, Copy, PartialEq)]
enum Grab {
    None,
    Compare,
    /// A row that scrolls sideways: 0 the controls of Adjust, 1 the shapes, 2 the filters.
    Row(usize),
    Slider,
    Dial,
    /// A corner of the crop: 0 top left, 1 top right, 2 bottom right, 3 bottom left.
    Corner(usize),
    Move,
}

/// What happens to the editor after this frame.
#[derive(PartialEq)]
pub enum After {
    Stays,
    /// It is closed; the edit was kept if it changed.
    Closed,
}

pub struct Editor {
    item: Arc<Item>,
    /// The picture of the photo without its edit.
    job: Job,
    /// Width / height of the original, upright; from the picture once it is there.
    aspect: f32,
    /// The edit when the editor opened, and every step since; Undo and Redo go along them.
    first: Edit,
    steps: Vec<Edit>,
    at: usize,
    /// While a finger changes it: shown, but a step only when the finger lifts.
    live: Option<Edit>,
    tool: Tool,
    /// The chosen control of Adjust, 1 to 8 (0 is Auto).
    dial: usize,
    shape: Shape,
    scroll: [f32; 3],
    grab: Grab,
    /// Where the finger went down, and the edit then.
    down: (f32, f32, Edit),
    gestures: Gestures,
    fingers: u32,
    /// Until when "Back to the Original" is shown.
    toast: i64,
    /// "Discard Changes?" is asked; its sheet, Discard and Keep Editing.
    asking: Option<[Rect; 3]>,
    /// What only the next frame can do, with the canvas: Auto, and Done.
    auto: bool,
    done: bool,
    /// A small copy of the picture, for the filters' pictures.
    small: Option<Tex>,
    /// Where the frame (the turned picture) was drawn while cropping, Reset, and Turn, Mirror and the shapes.
    frame: Rect,
    reset: Rect,
    crop_row: Vec<Rect>,
    screen: (f32, f32),
}

impl Editor {
    pub fn open(item: Arc<Item>, shelf: &Shelf) -> Editor {
        let first = shelf.edit_of(&item).unwrap_or_default();
        // the viewer has the picture already, if the photo is not edited
        let size = if first.is_original() { Size::Screen } else { Size::Plain };
        let aspect = if item.meta.height > 0 { item.meta.width as f32 / item.meta.height as f32 } else { 0.75 };
        Editor {
            job: (item.clone(), size),
            item,
            aspect,
            steps: vec![first.clone()],
            first,
            at: 0,
            live: None,
            tool: Tool::Adjust,
            dial: 1,
            shape: Shape::Original,
            scroll: [0.0; 3],
            grab: Grab::None,
            down: (0.0, 0.0, Edit::default()),
            gestures: Gestures::default(),
            fingers: 0,
            toast: 0,
            asking: None,
            auto: false,
            done: false,
            small: None,
            frame: Rect::new(0.0, 0.0, 1.0, 1.0),
            reset: Rect::new(0.0, 0.0, 0.0, 0.0),
            crop_row: vec![],
            screen: (387.0, 852.0),
        }
    }
    fn edit(&self) -> &Edit {
        self.live.as_ref().unwrap_or(&self.steps[self.at])
    }
    /// A new step, if it changes something.
    fn commit(&mut self, e: Edit) {
        self.live = None;
        if e != self.steps[self.at] {
            self.steps.truncate(self.at + 1);
            self.steps.push(e);
            self.at += 1;
        }
    }
    fn changed(&self) -> bool {
        *self.edit() != self.first
    }

    // ---------- where everything is, in units ----------

    /// Where the picture is shown.
    fn area(&self) -> Rect {
        let (w, h) = self.screen;
        let top = look::top(w) + 60.0;
        Rect::new(0.0, top, w, h - 312.0 - top)
    }
    fn undo_y(&self) -> f32 {
        self.screen.1 - 140.0
    }
    fn round(&self, i: usize) -> Rect {
        let y = self.undo_y();
        [Rect::new(16.0, y, 36.0, 36.0), Rect::new(60.0, y, 36.0, 36.0), Rect::new(self.screen.0 - 52.0, y, 36.0, 36.0)][i]
    }
    /// The eye and its words: held, it shows the original.
    fn compare_at(&self) -> Rect {
        Rect::new(self.screen.0 - 200.0, self.undo_y() - 4.0, 196.0, 44.0)
    }
    fn toast_at(&self) -> Rect {
        Rect::new(12.0, self.screen.1 - 152.0, self.screen.0 - 24.0, 56.0)
    }
    /// The middle of the slider's name; its track is 26 lower.
    fn slider_y(&self) -> f32 {
        self.screen.1 - if self.tool == Tool::Filters { 182.0 } else { 196.0 }
    }
    fn track(&self) -> (f32, f32) {
        (24.0, self.screen.0 - 24.0)
    }
    /// The band of a row that scrolls sideways.
    fn row_band(&self, row: usize) -> (f32, f32) {
        let h = self.screen.1;
        match row {
            0 => (h - 296.0, h - 220.0),
            1 => (h - 194.0, h - 154.0),
            _ => (h - 308.0, h - 206.0),
        }
    }
    /// The middle of the control `i` of Adjust.
    fn dial_x(&self, i: usize) -> f32 {
        36.0 + DIAL * i as f32 - self.scroll[0]
    }
    fn filter_x(&self, i: usize) -> f32 {
        16.0 + FILTER.2 * i as f32 - self.scroll[2]
    }
    /// Turn, Mirror and the shapes, from the left.
    fn crop_row(&self, c: &mut Canvas) -> Vec<Rect> {
        let y = self.screen.1 - 192.0;
        let mut x = 16.0 - self.scroll[1];
        let mut out = vec![];
        for _ in 0..2 {
            out.push(Rect::new(x, y, 36.0, 36.0));
            x += 44.0;
        }
        x += 4.0;
        for (_, word) in SHAPES {
            let w = c.width(word, semi(13.0)) + 26.0;
            out.push(Rect::new(x, y, w, 36.0));
            x += w + 6.0;
        }
        out
    }
    fn content(&self, row: usize, c: &mut Canvas) -> f32 {
        match row {
            0 => DIAL * NAMES.len() as f32 + 10.0,
            1 => self.crop_row(c).last().map_or(0.0, |r| r.x + r.w + 16.0 + self.scroll[1]),
            _ => FILTER.2 * (FILTERS.len() + 1) as f32 + 24.0,
        }
    }

    // ---------- drawing ----------

    pub fn draw(&mut self, c: &mut Canvas, shelf: &mut Shelf) -> (bool, After) {
        let t = now();
        self.screen = (c.w, c.h);
        c.rect(c.whole(), 0.0, BLACK);
        shelf.pics.want(self.job.clone());
        let plain = match shelf.pics.look(&self.job) {
            Look::Ready(tex, _) => Some(tex),
            _ => None,
        };
        if let Some(p) = plain {
            self.aspect = p.w as f32 / p.h as f32;
            if self.small.is_none() {
                // halved again and again: every step takes the mean of four pixels
                let mut s = c.copy(p, ui::WHOLE, (p.w / 2).max(1), (p.h / 2).max(1));
                while s.w > 256 {
                    s = c.copy(&s, ui::WHOLE, s.w / 2, (s.h / 2).max(1));
                }
                self.small = Some(s);
            }
        }
        if let (true, Some(small)) = (self.auto, &self.small) {
            self.auto = false;
            let tiny = c.copy(small, ui::WHOLE, 64, 64);
            let [light, contrast, color] = edits::auto(&c.pixels(&tiny));
            let mut e = self.edit().clone();
            (e.adjust[0], e.adjust[1], e.adjust[4]) = (light, contrast, color);
            self.commit(e);
        }
        if self.done {
            let e = self.edit().clone();
            if e != self.first {
                // the viewer shows it at once, drawn as here; the next time from the file
                let tex = plain.map(|p| {
                    let (w, h) = e.size(p.w as u32, p.h as u32);
                    c.copy_edited(p, e.corners(self.aspect, WHOLE), w as i32, h as i32, Some(edited(&e, WHOLE)))
                });
                if !shelf.set_edit(&self.item, e.clone()) {
                    self.done = false;
                    return (true, After::Stays);
                }
                if let Some(tex) = tex {
                    shelf.pics.put((self.item.clone(), Size::Screen), tex);
                }
            }
            return (true, After::Closed);
        }

        let comparing = self.grab == Grab::Compare;
        if let Some(p) = plain {
            if comparing {
                c.picture(p, ui::WHOLE, fitted(self.aspect, self.area()), 0.0, WHITE);
            } else if self.tool == Tool::Crop {
                self.draw_frame(c, p);
            } else {
                let e = self.edit();
                c.edited(p, e.corners(self.aspect, WHOLE), fitted(e.aspect(self.aspect), self.area()), 0.0, edited(e, WHOLE), WHITE);
            }
        }
        shelf.draw_status(c, 1.0);
        self.clamp_rows(c);
        self.draw_top(c, shelf);
        match self.tool {
            Tool::Adjust => self.draw_adjust(c),
            Tool::Crop => self.draw_crop(c),
            Tool::Filters => self.draw_filters(c),
        }
        if self.toast > t {
            shelf.wake_at(self.toast);
            let r = self.toast_at();
            c.rect(r, 20.0, night().chip);
            c.text("Back to the Original", r.x + 18.0, r.center().1, semi(15.0), Align::Left, night().on);
            look::chip(c, "Undo", r.x + r.w - 8.0, r.y + 8.0, true, (night().accent, night().on_accent));
        } else {
            self.draw_undo(c, comparing);
        }
        self.draw_bar(c);
        self.draw_question(c);
        (false, After::Stays)
    }
    fn draw_top(&mut self, c: &mut Canvas, shelf: &Shelf) {
        let w = c.w;
        look::round_button(c, night(), look::back(w), icon::X, 1.0);
        let (title, sub) = if self.tool == Tool::Crop {
            ("Crop".to_string(), "Drag the Corners".to_string())
        } else {
            let day = days::short(self.item.when.div_euclid(86_400), shelf.today());
            ("Edit".to_string(), format!("{day}, {}", days::clock(self.item.when)))
        };
        c.text(&title, 72.0, look::top(w) + 13.0, semi(16.0), Align::Left, night().on);
        c.text(&sub, 72.0, look::top(w) + 33.0, medium(13.0), Align::Left, night().sub);
        let word = if self.edit().is_original() { fade(night().on, 0.35) } else { night().on };
        self.reset = look::chip(c, "Reset", w - 16.0, look::top(w) + 2.0, true, (night().chip, word));
    }
    /// The turned picture whole, darker outside the crop, with the crop's lines and corners.
    fn draw_frame(&mut self, c: &mut Canvas, p: &Tex) {
        let e = self.edit().clone();
        let area = self.area();
        let f = fitted(e.frame_aspect(self.aspect), area.grow(-22.0));
        self.frame = f;
        let cr = e.crop;
        // the whole area, as points of the frame and of the edited picture
        let in_frame = |x: f32, y: f32| ((x - f.x) / f.w, (y - f.y) / f.h);
        let in_edit = |(fx, fy): (f32, f32)| ((fx - cr[0]) / (cr[2] - cr[0]), (fy - cr[1]) / (cr[3] - cr[1]));
        let corners = [(area.x, area.y), (area.x + area.w, area.y), (area.x + area.w, area.y + area.h), (area.x, area.y + area.h)];
        let part = corners.map(|(x, y)| {
            let (u, v) = e.source(self.aspect, in_frame(x, y));
            [u, v]
        });
        let (s0, t0) = in_edit(in_frame(area.x, area.y));
        let (s1, t1) = in_edit(in_frame(area.x + area.w, area.y + area.h));
        let dim = [0.38, 0.38, 0.38, 1.0];
        c.edited(p, part, area, 0.0, Edited { look: e.look(), within: [s0, t0, s1 - s0, t1 - t0] }, dim);
        let r = Rect::new(f.x + cr[0] * f.w, f.y + cr[1] * f.h, (cr[2] - cr[0]) * f.w, (cr[3] - cr[1]) * f.h);
        c.edited(p, e.corners(self.aspect, WHOLE), r, 0.0, edited(&e, WHOLE), WHITE);
        for k in [1.0 / 3.0, 2.0 / 3.0] {
            c.rect(Rect::new(r.x + r.w * k, r.y, 1.0, r.h), 0.0, fade(WHITE, 0.45));
            c.rect(Rect::new(r.x, r.y + r.h * k, r.w, 1.0), 0.0, fade(WHITE, 0.45));
        }
        c.ring(r.grow(1.5), 0.0, 1.5, fade(WHITE, 0.9));
        for (i, (x, y)) in rect_corners(r).into_iter().enumerate() {
            // an L along the two sides that meet there
            let (sx, sy) = ([1.0, -1.0, -1.0, 1.0][i], [1.0, 1.0, -1.0, -1.0][i]);
            let (hx, hy) = (if sx > 0.0 { x - 3.0 } else { x - 19.0 }, if sy > 0.0 { y - 3.0 } else { y });
            let (vx, vy) = (if sx > 0.0 { x - 3.0 } else { x }, if sy > 0.0 { y - 3.0 } else { y - 19.0 });
            c.rect(Rect::new(hx, hy, 22.0, 3.0), 0.0, night().on);
            c.rect(Rect::new(vx, vy, 3.0, 22.0), 0.0, night().on);
        }
    }
    fn draw_adjust(&mut self, c: &mut Canvas) {
        let y = self.screen.1 - 268.0;
        let look = self.edit().adjust;
        for (i, (word, i_con)) in NAMES.iter().enumerate() {
            let x = self.dial_x(i);
            if x < -40.0 || x > c.w + 40.0 {
                continue;
            }
            let chosen = i == self.dial;
            let r = Rect::around(x, y, 48.0, 48.0);
            c.rect(r, 24.0, if chosen { night().accent } else { night().chip });
            if i > 0 && !chosen && look[i - 1] != 0.0 {
                c.ring(r.grow(2.0), 26.0, 2.0, night().accent);
            }
            c.icon(*i_con, x, y, 22.0, if chosen { night().on_accent } else { night().on });
            c.text(word, x, y + 38.0, semi(12.0), Align::Center, if chosen { night().accent } else { night().sub });
        }
        if self.dial > 0 {
            let v = look[self.dial - 1];
            self.draw_slider(c, NAMES[self.dial].0, &signed(v), v, true);
        }
    }
    fn draw_slider(&mut self, c: &mut Canvas, name: &str, value: &str, k: f32, centered: bool) {
        let y = self.slider_y();
        let (a, b) = self.track();
        let mid = if centered { (a + b) / 2.0 } else { a };
        let at = mid + k * (b - mid);
        c.text(name, a, y, semi(14.0), Align::Left, night().on);
        c.text(value, b, y, semi(14.0), Align::Right, night().accent);
        c.rect(Rect::new(a, y + 24.0, b - a, 4.0), 2.0, fade(WHITE, 0.22));
        c.rect(Rect::new(mid.min(at), y + 24.0, (at - mid).abs(), 4.0), 0.0, night().accent);
        if centered {
            c.rect(Rect::new(mid - 1.0, y + 18.0, 2.0, 16.0), 0.0, night().sub);
        }
        c.rect(Rect::around(at, y + 26.0, 22.0, 22.0), 11.0, night().on);
    }
    fn draw_crop(&mut self, c: &mut Canvas) {
        let (w, h) = (c.w, c.h);
        let angle = self.edit().angle;
        let text = format!("{}°", signed_by(angle, 1.0, 1));
        c.text(&text, w / 2.0, h - 248.0, semi(14.0), Align::Center, night().accent);
        for d in -45..=45 {
            let x = w / 2.0 + (d as f32 - angle) * DEGREE;
            if !(16.0..w - 16.0).contains(&x) {
                continue;
            }
            let tall = if d % 5 == 0 { 14.0 } else { 8.0 };
            c.rect(Rect::new(x - 0.5, h - 212.0 - tall, 1.0, tall), 0.0, fade(night().on, if d == 0 { 0.9 } else { 0.4 }));
        }
        c.rect(Rect::new(w / 2.0 - 1.0, h - 234.0, 2.0, 26.0), 1.0, night().accent);
        let row = self.crop_row(c);
        self.crop_row.clone_from(&row);
        for (i, r) in row.iter().enumerate() {
            if i < 2 {
                look::round_button(c, night(), *r, [icon::ROTATE_CLOCKWISE, icon::FLIP_HORIZONTAL][i], 1.0);
                continue;
            }
            let (shape, word) = SHAPES[i - 2];
            let on = shape == self.shape;
            c.rect(*r, 18.0, if on { night().accent } else { night().chip });
            c.text(word, r.center().0, r.center().1, semi(13.0), Align::Center, if on { night().on_accent } else { night().on });
        }
    }
    fn draw_filters(&mut self, c: &mut Canvas) {
        let top = self.screen.1 - 306.0;
        let e = self.edit().clone();
        let chosen = e.filter.map_or(0, |f| f.0 + 1);
        for i in 0..=FILTERS.len() {
            let x = self.filter_x(i);
            if x < -FILTER.0 || x > c.w {
                continue;
            }
            let r = Rect::new(x, top, FILTER.0, FILTER.1);
            c.rect(r, 8.0, night().chip);
            if let Some(s) = &self.small {
                let f = Edit { filter: (i > 0).then(|| (i - 1, e.filter.map_or(0.8, |f| f.1))), ..e.clone() };
                // the middle of the edited picture, in the small picture's shape
                let (ea, ta) = (f.aspect(self.aspect), FILTER.0 / FILTER.1);
                let part = if ea > ta {
                    [0.5 - ta / ea / 2.0, 0.0, 0.5 + ta / ea / 2.0, 1.0]
                } else {
                    [0.0, 0.5 - ea / ta / 2.0, 1.0, 0.5 + ea / ta / 2.0]
                };
                c.edited(s, f.corners(self.aspect, part), r, 8.0, edited(&f, part), WHITE);
            }
            if i == chosen {
                c.ring(r.grow(2.0), 10.0, 2.0, night().accent);
            }
            let word = if i == 0 { "Original".to_string() } else { title(FILTERS[i - 1].0) };
            c.text(
                &word,
                x + FILTER.0 / 2.0,
                top + 88.0,
                semi(12.0),
                Align::Center,
                if i == chosen { night().accent } else { night().sub },
            );
        }
        if let Some((_, k)) = e.filter {
            self.draw_slider(c, "Strength", &format!("{}", (k * 100.0).round()), k, false);
        }
    }
    fn draw_undo(&mut self, c: &mut Canvas, comparing: bool) {
        let can = [self.at > 0, self.at + 1 < self.steps.len()];
        for (i, i_con) in [icon::ARROW_BACK_UP, icon::ARROW_FORWARD_UP].into_iter().enumerate() {
            let (r, color) = (self.round(i), if can[i] { night().on } else { fade(night().on, 0.35) });
            c.rect(r, 18.0, fade(night().chip, 0.8));
            c.icon(i_con, r.center().0, r.center().1, 20.0, color);
        }
        let eye = self.round(2);
        c.rect(eye, 18.0, if comparing { night().accent } else { fade(night().chip, 0.8) });
        c.icon(icon::EYE, eye.center().0, eye.center().1, 20.0, if comparing { night().on_accent } else { night().on });
        c.text("Hold to Compare", eye.x - 8.0, eye.center().1, medium(12.0), Align::Right, night().sub);
    }
    fn draw_bar(&mut self, c: &mut Canvas) {
        let bar = look::bar(c.w, c.h);
        c.rect(bar, 24.0, night().bar());
        let items = [(icon::CROP, "Crop"), (icon::ADJUSTMENTS, "Adjust"), (icon::FILTERS, "Filters"), (icon::CHECK, "Done")];
        for (i, (i_con, word)) in items.into_iter().enumerate() {
            let r = look::action(bar, i, 4);
            let on = i < 3 && [Tool::Crop, Tool::Adjust, Tool::Filters][i] == self.tool;
            let color = if i == 3 {
                c.rect(Rect::new(r.x + 4.0, r.y, r.w - 8.0, 56.0), 18.0, night().accent);
                night().on_accent
            } else if on {
                c.rect(Rect::new(r.x + 4.0, r.y, r.w - 8.0, 56.0), 18.0, night().chip);
                night().accent
            } else {
                night().on
            };
            c.icon(i_con, r.center().0, r.y + 20.0, 22.0, color);
            c.text(word, r.center().0, r.y + 42.0, semi(12.0), Align::Center, color);
        }
    }
    fn draw_question(&mut self, c: &mut Canvas) {
        if self.asking.is_none() {
            return;
        }
        let l = night();
        c.rect(c.whole(), 0.0, [0.0, 0.0, 0.0, 0.5]);
        let (left, w) = look::middle(c.w);
        let top = c.h - QUESTION;
        let sheet = Rect::new(left, top, w, c.h);
        c.rect(sheet, 24.0, l.sheet);
        c.text("Discard Changes?", left + 18.0, top + 37.0, semi(19.0), Align::Left, l.on);
        c.text("The photo stays as it was.", left + 18.0, top + 68.0, medium(15.0), Align::Left, l.sub);
        let yes = look::chip(c, "Discard", left + w - 18.0, top + QUESTION - 70.0, true, (l.chip, l.bad));
        let no = look::chip(c, "Keep Editing", yes.x - 8.0, top + QUESTION - 70.0, true, (l.chip, l.on));
        self.asking = Some([sheet, yes, no]);
    }

    // ---------- fingers ----------

    pub fn touch(&mut self, t: &Touch) {
        match t.phase {
            Phase::Down => {
                self.fingers += 1;
                if self.fingers == 1 {
                    self.grab = self.grab_at(t.x, t.y);
                    self.down = (t.x, t.y, self.edit().clone());
                }
            }
            Phase::Up | Phase::Cancel => {
                self.fingers = self.fingers.saturating_sub(1);
                if self.fingers == 0 {
                    if let Some(e) = self.live.take() {
                        self.commit(e);
                    }
                    self.grab = Grab::None;
                }
            }
            Phase::Move => {}
        }
        let Some(g) = self.gestures.touch(t) else { return };
        match g {
            Gesture::Tap(x, y) => self.tapped(x, y),
            Gesture::DoubleTap(_, y) if self.on_slider(y) && self.tool == Tool::Adjust && self.dial > 0 => {
                let mut e = self.edit().clone();
                e.adjust[self.dial - 1] = 0.0;
                self.commit(e);
            }
            Gesture::DoubleTap(x, y) => self.tapped(x, y),
            Gesture::Drag { x, y, .. } if self.fingers == 1 => self.dragged(x - self.down.0, y - self.down.1),
            _ => {}
        }
    }
    fn on_slider(&self, y: f32) -> bool {
        let s = self.slider_y();
        (s - 12.0..s + 44.0).contains(&y) && (self.tool != Tool::Filters || self.edit().filter.is_some())
    }
    fn grab_at(&self, x: f32, y: f32) -> Grab {
        if self.asking.is_some() {
            return Grab::None;
        }
        if self.compare_at().has(x, y) && self.toast <= now() {
            return Grab::Compare;
        }
        let band = |row: usize| (self.row_band(row).0..self.row_band(row).1).contains(&y);
        match self.tool {
            Tool::Adjust if band(0) => Grab::Row(0),
            Tool::Adjust if self.on_slider(y) && self.dial > 0 => Grab::Slider,
            Tool::Filters if band(2) => Grab::Row(2),
            Tool::Filters if self.on_slider(y) => Grab::Slider,
            Tool::Crop if band(1) => Grab::Row(1),
            Tool::Crop if (self.screen.1 - 262.0..self.screen.1 - 200.0).contains(&y) => Grab::Dial,
            Tool::Crop if self.area().has(x, y) => {
                let f = self.frame;
                let cr = self.edit().crop;
                let r = Rect::new(f.x + cr[0] * f.w, f.y + cr[1] * f.h, (cr[2] - cr[0]) * f.w, (cr[3] - cr[1]) * f.h);
                let near = rect_corners(r).iter().position(|(cx, cy)| (cx - x).hypot(cy - y) < CORNER_REACH);
                match near {
                    Some(i) => Grab::Corner(i),
                    None if r.has(x, y) => Grab::Move,
                    None => Grab::None,
                }
            }
            _ => Grab::None,
        }
    }
    /// The finger has moved by `dx`, `dy` since it went down.
    fn dragged(&mut self, dx: f32, dy: f32) {
        let start = self.down.2.clone();
        let mut e = start.clone();
        let (a, b) = self.track();
        match self.grab {
            Grab::Row(row) => {
                // the row follows the finger step by step: the next step counts from here
                self.scroll[row] = (self.scroll[row] - dx).max(0.0);
                self.down.0 += dx;
                return;
            }
            Grab::Slider if self.tool == Tool::Adjust => {
                let i = self.dial - 1;
                e.adjust[i] = ((start.adjust[i] + dx / ((b - a) / 2.0)).clamp(-1.0, 1.0) * 100.0).round() / 100.0;
            }
            Grab::Slider => {
                if let Some((f, k)) = start.filter {
                    e.filter = Some((f, ((k + dx / (b - a)).clamp(0.0, 1.0) * 100.0).round() / 100.0));
                }
            }
            Grab::Dial => {
                let angle = ((start.angle - dx / DEGREE).clamp(-45.0, 45.0) * 10.0).round() / 10.0;
                let turned = Edit { angle, ..start.clone() };
                e.crop = turned.shrink(self.aspect, start.crop);
                e.angle = angle;
            }
            Grab::Corner(i) => {
                let (fx, fy) = (dx / self.frame.w, dy / self.frame.h);
                let c = start.crop;
                // the opposite corner stays
                let (ax, ay) = (if i == 0 || i == 3 { c[2] } else { c[0] }, if i < 2 { c[3] } else { c[1] });
                let (px, py) = (if i == 0 || i == 3 { c[0] } else { c[2] } + fx, if i < 2 { c[1] } else { c[3] } + fy);
                let (sx, sy) = (if px < ax { -1.0 } else { 1.0 }, if py < ay { -1.0 } else { 1.0 });
                let mut cw = (px - ax).abs().clamp(0.05, 1.0);
                let mut ch = (py - ay).abs().clamp(0.05, 1.0);
                if let Some(r) = self.ratio(&start) {
                    let fa = start.frame_aspect(self.aspect);
                    // the side that moved more leads
                    if cw * fa / ch > r {
                        ch = cw * fa / r;
                    } else {
                        cw = ch * r / fa;
                    }
                }
                let (x2, y2) = (ax + sx * cw, ay + sy * ch);
                let wanted = [ax.min(x2), ay.min(y2), ax.max(x2), ay.max(y2)];
                let ok = self.live.as_ref().map_or(c, |l| l.crop);
                e.crop = start.fit(self.aspect, ok, wanted);
            }
            Grab::Move => {
                let c = start.crop;
                let (fx, fy) = (dx / self.frame.w, dy / self.frame.h);
                let wanted = [c[0] + fx, c[1] + fy, c[2] + fx, c[3] + fy];
                let ok = self.live.as_ref().map_or(c, |l| l.crop);
                e.crop = start.fit(self.aspect, ok, wanted);
            }
            Grab::None | Grab::Compare => return,
        }
        self.live = Some(e);
    }
    /// Width / height in pixels of the chosen shape, for this edit.
    fn ratio(&self, e: &Edit) -> Option<f32> {
        let c = e.crop;
        let now = (c[2] - c[0]) * e.frame_aspect(self.aspect) / (c[3] - c[1]);
        let lying = |r: f32| if now >= 1.0 { r } else { 1.0 / r };
        match self.shape {
            Shape::Free => None,
            Shape::Original => Some(e.frame_aspect(self.aspect)),
            Shape::Square => Some(1.0),
            Shape::FourThree => Some(lying(4.0 / 3.0)),
            Shape::Wide => Some(lying(16.0 / 9.0)),
        }
    }
    fn tapped(&mut self, x: f32, y: f32) {
        let hit = |r: Rect| r.grow(4.0).has(x, y);
        if let Some([sheet, yes, no]) = self.asking {
            if hit(yes) {
                self.steps = vec![self.first.clone()];
                self.at = 0;
                self.done = true;
            } else if hit(no) || !sheet.has(x, y) {
                self.asking = None;
            }
            return;
        }
        let (w, h) = self.screen;
        if self.toast > now() && hit(self.toast_at()) {
            if x > self.toast_at().x + self.toast_at().w - 105.0 {
                self.toast = 0;
                self.at = self.at.saturating_sub(1);
            }
            return;
        }
        if look::back(w).grow(6.0).has(x, y) {
            if self.changed() {
                self.asking = Some([Rect::new(0.0, 0.0, 0.0, 0.0); 3]);
            } else {
                self.done = true;
            }
            return;
        }
        if hit(self.reset) {
            if !self.edit().is_original() {
                self.commit(Edit::default());
                self.shape = Shape::Original;
                self.toast = now() + UNDO_NS;
            }
            return;
        }
        if let Some(i) = look::action_at(look::bar(w, h), 4, x, y) {
            match i {
                0 => self.tool = Tool::Crop,
                1 => self.tool = Tool::Adjust,
                2 => self.tool = Tool::Filters,
                _ => self.done = true,
            }
            return;
        }
        if hit(self.round(0)) {
            self.at = self.at.saturating_sub(1);
            return;
        }
        if hit(self.round(1)) {
            self.at = (self.at + 1).min(self.steps.len() - 1);
            return;
        }
        let band = |row: usize| (self.row_band(row).0..self.row_band(row).1).contains(&y);
        match self.tool {
            Tool::Adjust if band(0) => {
                let i = ((x + self.scroll[0] - 36.0) / DIAL).round();
                if (0.0..NAMES.len() as f32).contains(&i) {
                    if i == 0.0 {
                        self.auto = true;
                        self.dial = 1;
                    } else {
                        self.dial = i as usize;
                    }
                }
            }
            Tool::Filters if band(2) => {
                let i = ((x + self.scroll[2] - 16.0) / FILTER.2).floor();
                if (0.0..=FILTERS.len() as f32).contains(&i) {
                    let mut e = self.edit().clone();
                    e.filter = (i > 0.0).then(|| (i as usize - 1, e.filter.map_or(0.8, |f| f.1)));
                    self.commit(e);
                }
            }
            Tool::Crop if band(1) => {
                let Some(i) = self.crop_row.iter().position(|r| r.grow(3.0).has(x, y)) else { return };
                let e = self.edit().clone();
                match i {
                    0 => self.commit(e.turned()),
                    1 => self.commit(e.mirrored()),
                    _ => {
                        self.shape = SHAPES[i - 2].0;
                        if let Some(r) = self.ratio(&e) {
                            self.commit(Edit { crop: shaped(&e, self.aspect, r), ..e });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    /// The scroll of the rows stays inside what they hold.
    fn clamp_rows(&mut self, c: &mut Canvas) {
        for row in 0..3 {
            let most = (self.content(row, c) - c.w).max(0.0);
            self.scroll[row] = self.scroll[row].clamp(0.0, most);
        }
    }
}

/// The largest crop of shape `r` (width / height in pixels) in the middle of the edit's crop.
fn shaped(e: &Edit, aspect: f32, r: f32) -> [f32; 4] {
    let c = e.crop;
    let fa = e.frame_aspect(aspect);
    let (mut cw, mut ch) = (c[2] - c[0], c[3] - c[1]);
    if cw * fa / ch > r {
        cw = ch * r / fa;
    } else {
        ch = cw * fa / r;
    }
    let (mx, my) = ((c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0);
    [mx - cw / 2.0, my - ch / 2.0, mx + cw / 2.0, my + ch / 2.0]
}
/// Top left, top right, bottom right, bottom left.
fn rect_corners(r: Rect) -> [(f32, f32); 4] {
    [(r.x, r.y), (r.x + r.w, r.y), (r.x + r.w, r.y + r.h), (r.x, r.y + r.h)]
}
/// The largest place for a picture of this shape inside `area`.
fn fitted(aspect: f32, area: Rect) -> Rect {
    let (w, h) = if aspect > area.w / area.h { (area.w, area.w / aspect) } else { (area.h * aspect, area.h) };
    let (cx, cy) = area.center();
    Rect::around(cx, cy, w, h)
}
/// How the part `part` (0 to 1 of the edited picture) of an edit is drawn.
fn edited(e: &Edit, part: [f32; 4]) -> Edited {
    Edited { look: e.look(), within: [part[0], part[1], part[2] - part[0], part[3] - part[1]] }
}
/// -1 to 1 as -100 to +100.
fn signed(v: f32) -> String {
    signed_by(v, 100.0, 0)
}
fn signed_by(v: f32, k: f32, decimals: usize) -> String {
    let n = format!("{:.*}", decimals, (v * k).abs());
    match v * k {
        x if n.trim_start_matches(['0', '.']).is_empty() || x == 0.0 => "0".into(),
        x if x > 0.0 => format!("+{n}"),
        _ => format!("\u{2212}{n}"),
    }
}
/// "warm" as "Warm".
fn title(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_and_shapes() {
        assert_eq!((signed(0.2), signed(-0.15), signed(0.0), signed(0.001)), ("+20".into(), "\u{2212}15".into(), "0".into(), "0".into()));
        assert_eq!((signed_by(-2.5, 1.0, 1), title("noir")), ("\u{2212}2.5".into(), "Noir".into()));
        // a square in the middle of a lying 4:3 picture
        let s = shaped(&Edit::default(), 4.0 / 3.0, 1.0);
        assert!((s[2] - s[0] - 0.75).abs() < 1e-6 && s[1] == 0.0 && s[3] == 1.0, "{s:?}");
    }

    /// The editor's picture (graphics chip) and every other picture of the photo (processor) must look the same. The
    /// only test with a canvas here: there is one graphics context for the whole program.
    #[test]
    fn the_graphics_chip_draws_an_edit_as_the_processor_does() {
        struct Compare(Option<(u8, f32)>);
        impl ui::App for Compare {
            fn draw(&mut self, c: &mut Canvas) -> bool {
                let src = image::RgbaImage::from_fn(96, 64, |x, y| image::Rgba([(x * 2) as u8, (y * 3) as u8, (200 - x) as u8, 255]));
                let tex = Tex::rgba(96, 64, src.as_raw());
                let e = Edit {
                    crop: [0.1, 0.2, 0.9, 0.8],
                    angle: 5.0,
                    adjust: [0.3, 0.2, -0.2, 0.3, 0.25, 0.3, -0.2, 0.5],
                    ..Default::default()
                };
                let (w, h) = e.size(96, 64);
                let gpu = c.copy_edited(&tex, e.corners(1.5, WHOLE), w as i32, h as i32, Some(edited(&e, WHOLE)));
                let (gpu, cpu) = (c.pixels(&gpu), e.draw_whole(&src));
                let mut diffs = vec![];
                for y in 2..h - 2 {
                    for x in 2..w - 2 {
                        let at = ((y * w + x) * 4) as usize;
                        diffs.extend((0..3).map(|i| gpu[at + i].abs_diff(cpu.get_pixel(x, y).0[i])));
                    }
                }
                let mean = diffs.iter().map(|&d| d as f32).sum::<f32>() / diffs.len() as f32;
                self.0 = Some((diffs.into_iter().max().unwrap_or(255), mean));
                false
            }
            fn touch(&mut self, _: &Touch) {}
            fn done(&mut self) -> bool {
                self.0.is_some()
            }
        }
        let (worst, mean) = ui::offscreen((64, 64), |_| Compare(None)).unwrap().0.unwrap();
        assert!(worst <= 8 && mean < 1.5, "worst {worst}, mean {mean}");
    }
}
