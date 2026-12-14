//! The colors of the theme that is chosen on the home screen. They are read when a window opens, when the home screen
//! changes them, and, should that message get lost, each time the window comes back to the front.
use crate::bus::{setting, Value};
use crate::gl::{fade, rgb, Color, WHITE};
use crate::sys::{lock, Lib, V};
use std::ffi::{c_char, c_int, CStr};
use std::ptr::null_mut;
use std::sync::{Mutex, Once};
use std::thread::JoinHandle;

/// All colors are opaque. Text (`on`, `sub`, `accent`, `bad`) can be read on `page`, `sheet`, `chip` and `bar()`, and
/// `on_accent` on `accent`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub page: Color,
    pub sheet: Color,
    pub chip: Color,
    pub line: Color,
    pub on: Color,
    /// Less important text.
    pub sub: Color,
    pub accent: Color,
    pub on_accent: Color,
    /// Deleting, and what went wrong.
    pub bad: Color,
}

/// Tokyo Night, as long as the home screen has not said anything.
const FIRST: Theme = Theme {
    page: rgb(0x16161E),
    sheet: rgb(0x1F202D),
    chip: rgb(0x32374F),
    line: rgb(0x3B4261),
    on: rgb(0xD5DCFA),
    sub: rgb(0xA7AED2),
    accent: rgb(0x7AA2F7),
    on_accent: rgb(0x16161E),
    bad: rgb(0xF7768E),
};
const BLACK: Color = [0.0, 0.0, 0.0, 1.0];
/// The least contrast of text.
const CONTRAST: f32 = 4.5;

struct Now {
    coming: Option<JoinHandle<Option<Theme>>>,
    /// None: the built-in one, which gets readable text like every other the first time it is asked for.
    theme: Option<Theme>,
}
static NOW: Mutex<Now> = Mutex::new(Now { coming: None, theme: None });

/// The theme in use. Waits a moment if it is being read, so that no frame has the wrong colors.
pub fn get() -> Theme {
    let mut now = lock(&NOW);
    if let Some(t) = now.coming.take() {
        now.theme = Some(t.join().ok().flatten().unwrap_or(FIRST).readable());
    }
    *now.theme.get_or_insert_with(|| FIRST.readable())
}
/// Uses these colors, a row of the home screen's themes as JSON, until the next change is read.
pub fn try_on(json: &str) {
    if let Some(t) = read(json) {
        *lock(&NOW) = Now { coming: None, theme: Some(t.readable()) };
        crate::wake();
    }
}
/// The same theme for pictures on black: always light text on dark.
pub fn on_black() -> Theme {
    get().on_black()
}
/// Reads the theme on a thread of its own and has the window drawn again.
pub(crate) fn load() {
    lock(&NOW).coming = Some(std::thread::spawn(|| {
        let theme = setting(&KEY.to_string_lossy());
        crate::wake();
        match theme {
            Ok(Value::None) => {} // none was chosen yet
            Ok(json) => match read(json.text()) {
                Some(t) => return Some(t),
                None => eprintln!("the theme's colors cannot be used"),
            },
            Err(e) => eprintln!("the theme: {e}"),
        }
        None
    }));
}

/// From now on a change is taken over at once, on one sleeping thread for the whole life of the program. It only has a
/// window that is open drawn again; a program without one just knows the colors for its next.
pub(crate) fn follow() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            if let Err(e) = listen() {
                eprintln!("the theme: {e}");
            }
        });
    });
}
unsafe extern "C" fn changed(_: V, _: *const c_char, _: V, _: *const c_char, _: V) {
    load();
}
/// dconf's own library knows how its service announces changes on the bus, so it listens for us.
fn listen() -> Result<(), String> {
    let lib = Lib::open(c"libdconf.so.1")?;
    let w = Watch::load(|n| lib.sym(n))?; // finds GLib's functions as well
                                          // SAFETY: the client belongs to this thread and its loop, which never end; `changed` has the signal's arguments
    unsafe {
        let context = (w.g_main_context_new)();
        (w.g_main_context_push_thread_default)(context); // the client sends its signals there
        let client = (w.dconf_client_new)();
        (w.g_signal_connect_data)(client, c"changed".as_ptr(), changed, null_mut(), null_mut(), 0);
        (w.dconf_client_watch_sync)(client, KEY.as_ptr());
        (w.g_main_loop_run)((w.g_main_loop_new)(context, 0));
    }
    Ok(())
}

