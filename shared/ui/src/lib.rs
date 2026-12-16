//! A window, a pen and fingers for a phone app: no toolkit, everything is drawn by the graphics chip.
//! An app implements `App` and hands itself to `run`.
pub mod anim;
pub mod bus;
mod fonts;
mod gl;
#[cfg(unix)]
pub mod held;
pub mod icon;
pub mod keyboard;
pub mod list;
#[cfg(feature = "profile")]
pub mod profile;
#[cfg(not(feature = "profile"))]
pub mod profile {
    //! Without the cargo feature `profile` there is nothing to see here.
    use std::path::Path;
    pub fn start() -> Result<(), String> {
        Err("built without the feature `profile`".into())
    }
    pub fn finish(_: &Path) -> Result<(), String> {
        Ok(())
    }
}
pub mod script;
pub mod stack;
pub mod sys;
pub mod theme;
pub mod touch;
mod value;
mod wl;

pub use bus::Value;
pub use gl::{cover, display, fade, rgb, Align, Canvas, Color, Edited, Part, Rect, Style, Tex, Upload, Weight, WHITE, WHOLE};
pub use touch::{Gesture, Gestures, Phase, Touch};

use std::ffi::c_int;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};

pub trait App {
    /// Draws the whole frame. `true` asks for the next one at once, because something is moving.
    fn draw(&mut self, c: &mut Canvas) -> bool;
    fn touch(&mut self, t: &Touch);
    /// A key of the phone went down or came up while the window was in front, by the kernel's number: 114 is Volume
    /// Down, 115 Volume Up. The phone keeps the volume keys to itself unless the app has asked it for them.
    fn key(&mut self, _code: u32, _down: bool) {}
    /// Quarters clockwise that the phone is turned away from upright, if the app wants to turn with it: 0, 1 (its left side
    /// is up) or 3. The canvas is wide then. Asked whenever the window wakes up.
    fn turned(&mut self) -> usize {
        0
    }
    /// The window went out of sight or came back.
    fn visible(&mut self, _on: bool) {}
    /// `true` closes the window.
    fn done(&mut self) -> bool {
        false
    }
}

static WAKE: AtomicI32 = AtomicI32::new(-1);
static SHOT: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);
static MEASURE: AtomicBool = AtomicBool::new(false);
static GPU: AtomicBool = AtomicBool::new(false);
static QUIT: AtomicBool = AtomicBool::new(false);
static FRAME: AtomicI64 = AtomicI64::new(0);

/// When the picture now drawn is to be seen, in ns of `sys::now`: one refresh of the screen (90 a second) after the last
/// one while things move, so that what moves takes even steps, however unevenly the pictures get drawn.
pub fn frame_time() -> i64 {
    match FRAME.load(Ordering::Relaxed) {
        0 => sys::now(),
        t => t,
    }
}
fn next_frame() {
    const PERIOD: i64 = 1_000_000_000 / 90;
    let (now, last) = (sys::now(), FRAME.load(Ordering::Relaxed));
    // after a rest it starts again from now; it never falls a refresh behind nor runs more ahead than the pictures on their way
    let t = if now - last > 3 * PERIOD { now } else { (last + PERIOD).clamp(now - PERIOD, now + 3 * PERIOD) };
    FRAME.store(t, Ordering::Relaxed);
}
extern "C" {
    fn eventfd(n: u32, flags: c_int) -> c_int;
    fn write(fd: c_int, p: *const u64, n: usize) -> isize;
    fn read(fd: c_int, p: *mut u64, n: usize) -> isize;
    fn signal(s: c_int, f: usize) -> usize;
    fn getrusage(who: c_int, out: *mut [i64; 18]) -> c_int;
}
/// Makes the window draw again. Any thread may call it.
pub fn wake() {
    // SAFETY: 8 bytes from a live number; without a window the file is -1, an error without effect
    unsafe { write(WAKE.load(Ordering::Relaxed), &1, 8) };
}
extern "C" fn on_signal(_: c_int) {
    QUIT.store(true, Ordering::Relaxed);
    wake();
}

