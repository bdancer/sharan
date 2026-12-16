//! Everything on the screen is a rectangle with round corners: filled, outlined, a letter, or a picture.
//! A frame is collected as one list of corners and drawn in a few calls.
use crate::anim::Anim;
use crate::api;
use crate::fonts::{self, Others};
use crate::icon::Icon;
use crate::sys::{Lib, V};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::marker::PhantomData;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use swash::scale::{Render, ScaleContext, Source};
use swash::shape::{Direction, ShapeContext};
use swash::text::Script;
use swash::{FontRef, GlyphId};

api!(Egl {
    eglGetDisplay(V) -> V;
    eglInitialize(V, *mut c_int, *mut c_int) -> u32;
    eglBindAPI(u32) -> u32;
    eglChooseConfig(V, *const c_int, *mut V, c_int, *mut c_int) -> u32;
    eglCreateContext(V, V, V, *const c_int) -> V;
    eglCreateWindowSurface(V, V, V, *const c_int) -> V;
    eglCreatePbufferSurface(V, V, *const c_int) -> V;
    eglDestroySurface(V, V) -> u32;
    eglMakeCurrent(V, V, V, V) -> u32;
    eglSwapBuffers(V, V) -> u32;
    eglSwapInterval(V, c_int) -> u32;
    eglGetProcAddress(*const c_char) -> V;
    eglGetError() -> c_int;
});
api!(Gl {
    glGenTextures(c_int, *mut u32);
    glDeleteTextures(c_int, *const u32);
    glBindTexture(u32, u32);
    glTexParameteri(u32, u32, c_int);
    glTexImage2D(u32, c_int, c_int, c_int, c_int, c_int, u32, u32, *const u8);
    glTexSubImage2D(u32, c_int, c_int, c_int, c_int, c_int, u32, u32, *const u8);
    glPixelStorei(u32, c_int);
    glGenFramebuffers(c_int, *mut u32);
    glDeleteFramebuffers(c_int, *const u32);
    glBindFramebuffer(u32, u32);
    glFramebufferTexture2D(u32, u32, u32, u32, c_int);
    glCreateShader(u32) -> u32;
    glShaderSource(u32, c_int, *const *const c_char, *const c_int);
    glCompileShader(u32);
    glCreateProgram() -> u32;
    glAttachShader(u32, u32);
    glBindAttribLocation(u32, u32, *const c_char);
    glLinkProgram(u32);
    glGetProgramiv(u32, u32, *mut c_int);
    glGetProgramInfoLog(u32, c_int, *mut c_int, *mut c_char);
    glUseProgram(u32);
    glGetUniformLocation(u32, *const c_char) -> c_int;
    glUniform2f(c_int, f32, f32);
    glUniform4f(c_int, f32, f32, f32, f32);
    glGenBuffers(c_int, *mut u32);
    glBindBuffer(u32, u32);
    glBufferData(u32, isize, *const c_void, u32);
    glVertexAttribPointer(u32, c_int, u32, u8, c_int, usize);
    glEnableVertexAttribArray(u32);
    glEnable(u32);
    glBlendFuncSeparate(u32, u32, u32, u32);
    glViewport(c_int, c_int, c_int, c_int);
    glClearColor(f32, f32, f32, f32);
    glClear(u32);
    glDrawArrays(u32, c_int, c_int);
    glFinish();
    glReadPixels(c_int, c_int, c_int, c_int, u32, u32, *mut u8);
    glDisable(u32);
    glScissor(c_int, c_int, c_int, c_int);
});
struct Image {
    create: unsafe extern "C" fn(V, V, u32, V, *const c_int) -> V,
    destroy: unsafe extern "C" fn(V, V) -> u32,
    target: unsafe extern "C" fn(u32, V),
}
struct Table {
    egl: Egl,
    gl: Gl,
    image: Image,
    dpy: V,
}
// SAFETY: function pointers and the display's handle; drawing itself stays on one thread, see Tex
unsafe impl Send for Table {}
// SAFETY: as above
unsafe impl Sync for Table {}
static T: OnceLock<Table> = OnceLock::new();
fn t() -> &'static Table {
    T.get().expect("Canvas::new comes first")
}

const FLAT: u32 = 0x0DE1;
const EXTERNAL: u32 = 0x8D65;
const ATLAS: i32 = 1024;

/// A picture on the graphics chip. It may only be used and dropped on the drawing thread.
pub struct Tex {
    id: u32,
    kind: u32,
    image: V,
    pub w: i32,
    pub h: i32,
    _drawing_thread: PhantomData<*const ()>,
}
impl Tex {
    fn new(kind: u32, w: i32, h: i32) -> Tex {
        let gl = &t().gl;
        let mut id = 0;
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            (gl.glGenTextures)(1, &mut id);
            (gl.glBindTexture)(kind, id);
            for (k, v) in [(0x2801, 0x2601), (0x2800, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] {
                (gl.glTexParameteri)(kind, k, v); // linear, clamped to the edge
            }
        }
        Tex { id, kind, image: null_mut(), w, h, _drawing_thread: PhantomData }
    }
    /// From RGBA bytes, rows from the top.
    pub fn rgba(w: i32, h: i32, px: &[u8]) -> Tex {
        assert_eq!(px.len(), (w * h * 4) as usize);
        let x = Tex::new(FLAT, w, h);
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe { (t().gl.glTexImage2D)(FLAT, 0, 0x1908, w, h, 0, 0x1908, 0x1401, px.as_ptr()) };
        x
    }
    /// Shows an EGLImage that someone else made, for `display()`, and destroys. Only for `Canvas::copy`.
    ///
    /// # Safety
    /// `image` is valid until this picture is dropped.
    pub unsafe fn borrowed(image: V, w: i32, h: i32) -> Tex {
        let x = Tex::new(EXTERNAL, w, h);
        // SAFETY: the caller keeps the image alive; a call on the drawing thread (see Tex)
        unsafe { (t().image.target)(EXTERNAL, image) };
        x
    }
    /// Shows a buffer of the camera or the video decoder without copying it.
    ///
    /// # Safety
    /// `buffer` is a valid ANativeWindowBuffer, and its contents stay untouched until two frames after the last use.
    pub unsafe fn external(buffer: V, w: i32, h: i32) -> Result<Tex, String> {
        // SAFETY: the caller keeps the buffer alive; the rest are calls on the drawing thread (see Tex)
        unsafe {
            let i = &t().image;
            let image = (i.create)(t().dpy, null_mut(), 0x3140, buffer, [0x30D2, 1, 0x3038].as_ptr());
            if image.is_null() {
                return Err(format!("eglCreateImageKHR: 0x{:x}", (t().egl.eglGetError)()));
            }
            let mut x = Tex::new(EXTERNAL, w, h);
            x.image = image;
            (i.target)(EXTERNAL, image);
            Ok(x)
        }
    }
}
impl Drop for Tex {
    fn drop(&mut self) {
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            (t().gl.glDeleteTextures)(1, &self.id);
            if !self.image.is_null() {
                (t().image.destroy)(t().dpy, self.image);
            }
        }
    }
}

