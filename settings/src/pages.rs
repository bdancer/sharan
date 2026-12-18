//! What is on each page. A page is made new from what the phone says now, on a thread of its own, and the window draws it
//! again only if a row is different.
mod apps;
mod looks;

mod net;
mod security;
mod sound;
mod system;

use crate::act::{ask, property, Act};
use crate::phone::Phone;
use std::sync::{Arc, Mutex};
use ui::list::{Item, Kind, Row};
use ui::sys::lock;
use ui::{icon, rgb, Color, Value};

pub use looks::themes;
pub use net::device_name;
pub type Rows = Vec<Item<Act>>;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Main,
    Sharan,
    Looks,
    Display,
    DimAfter,
    LockAfter,
    Sounds,
    /// A choice of tones: the setting, and what it is called.
    Tones(&'static str, &'static str),
    Notifications,
    Weather,
    City(String),
    AddCity,
    Wifi,
    Network(String),
    Hidden,
    Hotspot,
    Bluetooth,
    Device(String),
    /// The code of the Bluetooth device with this name.
    Code(String),
    Sim,
    Vpn,
    Location,
    Usb,
    Battery,
    Storage,
    Time,
    Zone,
    Keyboards,
    Lock,
    Apps,
    App(String),
    About,
    Licenses,
    Gestures,
    Pin,
    Alerts,
    Certificates,
    /// The authorities of one kind: `tls`, `email` or `objsign`.
    Bundle(String),
    Proxy,
    /// Access points and carriers of the modem at this path.
    Mobile(String),
    /// An access point at this path.
    Context(String),
}
/// The pages that the search looks through: all that do not stand for one thing of many.
static SEARCHED: [Page; 27] = [
    Page::Sharan,
    Page::Looks,
    Page::Display,
    Page::Sounds,
    Page::Notifications,
    Page::Weather,
    Page::Wifi,
    Page::Hotspot,
    Page::Bluetooth,
    Page::Sim,
    Page::Vpn,
    Page::Location,
    Page::Usb,
    Page::Battery,
    Page::Storage,
    Page::Time,
    Page::Zone,
    Page::Keyboards,
    Page::Lock,
    Page::Apps,
    Page::About,
    Page::Hidden,
    Page::Gestures,
    Page::Pin,
    Page::Alerts,
    Page::Certificates,
    Page::Proxy,
];

const BLUE: Option<Color> = Some(rgb(0x1677E0));
const GREEN: Option<Color> = Some(rgb(0x1E9E53));
const ORANGE: Option<Color> = Some(rgb(0xE07B10));
const PINK: Option<Color> = Some(rgb(0xD6335C));
const PURPLE: Option<Color> = Some(rgb(0x6B4CCF));
const MAGENTA: Option<Color> = Some(rgb(0xB23A8E));
const TEAL: Option<Color> = Some(rgb(0x14807F));
const INDIGO: Option<Color> = Some(rgb(0x4A55C8));
const RED: Option<Color> = Some(rgb(0xD13A31));
const GREY: Option<Color> = Some(rgb(0x6B7480));

/// Whose news a page waits for: names on the buses, as in `phone`.
pub const CONNMAN: &str = "net.connman";
const BLUEZ: &str = "org.bluez";
const OFONO: &str = "org.ofono";
const MCE: &str = "com.nokia.mce";
const TIMED: &str = "com.nokia.time";

