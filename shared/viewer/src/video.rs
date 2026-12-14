//! Plays a video through the phone's GStreamer. It picks the hardware decoder by itself, and the frames stay on the
//! graphics chip: the phone's texture sink hands them out as EGL images.
use std::cell::Cell;
use std::ffi::{c_char, c_int, CStr, CString};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::Duration;
use ui::api;
use ui::sys::{ms, now, Lib, V};
use ui::{Canvas, Tex, WHOLE};

api!(Gst {
    gst_init_check(V, V, V) -> c_int;
    gst_filename_to_uri(*const c_char, V) -> *mut c_char;
    gst_element_factory_make(*const c_char, *const c_char) -> V;
    gst_util_set_object_arg(V, *const c_char, *const c_char);
    g_object_set_property(V, *const c_char, *const GValue);
    g_value_init(*mut GValue, usize) -> *mut GValue;
    g_value_set_object(*mut GValue, V);
    g_value_set_pointer(*mut GValue, V);
    g_value_unset(*mut GValue);
    g_signal_connect_data(V, *const c_char, unsafe extern "C" fn(V, c_int, V), V, V, u32) -> u64;
    g_free(V);
    gst_element_set_state(V, c_int) -> c_int;
    gst_element_query_position(V, c_int, *mut i64) -> c_int;
    gst_element_query_duration(V, c_int, *mut i64) -> c_int;
    gst_element_seek_simple(V, c_int, c_int, i64) -> c_int;
    gst_element_get_bus(V) -> V;
    gst_bus_set_sync_handler(V, unsafe extern "C" fn(V, V, V) -> c_int, V, V);
    gst_bus_pop_filtered(V, c_int) -> V;
    gst_message_parse_error(V, *mut *mut Trouble, V);
    gst_mini_object_unref(V);
    gst_object_unref(V);
    gst_element_get_static_pad(V, *const c_char) -> V;
    gst_pad_get_current_caps(V) -> V;
    gst_caps_get_structure(V, u32) -> V;
    gst_structure_get_int(V, *const c_char, *mut c_int) -> c_int;
    gst_structure_get_string(V, *const c_char) -> *const c_char;
    gst_pad_add_probe(V, u32, unsafe extern "C" fn(V, *mut Passing, V) -> c_int, V, V) -> u64;
    gst_mini_object_make_writable(V) -> V;
    gst_buffer_get_size(V) -> usize;
    gst_buffer_extract(V, usize, *mut u8, usize) -> usize;
    gst_buffer_fill(V, usize, *const u8, usize) -> usize;
    nemo_gst_video_texture_acquire_frame(V) -> c_int;
    nemo_gst_video_texture_bind_frame(V, *mut V) -> c_int;
    nemo_gst_video_texture_unbind_frame(V);
    nemo_gst_video_texture_release_frame(V, V);
});
#[repr(C)]
#[derive(Default)]
struct GValue([u64; 3]);
#[repr(C)]
struct Trouble {
    domain: u32,
    code: c_int,
    message: *const c_char,
}
/// What goes through a pad; GStreamer's has more after it.
#[repr(C)]
struct Passing {
    what: u32,
    id: u64,
    data: V,
}
/// Nanoseconds.
const TIME: c_int = 3;
const PAUSED: c_int = 3;
const PLAYING: c_int = 4;
/// So long a picture from another time may take to arrive.
const PATIENCE: i64 = 3_000_000_000;

fn gst() -> Result<&'static Gst, String> {
    static G: OnceLock<Result<Gst, String>> = OnceLock::new();
    let load = || {
        let l = Lib::open(c"libgstnemointerfaces-1.0.so.0")?;
        let g = Gst::load(|n| l.sym(n))?;
        // SAFETY: without arguments there is nothing to keep alive
        (unsafe { (g.gst_init_check)(null_mut(), null_mut(), null_mut()) } != 0).then_some(g).ok_or("GStreamer does not start".into())
    };
    G.get_or_init(load).as_ref().map_err(String::clone)
}