/// The EGL display of the window, for a video decoder.
pub fn display() -> V {
    t().dpy
}

/// A large picture on its way to the graphics chip, some rows with every frame, so that no frame waits for all of it.
pub struct Upload {
    tex: Tex,
    px: Vec<u8>,
    row: i32,
}
impl Upload {
    /// RGBA bytes, rows from the top.
    pub fn new(w: i32, h: i32, px: Vec<u8>) -> Upload {
        assert_eq!(px.len(), (w * h * 4) as usize);
        let tex = Tex::new(FLAT, w, h);
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe { (t().gl.glTexImage2D)(FLAT, 0, 0x1908, w, h, 0, 0x1908, 0x1401, null()) };
        Upload { tex, px, row: 0 }
    }
    /// Copies rows worth at most `budget` bytes (one row at least) and takes them off it. True: all are there.
    pub fn step(&mut self, budget: &mut usize) -> bool {
        let row = self.tex.w as usize * 4;
        let rows = (*budget / row).clamp(1, (self.tex.h - self.row) as usize) as i32;
        let from = self.row as usize * row;
        // SAFETY: OpenGL calls on the drawing thread (see Tex); the rows lie inside `px`, see `new`
        unsafe {
            (t().gl.glBindTexture)(FLAT, self.tex.id);
            (t().gl.glTexSubImage2D)(FLAT, 0, 0, self.row, self.tex.w, rows, 0x1908, 0x1401, self.px[from..].as_ptr());
        }
        self.row += rows;
        *budget = budget.saturating_sub(rows as usize * row);
        self.row == self.tex.h
    }
    /// Once `step` said true.
    pub fn done(self) -> Tex {
        self.tex
    }
}

/// In units: 387 across the screen, whatever its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub const fn around(cx: f32, cy: f32, w: f32, h: f32) -> Rect {
        Rect { x: cx - w / 2.0, y: cy - h / 2.0, w, h }
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    /// Grown (or shrunk) by `d` on every side.
    pub fn grow(&self, d: f32) -> Rect {
        Rect { x: self.x - d, y: self.y - d, w: self.w + 2.0 * d, h: self.h + 2.0 * d }
    }
    /// The way from here to `b`, for a picture that grows out of its place.
    pub fn to(&self, b: Rect, k: f32) -> Rect {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Rect { x: m(self.x, b.x), y: m(self.y, b.y), w: m(self.w, b.w), h: m(self.h, b.h) }
    }
}

pub type Color = [f32; 4];
pub const WHITE: Color = [1.0; 4];
pub const fn rgb(c: u32) -> Color {
    [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0]
}
/// The color, `a` times as strong.
pub const fn fade(c: Color, a: f32) -> Color {
    [c[0], c[1], c[2], c[3] * a]
}