impl Page {
    /// By its name in this file, for tests: `Wifi`, or `Network /net/connman/...`.
    pub fn named(s: &str) -> Option<Page> {
        let (name, of) = s.split_once(' ').unwrap_or((s, ""));
        Some(match name {
            "Network" => Page::Network(of.into()),
            "Device" => Page::Device(of.into()),
            "Code" => Page::Code(of.into()),
            "City" => Page::City(of.into()),
            "App" => Page::App(of.into()),
            "Bundle" => Page::Bundle(of.into()),
            "Mobile" => Page::Mobile(of.into()),
            "Context" => Page::Context(of.into()),
            "Tones" => Page::Tones("ringing", "Ringtone"),
            _ => return Page::from_outside(name),
        })
    }
    /// What another program may ask for: a page of the list, and none of one app, network or device of its choosing.
    pub fn from_outside(name: &str) -> Option<Page> {
        Page::plain().find(|p| format!("{p:?}") == name)
    }
    /// All that do not stand for one thing of many.
    pub fn plain() -> impl Iterator<Item = Page> {
        let more = [Page::Main, Page::DimAfter, Page::LockAfter, Page::AddCity, Page::Licenses, Page::Tones("ringing", "Ringtone")];
        SEARCHED.iter().cloned().chain(more)
    }
    /// What is at the top: things that have a page of their own are called by their names.
    pub fn name(&self, p: &Phone) -> String {
        match self {
            Page::City(at) => looks::city_name(p, at),
            Page::Network(path) => net::network_name(p, path),
            Page::Device(path) => net::device_name(p, path),
            Page::App(file) => apps::name(p, file),
            Page::Bundle(kind) => security::bundle_name(kind),
            Page::Context(path) => net::context_name(p, path),
            other => other.title().into(),
        }
    }
    pub fn title(&self) -> &str {
        match self {
            Page::Main => "Settings",
            Page::Sharan => "Sharan",
            Page::Looks => "Theme and Wallpaper",
            Page::Display => "Display",
            Page::DimAfter => "Dim After",
            Page::LockAfter => "Turn Off After",
            Page::Sounds => "Sound and Vibration",
            Page::Tones(_, name) => name,
            Page::Notifications => "Notifications",
            Page::Weather => "Weather",
            Page::City(_) | Page::Network(_) | Page::Device(_) | Page::App(_) | Page::Bundle(_) | Page::Context(_) => "",
            Page::AddCity => "Add City",
            Page::Code(name) => name,
            Page::Wifi => "Wi-Fi",
            Page::Hidden => "Join Other Network",
            Page::Hotspot => "Wi-Fi Hotspot",
            Page::Bluetooth => "Bluetooth",
            Page::Sim => "SIM Cards",
            Page::Vpn => "VPN",
            Page::Location => "Location",
            Page::Usb => "USB",
            Page::Battery => "Battery",
            Page::Storage => "Storage",
            Page::Time => "Date and Time",
            Page::Zone => "Time Zone",
            Page::Keyboards => "Keyboards",
            Page::Lock => "Device Lock",
            Page::Apps => "Apps",
            Page::About => "About Phone",
            Page::Licenses => "Licenses",
            Page::Gestures => "Gestures",
            Page::Pin => "SIM PIN",
            Page::Alerts => "Emergency Alerts",
            Page::Certificates => "Certificates",
            Page::Proxy => "Proxy",
            Page::Mobile(_) => "Access Points and Carriers",
        }
    }
    /// The field at the bottom, on long pages.
    pub fn search(&self) -> Option<&'static str> {
        match self {
            Page::Main => Some("Search Settings"),
            Page::Apps => Some("Search Apps"),
            Page::Zone | Page::AddCity => Some("Search Cities"),
            Page::Bundle(_) => Some("Search Certificates"),
            _ => None,
        }
    }
    pub fn watches(&self) -> &'static [&'static str] {
        match self {
            Page::Main => &[CONNMAN, MCE],
            Page::Wifi | Page::Network(_) | Page::Hotspot | Page::Proxy => &[CONNMAN],
            Page::Bluetooth | Page::Device(_) => &[CONNMAN, BLUEZ],
            Page::Sim | Page::Pin | Page::Mobile(_) | Page::Context(_) => &[OFONO],
            Page::Alerts => &["~org.nemomobile.voicecall"],
            Page::Vpn => &["net.connman.vpn"],
            Page::Display | Page::DimAfter | Page::LockAfter | Page::Battery => &[MCE],
            Page::Sounds | Page::Tones(..) => &["~com.nokia.profiled"],
            Page::Usb => &["com.meego.usb_moded"],
            Page::Storage => &["org.freedesktop.UDisks2"],
            Page::Time | Page::Zone => &[TIMED],
            _ => &[],
        }
    }
    /// These have nobody who tells: looked at every second while something is going on.
    pub fn polls(&self, p: &Phone) -> bool {
        *self == Page::Sharan && system::busy(p)
    }
    /// What begins and ends with looking at a page.
    pub fn enter(&self, p: &Phone) -> Option<Act> {
        match self {
            Page::Wifi if net::technology(p, "wifi").get("Powered").on() => Some(net::scan()),
            Page::Bluetooth => net::discover(p, "StartDiscovery"),
            _ => None,
        }
    }
    pub fn leave(&self, p: &Phone) -> Option<Act> {
        match self {
            Page::Bluetooth => net::discover(p, "StopDiscovery"),
            Page::Tones(..) => Some(Act::Quiet),
            _ => None,
        }
    }
    /// What the fields begin with.
    pub fn fields(&self, p: &Phone) -> Vec<(&'static str, String)> {
        match self {
            Page::Hotspot => net::hotspot_fields(p),
            Page::Bluetooth => net::bluetooth_fields(p),
            Page::Time => system::time_fields(p),
            Page::Proxy => net::proxy_fields(p),
            Page::Context(path) => net::context_fields(p, path),
            _ => vec![],
        }
    }
    /// The rows now. `words` is what was typed into the search.
    pub fn rows(&self, p: &Phone, words: &str) -> Rows {
        let mut all = match self {
            Page::Main if words.trim().is_empty() => main(p),
            Page::Main => found(p, words),
            Page::Sharan => system::sharan(p),
            Page::Looks => looks::looks(p),
            Page::Display => looks::display(p),
            Page::DimAfter => looks::dim_after(p),
            Page::LockAfter => looks::lock_after(p),
            Page::Sounds => sound::sounds(p),
            Page::Tones(key, _) => sound::tones(p, key),
            Page::Notifications => sound::notifications(p),
            Page::Weather => looks::weather(p),
            Page::City(at) => looks::city(p, at),
            Page::AddCity => looks::add_city(p, words),
            Page::Wifi => net::wifi(p),
            Page::Network(path) => net::network(p, path),
            Page::Hidden => net::hidden(),
            Page::Hotspot => net::hotspot(p),
            Page::Bluetooth => net::bluetooth(p),
            Page::Device(path) => net::device(p, path),
            Page::Code(name) => net::code(name),
            Page::Sim => net::sim(p),
            Page::Vpn => net::vpn(p),
            Page::Location => net::location(p),
            Page::Usb => net::usb(p),
            Page::Battery => system::battery(p),
            Page::Storage => system::storage(p),
            Page::Time => system::time(p),
            Page::Zone => system::zones(p, words),
            Page::Keyboards => system::keyboards(p),
            Page::Lock => system::lock(p),
            Page::Apps => apps::apps(p, words),
            Page::App(file) => apps::app(p, file),
            Page::About => system::about(p),
            Page::Licenses => system::licenses(),
            Page::Gestures => looks::gestures(p),
            Page::Pin => security::pin(p),
            Page::Alerts => security::alerts(p),
            Page::Certificates => security::certificates(p),
            Page::Bundle(kind) => security::bundle(p, kind, words),
            Page::Proxy => net::proxy(p),
            Page::Mobile(modem) => net::mobile(p, modem),
            Page::Context(path) => net::context(p, path),
        };
        // where the phone's own Settings are not installed, nothing points there
        if !p.exists("/usr/share/applications/jolla-settings.desktop") {
            all.retain(|i| !matches!(i, Item::Row(Row { kind: Kind::Away(_), .. })));
        }
        // a heading with nothing below it
        let alone = |i: usize| matches!((all.get(i), all.get(i + 1)), (Some(Item::Heading(_)), None | Some(Item::Heading(_))));
        let alone: Vec<usize> = (0..all.len()).filter(|i| alone(*i)).collect();
        alone.iter().rev().for_each(|i| drop(all.remove(*i)));
        all
    }
}

