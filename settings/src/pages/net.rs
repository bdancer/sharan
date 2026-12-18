//! Wi-Fi, Bluetooth, SIM cards and the other ways in and out.
use super::{away, choices, head, known, note, open, tell, Page, Rows, BLUE, BLUEZ, GREEN};
use crate::act::{ask, call, property, Act, Form, GLOBAL_PROXY};
use crate::phone::{line, Phone, PROPERTIES};
use ui::bus::quote;
use ui::icon::{self, Icon};
use ui::keyboard::Kind as Keys;
use ui::list::{Kind, Row};
use ui::Value;

const MANAGER: &str = "net.connman / net.connman.Manager";
const WIFI: &str = "net.connman /net/connman/technology/wifi net.connman.Technology";

/// The properties of the object in a list whose path ends like this.
pub fn part<'a>(all: &'a Value, end: &str) -> &'a Value {
    all.list().iter().find(|o| o.at(0).text().ends_with(end)).map_or(&Value::None, |o| o.at(1))
}
pub fn technology(p: &Phone, name: &str) -> Value {
    part(&p.get(&format!("{MANAGER}.GetTechnologies")), &format!("/{name}")).clone()
}
pub fn scan() -> Act {
    call(format!("{WIFI}.Scan"), "()", "()")
}

fn networks(p: &Phone) -> Vec<(String, Value)> {
    let all = p.get(&format!("{MANAGER}.GetServices"));
    let all = all.list().iter().filter(|s| s.at(1).get("Type").text() == "wifi");
    all.map(|s| (s.at(0).text().to_owned(), s.at(1).clone())).collect()
}
fn connected(s: &Value) -> bool {
    matches!(s.get("State").text(), "online" | "ready")
}
pub fn joined(p: &Phone) -> Option<String> {
    networks(p).iter().find(|n| connected(&n.1)).map(|n| n.1.get("Name").text().to_owned())
}
fn signal(s: &Value) -> Icon {
    match s.get("Strength").int().unwrap_or(0) {
        60.. => icon::WIFI,
        40.. => icon::WIFI_2,
        _ => icon::WIFI_1,
    }
}
fn state(s: &Value) -> &'static str {
    match s.get("State").text() {
        "online" | "ready" => "Connected",
        "association" | "configuration" => "Connecting…",
        "failure" => "Couldn't Connect",
        _ => "",
    }
}
fn locked(s: &Value) -> bool {
    !matches!(s.get("Security").at(0).text(), "" | "none")
}

pub fn wifi(p: &Phone) -> Rows {
    let on = technology(p, "wifi").get("Powered").on();
    let set = |on: &str| property(WIFI, "Powered", on);
    let off = || ask("Turn Off Wi-Fi?", "Your phone will use mobile data if it's on.", "Turn Off", false, set("false"));
    let mut all: Rows = vec![Row::new("Wi-Fi", Kind::Switch(on, if on { off() } else { set("true") })).icon(icon::WIFI, BLUE).into()];
    let known = networks(p);
    let row = |(path, s): &(String, Value)| {
        let secure = if locked(s) { "" } else { "Open" };
        let value = if state(s).is_empty() { secure } else { state(s) };
        open(s.get("Name").text(), Page::Network(path.clone())).icon(signal(s), None).value(value).into()
    };
    let here = |s: &Value| on && s.get("Available") != &Value::Bool(false) && !s.get("Name").text().is_empty();
    let saved = |s: &Value| s.get("Saved").on() || s.get("Favorite").on();
    let mine: Rows = known.iter().filter(|n| here(&n.1) && (saved(&n.1) || connected(&n.1))).map(row).collect();
    let others: Rows = known.iter().filter(|n| here(&n.1) && !saved(&n.1) && !connected(&n.1)).map(row).collect();
    if on {
        all.push(head("Known Networks"));
        all.extend(mine);
        all.push(head("Other Networks"));
        if others.is_empty() {
            all.push(note("No other networks nearby."));
        }
        all.extend(others);
        all.push(open("Join Other Network", Page::Hidden).icon(icon::PLUS, None).into());
        all.push(Row::new("Scan Again", Kind::Tap(scan())).icon(icon::REFRESH, None).into());
    } else {
        all.push(note("Turn on Wi-Fi to see nearby networks."));
    }
    let far: Rows = known.iter().filter(|n| !here(&n.1) && saved(&n.1) && !n.1.get("Name").text().is_empty()).map(row).collect();
    if !far.is_empty() {
        all.push(head("Saved Networks"));
        all.extend(far);
    }
    all.push(head("More"));
    all.push(open("Proxy", Page::Proxy).into());
    all
}