/// Which part of a picture is shown, as its corners: top left, top right, bottom right, bottom left.
pub type Part = [[f32; 2]; 4];
pub const WHOLE: Part = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// The largest middle part of a `w` x `h` picture that fills a place `aspect` (width / height) wide. The stored
/// picture is turned clockwise by `turn` quarters first, then mirrored.
pub fn cover(w: i32, h: i32, aspect: f32, turn: usize, mirror: bool) -> Part {
    let have = if turn % 2 == 1 { h as f32 / w as f32 } else { w as f32 / h as f32 };
    // what stays visible of the turned picture's width and height
    let (sx, sy) = if have > aspect { (aspect / have, 1.0) } else { (1.0, have / aspect) };
    let (sx, sy) = if turn % 2 == 1 { (sy, sx) } else { (sx, sy) };
    let (x, y) = ((1.0 - sx) / 2.0, (1.0 - sy) / 2.0);
    let c = [[x, y], [x + sx, y], [x + sx, y + sy], [x, y + sy]];
    let mut p = [0, 1, 2, 3].map(|i| c[(i + 4 - turn % 4) % 4]);
    if mirror {
        p.swap(0, 1);
        p.swap(2, 3);
    }
    p
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Weight {
    Medium,
    Semibold,
}

/// Size in units, and weight.
pub type Style = (f32, Weight);

const FLOATS: usize = 15;
const VERTEX: &CStr = c"attribute vec2 a_at;attribute vec2 a_in;attribute vec4 a_box;attribute vec3 a_uv;attribute vec4 a_col;
uniform vec2 size;varying vec2 v_in;varying vec4 v_box;varying vec3 v_uv;varying vec4 v_col;
void main(){gl_Position=vec4(a_at/size*2.-1.,0.,1.);gl_Position.y=-gl_Position.y;v_in=a_in;v_box=a_box;v_uv=a_uv;v_col=a_col;}";
// v_box: half size, corner, line width. v_uv.z: 0 shape, 1 letter, 2 picture
const FRAGMENT: &str = "precision highp float;uniform SAMPLER s;varying vec2 v_in;varying vec4 v_box;varying vec3 v_uv;varying vec4 v_col;
void main(){vec4 c=v_col;
 if(v_uv.z>.5&&v_uv.z<1.5){c.a*=texture2D(s,v_uv.xy).a;}
 else{if(v_uv.z>1.5)c*=texture2D(s,v_uv.xy);
  vec2 q=abs(v_in)-v_box.xy+v_box.z;float d=length(max(q,0.))+min(max(q.x,q.y),0.)-v_box.z;
  if(v_box.w>0.)d=abs(d+v_box.w*.5)-v_box.w*.5;
  c.a*=clamp(.5-d,0.,1.);}
 gl_FragColor=c;}";

/// A photo's edit, drawn by the graphics chip: the twin of `Look` in shared/library, edits.rs. Only for pictures.
const EDITED: &str = "precision highp float;uniform sampler2D s;uniform vec4 a;uniform vec4 b;uniform vec4 within;
varying vec2 v_in;varying vec4 v_box;varying vec3 v_uv;varying vec4 v_col;
float tone(float x){x=clamp(x,0.,1.);x=pow(x,exp2(-a.x));float s=x*x*(3.-2.*x);
 x=a.y>=0.?x+(s-x)*a.y:x+(.5+(x-.5)*.5-x)*(-a.y);
 x+=a.w*.25*6.75*x*(1.-x)*(1.-x);x+=a.z*.25*6.75*x*x*(1.-x);return clamp(x,0.,1.);}
void main(){vec2 uv=v_uv.xy;vec4 t=texture2D(s,uv);
 vec3 c=t.rgb*vec3(1.+.2*b.y,1.-.15*b.z,1.-.2*b.y);c=vec3(tone(c.r),tone(c.g),tone(c.b));
 float l=dot(c,vec3(.2126,.7152,.0722));
 vec2 p=within.xy+(v_in/v_box.xy*.5+.5)*within.zw;float d=min(length((p-.5)*2.)/1.41421356,1.);
 t.rgb=clamp((l+(c-l)*(1.+b.x))*(1.-.6*b.w*smoothstep(.35,1.,d)),0.,1.);
 if(uv.x<0.||uv.y<0.||uv.x>1.||uv.y>1.)t.a=0.;
 vec4 o=v_col*t;
 vec2 q=abs(v_in)-v_box.xy+v_box.z;float e=length(max(q,0.))+min(max(q.x,q.y),0.)-v_box.z;
 o.a*=clamp(.5-e,0.,1.);gl_FragColor=o;}";

/// How a picture is drawn edited: light, contrast, highlights, shadows, color, warmth, tint and vignette (-1 to 1), and
/// which part of the edited picture the rectangle shows (left, top, width, height, 0 to 1), for the vignette. Outside
/// the picture (a part beyond 0 to 1) nothing is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edited {
    pub look: [f32; 8],
    pub within: [f32; 4],
}

struct Glyph {
    uv: [f32; 4],
    w: f32,
    h: f32,
    left: f32,
    top: f32,
}
struct Batch {
    tex: u32,
    kind: u32,
    clip: Option<Rect>,
    edit: Option<Edited>,
    end: usize,
}

/// Units beside the notch that stay free when the phone lies on its side: it ends at 24.75.
const NOTCH: f32 = 27.0;
const SPIN_MS: f32 = 280.0;
/// How what is drawn lies on the screen, all in pixels. The screen itself never turns: it takes every picture upright.
#[derive(Clone, Copy)]
struct Turn {
    /// Quarters clockwise that the phone is turned away from upright.
    by: usize,
    screen: (f32, f32),
    notch: f32,
    /// Sine and cosine of the angle that is still missing while it turns.
    spin: (f32, f32),
}
impl Turn {
    fn upright(w: i32, h: i32) -> Turn {
        Turn { by: 0, screen: (w as f32, h as f32), notch: (NOTCH * w as f32 / 387.0).round(), spin: (0.0, 1.0) }
    }
    /// The size of the canvas.
    fn size(&self) -> (f32, f32) {
        let (w, h) = self.screen;
        if self.by % 2 == 1 {
            (h - self.notch, w)
        } else {
            (w, h)
        }
    }
    /// From a place on the canvas to the one on the screen.
    fn to(&self, x: f32, y: f32) -> (f32, f32) {
        let ((w, h), (sin, cos)) = (self.screen, self.spin);
        let (x, y) = match self.by {
            1 => (y, h - x),
            3 => (w - y, x + self.notch),
            _ => (x, y),
        };
        if sin == 0.0 {
            return (x, y);
        }
        let (dx, dy) = (x - w / 2.0, y - h / 2.0);
        (w / 2.0 + dx * cos - dy * sin, h / 2.0 + dx * sin + dy * cos)
    }
    /// And back, for a finger.
    fn from(&self, x: f32, y: f32) -> (f32, f32) {
        match self.by {
            1 => (self.screen.1 - y, x),
            3 => (y - self.notch, self.screen.0 - x),
            _ => (x, y),
        }
    }
}

