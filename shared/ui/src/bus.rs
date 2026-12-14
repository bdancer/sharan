//! Messages to other programs of the phone and its settings, through the system's GIO and dconf libraries.
use crate::api;
use crate::sys::{Lib, V};
pub use crate::value::{quote, Value};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

api!(Gio {
    g_bus_get_sync(c_int, V, *mut *mut GError) -> V;
    g_dbus_connection_new_for_address_sync(*const c_char, u32, V, V, *mut *mut GError) -> V;
    g_dbus_connection_call_sync(V, *const c_char, *const c_char, *const c_char, *const c_char, V, V, u32, c_int, V, *mut *mut GError) -> V;
    g_dbus_connection_call(V, *const c_char, *const c_char, *const c_char, *const c_char, V, V, u32, c_int, V, V, V);
    g_dbus_connection_signal_subscribe(V, *const c_char, *const c_char, *const c_char, *const c_char, *const c_char, u32, Signal, V, V) -> u32;
    g_dbus_connection_flush_sync(V, V, *mut *mut GError) -> c_int;
    g_dbus_connection_close_sync(V, V, *mut *mut GError) -> c_int;
    g_dbus_connection_register_object(V, *const c_char, V, *const VTable, V, V, *mut *mut GError) -> u32;
    g_dbus_node_info_new_for_xml(*const c_char, *mut *mut GError) -> V;
    g_dbus_node_info_lookup_interface(V, *const c_char) -> V;
    g_dbus_method_invocation_return_value(V, V);
    g_dbus_method_invocation_return_dbus_error(V, *const c_char, *const c_char);
    g_dbus_connection_unregister_object(V, u32) -> c_int;
    g_dbus_node_info_unref(V);
    g_variant_type_new(*const c_char) -> V;
    g_variant_type_free(V);
    g_variant_parse(V, *const c_char, *const c_char, *mut *const c_char, *mut *mut GError) -> V;
    g_variant_print(V, c_int) -> *mut c_char;
    g_variant_ref(V) -> V;
    g_variant_unref(V);
    g_object_unref(V);
    g_error_free(*mut GError);
    g_free(V);
    g_dbus_connection_signal_unsubscribe(V, u32);
    g_main_context_new() -> V;
    g_main_context_ref(V) -> V;
    g_main_context_unref(V);
    g_main_context_wakeup(V);
    g_main_context_iteration(V, c_int) -> c_int;
    g_main_context_pop_thread_default(V);
    g_main_context_push_thread_default(V);
    g_main_loop_new(V, c_int) -> V;
    g_main_loop_run(V);
    g_main_loop_quit(V);
});
api!(Dconf {
    dconf_client_new() -> V;
    dconf_client_read(V, *const c_char) -> V;
    dconf_client_write_sync(V, *const c_char, V, V, V, *mut *mut GError) -> c_int;
    g_variant_print(V, c_int) -> *mut c_char;
    g_variant_unref(V);
    g_object_unref(V);
    g_free(V);
});
#[repr(C)]
pub(crate) struct GError {
    domain: u32,
    code: c_int,
    message: *const c_char,
}
type Signal = unsafe extern "C" fn(V, *const c_char, *const c_char, *const c_char, *const c_char, V, V);
pub(crate) type MethodCall =
    unsafe extern "C" fn(V, *const c_char, *const c_char, *const c_char, method: *const c_char, args: V, call: V, data: *mut c_void);
#[repr(C)]
pub(crate) struct VTable {
    pub method_call: MethodCall,
    pub rest: [usize; 10],
}