pub fn proxy_fields(p: &Phone) -> Vec<(&'static str, String)> {
    let way = p.ask(&format!("{GLOBAL_PROXY}.GetProperty"), "(s)", "('Configuration',)");
    vec![("proxy", way.get("Servers").at(0).text().into())]
}
/// The proxy for all networks, which connman of Sailfish OS has besides the one of each network.
pub fn proxy(p: &Phone) -> Rows {
    let on = p.ask(&format!("{GLOBAL_PROXY}.GetProperty"), "(s)", "('Active',)").on();
    let set = call(format!("{GLOBAL_PROXY}.SetProperty"), "(sv)", format!("('Active', <{}>)", !on));
    let mut all: Rows = vec![
        Row::new("Proxy for All Networks", Kind::Switch(on, set)).into(),
        note("Wi-Fi and mobile data go through this server. Leave it blank to find the proxy of the network by itself."),
        head("Server"),
        Row::new("proxy.example.com:8080", Kind::Field("proxy", Keys::Name)).into(),
        Row::new("Save", Kind::Tap(Act::Send(Form::Proxy))).into(),
    ];
    // the name of the phone is the system's, and only an administrator may change it
    all.push(head("More"));
    all.push(away("Phone Name on Networks", "system_settings/connectivity/wlan/advanced").into());
    all
}

pub fn network(p: &Phone, path: &str) -> Rows {
    let all = networks(p);
    let Some((_, s)) = all.iter().find(|n| n.0 == path) else { return vec![note("This network isn't available anymore.")] };
    let at = format!("net.connman {path} net.connman.Service");
    let saved = s.get("Saved").on() || s.get("Favorite").on();
    let security = s.get("Security").at(0).text();
    let mut rows: Rows = vec![];
    if !state(s).is_empty() {
        rows.push(tell("Status", state(s)));
    }
    let connect = call(format!("{at}.Connect"), "()", "()");
    if connected(s) {
        rows.push(Row::new("Disconnect", Kind::Tap(call(format!("{at}.Disconnect"), "()", "()"))).into());
    } else if saved || security == "none" || security.is_empty() {
        rows.push(Row::new("Connect", Kind::Tap(connect)).into());
    } else if security == "ieee8021x" {
        rows.push(Row::new("Username", Kind::Field("user", Keys::Name)).into());
        rows.push(Row::new("Password", Kind::Field("password", Keys::Secret)).into());
        rows.push(Row::new("Sign In", Kind::Tap(Act::Send(Form::Enterprise(path.into())))).into());
        rows.push(note("Signs in with PEAP and MSCHAPv2, which most schools and offices use."));
        rows.push(away("Other Ways to Sign In", "system_settings/connectivity/wlan").into());
    } else {
        rows.push(Row::new("Password", Kind::Field("password", Keys::Secret)).into());
        rows.push(Row::new("Join", Kind::Tap(Act::Send(Form::Join(path.into())))).into());
    }
    if saved {
        let auto = s.get("AutoConnect").on();
        rows.push(Row::new("Connect Automatically", Kind::Switch(auto, property(&at, "AutoConnect", (!auto).to_string()))).into());
        let forget = Act::Last(Box::new(call(format!("{at}.Remove"), "()", "()")));
        let forget = ask("Forget This Network?", "You'll need the password to join it again.", "Forget", true, forget);
        rows.push(Row::new("Forget", Kind::Danger(forget)).into());
    }
    rows.push(head("Details"));
    let band = match s.get("Frequency").int() {
        Some(n @ 1..3000) => format!("2.4 GHz, {n} MHz"),
        Some(n @ 3000..5900) => format!("5 GHz, {n} MHz"),
        Some(n @ 5900..) => format!("6 GHz, {n} MHz"),
        _ => String::new(),
    };
    let secure = match security {
        "" | "none" => "Open",
        "wep" => "WEP (Not Secure)",
        "ieee8021x" => "WPA Enterprise",
        _ => "WPA",
    };
    rows.extend(known_number("Signal Strength", s.get("Strength"), "%"));
    rows.push(tell("Security", secure));
    rows.extend(known("Frequency", &Value::Text(band)));
    if connected(s) {
        rows.extend(known("IP Address", s.get("IPv4").get("Address")));
        rows.extend(known("Router", s.get("IPv4").get("Gateway")));
        let names: Vec<&str> = s.get("Nameservers").list().iter().map(Value::text).collect();
        rows.extend(known("DNS", &Value::Text(names.join(", "))));
    }
    rows
}
fn known_number(title: &str, v: &Value, unit: &str) -> Option<ui::list::Item<Act>> {
    v.int().map(|n| tell(title, format!("{n}{unit}")))
}
pub fn hidden() -> Rows {
    vec![
        Row::new("Network Name", Kind::Field("name", Keys::Name)).into(),
        Row::new("Password", Kind::Field("password", Keys::Secret)).into(),
        Row::new("Join", Kind::Tap(Act::Send(Form::Hidden))).into(),
        note("For a hidden network. If it has no password, leave that blank."),
    ]
}