/// What an app draws on: sizes in units, `w` is 387, or more if the app turns with the phone.
pub struct Canvas {
    pub w: f32,
    pub h: f32,
    /// Pixels per unit.
    pub scale: f32,
    config: V,
    context: V,
    surface: V,
    turn: Turn,
    spin: Anim,
    programs: [(u32, c_int); 2],
    /// For edited pictures, made when it is first needed: the program, and its `size`, `a`, `b` and `within`. None: it
    /// could not be made, and edited pictures are drawn as they are.
    edit_program: Option<Option<(u32, [c_int; 4])>>,
    /// What `quad` gives to its picture.
    edit: Option<Edited>,
    /// Medium, semibold, icons, filled icons.
    fonts: [FontRef<'static>; 4],
    /// The phone's fonts for the letters that Inter has not, from `fonts::FIRST` on.
    others: Others,
    shaping: ShapeContext,
    scaling: ScaleContext,
    glyphs: HashMap<(GlyphId, u8, u16), Glyph>,
    atlas: Tex,
    /// Full ones that the frame being collected still needs.
    full: Vec<Tex>,
    shelf: (i32, i32, i32),
    corners: Vec<f32>,
    batches: Vec<Batch>,
    clip: Option<Rect>,
}
impl Canvas {
    /// Everything for drawing but the window: `display` is the Wayland display, `w` x `h` the screen.
    pub(crate) fn new(display: V, w: i32, h: i32) -> Result<Canvas, String> {
        Canvas::of_kind(4, display, w, h)
    }
    /// A picture in memory instead of a window.
    pub(crate) fn offscreen(w: i32, h: i32) -> Result<Canvas, String> {
        std::env::set_var("EGL_PLATFORM", "surfaceless"); // Mesa's, without any display
        let mut c = Canvas::of_kind(1, null_mut(), w, h)?;
        let size = [0x3057, w, 0x3056, h, 0x3038];
        // SAFETY: the display and its config are live
        c.surface = unsafe { (t().egl.eglCreatePbufferSurface)(t().dpy, c.config, size.as_ptr()) };
        c.use_surface()?;
        Ok(c)
    }
    /// `kind` is EGL's number: 4 for windows, 1 for pictures in memory.
    fn of_kind(kind: c_int, display: V, w: i32, h: i32) -> Result<Canvas, String> {
        let (le, lg) = (Lib::open(c"libEGL.so.1")?, Lib::open(c"libGLESv2.so.2")?);
        let (egl, gl) = (Egl::load(|n| le.sym(n))?, Gl::load(|n| lg.sym(n))?);
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            let bad = |what: &str| format!("{what}: 0x{:x}", (egl.eglGetError)());
            let dpy = (egl.eglGetDisplay)(display);
            if (egl.eglInitialize)(dpy, null_mut(), null_mut()) == 0 {
                return Err(bad("eglInitialize"));
            }
            (egl.eglBindAPI)(0x30A0);
            let (mut cfg, mut n) = (null_mut(), 0);
            // what it is for, GLES2, 8 bits per color
            let want = [0x3033, kind, 0x3040, 4, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3038];
            (egl.eglChooseConfig)(dpy, want.as_ptr(), &mut cfg, 1, &mut n);
            let context = (egl.eglCreateContext)(dpy, cfg, null_mut(), [0x3098, 2, 0x3038].as_ptr());
            if n == 0 || (egl.eglMakeCurrent)(dpy, null_mut(), null_mut(), context) == 0 {
                return Err(bad("eglMakeCurrent"));
            }
            let image = Image {
                create: std::mem::transmute::<V, unsafe extern "C" fn(V, V, u32, V, *const c_int) -> V>(proc(&egl, c"eglCreateImageKHR")?),
                destroy: std::mem::transmute::<V, unsafe extern "C" fn(V, V) -> u32>(proc(&egl, c"eglDestroyImageKHR")?),
                target: std::mem::transmute::<V, unsafe extern "C" fn(u32, V)>(proc(&egl, c"glEGLImageTargetTexture2DOES")?),
            };
            let _ = T.set(Table { egl, gl, image, dpy });
            let mut vbo = 0;
            (gl.glGenBuffers)(1, &mut vbo);
            (gl.glBindBuffer)(0x8892, vbo);
            (gl.glEnable)(0x0BE2);
            (gl.glBlendFuncSeparate)(0x0302, 0x0303, 1, 0x0303);
            let programs = [
                program(&FRAGMENT.replace("SAMPLER", "sampler2D"))?,
                program(&format!("#extension GL_OES_EGL_image_external:require\n{}", FRAGMENT.replace("SAMPLER", "samplerExternalOES")))?,
            ];
            let font = |b: &'static [u8]| FontRef::from_index(b, 0).ok_or("a font does not open");
            Ok(Canvas {
                w: 387.0,
                h: 387.0 * h as f32 / w as f32,
                scale: w as f32 / 387.0,
                config: cfg,
                context,
                surface: null_mut(),
                turn: Turn::upright(w, h),
                spin: Anim::at(0.0),
                programs,
                edit_program: None,
                edit: None,
                fonts: [
                    font(include_bytes!("../assets/Medium.ttf"))?,
                    font(include_bytes!("../assets/Semibold.ttf"))?,
                    font(include_bytes!("../assets/icons.ttf"))?,
                    font(include_bytes!("../assets/icons-filled.ttf"))?,
                ],
                others: Others::default(),
                shaping: ShapeContext::new(),
                scaling: ScaleContext::new(),
                glyphs: HashMap::new(),
                atlas: empty_atlas(),
                full: vec![],
                shelf: (0, 0, 0),
                corners: vec![],
                batches: vec![],
                clip: None,
            })
        }
    }