// ponytail: one video at a time, so one flag for all
static NEW: AtomicBool = AtomicBool::new(false);
/// All pictures that ever came: the helper waits for the next one.
static CAME: AtomicU32 = AtomicU32::new(0);
unsafe extern "C" fn frame_ready(_: V, frame: c_int, _: V) {
    NEW.store(frame >= 0, Relaxed);
    if frame >= 0 {
        CAME.fetch_add(1, Relaxed);
    }
    ui::wake();
}
/// An end or an error must wake the window as well. 1: the message stays on the bus for `poll`.
unsafe extern "C" fn message(_: V, _: V, _: V) -> c_int {
    ui::wake();
    1
}

/// Sound that starts in the middle of a wave is a click: the first samples after each jump grow from nothing.
static HEARD: AtomicU32 = AtomicU32::new(0);
const FADE: f32 = 0.04;
const BUFFER: u32 = 16;
const FLUSH: u32 = 256;
unsafe extern "C" fn sound(pad: V, p: *mut Passing, _: V) -> c_int {
    let Ok(g) = gst() else { return 1 };
    // SAFETY: GStreamer calls it with what is passing the pad; the buffer is made ours before it is changed
    unsafe {
        if (*p).what & BUFFER == 0 {
            HEARD.store(0, Relaxed);
            return 1;
        }
        let caps = (g.gst_pad_get_current_caps)(pad);
        if caps.is_null() {
            return 1;
        }
        let s = (g.gst_caps_get_structure)(caps, 0);
        let (mut rate, mut channels, format) = (0, 0, (g.gst_structure_get_string)(s, c"format".as_ptr()));
        (g.gst_structure_get_int)(s, c"rate".as_ptr(), &mut rate);
        (g.gst_structure_get_int)(s, c"channels".as_ptr(), &mut channels);
        let float = !format.is_null() && CStr::from_ptr(format) == c"F32LE";
        let known = float || (!format.is_null() && CStr::from_ptr(format) == c"S16LE");
        (g.gst_mini_object_unref)(caps);
        let (done, all) = (HEARD.load(Relaxed), (rate as f32 * FADE) as u32);
        if !known || channels < 1 || done >= all {
            return 1;
        }
        (*p).data = (g.gst_mini_object_make_writable)((*p).data);
        let frame = channels as usize * if float { 4 } else { 2 };
        let mut bytes = vec![0; (g.gst_buffer_get_size)((*p).data).min((all - done) as usize * frame)];
        (g.gst_buffer_extract)((*p).data, 0, bytes.as_mut_ptr(), bytes.len());
        fade(&mut bytes, frame, float, done, all);
        (g.gst_buffer_fill)((*p).data, 0, bytes.as_ptr(), bytes.len());
        HEARD.store(done + (bytes.len() / frame) as u32, Relaxed);
    }
    1
}
/// `bytes` starts `done` samples after the silence, and at `all` the sound is as loud as it should be.
fn fade(bytes: &mut [u8], frame: usize, float: bool, done: u32, all: u32) {
    for (i, samples) in bytes.chunks_exact_mut(frame).enumerate() {
        let k = ((done as f32 + i as f32) / all as f32).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        if float {
            for b in samples.as_chunks_mut::<4>().0 {
                *b = (f32::from_le_bytes(*b) * k).to_le_bytes();
            }
        } else {
            for b in samples.as_chunks_mut::<2>().0 {
                *b = ((i16::from_le_bytes(*b) as f32 * k) as i16).to_le_bytes();
            }
        }
    }
}