pub fn hotspot_fields(p: &Phone) -> Vec<(&'static str, String)> {
    let wifi = technology(p, "wifi");
    vec![("hotspot-name", wifi.get("TetheringIdentifier").text().into()), ("password", wifi.get("TetheringPassphrase").text().into())]
}
pub fn hotspot(p: &Phone) -> Rows {
    let on = technology(p, "wifi").get("Tethering").on();
    let set = |on: &str| property(WIFI, "Tethering", on);
    let start =
        ask("Turn On Hotspot?", "Wi-Fi will disconnect, and other devices will use your mobile data.", "Turn On", false, set("true"));
    vec![
        Row::new("Wi-Fi Hotspot", Kind::Switch(on, if on { set("false") } else { start })).icon(icon::ACCESS_POINT, GREEN).into(),
        note("Share your mobile data with other devices over Wi-Fi."),
        head("Network Name"),
        Row::new("Network Name", Kind::Field("hotspot-name", Keys::Name)).into(),
        head("Password"),
        Row::new("Password", Kind::Field("password", Keys::Secret)).into(),
        Row::new("Save", Kind::Tap(Act::Send(Form::Hotspot))).into(),
        note("The password needs at least 8 characters."),
    ]
}

/// The paths and properties of all Bluetooth objects that have this interface.
fn blue(p: &Phone, interface: &str) -> Vec<(String, Value)> {
    let all = p.get(&format!("{BLUEZ} / org.freedesktop.DBus.ObjectManager.GetManagedObjects"));
    let all = all.map().iter().filter(|o| o.1.get(interface) != &Value::None);
    all.map(|o| (o.0.text().to_owned(), o.1.get(interface).clone())).collect()
}
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";
pub fn discover(p: &Phone, method: &str) -> Option<Act> {
    let (path, a) = blue(p, ADAPTER).into_iter().next()?;
    (a.get("Powered").on() && a.get("Discovering").on() != (method == "StartDiscovery"))
        .then(|| call(format!("{BLUEZ} {path} {ADAPTER}.{method}"), "()", "()"))
}
pub fn bluetooth_fields(p: &Phone) -> Vec<(&'static str, String)> {
    blue(p, ADAPTER).into_iter().take(1).map(|a| ("bluetooth-name", a.1.get("Alias").text().into())).collect()
}
fn looks_like(d: &Value) -> Icon {
    match d.get("Icon").text() {
        s if s.starts_with("audio") => icon::HEADPHONES,
        "phone" => icon::DEVICE_MOBILE,
        s if s.starts_with("input") => icon::KEYBOARD,
        _ => icon::BLUETOOTH,
    }
}
fn set_blue(path: &str, interface: &str, name: &str, value: impl std::fmt::Display) -> Act {
    call(format!("{BLUEZ} {path} {PROPERTIES}.Set"), "(ssv)", format!("('{interface}', '{name}', <{value}>)"))
}
/// The name of the device at this path.
pub fn device_name(p: &Phone, path: &str) -> String {
    blue(p, DEVICE).iter().find(|d| d.0 == path).map_or("Device", |d| d.1.get("Alias").text()).into()
}
pub fn network_name(p: &Phone, path: &str) -> String {
    networks(p).iter().find(|n| n.0 == path).map_or("Network", |n| n.1.get("Name").text()).into()
}
/// Where the code of a device is typed.
pub fn code(name: &str) -> Rows {
    vec![
        Row::new("Code", Kind::Field("code", Keys::Digits)).into(),
        Row::new("Pair", Kind::Tap(Act::Answer)).into(),
        note(format!("Enter the code shown on {name}. If it doesn't show one, try 0000 or 1234.")),
    ]
}
pub fn bluetooth(p: &Phone) -> Rows {
    let on = technology(p, "bluetooth").get("Powered").on();
    let power = property("net.connman /net/connman/technology/bluetooth net.connman.Technology", "Powered", (!on).to_string());
    let mut all: Rows = vec![Row::new("Bluetooth", Kind::Switch(on, power)).icon(icon::BLUETOOTH, BLUE).into()];
    if !on {
        all.push(note("Turn on Bluetooth to see your devices."));
        return all;
    }
    if let Some((path, a)) = blue(p, ADAPTER).first() {
        let seen = a.get("Discoverable").on();
        all.push(Row::new("Discoverable", Kind::Switch(seen, set_blue(path, ADAPTER, "Discoverable", !seen))).icon(icon::EYE, BLUE).into());
        all.push(head("Device Name"));
        all.push(Row::new("Name", Kind::Field("bluetooth-name", Keys::Name)).into());
        all.push(Row::new("Save", Kind::Tap(Act::Send(Form::BluetoothName(path.clone())))).into());
    }
    let (mut mine, mut others): (Rows, Rows) = (vec![], vec![]);
    for (path, d) in blue(p, DEVICE) {
        let name = d.get("Alias").text();
        if d.get("Paired").on() {
            let state = if d.get("Connected").on() { "Connected" } else { "" };
            mine.push(open(name, Page::Device(path)).icon(looks_like(&d), None).value(state).into());
        } else if !d.get("Name").text().is_empty() {
            let pair = call(format!("{BLUEZ} {path} {DEVICE}.Pair"), "()", "()");
            let pair = Act::All(vec![pair, set_blue(&path, DEVICE, "Trusted", true)]);
            others.push(Row::new(name, Kind::Tap(pair)).icon(looks_like(&d), None).value("Pair").into());
        }
    }
    all.push(head("Paired Devices"));
    all.extend(mine);
    all.push(head("Available Devices"));
    if others.is_empty() {
        others.push(note("Searching… Make sure the other device is discoverable."));
    }
    all.extend(others);
    all
}
pub fn device(p: &Phone, path: &str) -> Rows {
    let known = blue(p, DEVICE);
    let Some((_, d)) = known.iter().find(|d| d.0 == path) else { return vec![note("This device isn't available anymore.")] };
    let on = d.get("Connected").on();
    let (word, method) = if on { ("Disconnect", "Disconnect") } else { ("Connect", "Connect") };
    let trusted = d.get("Trusted").on();
    let battery = blue(p, "org.bluez.Battery1").into_iter().find(|b| b.0 == path);
    let mut all: Rows = vec![tell("Status", if on { "Connected" } else { "Not Connected" })];
    all.extend(battery.and_then(|b| known_number("Battery", b.1.get("Percentage"), "%")));
    all.push(Row::new(word, Kind::Tap(call(format!("{BLUEZ} {path} {DEVICE}.{method}"), "()", "()"))).into());
    all.push(Row::new("Connect Automatically", Kind::Switch(trusted, set_blue(path, DEVICE, "Trusted", !trusted))).into());
    let adapter = path.rsplit_once('/').map_or("", |s| s.0);
    let forget = call(format!("{BLUEZ} {adapter} {ADAPTER}.RemoveDevice"), "(o)", format!("({},)", quote(path)));
    let forget = ask("Forget This Device?", "You'll need to pair it again to use it.", "Forget", true, Act::Last(Box::new(forget)));
    all.push(Row::new("Forget", Kind::Danger(forget)).into());
    all
}

