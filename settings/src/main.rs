//! Settings for Sailfish OS: every page talks to the phone's open services itself.
//!
//!   settings                   the settings of this phone
//!   --demo                     an invented phone, see demo.txt: nothing is read from or changed on the real one
//!   NAME                       begins with this page of pages.rs, such as Wifi: so the home screen starts it. While it runs the same is
//!                              asked over the bus, see `doors` in phone.rs
//!   --page NAME                the same, and an error if there is none
//!   sweep                      no window: presses the buttons of every page and says what happened, see sweep.rs
//!   check, --check             no window: says which page got its rows and which services did not answer, without any value
//!
//! In its sandbox only one word without a dash may follow the program: sailjail holds the command to the %u of the .desktop
//! file's Exec line, which takes no option, and refuses `--check` with nothing said unless it runs with `-o stdout`.
//!   --offscreen WxH            no window: draws in memory, for pictures on a computer
//!   --do STEPS                 fingers for tests, see shared/ui/src/script.rs; also `page Wifi`, `type search words`,
//!                              `theme nord` and `back`
//!   --log                      says what happens and when
//!   --for SECONDS              closes by itself
//!   --profile FILE             with the cargo feature `profile`: where the processor's time went
mod act;
mod app;
mod pages;
mod phone;
mod pictures;
mod sweep;
mod web;
mod words;

use app::Settings;
use pages::Page;
use phone::Phone;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Duration;
use ui::sys::{clock, leave, lock, ms, now};

static START: AtomicI64 = AtomicI64::new(0);
static LOG: AtomicBool = AtomicBool::new(false);
pub fn log(what: &str) {
    if LOG.load(Relaxed) {
        eprintln!("[{:7.1}] {what}", ms(now() - START.load(Relaxed)));
    }
}
/// What a service refused. A page shows the rest; this is for the log and for --check.
pub fn failed(what: &str) {
    log(what);
    lock(&FAILED).push(what.into());
}
static FAILED: Mutex<Vec<String>> = Mutex::new(vec![]);
/// What failed since the last time.
pub fn take_failed() -> Vec<String> {
    std::mem::take(&mut *lock(&FAILED))
}

/// How long the program has existed, in ns and in steps of 10 ms: loading it counts as well.
fn age() -> i64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let ticks = stat.rsplit(')').next().and_then(|s| s.split_whitespace().nth(19)).and_then(|t| t.parse::<i64>().ok());
    ticks.map_or(0, |t| (clock(7) - t * 10_000_000).max(0))
}

#[derive(Default)]
struct Options {
    demo: bool,
    check: bool,
    sweep: bool,
    page: Option<Page>,
    offscreen: Option<(i32, i32)>,
    until: Option<i64>,
    steps: String,
    profile: Option<PathBuf>,
}
fn options() -> Result<Options, String> {
    let mut o = Options::default();
    let mut a = std::env::args().skip(1);
    while let Some(k) = a.next() {
        let mut value = || a.next().ok_or(format!("{k} needs a value"));
        match k.as_str() {
            "--demo" => o.demo = true,
            "--check" | "check" => o.check = true,
            "sweep" => o.sweep = true,
            "--page" => o.page = Some(value().and_then(|v| Page::named(&v).ok_or(format!("there is no page {v}")))?),
            "--offscreen" => {
                let v = value()?;
                let size = v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                o.offscreen = Some(size.ok_or(format!("{v} is not like 1032x2272"))?);
            }
            "--for" => o.until = Some(value()?.parse::<i64>().map_err(|e| e.to_string())? * 1_000_000_000 + now()),
            "--do" => o.steps = value()?,
            "--profile" => o.profile = Some(value()?.into()),
            "--log" => LOG.store(true, Relaxed),
            name if !name.starts_with('-') => o.page = Page::named(name),
            _ => return Err(format!("{k}? See the top of src/main.rs")),
        }
    }
    Ok(o)
}

/// Which page gets its values from this phone. Only names of services are said, nothing that they answered.
fn check(p: &Phone) {
    for page in Page::plain() {
        take_failed();
        let t = now();
        let rows = page.rows(p, "").len();
        let bad = take_failed();
        println!("{} {page:?}: {rows} rows in {:.0} ms", if bad.is_empty() { "yes" } else { "NO " }, ms(now() - t));
        for b in bad {
            println!("      {b}");
        }
    }
}

fn main() {
    START.store(now() - age(), Relaxed);
    let stop = |code: i32, e: String| -> ! {
        eprintln!("{e}");
        leave(code)
    };
    let o = options().unwrap_or_else(|e| stop(2, e));
    log("the program runs");
    if o.profile.is_some() {
        ui::profile::start().unwrap_or_else(|e| stop(2, e));
    }
    let phone = if o.demo { Phone::demo() } else { Phone::Real };
    if o.check {
        check(&phone);
        leave(0);
    }
    if o.sweep {
        sweep::sweep(&phone);
        leave(0);
    }
    if let Some(t) = o.until {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_nanos((t - now()).max(0) as u64 + 1));
            ui::wake();
        });
    }
    if !o.steps.is_empty() || o.offscreen.is_some() {
        ui::held::pretend(0); // a test is the same however the phone lies
    }
    let settings = Settings::new(phone, o.page, ui::script::play(&o.steps), o.until);
    let app = match o.offscreen {
        Some(size) => ui::offscreen(size, |_| settings),
        None => ui::run("Settings", "sharan-settings", |_| {
            log("window ready");
            ui::held::in_sight(true);
            settings
        }),
    };
    drop(app.unwrap_or_else(|e| stop(1, format!("no window: {e}"))));
    if let Some(p) = &o.profile {
        ui::profile::finish(p).unwrap_or_else(|e| eprintln!("{}: {e}", p.display()));
    }
    let memory = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak = memory.lines().find(|l| l.starts_with("VmHWM")).map_or(String::new(), |l| l.split_whitespace().skip(1).collect());
    log(&format!("bye, at most {peak} of memory"));
    leave(0);
}
