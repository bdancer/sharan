//! The window: a Wayland client for the phone's compositor, with libwayland-client loaded by name because the
//! graphics driver needs its display object.
use crate::api;
use crate::sys::{now, Lib, V};
use crate::touch::{Phase, Touch};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering::Relaxed;

#[repr(C)]
struct Message(*const c_char, *const c_char, *const *const Interface);
#[repr(C)]
pub struct Interface(*const c_char, c_int, c_int, *const Message, c_int, *const Message);
// SAFETY: constant tables
unsafe impl Sync for Message {}
// SAFETY: as above
unsafe impl Sync for Interface {}

struct Types([*const Interface; 5]);
// SAFETY: as above
unsafe impl Sync for Types {}
static NONE: Types = Types([null(); 5]);
const fn m(name: &'static CStr, args: &'static CStr) -> Message {
    Message(name.as_ptr(), args.as_ptr(), &raw const NONE.0 as _)
}
// Qt's surface extension version 1, the way the phone's compositor tells every app whether it can be seen:
// qtwayland, src/extensions/surface-extension.xml
static EXT_REQ: [Message; 1] = [m(c"get_extended_surface", c"no")];
static EXT: Interface = Interface(c"qt_surface_extension".as_ptr(), 1, 1, EXT_REQ.as_ptr(), 0, null());
static SEEN_REQ: [Message; 3] =
    [m(c"update_generic_property", c"sa"), m(c"set_content_orientation_mask", c"i"), m(c"set_window_flags", c"i")];
static SEEN_EV: [Message; 3] = [m(c"onscreen_visibility", c"i"), m(c"set_generic_property", c"sa"), m(c"close", c"")];
static SEEN: Interface = Interface(c"qt_extended_surface".as_ptr(), 1, 3, SEEN_REQ.as_ptr(), 3, SEEN_EV.as_ptr());

api!(Wl {
    wl_display_connect(*const c_char) -> V;
    wl_display_roundtrip(V) -> c_int;
    wl_display_dispatch_pending(V) -> c_int;
    wl_display_prepare_read(V) -> c_int;
    wl_display_read_events(V) -> c_int;
    wl_display_cancel_read(V);
    wl_display_flush(V) -> c_int;
    wl_display_get_fd(V) -> c_int;
    wl_display_get_error(V) -> c_int;
    wl_proxy_add_listener(V, *const V, V) -> c_int;
    wl_proxy_destroy(V);
});
api!(Egl {
    wl_egl_window_create(V, c_int, c_int) -> V;
    wl_egl_window_destroy(V);
});
/// wl_proxy_marshal_flags takes what the request needs, so it is declared by hand.
type Marshal = unsafe extern "C" fn(V, u32, *const Interface, u32, u32, ...) -> V;

/// What the compositor told us since the last look.
#[derive(Default)]
pub(crate) struct News {
    pub touches: Vec<Touch>,
    /// Keys of the phone that went down (true) or up, by the kernel's numbers: 114 and 115 are the volume keys. The
    /// compositor sends them only to the window in front, and the volume keys only to an app that has asked the phone
    /// for them.
    pub keys: Vec<(u32, bool)>,
    held: Vec<u32>,
    pub size: (i32, i32),
    /// Frames handed over that the compositor has not shown yet.
    pub flying: u32,
    /// How often the screen showed something new, in the compositor's ms; only filled while measuring.
    pub shows: Vec<u32>,
    pub closed: bool,
    /// Another window or the lock screen covers us.
    pub hidden: bool,
    /// Where each finger was last: lifting it comes without a place.
    fingers: [(i32, i32); 10],
    touch_gap: i64,
    send: Option<Marshal>,
    destroy: Option<unsafe extern "C" fn(V)>,
    globals: Vec<(u32, String, u32)>,
    has_touch: bool,
    has_keys: bool,
}
#[repr(C)]
pub(crate) struct PollFd(pub c_int, pub i16, pub i16);
extern "C" {
    fn close(fd: c_int) -> c_int;
    pub(crate) fn poll(f: *mut PollFd, n: u64, timeout: c_int) -> c_int;
}

