//! What a row does when it is pressed. Plain data: a page is only a description, and a test can look through all of them.
use crate::pages::Page;
use crate::phone::{Phone, MCE, PROFILE};
use ui::bus::quote;

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(Page),
    /// A page that only the phone's own Settings have, by their name for it.
    Away(String),
    /// A method of a service, with the type of its arguments and themselves as GLib writes them.
    Call(String, &'static str, String),
    /// Makes a network with these arguments of connman's `CreateService` and joins it.
    Create(String),
    /// A setting in dconf.
    Set(&'static str, String),
    /// A line of a settings file.
    Line(&'static str, &'static str, String),
    /// Sets the clock by hand: the seconds since 1970 that a clock on the wall shows, in the phone's own time zone.
    Clock(i64),
    /// Sharan's own command with these words: what only it can switch.
    Command(String),
    /// Plays this sound file, or stops it if it is the one that plays.
    Play(String),
    Quiet,
    /// The volume of music and videos.
    Volume(String),
    /// `{}` in there becomes the place of a slider: from, to.
    Range(f32, f32, Box<Act>),
    Ask(Box<Question>),
    /// One after the other, until one fails.
    All(Vec<Act>),
    /// And then this page is over.
    Last(Box<Act>),
    /// What was typed is used, see `forms`.
    Send(Form),
    /// Yes to what a Bluetooth device asks, with the code that was typed if it wants one.
    Answer,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub title: String,
    pub text: String,
    pub yes: &'static str,
    /// It cannot be undone.
    pub bad: bool,
    pub act: Act,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Form {
    /// Joins the network with this path.
    Join(String),
    Hidden,
    /// The name of the phone for Bluetooth, at this adapter.
    BluetoothName(String),
    Hotspot,
    Clock,
    /// A method of a SIM card's PIN: the modem, which card of the page it is, `LockPin`, `UnlockPin` or `ChangePin`, and
    /// whether it is the last try before the card locks.
    Pin(String, usize, &'static str, bool),
    /// An access point at this path: whether it is in use, and whether it is for MMS.
    Context(String, bool, bool),
    /// The proxy for all networks.
    Proxy,
    /// Signs in to the Wi-Fi network with this path with a user name.
    Enterprise(String),
}
/// The fields of the PIN on its page, for each card: the PIN, the current one, the new one and the new one again.
pub const PIN_FIELDS: [[&str; 4]; 2] =
    [["pin-1", "old-pin-1", "new-pin-1", "again-pin-1"], ["pin-2", "old-pin-2", "new-pin-2", "again-pin-2"]];
pub const GLOBAL_PROXY: &str = "net.connman / org.sailfishos.connman.GlobalProxy";

pub fn ask(title: impl Into<String>, text: impl Into<String>, yes: &'static str, bad: bool, act: Act) -> Act {
    Act::Ask(Box::new(Question { title: title.into(), text: text.into(), yes, bad, act }))
}
pub fn call(at: impl Into<String>, kind: &'static str, args: impl Into<String>) -> Act {
    Act::Call(at.into(), kind, args.into())
}
pub fn mce(key: &str, value: &str) -> Act {
    call(format!("{MCE}.set_config"), "(sv)", format!("('/system/osso/dsm/{key}', <{value}>)"))
}
pub fn sound(key: &str, value: &str) -> Act {
    call(format!("{PROFILE}.set_value"), "(sss)", format!("('general', '{key}', {})", quote(value)))
}
/// Changes a property of connman's or ofono's: `at` is the service, the object and the interface.
pub fn property(at: &str, name: &str, value: impl AsRef<str>) -> Act {
    call(format!("{at}.SetProperty"), "(sv)", format!("('{name}', <{}>)", value.as_ref()))
}

impl Act {
    /// With the place of a slider, from 0 to 1.
    pub fn at(&self, place: f32) -> Act {
        let Act::Range(from, to, act) = self else { return self.clone() };
        let n = (from + (to - from) * place).round().to_string();
        let put = |s: &str| s.replace("{}", &n);
        match act.as_ref() {
            Act::Call(at, kind, args) => Act::Call(at.clone(), kind, put(args)),
            Act::Volume(_) => Act::Volume(n),
            other => other.clone(),
        }
    }
    /// Does it, waiting for the phone.
    pub fn run(&self, p: &Phone) -> Result<(), String> {
        match self {
            Act::Away(page) => {
                let at = "~com.jolla.settings /com/jolla/settings/ui com.jolla.settings.ui.showPage";
                p.call(at, "(s)", &format!("({},)", quote(page))).map(drop).map_err(|e| format!("The original settings didn't open: {e}"))
            }
            // the card only says that it failed: most likely the PIN was wrong, and the page shows the tries left
            Act::Call(at, kind, args) if at.contains(".SimManager.") => p.call(at, kind, args).map(drop).map_err(|e| {
                crate::failed(&e);
                "The SIM card didn't accept this. Check the PIN.".to_owned()
            }),
            // the clock's service says no with an answer, not with an error
            Act::Call(at, kind, args) => match p.call(at, kind, args)? {
                no if at.starts_with("com.nokia.time ") && *no.at(0) == ui::Value::Bool(false) => {
                    Err("The phone's clock didn't accept this.".into())
                }
                _ => Ok(()),
            },
            Act::Clock(wall) => by_hand(*wall, p).run(p),
            Act::Create(args) => {
                let made = p.call("net.connman / net.connman.Manager.CreateService", "(sssa(ss))", args)?;
                p.call(&format!("net.connman {} net.connman.Service.Connect", made.at(0).text()), "()", "()").map(drop)
            }
            Act::Set(key, value) => p.set(key, value),
            Act::Line(file, key, value) => p.set_line(file, key, value),
            Act::Command(words) => p.command(words),
            Act::Play(file) => p.play(Some(file)),
            Act::Quiet => p.play(None),
            Act::Volume(step) => p.set_volume(step.parse().unwrap_or(0)),
            Act::All(l) => l.iter().try_for_each(|a| a.run(p)),
            Act::Last(a) => a.run(p),
            // these are for the window
            Act::Open(_) | Act::Range(..) | Act::Ask(_) | Act::Send(_) | Act::Answer => Err("nothing to do".into()),
        }
    }
}

const WIFI: &str = "net.connman /net/connman/technology/wifi net.connman.Technology";

/// What a form does, from what was typed into its fields, or what is wrong with that.
pub fn forms(form: &Form, text: impl Fn(&str) -> String) -> Result<Act, String> {
    let password = |empty: bool| {
        let s = text("password");
        match s.chars().count() {
            0 if empty => Ok(s),
            8..=63 => Ok(s),
            64 if s.chars().all(|c| c.is_ascii_hexdigit()) => Ok(s),
            _ => Err("Wi-Fi passwords need at least 8 characters.".to_owned()),
        }
    };
    match form {
        Form::Join(path) => {
            let at = format!("net.connman {path} net.connman.Service");
            Ok(Act::All(vec![
                property(&at, "Passphrase", quote(&password(false)?)),
                property(&at, "AutoConnect", "true"),
                call(format!("{at}.Connect"), "()", "()"),
            ]))
        }
        Form::Hidden => {
            let (name, password) = (text("name"), password(true)?);
            if name.is_empty() || name.len() > 32 {
                return Err("Network names need 1 to 32 characters.".into());
            }
            let secure = if password.is_empty() { "none" } else { "psk" };
            let mut all = vec![("Name", name.as_str()), ("Security", secure), ("Hidden", "true"), ("AutoConnect", "true")];
            if !password.is_empty() {
                all.push(("Passphrase", &password));
            }
            let all: Vec<String> = all.iter().map(|(k, v)| format!("('{k}', {})", quote(v))).collect();
            let create = format!("('wifi', '', '', [{}])", all.join(", "));
            Ok(Act::Last(Box::new(Act::Create(create))))
        }
        Form::BluetoothName(path) => match text("bluetooth-name").trim() {
            "" => Err("Enter a name.".into()),
            name => {
                let args = format!("('org.bluez.Adapter1', 'Alias', <{}>)", quote(name));
                Ok(call(format!("org.bluez {path} org.freedesktop.DBus.Properties.Set"), "(ssv)", args))
            }
        },
        Form::Hotspot => {
            let (name, password) = (text("hotspot-name"), password(false)?);
            if name.is_empty() || name.len() > 32 {
                return Err("Network names need 1 to 32 characters.".into());
            }
            Ok(Act::All(vec![property(WIFI, "TetheringIdentifier", quote(&name)), property(WIFI, "TetheringPassphrase", quote(&password))]))
        }
        Form::Pin(modem, card, method, last) => {
            let fields = PIN_FIELDS.get(*card).ok_or("no such card")?;
            let code = |name: &str| {
                let s = text(name).trim().to_owned();
                if (4..=8).contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit()) {
                    Ok(s)
                } else {
                    Err("A PIN has 4 to 8 digits.".to_owned())
                }
            };
            let at = format!("org.ofono {modem} org.ofono.SimManager.{method}");
            let act = if *method == "ChangePin" {
                let (old, new) = (code(fields[1])?, code(fields[2])?);
                if text(fields[3]).trim() != new {
                    return Err("The new PINs aren't the same.".into());
                }
                call(at, "(sss)", format!("('pin', {}, {})", quote(&old), quote(&new)))
            } else {
                call(at, "(ss)", format!("('pin', {})", quote(&code(fields[0])?)))
            };
            let warn = "If this PIN is wrong, the SIM card locks, and you'll need the PUK code from your carrier.";
            Ok(if *last { ask("Last Try?", warn, "Continue", false, act) } else { act })
        }
        Form::Context(path, active, mms) => {
            let at = format!("org.ofono {path} org.ofono.ConnectionContext");
            let mut keys = vec![("AccessPointName", "apn"), ("Username", "apn-user"), ("Password", "apn-password")];
            if *mms {
                keys.extend([("MessageProxy", "mms-proxy"), ("MessageCenter", "mms-center")]);
            }
            if text("apn").trim().len() > 100 || text("apn").contains(char::is_whitespace) {
                return Err("An access point name has no spaces.".into());
            }
            let mut all: Vec<Act> = keys.iter().map(|(key, name)| property(&at, key, quote(text(name).trim()))).collect();
            if !*active {
                return Ok(Act::All(all));
            }
            all.insert(0, property(&at, "Active", "false"));
            Ok(ask("Save Access Point?", "Mobile data stops for a moment.", "Save", false, Act::All(all)))
        }
        Form::Proxy => {
            let server = text("proxy").trim().to_owned();
            if server.contains(char::is_whitespace) {
                return Err("Enter the server like proxy.example.com:8080.".into());
            }
            // without a server the phone looks for one on the network
            let way = if server.is_empty() {
                "{'Method': <'auto'>}".to_owned()
            } else {
                format!("{{'Method': <'manual'>, 'Servers': <[{}]>}}", quote(&server))
            };
            Ok(call(format!("{GLOBAL_PROXY}.SetProperty"), "(sv)", format!("('Configuration', <{way}>)")))
        }
        Form::Enterprise(path) => {
            let (user, password) = (text("user").trim().to_owned(), text("password"));
            if user.is_empty() || password.is_empty() {
                return Err("Enter your username and password.".into());
            }
            let at = format!("net.connman {path} net.connman.Service");
            let set = |key: &str, value: &str| property(&at, key, quote(value));
            Ok(Act::All(vec![
                set("EAP", "peap"),
                set("Phase2", "MSCHAPV2"),
                set("Identity", &user),
                set("Passphrase", &password),
                property(&at, "AutoConnect", "true"),
                call(format!("{at}.Connect"), "()", "()"),
            ]))
        }
        Form::Clock => {
            let wrong = || "Enter the date like 2026-12-31 and the time like 18:05.".to_owned();
            let (date, time) = (numbers(&text("date")).ok_or_else(wrong)?, numbers(&text("time")).ok_or_else(wrong)?);
            let (&[y, m, d], &[h, min]) = (date.as_slice(), time.as_slice()) else { return Err(wrong()) };
            if !(2020..2100).contains(&y) || !(1..=12).contains(&m) || !(1..=crate::words::days_in(y, m)).contains(&d) || h > 23 || min > 59
            {
                return Err(wrong());
            }
            Ok(Act::Clock(crate::words::days(y, m, d) * 86_400 + h * 3600 + min * 60))
        }
    }
}
/// What sets the clock to this time on the wall. It asks the clock's service, so it is not for the thread that draws.
fn by_hand(wall: i64, p: &Phone) -> Act {
    // the zone's distance to UTC is in what the clock's service says: good enough unless summer time changes between
    let east = p.get("com.nokia.time /com/nokia/time com.nokia.time.get_wall_clock_info").at(11).int().unwrap_or(0);
    // 4: to this value, which also means "by hand" from now on; one more number for the time in the same message and the service
    // refuses it. It counts from when the phone started
    wall_clock(4, wall - east - p.now().1, "")
}
/// Changes the clock. The numbers of what to do are those of timed's `wall_clock_settings`, which are open source.
pub fn wall_clock(what: u32, at_zero: i64, zone: &str) -> Act {
    let args = format!("(({what}, ({at_zero}, 0), 0, {}),)", quote(zone));
    call("com.nokia.time /com/nokia/time com.nokia.time.wall_clock_settings", "((u(iu)is))", args)
}
/// The numbers of a date or a time. The keyboard for digits has few signs, so any one may stand between them.
fn numbers(s: &str) -> Option<Vec<i64>> {
    s.trim().split(|c: char| !c.is_ascii_digit()).map(|n| n.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sliders() {
        let a = Act::Range(1.0, 100.0, Box::new(mce("x", "{}")));
        assert_eq!(a.at(0.5), mce("x", "51"));
        assert_eq!(Act::Range(0.0, 20.0, Box::new(Act::Volume(String::new()))).at(0.25), Act::Volume("5".into()));
    }
    #[test]
    fn what_is_typed() {
        let p = Phone::demo();
        let form = |f: Form, t: &'static [(&str, &str)]| forms(&f, |n| t.iter().find(|x| x.0 == n).map_or(String::new(), |x| x.1.into()));
        let Ok(Act::All(join)) = form(Form::Join("/s".into()), &[("password", "it's 8 long")]) else { panic!() };
        assert_eq!(join[0], call("net.connman /s net.connman.Service.SetProperty", "(sv)", "('Passphrase', <'it\\'s 8 long'>)"));
        assert!(form(Form::Join("/s".into()), &[("password", "short")]).is_err());
        assert!(form(Form::Hidden, &[]).is_err());
        let Ok(Act::Last(open)) = form(Form::Hidden, &[("name", "a")]) else { panic!() };
        assert!(matches!(*open, Act::Create(a) if a.contains("('Security', 'none')") && !a.contains("Passphrase")));
        for (date, time) in [("2026-02-30", "1:00"), ("2026-1-1", "24:00"), ("x", "1:1"), ("2026-1-1", "-1:00")] {
            let typed = |n: &str| if n == "date" { date.to_owned() } else { time.to_owned() };
            assert!(forms(&Form::Clock, typed).is_err(), "{date} {time}");
        }
        // an hour east of UTC in the invented phone, which runs for 273900 seconds
        let noon = Act::Clock(1_797_159_600 + 3600);
        assert_eq!(form(Form::Clock, &[("date", "2026-12-13"), ("time", "12:00")]), Ok(noon.clone()));
        // typed on the keys for digits
        assert_eq!(form(Form::Clock, &[("date", "2026.12.13"), ("time", "12.00")]), Ok(noon.clone()));
        // one thing to do with the time and no more, or the service says no: "to this value"
        assert_eq!(by_hand(1_797_159_600 + 3600, &p), wall_clock(4, 1_797_159_600 - 273_900, ""));
        assert_eq!(noon.run(&p), Ok(()));
    }
}
