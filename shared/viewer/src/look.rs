//! Colors and the parts that appear on several pages, in units (387 across the upright screen). `w` and `h` are the
//! size of the canvas.
use ui::icon::Icon;
use ui::theme::Theme;
/// The colors of the pages, and those of the viewer, which is black in every theme.
pub use ui::theme::{get as theme, on_black as night};
use ui::{fade, Align, Canvas, Color, Rect, Style, Weight};

pub const BLACK: Color = [0.0, 0.0, 0.0, 1.0];
/// The phone lies on its side.
pub fn wide(w: f32) -> bool {
    w > 500.0
}
/// Nothing that can be read or pressed lies higher, but for the time and the battery: upright the notch ends at 24.75
/// and 16 units stay free below it.
pub fn top(w: f32) -> f32 {
    if wide(w) {
        28.0
    } else {
        44.0
    }
}
/// Left edge and width of what would be hard to reach or read over the whole width of a wide screen.
pub fn middle(w: f32) -> (f32, f32) {
    let m = w.min(480.0);
    ((w - m) / 2.0, m)
}

pub const fn semi(size: f32) -> Style {
    (size, Weight::Semibold)
}
pub const fn medium(size: f32) -> Style {
    (size, Weight::Medium)
}

/// The round button at the top left, for going back.
pub fn back(w: f32) -> Rect {
    Rect::new(16.0, top(w), 44.0, 44.0)
}
pub fn round_button(c: &mut Canvas, t: Theme, r: Rect, i: Icon, a: f32) {
    c.rect(r, r.h / 2.0, fade(t.chip, 0.8 * a));
    c.icon(i, r.center().0, r.center().1, 24.0, fade(t.on, a));
}
/// A button with a word in it. Its width follows the word; `right` is its right edge if `from_right`.
pub fn chip(c: &mut Canvas, word: &str, x: f32, y: f32, from_right: bool, color: (Color, Color)) -> Rect {
    let w = c.width(word, semi(14.0)) + 32.0;
    let r = Rect::new(if from_right { x - w } else { x }, y, w, 40.0);
    c.rect(r, 20.0, color.0);
    c.text(word, r.center().0, r.center().1, semi(14.0), Align::Center, color.1);
    r
}

/// Where the row of actions is: at the bottom.
pub fn bar(w: f32, h: f32) -> Rect {
    let (x, m) = middle(w);
    Rect::new(x + 12.0, h - 92.0, m - 24.0, 66.0)
}
/// The row of actions.
pub fn actions(c: &mut Canvas, t: Theme, list: &[(Icon, &str, Color)], bar: Rect, a: f32) {
    c.rect(bar, 24.0, fade(t.bar(), a));
    for (i, (icon, word, color)) in list.iter().enumerate() {
        let r = action(bar, i, list.len());
        c.icon(*icon, r.center().0, r.y + 20.0, 22.0, fade(*color, a));
        c.text(word, r.center().0, r.y + 42.0, semi(12.0), Align::Center, fade(*color, a));
    }
}
/// The place of the action `i` of `n`.
pub fn action(bar: Rect, i: usize, n: usize) -> Rect {
    let each = (bar.w - 10.0 - 4.0 * (n as f32 - 1.0)) / n as f32;
    Rect::new(bar.x + 5.0 + (each + 4.0) * i as f32, bar.y + 5.0, each, 56.0)
}
pub fn action_at(bar: Rect, n: usize, x: f32, y: f32) -> Option<usize> {
    (0..n).find(|&i| action(bar, i, n).grow(2.0).has(x, y))
}

/// The text, or as much of its beginning as fits.
pub fn fit(c: &mut Canvas, s: &str, style: Style, width: f32) -> String {
    if c.width(s, style) <= width {
        return s.into();
    }
    let mut short: Vec<char> = s.chars().collect();
    while short.pop().is_some() {
        let s: String = short.iter().collect::<String>().trim_end().to_owned() + "…";
        if c.width(&s, style) <= width {
            return s;
        }
    }
    String::new()
}
/// 10240 as 10,240
pub fn grouped(n: usize) -> String {
    let s = n.to_string();
    let parts: Vec<&str> = s.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
    parts.join(",")
}
/// "1 Photo", "2 Photos"
pub fn count(n: usize, one: &str) -> String {
    format!("{} {one}{}", grouped(n), if n == 1 { "" } else { "s" })
}
/// 75 seconds as 1:15
pub fn length(ms: i64) -> String {
    let s = (ms + 500) / 1000;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() {
        assert_eq!((count(1, "photo"), count(1_240, "photo")), ("1 photo".into(), "1,240 photos".into()));
        assert_eq!((length(0), length(75_400), length(3_723_000)), ("0:00".into(), "1:15".into(), "1:02:03".into()));
    }
    #[test]
    fn every_action_has_its_place() {
        for n in 4..6 {
            let hits: Vec<_> = (0..387).filter_map(|x| action_at(bar(387.0, 852.0), n, x as f32, 800.0)).collect();
            assert!(hits.is_sorted() && (0..n).all(|i| hits.iter().filter(|h| **h == i).count() > 60), "{hits:?}");
        }
    }
}