fn head(s: &str) -> Item<Act> {
    Item::Heading(s.into())
}
fn note(s: impl Into<String>) -> Item<Act> {
    Item::Note(s.into())
}
fn open(title: &str, page: Page) -> Row<Act> {
    Row::new(title, Kind::Open(Act::Open(page)))
}
fn away(title: &str, page: &str) -> Row<Act> {
    Row::new(title, Kind::Away(Act::Away(page.into())))
}
fn tell(title: &str, value: impl Into<String>) -> Item<Act> {
    Row::new(title, Kind::Info).value(value).into()
}
/// A few values to choose from, each with what it does.
fn choices<T: PartialEq>(now: T, all: impl IntoIterator<Item = (T, String, Act)>) -> Rows {
    all.into_iter().map(|(v, name, act)| Row::new(name, Kind::Choice(v == now, act)).into()).collect()
}
/// Only what there is an answer for gets a row.
fn known(title: &str, value: &Value) -> Option<Item<Act>> {
    let text = value.int().map_or(value.text().to_owned(), |n| n.to_string());
    (!text.is_empty()).then(|| tell(title, text))
}

fn main(p: &Phone) -> Rows {
    let state = p.get("net.connman / net.connman.Manager.GetProperties");
    let technologies = p.get("net.connman / net.connman.Manager.GetTechnologies");
    let flight = state.get("OfflineMode").on();
    let wifi = net::part(&technologies, "/wifi");
    let wifi = match (wifi.get("Powered").on(), net::joined(p)) {
        (false, _) => "Off".into(),
        (_, Some(name)) => name,
        _ => "Not Connected".into(),
    };
    let on = |v: &Value| if v.on() { "On" } else { "Off" };
    let battery = p.get(&format!("{}.get_battery_level", crate::phone::MCE)).int().map_or(String::new(), |n| format!("{n}%"));
    let set_flight = |on: &str| property("net.connman / net.connman.Manager", "OfflineMode", on);
    let fly = match flight {
        true => set_flight("false"),
        false => {
            ask("Turn On Airplane Mode?", "This turns off calls, mobile data, Wi-Fi, and Bluetooth.", "Turn On", false, set_flight("true"))
        }
    };
    const NFC: &str = "org.sailfishos.nfc.settings / org.sailfishos.nfc.Settings";
    let nfc = p.get(&format!("{NFC}.GetEnabled"));
    let mut all: Rows = vec![];
    if p.exists(system::SHARAN) {
        all.push(open("Sharan", Page::Sharan).icon(icon::HEART, MAGENTA).into());
    }
    all.extend([
        open("Apps", Page::Apps).icon(icon::APPS, PURPLE).into(),
        away("Accounts", "accounts").icon(icon::USER_CIRCLE, ORANGE).into(),
        head("Personalization"),
        open("Theme and Wallpaper", Page::Looks).icon(icon::PALETTE, MAGENTA).into(),
        open("Display", Page::Display).icon(icon::SUN_FILLED, BLUE).into(),
        open("Sound and Vibration", Page::Sounds).icon(icon::VOLUME, PINK).into(),
        open("Notifications", Page::Notifications).icon(icon::BELL, RED).into(),
        open("Weather", Page::Weather).icon(icon::CLOUD_RAIN, TEAL).into(),
        open("Gestures", Page::Gestures).icon(icon::HAND_FINGER, INDIGO).into(),
        away("Ambiences", "system_settings/look_and_feel/ambiences").icon(icon::PHOTO, MAGENTA).into(),
        head("Connections"),
        open("Wi-Fi", Page::Wifi).icon(icon::WIFI, BLUE).value(wifi).into(),
        open("Bluetooth", Page::Bluetooth)
            .icon(icon::BLUETOOTH, BLUE)
            .value(on(net::part(&technologies, "/bluetooth").get("Powered")))
            .into(),
        open("SIM Cards", Page::Sim).icon(icon::DEVICE_SIM, GREEN).into(),
        Row::new("Airplane Mode", Kind::Switch(flight, fly)).icon(icon::PLANE, ORANGE).into(),
        open("Wi-Fi Hotspot", Page::Hotspot)
            .icon(icon::ACCESS_POINT, GREEN)
            .value(on(net::part(&technologies, "/wifi").get("Tethering")))
            .into(),
        open("VPN", Page::Vpn).icon(icon::SHIELD_LOCK, INDIGO).into(),
        open("Location", Page::Location).icon(icon::MAP_PIN, BLUE).into(),
    ]);
    if nfc != Value::None {
        let set = crate::act::call(format!("{NFC}.SetEnabled"), "(b)", format!("({},)", !nfc.on()));
        all.push(Row::new("NFC", Kind::Switch(nfc.on(), set)).icon(icon::NFC, BLUE).into());
    }
    all.extend([
        open("USB", Page::Usb).icon(icon::USB, GREY).into(),
        head("System"),
        open("Battery", Page::Battery).icon(icon::BATTERY_3_FILLED, GREEN).value(battery).into(),
        open("Storage", Page::Storage).icon(icon::DATABASE, ORANGE).into(),
        open("Date and Time", Page::Time).icon(icon::CLOCK, INDIGO).into(),
        open("Keyboards", Page::Keyboards).icon(icon::KEYBOARD, TEAL).into(),
        away("Language and Region", "system_settings/system/language_and_region").icon(icon::LANGUAGE, TEAL).into(),
        away("Backup", "system_settings/system/backup").icon(icon::RESTORE, TEAL).into(),
        away("Users", "system_settings/system/users").icon(icon::USERS, GREY).into(),
        away("Developer Tools", "system_settings/system/developer_mode").icon(icon::TERMINAL_2, GREY).into(),
        head("Security"),
        open("Device Lock", Page::Lock).icon(icon::LOCK, RED).into(),
        open("SIM PIN", Page::Pin).icon(icon::KEY, GREEN).into(),
        open("Emergency Alerts", Page::Alerts).icon(icon::ALERT_TRIANGLE, RED).into(),
        away("Encryption", "system_settings/security/encryption").icon(icon::SERVER_2, INDIGO).into(),
        open("Certificates", Page::Certificates).icon(icon::FILE_CERTIFICATE, TEAL).into(),
        away("Untrusted Software", "system_settings/security/sideloading").icon(icon::DOWNLOAD, PURPLE).into(),
        head("About"),
        open("About Phone", Page::About).icon(icon::DEVICE_MOBILE, GREY).into(),
        away("System Updates", "system_settings/system/sailfishos").icon(icon::REFRESH, TEAL).into(),
        away("Android Apps", "system_settings/info/android").icon(icon::GRID_3X3, GREEN).into(),
        away("Data Usage", "system_settings/info/datacounters").icon(icon::ADJUSTMENTS, BLUE).into(),
        away("Reset Phone", "system_settings/info/reset").icon(icon::TRASH, RED).into(),
    ]);
    all
}