const KEY: &CStr = c"/apps/phone-home/colors";
crate::api!(Watch {
    dconf_client_new() -> V;
    dconf_client_watch_sync(V, *const c_char);
    g_signal_connect_data(V, *const c_char, unsafe extern "C" fn(V, *const c_char, V, *const c_char, V), V, V, c_int) -> u64;
    g_main_context_new() -> V;
    g_main_context_push_thread_default(V);
    g_main_loop_new(V, c_int) -> V;
    g_main_loop_run(V);
});
/// One text of a flat JSON object. Colors have nothing to escape.
fn field<'a>(json: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("\"{name}\"");
    json.match_indices(&key).find_map(|(i, _)| {
        let value = json[i + key.len()..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        value.split_once('"').map(|v| v.0)
    })
}
/// #RRGGBB or #AARRGGBB
fn color(s: &str) -> Option<Color> {
    let hex = s.strip_prefix('#')?;
    let n = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some(rgb(n)),
        8 => Some(fade(rgb(n), (n >> 24) as f32 / 255.0)),
        _ => None,
    }
}
fn read(json: &str) -> Option<Theme> {
    let page = match field(json, "page")? {
        "" => FIRST.page, // the glass theme lies on the wallpaper
        c => color(c)?,
    };
    let get = |name| Some(over(color(field(json, name)?)?, page));
    Some(Theme {
        page,
        sheet: get("sheet")?,
        chip: get("chip")?,
        line: get("line")?,
        on: get("on")?,
        sub: get("sub")?,
        accent: get("accent")?,
        on_accent: get("onAccent")?,
        bad: get("bad")?,
    })
}