/// The modems with a SIM card in them, and what their cards say.
pub fn cards(p: &Phone) -> Vec<(String, Value)> {
    let modems = p.get("org.ofono / org.ofono.Manager.GetModems");
    let all = modems.list().iter().map(|m| m.at(0).text().to_owned());
    let all = all.map(|m| (p.get(&format!("org.ofono {m} org.ofono.SimManager.GetProperties")), m));
    all.filter(|c| c.0.get("Present").on()).map(|(card, m)| (m, card)).collect()
}
const RADIO: [(&str, &str); 4] = [("nr", "5G"), ("lte", "4G"), ("umts", "3G"), ("gsm", "2G")];
pub fn sim(p: &Phone) -> Rows {
    let of = |modem: &str, part: &str| p.get(&format!("org.ofono {modem} org.ofono.{part}.GetProperties"));
    let cards = cards(p);
    if cards.is_empty() {
        return vec![note("No SIM card.")];
    }
    let mut all: Rows = vec![];
    let mut names = vec![];
    for (n, (modem, card)) in cards.iter().enumerate() {
        let (net, data, radio) = (of(modem, "NetworkRegistration"), of(modem, "ConnectionManager"), of(modem, "RadioSettings"));
        let company =
            [net.get("Name"), card.get("ServiceProviderName")].map(Value::text).into_iter().find(|s| !s.is_empty()).unwrap_or("No Service");
        names.push((card.get("SubscriberIdentity").text().to_owned(), format!("SIM {}, {company}", n + 1)));
        all.push(head(&format!("SIM {}", n + 1)));
        all.push(tell("Carrier", company));
        let state = match net.get("Status").text() {
            "registered" => "Connected",
            "roaming" => "Roaming",
            "searching" => "Searching…",
            "denied" => "Not Allowed",
            _ => "No Service",
        };
        all.push(tell("Status", state));
        all.extend(known_number("Signal Strength", net.get("Strength"), "%"));
        let at = format!("org.ofono {modem} org.ofono.ConnectionManager");
        if data != Value::None {
            // what cuts the phone off, and what can cost money abroad, asks first
            let (on, roams) = (data.get("Powered").on(), data.get("RoamingAllowed").on());
            let set = |key: &str, on: bool| property(&at, key, on.to_string());
            let off = || {
                ask(
                    "Turn Off Mobile Data?",
                    "Without Wi-Fi your phone will have no internet connection.",
                    "Turn Off",
                    false,
                    set("Powered", false),
                )
            };
            let abroad = || {
                ask(
                    "Turn On Data Roaming?",
                    "Mobile data in other countries can cost extra.",
                    "Turn On",
                    false,
                    set("RoamingAllowed", true),
                )
            };
            let mobile = if on && joined(p).is_none() { off() } else { set("Powered", !on) };
            all.push(Row::new("Mobile Data", Kind::Switch(on, mobile)).into());
            all.push(Row::new("Data Roaming", Kind::Switch(roams, if roams { set("RoamingAllowed", false) } else { abroad() })).into());
        }
        let able: Vec<&str> = radio.get("AvailableTechnologies").list().iter().map(Value::text).collect();
        all.push(head("Preferred Network Type"));
        let set = |t: &str| property(&format!("org.ofono {modem} org.ofono.RadioSettings"), "TechnologyPreference", quote(t));
        let kinds = RADIO.iter().filter(|r| able.contains(&r.0));
        all.extend(choices(radio.get("TechnologyPreference").text(), kinds.map(|(t, name)| (*t, (*name).to_owned(), set(t)))));
        all.push(open("Access Points and Carriers", Page::Mobile(modem.clone())).into());
    }
    if names.len() > 1 {
        const CARDS: &str = "org.ofono / org.nemomobile.ofono.ModemManager";
        // its version, the modems there are, those in use, the card for data, the one for calls
        let now = p.call(&format!("{CARDS}.GetAll"), "()", "()").unwrap_or_default();
        for (title, at, method) in
            [("SIM for Mobile Data", 3, "SetDefaultDataSim"), ("SIM for Calls and Messages", 4, "SetDefaultVoiceSim")]
        {
            let set = |card: &str| call(format!("{CARDS}.{method}"), "(s)", format!("({},)", quote(card)));
            all.push(head(title));
            all.extend(choices(now.at(at).text().to_owned(), names.iter().map(|(card, name)| (card.clone(), name.clone(), set(card)))));
        }
        // a modem that is off leaves its card alone; one stays on, or the phone could not even call for help
        let on: Vec<&str> = now.at(2).list().iter().map(Value::text).collect();
        all.push(head("SIM Cards in Use"));
        for ((modem, _), (_, name)) in cards.iter().zip(&names) {
            let is = on.contains(&modem.as_str());
            if is && on.len() == 1 {
                all.push(Row::new(name, Kind::Info).value("On").note("At least one SIM card stays on.").into());
                continue;
            }
            let new: Vec<String> = on.iter().filter(|m| **m != modem).map(|m| quote(m)).chain((!is).then(|| quote(modem))).collect();
            let set = call(format!("{CARDS}.SetEnabledModems"), "(ao)", format!("([{}],)", new.join(", ")));
            let text = "Calls, messages, and mobile data on this SIM card stop until you turn it on again.";
            let act =
                if is { ask(format!("Turn Off {}?", name.split(',').next().unwrap_or(name)), text, "Turn Off", false, set) } else { set };
            all.push(Row::new(name, Kind::Switch(is, act)).into());
        }
    }
    all
}