pub(crate) struct Window {
    wl: Wl,
    send: Marshal,
    egl: Egl,
    interface: fn(&Lib, &CStr) -> *const Interface,
    lib: Lib,
    pub display: V,
    compositor: V,
    shell: V,
    /// Qt's extension; null without it.
    ext: V,
    callback: *const Interface,
    /// The surface with everything that belongs to it, as long as the window is open.
    surface: V,
    parts: Vec<V>,
    egl_window: V,
    news: *mut News,
}

// Event handlers. `d` is always the News of our only window: it lives in a box that is never freed, and everything
// here runs on the window's thread.
fn news<'a>(d: V) -> &'a mut News {
    // SAFETY: see above; no handler keeps the reference
    unsafe { &mut *(d as *mut News) }
}
extern "C" fn global(d: V, _: V, name: u32, what: *const c_char, version: u32) {
    // SAFETY: the compositor's text ends in zero
    let what = unsafe { CStr::from_ptr(what) };
    news(d).globals.push((name, what.to_string_lossy().into_owned(), version))
}
extern "C" fn global_gone(_: V, _: V, _: u32) {}
extern "C" fn seat_can(d: V, _: V, what: u32) {
    (news(d).has_touch, news(d).has_keys) = (what & 4 != 0, what & 2 != 0)
}
extern "C" fn keymap(_: V, _: V, _: u32, fd: c_int, _: u32) {
    // SAFETY: the file is ours to close; the keys are told by number, so nobody reads it
    unsafe { close(fd) };
}
extern "C" fn keys_enter(_: V, _: V, _: u32, _: V, _: V) {}
/// Another window is in front: a key that is still down will not be told to come up.
extern "C" fn keys_leave(d: V, _: V, _: u32, _: V) {
    let n = news(d);
    let up = n.held.drain(..).map(|k| (k, false));
    n.keys.extend(up);
}
extern "C" fn key(d: V, _: V, _: u32, _: u32, key: u32, state: u32) {
    let n = news(d);
    n.held.retain(|&k| k != key);
    if state == 1 {
        n.held.push(key);
    }
    n.keys.push((key, state == 1));
}
extern "C" fn modifiers(_: V, _: V, _: u32, _: u32, _: u32, _: u32, _: u32) {}
extern "C" fn seat_name(_: V, _: V, _: *const c_char) {}
extern "C" fn down(d: V, _: V, _: u32, t: u32, _: V, id: i32, x: i32, y: i32) {
    touch(news(d), id, Phase::Down, Some((x, y)), t)
}
extern "C" fn up(d: V, _: V, _: u32, t: u32, id: i32) {
    touch(news(d), id, Phase::Up, None, t)
}
extern "C" fn motion(d: V, _: V, t: u32, id: i32, x: i32, y: i32) {
    touch(news(d), id, Phase::Move, Some((x, y)), t)
}
extern "C" fn touch_frame(_: V, _: V) {}
extern "C" fn cancel(d: V, _: V) {
    for id in 0..10 {
        touch(news(d), id, Phase::Cancel, None, 0)
    }
}
fn touch(n: &mut News, id: i32, phase: Phase, at: Option<(i32, i32)>, t: u32) {
    let last = &mut n.fingers[id.clamp(0, 9) as usize];
    *last = at.unwrap_or(*last);
    let (x, y) = *last;
    // The event counts milliseconds from some moment of the compositor's own. The quickest event so far tells the
    // distance to our clock, and every other one when its finger moved.
    let now = now();
    let mut at = now;
    if t != 0 {
        let gap = now / 1_000_000 - t as i64;
        n.touch_gap = if (gap - n.touch_gap).abs() > 10_000 { gap } else { n.touch_gap.min(gap) };
        at = (t as i64 + n.touch_gap) * 1_000_000;
    }
    n.touches.push(Touch { id, phase, x: x as f32 / 256.0, y: y as f32 / 256.0, at });
}
extern "C" fn ping(d: V, shell: V, serial: u32) {
    if let Some(send) = news(d).send {
        // SAFETY: wl_shell_surface.pong(serial)
        unsafe { send(shell, 0, null(), 1, 0, serial) };
    }
}
extern "C" fn shell_configure(_: V, _: V, _: u32, _: i32, _: i32) {}
extern "C" fn popup_done(_: V, _: V) {}
extern "C" fn output_geometry(_: V, _: V) {} // gets more than it takes, which is all right in C's way of calling
extern "C" fn output_mode(d: V, _: V, flags: u32, w: i32, h: i32, _: i32) {
    if flags & 1 != 0 {
        news(d).size = (w, h); // the one in use
    }
}
extern "C" fn output_done(_: V, _: V) {}
extern "C" fn output_scale(_: V, _: V, _: i32) {}
extern "C" fn top_close(d: V, _: V) {
    news(d).closed = true
}
extern "C" fn on_screen(d: V, _: V, how: i32) {
    news(d).hidden = how == 0 || how == 3; // QWindow::Hidden, or Minimized: small among the open apps
}
extern "C" fn property(_: V, _: V, _: *const c_char, _: V) {}
extern "C" fn frame_done(d: V, cb: V, at: u32) {
    let n = news(d);
    n.flying = n.flying.saturating_sub(1); // one of a window that was closed may still come
    if crate::MEASURE.load(Relaxed) && n.shows.last() != Some(&at) {
        n.shows.push(at); // two frames that came together are told at the same time: the first was never seen
    }
    if let Some(destroy) = news(d).destroy {
        // SAFETY: a callback is used up after its only event
        unsafe { destroy(cb) }
    }
}

