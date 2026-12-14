//! Where the processor's time goes: samples of every thread while the program runs, written as a flame graph.
//! Only with the cargo feature `profile`. The phone has no perf, and the crates for it leave out the innermost
//! function on this processor, so a timer's signal notes the place and the frame pointers itself.
use std::collections::HashMap;
use std::ffi::{c_int, c_ulong, c_void, CStr};
use std::fmt::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const DEPTH: usize = 40;
/// Thread's name, then addresses from the inside out, 0 where it ends.
type Sample = ([u8; 16], [usize; DEPTH]);
const ROOM: usize = 60_000;
static NEXT: AtomicUsize = AtomicUsize::new(0);
static SAMPLES: AtomicUsize = AtomicUsize::new(0); // where the memory for them is

extern "C" {
    fn sigaction(s: c_int, new: *const SigAction, old: *mut SigAction) -> c_int;
    fn setitimer(which: c_int, new: *const [i64; 4], old: *mut [i64; 4]) -> c_int;
    fn prctl(what: c_int, name: *mut u8) -> c_int;
    fn getpid() -> c_int;
    fn process_vm_readv(pid: c_int, here: *const IoVec, n: c_ulong, there: *const IoVec, m: c_ulong, flags: c_ulong) -> isize;
}
#[repr(C)]
struct IoVec(*mut c_void, usize);
#[repr(C)]
struct SigAction {
    handler: extern "C" fn(c_int, *mut c_void, *const u8),
    mask: [u64; 16],
    flags: c_int,
    restorer: usize,
}

extern "C" fn sample(_: c_int, _: *mut c_void, context: *const u8) {
    let i = NEXT.fetch_add(1, Relaxed);
    if i >= ROOM {
        return;
    }
    // SAFETY: the kernel's ucontext on aarch64 has x29 at byte 416 and pc at 440; every sample has a slot of its own;
    // process_vm_readv answers with an error where a wrong address would crash; all of it may run in a signal handler
    unsafe {
        let slot = &mut *(SAMPLES.load(Relaxed) as *mut Sample).add(i);
        prctl(16, slot.0.as_mut_ptr());
        let mut frame = *(context.add(416) as *const usize);
        slot.1[0] = *(context.add(440) as *const usize);
        for place in &mut slot.1[1..] {
            let mut next = [0usize; 2]; // the caller's frame, and where it goes on
            let (here, there) = (IoVec(next.as_mut_ptr() as _, 16), IoVec(frame as _, 16));
            if process_vm_readv(getpid(), &here, 1, &there, 1, 0) != 16 || next[0] <= frame {
                *place = next[1];
                return;
            }
            (frame, *place) = (next[0], next[1]);
        }
    }
}

pub fn start() -> Result<(), String> {
    let room: &'static mut [Sample] = vec![([0u8; 16], [0usize; DEPTH]); ROOM].leak();
    SAMPLES.store(room.as_mut_ptr() as usize, Relaxed);
    let act = SigAction { handler: sample, mask: [0; 16], flags: 0x1000_0004, restorer: 0 }; // SA_RESTART, SA_SIGINFO
                                                                                             // SAFETY: SIGPROF after every ms of processor time (the kernel makes 4 of it); the handler is written for signals
    let e = unsafe { sigaction(27, &act, std::ptr::null_mut()) | setitimer(2, &[0, 1000, 0, 1000], std::ptr::null_mut()) };
    (e == 0).then_some(()).ok_or_else(|| "no timer".into())
}