/// What an access point is for, by its type in ofono.
fn context_kind(kind: &str) -> &str {
    match kind {
        "internet" => "Internet",
        "mms" => "MMS",
        "ims" => "Calls over LTE",
        "supl" => "Location",
        "wap" => "WAP",
        other => other,
    }
}
fn contexts(p: &Phone, modem: &str) -> Vec<(String, Value)> {
    let all = p.get(&format!("org.ofono {modem} org.ofono.ConnectionManager.GetContexts"));
    all.list().iter().map(|c| (c.at(0).text().to_owned(), c.at(1).clone())).collect()
}
/// The access point at this path, which begins with the modem's.
fn access_point(p: &Phone, path: &str) -> Option<Value> {
    let modem = path.rsplit_once('/').map_or(path, |s| s.0);
    contexts(p, modem).into_iter().find(|c| c.0 == path).map(|c| c.1)
}
pub fn context_name(p: &Phone, path: &str) -> String {
    let c = access_point(p, path).unwrap_or_default();
    let name = c.get("Name").text();
    if name.is_empty() { context_kind(c.get("Type").text()) } else { name }.into()
}
pub fn context_fields(p: &Phone, path: &str) -> Vec<(&'static str, String)> {
    let c = access_point(p, path).unwrap_or_default();
    let keys = [("apn", "AccessPointName"), ("apn-user", "Username"), ("apn-password", "Password")];
    let mms = [("mms-proxy", "MessageProxy"), ("mms-center", "MessageCenter")];
    let keys = keys.iter().chain(if c.get("Type").text() == "mms" { &mms[..] } else { &[] });
    keys.map(|(name, key)| (*name, c.get(key).text().to_owned())).collect()
}
/// The access points of a SIM card, and the carrier it uses.
pub fn mobile(p: &Phone, modem: &str) -> Rows {
    let mut all: Rows = vec![head("Access Points")];
    let points = contexts(p, modem);
    for (path, c) in &points {
        let kind = context_kind(c.get("Type").text());
        let name = if c.get("Name").text().is_empty() { kind } else { c.get("Name").text() };
        all.push(open(name, Page::Context(path.clone())).value(kind).note(c.get("AccessPointName").text()).into());
    }
    if points.is_empty() {
        all.push(note("No access points."));
    }
    let at = format!("org.ofono {modem} org.ofono.NetworkRegistration");
    let auto = p.get(&format!("{at}.GetProperties")).get("Mode").text() == "auto";
    let operators = p.get(&format!("{at}.GetOperators"));
    let operators: Vec<&ui::Value> = operators.list().iter().filter(|o| o.at(1).get("Status").text() != "forbidden").collect();
    let now = match operators.iter().find(|o| o.at(1).get("Status").text() == "current") {
        Some(o) if !auto => o.at(0).text().to_owned(),
        _ => "auto".to_owned(),
    };
    let text = "If it has no signal, your phone has no service until you choose Automatic again.";
    let one = |o: &&ui::Value| {
        let (path, name) = (o.at(0).text(), o.at(1).get("Name").text());
        let register = call(format!("org.ofono {path} org.ofono.NetworkOperator.Register"), "()", "()");
        (path.to_owned(), name.to_owned(), ask(format!("Use Only {name}?"), text, "Use", false, register))
    };
    all.push(head("Carrier"));
    let automatic = ("auto".to_owned(), "Automatic".to_owned(), call(format!("{at}.Register"), "()", "()"));
    let mut carriers = choices(now, std::iter::once(automatic).chain(operators.iter().map(one)));
    // which one the phone uses now, also when it chooses by itself
    let using = operators.iter().find(|o| o.at(1).get("Status").text() == "current").map(|o| o.at(1).get("Name").text());
    for i in &mut carriers {
        if let ui::list::Item::Row(r) = i {
            if Some(r.title.as_str()) == using && matches!(r.kind, Kind::Choice(false, _)) {
                r.value = "In Use".into();
            }
        }
    }
    all.extend(carriers);
    all.push(Row::new("Search for Carriers", Kind::Tap(call(format!("{at}.Scan"), "()", "()"))).note("This can take a minute.").into());
    all
}
/// One access point: its name and sign-in, which a change while it is in use interrupts.
pub fn context(p: &Phone, path: &str) -> Rows {
    let Some(c) = access_point(p, path) else { return vec![note("This access point isn't available anymore.")] };
    let (active, mms) = (c.get("Active").on(), c.get("Type").text() == "mms");
    let at = format!("org.ofono {path} org.ofono.ConnectionContext");
    let off = property(&at, "Active", "false");
    let change = |act: Act| {
        if active {
            ask("Change This Access Point?", "Mobile data stops for a moment.", "Change", false, Act::All(vec![off.clone(), act]))
        } else {
            act
        }
    };
    let set = |key: &str, value: &str| change(property(&at, key, quote(value)));
    // a field with text in it shows no name, so each has its heading
    let mut fields =
        vec![("Access Point Name", "apn", Keys::Name), ("Username", "apn-user", Keys::Name), ("Password", "apn-password", Keys::Secret)];
    if mms {
        fields.extend([("MMS Proxy", "mms-proxy", Keys::Name), ("MMS Server", "mms-center", Keys::Name)]);
    }
    let mut all: Rows = vec![];
    for (title, name, keys) in fields {
        all.push(head(title));
        all.push(Row::new(title, Kind::Field(name, keys)).into());
    }
    all.push(Row::new("Save", Kind::Tap(Act::Send(Form::Context(path.into(), active, mms)))).into());
    all.push(note("Your carrier gives these. Most need no username or password."));
    all.push(head("Authentication"));
    let ways = [("none", "None"), ("pap", "PAP"), ("chap", "CHAP"), ("any", "PAP or CHAP")];
    all.extend(choices(c.get("AuthenticationMethod").text(), ways.map(|(v, name)| (v, name.to_owned(), set("AuthenticationMethod", v)))));
    all.push(head("Protocol"));
    let kinds = [("ip", "IPv4"), ("ipv6", "IPv6"), ("dual", "IPv4 and IPv6")];
    all.extend(choices(c.get("Protocol").text(), kinds.map(|(v, name)| (v, name.to_owned(), set("Protocol", v)))));
    let reset =
        Act::All([active.then(|| off.clone()), Some(call(format!("{at}.ProvisionContext"), "()", "()"))].into_iter().flatten().collect());
    let reset = ask("Reset This Access Point?", "The settings from your carrier come back.", "Reset", false, reset);
    all.push(head("More"));
    all.push(Row::new("Reset to Carrier Settings", Kind::Danger(reset)).into());
    all
}

