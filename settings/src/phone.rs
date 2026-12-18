//! The phone's services, or an invented phone for pictures and tests.
//!
//! Who is called is one text: `net.connman / net.connman.Manager.GetServices` is the name on the system's bus, the object
//! and the method. A `~` before the name means the user's bus.
use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;
use ui::bus::{self, quote, Asked, Bus, Watch, Who};
use ui::sys::lock;
use ui::Value;

pub const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
pub const MCE: &str = "com.nokia.mce /com/nokia/mce/request com.nokia.mce.request";
pub const PROFILE: &str = "~com.nokia.profiled /com/nokia/profiled com.nokia.profiled";

pub enum Phone {
    Real,
    /// Answers as in demo.txt, changed by what is done. The other one hears what Bluetooth devices ask.
    Demo(Mutex<BTreeMap<String, Value>>, Mutex<Option<Tell>>),
}
/// For the name of a Bluetooth device and what it wants to know.
pub type Tell = Sender<(String, Asked)>;
const DEVICE: &str = "org.bluez.Device1";
/// What BlueZ calls while it pairs, from its documentation.
const AGENT: &CStr = c"<node><interface name='org.bluez.Agent1'>
<method name='Release'/><method name='Cancel'/>
<method name='RequestPinCode'><arg type='o' direction='in'/><arg type='s' direction='out'/></method>
<method name='DisplayPinCode'><arg type='o' direction='in'/><arg type='s' direction='in'/></method>
<method name='RequestPasskey'><arg type='o' direction='in'/><arg type='u' direction='out'/></method>
<method name='DisplayPasskey'><arg type='o' direction='in'/><arg type='u' direction='in'/><arg type='q' direction='in'/></method>
<method name='RequestConfirmation'><arg type='o' direction='in'/><arg type='u' direction='in'/></method>
<method name='RequestAuthorization'><arg type='o' direction='in'/></method>
<method name='AuthorizeService'><arg type='o' direction='in'/><arg type='s' direction='in'/></method>
</interface></node>";

/// How another program asks for a page while this one runs: `showPage Wifi`. The name on the bus is the one that the sandbox gives to the app.
const DOOR: &CStr = c"<node><interface name='io.bnblab.sharan.settings'>
<method name='showPage'><arg type='s' direction='in'/></method>
</interface></node>";

/// Sharan's own command, which switches the home screen and the keyboard. Its name stands here and nowhere else.
pub const COMMAND: &str = "/usr/bin/sharan"; // by its path: in the sandbox no search may find it
/// In the home folder: where the open keyboard program keeps which keyboard it shows. The command writes it.
pub const KEYBOARD: &str = ".config/maliit.org/server.conf";
/// The line in there that says it is Sharan's.
pub const OWN_KEYBOARD: &str = "onscreen\\active=sharan-keyboard.qml:";

pub fn who(at: &str) -> Option<(Who<'_>, &str)> {
    let mut words = at.split(' ');
    let (name, path, (interface, method)) = (words.next()?, words.next()?, words.next()?.rsplit_once('.')?);
    let (bus, name) = name.strip_prefix('~').map_or((Bus::System, name), |n| (Bus::Session, n));
    Some((Who(bus, name, path, interface), method))
}