/// Every row of every page: its name, where it is, and where it leads.
type Index = Vec<(String, String, Page)>;
/// Looking at all pages takes a while, so what they have is kept for a minute.
fn index(p: &Phone) -> Arc<Index> {
    static KEPT: Mutex<Option<(i64, Arc<Index>)>> = Mutex::new(None);
    let mut kept = lock(&KEPT);
    if let Some(k) = kept.as_ref().filter(|k| ui::sys::ms(ui::sys::now() - k.0) < 60_000.0) {
        return k.1.clone();
    }
    let mut all: Index = vec![];
    for page in &SEARCHED {
        let mut place = page.title().to_owned();
        for i in page.rows(p, "") {
            match i {
                Item::Heading(s) => place = format!("{}, {s}", page.title()),
                // the first page has it already
                Item::Row(r) if r.title == page.title() => {}
                Item::Row(Row { kind: Kind::Tap(_) | Kind::Danger(_), .. }) => {}
                // a row with a page of its own opens that, every other one the page it is on
                Item::Row(Row { title, kind: Kind::Open(Act::Open(to)), .. }) => all.push((title, place.clone(), to)),
                Item::Row(r) => all.push((r.title, place.clone(), page.clone())),
                _ => {}
            }
        }
    }
    let all = Arc::new(all);
    *kept = Some((ui::sys::now(), all.clone()));
    all
}
/// The rows of all pages that have all these words in their names. The main page's come first.
fn found(p: &Phone, words: &str) -> Rows {
    let mut out: Rows = main(p).into_iter().filter(|i| matches!(i, Item::Row(r) if hit(&r.title, words))).collect();
    let index = index(p);
    let more = index.iter().filter(|r| hit(&r.0, words)).take(60);
    let more: Rows = more.map(|(name, on, to)| open(name, to.clone()).note(on).into()).collect();
    if out.is_empty() && more.is_empty() {
        return vec![note("Nothing found.")];
    }
    if !out.is_empty() && !more.is_empty() {
        out.push(head("More Results"));
    }
    out.extend(more);
    out
}
/// Other words that find a row: how else people call it, and what is on its page.
fn also(name: &str) -> &'static str {
    match name {
        "Apps" => "applications programs uninstall remove permissions",
        "Accounts" => "email google sign in login sync",
        "Theme and Wallpaper" => "look background colors dark mode light appearance",
        "Display" => "screen brightness rotation timeout",
        "Brightness" => "dim light screen",
        "Automatic Brightness" => "adaptive adjust to the light sensor",
        "Dim After" | "Turn Off After" => "screen timeout sleep when nobody touches it",
        "Stay On While Charging" => "screen timeout awake",
        "Double Tap to Wake" => "double tap to turn on screen",
        "Automatic" | "Portrait" | "Landscape" => "rotation rotate orientation turn upright side",
        "Top" | "Bottom" => "icon position at the home screen",
        "Sound and Vibration" => "sounds feedback ringtone volume silent mute haptic",
        "Silent Mode" => "mute quiet",
        "Ringtone and Alerts" | "Media" => "volume loud calls music videos",
        "Vibrate on Ring" | "Vibrate on Silent" | "Touch Vibration" => "vibration haptic feedback when it rings",
        "Touch Sounds" | "Charging and Lock Sounds" => "system sounds feedback click sounds of the phone",
        "Flip to Silence" => "turn over face down mute a call gesture",
        "Ringtone" | "Messages" | "Chats" | "Calendar" | "Alarm" => "tone sound notification",
        "Notifications" => "alerts events led light do not disturb",
        "Do Not Disturb" => "dnd quiet silent",
        "Missed Calls" | "Email" => "notification light led blink mail tone sound",
        "Charging" => "light led battery full locked",
        "Weather" => "city temperature forecast",
        "Add City" => "place location weather",
        "°C" | "°F" => "temperature celsius fahrenheit units",
        "Wi-Fi" => "wlan wireless internet network",
        "Connect Automatically" => "connect by itself",
        "Join Other Network" => "hidden ssid",
        "Scan Again" => "search again refresh",
        "Bluetooth" => "pair headphones wireless",
        "Discoverable" => "visible to others visibility",
        "SIM Cards" => "mobile network cellular carrier data roaming",
        "Mobile Data" => "cellular internet",
        "Data Roaming" => "data while roaming abroad",
        "5G" | "4G" | "3G" | "2G" => "preferred fastest network type lte",
        "Airplane Mode" => "flight mode",
        "Wi-Fi Hotspot" => "tethering share internet connection",
        "Location" => "gps position",
        "GPS" => "satellites",
        "USB" => "cable computer mtp charging",
        "Always Ask" => "ask every time usb default mode",
        "File Transfer" => "mtp photos and files computer",
        "USB Tethering" => "share the internet connection",
        "Battery" => "power charge",
        "Battery Saver" | "Turn On at Low Battery" => "save power saving when it is low",
        "Maximum Capacity" | "Charge Cycles" | "Health" => "battery condition wear",
        "Charge to 100%" | "Charge to 100% Once" => "charging limit always full",
        "Storage" => "memory space disk sd card",
        "Eject" => "unmount make it safe to remove sd card",
        "Format" => "memory erase sd card wipe",
        "Date and Time" => "clock hour",
        "Set Time Automatically" | "Set Time Zone Automatically" => "set by the network follow time date clock zone",
        "24-Hour (13:00)" | "12-Hour (1:00 PM)" => "time format hours am pm clock",
        "Keyboards" => "typing input layout language",
        "Sharan Keyboard" => "typing input original",
        "Comma Key" | "Number Row" => "keyboard keys digits",
        "Full Width" | "Split" | "Floating Halves" => "keyboard landscape sideways turned two halves thumbs",
        "Correct Words on Space" => "autocorrect spelling keyboard typing",
        "Text Prediction and More" => "suggestions hardware physical keyboard autocorrect",
        "Language and Region" => "locale format",
        "Backup" => "restore",
        "Developer Tools" => "ssh terminal developer mode",
        "Device Lock" => "security code password passcode pin fingerprint encryption",
        "Security Code" => "password passcode pin lock",
        "Automatic Lock" => "locks after timeout",
        "Untrusted Software" => "apps from elsewhere unknown sources sideloading install",
        "About Phone" => "version model serial number device",
        "Hardware Adaptation" | "OS Version" => "sailfish system build",
        "Uptime" => "running for",
        "Kernel" => "linux",
        "System Updates" => "upgrade new version sailfish",
        "Android Apps" => "app support",
        "Data Usage" => "data counters traffic",
        "Reset Phone" => "factory erase delete everything",
        "Gestures" => "swipe edge peek",
        "Events from the Left Edge" | "Camera on the Lock Screen" => "swipe gesture edge peek",
        "Hints and Tips" => "tutorial animations help",
        "SIM PIN" | "SIM Lock" => "code lock puk security",
        "Emergency Alerts" => "cell broadcast warnings authorities disaster",
        "Certificates" => "authorities ca trust ssl tls security",
        "Proxy" | "Proxy for All Networks" => "global proxy server http",
        "Access Points and Carriers" => "apn mms operator network provider manual",
        "Search for Carriers" => "operators networks scan",
        "Serial Number" => "identifier imei device",
        "Wi-Fi Address" | "Bluetooth Address" => "mac address hardware",
        _ => "",
    }
}
pub fn hit(name: &str, words: &str) -> bool {
    // "wifi" finds Wi-Fi as well
    let flat = |s: &str| s.to_lowercase().replace('-', "");
    let name = flat(name) + " " + also(name);
    flat(words).split_whitespace().all(|w| name.contains(w))
}

#[cfg(test)]
mod tests;
