//! The window: pages on top of each other, what is asked before something that matters, and what went wrong.
use crate::act::{forms, Act};
use crate::pages::{Page, Rows};
use crate::phone::{Phone, Tell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ui::anim::Anim;
use ui::bus::{quote, Asked, Bus, Watch};
use ui::list::{back_at, card, medium, wrap, Event, Item, Kind, List, Row};
use ui::script;
use ui::stack::{Ask, Stack};
use ui::sys::{lock, ms, now};
use ui::{theme, Align, Canvas, Gesture, Gestures, Phase, Rect, Touch};

/// How long a new page may wait for its rows before it comes in without them.
const FIRST_MS: u64 = 150;
/// Between two looks at the phone when its services talk a lot.
const AGAIN: Duration = Duration::from_millis(250);
const SAY_MS: u64 = 4000;

enum News {
    /// The rows of the page with this number, the first time also its name and what its fields begin with, and whether
    /// something was done before.
    Rows(u64, Rows, Option<(String, Fields)>, bool),
    Done(u64, Result<(), String>, After),
    /// From now on somebody hears what Bluetooth devices ask.
    Agent(Option<Watch>),
    /// The same for the pages that other programs ask for, and one that was asked for.
    Door(Option<Watch>),
    Page(Page),
}
type Fields = Vec<(&'static str, String)>;
/// What happens to the page when something was done there.
#[derive(Clone, Copy)]
enum After {
    Nothing,
    /// It is over.
    Leave,
    /// What is in its fields is saved.
    Saved,
}

/// Where the rows of one page come from. Threads that are only there while they work.
struct Source {
    id: u64,
    page: Page,
    phone: Arc<Phone>,
    tell: Sender<News>,
    state: Mutex<State>,
    /// Nobody looks at it any more.
    over: AtomicBool,
}
#[derive(Default)]
struct State {
    words: String,
    working: bool,
    again: bool,
    /// Something was done: the window wants to hear of it even if nothing changed.
    settle: bool,
    last: Option<Rows>,
}
impl Source {
    fn refresh(self: &Arc<Self>, settle: bool) {
        let mut s = lock(&self.state);
        (s.again, s.settle) = (true, s.settle | settle);
        if std::mem::replace(&mut s.working, true) {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let _awake = Awake(me.clone());
            while me.look() {}
        });
    }
    /// Makes the rows once. `true`: it has to look again.
    fn look(&self) -> bool {
        if self.page == Page::AddCity && !lock(&self.state).words.is_empty() {
            std::thread::sleep(Duration::from_millis(400)); // not every letter is a question to the service
        }
        let (words, settle) = {
            let mut s = lock(&self.state);
            s.again = false;
            (s.words.clone(), std::mem::take(&mut s.settle))
        };
        let t = now();
        let rows = self.page.rows(&self.phone, &words);
        crate::log(&format!("{:?}: {} rows in {:.1} ms", self.page, rows.len(), ms(now() - t)));
        let mut s = lock(&self.state);
        let first = s.last.is_none();
        if settle || s.last.as_ref() != Some(&rows) {
            s.last = Some(rows.clone());
            let first = first.then(|| (self.page.name(&self.phone), self.page.fields(&self.phone)));
            let _ = self.tell.send(News::Rows(self.id, rows, first, settle));
            ui::wake();
        }
        let over = self.over.load(Relaxed);
        drop(s);
        let polls = !over && self.page.polls(&self.phone);
        let mut s = lock(&self.state);
        s.working = !over && (s.again || polls);
        let (work, wait) = (s.working, if s.again { AGAIN } else { Duration::from_secs(1) });
        drop(s);
        if work {
            std::thread::sleep(wait);
        }
        work
    }
}
/// A page whose rows could not be made must not sleep for good: the next refresh starts the work again.
struct Awake(Arc<Source>);
impl Drop for Awake {
    fn drop(&mut self) {
        if std::thread::panicking() {
            lock(&self.0.state).working = false;
            crate::failed(&format!("{:?}: its rows could not be made", self.0.page));
        }
    }
}
struct View {
    from: Arc<Source>,
    list: List<Act>,
    rows: Rows,
    /// What is saved of its fields.
    fields: Fields,
}
impl View {
    /// The button that saves the fields is only there after a change.
    fn show(&mut self) {
        let same = !self.fields.is_empty() && self.fields.iter().all(|(name, s)| self.list.text(name) == *s);
        let saves = |i: &Item<Act>| matches!(i, Item::Row(Row { kind: Kind::Tap(Act::Send(_)), .. }));
        self.list.set(self.rows.iter().filter(|i| !(same && saves(i))).cloned().collect());
    }
}
impl Drop for View {
    fn drop(&mut self) {
        self.from.over.store(true, Relaxed);
        if let Some(a) = self.from.page.leave(&self.from.phone) {
            let phone = self.from.phone.clone();
            std::thread::spawn(move || a.run(&phone));
        }
    }
}

/// What a slider asks for while it moves: only the newest counts.
#[derive(Default)]
struct Moving {
    next: Option<Act>,
    working: bool,
}

pub struct Settings {
    phone: Arc<Phone>,
    stack: Stack<View>,
    next_id: u64,
    tell: Sender<News>,
    news: Receiver<News>,
    /// The page that is watched, and the bus that tells about it.
    watch: Option<(u64, Vec<Watch>)>,
    visible: bool,
    gestures: Gestures,
    /// Fingers since the last frame: a canvas is only there while drawing.
    fingers: Vec<Touch>,
    /// This drag moves the page sideways.
    sideways: Option<bool>,
    ask: Option<Ask<Act>>,
    say: Option<(String, i64)>,
    said: Anim,
    moving: Arc<Mutex<Moving>>,
    asks: (Tell, Receiver<(String, Asked)>),
    /// Since the first visit to the page of Bluetooth.
    agent: Option<Option<Watch>>,
    door: Option<Watch>,
    /// What a device asked, until the person has answered.
    pending: Option<Asked>,
    /// What Cancel does while a code is being typed on the other device.
    cancel: Option<Act>,
    acts: Receiver<script::Act>,
    until: Option<i64>,
    closed: bool,
    began: bool,
}

impl Settings {
    /// `page` is there at the beginning, above the main one.
    pub fn new(phone: Phone, page: Option<Page>, acts: Receiver<script::Act>, until: Option<i64>) -> Settings {
        let (tell, news) = channel();
        let phone = Arc::new(phone);
        let first = view(0, Page::Main, &phone, &tell);
        let mut s = Settings {
            phone,
            stack: Stack::new(first),
            next_id: 1,
            tell,
            news,
            watch: None,
            visible: true,
            gestures: Gestures::default(),
            fingers: vec![],
            sideways: None,
            ask: None,
            say: None,
            said: Anim::at(0.0),
            moving: Arc::default(),
            asks: channel(),
            agent: None,
            door: None,
            pending: None,
            cancel: None,
            acts,
            until,
            closed: false,
            began: false,
        };
        if let Some(p) = page {
            s.open(p);
        }
        let (phone, tell) = (s.phone.clone(), s.tell.clone());
        std::thread::spawn(move || {
            let back = Mutex::new(tell.clone());
            let open = move |name: &str| {
                if let Some(p) = Page::from_outside(name) {
                    let _ = lock(&back).send(News::Page(p));
                    ui::wake();
                }
            };
            match phone.doors(open) {
                Ok(w) => drop(tell.send(News::Door(w))),
                Err(e) => crate::failed(&format!("pages for others: {e}")),
            }
        });
        s
    }

    fn open(&mut self, page: Page) {
        self.stack.top().list.rest();
        let v = view(self.next_id, page, &self.phone, &self.tell);
        self.next_id += 1;
        let id = v.from.id;
        if let Some(a) = v.from.page.enter(&self.phone) {
            let phone = self.phone.clone();
            std::thread::spawn(move || a.run(&phone)); // a search that fails shows nothing new, that is all
        }
        if v.from.page == Page::Bluetooth && self.agent.is_none() {
            self.agent = Some(None);
            let (phone, asks, tell) = (self.phone.clone(), self.asks.0.clone(), self.tell.clone());
            std::thread::spawn(move || match phone.agent(asks) {
                Ok(w) => drop(tell.send(News::Agent(w))),
                Err(e) => crate::failed(&format!("pairing: {e}")),
            });
        }
        self.stack.push(v);
        self.wait_for(id);
    }
    /// So that a page comes in with its rows, if they are quick.
    fn wait_for(&mut self, id: u64) {
        let end = now() + FIRST_MS as i64 * 1_000_000;
        loop {
            let left = Duration::from_nanos((end - now()).max(0) as u64);
            match self.news.recv_timeout(left) {
                Ok(n) => {
                    let mine = matches!(n, News::Rows(i, ..) if i == id);
                    self.hear(n);
                    if mine {
                        return;
                    }
                }
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return,
            }
        }
    }
    fn hear(&mut self, n: News) {
        match n {
            News::Agent(w) => self.agent = Some(w),
            News::Door(w) => self.door = w,
            News::Page(p) => {
                if self.stack.top().from.page != p {
                    self.open(p);
                }
            }
            News::Rows(id, rows, first, settle) => {
                let Some(v) = self.stack.all().iter_mut().find(|v| v.from.id == id) else { return };
                if settle {
                    v.list.unflip();
                }
                if let Some((name, fields)) = first {
                    v.list.title = name;
                    fields.iter().for_each(|(name, s)| v.list.set_text(name, s));
                    v.fields = fields;
                }
                v.rows = rows;
                v.show();
            }
            News::Done(id, done, after) => {
                if self.cancel.take().is_some() {
                    self.ask = None; // the code was typed there, or not
                }
                if let Err(e) = done {
                    crate::failed(&e); // the service's own words
                    return self.say(&plain(&e));
                }
                match after {
                    After::Leave if self.stack.len() > 1 && self.stack.top().from.id == id => {
                        self.stack.pop();
                        self.stack.top().from.refresh(false);
                    }
                    After::Saved => {
                        if let Some(v) = self.stack.all().iter_mut().find(|v| v.from.id == id) {
                            v.fields.iter_mut().for_each(|f| f.1 = v.list.text(f.0));
                            v.show();
                        }
                    }
                    After::Leave | After::Nothing => {}
                }
            }
        }
    }
    fn say(&mut self, s: &str) {
        eprintln!("{s}");
        self.said.go(1.0, 200.0, now());
        self.say = Some((s.into(), now()));
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(SAY_MS + 1));
            ui::wake();
        });
    }

    fn act(&mut self, a: Act) {
        match a {
            Act::Open(p) => self.open(p),
            Act::Ask(q) => self.ask = Some(Ask::new(&q.title, &q.text, q.yes, q.bad, q.act)),
            Act::Send(form) => {
                let v = self.stack.top();
                v.list.rest();
                match forms(&form, |name| v.list.text(name)) {
                    Ok(a @ Act::Ask(_)) => self.act(a),
                    Ok(a) => self.run(a, After::Saved),
                    Err(e) => self.say(&e),
                }
            }
            Act::Answer => self.answer(),
            a => self.run(a, After::Nothing),
        }
    }
    fn run(&mut self, a: Act, after: After) {
        let after = if matches!(a, Act::Last(_)) { After::Leave } else { after };
        let (from, phone, tell) = (self.stack.top().from.clone(), self.phone.clone(), self.tell.clone());
        std::thread::spawn(move || {
            let done = a.run(&phone);
            from.refresh(true);
            let _ = tell.send(News::Done(from.id, done, after));
            ui::wake();
        });
    }

    /// A Bluetooth device wants to know something. The methods are those of BlueZ's agents.
    fn asked(&mut self, name: String, q: Asked) {
        let (path, code) = (q.args.at(0).text().to_owned(), q.args.at(1));
        let code = code.int().map_or(code.text().to_owned(), |n| format!("{n:06}"));
        let ask = |title: String, text: &str, yes: &str| Some(Ask::new(&title, text, yes, false, Act::Answer));
        match q.method.as_str() {
            "RequestConfirmation" => {
                self.ask = ask(format!("Pair with {name}?"), &format!("Make sure it shows the same code:\n{code}"), "Pair");
            }
            "RequestAuthorization" | "AuthorizeService" => {
                self.ask = ask(format!("Connect to {name}?"), "It wants to connect to your phone.", "Connect");
            }
            "RequestPinCode" | "RequestPasskey" => self.open(Page::Code(name)),
            other => {
                if other.starts_with("Display") && self.cancel.is_none() {
                    self.ask = ask(format!("Pair with {name}"), &format!("Type {code} on {name}, then press Enter."), "OK");
                    self.cancel = Some(crate::act::call(format!("org.bluez {path} org.bluez.Device1.CancelPairing"), "()", "()"));
                } else if other == "Cancel" {
                    (self.ask, self.cancel, self.pending) = (None, None, None);
                    if matches!(self.stack.top().from.page, Page::Code(_)) {
                        self.back();
                    }
                }
                return q.answer(Ok(("()", "()".into())));
            }
        }
        self.pending = Some(q);
    }
    /// Yes.
    fn answer(&mut self) {
        self.cancel = None;
        let Some(q) = self.pending.take() else { return };
        let code = self.stack.top().list.text("code").trim().to_owned();
        let answer = match q.method.as_str() {
            "RequestPinCode" if (1..=16).contains(&code.len()) => format!("({},)", quote(&code)),
            "RequestPasskey" if code.parse::<u32>().is_ok_and(|n| n < 1_000_000) => format!("({},)", code.parse().unwrap_or(0_u32)),
            "RequestPinCode" | "RequestPasskey" => {
                self.pending = Some(q);
                return self.say("Enter the code of the other device.");
            }
            _ => return q.answer(Ok(("()", "()".into()))),
        };
        let kind = if q.method == "RequestPinCode" { "(s)" } else { "(u)" };
        q.answer(Ok((kind, answer)));
        self.back();
    }
    /// The phone follows the finger as fast as it can.
    fn slide(&mut self, a: Act, end: bool) {
        let from = self.stack.top().from.clone();
        let (phone, moving) = (self.phone.clone(), self.moving.clone());
        let mut m = lock(&moving);
        m.next = Some(a);
        if std::mem::replace(&mut m.working, true) && !end {
            return;
        }
        drop(m);
        std::thread::spawn(move || {
            loop {
                let next = {
                    let mut m = lock(&moving);
                    m.working = m.next.is_some();
                    m.next.take()
                };
                let Some(a) = next else { break };
                if let Err(e) = a.run(&phone) {
                    crate::failed(&e);
                }
            }
            if end {
                from.refresh(true);
            }
        });
    }
    fn event(&mut self, e: Event<Act>) {
        match e {
            Event::Act(a) => self.act(a),
            Event::Slide(a, at, end) => self.slide(a.at(at), end),
            Event::Typed("search") => {
                let v = self.stack.top();
                lock(&v.from.state).words = v.list.text("search");
                v.list.to_top();
                v.from.refresh(false);
            }
            Event::Typed(_) => self.stack.top().show(),
            Event::Enter(_) => {
                // the button below the fields, if there is only one
                let mut send = self.stack.top().list.items().iter().filter_map(|i| match i {
                    Item::Row(Row { kind: Kind::Tap(a @ (Act::Send(_) | Act::Answer)), .. }) => Some(a.clone()),
                    _ => None,
                });
                if let (Some(a), None) = (send.next(), send.next()) {
                    drop(send);
                    self.act(a);
                }
            }
        }
    }
    fn back(&mut self) {
        self.stack.top().list.rest();
        if self.stack.pop() {
            self.stack.top().from.refresh(false);
        }
    }

    fn finger(&mut self, t: &Touch, c: &Canvas) {
        if self.ask.is_none() && self.sideways != Some(true) {
            self.stack.top().list.touch(t);
        }
        if t.phase == Phase::Down {
            self.sideways = None;
        }
        let Some(g) = self.gestures.touch(t) else { return };
        if let Some(a) = &self.ask {
            if let Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) = g {
                match a.tap(x, y) {
                    Some(true) => {
                        let act = a.act.clone();
                        self.ask = None;
                        self.act(act);
                    }
                    Some(false) => {
                        (self.ask, self.pending) = (None, None);
                        self.stack.top().list.unflip();
                        if let Some(a) = self.cancel.take() {
                            self.act(a);
                        }
                    }
                    None => {}
                }
            }
            return;
        }
        match g {
            Gesture::Tap(x, y) | Gesture::DoubleTap(x, y) if self.stack.len() > 1 && back_at(c.w, x, y) => return self.back(),
            Gesture::Drag { dx, dy, .. } => {
                if self.sideways.is_none() {
                    // the first movement decides, but a slider takes it before the page does
                    let e = self.stack.top().list.gesture(c, g);
                    let side = !self.stack.top().list.busy() && dx > dy.abs() && self.stack.len() > 1;
                    self.sideways = Some(side);
                    if let Some(e) = e {
                        self.event(e);
                    }
                    return;
                }
                if self.sideways == Some(true) {
                    return self.stack.drag(dx / c.w);
                }
            }
            Gesture::Fling(vx, _) if self.stack.held() => {
                self.sideways = None;
                if self.stack.let_go(vx / c.w) {
                    self.stack.top().from.refresh(false);
                }
                return;
            }
            _ => {}
        }
        if let Some(e) = self.stack.top().list.gesture(c, g) {
            self.event(e);
        }
    }
    /// Steps of a test that are only for this app: `page Wifi`, `type search words`, `back`.
    fn step(&mut self, s: &str) {
        match s.split_once(' ').unwrap_or((s, "")) {
            ("page", name) => match Page::named(name) {
                Some(p) => self.open(p),
                None => eprintln!("there is no page {name}"),
            },
            ("type", rest) => {
                let (field, text) = rest.split_once(' ').unwrap_or((rest, ""));
                for name in ["search", "password", "name", "hotspot-name", "bluetooth-name", "date", "time", "code"] {
                    if name == field {
                        self.stack.top().list.set_text(name, text);
                        self.event(Event::Typed(name));
                    }
                }
            }
            ("back", _) => self.back(),
            ("theme", id) => {
                let all = crate::pages::themes();
                if let Some(t) = all.iter().find(|t| t.get("id").text() == id) {
                    theme::try_on(&t.json());
                }
            }
            _ => eprintln!("{s}? See the top of main.rs"),
        }
    }
    /// Listens to the services that the page on top is about, while somebody can see it.
    fn follow(&mut self) {
        let from = self.stack.top().from.clone();
        let want = (self.visible && matches!(*self.phone, Phone::Real)).then_some(from.id);
        if self.watch.as_ref().map(|w| w.0) == want {
            return;
        }
        self.watch = None;
        let Some(id) = want else { return };
        let names = from.page.watches().iter().map(|n| n.strip_prefix('~').map_or((Bus::System, *n), |n| (Bus::Session, n)));
        let names: Vec<_> = names.map(|(b, n)| (b, n.to_owned())).collect();
        let watch = if names.is_empty() { None } else { Watch::new(names, move || from.refresh(false)).ok() };
        self.watch = Some((id, watch.into_iter().collect()));
    }
}
fn view(id: u64, page: Page, phone: &Arc<Phone>, tell: &Sender<News>) -> View {
    let mut list = List::new(page.title());
    if let Some(hint) = page.search() {
        list = list.searching(hint);
    }
    list.back = id > 0;
    let from = Source { id, page, phone: phone.clone(), tell: tell.clone(), state: Mutex::default(), over: AtomicBool::new(false) };
    let v = View { from: Arc::new(from), list, rows: vec![], fields: vec![] };
    v.from.refresh(false);
    v
}
/// An error for a person.
fn plain(e: &str) -> String {
    if ["AccessDenied", "NotAuthorized", "PermissionDenied", "Permission denied"].iter().any(|w| e.contains(w)) {
        return "Your phone didn't allow this.".into();
    }
    if e.contains("org.bluez.Error.Authentication") {
        return "Couldn't pair. Check the code and try again.".into();
    }
    if ["Timeout", "NoReply", "timed out", "Timed out"].iter().any(|w| e.contains(w)) {
        return "The phone didn't answer in time. Try again.".into();
    }
    if ["InProgress", "In progress", "AlreadyExists", "Busy"].iter().any(|w| e.contains(w)) {
        return "Your phone is still working on this.".into();
    }
    if ["NotAvailable", "NotSupported", "ServiceUnknown", "UnknownMethod", "NotFound"].iter().any(|w| e.contains(w)) {
        return "This isn't available right now.".into();
    }
    // what a service says in its own words is for the log, see `say`
    if e.contains("GDBus.Error:") {
        "Couldn't change this.".into()
    } else {
        e.into()
    }
}

