//! Letters that Inter has not (Arabic, Hebrew, Thai, the scripts of India, Chinese and the rest) come from the phone's own
//! fonts. They are never bundled: each is opened only when a letter first needs it, and stays open.
use crate::sys::V;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, CString};
use std::ptr::null_mut;
use swash::text::{Codepoint, Script};
use swash::FontRef;

/// The number of the first of these fonts in `Canvas`: the ones before are Inter and the icons.
pub const FIRST: u8 = 4;

/// Best first, each by its full path. Never the phone maker's own fonts: nothing of theirs is used.
const FILES: [&str; 15] = [
    "/usr/share/fonts/dejavu/DejaVuSans.ttf", // the nearest to Inter; Arabic, Hebrew, Armenian, Georgian, Lao
    "/usr/share/fonts/umpush/Umpush-Light.otf", // Thai
    "/usr/share/fonts/lohit-devanagari/Lohit-Devanagari.ttf",
    "/usr/share/fonts/lohit-bengali/Lohit-Bengali.ttf",
    "/usr/share/fonts/lohit-gujarati/Lohit-Gujarati.ttf",
    "/usr/share/fonts/lohit-punjabi/Lohit-Punjabi.ttf",
    "/usr/share/fonts/lohit-kannada/Lohit-Kannada.ttf",
    "/usr/share/fonts/lohit-malayalam/Lohit-Malayalam.ttf",
    "/usr/share/fonts/lohit-tamil/Lohit-Tamil.ttf",
    "/usr/share/fonts/lohit-telugu/Lohit-Telugu.ttf",
    "/usr/share/fonts/amiri/amiri-regular.ttf", // what DejaVu lacks of Arabic and Persian
    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/notoemoji/NotoEmoji-Regular.ttf", // in one color: letters are drawn as masks
    "/usr/share/fonts/symbola/Symbola.ttf",
    "/usr/share/fonts/wqy-zenhei/wqy-zenhei.ttc", // Chinese, Japanese, Korean: the largest, so the last
];

extern "C" {
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn mmap(at: V, len: usize, prot: c_int, flags: c_int, fd: c_int, offset: i64) -> V;
}

#[derive(Default)]
pub struct Others {
    /// Those of `FILES` that were looked at, in order: the font, or None if it is not there.
    open: Vec<Option<FontRef<'static>>>,
    /// Which of them has a letter, if any does.
    has: HashMap<char, Option<u8>>,
}
impl Others {
    /// One that `with` has found.
    pub fn get(&self, i: u8) -> FontRef<'static> {
        self.open[i as usize].expect("only fonts that were found get a number")
    }
    /// The first font that has the letter: `prefer` if it does, else the first in `FILES`.
    pub fn with(&mut self, c: char, prefer: Option<u8>) -> Option<u8> {
        if let Some(i) = prefer.filter(|&i| has(self.get(i), c)) {
            return Some(i);
        }
        if let Some(&i) = self.has.get(&c) {
            return i;
        }
        let mut found = None;
        for (i, path) in FILES.iter().enumerate() {
            if i == self.open.len() {
                self.open.push(map(path));
            }
            if self.open[i].is_some_and(|f| has(f, c)) {
                found = Some(i as u8);
                break;
            }
        }
        self.has.insert(c, found);
        found
    }
}

pub fn has(f: FontRef, c: char) -> bool {
    f.charmap().map(c) != 0
}

/// The font in this file, mapped into memory for good: only what is read of it takes room. None if it is not there.
fn map(path: &str) -> Option<FontRef<'static>> {
    let len = std::fs::metadata(path).ok()?.len() as usize;
    let name = CString::new(path).ok()?;
    if len == 0 {
        return None;
    }
    // SAFETY: a path that ends in zero, read only (O_RDONLY, PROT_READ, MAP_PRIVATE); the mapping stays when the file is
    // closed
    let at = unsafe {
        let fd = open(name.as_ptr(), 0);
        if fd < 0 {
            return None;
        }
        let at = mmap(null_mut(), len, 1, 2, fd, 0);
        close(fd);
        at
    };
    if at as isize == -1 {
        return None;
    }
    // SAFETY: `len` bytes that are never unmapped; an update of the system replaces a font file rather than changing it
    let data: &'static [u8] = unsafe { std::slice::from_raw_parts(at as *const u8, len) };
    FontRef::from_index(data, 0)
}

/// The pieces of a text that are shaped each in one font, in the order of the text: where each begins, and its font
/// (`main`, or `FIRST` and on for those of `others`). Inter comes first. Spaces, punctuation and marks stay with the
/// letters before them while that font has them, so that a phrase in Arabic or Thai stays one piece; digits do not, or a
/// number in a piece from right to left would be turned around. A letter that no font has stays where it is.
pub fn pieces(s: &str, main: (u8, FontRef), others: &mut Others) -> Vec<(usize, u8)> {
    let mut out: Vec<(usize, u8)> = vec![];
    for (i, c) in s.char_indices() {
        let now = out.last().map(|p| p.1);
        let other = now.and_then(|f| f.checked_sub(FIRST));
        let neutral = matches!(c.script(), Script::Common | Script::Inherited | Script::Unknown) && !c.is_ascii_digit();
        let font = match other {
            Some(o) if neutral && has(others.get(o), c) => FIRST + o,
            _ if has(main.1, c) => main.0,
            _ => others.with(c, other).map_or(now.unwrap_or(main.0), |o| FIRST + o),
        };
        if now != Some(font) {
            out.push((i, font));
        }
    }
    out
}

/// The script that a piece is shaped as: that of its first letter that has one.
pub fn script(s: &str) -> Script {
    s.chars().map(|c| c.script()).find(|s| !matches!(s, Script::Common | Script::Inherited | Script::Unknown)).unwrap_or(Script::Latin)
}

/// Written from right to left: its first letter with a direction says so. Enough for a label in one direction; mixed
/// text is not reordered like the Unicode bidirectional algorithm would.
pub fn rtl(s: &str) -> bool {
    use swash::text::BidiClass::{AL, L, R};
    s.chars().map(|c| c.bidi_class()).find(|b| matches!(b, L | R | AL)).is_some_and(|b| b != L)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pieces_by_font() {
        let inter = FontRef::from_index(include_bytes!("../assets/Medium.ttf"), 0).unwrap();
        let icons = FontRef::from_index(include_bytes!("../assets/icons.ttf"), 0).unwrap();
        // the icon font stands in for one of the phone: it has letters that Inter has not, and no space
        let mut o = Others { open: vec![Some(icons)], has: HashMap::new() };
        let icon = crate::icon::CHECK.0;
        assert_eq!(pieces("Čeština Български Ελληνικά Tiếng Việt", (0, inter), &mut o), [(0, 0)]);
        let s = format!("ab{icon}{icon} c");
        assert_eq!(pieces(&s, (1, inter), &mut o), [(0, 1), (2, FIRST), (2 + 2 * icon.len_utf8(), 1)]);
        // nobody has it: it stays where it is
        assert_eq!(pieces("a\u{10fffd}", (0, inter), &mut o).len(), 1);
        assert!(rtl("(עברית)") && rtl("العربية 12") && !rtl("abc עברית") && !rtl("123"));
        assert_eq!((script("(ไทย"), script("12")), (Script::Thai, Script::Latin));
    }
}