pub(crate) fn gio() -> Result<&'static Gio, String> {
    static G: OnceLock<Result<Gio, String>> = OnceLock::new();
    G.get_or_init(|| Lib::open(c"libgio-2.0.so.0").and_then(|l| Gio::load(|n| l.sym(n)))).as_ref().map_err(String::clone)
}
/// Calls a GIO function that reports errors in its last argument.
pub(crate) fn ask(what: &str, f: impl FnOnce(&Gio, *mut *mut GError) -> V) -> Result<V, String> {
    let g = gio()?;
    let mut e = null_mut();
    let out = f(g, &mut e);
    if e.is_null() {
        return Ok(out);
    }
    // SAFETY: GIO filled in an error that is ours to free; its message ends in zero
    unsafe {
        let why = CStr::from_ptr((*e).message).to_string_lossy().into_owned();
        (g.g_error_free)(e);
        Err(format!("{what}: {why}"))
    }
}
fn c(s: &str) -> Result<CString, String> {
    CString::new(s).map_err(|_| "a zero in the text".into())
}
/// A value from its type and GLib's notation; without a type the notation has to say it.
pub(crate) fn args(kind: &str, text: &str) -> Result<V, String> {
    let (kind, text) = (c(kind)?, c(text)?);
    // SAFETY: both strings end in zero; the type is freed after its only use
    ask("arguments", |g, e| unsafe {
        let t = if kind.is_empty() { null_mut() } else { (g.g_variant_type_new)(kind.as_ptr()) };
        let v = (g.g_variant_parse)(t, text.as_ptr(), null(), null_mut(), e);
        if !t.is_null() {
            (g.g_variant_type_free)(t);
        }
        v
    })
}
/// Reads a value of GLib's and gives it back.
///
/// # Safety
/// `v` is a live value that nobody else frees, or null.
pub(crate) unsafe fn take(
    v: V,
    print: unsafe extern "C" fn(V, c_int) -> *mut c_char,
    unref: unsafe extern "C" fn(V),
    free: unsafe extern "C" fn(V),
) -> Value {
    if v.is_null() {
        return Value::None;
    }
    // SAFETY: see above; the text is ours
    unsafe {
        let text = print(v, 0);
        let out = Value::parse(&CStr::from_ptr(text).to_string_lossy());
        free(text as V);
        unref(v);
        out.unwrap_or_default()
    }
}

/// Where the other program is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bus {
    /// The whole phone's.
    System,
    /// The user's.
    Session,
}
impl Bus {
    fn connection(self) -> Result<V, String> {
        // SAFETY: GIO keeps one shared connection for each bus; ours is never given back
        ask("the bus", |g, e| unsafe { (g.g_bus_get_sync)(if self == Bus::System { 1 } else { 2 }, null_mut(), e) })
    }
}
/// Who is called: the bus, the name there, the object and the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who<'a>(pub Bus, pub &'a str, pub &'a str, pub &'a str);

/// Waits for the answer, at most a minute: pairing and connecting take a while. The answer is the list of what the method
/// returns. `kind` is the D-Bus type of the arguments, as "(sv)", and `text` the arguments in GLib's notation.
pub fn call(who: &Who, method: &str, kind: &str, text: &str) -> Result<Value, String> {
    // SAFETY: a null address says that there is a bus with names
    call_at(who.0.connection()?, Some(who.1), who.2, who.3, method, args(kind, text)?)
}
/// The same over a connection of its own to a server without a bus, as the sound server has one.
pub fn call_server(address: &str, path: &str, interface: &str, method: &str, kind: &str, text: &str) -> Result<Value, String> {
    let address = c(address)?;
    let no = null_mut();
    // SAFETY: the address ends in zero; 1: we are the client. The connection is ours and closed after its only use
    let line = ask("connection", |g, e| unsafe { (g.g_dbus_connection_new_for_address_sync)(address.as_ptr(), 1, no, no, e) })?;
    let answer = args(kind, text).and_then(|a| call_at(line, None, path, interface, method, a));
    // SAFETY: as above
    unsafe {
        let _ = ask("connection", |g, e| (g.g_dbus_connection_close_sync)(line, no, e) as usize as V);
        (gio()?.g_object_unref)(line);
    }
    answer
}
pub(crate) fn call_at(line: V, to: Option<&str>, path: &str, interface: &str, method: &str, args: V) -> Result<Value, String> {
    let (to, path, interface, name) = (to.map(c).transpose()?, c(path)?, c(interface)?, c(method)?);
    // SAFETY: the names end in zero, `args` is a fresh value that the call takes over, the answer is ours
    unsafe {
        let answer = ask(method, |g, e| {
            let to = to.as_ref().map_or(null(), |t| t.as_ptr());
            let (path, interface, name, no) = (path.as_ptr(), interface.as_ptr(), name.as_ptr(), null_mut());
            (g.g_dbus_connection_call_sync)(line, to, path, interface, name, args, no, 0, 60_000, no, e)
        })?;
        let g = gio()?;
        Ok(take(answer, g.g_variant_print, g.g_variant_unref, g.g_free))
    }
}