/// Writes the flame graph to `svg` and prints where most samples ended.
pub fn finish(svg: &Path) -> Result<(), String> {
    // SAFETY: the timer is off first, so that nothing writes while we read; the memory was made in start()
    let samples = unsafe {
        setitimer(2, &[0; 4], std::ptr::null_mut());
        let n = NEXT.load(Relaxed).min(ROOM);
        match SAMPLES.load(Relaxed) {
            0 => return Err("not started".into()),
            at => std::slice::from_raw_parts(at as *const Sample, n),
        }
    };
    let libs = libraries();
    let mut known: HashMap<usize, Vec<String>> = HashMap::new();
    let mut stacks: Vec<(Vec<String>, usize)> = vec![];
    for (thread, places) in samples {
        let thread = CStr::from_bytes_until_nul(thread).map_or("?".into(), |t| t.to_string_lossy());
        let mut names = vec![thread.into_owned()];
        let used = places.iter().rposition(|&p| p != 0).map_or(0, |n| n + 1);
        for &p in places[..used].iter().rev() {
            names.extend_from_slice(known.entry(p).or_insert_with(|| name(p, &libs)));
        }
        names.dedup(); // a library without names shows as one box
        stacks.push((names, 1));
    }
    stacks.sort();
    stacks.dedup_by(|b, a| {
        let same = a.0 == b.0;
        a.1 += if same { b.1 } else { 0 };
        same
    });
    let total: usize = stacks.iter().map(|s| s.1).sum();
    for (what, pick) in [("by thread", 0), ("where it ended", usize::MAX)] {
        let mut sums: HashMap<&str, usize> = HashMap::new();
        for (names, n) in &stacks {
            *sums.entry(names.get(pick).or(names.last()).map_or("?", |s| s)).or_default() += n;
        }
        let mut sums: Vec<_> = sums.into_iter().collect();
        sums.sort_by_key(|s| std::cmp::Reverse(s.1));
        eprintln!("profile, {what}: {total} samples");
        for (name, n) in sums.iter().take(14) {
            eprintln!("  {:5.1} %  {name}", *n as f64 * 100.0 / total.max(1) as f64);
        }
    }
    let depth = stacks.iter().map(|s| s.0.len()).max().unwrap_or(0);
    let mut out =
        format!("<svg xmlns='http://www.w3.org/2000/svg' width='1600' height='{}' font-family='sans-serif' font-size='11'>\n", depth * 17);
    flames(&stacks, 0, 0.0, 1600.0 / total.max(1) as f64, depth, &mut out);
    out.push_str("</svg>\n");
    std::fs::write(svg, out).map_err(|e| e.to_string())
}

/// One box for each run of stacks with the same caller, as wide as its samples; what it calls is above it.
fn flames(stacks: &[(Vec<String>, usize)], level: usize, mut x: f64, scale: f64, depth: usize, out: &mut String) {
    for group in stacks.chunk_by(|a, b| a.0.get(level) == b.0.get(level)) {
        let n: usize = group.iter().map(|s| s.1).sum();
        let w = n as f64 * scale;
        if let (Some(name), true) = (group[0].0.get(level), w > 0.5) {
            let name = name.replace('&', "&amp;").replace('<', "&lt;");
            let hue = name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 50;
            let y = (depth - 1 - level) * 17;
            let short: String = name.chars().take((w / 6.5) as usize).collect();
            // writing to a String cannot fail
            let _ = writeln!(
                out,
                "<g><title>{name}: {n} samples</title><rect x='{x:.1}' y='{y}' width='{w:.1}' height='16' fill='hsl({hue},80%,62%)'/><text x='{:.1}' y='{}'>{short}</text></g>",
                x + 2.0,
                y + 12
            );
            flames(group, level + 1, x, scale, depth, out);
        }
        x += w;
    }
}

/// The functions at this address, the outermost first: several where the compiler merged them.
fn name(at: usize, libs: &[(usize, usize, String)]) -> Vec<String> {
    let mut names = vec![];
    backtrace::resolve(at as *mut c_void, |s| {
        names.extend(s.name().map(|n| format!("{n:#}")));
    });
    names.reverse();
    if names.is_empty() {
        let lib = libs.iter().find(|l| l.0 <= at && at < l.1).map_or("?", |l| &l.2);
        names.push(format!("[{lib}]"));
    }
    names
}

/// Address ranges of the loaded libraries, for code without names.
fn libraries() -> Vec<(usize, usize, String)> {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let line = |l: &str| {
        let mut w = l.split_whitespace();
        let (from, to) = w.next()?.split_once('-')?;
        let name = w.nth(4)?.rsplit('/').next()?.to_string();
        Some((usize::from_str_radix(from, 16).ok()?, usize::from_str_radix(to, 16).ok()?, name))
    };
    maps.lines().filter_map(line).collect()
}