/// Measures every frame from now on and prints the times when the window closes. With `gpu` each frame waits until the
/// graphics chip is done with it, so that its time can be seen; that makes them fewer.
pub fn measure(gpu: bool) {
    MEASURE.store(true, Ordering::Relaxed);
    GPU.store(gpu, Ordering::Relaxed);
}
/// Writes the frame that is drawn next to a file (PPM), exactly as the compositor gets it.
pub fn save_frame(to: std::path::PathBuf) {
    *sys::lock(&SHOT) = Some(to);
}
#[derive(Default)]
struct Times([Vec<f64>; 4]);
impl Times {
    fn print(mut self, shows: &[u32]) {
        let mut gaps: Vec<u32> = shows.windows(2).map(|w| w[1].wrapping_sub(w[0])).filter(|&g| g < 100).collect(); // longer ones are rests
        gaps.sort_unstable();
        let mean = gaps.iter().sum::<u32>() as f64 / gaps.len().max(1) as f64;
        eprintln!(
            "the screen showed something new {} times, every {mean:.1} ms while it moved, 1 in 100 over {} ms",
            shows.len(),
            gaps.get(gaps.len() * 99 / 100).unwrap_or(&0)
        );
        let frames = self.0[0].len();
        for (v, what) in self.0.iter_mut().zip(["collect a frame", "draw it (GPU)", "hand it over", "between frames"]) {
            v.sort_by(f64::total_cmp);
            let at = |k: f64| v.get((v.len() as f64 * k) as usize).copied().unwrap_or(0.0);
            eprintln!("{what:>16} {:5.2} ms, 1 in 100 over {:.2} ms, worst {:.2} ms", at(0.5), at(0.99), v.last().unwrap_or(&0.0));
        }
        // SAFETY: getrusage fills in 18 numbers
        let cpu = unsafe {
            let mut u = [0i64; 18];
            getrusage(0, &mut u);
            (u[0] + u[2]) as f64 * 1e3 + (u[1] + u[3]) as f64 / 1e3
        };
        let memory = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let memory = memory.lines().filter(|l| l.starts_with("VmHWM") || l.starts_with("RssAnon"));
        let memory: Vec<String> = memory.map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
        eprintln!("{frames} frames, processor time {cpu:.0} ms, {}", memory.join(", "));
    }
}

/// Opens a window, builds the app with `make` and runs until it is closed. The app comes back for its last duties.
pub fn run<A: App>(title: &str, app_id: &str, make: impl FnOnce(&mut Canvas) -> A) -> Result<A, String> {
    Ui::new()?.run(title, app_id, make)
}
/// Runs the app without a window, on a picture of `w` x `h` pixels in memory: for tests and pictures on a computer. It
/// sleeps as it would on the phone.
pub fn offscreen<A: App>((w, h): (i32, i32), make: impl FnOnce(&mut Canvas) -> A) -> Result<A, String> {
    /// The phone's screen shows 90 a second.
    const FRAME: i64 = 1_000_000_000 / 90;
    eventfd_once();
    let mut c = Canvas::offscreen(w, h)?;
    let mut app = make(&mut c);
    let (mut dirty, mut last, mut times) = (true, 0, Times::default());
    while !app.done() {
        let turned = app.turned();
        if turned != c.turned() {
            c.turn_to(turned);
            dirty = true;
        }
        let rest = last + FRAME - sys::now();
        if dirty && rest <= 0 {
            let since = std::mem::replace(&mut last, sys::now());
            let spins = c.spin();
            dirty = app.draw(&mut c) | spins;
            let drawn = sys::now();
            c.flush_frame();
            let shot = sys::lock(&SHOT).take();
            if let Some(to) = shot {
                std::fs::write(&to, c.ppm()).map_err(|e| format!("{}: {e}", to.display()))?;
            }
            let done = c.finish();
            if MEASURE.load(Ordering::Relaxed) {
                for (v, t) in times.0.iter_mut().zip([drawn - last, done - drawn, 0, last - since]) {
                    v.push(sys::ms(t));
                }
            }
            c.show()?;
            continue;
        }
        // nothing to draw: it sleeps until somebody says `wake`
        dirty |= slept(if dirty { (rest / 1_000_000 + 1) as c_int } else { -1 });
    }
    if MEASURE.load(Ordering::Relaxed) {
        times.print(&[]);
    }
    Ok(app)
}
fn eventfd_once() {
    if WAKE.load(Ordering::Relaxed) < 0 {
        // SAFETY: no conditions; close on exec, never block
        WAKE.store(unsafe { eventfd(0, 0o2004000) }, Ordering::Relaxed);
    }
}
/// Waits for `wake`, at most so many milliseconds. True: it came.
fn slept(ms: c_int) -> bool {
    let mut file = wl::PollFd(WAKE.load(Ordering::Relaxed), 1, 0);
    let mut n = 0;
    // SAFETY: one live PollFd, and 8 bytes into a live number
    unsafe { wl::poll(&mut file, 1, ms) > 0 && read(file.0, &mut n, 8) > 0 }
}