/// News of other programs, until it is dropped.
pub struct Watch {
    context: V,
    over: Arc<AtomicBool>,
}
// SAFETY: GLib's main contexts may be used from every thread
unsafe impl Send for Watch {}
impl Watch {
    /// Calls `tell` after every signal that one of these programs sends, on a thread that sleeps meanwhile.
    pub fn new(list: Vec<(Bus, String)>, tell: impl Fn() + Send + 'static) -> Result<Watch, String> {
        Watch::start(move |context, over| listen(context, &list, Box::new(tell), over))
    }
    /// An object of ours at `path`, for what other programs call there: `xml` describes one interface, its name first. Each call waits for its answer.
    pub fn object(bus: Bus, path: &'static CStr, xml: &'static CStr, hear: impl Fn(Asked) + Send + 'static) -> Result<Watch, String> {
        Watch::start(move |context, over| serve(context, bus, path, xml, Box::new(hear), over))
    }
    fn start(work: impl FnOnce(V, &AtomicBool) -> Result<(), String> + Send + 'static) -> Result<Watch, String> {
        let over = Arc::new(AtomicBool::new(false));
        // SAFETY: no conditions. One of the two references is ours, the other one the thread's
        let context = unsafe { (gio()?.g_main_context_ref)((gio()?.g_main_context_new)()) };
        let watch = Watch { context, over: over.clone() };
        let there = context as usize;
        std::thread::spawn(move || {
            if let Err(e) = work(there as V, &over) {
                eprintln!("news of the phone: {e}");
            }
        });
        Ok(watch)
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
        if let Ok(g) = gio() {
            // SAFETY: the reference is ours, see `new`
            unsafe {
                (g.g_main_context_wakeup)(self.context);
                (g.g_main_context_unref)(self.context);
            }
        }
    }
}
type Tell = Box<dyn Fn()>;
fn listen(context: V, list: &[(Bus, String)], tell: Tell, over: &AtomicBool) -> Result<(), String> {
    unsafe extern "C" fn came(_: V, _: *const c_char, _: *const c_char, _: *const c_char, _: *const c_char, _: V, tell: V) {
        // SAFETY: the box in `listen`; signals only come while that runs
        unsafe { (*(tell as *const Tell))() };
    }
    let (g, no) = (gio()?, null());
    let mut on = vec![];
    // SAFETY: the context is only run by this thread; signals come to the one that was the default when they were asked
    // for. All are taken back before `tell` goes away
    unsafe {
        (g.g_main_context_push_thread_default)(context);
        for (bus, name) in list {
            // a bus that is not there, as on a computer, only means no news
            let (Ok(line), Ok(name)) = (bus.connection(), c(name)) else { continue };
            let tell = std::ptr::from_ref(&tell) as V;
            on.push((line, (g.g_dbus_connection_signal_subscribe)(line, name.as_ptr(), no, no, no, no, 0, came, tell, null_mut())));
        }
        while !over.load(Ordering::Relaxed) {
            (g.g_main_context_iteration)(context, 1);
        }
        for (line, id) in on {
            (g.g_dbus_connection_signal_unsubscribe)(line, id);
        }
        (g.g_main_context_pop_thread_default)(context);
        (g.g_main_context_unref)(context);
    }
    Ok(())
}

