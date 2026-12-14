//! Pages on top of each other: a new one comes in from the right, and a finger pushes it out again. And the question that
//! comes up from below before something that matters.
use crate::anim::Anim;
use crate::list::{card, fit, medium, semi, wrap};
use crate::sys::now;
use crate::theme::get as theme;
use crate::{fade, Align, Canvas, Rect};

const MS: f32 = 260.0;

pub struct Stack<P> {
    pages: Vec<P>,
    /// How far the top page is out at the right: 0 is in its place, 1 is gone.
    out: Anim,
    /// A finger has it there.
    held: Option<f32>,
    leaving: bool,
}
impl<P> Stack<P> {
    pub fn new(first: P) -> Stack<P> {
        Stack { pages: vec![first], out: Anim::at(0.0), held: None, leaving: false }
    }
    /// The page that is used; one that is leaving does not count any more.
    pub fn top(&mut self) -> &mut P {
        let i = self.len() - 1;
        &mut self.pages[i]
    }
    pub fn len(&self) -> usize {
        self.pages.len() - self.leaving as usize
    }
    /// Never: the first page stays.
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn all(&mut self) -> &mut [P] {
        &mut self.pages
    }
    pub fn push(&mut self, p: P) {
        self.finish();
        self.pages.push(p);
        self.out = Anim::at(1.0);
        self.out.go(0.0, MS, now());
    }
    /// The top page goes; `false` if it is the only one.
    pub fn pop(&mut self) -> bool {
        self.finish();
        if self.pages.len() < 2 {
            return false;
        }
        let t = now();
        self.out = Anim::at(self.held.take().unwrap_or(self.out.value(t)));
        self.out.go(1.0, MS, t);
        self.leaving = true;
        true
    }
    fn finish(&mut self) {
        if std::mem::take(&mut self.leaving) {
            self.pages.pop();
            self.out = Anim::at(0.0);
        }
    }
    /// A finger moves the top page sideways by `dx` of the width.
    pub fn drag(&mut self, dx: f32) {
        if self.len() > 1 && !self.leaving {
            self.held = Some((self.held.unwrap_or(0.0) + dx).clamp(0.0, 1.0));
        }
    }
    pub fn held(&self) -> bool {
        self.held.is_some()
    }
    /// The finger left it with this speed, in widths per second. True: the page goes.
    pub fn let_go(&mut self, speed: f32) -> bool {
        let Some(at) = self.held else { return false };
        if speed > 0.8 || at > 0.45 && speed > -0.8 {
            return self.pop();
        }
        self.held = None;
        self.out = Anim::at(at);
        self.out.go(0.0, MS, now());
        false
    }
    /// Draws what can be seen: each page at its distance from the left. True: something is moving.
    pub fn draw(&mut self, c: &mut Canvas, mut page: impl FnMut(&mut Canvas, &mut P, f32) -> bool) -> bool {
        let t = now();
        let out = self.held.unwrap_or(self.out.value(t));
        let moving = self.held.is_none() && self.out.moving(t);
        if self.leaving && !moving {
            self.finish();
        }
        let n = self.pages.len();
        if n < 2 || out == 0.0 || self.out.to == 0.0 && !moving && self.held.is_none() {
            return page(c, &mut self.pages[n - 1], 0.0) | moving;
        }
        // the page below follows more slowly, in the shadow
        let w = c.whole().w;
        let mut more = page(c, &mut self.pages[n - 2], (out - 1.0) * w * 0.25);
        c.rect(c.whole(), 0.0, [0.0, 0.0, 0.0, 0.35 * (1.0 - out)]);
        more |= page(c, &mut self.pages[n - 1], out * w);
        more | moving
    }
}

/// A question with two answers.
pub struct Ask<A> {
    pub title: String,
    pub text: String,
    pub yes: String,
    /// It cannot be undone.
    pub bad: bool,
    pub act: A,
    up: Anim,
    buttons: [Rect; 2],
    sheet: Rect,
}
impl<A: Clone> Ask<A> {
    pub fn new(title: &str, text: &str, yes: &str, bad: bool, act: A) -> Ask<A> {
        let mut up = Anim::at(0.0);
        up.go(1.0, MS, now());
        let none = Rect::new(0.0, 0.0, 0.0, 0.0);
        Ask { title: title.into(), text: text.into(), yes: yes.into(), bad, act, up, buttons: [none; 2], sheet: none }
    }
    pub fn draw(&mut self, c: &mut Canvas) -> bool {
        let (t, k) = (now(), theme());
        let up = self.up.value(t);
        c.rect(c.whole(), 0.0, [0.0, 0.0, 0.0, 0.5 * up]);
        let (x, w) = card(c.w);
        let w = w.min(420.0);
        let x = if w < c.w - 60.0 { (c.w - w) / 2.0 } else { x };
        let lines = wrap(c, &self.text, medium(15.0), w - 44.0);
        let h = 126.0 + 20.0 * lines.len() as f32;
        let r = Rect::new(x, c.h - (h + 18.0) * up, w, h);
        c.rect(r, 24.0, k.sheet);
        let title = fit(c, &self.title, semi(18.0), w - 44.0); // the name of a device or an app may be long
        c.text(&title, r.x + 22.0, r.y + 33.0, semi(18.0), Align::Left, k.on);
        for (n, line) in lines.iter().enumerate() {
            c.text(line, r.x + 22.0, r.y + 61.0 + 20.0 * n as f32, medium(15.0), Align::Left, k.sub);
        }
        let each = (w - 44.0 - 8.0) / 2.0;
        let buttons =
            [("Cancel", k.chip, k.on), (&self.yes, if self.bad { k.bad } else { k.accent }, if self.bad { k.page } else { k.on_accent })];
        for (n, (word, back, on)) in buttons.into_iter().enumerate() {
            let b = Rect::new(r.x + 22.0 + (each + 8.0) * n as f32, r.y + h - 66.0, each, 46.0);
            c.rect(b, 23.0, fade(back, 1.0));
            c.text(word, b.center().0, b.center().1, semi(15.0), Align::Center, on);
            self.buttons[n] = b;
        }
        self.sheet = r;
        self.up.moving(t)
    }
    /// `None`: the tap meant nothing. Otherwise whether the answer is yes.
    pub fn tap(&self, x: f32, y: f32) -> Option<bool> {
        if self.buttons[1].has(x, y) {
            return Some(true);
        }
        (self.buttons[0].has(x, y) || !self.sheet.has(x, y)).then_some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_come_and_go() {
        let mut s = Stack::new(1);
        assert!(!s.pop() && *s.top() == 1);
        s.push(2);
        s.drag(0.2);
        assert!(s.held() && !s.let_go(0.0) && s.len() == 2);
        s.drag(0.6);
        assert!(s.let_go(0.0) && *s.top() == 1 && s.len() == 1);
        s.push(3); // while the other is still on its way out
        assert_eq!((s.all().to_vec(), s.len()), (vec![1, 3], 2));
        s.drag(0.1);
        assert!(s.let_go(2.0) && s.len() == 1);
        s.drag(0.5); // the first page cannot go
        assert!(!s.held() && !s.pop());
    }
}