pub fn vpn(p: &Phone) -> Rows {
    let all = p.get("net.connman.vpn / net.connman.vpn.Manager.GetConnections");
    let mut rows: Rows = vec![];
    for c in all.list() {
        let (path, c) = (c.at(0).text(), c.at(1));
        let on = matches!(c.get("State").text(), "ready" | "configuration" | "association");
        let method = if on { "Disconnect" } else { "Connect" };
        let act = call(format!("net.connman.vpn {path} net.connman.vpn.Connection.{method}"), "()", "()");
        let kind = c.get("Type").text();
        rows.push(Row::new(c.get("Name").text(), Kind::Switch(on, act)).note(format!("{kind}, {}", c.get("Host").text())).into());
    }
    if rows.is_empty() {
        rows.push(note("No VPN connections."));
    }
    rows.push(head("More"));
    rows.push(away("Add or Edit VPN", "system_settings/connectivity/vpn").into());
    rows
}

pub fn location(p: &Phone) -> Rows {
    const FILE: &str = "/var/lib/location/location.conf";
    let text = p.file(FILE);
    if text.is_empty() {
        return vec![
            note("Location settings aren't available here."),
            away("Location", "system_settings/connectivity/gps_and_location").into(),
        ];
    }
    let switch = |title: &str, key: &'static str| {
        let on = line(&text, key) == "true";
        Row::new(title, Kind::Switch(on, Act::Line(FILE, key, (!on).to_string())))
    };
    let mut all: Rows = vec![switch("Location", "enabled").icon(icon::MAP_PIN, BLUE).into()];
    if line(&text, "enabled") == "true" {
        all.push(head("Location Sources"));
        all.push(switch("GPS", "gps\\enabled").into());
        if line(&text, "mls\\agreement_accepted") != "false" {
            all.push(switch("Wi-Fi and Cell Towers", "mls\\enabled").note("Uses a list stored on your phone.").into());
        }
    }
    all.push(head("More"));
    all.push(away("Location Services", "system_settings/connectivity/gps_and_location").into());
    all
}