impl Theme {
    /// For bars above pictures, which shine through a little.
    pub fn bar(&self) -> Color {
        fade(self.sheet, 0.95)
    }
    /// Dark text on light pages.
    pub fn light(&self) -> bool {
        luminance(self.page) > luminance(self.on)
    }
    fn on_black(self) -> Theme {
        let dark = if self.light() { Theme { accent: self.accent, on_accent: self.on_accent, bad: self.bad, ..FIRST } } else { self };
        Theme { page: BLACK, ..dark }.readable()
    }
    /// Moves the text colors towards white or black, only as far as they need it.
    fn readable(self) -> Theme {
        let under = [self.page, self.sheet, self.chip, over(self.bar(), WHITE), over(self.bar(), BLACK)];
        let accent = clear(self.accent, &under);
        Theme {
            on: clear(self.on, &under),
            sub: clear(self.sub, &under),
            bad: clear(self.bad, &under),
            accent,
            on_accent: clear(self.on_accent, &[accent]),
            ..self
        }
    }
}
fn clear(c: Color, under: &[Color]) -> Color {
    let worst = |c: Color| under.iter().map(|u| contrast(c, *u)).fold(f32::MAX, f32::min);
    let to = if worst(WHITE) > worst(BLACK) { WHITE } else { BLACK };
    (0..=50).map(|i| over(fade(to, i as f32 / 50.0), c)).find(|c| worst(*c) >= CONTRAST).unwrap_or(to)
}
/// `top` with its own strength on the opaque `under`.
fn over(top: Color, under: Color) -> Color {
    let mix = |i: usize| under[i] + (top[i] - under[i]) * top[3];
    [mix(0), mix(1), mix(2), 1.0]
}
/// WCAG 2: relative luminance, and 1 (the same) to 21 (black on white).
fn luminance(c: Color) -> f32 {
    let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
}
pub(crate) fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything that is written with it can be read.
    fn check(name: &str, t: Theme) {
        for (what, c) in [("on", t.on), ("sub", t.sub), ("accent", t.accent), ("bad", t.bad)] {
            for (place, u) in [
                ("page", t.page),
                ("sheet", t.sheet),
                ("chip", t.chip),
                ("bar on white", over(t.bar(), WHITE)),
                ("bar on black", over(t.bar(), BLACK)),
            ] {
                assert!(contrast(c, u) >= CONTRAST, "{name}: {what} on {place} has {:.2}", contrast(c, u));
            }
        }
        assert!(contrast(t.on_accent, t.accent) >= CONTRAST, "{name}: text on the accent has {:.2}", contrast(t.on_accent, t.accent));
        for c in [t.page, t.sheet, t.chip, t.line, t.on, t.sub, t.accent, t.on_accent, t.bad] {
            assert!(c[3] == 1.0, "{name}: not opaque");
        }
    }
    #[test]
    fn the_first_theme() {
        assert!((contrast(WHITE, BLACK) - 21.0).abs() < 0.01 && contrast(WHITE, WHITE) == 1.0);
        check("first", FIRST.readable());
        check("first on black", FIRST.on_black());
    }
    #[test]
    fn what_cannot_be_used() {
        let good = r##"{"id":"on", "page" : "", "sheet":"#80ffffff","chip":"#000000","line":"#000000","on":"#FFFFFF","sub":"#FFFFFF","accent":"#FFFFFF","onAccent":"#000000","bad":"#FF0000","light":""}"##;
        let t = read(good).unwrap();
        assert_eq!((t.page, t.on, t.sheet), (FIRST.page, WHITE, over(fade(WHITE, 128.0 / 255.0), FIRST.page)));
        for bad in [
            "",
            "{}",
            "null",
            &good.replace("\"chip\"", "\"chap\""),
            &good.replace("#FF0000", "red"),
            &good.replace("#FF0000", "#FF00"),
            &good[..60],
        ] {
            assert!(read(bad).is_none(), "{bad}");
        }
    }
    /// The home screen's themes are built into the test, so it runs wherever the tests run, and cannot be built without them.
    #[test]
    fn all_themes_of_the_home_screen() {
        let js = include_str!("../../../home/qml/themes.js");
        let mut light = 0;
        let rows: Vec<&str> = js.lines().filter(|l| l.trim_start().starts_with("{ id:")).collect();
        for row in &rows {
            // the home screen writes the same as JSON, with the names in quotes
            let json = row.replace("{ ", "{ \"").replace(", ", ", \"").replace(": ", "\": ");
            let name = field(&json, "id").unwrap();
            let t = read(&json).unwrap_or_else(|| panic!("{name} cannot be read: {json}"));
            let (page, black) = (t.readable(), t.on_black());
            assert_eq!(page.light(), field(&json, "light") == Some("1"), "{name}");
            assert!(!black.light() && black.page == BLACK, "{name}");
            check(name, page);
            check(&format!("{name} on black"), black);
            light += page.light() as usize;
            let hex = |c: Color| c[..3].iter().map(|v| format!("{:02X}", (v * 255.0).round() as u8)).collect::<String>();
            let moved = |a: Color, b: Color| if hex(a) == hex(b) { "as it is".into() } else { format!("{} to {}", hex(a), hex(b)) };
            println!(
                "{name:18} page: accent {}, sub {}, bad {}, on accent {}",
                moved(t.accent, page.accent),
                moved(t.sub, page.sub),
                moved(t.bad, page.bad),
                moved(t.on_accent, page.on_accent)
            );
            println!(
                "{:18} black: accent {}, bad {}, on accent {}",
                "",
                moved(t.accent, black.accent),
                moved(t.bad, black.bad),
                moved(t.on_accent, black.on_accent)
            );
        }
        assert_eq!((rows.len(), light), (12, 3));
    }
}