/// What the decoder should do next. A newer wish takes the place of an older one.
#[derive(Default)]
struct Wish {
    /// Milliseconds, and whether exactly there.
    seek: Option<(i64, bool)>,
    play: Option<bool>,
    close: bool,
    /// It is at work on one.
    busy: bool,
}
type Wishes = Arc<(Mutex<Wish>, Condvar)>;
/// The helper of one video: the decoder may take a tenth of a second for a jump, and nobody should wait for it.
fn help(pipe: usize, wishes: &Wishes) {
    let Ok(g) = gst() else { return };
    // SAFETY: the pipeline lives until this helper has closed it
    let state = |s| unsafe { (g.gst_element_set_state)(pipe as V, s) };
    loop {
        let mut w = wishes.0.lock().unwrap_or_else(PoisonError::into_inner);
        w.busy = false;
        while w.seek.is_none() && w.play.is_none() && !w.close {
            w = wishes.1.wait(w).unwrap_or_else(PoisonError::into_inner);
        }
        if w.close {
            return;
        }
        let (seek, play) = (w.seek.take(), w.play.take());
        w.busy = true;
        drop(w);
        if play == Some(false) {
            state(PAUSED);
        }
        if let Some((ms, exact)) = seek {
            let came = CAME.load(Relaxed);
            // SAFETY: as above. 1 throws away what waits, 2 is exact, 4 a key frame
            unsafe { (g.gst_element_seek_simple)(pipe as V, TIME, if exact { 1 | 2 } else { 1 | 4 }, ms * 1_000_000) };
            // under the finger each picture is shown before the next one is looked for
            for _ in 0..if exact { 0 } else { 60 } {
                if CAME.load(Relaxed) != came || wishes.0.lock().is_ok_and(|w| w.close || w.seek.is_some_and(|s| s.1)) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        if play == Some(true) {
            state(PLAYING);
        }
    }
}

pub struct Video {
    path: PathBuf,
    pipe: V,
    sink: V,
    bus: V,
    pub playing: bool,
    ended: bool,
    /// The last frame, as it is stored: a video taken upright is turned only when it is drawn.
    pub tex: Option<Tex>,
    /// Frames that were shown, for measurements.
    pub frames: u32,
    last_frame: i64,
    /// Once the first frame is there: go to this time, and play on or not.
    start: Option<(i64, bool)>,
    /// Where it was sent to, and since when: until the picture from there arrives the decoder says that it is at 0.
    sent: Option<(i64, i64)>,
    /// A finger is on the time: the video rests meanwhile, although it is `playing`.
    held: bool,
    wishes: Wishes,
    length: Cell<i64>,
    size: (i32, i32),
}
impl Video {
    /// Starts to play it. Call it on the drawing thread.
    pub fn open(path: &Path) -> Result<Video, String> {
        let g = gst()?;
        let name = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|_| "a zero in the name")?;
        // SAFETY: GStreamer's own rules: names end in zero, a GValue starts as zeros and is set up before its use, the
        // sink is kept by the pipeline, which lives until `drop`
        unsafe {
            let uri = (g.gst_filename_to_uri)(name.as_ptr(), null_mut());
            // not the older `playbin`: it announces the video twice to the phone's decoder, which then waits forever
            let pipe = (g.gst_element_factory_make)(c"playbin3".as_ptr(), null());
            let sink = (g.gst_element_factory_make)(c"droidvideotexturesink".as_ptr(), null());
            if uri.is_null() || pipe.is_null() || sink.is_null() {
                return Err("the phone's player is missing".into());
            }
            let set = |object: V, name: &CStr, kind: usize, fill: unsafe extern "C" fn(*mut GValue, V), to: V| {
                let mut v = GValue::default();
                (g.g_value_init)(&mut v, kind << 2);
                fill(&mut v, to);
                (g.g_object_set_property)(object, name.as_ptr(), &v);
                (g.g_value_unset)(&mut v);
            };
            set(sink, c"egl-display", 17, g.g_value_set_pointer, ui::display());
            set(pipe, c"video-sink", 20, g.g_value_set_object, sink);
            let ear = (g.gst_element_factory_make)(c"pulsesink".as_ptr(), null());
            if !ear.is_null() {
                set(pipe, c"audio-sink", 20, g.g_value_set_object, ear);
                let pad = (g.gst_element_get_static_pad)(ear, c"sink".as_ptr());
                HEARD.store(0, Relaxed);
                (g.gst_pad_add_probe)(pad, BUFFER | FLUSH, sound, null_mut(), null_mut());
                (g.gst_object_unref)(pad);
            }
            (g.gst_util_set_object_arg)(pipe, c"uri".as_ptr(), uri);
            (g.g_free)(uri as V);
            // the decoder's own frames, without converting them
            (g.gst_util_set_object_arg)(pipe, c"flags".as_ptr(), c"video+audio+soft-volume+native-video".as_ptr());
            (g.g_signal_connect_data)(sink, c"frame-ready".as_ptr(), frame_ready, null_mut(), null_mut(), 0);
            let bus = (g.gst_element_get_bus)(pipe);
            (g.gst_bus_set_sync_handler)(bus, message, null_mut(), null_mut());
            NEW.store(false, Relaxed);
            let path = path.to_owned();
            let v = Video {
                path,
                pipe,
                sink,
                bus,
                playing: true,
                ended: false,
                tex: None,
                frames: 0,
                last_frame: now(),
                start: None,
                sent: None,
                held: false,
                wishes: Wishes::default(),
                length: Cell::new(0),
                size: (0, 0),
            };
            let started = (g.gst_element_set_state)(pipe, PLAYING) != 0;
            let (pipe, bus, wishes) = (pipe as usize, bus as usize, v.wishes.clone());
            std::thread::spawn(move || {
                help(pipe, &wishes);
                // the last use of both; 1 is the state in which an element may be given back
                (g.gst_element_set_state)(pipe as V, 1);
                (g.gst_object_unref)(bus as V);
                (g.gst_object_unref)(pipe as V);
            });
            if !started {
                return Err(v.poll().err().unwrap_or("the video does not start".into()));
            }
            Ok(v)
        }
    }
    /// True: the end is reached.
    fn poll(&self) -> Result<bool, String> {
        let g = gst()?;
        // SAFETY: the bus lives as long as we do; what comes from it is ours to give back
        unsafe {
            let bad = (g.gst_bus_pop_filtered)(self.bus, 2);
            if !bad.is_null() {
                let mut e = null_mut();
                (g.gst_message_parse_error)(bad, &mut e, null_mut());
                let why = CStr::from_ptr((*e).message).to_string_lossy().into_owned();
                (g.gst_mini_object_unref)(bad);
                return Err(why); // the few bytes of the error are never freed
            }
            let end = (g.gst_bus_pop_filtered)(self.bus, 1);
            if !end.is_null() {
                (g.gst_mini_object_unref)(end);
            }
            Ok(!end.is_null())
        }
    }
    /// With every frame of the window: takes over the decoder's newest frame and what it has to say.
    pub fn step(&mut self, c: &mut Canvas) -> Result<(), String> {
        let g = gst()?;
        let (at, length) = self.time();
        // some videos never say that they ended: the decoder keeps their last frames to itself
        let stuck = self.playing && !self.held && length > 0 && at > length - 1000 && ms(now() - self.last_frame) > 500.0;
        if self.poll()? || stuck {
            (self.playing, self.ended) = (false, true);
        }
        if !NEW.swap(false, Relaxed) {
            return Ok(());
        }
        self.last_frame = now();
        if let Some((at, on)) = self.start.take() {
            self.playing = on;
            self.seek(at, true);
        }
        if !self.waiting() && self.sent.is_some_and(|s| (self.position() - s.0).abs() < 1000) {
            self.sent = None;
        }
        // SAFETY: the sink's order of calls: acquire, bind, use the image, unbind, release. The image is copied at once.
        // The decoder gets the buffer back when the sink has the next frame, long after the copy is done.
        unsafe {
            if self.size.0 == 0 {
                let pad = (g.gst_element_get_static_pad)(self.sink, c"sink".as_ptr());
                let caps = (g.gst_pad_get_current_caps)(pad);
                if !caps.is_null() {
                    let s = (g.gst_caps_get_structure)(caps, 0);
                    (g.gst_structure_get_int)(s, c"width".as_ptr(), &mut self.size.0);
                    (g.gst_structure_get_int)(s, c"height".as_ptr(), &mut self.size.1);
                    (g.gst_mini_object_unref)(caps);
                }
                (g.gst_object_unref)(pad);
            }
            let (w, h) = self.size;
            if w <= 0 || h <= 0 || (g.nemo_gst_video_texture_acquire_frame)(self.sink) == 0 {
                return Ok(());
            }
            let mut image = null_mut();
            if (g.nemo_gst_video_texture_bind_frame)(self.sink, &mut image) != 0 && !image.is_null() {
                // at most as many pixels as the screen can show
                let k = (2272.0 / w.max(h) as f32).min(1.0);
                self.tex = Some(c.copy(&Tex::borrowed(image, w, h), WHOLE, (w as f32 * k) as i32, (h as f32 * k) as i32));
                self.frames += 1;
                (g.nemo_gst_video_texture_unbind_frame)(self.sink);
            }
            (g.nemo_gst_video_texture_release_frame)(self.sink, null_mut());
        }
        Ok(())
    }
    /// When to look again whether it has ended, in ns from now.
    pub fn rest(&self) -> i64 {
        let (at, length) = self.time();
        (length - at).max(0) * 1_000_000 + 550_000_000 + if self.sent.is_some() { PATIENCE } else { 0 }
    }
    pub fn play(&mut self, on: bool) {
        self.last_frame = now();
        if on && self.ended {
            self.again(0, true);
        } else {
            self.playing = on;
            self.wish(|w| w.play = Some(on));
        }
    }
    fn wish(&self, f: impl FnOnce(&mut Wish)) {
        f(&mut self.wishes.0.lock().unwrap_or_else(PoisonError::into_inner));
        self.wishes.1.notify_one();
    }
    /// The decoder is not yet where it was sent last.
    fn waiting(&self) -> bool {
        let w = self.wishes.0.lock().unwrap_or_else(PoisonError::into_inner);
        w.busy || w.seek.is_some()
    }
    /// Milliseconds. `exact` costs the decoder up to a second of video. Without it the nearest key frame is shown, for a
    /// finger that moves: the video rests until the exact time comes.
    pub fn seek(&mut self, ms: i64, exact: bool) {
        let (at, length) = self.time();
        if let Some(s) = &mut self.start {
            s.0 = ms;
        } else if !self.held && at > length - 1000 {
            // near its end the decoder may wait forever, and with it whoever asks it for something
            if exact {
                self.again(ms, self.playing);
            }
        } else {
            let ms = if exact { ms } else { ms.min(length - 1000) };
            self.held = !exact;
            self.last_frame = now();
            self.sent = Some((ms, now()));
            let on = exact && self.playing;
            self.wish(|w| (w.seek, w.play) = (Some((ms, exact)), Some(on)));
        }
    }
    /// From the beginning with a new decoder, then on to this time.
    fn again(&mut self, at: i64, on: bool) {
        match Video::open(&self.path) {
            Ok(v) => {
                let mut old = std::mem::replace(self, v);
                (self.tex, self.frames, self.length) = (old.tex.take(), old.frames, old.length.clone());
                self.start = (at > 0 || !on).then_some((at, on));
            }
            Err(e) => eprintln!("{}: {e}", self.path.display()),
        }
    }
    /// Where the decoder says that it is, in milliseconds.
    fn position(&self) -> i64 {
        let mut at = 0;
        if let Ok(g) = gst() {
            // SAFETY: the pipeline lives until `drop`; the call fills in a live number or leaves it
            unsafe { (g.gst_element_query_position)(self.pipe, TIME, &mut at) };
        }
        at.max(0) / 1_000_000
    }
    /// Where it is and how long it is, in milliseconds.
    pub fn time(&self) -> (i64, i64) {
        if let (0, Ok(g)) = (self.length.get(), gst()) {
            let mut length = 0;
            // SAFETY: as in `position`
            unsafe { (g.gst_element_query_duration)(self.pipe, TIME, &mut length) };
            if length > 0 {
                self.length.set(length / 1_000_000);
            }
        }
        let sent = self.sent.filter(|s| now() - s.1 < PATIENCE).map(|s| s.0);
        let at = if self.ended { self.length.get() } else { self.start.map(|s| s.0).or(sent).unwrap_or_else(|| self.position()) };
        (at, self.length.get())
    }
}
impl Drop for Video {
    /// Closing the decoder takes a while: the helper does it.
    fn drop(&mut self) {
        self.wish(|w| w.close = true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sound_grows_from_nothing() {
        let loud = |n: usize| [20_000i16, -20_000].iter().cycle().take(n * 2).flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>();
        // in two parts, as the buffers come
        let (mut a, mut b) = (loud(60), loud(60));
        fade(&mut a, 4, false, 0, 100);
        fade(&mut b, 4, false, 60, 100);
        let left: Vec<i32> = [a, b].concat().chunks_exact(4).map(|s| i16::from_le_bytes([s[0], s[1]]) as i32).collect();
        assert_eq!((left[0], left[110]), (0, 20_000));
        assert!(left.windows(2).all(|w| (0..400).contains(&(w[1] - w[0]))), "{left:?}");
    }
}