/// The type and the text of what a method returns, or the name of an error.
pub type Answer = Result<(&'static str, String), &'static str>;
/// Another program called a method of ours.
pub struct Asked {
    pub method: String,
    pub args: Value,
    back: Option<Box<dyn FnOnce(Answer) + Send>>,
}
impl Asked {
    /// `back` hears the answer. If nobody gives one, that is an error as well.
    pub fn new(method: &str, args: Value, back: impl FnOnce(Answer) + Send + 'static) -> Asked {
        Asked { method: method.into(), args, back: Some(Box::new(back)) }
    }
    pub fn answer(mut self, a: Answer) {
        if let Some(back) = self.back.take() {
            back(a);
        }
    }
}
impl Drop for Asked {
    fn drop(&mut self) {
        if let Some(back) = self.back.take() {
            back(Err("org.freedesktop.DBus.Error.NoReply"));
        }
    }
}
type Hear = Box<dyn Fn(Asked)>;
fn serve(context: V, bus: Bus, path: &CStr, xml: &CStr, hear: Hear, over: &AtomicBool) -> Result<(), String> {
    /// # Safety
    /// GIO calls it with the arguments that the description promises; `data` is the box in `serve`.
    unsafe extern "C" fn called(
        _: V,
        _: *const c_char,
        _: *const c_char,
        _: *const c_char,
        method: *const c_char,
        args: V,
        call: V,
        hear: *mut c_void,
    ) {
        let Ok(g) = gio() else { return };
        // SAFETY: see above; what GIO lends is taken with a reference of our own
        let (method, hear, args) = unsafe {
            let args = take((g.g_variant_ref)(args), g.g_variant_print, g.g_variant_unref, g.g_free);
            (CStr::from_ptr(method).to_string_lossy(), &*(hear as *const Hear), args)
        };
        let call = call as usize;
        hear(Asked::new(&method, args, move |a| {
            let a = a.map(|(kind, text)| self::args(kind, &text).unwrap_or(null_mut()));
            // SAFETY: each call is answered once, from any thread; the names end in zero
            unsafe {
                match a {
                    Ok(v) => (g.g_dbus_method_invocation_return_value)(call as V, v),
                    Err(name) => {
                        let name = c(name).unwrap_or_default();
                        (g.g_dbus_method_invocation_return_dbus_error)(call as V, name.as_ptr(), c"".as_ptr());
                    }
                }
            }
        }));
    }
    static CALLS: VTable = VTable { method_call: called, rest: [0; 10] };
    let (g, line) = (gio()?, bus.connection()?);
    let name = xml.to_string_lossy().split('\'').nth(1).map(c).unwrap_or(Err("no interface".into()))?;
    // SAFETY: the text ends in zero
    let node = ask("object", |g, e| unsafe { (g.g_dbus_node_info_new_for_xml)(xml.as_ptr(), e) })?;
    // SAFETY: as in `listen`: calls come to the thread that was the default one at the registration. That keeps the
    // interface, and `hear` outlives it
    unsafe {
        (g.g_main_context_push_thread_default)(context);
        let hear = std::ptr::from_ref(&hear) as V;
        let interface = (g.g_dbus_node_info_lookup_interface)(node, name.as_ptr());
        let on = ask("object", |g, e| {
            (g.g_dbus_connection_register_object)(line, path.as_ptr(), interface, &CALLS, hear, null_mut(), e) as usize as V
        });
        while on.is_ok() && !over.load(Ordering::Relaxed) {
            (g.g_main_context_iteration)(context, 1);
        }
        if let Ok(id) = &on {
            (g.g_dbus_connection_unregister_object)(line, *id as usize as u32);
        }
        (g.g_dbus_node_info_unref)(node);
        (g.g_main_context_pop_thread_default)(context);
        (g.g_main_context_unref)(context);
        on.map(drop)
    }
}

fn dconf() -> Result<Dconf, String> {
    let lib = Lib::open(c"libdconf.so.1")?;
    Dconf::load(|n| lib.sym(n)) // finds GLib's functions as well
}
/// One of the phone's settings (dconf); `None` if it was never chosen.
pub fn setting(key: &str) -> Result<Value, String> {
    let (d, key) = (dconf()?, c(key)?);
    // SAFETY: the client and the value are ours and given back once
    unsafe {
        let client = (d.dconf_client_new)();
        let v = (d.dconf_client_read)(client, key.as_ptr());
        (d.g_object_unref)(client);
        Ok(take(v, d.g_variant_print, d.g_variant_unref, d.g_free))
    }
}
/// Changes one. The value is in GLib's notation: 'text', true, uint32 5, ['a', 'b'].
pub fn set_setting(key: &str, value: &str) -> Result<(), String> {
    let (d, name, value) = (dconf()?, c(key)?, args("", value)?);
    // SAFETY: the client is ours; it takes over the fresh value
    unsafe {
        let client = (d.dconf_client_new)();
        let done = ask(key, |_, e| (d.dconf_client_write_sync)(client, name.as_ptr(), value, null_mut(), null_mut(), e) as usize as V);
        (d.g_object_unref)(client);
        done.map(drop)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn values_there_and_back() {
        let Ok(g) = gio() else { return eprintln!("no GLib here") };
        // SAFETY: the values were just made
        let there = |kind: &str, text: &str| unsafe { take(args(kind, text).unwrap(), g.g_variant_print, g.g_variant_unref, g.g_free) };
        let text = format!("({},)", quote("it's \\ Zoë 🐧"));
        assert_eq!(there("(s)", &text).at(0).text(), "it's \\ Zoë 🐧");
        assert!(there("(sv)", "('a', <{'b': <uint32 5>}>)").at(1).get("b").int() == Some(5));
        assert!(args("(s)", "(1,)").is_err());
    }
}