    /// Draws into this wl_egl_window from now on.
    pub(crate) fn attach(&mut self, window: V) -> Result<(), String> {
        // SAFETY: the display, its config and the window are live
        self.surface = unsafe { (t().egl.eglCreateWindowSurface)(t().dpy, self.config, window, null()) };
        self.use_surface()
    }
    fn use_surface(&mut self) -> Result<(), String> {
        let (e, dpy) = (&t().egl, t().dpy);
        // SAFETY: the display, the context and the surface are live
        unsafe {
            if self.surface.is_null() || (e.eglMakeCurrent)(dpy, self.surface, self.surface, self.context) == 0 {
                return Err(format!("eglMakeCurrent: 0x{:x}", (e.eglGetError)()));
            }
            (e.eglSwapInterval)(dpy, 0); // the window waits for its own frame callbacks
        }
        self.turn_to(0);
        self.spin = Anim::at(0.0);
        Ok(())
    }
    /// Quarters clockwise that the phone is turned away from upright.
    pub(crate) fn turned(&self) -> usize {
        self.turn.by
    }
    /// Everything that is drawn turns there, and the canvas gets its other size at once.
    pub(crate) fn turn_to(&mut self, by: usize) {
        let quarters = [0.0, 1.0, 2.0, -1.0][(by + 4 - self.turn.by) % 4];
        self.turn.by = by;
        let (w, h) = self.turn.size();
        (self.w, self.h) = (w / self.scale, h / self.scale);
        self.spin = Anim::at(quarters * std::f32::consts::FRAC_PI_2);
        self.spin.go(0.0, SPIN_MS, crate::sys::now());
    }
    /// Before each frame. True: it is still turning.
    pub(crate) fn spin(&mut self) -> bool {
        let t = crate::sys::now();
        self.turn.spin = self.spin.value(t).sin_cos();
        self.spin.moving(t)
    }
    /// A place on the screen, in pixels, as one on the canvas.
    pub(crate) fn touched(&self, x: f32, y: f32) -> (f32, f32) {
        let (x, y) = self.turn.from(x, y);
        (x / self.scale, y / self.scale)
    }
    /// The whole screen, for what lies behind everything: with the strip beside the notch, and the corners that can be
    /// seen while it turns.
    pub fn whole(&self) -> Rect {
        let strip = self.turn.notch / self.scale;
        let r = match self.turn.by {
            1 => Rect::new(0.0, 0.0, self.w + strip, self.h),
            3 => Rect::new(-strip, 0.0, self.w + strip, self.h),
            _ => Rect::new(0.0, 0.0, self.w, self.h),
        };
        r.grow(if self.turn.spin.0 == 0.0 { 0.0 } else { self.w.max(self.h) })
    }
    /// Before the window goes away. Pictures and letters stay.
    pub(crate) fn detach(&mut self) {
        let (e, dpy) = (&t().egl, t().dpy);
        // SAFETY: the surface is ours, and not current any more when it is destroyed
        unsafe {
            (e.eglMakeCurrent)(dpy, null_mut(), null_mut(), self.context);
            (e.eglDestroySurface)(dpy, self.surface);
        }
        self.surface = null_mut();
    }

