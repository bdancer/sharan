//! How the phone is held, for an app that turns with it: the system's sensor, and the rotation lock in its settings.
//! On a thread that sleeps until the phone is turned, and stops the sensor while the app cannot be seen.
use crate::bus::{call, setting, Bus, Value, Who};
use crate::sys::lock;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, Once, PoisonError};
use std::time::Duration;

static TURNED: AtomicUsize = AtomicUsize::new(0);
static PRETENDED: AtomicBool = AtomicBool::new(false);
static IN_SIGHT: Mutex<bool> = Mutex::new(false);
static CHANGED: Condvar = Condvar::new();

/// Quarters clockwise that a window should be turned: 0, 1 (the phone's left side is up) or 3, never upside down.
pub fn turned() -> usize {
    TURNED.load(Relaxed)
}
/// For tests: as if the phone was held like this. The sensor has no say any more.
pub fn pretend(turned: usize) {
    PRETENDED.store(true, Relaxed);
    TURNED.store(turned, Relaxed);
}
/// The window can be seen from now on, or not any more.
pub fn in_sight(on: bool) {
    *lock(&IN_SIGHT) = on;
    CHANGED.notify_all();
    static ONCE: Once = Once::new();
    if on && !PRETENDED.load(Relaxed) {
        ONCE.call_once(|| {
            let body = || {
                if let Err(e) = follow() {
                    eprintln!("how the phone is held stays unknown: {e}");
                }
            };
            let _ = std::thread::Builder::new().name("held".into()).spawn(body);
            // the app stays upright without it
        });
    }
}
fn set(turned: usize) {
    if !PRETENDED.load(Relaxed) && TURNED.swap(turned, Relaxed) != turned {
        crate::wake();
    }
}

/// Calls the sensor service.
fn ask(who: (&str, &str), method: &str, kind: &str, text: &str) -> Result<Value, String> {
    call(&Who(Bus::System, "com.nokia.SensorService", who.0, who.1), method, kind, text)
}
fn follow() -> Result<(), String> {
    const MANAGER: (&str, &str) = ("/SensorManager", "local.SensorManager");
    const SENSOR: (&str, &str) = ("/SensorManager/orientationsensor", "local.OrientationSensor");
    ask(MANAGER, "loadPlugin", "(s)", "('orientationsensor',)")?;
    let session = ask(MANAGER, "requestSensor", "(sx)", &format!("('orientationsensor', {})", std::process::id()))?;
    let session = session.at(0).int().unwrap_or(-1) as i32;
    if session < 0 {
        return Err("the sensor service gave no session".into());
    }
    let mut news = UnixStream::connect("/run/sensord.sock").map_err(|e| format!("sensord.sock: {e}"))?;
    news.write_all(&session.to_ne_bytes()).map_err(|e| e.to_string())?;
    news.read_exact(&mut [0]).map_err(|e| e.to_string())?; // it says that it knows us
    let _ = news.set_read_timeout(Some(Duration::from_secs(2)));
    let mut held = turned();
    loop {
        drop(CHANGED.wait_while(lock(&IN_SIGHT), |on| !*on).unwrap_or_else(PoisonError::into_inner));
        ask(SENSOR, "start", "(i)", &format!("({session},)"))?;
        while *lock(&IN_SIGHT) {
            let mut b = [0; 4 + 16 * 8];
            match news.read(&mut b) {
                Ok(0) => return Err("the sensor service went away".into()),
                Ok(n) => held = newest(&b[..n]).unwrap_or(held),
                Err(_) => {} // nothing new for two seconds: only the lock may have changed
            }
            set(locked(setting("/lipstick/orientationLock").unwrap_or_default().text()).unwrap_or(held));
        }
        ask(SENSOR, "stop", "(i)", &format!("({session},)"))?;
    }
}
/// The newest of some readings: their number, then for each the time (8 bytes), what it is (4) and 4 unused.
fn newest(b: &[u8]) -> Option<usize> {
    let last = b.get(4..)?.chunks_exact(16).last()?;
    match last[8] {
        1 => Some(1), // the left side is up
        2 => Some(3),
        4 => Some(0),
        _ => None, // it lies flat or stands on its head: as it was
    }
}
/// What the phone's rotation lock asks for, unless it is off.
fn locked(setting: &str) -> Option<usize> {
    match setting {
        "portrait" | "portrait-inverted" => Some(0),
        "landscape" => Some(3),
        "landscape-inverted" => Some(1),
        _ => None, // "dynamic"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn newest_reading_counts() {
        let mut b = vec![2, 0, 0, 0];
        for what in [4, 1] {
            b.extend([[9; 8], [what, 0, 0, 0, 0, 0, 0, 0]].concat());
        }
        assert_eq!(newest(&b), Some(1));
        for other in [3, 5, 6] {
            b[4 + 16 + 8] = other; // upside down, or flat
            assert_eq!(newest(&b), None);
        }
        assert_eq!(newest(&b[..3]), None);
    }
    #[test]
    fn the_lock_wins() {
        assert_eq!(["dynamic", "", "portrait", "landscape-inverted"].map(locked), [None, None, Some(0), Some(1)]);
    }
}