/// What every window needs, made once: the connection to the compositor and the graphics chip. A program that opens
/// its window later or more than once makes this early.
pub struct Ui {
    win: wl::Window,
    canvas: Canvas,
}
impl Ui {
    pub fn new() -> Result<Ui, String> {
        eventfd_once();
        let mut win = wl::Window::connect()?;
        let (w, h) = win.news().size;
        theme::follow();
        let canvas = Canvas::new(win.display, w, h)?;
        Ok(Ui { win, canvas })
    }
    /// Opens a window and runs the app until it is closed, see `run`.
    pub fn run<A: App>(&mut self, title: &str, app_id: &str, make: impl FnOnce(&mut Canvas) -> A) -> Result<A, String> {
        theme::load(); // meanwhile the window opens
        let on_end = |f: usize| {
            for s in [2, 15] {
                // SAFETY: the handler only stores a flag and writes to a file
                unsafe { signal(s, f) };
            }
        };
        on_end(on_signal as extern "C" fn(c_int) as usize);
        self.canvas.attach(self.win.open(title, app_id)?)?;
        let app = make(&mut self.canvas);
        let end = turn(&mut self.win, &mut self.canvas, app);
        self.canvas.detach();
        self.win.close();
        on_end(0); // without a window the program ends at once again
        end
    }
}
/// `true` once the system has asked the program to end.
pub fn quitting() -> bool {
    QUIT.load(Ordering::Relaxed)
}
fn turn<A: App>(win: &mut wl::Window, c: &mut Canvas, mut app: A) -> Result<A, String> {
    let (mut dirty, mut seen, mut asked) = (true, true, sys::now());
    let mut fingers = 0u32; // one bit for each on the screen
    let mut times = Times::default();
    // Frames on their way to the screen at the same time. With one, the compositor's answer comes too late for its next
    // round, and the screen (90 Hz) shows every second picture only; with two still about one in four is missed
    // (measured on the phone: a new picture every 13.9 ms, with three every 11.3). Each more is a picture more behind the finger.
    let most = std::env::var("UI_FRAMES").ok().and_then(|v| v.parse().ok()).filter(|n| (1..=3).contains(n)).unwrap_or(3);
    loop {
        // the compositor says it; a frame that is not shown for long says it too, as with the display off
        let late = win.news().hidden || win.news().flying > 0 && sys::ms(sys::now() - asked) > 900.0;
        if late == seen {
            seen = !late;
            if seen {
                theme::load();
            }
            app.visible(seen);
        }
        // a finger that is on the screen keeps its place
        let turned = app.turned();
        if turned != c.turned() && fingers == 0 {
            c.turn_to(turned);
            win.turned(turned);
            dirty = true;
        }
        if dirty && win.news().flying < most {
            let t = [sys::now(), asked];
            let spins = c.spin();
            next_frame();
            dirty = app.draw(c) | spins;
            win.ask_frame();
            asked = sys::now();
            c.flush_frame();
            let shot = sys::lock(&SHOT).take();
            if let Some(to) = shot {
                std::fs::write(&to, c.ppm()).map_err(|e| format!("{}: {e}", to.display()))?;
            }
            if MEASURE.load(Ordering::Relaxed) {
                let drawn = if GPU.load(Ordering::Relaxed) { c.finish() } else { sys::now() };
                c.show()?;
                for (v, t) in times.0.iter_mut().zip([asked - t[0], drawn - asked, sys::now() - drawn, asked - t[1]]) {
                    v.push(sys::ms(t));
                }
            } else {
                c.show()?;
            }
        }
        if app.done() || win.news().closed || QUIT.load(Ordering::Relaxed) {
            if MEASURE.load(Ordering::Relaxed) {
                times.print(&win.news().shows);
            }
            return Ok(app);
        }
        let sleep = match win.news().flying {
            n if dirty && seen && n < most => 0, // only what the compositor has said meanwhile, above all touches
            0 => -1,
            _ if seen => 1000,
            _ => -1,
        };
        win.wait(WAKE.load(Ordering::Relaxed), sleep)?;
        for t in std::mem::take(&mut win.news().touches) {
            match t.phase {
                Phase::Down => fingers |= 1 << t.id.clamp(0, 31),
                Phase::Up | Phase::Cancel => fingers &= !(1 << t.id.clamp(0, 31)),
                Phase::Move => {}
            }
            let (x, y) = c.touched(t.x, t.y);
            app.touch(&Touch { x, y, ..t });
            dirty = true;
        }
        for (code, down) in std::mem::take(&mut win.news().keys) {
            app.key(code, down);
            dirty = true;
        }
        let mut n = 0;
        // SAFETY: 8 bytes into a live number
        dirty |= unsafe { read(WAKE.load(Ordering::Relaxed), &mut n, 8) } > 0;
    }
}
