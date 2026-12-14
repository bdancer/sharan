//! One text from the web, through the system's libcurl. Nothing about the person or the phone goes with the question.
use std::ffi::{c_char, c_int, c_long, CStr, CString};
use std::sync::OnceLock;
use ui::sys::{Lib, V};

const MOST: usize = 1 << 20;
type Came = unsafe extern "C" fn(*const u8, usize, usize, V) -> usize;

/// Not with `ui::api!`: one of them takes any number of arguments.
struct Curl {
    init: unsafe extern "C" fn() -> V,
    set: unsafe extern "C" fn(V, c_int, ...) -> c_int,
    perform: unsafe extern "C" fn(V) -> c_int,
    cleanup: unsafe extern "C" fn(V),
    why: unsafe extern "C" fn(c_int) -> *const c_char,
    append: unsafe extern "C" fn(V, *const c_char) -> V,
    free: unsafe extern "C" fn(V),
}
fn curl() -> Result<&'static Curl, String> {
    static C: OnceLock<Result<Curl, String>> = OnceLock::new();
    let load = || {
        let lib = Lib::open(c"libcurl.so.4")?;
        let get = |name: &CStr| {
            let f = lib.sym(name);
            (!f.is_null()).then_some(f).ok_or_else(|| format!("{} is missing", name.to_string_lossy()))
        };
        // SAFETY: the types are those in curl.h. The first function comes before all others, once; 3 is everything for https
        unsafe {
            use std::mem::transmute as to;
            let begin = to::<V, unsafe extern "C" fn(c_long) -> c_int>(get(c"curl_global_init")?);
            begin(3);
            Ok(Curl {
                init: to::<V, unsafe extern "C" fn() -> V>(get(c"curl_easy_init")?),
                set: to::<V, unsafe extern "C" fn(V, c_int, ...) -> c_int>(get(c"curl_easy_setopt")?),
                perform: to::<V, unsafe extern "C" fn(V) -> c_int>(get(c"curl_easy_perform")?),
                cleanup: to::<V, unsafe extern "C" fn(V)>(get(c"curl_easy_cleanup")?),
                why: to::<V, unsafe extern "C" fn(c_int) -> *const c_char>(get(c"curl_easy_strerror")?),
                append: to::<V, unsafe extern "C" fn(V, *const c_char) -> V>(get(c"curl_slist_append")?),
                free: to::<V, unsafe extern "C" fn(V)>(get(c"curl_slist_free_all")?),
            })
        }
    };
    C.get_or_init(load).as_ref().map_err(String::clone)
}

/// # Safety
/// curl calls it with `size` x `n` bytes; `out` is the buffer in `get`.
unsafe extern "C" fn came(bytes: *const u8, size: usize, n: usize, out: V) -> usize {
    // SAFETY: see above
    let (out, bytes) = unsafe { (&mut *(out as *mut Vec<u8>), std::slice::from_raw_parts(bytes, size * n)) };
    if out.len() + bytes.len() > MOST {
        return 0; // ends it
    }
    out.extend_from_slice(bytes);
    bytes.len()
}
/// Waits for the answer, at most 15 seconds.
pub fn get(url: &str) -> Result<String, String> {
    let (c, url) = (curl()?, CString::new(url).map_err(|e| e.to_string())?);
    let mut out: Vec<u8> = vec![];
    // SAFETY: the handle and the list are ours and given back once; the numbers are those of curl.h with the kinds of
    // values that it names; texts end in zero, and everything outlives `perform`
    unsafe {
        let h = (c.init)();
        if h.is_null() {
            return Err("no libcurl".into());
        }
        let headers = (c.append)(std::ptr::null_mut(), c"Accept-Language: en".as_ptr());
        let one: c_long = 1;
        (c.set)(h, 10_002, url.as_ptr());
        (c.set)(h, 10_318, c"https".as_ptr()); // no other protocol
        (c.set)(h, 10_023, headers);
        (c.set)(h, 13, 15 * one); // seconds
        (c.set)(h, 99, one); // no signals: there are other threads
        (c.set)(h, 45, one); // an answer like 404 is an error
        (c.set)(h, 20_011, came as Came);
        (c.set)(h, 10_001, std::ptr::from_mut(&mut out));
        let done = (c.perform)(h);
        (c.cleanup)(h);
        (c.free)(headers);
        if done != 0 {
            return Err(CStr::from_ptr((c.why)(done)).to_string_lossy().into_owned());
        }
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}
/// A text as a part of an address.
pub fn escaped(s: &str) -> String {
    let one = |b: u8| {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            char::from(b).to_string()
        } else {
            format!("%{b:02X}")
        }
    };
    s.bytes().map(one).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn addresses() {
        assert_eq!(super::escaped("São Paulo&x=1"), "S%C3%A3o%20Paulo%26x%3D1");
    }
    /// Without a network: the library is there, and what goes wrong is said.
    #[test]
    fn no_answer_is_an_error() {
        let why = |url| super::get(url).unwrap_err().to_lowercase();
        assert!(why("https://localhost:1/").contains("connect"), "{}", why("https://localhost:1/"));
        assert!(why("file:///etc/hostname").contains("protocol"), "{}", why("file:///etc/hostname"));
    }
}
