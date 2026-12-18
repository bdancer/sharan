//! The phone's keyboard for one line of text. Its server (maliit) is called over a D-Bus connection of its own and
//! calls back on the same one.
use crate::bus::{args, ask, call, gio, quote, take, Bus, VTable, Value, Who};
use crate::sys::{lock, V};
use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr::null_mut;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// What is typed, which decides about the keys. The numbers are maliit's content types.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind {
    #[default]
    Words = 0,
    Digits = 1,
    /// A name of a network or a host: no capital letter at the beginning.
    Name = 4,
    /// Nobody may read it on the screen, and the keyboard must not learn it.
    Secret = 5,
    /// Digits that nobody may read, as a PIN.
    Code = 6,
}
impl Kind {
    /// Shown as dots.
    pub fn hidden(self) -> bool {
        matches!(self, Kind::Secret | Kind::Code)
    }
}
/// What the keyboard says.
#[derive(Debug)]
pub enum Key {
    /// Put this in; before that, remove `.2` letters from the cursor plus `.1` on.
    Commit(String, i32, i32),
    /// Show this at the cursor, underlined: it may still change.
    Preedit(String),
    Backspace,
    Enter,
    /// The keyboard covers the screen from this pixel on.
    Top(i32),
    Hidden,
    Failed(String),
}

const SERVER: &CStr = c"/com/meego/inputmethod/uiserver1";
const SERVER_CALLS: &CStr = c"com.meego.inputmethod.uiserver1";
const OURS: &CStr = c"com.meego.inputmethod.inputcontext1";
/// What the server calls on our side. The rest of its interface gets an error as the answer, which it accepts.
const XML: &CStr = c"<node><interface name='com.meego.inputmethod.inputcontext1'>
<method name='activationLostEvent'/><method name='imInitiatedHide'/>
<method name='commitString'><arg type='s'/><arg type='i'/><arg type='i'/><arg type='i'/></method>
<method name='updatePreedit'><arg type='s'/><arg type='a(iii)'/><arg type='i'/><arg type='i'/><arg type='i'/></method>
<method name='keyEvent'><arg type='i'/><arg type='i'/><arg type='i'/><arg type='s'/><arg type='b'/><arg type='i'/><arg type='y'/></method>
<method name='updateInputMethodArea'><arg type='i'/><arg type='i'/><arg type='i'/><arg type='i'/></method>
<method name='setGlobalCorrectionEnabled'><arg type='b'/></method>
<method name='setRedirectKeys'><arg type='b'/></method>
<method name='setDetectableAutoRepeat'><arg type='b'/></method>
<method name='setSelection'><arg type='i'/><arg type='i'/></method>
<method name='setLanguage'><arg type='s'/></method>
</interface></node>";

/// The connection and the loop of its thread, once they are there.
#[derive(Default)]
struct Line {
    server: usize,
    main_loop: usize,
    text: String,
    kind: Kind,
    closed: bool,
}
/// Shown as long as it exists.
pub struct Keyboard {
    pub keys: Receiver<Key>,
    line: Arc<Mutex<Line>>,
}
impl Keyboard {
    pub fn open(text: &str, kind: Kind) -> Keyboard {
        let (tell, keys) = channel();
        let line = Arc::new(Mutex::new(Line { text: text.into(), kind, ..Default::default() }));
        let theirs = line.clone();
        std::thread::spawn(move || {
            if let Err(e) = serve(&theirs, &tell) {
                let _ = tell.send(Key::Failed(e));
                crate::wake();
            }
        });
        Keyboard { keys, line }
    }
    /// The text has changed, the cursor is at its end.
    pub fn text(&self, text: &str) {
        let mut l = lock(&self.line);
        l.text = text.into();
        if l.server != 0 {
            let _ = tell_state(l.server as V, text, l.kind, true, false);
        }
    }
}
impl Drop for Keyboard {
    fn drop(&mut self) {
        let mut l = lock(&self.line);
        l.closed = true;
        if let (true, Ok(g)) = (l.main_loop != 0, gio()) {
            // SAFETY: the loop is never freed, and may be ended from any thread
            unsafe { (g.g_main_loop_quit)(l.main_loop as V) };
        }
    }
}

/// Without waiting for an answer.
fn send(server: V, method: &CStr, args: V) -> Result<(), String> {
    let g = gio()?;
    let (to, path, interface) = (std::ptr::null(), SERVER.as_ptr(), SERVER_CALLS.as_ptr());
    let none = null_mut();
    // SAFETY: the connection is open, the names end in zero, `args` is fresh and taken over
    unsafe { (g.g_dbus_connection_call)(server, to, path, interface, method.as_ptr(), args, none, 0, -1, none, none, none) };
    Ok(())
}
fn tell_state(server: V, text: &str, kind: Kind, focus: bool, changed: bool) -> Result<(), String> {
    let n = text.chars().count();
    let (words, secret) = (kind == Kind::Words, kind.hidden());
    let kind = match kind {
        Kind::Secret => 0,
        Kind::Code => 1,
        k => k as i32,
    };
    // a password is not told, only how long it is
    let text = if secret { "*".repeat(n) } else { text.into() };
    let state = format!(
        "({{'focusState': <{focus}>, 'contentType': <{kind}>, 'surroundingText': <{}>, 'cursorPosition': <{n}>, 'anchorPosition': <{n}>, \
         'hasSelection': <false>, 'hiddenText': <{secret}>, 'autocapitalizationEnabled': <{words}>, 'correctionEnabled': <false>, \
         'predictionEnabled': <false>, 'enterKeyType': <0>, 'toolbarId': <0>}}, {changed})",
        quote(&text)
    );
    send(server, c"updateWidgetInformation", args("(a{sv}b)", &state)?)
}