impl ui::App for Settings {
    fn draw(&mut self, c: &mut Canvas) -> bool {
        if !std::mem::replace(&mut self.began, true) {
            self.wait_for(0);
            crate::log("the first frame");
        }
        while let Ok(n) = self.news.try_recv() {
            self.hear(n);
        }
        for t in std::mem::take(&mut self.fingers) {
            self.finger(&t, c);
        }
        while let Ok(a) = self.acts.try_recv() {
            match a {
                script::Act::Touch(t) => self.finger(&t, c),
                script::Act::Turn(n) => ui::held::pretend(n),
                script::Act::Shot(to) => ui::save_frame(to),
                script::Act::Measure => ui::measure(false),
                script::Act::Other(s) => self.step(&s),
                script::Act::Close => self.closed = true,
            }
        }
        while let Some(e) = self.stack.top().list.listen(c) {
            self.event(e);
        }
        while let Ok((name, q)) = self.asks.1.try_recv() {
            self.asked(name, q);
        }
        if self.ask.is_none() && !matches!(self.stack.top().from.page, Page::Code(_)) {
            self.pending = None; // the page for the code was left: that is a no
        }
        self.follow();
        let mut more = self.stack.draw(c, |c, v, x| v.list.draw(c, x));
        if let Some(a) = &mut self.ask {
            more |= a.draw(c);
        }
        more | self.draw_said(c)
    }
    fn touch(&mut self, t: &Touch) {
        self.fingers.push(*t);
    }
    fn turned(&mut self) -> usize {
        if self.stack.top().list.typing() {
            0
        } else {
            ui::held::turned()
        }
    }
    fn visible(&mut self, on: bool) {
        self.visible = on;
        ui::held::in_sight(on);
        // every page, not only the one on top: another program may have opened a page meanwhile, and the one below would sleep on
        for v in self.stack.all() {
            v.from.over.store(!on, Relaxed);
        }
        if on {
            self.stack.top().from.refresh(false);
        } else {
            self.stack.top().list.rest();
        }
    }
    fn done(&mut self) -> bool {
        self.closed || self.until.is_some_and(|t| now() >= t)
    }
}
impl Settings {
    fn draw_said(&mut self, c: &mut Canvas) -> bool {
        let (t, k) = (now(), theme::get());
        let Some((s, since)) = &self.say else { return false };
        if ms(t - since) > SAY_MS as f64 {
            self.say = None;
            return false;
        }
        let up = self.said.value(t);
        let (x, w) = card(c.w);
        let lines = wrap(c, s, medium(15.0), w - 36.0);
        let h = 28.0 + 20.0 * lines.len() as f32;
        let r = Rect::new(x, c.h - (h + 18.0) * up, w, h);
        c.rect(r, 16.0, k.on);
        for (n, line) in lines.iter().enumerate() {
            c.text(line, r.x + 18.0, r.y + 24.0 + 20.0 * n as f32, medium(15.0), Align::Left, k.page);
        }
        self.said.moving(t)
    }
}