impl Phone {
    pub fn demo() -> Phone {
        let lines = include_str!("demo.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
        let read = |l: &str| {
            let (at, v) = l.split_once(" = ")?;
            Some((at.to_owned(), Value::parse(v)?))
        };
        Phone::Demo(Mutex::new(lines.map(|l| read(l).unwrap_or_else(|| panic!("demo.txt: {l}"))).collect()), Mutex::default())
    }
    fn invented(&self, key: &str) -> Option<Result<Value, String>> {
        let Phone::Demo(m, _) = self else { return None };
        Some(lock(m).get(key).cloned().ok_or(format!("nothing invented for {key}")))
    }

    /// Calls a method and waits. What it returns is a list.
    pub fn call(&self, at: &str, kind: &str, args: &str) -> Result<Value, String> {
        match self {
            Phone::Real => {
                let (to, method) = who(at).ok_or("a wrong address")?;
                bus::call(&to, method, kind, args)
            }
            Phone::Demo(..) if at.ends_with(".Device1.Pair") => self.pair(at),
            Phone::Demo(m, _) => invent(&mut lock(m), at, args),
        }
    }
    /// The first thing a method returns. What fails is empty, and said on the terminal: a page shows what is left.
    pub fn ask(&self, at: &str, kind: &str, args: &str) -> Value {
        match self.call(at, kind, args) {
            Ok(v) => v.at(0).clone(),
            Err(e) => {
                crate::failed(&format!("{at}: {e}"));
                Value::None
            }
        }
    }
    pub fn get(&self, at: &str) -> Value {
        self.ask(at, "()", "()")
    }
    /// A setting of the part that looks after the display, the battery and the buttons.
    pub fn mce(&self, key: &str) -> Value {
        self.ask(&format!("{MCE}.get_config"), "(s)", &format!("('/system/osso/dsm/{key}',)"))
    }
    /// One of the profile for sounds.
    pub fn sound(&self, key: &str) -> String {
        self.ask(&format!("{PROFILE}.get_value"), "(ss)", &format!("('general', '{key}')")).text().into()
    }

    pub fn setting(&self, key: &str) -> Value {
        match self.invented(key) {
            Some(v) => v.unwrap_or_default(),
            None => bus::setting(key).unwrap_or_else(|e| {
                crate::failed(&format!("{key}: {e}"));
                Value::None
            }),
        }
    }
    pub fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let Phone::Demo(m, _) = self else { return bus::set_setting(key, value) };
        let value = Value::parse(value).ok_or("a wrong value")?;
        if key.ends_with("/colors") {
            ui::theme::try_on(value.text()); // nothing in dconf changed
        }
        lock(m).insert(key.into(), value);
        Ok(())
    }