    /// From now on only what lies inside is drawn; `None` ends it.
    pub fn clip(&mut self, r: Option<Rect>) {
        self.clip = r;
    }
    pub fn rect(&mut self, r: Rect, corner: f32, c: Color) {
        self.quad(r, corner, 0.0, (None, WHOLE, 0.0), c, c)
    }
    /// A line `width` wide along the inside of the edge.
    pub fn ring(&mut self, r: Rect, corner: f32, width: f32, c: Color) {
        self.quad(r, corner, width, (None, WHOLE, 0.0), c, c)
    }
    /// From one color at the top to another at the bottom.
    pub fn gradient(&mut self, r: Rect, top: Color, bottom: Color) {
        self.quad(r, 0.0, 0.0, (None, WHOLE, 0.0), top, bottom)
    }
    /// `color` is multiplied in: WHITE leaves the picture as it is, its alpha fades it.
    pub fn picture(&mut self, tex: &Tex, part: Part, r: Rect, corner: f32, color: Color) {
        self.quad(r, corner, 0.0, (Some((tex.id, tex.kind)), part, 2.0), color, color)
    }
    /// A picture with an edit: see `Edited`.
    pub fn edited(&mut self, tex: &Tex, part: Part, r: Rect, corner: f32, edit: Edited, color: Color) {
        self.edit = Some(edit);
        self.picture(tex, part, r, corner, color);
        self.edit = None;
    }
    /// `cy` is the middle of the line. Returns the width.
    pub fn text(&mut self, s: &str, x: f32, cy: f32, font: Style, align: Align, c: Color) -> f32 {
        let size = font.0;
        let (letters, w) = self.shape(s, font);
        let x = match align {
            Align::Left => x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        };
        let baseline = ((cy + size * 0.3638) * self.scale).round(); // (ascent - descent) / 2 of the font
        for (font, id, at, up) in letters {
            self.glyph(id, font, size, (x * self.scale + at).round(), (baseline - up).round(), c);
        }
        w
    }
    pub fn width(&mut self, s: &str, font: Style) -> f32 {
        self.shape(s, font).1
    }
    /// The letters with their fonts and places in pixels (across, and up from the baseline), and the width in units.
    fn shape(&mut self, s: &str, (size, weight): Style) -> (Vec<(u8, GlyphId, f32, f32)>, f32) {
        let (px, main) = (size * self.scale, weight as u8);
        let mut letters = Vec::with_capacity(s.len());
        if s.is_ascii() {
            let end = self.shape_piece(s, main, px, 0.0, &mut letters);
            return (letters, end / self.scale);
        }
        let starts = fonts::pieces(s, (main, self.fonts[main as usize]), &mut self.others);
        let ends = starts.iter().skip(1).map(|p| p.0).chain([s.len()]);
        let mut pieces: Vec<(&str, u8)> = starts.iter().zip(ends).map(|(&(a, font), b)| (&s[a..b], font)).collect();
        if fonts::rtl(s) {
            pieces.reverse();
        }
        let mut pen = 0.0;
        for (piece, font) in pieces {
            pen = self.shape_piece(piece, font, px, pen, &mut letters);
        }
        (letters, pen / self.scale)
    }
    /// One piece in one font and script, from `pen` on (pixels). Returns where it ends.
    fn shape_piece(&mut self, s: &str, font: u8, px: f32, start: f32, out: &mut Vec<(u8, GlyphId, f32, f32)>) -> f32 {
        let (script, rtl) = if s.is_ascii() { (Script::Latin, false) } else { (fonts::script(s), fonts::rtl(s)) };
        let way = if rtl { Direction::RightToLeft } else { Direction::LeftToRight };
        let f = self.font(font);
        let mut shaper = self.shaping.builder(f).script(script).direction(way).size(px).build();
        shaper.add_str(s);
        let (from, mut pen, mut clusters) = (out.len(), start, vec![]);
        shaper.shape_with(|cluster| {
            let at = pen;
            for g in cluster.glyphs {
                out.push((font, g.id, pen + g.x, g.y));
                pen += g.advance;
            }
            if rtl {
                clusters.push((out.len(), at, pen));
            }
        });
        // right to left the clusters come in the order of the text: the first goes to the right end
        let mut i = from;
        for (end, a, b) in clusters {
            for l in &mut out[i..end] {
                l.2 += start + pen - b - a;
            }
            i = end;
        }
        pen
    }
    fn font(&self, i: u8) -> FontRef<'static> {
        match i.checked_sub(fonts::FIRST) {
            Some(other) => self.others.get(other),
            None => self.fonts[i as usize],
        }
    }
    pub fn icon(&mut self, i: Icon, cx: f32, cy: f32, size: f32, c: Color) {
        let (x, y) = ((cx - size / 2.0) * self.scale, (cy + size * 0.4) * self.scale);
        let font = 2 + i.1 as u8;
        let id = self.fonts[font as usize].charmap().map(i.0);
        self.glyph(id, font, size, x.round(), y.round(), c);
    }
    /// A copy of a part of a picture, `w` x `h` pixels: a small picture of the preview, or its last frame.
    pub fn copy(&mut self, tex: &Tex, part: Part, w: i32, h: i32) -> Tex {
        self.copy_edited(tex, part, w, h, None)
    }
    /// The same, drawn with an edit.
    pub fn copy_edited(&mut self, tex: &Tex, part: Part, w: i32, h: i32, edit: Option<Edited>) -> Tex {
        let gl = &t().gl;
        let out = Tex::new(FLAT, w, h);
        let mut fb = 0;
        let (corners, batches, clip) = (std::mem::take(&mut self.corners), std::mem::take(&mut self.batches), self.clip.take());
        let turn = std::mem::replace(&mut self.turn, Turn::upright(w, h));
        // rows of the copy start at the top like those of every other picture
        let part = [part[3], part[2], part[1], part[0]];
        let k = self.scale;
        self.edit = edit;
        self.picture(tex, part, Rect::new(0.0, 0.0, w as f32 / k, h as f32 / k), 0.0, WHITE);
        self.edit = None;
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            (gl.glTexImage2D)(FLAT, 0, 0x1908, w, h, 0, 0x1908, 0x1401, null());
            (gl.glGenFramebuffers)(1, &mut fb);
            (gl.glBindFramebuffer)(0x8D40, fb);
            (gl.glFramebufferTexture2D)(0x8D40, 0x8CE0, FLAT, out.id, 0);
            self.flush(w, h);
            (gl.glBindFramebuffer)(0x8D40, 0);
            (gl.glDeleteFramebuffers)(1, &fb);
        }
        (self.corners, self.batches, self.clip, self.turn) = (corners, batches, clip, turn);
        out
    }
    /// The RGBA bytes of a picture that `copy` has made, rows from the top. Waits until it is drawn, so ask a frame
    /// later if that matters.
    pub fn pixels(&self, tex: &Tex) -> Vec<u8> {
        let gl = &t().gl;
        let mut px = vec![0u8; (tex.w * tex.h * 4) as usize];
        let mut fb = 0;
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            (gl.glGenFramebuffers)(1, &mut fb);
            (gl.glBindFramebuffer)(0x8D40, fb);
            (gl.glFramebufferTexture2D)(0x8D40, 0x8CE0, FLAT, tex.id, 0);
            (gl.glReadPixels)(0, 0, tex.w, tex.h, 0x1908, 0x1401, px.as_mut_ptr());
            (gl.glBindFramebuffer)(0x8D40, 0);
            (gl.glDeleteFramebuffers)(1, &fb);
        }
        px
    }
    /// Mean and spread (0..255) of a picture's brightness: is there light, is there a picture at all?
    pub fn brightness(&mut self, tex: &Tex) -> (f32, f32) {
        let small = self.copy(tex, WHOLE, 64, 64);
        let l: Vec<f32> = self.pixels(&small).chunks(4).map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0).collect();
        let m = l.iter().sum::<f32>() / l.len() as f32;
        (m, (l.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / l.len() as f32).sqrt())
    }

    /// Draws one letter with its origin at these pixels.
    fn glyph(&mut self, id: GlyphId, font: u8, size: f32, x: f32, y: f32, c: Color) {
        let px = size * self.scale;
        let key = (id, font, (px * 4.0).round() as u16);
        if !self.glyphs.contains_key(&key) {
            let f = self.font(font);
            let mut scaler = self.scaling.builder(f).size(px).build();
            let image = Render::new(&[Source::Outline]).render(&mut scaler, id).unwrap_or_default(); // a space has none
            let (w, h) = (image.placement.width as i32, image.placement.height as i32);
            if self.shelf.0 + w + 1 > ATLAS {
                self.shelf = (0, self.shelf.1 + self.shelf.2 + 1, 0);
            }
            if self.shelf.1 + h + 1 > ATLAS {
                // ponytail: sizes that change with every frame (zooming letters) would come here often
                self.glyphs.clear();
                self.full.push(std::mem::replace(&mut self.atlas, empty_atlas()));
                self.shelf = (0, 0, 0);
            }
            let (ax, ay, _) = self.shelf;
            let gl = &t().gl;
            // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
            unsafe {
                (gl.glBindTexture)(FLAT, self.atlas.id);
                (gl.glPixelStorei)(0x0CF5, 1);
                if w > 0 && h > 0 {
                    (gl.glTexSubImage2D)(FLAT, 0, ax, ay, w, h, 0x1906, 0x1401, image.data.as_ptr());
                }
            }
            self.shelf = (ax + w + 1, ay, self.shelf.2.max(h));
            let a = ATLAS as f32;
            let g = Glyph {
                uv: [ax as f32 / a, ay as f32 / a, (ax + w) as f32 / a, (ay + h) as f32 / a],
                w: w as f32,
                h: h as f32,
                left: image.placement.left as f32,
                top: image.placement.top as f32,
            };
            self.glyphs.insert(key, g);
        }
        let g = &self.glyphs[&key];
        if g.w > 0.0 {
            let [u0, v0, u1, v1] = g.uv;
            let k = self.scale;
            let r = Rect::new((x + g.left) / k, (y - g.top) / k, g.w / k, g.h / k);
            self.quad(r, 0.0, 0.0, (None, [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], 1.0), c, c);
        }
    }
    fn quad(&mut self, r: Rect, corner: f32, line: f32, (tex, part, what): (Option<(u32, u32)>, Part, f32), top: Color, bottom: Color) {
        let k = self.scale;
        let (hw, hh) = (r.w * k / 2.0, r.h * k / 2.0);
        if hw <= 0.0 || hh <= 0.0 {
            return;
        }
        let (cx, cy) = (r.x * k + hw, r.y * k + hh);
        let e = if what == 1.0 { 0.0 } else { 1.0 }; // one pixel more around a shape for its soft edge
        let (tex, kind) = tex.unwrap_or((self.atlas.id, FLAT));
        let corner = (corner * k).min(hw).min(hh);
        let mut v = [[0f32; FLOATS]; 4];
        for (i, v) in v.iter_mut().enumerate() {
            let (sx, sy) = ([-1.0, 1.0, 1.0, -1.0][i], [-1.0, -1.0, 1.0, 1.0][i]);
            let (x, y) = (sx * (hw + e), sy * (hh + e));
            // the picture goes on evenly into the soft edge
            let (a, b) = ((x / hw + 1.0) / 2.0, (y / hh + 1.0) / 2.0);
            let uv = |j: usize| {
                let (up, down) = (part[0][j] + (part[1][j] - part[0][j]) * a, part[3][j] + (part[2][j] - part[3][j]) * a);
                up + (down - up) * b
            };
            let c = if sy < 0.0 { top } else { bottom };
            let at = self.turn.to(cx + x, cy + y);
            *v = [at.0, at.1, x, y, hw, hh, corner, line * k, uv(0), uv(1), what, c[0], c[1], c[2], c[3]];
        }
        for i in [0, 1, 2, 0, 2, 3] {
            self.corners.extend_from_slice(&v[i]);
        }
        let end = self.corners.len() / FLOATS;
        match self.batches.last_mut() {
            // a plain shape does not look at the picture, so it fits into any batch
            Some(b) if b.clip == self.clip && b.edit == self.edit && ((b.tex, b.kind) == (tex, kind) || what == 0.0) => b.end = end,
            _ => self.batches.push(Batch { tex, kind, clip: self.clip, edit: self.edit, end }),
        }
    }
    fn flush(&mut self, w: i32, h: i32) {
        let gl = &t().gl;
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        unsafe {
            (gl.glViewport)(0, 0, w, h);
            (gl.glClearColor)(0.0, 0.0, 0.0, 1.0);
            (gl.glClear)(0x4000);
            (gl.glBufferData)(0x8892, (self.corners.len() * 4) as isize, self.corners.as_ptr() as _, 0x88E0);
            let mut at = 0;
            for (i, n) in [2, 2, 4, 3, 4].into_iter().enumerate() {
                (gl.glVertexAttribPointer)(i as u32, n, 0x1406, 0, (FLOATS * 4) as c_int, at * 4);
                (gl.glEnableVertexAttribArray)(i as u32);
                at += n as usize;
            }
            if self.batches.iter().any(|b| b.edit.is_some()) && self.edit_program.is_none() {
                self.edit_program = Some(program(EDITED).map_err(|e| eprintln!("edited pictures: {e}")).ok().map(|(p, size)| {
                    let at = |n: &CStr| (gl.glGetUniformLocation)(p, n.as_ptr());
                    (p, [size, at(c"a"), at(c"b"), at(c"within")])
                }));
            }
            let mut from = 0;
            for b in &self.batches {
                let edit = b.edit.zip(self.edit_program.flatten());
                let (program, size) = match edit {
                    Some((_, (p, u))) => (p, u[0]),
                    None => self.programs[(b.kind == EXTERNAL) as usize],
                };
                (gl.glUseProgram)(program);
                (gl.glUniform2f)(size, w as f32, h as f32);
                if let Some((e, (_, u))) = edit {
                    let [l, c, hi, sh, co, wa, ti, vi] = e.look;
                    let [x, y, ww, hh] = e.within;
                    (gl.glUniform4f)(u[1], l, c, hi, sh);
                    (gl.glUniform4f)(u[2], co, wa, ti, vi);
                    (gl.glUniform4f)(u[3], x, y, ww, hh);
                }
                (gl.glBindTexture)(b.kind, b.tex);
                // a slanting edge cannot be cut, so for the moment of the turn nothing is
                let clip = b.clip.filter(|_| self.turn.spin.0 == 0.0);
                if let Some(r) = clip {
                    let px = |v: f32| (v * self.scale).round();
                    let (a, b) = (self.turn.to(px(r.x), px(r.y)), self.turn.to(px(r.x + r.w), px(r.y + r.h)));
                    let (x, y) = (a.0.min(b.0) as c_int, a.1.max(b.1) as c_int);
                    (gl.glEnable)(0x0C11);
                    (gl.glScissor)(x, h - y, (a.0 - b.0).abs() as c_int, (a.1 - b.1).abs() as c_int);
                    // counted from below
                }
                (gl.glDrawArrays)(4, from as c_int, (b.end - from) as c_int);
                if clip.is_some() {
                    (gl.glDisable)(0x0C11);
                }
                from = b.end;
            }
        }
        self.corners.clear();
        self.batches.clear();
        self.clip = None;
    }
    /// Draws what was collected.
    pub(crate) fn flush_frame(&mut self) {
        self.flush(self.turn.screen.0 as i32, self.turn.screen.1 as i32);
    }
    /// The frame just drawn as a PPM picture.
    pub(crate) fn ppm(&self) -> Vec<u8> {
        let (w, h) = (self.turn.screen.0 as i32, self.turn.screen.1 as i32);
        let mut px = vec![0u8; (w * h * 4) as usize];
        // SAFETY: room for w x h pixels of 4 bytes
        unsafe { (t().gl.glReadPixels)(0, 0, w, h, 0x1908, 0x1401, px.as_mut_ptr()) };
        let rows = px.chunks((w * 4) as usize).rev(); // the first row is the lowest
        let rgb = rows.flat_map(|r| r.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        format!("P6 {w} {h} 255\n").into_bytes().into_iter().chain(rgb).collect()
    }
    /// Waits for the graphics chip and returns the time.
    pub(crate) fn finish(&self) -> i64 {
        // SAFETY: no conditions
        unsafe { (t().gl.glFinish)() };
        crate::sys::now()
    }
    /// Hands the frame to the compositor.
    pub(crate) fn show(&mut self) -> Result<(), String> {
        self.full.clear();
        let e = &t().egl;
        // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
        match unsafe { (e.eglSwapBuffers)(t().dpy, self.surface) } {
            // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
            0 => Err(format!("eglSwapBuffers: 0x{:x}", unsafe { (e.eglGetError)() })),
            _ => Ok(()),
        }
    }
}
fn empty_atlas() -> Tex {
    let x = Tex::new(FLAT, ATLAS, ATLAS);
    let clear = vec![0u8; (ATLAS * ATLAS) as usize];
    // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
    unsafe { (t().gl.glTexImage2D)(FLAT, 0, 0x1906, ATLAS, ATLAS, 0, 0x1906, 0x1401, clear.as_ptr()) };
    x
}
fn proc(egl: &Egl, name: &CStr) -> Result<V, String> {
    // SAFETY: the name ends in zero
    unsafe {
        let p = (egl.eglGetProcAddress)(name.as_ptr());
        (!p.is_null()).then_some(p).ok_or_else(|| format!("{} is missing", name.to_string_lossy()))
    }
}
/// A program of the vertex shader and this fragment shader, and the place of its `size`.
fn program(fragment: &str) -> Result<(u32, c_int), String> {
    // SAFETY: OpenGL calls on the drawing thread (see Tex), with sizes and pointers of live values
    unsafe {
        let gl = &t().gl;
        let p = (gl.glCreateProgram)();
        let fragment = std::ffi::CString::new(fragment).map_err(|e| e.to_string())?;
        for (kind, src) in [(0x8B31, VERTEX), (0x8B30, fragment.as_c_str())] {
            let s = (gl.glCreateShader)(kind);
            (gl.glShaderSource)(s, 1, &src.as_ptr(), null());
            (gl.glCompileShader)(s);
            (gl.glAttachShader)(p, s);
        }
        for (i, n) in [c"a_at", c"a_in", c"a_box", c"a_uv", c"a_col"].into_iter().enumerate() {
            (gl.glBindAttribLocation)(p, i as u32, n.as_ptr());
        }
        (gl.glLinkProgram)(p);
        let mut ok = 0;
        (gl.glGetProgramiv)(p, 0x8B82, &mut ok);
        if ok == 0 {
            let mut log = [0 as c_char; 512];
            (gl.glGetProgramInfoLog)(p, 511, null_mut(), log.as_mut_ptr());
            return Err(format!("shader: {}", CStr::from_ptr(log.as_ptr()).to_string_lossy()));
        }
        Ok((p, (gl.glGetUniformLocation)(p, c"size".as_ptr())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turned_places() {
        let mut t = Turn::upright(1032, 2272);
        assert_eq!((t.to(10.0, 20.0), t.size()), ((10.0, 20.0), (1032.0, 2272.0)));
        for by in [1, 3] {
            t.by = by;
            assert_eq!(t.size(), (2200.0, 1032.0));
            for (x, y) in [(0.0, 0.0), (2200.0, 0.0), (700.0, 1032.0)] {
                let (px, py) = t.to(x, y);
                assert_eq!(t.from(px, py), (x, y)); // a finger hits what is drawn there
                assert!((0.0..=1032.0).contains(&px) && (72.0..=2272.0).contains(&py), "{by}: {px} {py} is at the notch");
            }
        }
        // the left side is up: the picture begins at the lower left corner of the screen and ends below the notch
        t.by = 1;
        assert_eq!((t.to(0.0, 0.0), t.to(2200.0, 0.0)), ((0.0, 2272.0), (0.0, 72.0)));
        t.by = 3;
        assert_eq!((t.to(0.0, 0.0), t.to(2200.0, 0.0)), ((1032.0, 72.0), (1032.0, 2272.0)));
        // a quarter is missing yet: upright as before, around the middle of the screen
        (t.by, t.spin) = (1, (1.0, 0.0));
        let (a, b) = (t.to(1136.0, 516.0), t.to(1236.0, 516.0));
        assert_eq!((a, b), ((516.0, 1136.0), (616.0, 1136.0)));
    }
    #[test]
    fn cover_turns_and_crops() {
        assert_eq!(cover(100, 100, 1.0, 0, false), WHOLE);
        // a lying 4:3 picture turned by a quarter fills a standing 3:4 place: its top left corner shows the
        // stored bottom left one
        let p = cover(1440, 1080, 0.75, 1, false);
        assert_eq!(p[0], [0.0, 1.0]);
        assert_eq!(p[1], [0.0, 0.0]);
        // twice as wide as needed: the middle half
        assert_eq!(cover(200, 100, 1.0, 0, false)[0], [0.25, 0.0]);
        assert_eq!(cover(200, 100, 1.0, 0, true)[0], [0.75, 0.0]);
        // the same lying on its side: the crop follows the picture
        assert_eq!(cover(100, 200, 1.0, 1, false)[1], [0.0, 0.25]);
    }
}