/// Connects, shows the keyboard, and passes on what it says until `Keyboard` is dropped.
fn serve(line: &Mutex<Line>, tell: &Sender<Key>) -> Result<(), String> {
    let g = gio()?;
    const SERVER: Who = Who(Bus::Session, "org.maliit.server", "/org/maliit/server/address", "org.freedesktop.DBus.Properties");
    let address = call(&SERVER, "Get", "(ss)", "('org.maliit.Server.Address', 'address')")?;
    let address = CString::new(address.at(0).text()).map_err(|e| e.to_string())?;
    // SAFETY: GIO objects are used on this thread, and the connection's calls
    // come to it because its context is the thread's default one. `tell` outlives the loop.
    unsafe {
        let context = (g.g_main_context_new)();
        (g.g_main_context_push_thread_default)(context);
        let main_loop = (g.g_main_loop_new)(context, 0);
        // 1: we are the client. No flag for a bus: there is only the server at the other end.
        let no = null_mut();
        let server = ask("keyboard", |g, e| (g.g_dbus_connection_new_for_address_sync)(address.as_ptr(), 1, no, no, e))?;
        let node = ask("keyboard", |g, e| (g.g_dbus_node_info_new_for_xml)(XML.as_ptr(), e))?;
        let interface = (g.g_dbus_node_info_lookup_interface)(node, OURS.as_ptr());
        static CALLS: VTable = VTable { method_call: called, rest: [0; 10] };
        let tell = std::ptr::from_ref(tell) as V;
        let path = c"/com/meego/inputmethod/inputcontext";
        ask("keyboard", |g, e| (g.g_dbus_connection_register_object)(server, path.as_ptr(), interface, &CALLS, tell, no, e) as usize as V)?;
        let none = || args("()", "()");
        send(server, c"activateContext", none()?)?;
        send(server, c"registerAttributeExtension", args("(is)", "(0, '')")?)?;
        send(server, c"appOrientationChanged", args("(i)", "(0,)")?)?;
        let mut l = lock(line);
        if !l.closed {
            tell_state(server, &l.text, l.kind, true, true)?;
            send(server, c"showInputMethod", none()?)?;
            (l.server, l.main_loop) = (server as usize, main_loop as usize);
            drop(l);
            (g.g_main_loop_run)(main_loop);
            l = lock(line);
        }
        l.server = 0;
        drop(l);
        tell_state(server, "", Kind::Words, false, true)?;
        send(server, c"hideInputMethod", none()?)?;
        let _ = ask("keyboard", |g, e| (g.g_dbus_connection_flush_sync)(server, no, e) as usize as V);
        let _ = ask("keyboard", |g, e| (g.g_dbus_connection_close_sync)(server, no, e) as usize as V);
    }
    Ok(())
}

/// # Safety
/// GIO calls it with the arguments that XML promises; `data` is the `Sender` of `serve`.
unsafe extern "C" fn called(
    _: V,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
    method: *const c_char,
    args: V,
    call: V,
    data: *mut c_void,
) {
    let Ok(g) = gio() else { return };
    // SAFETY: see above; what GIO lends is taken with a reference of our own
    let (method, tell, args) = unsafe {
        let args = take((g.g_variant_ref)(args), g.g_variant_print, g.g_variant_unref, g.g_free);
        (CStr::from_ptr(method), &*(data as *const Sender<Key>), args)
    };
    let (text, int) = (|i| Value::text(args.at(i)).to_owned(), |i| args.at(i).int().unwrap_or(0) as i32);
    let key = match method.to_bytes() {
        b"commitString" => Some(Key::Commit(text(0), int(1), int(2))),
        b"updatePreedit" => Some(Key::Preedit(text(0))),
        // 6 is a key going down; the numbers are Qt's
        b"keyEvent" if int(0) == 6 => match int(1) {
            0x0100_0003 => Some(Key::Backspace),
            0x0100_0004 | 0x0100_0005 => Some(Key::Enter),
            _ => Some(text(3)).filter(|t| !t.is_empty() && !t.chars().any(char::is_control)).map(|t| Key::Commit(t, 0, 0)),
        },
        b"updateInputMethodArea" if int(3) > 0 => Some(Key::Top(int(1))),
        b"imInitiatedHide" => Some(Key::Hidden),
        _ => None,
    };
    if let Some(k) = key {
        let _ = tell.send(k);
        crate::wake();
    }
    // SAFETY: each call is answered once; no value is an empty answer
    unsafe { (g.g_dbus_method_invocation_return_value)(call, null_mut()) };
}

/// Puts in what the keyboard says. The cursor is always at the end: `start` counts from there, backwards when negative.
pub fn commit(text: &mut String, new: &str, start: i32, length: i32) {
    let mut letters: Vec<char> = text.chars().collect();
    let from = (letters.len() as i64 + start as i64).clamp(0, letters.len() as i64) as usize;
    let to = (from + length.max(0) as usize).min(letters.len());
    letters.splice(from..to, new.chars().filter(|c| !c.is_control()));
    letters.truncate(64); // the longest password of a Wi-Fi network has 63
    *text = letters.into_iter().collect();
}

#[cfg(test)]
mod tests {
    use super::commit;
    #[test]
    fn typing() {
        let mut t = String::from("Lofotn");
        commit(&mut t, "Lofoten ", -6, 6);
        assert_eq!(t, "Lofoten ");
        commit(&mut t, "🐧\n", 0, 0);
        assert_eq!(t, "Lofoten 🐧");
        commit(&mut t, "x", -100, 500);
        assert_eq!(t, "x");
        commit(&mut t, &"long ".repeat(50), 0, -3);
        assert_eq!(t.chars().count(), 64);
    }
}
