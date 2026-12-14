//! System libraries are loaded by name while running, so nothing of the phone is needed to build.
use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::{Mutex, MutexGuard};

pub type V = *mut c_void;

extern "C" {
    fn dlopen(n: *const c_char, f: c_int) -> V;
    fn dlsym(h: V, n: *const c_char) -> V;
    fn clock_gettime(c: c_int, t: *mut [i64; 2]) -> c_int;
    fn _exit(c: c_int) -> !;
}

/// A clock in ns: 1 is CLOCK_MONOTONIC, 7 is CLOCK_BOOTTIME.
pub fn clock(id: c_int) -> i64 {
    let mut t = [0; 2];
    // SAFETY: timespec is two 64 bit numbers on the phone
    unsafe { clock_gettime(id, &mut t) };
    t[0] * 1_000_000_000 + t[1]
}
/// CLOCK_MONOTONIC in ns, also the clock of touches.
pub fn now() -> i64 {
    clock(1)
}
pub fn ms(ns: i64) -> f64 {
    ns as f64 / 1e6
}
/// Leaves without running the destructors of the Android libraries, which crash.
pub fn leave(code: i32) -> ! {
    // SAFETY: no conditions
    unsafe { _exit(code) }
}

/// Locks even after a thread died while holding it: what we keep in locks is never half done.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A library of the system (glibc side). It is never closed.
#[derive(Clone, Copy)]
pub struct Lib(V);
impl Lib {
    pub fn open(name: &CStr) -> Result<Lib, String> {
        // SAFETY: the name ends in zero
        let h = unsafe { dlopen(name.as_ptr(), 2) };
        (!h.is_null()).then_some(Lib(h)).ok_or_else(|| format!("{} is missing", name.to_string_lossy()))
    }
    /// Null when it has none by this name.
    pub fn sym(&self, name: &CStr) -> V {
        // SAFETY: the library is open, the name ends in zero
        unsafe { dlsym(self.0, name.as_ptr()) }
    }
}

/// Declares a struct of C functions and fills it by name: `Err` names the first one that is missing.
#[macro_export]
macro_rules! api {
    ($s:ident { $($f:ident($($t:ty),*) $(-> $r:ty)?;)* }) => {
        #[allow(non_snake_case, reason = "the names of the C functions")]
        #[derive(Clone, Copy)]
        pub(crate) struct $s { $(pub(crate) $f: unsafe extern "C" fn($($t),*) $(-> $r)?,)* }
        impl $s {
            pub(crate) fn load(get: impl Fn(&std::ffi::CStr) -> $crate::sys::V) -> Result<Self, String> {
                Ok($s { $($f: {
                    const NAME: &std::ffi::CStr = match std::ffi::CStr::from_bytes_with_nul(concat!(stringify!($f), "\0").as_bytes()) {
                        Ok(n) => n,
                        Err(_) => unreachable!(),
                    };
                    let p = get(NAME);
                    if p.is_null() {
                        return Err(concat!(stringify!($f), " is missing").into());
                    }
                    // SAFETY: the declaration above is the function's C signature
                    unsafe { std::mem::transmute::<$crate::sys::V, unsafe extern "C" fn($($t),*) $(-> $r)?>(p) }
                },)* })
            }
        }
    };
}