    /// Empty if it cannot be read.
    pub fn file(&self, path: &str) -> String {
        match self.invented(&format!("file {path}")) {
            Some(v) => v.unwrap_or_default().text().into(),
            None => std::fs::read_to_string(path).unwrap_or_default().trim().into(),
        }
    }
    pub fn exists(&self, path: &str) -> bool {
        self.invented(&format!("file {path}")).map_or_else(|| Path::new(path).exists(), |v| v.is_ok())
    }
    /// The names of the files in a folder, in order.
    pub fn files(&self, folder: &str) -> Vec<String> {
        if let Some(v) = self.invented(&format!("folder {folder}")) {
            return v.unwrap_or_default().list().iter().map(|v| v.text().into()).collect();
        }
        let all = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let mut all: Vec<String> = all.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        all.sort();
        all
    }
    /// Changes one line of a file as GLib and Qt write them.
    pub fn set_line(&self, path: &str, key: &str, value: &str) -> Result<(), String> {
        let text = with_line(&self.file(path), key, value);
        match self {
            // In place: the file belongs to the system and keeps its owner and rights, so no new file is moved over it. One
            // write puts the whole text and then the end is cut, so that nobody ever reads an empty file.
            Phone::Real => {
                use std::io::Write;
                let put = |mut f: std::fs::File| f.write_all(text.as_bytes()).and_then(|()| f.set_len(text.len() as u64));
                std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(path).and_then(put).map_err(|e| e.to_string())
            }
            Phone::Demo(m, _) => {
                lock(m).insert(format!("file {path}"), Value::Text(text));
                Ok(())
            }
        }
    }
    /// The size and the free bytes of the disk that a folder is on.
    pub fn space(&self, folder: &str) -> (u64, u64) {
        if let Some(v) = self.invented(&format!("space {folder}")) {
            let v = v.unwrap_or_default();
            return (v.at(0).int().unwrap_or(0) as u64, v.at(1).int().unwrap_or(0) as u64);
        }
        let Ok(folder) = CString::new(folder) else { return (0, 0) };
        // SAFETY: the name ends in zero; statvfs fills in the zeroed struct
        unsafe {
            let mut s: libc::statvfs64 = std::mem::zeroed();
            if libc::statvfs64(folder.as_ptr(), &mut s) != 0 {
                return (0, 0);
            }
            (s.f_blocks * s.f_frsize, s.f_bavail * s.f_frsize)
        }
    }
    /// The bytes of everything in a folder.
    pub fn size(&self, folder: &str) -> u64 {
        match self.invented(&format!("size {folder}")) {
            Some(v) => v.unwrap_or_default().int().unwrap_or(0) as u64,
            None => size(Path::new(folder)),
        }
    }
    /// Runs Sharan's own command with these words and waits for it. The invented phone knows the keyboard's switch only.
    pub fn command(&self, words: &str) -> Result<(), String> {
        match self {
            Phone::Real => {
                let done = std::process::Command::new(COMMAND).args(words.split(' ')).output().map_err(|e| format!("{COMMAND}: {e}"))?;
                let said = if done.stderr.is_empty() { done.stdout } else { done.stderr };
                if done.status.success() {
                    Ok(())
                } else {
                    Err(String::from_utf8_lossy(&said).trim().to_owned())
                }
            }
            Phone::Demo(m, _) => {
                let text = if words.ends_with(" on") { format!("[maliit]\n{OWN_KEYBOARD}") } else { String::new() };
                lock(m).insert(format!("file {}/{KEYBOARD}", self.home()), Value::Text(text));
                Ok(())
            }
        }
    }
    pub fn home(&self) -> String {
        match self {
            Phone::Real => std::env::var("HOME").unwrap_or_default(),
            Phone::Demo(..) => "/home/demo".into(),
        }
    }
    /// Seconds since 1970, and since the phone started.
    pub fn now(&self) -> (i64, i64) {
        match self {
            Phone::Real => (ui::sys::clock(0) / 1_000_000_000, ui::sys::clock(7) / 1_000_000_000),
            Phone::Demo(..) => (1_797_159_600, 273_900), // 2026-12-13 11:00 UTC
        }
    }
    /// The volume of music and videos: where it is and how many steps there are. The sound server has a line of its own.
    pub fn volume(&self) -> Result<(i64, i64), String> {
        let get =
            |what| Ok::<_, String>(self.media("Get", "(ss)", &format!("('com.Meego.MainVolume2', '{what}')"))?.at(0).int().unwrap_or(0));
        Ok((get("CurrentStep")?, get("StepCount")?))
    }
    pub fn set_volume(&self, step: i64) -> Result<(), String> {
        self.media("Set", "(ssv)", &format!("('com.Meego.MainVolume2', 'CurrentStep', <uint32 {step}>)")).map(drop)
    }
    /// Plays a sound file once, as loud as the phone rings; the one before stops. The same file again only stops.
    pub fn play(&self, file: Option<&str>) -> Result<(), String> {
        // ponytail: nobody says here when a sound is over, so the first tap after that does nothing; the service has a signal
        static NOW: Mutex<Option<(String, i64)>> = Mutex::new(None);
        const FEEDBACK: &str = "com.nokia.NonGraphicFeedback1.Backend /com/nokia/NonGraphicFeedback1 com.nokia.NonGraphicFeedback1";
        let mut now = lock(&NOW);
        let before = now.take();
        if let Some((_, id)) = &before {
            self.call(&format!("{FEEDBACK}.Stop"), "(u)", &format!("({id},)"))?;
        }
        let Some(file) = file.filter(|f| before.is_none_or(|b| b.0 != **f)) else { return Ok(()) };
        let args = format!("('default', {{'sound.filename': <{}>}})", quote(file));
        let id = self.call(&format!("{FEEDBACK}.Play"), "(sa{sv})", &args)?;
        *now = Some((file.into(), id.at(0).int().unwrap_or(0)));
        Ok(())
    }
    /// A text from the web.
    pub fn web(&self, url: &str) -> Result<String, String> {
        match self.invented(&format!("web {url}")) {
            Some(v) => Ok(v.map_or("{}".into(), |v| v.text().into())),
            None => crate::web::get(url),
        }
    }
    /// Passes on what Bluetooth devices ask while we pair with them, until the watch is dropped.
    pub fn agent(&self, tell: Tell) -> Result<Option<Watch>, String> {
        if let Phone::Demo(_, t) = self {
            *lock(t) = Some(tell);
            return Ok(None);
        }
        let hear = move |q: Asked| {
            let _ = tell.send((crate::pages::device_name(&Phone::Real, q.args.at(0).text()), q));
            ui::wake();
        };
        let watch = Watch::object(Bus::System, c"/org/sharan/settings/agent", AGENT, hear)?;
        let args = "('/org/sharan/settings/agent', 'KeyboardDisplay')";
        self.call("org.bluez /org/bluez org.bluez.AgentManager1.RegisterAgent", "(os)", args)?;
        Ok(Some(watch))
    }
    /// Hears which page another program wants to see, until the watch is dropped.
    pub fn doors(&self, open: impl Fn(&str) + Send + 'static) -> Result<Option<Watch>, String> {
        if let Phone::Demo(..) = self {
            return Ok(None);
        }
        let hear = move |q: Asked| {
            open(q.args.at(0).text());
            q.answer(Ok(("()", "()".into())));
        };
        let watch = Watch::object(Bus::Session, c"/", DOOR, hear)?;
        let name = "~org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus.RequestName";
        self.call(name, "(su)", "('io.bnblab.sharan.settings', 4)")?;
        Ok(Some(watch))
    }
    /// The invented devices ask for everything that BlueZ knows, one thing each.
    fn pair(&self, at: &str) -> Result<Value, String> {
        let path = at.split(' ').nth(1).unwrap_or_default();
        let name = crate::pages::device_name(self, path);
        let (method, more, right) = match name.as_str() {
            "Mia's Phone" => ("RequestConfirmation", ", 482915", "()"),
            "Travel Speaker" => ("RequestPinCode", "", "('0000',)"),
            "Desk Keyboard" => ("DisplayPasskey", ", 715204, 0", "()"),
            _ => ("", "", ""),
        };
        if !method.is_empty() {
            let Phone::Demo(_, tell) = self else { return Err("not invented".into()) };
            let tell = lock(tell).clone().ok_or("nobody to ask")?;
            let (answer, answered) = channel();
            let args = Value::parse(&format!("({}{more},)", quote(path))).unwrap_or_default();
            tell.send((name, Asked::new(method, args, move |a| drop(answer.send(a))))).map_err(|e| e.to_string())?;
            ui::wake();
            match answered.recv() {
                Ok(Ok((_, text))) if text == right => {}
                _ => return Err("GDBus.Error:org.bluez.Error.AuthenticationFailed: Authentication Failed".into()),
            }
            if method == "DisplayPasskey" {
                std::thread::sleep(Duration::from_secs(2)); // the code is being typed there
            }
        }
        self.call(&format!("org.bluez {path} {PROPERTIES}.Set"), "(ssv)", &format!("('{DEVICE}', 'Paired', <true>)"))
    }
    fn media(&self, method: &str, kind: &str, args: &str) -> Result<Value, String> {
        const PATH: &str = "/com/meego/mainvolume2";
        if let Phone::Demo(..) = self {
            return self.call(&format!("sound {PATH} {PROPERTIES}.{method}"), kind, args);
        }
        let lookup = format!("~org.PulseAudio1 /org/pulseaudio/server_lookup1 {PROPERTIES}.Get");
        let address = self.call(&lookup, "(ss)", "('org.PulseAudio.ServerLookup1', 'Address')")?;
        bus::call_server(address.at(0).text(), PATH, PROPERTIES, method, kind, args)
    }
}