const USB: &str = "com.meego.usb_moded /com/meego/usb_moded com.meego.usb_moded";
pub fn usb(p: &Phone) -> Rows {
    let able = p.get(&format!("{USB}.get_available_modes_for_user"));
    let name = |mode: &str| {
        Some(match mode {
            "ask" => "Always Ask",
            "charging_only" | "charging_only_fallback" | "dedicated_charger" => "Charging Only",
            "mtp_mode" => "File Transfer",
            "developer_mode" => "Developer Mode",
            "connection_sharing" => "USB Tethering",
            "adb_mode" => "Android Debugging",
            "pc_suite" => "PC Suite",
            "mass_storage" => "Mass Storage",
            "host_mode" => "Connected Device",
            _ => return None,
        })
    };
    let able: Vec<&str> = able.text().split(',').map(str::trim).filter(|m| name(m).is_some()).collect();
    let set = |method: &str, mode: &str| call(format!("{USB}.{method}"), "(s)", format!("({},)", quote(mode)));
    let row = |method: &str, mode: &&str| ((*mode).to_owned(), name(mode).unwrap_or_default().to_owned(), set(method, mode));
    let (now, usual) = (p.get(&format!("{USB}.mode_request")), p.get(&format!("{USB}.get_config")));
    let mut all = vec![head("Default Mode")];
    all.extend(choices(usual.text().to_owned(), ["ask"].iter().chain(&able).map(|m| row("set_config", m))));
    if matches!(now.text(), "" | "undefined" | "busy" | "dedicated_charger") {
        all.push(note("No computer connected."));
    } else {
        all.push(head("Current Mode"));
        let now = if now.text().starts_with("charging_only") { "charging_only" } else { now.text() };
        all.extend(choices(now.to_owned(), able.iter().map(|m| row("set_mode", m))));
    }
    all
}