struct Listener<const N: usize>([*const c_void; N]);
// SAFETY: constant tables of functions
unsafe impl<const N: usize> Sync for Listener<N> {}
static REGISTRY: Listener<2> = Listener([global as _, global_gone as _]);
static SEAT: Listener<2> = Listener([seat_can as _, seat_name as _]);
static TOUCH: Listener<5> = Listener([down as _, up as _, motion as _, touch_frame as _, cancel as _]);
static KEYS: Listener<5> = Listener([keymap as _, keys_enter as _, keys_leave as _, key as _, modifiers as _]);
static ON_SHELL: Listener<3> = Listener([ping as _, shell_configure as _, popup_done as _]);
static ON_OUTPUT: Listener<4> = Listener([output_geometry as _, output_mode as _, output_done as _, output_scale as _]);
static ON_SEEN: Listener<3> = Listener([on_screen as _, property as _, top_close as _]);
static ON_FRAME: Listener<1> = Listener([frame_done as _]);

impl Window {
    /// Connects to the compositor and waits for the screen's size. Nothing can be seen yet.
    pub fn connect() -> Result<Window, String> {
        // where the phone's compositor listens, when started from a plain shell
        for (k, v) in [("XDG_RUNTIME_DIR", "/run/user/100000"), ("WAYLAND_DISPLAY", "../../display/wayland-0"), ("EGL_PLATFORM", "wayland")]
        {
            if std::env::var_os(k).is_none() {
                std::env::set_var(k, v);
            }
        }
        let (lib, lib_egl) = (Lib::open(c"libwayland-client.so.0")?, Lib::open(c"libwayland-egl.so.1")?);
        let wl = Wl::load(|n| lib.sym(n))?;
        let egl = Egl::load(|n| lib_egl.sym(n))?;
        let interface = |lib: &Lib, n: &CStr| lib.sym(n) as *const Interface;
        let iface = |n: &CStr| interface(&lib, n);
        let send = lib.sym(c"wl_proxy_marshal_flags");
        if send.is_null() {
            return Err("libwayland-client is too old".into());
        }
        // SAFETY: plain libwayland-client use: every object is made by the call before it, the requests and their
        // arguments are those of the protocols, and the tables of listeners have an entry for every event of the
        // versions we bind
        unsafe {
            let send = std::mem::transmute::<V, Marshal>(send);
            let display = (wl.wl_display_connect)(null());
            if display.is_null() {
                return Err("no compositor".into());
            }
            let news = Box::into_raw(Box::new(News { send: Some(send), destroy: Some(wl.wl_proxy_destroy), ..News::default() }));
            let d = news as V;
            let listen = |p: V, l: *const *const c_void| (wl.wl_proxy_add_listener)(p, l as _, d);
            let registry = send(display, 1, iface(c"wl_registry_interface"), 1, 0, null_mut::<c_void>());
            listen(registry, REGISTRY.0.as_ptr());
            (wl.wl_display_roundtrip)(display);
            let bind = |what: &CStr, i: *const Interface, version: u32| -> Result<V, String> {
                let what = what.to_string_lossy();
                let (name, _, have) =
                    (&*news).globals.iter().find(|g| g.1 == what).ok_or_else(|| format!("the compositor has no {what}"))?;
                let v = version.min(*have);
                Ok(send(registry, 0, i, v, 0, *name, (*i).0, v, null_mut::<c_void>()))
            };
            let compositor = bind(c"wl_compositor", iface(c"wl_compositor_interface"), 3)?;
            let shell = bind(c"wl_shell", iface(c"wl_shell_interface"), 1)?;
            let output = bind(c"wl_output", iface(c"wl_output_interface"), 2)?;
            let seat = bind(c"wl_seat", iface(c"wl_seat_interface"), 3)?;
            listen(output, ON_OUTPUT.0.as_ptr());
            listen(seat, SEAT.0.as_ptr());
            let ext = bind(c"qt_surface_extension", &EXT, 1).unwrap_or(null_mut());
            (wl.wl_display_roundtrip)(display); // the screen's size and what the seat can do
            if (*news).has_touch {
                let t = send(seat, 2, iface(c"wl_touch_interface"), 3, 0, null_mut::<c_void>());
                listen(t, TOUCH.0.as_ptr());
            }
            if (*news).has_keys {
                let k = send(seat, 1, iface(c"wl_keyboard_interface"), 3, 0, null_mut::<c_void>());
                listen(k, KEYS.0.as_ptr());
            }
            let (w, _) = (*news).size;
            if w == 0 {
                return Err("the compositor did not say how large the screen is".into());
            }
            let callback = iface(c"wl_callback_interface");
            let (surface, egl_window) = (null_mut(), null_mut());
            Ok(Window {
                wl,
                send,
                egl,
                interface,
                lib,
                display,
                compositor,
                shell,
                ext,
                callback,
                surface,
                parts: vec![],
                egl_window,
                news,
            })
        }
    }
    /// Opens a window that fills the screen and returns it as EGL wants it.
    pub fn open(&mut self, title: &str, app_id: &str) -> Result<V, String> {
        self.close();
        let iface = |n: &CStr| (self.interface)(&self.lib, n);
        let (title, app_id) = (CString::new(title).map_err(|e| e.to_string())?, CString::new(app_id).map_err(|e| e.to_string())?);
        let d = self.news as V;
        // SAFETY: as in connect()
        unsafe {
            let listen = |p: V, l: *const *const c_void| (self.wl.wl_proxy_add_listener)(p, l as _, d);
            let surface = (self.send)(self.compositor, 0, iface(c"wl_surface_interface"), 3, 0, null_mut::<c_void>());
            // Not xdg_wm_base: the phone's compositor puts such windows below the notch. Its own apps use wl_shell
            // and get the whole screen.
            let window = (self.send)(self.shell, 0, iface(c"wl_shell_surface_interface"), 1, 0, null_mut::<c_void>(), surface);
            listen(window, ON_SHELL.0.as_ptr());
            self.parts = vec![window];
            if !self.ext.is_null() {
                let seen = (self.send)(self.ext, 0, &SEEN, 1, 0, null_mut::<c_void>(), surface);
                listen(seen, ON_SEEN.0.as_ptr());
                self.parts.push(seen);
            }
            (self.send)(window, 8, null(), 1, 0, title.as_ptr());
            (self.send)(window, 9, null(), 1, 0, app_id.as_ptr());
            (self.send)(window, 3, null(), 1, 0); // toplevel
                                                  // nothing shines through: the compositor need not draw what lies behind
            let region = (self.send)(self.compositor, 1, iface(c"wl_region_interface"), 3, 0, null_mut::<c_void>());
            let (w, h) = self.news().size;
            (self.send)(region, 1, null(), 3, 0, 0, 0, w, h); // add
            (self.send)(surface, 4, null(), 3, 0, region); // set_opaque_region, counts from the first frame on
            (self.send)(region, 0, null(), 3, 1); // destroyed, the surface keeps a copy
            let n = self.news();
            (n.flying, n.closed, n.hidden) = (0, false, false);
            n.touches.clear();
            n.keys.clear();
            n.held.clear();
            self.surface = surface;
            self.egl_window = (self.egl.wl_egl_window_create)(surface, w, h);
        }
        Ok(self.egl_window)
    }
    /// The window goes away, the connection stays. Nothing may draw into it any more.
    pub fn close(&mut self) {
        if self.surface.is_null() {
            return;
        }
        // SAFETY: each is ours and destroyed once, the surface last; 1 is WL_MARSHAL_FLAG_DESTROY
        unsafe {
            (self.egl.wl_egl_window_destroy)(self.egl_window);
            for p in self.parts.drain(..) {
                (self.wl.wl_proxy_destroy)(p);
            }
            (self.send)(self.surface, 0, null(), 3, 1);
            (self.wl.wl_display_flush)(self.display);
        }
        (self.surface, self.egl_window) = (null_mut(), null_mut());
    }
    pub fn news(&mut self) -> &mut News {
        news(self.news as V)
    }
    /// From the next frame on the content is turned by so many quarters, see `App::turned`. The frame itself stays as large
    /// as the screen: the compositor only wants to know where its edges, messages and menus belong.
    pub fn turned(&mut self, by: usize) {
        // SAFETY: wl_surface.set_buffer_transform on our live surface; the quarters are wl_output's transforms
        unsafe { (self.send)(self.surface, 7, null(), 3, 0, by as c_int) };
    }
    /// Asks to be told when the frame that comes next is on the screen.
    pub fn ask_frame(&mut self) {
        self.news().flying += 1;
        // SAFETY: wl_surface.frame on our live surface
        unsafe {
            let cb = (self.send)(self.surface, 3, self.callback, 3, 0, null_mut::<c_void>());
            (self.wl.wl_proxy_add_listener)(cb, ON_FRAME.0.as_ptr() as _, self.news as V);
        }
    }
    /// Sleeps until the compositor has news, `wake` can be read, or the time is over.
    pub fn wait(&mut self, wake: c_int, timeout_ms: i32) -> Result<(), String> {
        // SAFETY: the reading dance of libwayland-client on our live display; two live pollfds
        unsafe {
            let d = self.display;
            while (self.wl.wl_display_prepare_read)(d) != 0 {
                (self.wl.wl_display_dispatch_pending)(d);
            }
            (self.wl.wl_display_flush)(d);
            // what was already waiting has been handled just now: look at it before sleeping
            let busy = !(*self.news).touches.is_empty() || !(*self.news).keys.is_empty() || (*self.news).closed;
            let mut f = [PollFd((self.wl.wl_display_get_fd)(d), 1, 0), PollFd(wake, 1, 0)];
            poll(f.as_mut_ptr(), 2, if busy { 0 } else { timeout_ms });
            if f[0].2 != 0 {
                (self.wl.wl_display_read_events)(d);
            } else {
                (self.wl.wl_display_cancel_read)(d);
            }
            (self.wl.wl_display_dispatch_pending)(d);
            match (self.wl.wl_display_get_error)(d) {
                0 => Ok(()),
                e => Err(format!("the compositor closed the connection: {e}")),
            }
        }
    }
}