fn size(folder: &Path) -> u64 {
    let all = std::fs::read_dir(folder).into_iter().flatten().flatten();
    all.filter_map(|e| Some((e.metadata().ok()?, e.path()))).map(|(m, p)| if m.is_dir() { size(&p) } else { m.len() }).sum()
}
/// `key` is as in the file: `gps\enabled`.
pub fn line<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key)).map_or("", |(_, v)| v.trim())
}
fn with_line(text: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let new = format!("{key}={value}");
    match lines.iter_mut().find(|l| l.split_once('=').is_some_and(|(k, _)| k.trim() == key)) {
        Some(l) => *l = new,
        None => lines.push(new),
    }
    lines.join("\n") + "\n"
}

/// What the invented phone answers, and what changes then.
fn invent(all: &mut BTreeMap<String, Value>, at: &str, args: &str) -> Result<Value, String> {
    let (key, known) = (format!("{at} {args}"), |all: &BTreeMap<String, Value>, k: &str| all.get(k).cloned());
    if let Some(v) = known(all, &key).or_else(|| known(all, at)) {
        return Ok(v);
    }
    let (to, method) = who(at).ok_or("a wrong address")?;
    let here = format!("{}{} {}", if to.0 == Bus::Session { "~" } else { "" }, to.1, to.2);
    let a = Value::parse(args).ok_or("wrong arguments")?;
    let text = |i| quote(a.at(i).text());
    let one = |v: &Value| Value::List(vec![v.clone()]);
    let single = format!("{here} {PROPERTIES}.Get ({}, {})", text(0), text(1));
    if method == "Set" && all.contains_key(&single) {
        all.insert(single, one(a.at(2)));
        return Ok(Value::List(vec![]));
    }
    if method == "wall_clock_settings" {
        let (what, zone) = (a.at(0).at(0).int().unwrap_or(0), a.at(0).at(3).clone());
        if let Some(Value::List(l)) = all.get_mut(&format!("{here} {}.get_wall_clock_info", to.3)) {
            if let Some(Value::List(clock)) = l.first_mut() {
                // 1 or 2: set by the network or by hand, 64 or 256: the same for the zone
                match what {
                    1..=6 => clock[0] = Value::Bool(what == 1),
                    64 | 256 => clock[1] = Value::Bool(what == 64),
                    _ => {}
                }
                if !zone.text().is_empty() {
                    clock[10] = zone;
                }
            }
        }
        return Ok(one(&Value::Bool(true)));
    }
    match method {
        // the invented cards know one PIN
        "LockPin" | "UnlockPin" | "ChangePin" => {
            let key = format!("{here} {}.GetProperties", to.3);
            if a.at(1).text() != "1234" {
                return Err("GDBus.Error:org.ofono.Error.Failed: Operation failed".into());
            }
            if let Some(Value::List(l)) = all.get_mut(&key) {
                let locked = if method == "UnlockPin" { vec![] } else { vec![Value::Text("pin".into())] };
                l[0].set("LockedPins", Value::List(locked));
            }
            return Ok(Value::List(vec![]));
        }
        "SetEnabledModems" => {
            if let Some(Value::List(l)) = all.get_mut(&format!("{here} {}.GetAll", to.3)) {
                l[2] = a.at(0).clone();
            }
            return Ok(Value::List(vec![]));
        }
        "setChannelEnabled" => {
            if let Some(Value::List(l)) = all.get_mut(&format!("{here} {}.modemState ({},)", to.3, text(0))) {
                let mut channels = l[0].get("optionalChannels").clone();
                if let Value::List(c) = &mut channels {
                    c.iter_mut().filter(|c| c.get("id").text() == a.at(1).text()).for_each(|c| c.set("enabled", a.at(3).clone()));
                }
                l[0].set("optionalChannels", channels);
            }
            return Ok(Value::List(vec![]));
        }
        // a property of its own each
        "SetProperty" if to.3 == "org.sailfishos.connman.GlobalProxy" => {
            all.insert(format!("{here} {}.GetProperty ({},)", to.3, text(0)), one(a.at(1)));
            return Ok(Value::List(vec![]));
        }
        _ => {}
    }
    // where the answer to the question for the same thing is
    let (key, name, new) = match method {
        "SetProperty" => (format!("{here} {}.GetProperties", to.3), a.at(0).text(), a.at(1)),
        "Set" => (format!("{here} {PROPERTIES}.GetAll ({},)", text(0)), a.at(1).text(), a.at(2)),
        "set_config" if to.1 == "com.nokia.mce" => (format!("{MCE}.get_config ({},)", text(0)), "", a.at(1)),
        "set_config" => (format!("{here} {}.get_config", to.3), "", a.at(0)),
        "set_mode" => (format!("{here} {}.mode_request", to.3), "", a.at(0)),
        "set_profile" => (format!("{PROFILE}.get_profile"), "", a.at(0)),
        "set_value" => (format!("{PROFILE}.get_value ({}, {})", text(0), text(1)), "", a.at(2)),
        "SetEnabled" => (format!("{here} {}.GetEnabled", to.3), "", a.at(0)),
        "setAlertsEnabled" => (format!("{here} {}.alertsEnabled", to.3), "", a.at(0)),
        _ => return Ok(Value::List(vec![])), // it was done
    };
    if name.is_empty() {
        all.insert(key, one(new));
        return Ok(one(&Value::Bool(true)));
    }
    if let Some(mut v) = all.get(&key).cloned() {
        if let Value::List(l) = &mut v {
            l[0].set(name, new.clone());
        }
        all.insert(key, v);
        return Ok(Value::List(vec![]));
    }
    // it is one of a list of objects: the first one that has this path
    let changed = all.values_mut().any(|v| {
        let Value::List(out) = v else { return false };
        match out.first_mut() {
            Some(Value::List(objects)) => objects.iter_mut().any(|o| match o {
                Value::List(o) if o.len() == 2 && o[0].text() == to.2 => {
                    o[1].set(name, new.clone());
                    true
                }
                _ => false,
            }),
            Some(Value::Map(objects)) => objects.iter_mut().filter(|o| o.0.text() == to.2).any(|o| {
                let mut part = o.1.get(a.at(0).text()).clone();
                part.set(name, new.clone());
                o.1.set(a.at(0).text(), part);
                true
            }),
            _ => false,
        }
    });
    if changed {
        Ok(Value::List(vec![]))
    } else {
        Err(format!("nothing invented for {at} {args}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        let (to, method) = who("~org.a /b/c org.a.B.Do").unwrap();
        assert_eq!((to, method), (Who(Bus::Session, "org.a", "/b/c", "org.a.B"), "Do"));
        assert!(who("org.a /b").is_none());
    }
    #[test]
    fn lines_of_files() {
        let text = "[location]\nenabled=false\ngps\\enabled = true";
        assert_eq!((line(text, "enabled"), line(text, "gps\\enabled"), line(text, "x")), ("false", "true", ""));
        assert_eq!(with_line(text, "enabled", "true"), "[location]\nenabled=true\ngps\\enabled = true\n");
        assert_eq!(with_line("", "a", "1"), "a=1\n");
    }
    #[test]
    fn the_invented_phone_changes() {
        let p = Phone::demo();
        p.call(&format!("{MCE}.set_config"), "(sv)", "('/system/osso/dsm/display/display_brightness', <7>)").unwrap();
        assert_eq!(p.mce("display/display_brightness").int(), Some(7));
        p.call("net.connman / net.connman.Manager.SetProperty", "(sv)", "('OfflineMode', <true>)").unwrap();
        assert!(p.get("net.connman / net.connman.Manager.GetProperties").get("OfflineMode").on());
        p.call("net.connman /net/connman/technology/wifi net.connman.Technology.SetProperty", "(sv)", "('Powered', <false>)").unwrap();
        let all = p.get("net.connman / net.connman.Manager.GetTechnologies");
        assert!(all.list().iter().any(|t| t.at(0).text().ends_with("wifi") && !t.at(1).get("Powered").on()));
        p.set_volume(3).unwrap();
        assert_eq!(p.volume().unwrap().0, 3);
    }
    #[test]
    fn pairing_asks() {
        let p = Phone::demo();
        let (tell, asked) = channel();
        p.agent(tell).unwrap();
        let pair = |n: u32| p.call(&format!("org.bluez /org/bluez/hci0/dev_{n:02} {DEVICE}.Pair"), "()", "()").is_ok();
        let paired = |n: u32| {
            let all = p.get("org.bluez / org.freedesktop.DBus.ObjectManager.GetManagedObjects");
            all.get(&format!("/org/bluez/hci0/dev_{n:02}")).get(DEVICE).get("Paired").on()
        };
        let answered = |n: u32, answer: bus::Answer| {
            std::thread::scope(|s| {
                let done = s.spawn(|| pair(n));
                let (name, q) = asked.recv().unwrap();
                let was = (name, q.method.clone(), q.args.at(1).int());
                q.answer(answer);
                (was, done.join().unwrap())
            })
        };
        let yes = || Ok(("()", "()".to_owned()));
        assert!(!answered(5, Err("org.bluez.Error.Rejected")).1 && !paired(5));
        assert_eq!(answered(5, yes()), (("Mia's Phone".into(), "RequestConfirmation".into(), Some(482_915)), true));
        assert!(!answered(6, Ok(("(s)", "('1234',)".into()))).1 && !paired(6));
        assert!(answered(6, Ok(("(s)", "('0000',)".into()))).1 && answered(7, yes()).1);
        assert!(pair(4) && [4, 5, 6, 7].into_iter().all(paired));
    }
    /// The object that BlueZ would call, on a bus of its own: check.py starts one.
    #[test]
    fn an_object_answers() {
        const BUS: Who = Who(Bus::Session, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus");
        if bus::call(&BUS, "RequestName", "(su)", "('org.sharan.test', 0)").is_err() {
            return eprintln!("no bus here");
        }
        let hear = |q: Asked| match q.method.as_str() {
            "RequestPasskey" => drop(std::thread::spawn(move || q.answer(Ok(("(u)", "(482915,)".into()))))), // later
            "Cancel" => q.answer(Ok(("()", "()".into()))),
            _ => {} // forgotten
        };
        let watch = Watch::object(Bus::Session, c"/agent", AGENT, hear).unwrap();
        let there = Who(Bus::Session, "org.sharan.test", "/agent", "org.bluez.Agent1");
        let soon = |ok: bool| {
            (0..100).any(|_| {
                std::thread::sleep(Duration::from_millis(20));
                bus::call(&there, "Cancel", "()", "()").is_ok() == ok
            })
        };
        assert!(soon(true));
        assert_eq!(bus::call(&there, "RequestPasskey", "(o)", "('/x',)").unwrap().at(0).int(), Some(482_915));
        assert!(bus::call(&there, "RequestConfirmation", "(ou)", "('/x', 1)").unwrap_err().contains("NoReply"));
        drop(watch);
        assert!(soon(false));
    }
}
