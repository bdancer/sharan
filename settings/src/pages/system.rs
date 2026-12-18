//! Sharan itself, the battery, the storage, the clock, keyboards, the lock and what the phone is.
use super::{away, choices, head, known, note, open, tell, Page, Rows, BLUE, GREEN, INDIGO, MAGENTA, ORANGE, PINK, TIMED};
use crate::act::{ask, call, mce, wall_clock, Act, Form};
use crate::phone::{line, Phone, KEYBOARD, MCE, OWN_KEYBOARD};
use crate::words::{ago, bytes, date, seconds};
use ui::bus::quote;
use ui::icon;
use ui::keyboard::Kind as Keys;
use ui::list::{Item, Kind, Row};
use ui::{rgb, Value};

/// What Sharan's own service says about itself and our packages.
pub const SHARAN: &str = "/run/sharan.json";
fn sharan_now(p: &Phone) -> Value {
    Value::parse(&p.file(SHARAN)).unwrap_or_default()
}
/// Something is being looked for or installed.
pub fn busy(p: &Phone) -> bool {
    !sharan_now(p).get("busy").text().is_empty()
}
fn short(version: &str) -> &str {
    version.split('-').next().unwrap_or(version)
}
pub fn sharan(p: &Phone) -> Rows {
    let now = sharan_now(p);
    let text = |k: &str| now.get(k).text();
    let (busy, off) = (text("busy"), !text("why").is_empty());
    let start = |what: &str| {
        let args = format!("('sharan@{what}.service', 'replace')");
        call("org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager.StartUnit", "(ss)", args)
    };
    let close = |title: &str, yes: &'static str, what: &str| {
        ask(title, "All open apps will close, and the home screen will restart.", yes, false, start(what))
    };
    let restart = now.get("restart").on();
    let state = match (restart, off, now.get("on").on()) {
        (true, ..) => "Restart Needed",
        (_, true, _) => "Off",
        (_, _, true) => "On",
        _ => "",
    };
    let mut all: Rows = vec![tell("Version", short(text("version")))];
    all.extend(known("Look in Original Apps", &Value::Text(state.into())));
    if off && text("why") != "It is turned off." {
        all.push(note(text("why")));
    }
    if restart {
        all.push(Row::new("Restart Home Screen", Kind::Tap(close("Restart Home Screen?", "Restart", "restart"))).into());
    }
    all.push(head("Apps and Updates"));
    for a in now.get("programs").list() {
        let (id, is, new) = (a.get("name").text(), a.get("installed").text(), a.get("new").text());
        let name = match id {
            "sharan" => "Sharan",
            "sharan-words" => "Keyboard Words",
            "sharan-browser" => "Browser",
            "sharan-camera" => "Camera",
            "sharan-gallery" => "Gallery",
            "raze" => "Raze",
            other => other,
        };
        let size = bytes(a.get("size").int().unwrap_or(0) as u64);
        let row = if new.is_empty() {
            Row::new(name, Kind::Info).value("Up to Date").note(format!("Version {}", short(is)))
        } else if !busy.is_empty() {
            Row::new(name, Kind::Info).value(if busy == id { "Installing…" } else { "Waiting" })
        } else {
            let word = if is.is_empty() { "Install" } else { "Update" };
            let what = format!("get-{id}");
            let text = format!("Version {}, {size}", short(new));
            Row::new(name, Kind::Tap(ask(format!("{word} {name}?"), &text, word, false, start(&what)))).value(word).note(text)
        };
        all.push(row.into());
    }
    all.push(match busy {
        "" => Row::new("Check for Updates", Kind::Tap(start("check"))).into(),
        _ => tell("Check for Updates", "Checking…"),
    });
    let checked = now.get("checked").int().map_or(String::new(), |t| format!("Last checked {}. ", ago(t, p.now().0).to_lowercase()));
    let wrong = if text("error").is_empty() { String::new() } else { format!("{}\n", text("error")) };
    all.push(note(format!("{wrong}{checked}Your phone checks once a day on Wi-Fi. It never installs updates on its own.")));
    all.push(head("On and Off"));
    // Sharan's home screen is on where its start line for the original's unit is (home/src/switch.cpp), as "sharan on" left it
    // "sharan on|off" tells it in /sharan/home; before it ever ran, the file (which the sandbox may hide)
    let home = match p.setting("/sharan/home") {
        Value::Bool(on) => on,
        _ => !p.file(&format!("{}/.config/systemd/user/lipstick.service.d/50-sharan.conf", p.home())).is_empty(),
    };
    let switch = if home {
        ask(
            "Turn Off Sharan's Home Screen?",
            "The original home screen comes back. All open apps will close.",
            "Turn Off",
            false,
            Act::Command("off".into()),
        )
    } else {
        let text = "All open apps will close. Then tap Keep within 3 minutes, or the original home screen comes back.";
        ask("Turn On Sharan's Home Screen?", text, "Turn On", false, Act::Command("on".into()))
    };
    all.push(Row::new("Sharan's Home Screen", Kind::Switch(home, switch)).icon(icon::HEART, MAGENTA).into());
    let turn = if off { close("Turn On Sharan's Look?", "Turn On", "on") } else { close("Turn Off Sharan's Look?", "Turn Off", "off") };
    all.push(Row::new("Look in Original Apps", Kind::Switch(!off, turn)).icon(icon::PALETTE, INDIGO).into());
    all.push(note("The look gives the phone's own apps, like Phone, Messages and the original Settings, Sharan's colors and shapes. Each works without the other. Your settings are kept."));
    all
}

pub fn battery(p: &Phone) -> Rows {
    const DIR: &str = "/sys/class/power_supply/battery";
    let file = |name: &str| p.file(&format!("{DIR}/{name}"));
    let number = |name: &str| file(name).parse::<f64>().unwrap_or(0.0);
    let level = p.get(&format!("{MCE}.get_battery_level")).int().unwrap_or(0);
    let state = match (p.get(&format!("{MCE}.get_charger_state")).text(), p.get(&format!("{MCE}.get_battery_state")).text()) {
        (_, "full") => "Fully Charged",
        ("on", "not_charging") => "Not Charging",
        ("on", _) => "Charging",
        _ => "On Battery",
    };
    let color = if level > 20 { GREEN } else { ORANGE }.unwrap_or_default();
    let mut all: Rows =
        vec![Row::new(state, Kind::Bar(vec![(level as f32 / 100.0, color)])).value(format!("{level}%")).into(), head("Battery Saver")];
    let (auto, always) = (p.mce("energymanagement/enable_power_saving").on(), p.mce("energymanagement/force_power_saving").on());
    let set = |key: &str, on: bool| mce(&format!("energymanagement/{key}"), &on.to_string());
    all.push(Row::new("Battery Saver", Kind::Switch(always, set("force_power_saving", !always))).icon(icon::BOLT_OFF, GREEN).into());
    all.push(
        Row::new("Turn On at Low Battery", Kind::Switch(auto, set("enable_power_saving", !auto))).icon(icon::BATTERY_2, ORANGE).into(),
    );
    all.push(note("Battery Saver dims the display and limits background activity."));
    if auto {
        let now = p.mce("energymanagement/psm_threshold").int().unwrap_or(0);
        let possible = p.mce("energymanagement/possible_psm_thresholds");
        let possible = possible.list().iter().filter_map(Value::int);
        all.push(head("Low Battery Level"));
        all.extend(choices(now, possible.map(|n| (n, format!("{n}%"), mce("energymanagement/psm_threshold", &n.to_string())))));
    }
    let mode = p.mce("charging/charging_mode");
    if let (Some(mode), Some(stop), Some(again)) = (mode.int(), p.mce("charging/limit_disable").int(), p.mce("charging/limit_enable").int())
    {
        all.push(head("Charging"));
        let ways = [(1, "Charge to 100%".to_owned()), (2, format!("Stop at {stop}%")), (3, "Charge to 100% Once".to_owned())];
        all.extend(choices(mode, ways.map(|(n, s)| (n, s, mce("charging/charging_mode", &n.to_string())))));
        all.push(note(format!("A limit helps your battery last for more years. Charging starts again below {again}%.")));
    }
    all.push(head("Details"));
    let (full, new) = (number("charge_full"), number("charge_full_design"));
    if full > 0.0 && new > 0.0 {
        all.push(tell("Maximum Capacity", format!("{:.0}%", 100.0 * (full / new).min(1.0))));
    }
    all.extend(known("Health", &Value::Text(file("health"))));
    if number("temp") != 0.0 {
        all.push(tell("Temperature", format!("{:.1} °C", number("temp") / 10.0)));
    }
    if number("cycle_count") > 0.0 {
        all.push(tell("Charge Cycles", format!("{:.0}", number("cycle_count"))));
    }
    all
}

pub fn storage(p: &Phone) -> Rows {
    let home = p.home();
    let part = |folders: &[&str]| folders.iter().map(|f| p.size(&format!("{home}/{f}"))).sum::<u64>();
    let parts = [
        ("Photos", part(&["Pictures"]), BLUE, icon::PHOTO),
        ("Videos", part(&["Videos"]), PINK, icon::VIDEO),
        ("Music", part(&["Music"]), INDIGO, icon::MUSIC),
        ("Documents and Downloads", part(&["Documents", "Downloads"]), ORANGE, icon::FILE_TEXT),
    ];
    let bar = |size: u64, free: u64, parts: Vec<(u64, ui::Color)>| {
        let rest = (size - free.min(size)).saturating_sub(parts.iter().map(|p| p.0).sum());
        let parts = parts.into_iter().chain([(rest, rgb(0x8A93A3))]);
        Kind::Bar(parts.map(|(n, c)| (n as f32 / size.max(1) as f32, c)).collect())
    };
    let of = |size: u64, free: u64| format!("{} of {} Free", bytes(free), bytes(size));
    let (size, free) = p.space("/home");
    let colors = parts.iter().map(|p| (p.1, p.2.unwrap_or_default())).collect();
    let mut all: Rows = vec![Row::new("Files and Apps", bar(size, free, colors)).value(of(size, free)).into()];
    let shown = |(name, n, color, sign): &(&str, u64, Option<ui::Color>, icon::Icon)| {
        Row::new(*name, Kind::Info).icon(*sign, *color).value(bytes(*n)).into()
    };
    all.extend(parts.iter().filter(|p| p.1 > 0).map(shown));
    let (size, free) = p.space("/");
    all.push(note("Gray shows apps and their data."));
    all.push(Row::new("System", bar(size, free, vec![])).value(of(size, free)).into());
    all.push(head("SD Card and USB Storage"));
    let disks = p.get("org.freedesktop.UDisks2 /org/freedesktop/UDisks2 org.freedesktop.DBus.ObjectManager.GetManagedObjects");
    const FILES: &str = "org.freedesktop.UDisks2.Filesystem";
    const BLOCK: &str = "org.freedesktop.UDisks2.Block";
    // a card without a file system only counts where its drive says that it can be taken out
    let removable = |block: &Value| {
        let drive = disks.map().iter().find(|d| d.0.text() == block.get("Drive").text()).map(|d| d.1.get("org.freedesktop.UDisks2.Drive"));
        drive.is_some_and(|d| d.get("Removable").on() || d.get("MediaRemovable").on())
    };
    let mut none = true;
    for (path, o) in disks.map() {
        let (block, files) = (o.get(BLOCK), o.get(FILES));
        if block == &Value::None || block.get("HintSystem").on() || block.get("HintIgnore").on() {
            continue;
        }
        let empty = files == &Value::None;
        let unknown = block.get("IdUsage").text().is_empty() && o.get("org.freedesktop.UDisks2.PartitionTable") == &Value::None;
        if empty && !(unknown && removable(block)) {
            continue;
        }
        none = false;
        let size = block.get("Size").int().unwrap_or(0) as u64;
        // without a label, the device name tells a memory card (mmcblk) from a USB stick (sda)
        let card = if path.text().contains("mmcblk") { "SD Card" } else { "USB Storage" };
        let name = if block.get("IdLabel").text().is_empty() { card } else { block.get("IdLabel").text() };
        let at = |method: &str| call(format!("org.freedesktop.UDisks2 {} {FILES}.{method}", path.text()), "(a{sv})", "({},)");
        let folder = files.get("MountPoints").at(0).text();
        if empty {
            all.push(Row::new(name, Kind::Info).value(bytes(size)).note("Not formatted").into());
        } else if folder.is_empty() {
            all.push(Row::new(name, Kind::Info).value(bytes(size)).into());
            all.push(Row::new("Mount", Kind::Tap(at("Mount"))).into());
        } else {
            let (size, free) = p.space(folder);
            all.push(Row::new(name, bar(size, free, vec![])).value(of(size, free)).into());
            all.push(Row::new("Eject", Kind::Tap(at("Unmount"))).into());
        }
        // FAT, which computers, cameras and other phones read; what is mounted is let go first
        let label = name.chars().filter(char::is_ascii_alphanumeric).take(11).collect::<String>().to_uppercase();
        let label = if label.is_empty() { "SDCARD".into() } else { label };
        let args = format!("('vfat', {{'label': <{}>, 'update-partition-type': <true>}})", quote(&label));
        let format = call(format!("org.freedesktop.UDisks2 {} {BLOCK}.Format", path.text()), "(sa{sv})", args);
        let format = Act::All(if folder.is_empty() { vec![format] } else { vec![at("Unmount"), format] });
        let text = format!("Everything on {name} will be deleted. Then computers, cameras, and other phones can read it.");
        all.push(Row::new("Format", Kind::Danger(ask(format!("Format {name}?"), text, "Format", true, format))).into());
    }
    if none {
        all.push(note("No SD card or USB storage."));
    }
    all
}

fn clock(p: &Phone) -> Value {
    p.get(&format!("{TIMED} /com/nokia/time com.nokia.time.get_wall_clock_info"))
}
fn east(clock: &Value) -> i64 {
    clock.at(11).int().unwrap_or(0)
}
fn city(zone: &str) -> String {
    zone.rsplit('/').next().unwrap_or(zone).replace('_', " ")
}
pub fn time_fields(p: &Phone) -> Vec<(&'static str, String)> {
    let (y, m, d, h, min) = date(p.now().0 + east(&clock(p)));
    vec![("date", format!("{y}-{m:02}-{d:02}")), ("time", format!("{h:02}:{min:02}"))]
}
pub fn time(p: &Phone) -> Rows {
    let now = clock(p);
    let (auto, auto_zone) = (now.at(0).on(), now.at(1).on());
    let long = p.setting("/sailfish/i18n/lc_timeformat24h").text() != "12";
    // apps read the setting, the clock's service wants to know it as well
    let hours = |long: bool| {
        let (text, number) = if long { ("24", 512) } else { ("12", 1024) };
        Act::All(vec![Act::Set("/sailfish/i18n/lc_timeformat24h", quote(text)), wall_clock(number, 0, "")])
    };
    let mut all: Rows = vec![Row::new("Set Time Automatically", Kind::Switch(auto, wall_clock(if auto { 2 } else { 1 }, 0, "")))
        .icon(icon::CLOCK, INDIGO)
        .into()];
    if !auto {
        all.extend([
            head("Date and Time"),
            Row::new("2026-12-31", Kind::Field("date", Keys::Digits)).into(),
            Row::new("18:05", Kind::Field("time", Keys::Digits)).into(),
            Row::new("Save", Kind::Tap(Act::Send(Form::Clock))).into(),
            note("Year, month, and day, then the time in 24-hour format. A period works between the numbers too: 18.05."),
        ]);
    }
    let h = east(&now) as f64 / 3600.0;
    let zone = if now.at(10).text().is_empty() { now.at(14).text() } else { now.at(10).text() };
    all.push(head("Time Zone"));
    all.push(Row::new("Set Time Zone Automatically", Kind::Switch(auto_zone, wall_clock(if auto_zone { 256 } else { 64 }, 0, ""))).into());
    all.push(open("Time Zone", Page::Zone).value(format!("{}, UTC{h:+}", city(zone))).into());
    all.push(head("Time Format"));
    all.extend(choices(long, [(true, "24-Hour (13:00)"), (false, "12-Hour (1:00 PM)")].map(|(v, s)| (v, s.to_owned(), hours(v)))));
    all
}
pub fn zones(p: &Phone, words: &str) -> Rows {
    let now = clock(p);
    let text = p.file("/usr/share/zoneinfo/zone.tab");
    let text = if text.is_empty() { p.file("/usr/share/zoneinfo/zone1970.tab") } else { text };
    let mut all: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').nth(2)).collect();
    all.sort_by_key(|z| city(z));
    let all = all.into_iter().filter(|z| super::hit(&z.replace(['/', '_'], " "), words));
    let place = |z: &str| z.split_once('/').map_or("", |z| z.0).to_owned();
    all.map(|z| Row::new(city(z), Kind::Choice(now.at(10).text() == z, wall_clock(256, 0, z))).note(place(z)).into()).collect()
}

/// The layouts of Sharan's keyboard, a line each: its code, a tab, and what it calls itself. There with the keyboard only.
pub const LAYOUTS: &str = "/usr/share/sharan-home/keyboard/layouts.txt";
/// What one can choose about typing. Whatever was never set is as it says here.
fn typing(p: &Phone) -> Rows {
    let switch = |title: &str, key: &'static str, first: bool| {
        let on = if let Value::Bool(v) = p.setting(key) { v } else { first };
        Row::new(title, Kind::Switch(on, Act::Set(key, (!on).to_string())))
    };
    const HOLD: &str = "/apps/phone-keyboard/hold";
    let mut all: Rows = vec![
        head("Typing"),
        switch("Comma Key", "/apps/phone-keyboard/comma", true).note("Beside the space bar").into(),
        switch("Number Row", "/apps/phone-keyboard/numbers", false).note("Above the letters").into(),
        switch("Correct Words on Space", "/apps/phone-keyboard/correct", false).note("Backspace brings back what you typed").into(),
        head("Hold a Key for Accents"),
    ];
    let now = p.setting(HOLD).int().unwrap_or(350);
    let delays = [(250, "Short"), (350, "Normal"), (500, "Long")];
    all.extend(choices(now, delays.map(|(ms, name)| (ms, name.to_owned(), Act::Set(HOLD, ms.to_string())))));
    // the phone's own three press buzzes; before there were levels it was a switch, "vibrate", whose on is Light
    const VIBRATION: &str = "/apps/phone-keyboard/vibration";
    all.push(head("Key Vibration"));
    let now = p.setting(VIBRATION);
    let before = if let Value::Bool(false) = p.setting("/apps/phone-keyboard/vibrate") { "off" } else { "light" };
    let now = if now.text().is_empty() { before } else { now.text() };
    let levels = [("off", "Off"), ("light", "Light"), ("medium", "Medium"), ("strong", "Strong")];
    all.extend(choices(now, levels.map(|(level, name)| (level, name.to_owned(), Act::Set(VIBRATION, quote(level))))));
    const LANDSCAPE: &str = "/apps/phone-keyboard/landscape";
    all.push(head("In Landscape"));
    let now = p.setting(LANDSCAPE);
    let now = if now.text().is_empty() { "full" } else { now.text() };
    let ways = [("full", "Full Width"), ("split", "Split"), ("float", "Floating Halves")];
    all.extend(choices(now, ways.map(|(way, name)| (way, name.to_owned(), Act::Set(LANDSCAPE, quote(way))))));
    all
}
/// Sharan's keyboard: whether it is the one that is used, its layouts and what else it lets one choose. With the original keyboard
/// there is the switch, and the way to the original's own page.
pub fn keyboards(p: &Phone) -> Rows {
    const KEY: &str = "/sailfish/text_input/enabled_layouts";
    let (list, mut all): (String, Rows) = (p.file(LAYOUTS), vec![]);
    let own = !list.is_empty() && p.file(&format!("{}/{KEYBOARD}", p.home())).contains(OWN_KEYBOARD);
    if !list.is_empty() {
        // the keyboard program reads its settings when it starts
        let again = "~org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager.TryRestartUnit";
        let act = Act::All(vec![
            Act::Command(format!("keyboard {}", if own { "off" } else { "on" })),
            call(again, "(ss)", "('maliit-server.service', 'replace')"),
        ]);
        let what = if own { "Off: the original keyboard" } else { "Instead of the original keyboard" };
        all.push(Row::new("Sharan Keyboard", Kind::Switch(own, act)).note(what).into());
    }
    if own {
        let now = p.setting(KEY);
        let now: Vec<&str> = now.list().iter().map(Value::text).collect();
        let mut known: Vec<(String, String)> =
            list.lines().filter_map(|l| l.split_once('\t')).map(|(code, name)| (name.trim().to_owned(), format!("{code}.qml"))).collect();
        known.sort();
        let row = |(name, id): &(String, String)| {
            let on = now.contains(&id.as_str());
            let mut new: Vec<String> = now.iter().filter(|l| *l != id).map(|l| quote(l)).collect();
            if !on {
                new.push(quote(id));
            }
            // without any keyboard nobody could write
            let act = if new.is_empty() { Act::All(vec![]) } else { Act::Set(KEY, format!("[{}]", new.join(", "))) };
            Row::new(name, Kind::Switch(on, act)).into()
        };
        let (on, off): (Vec<_>, Vec<_>) = known.iter().partition(|k| now.contains(&k.1.as_str()));
        all.push(head("Enabled"));
        all.extend(on.into_iter().map(row));
        all.push(note("Tap the globe key to switch, or hold it for the list. At least one stays on."));
        all.extend(typing(p));
        all.push(head("Available"));
        all.extend(off.into_iter().map(row));
    }
    all.push(head("More"));
    all.push(away("Text Prediction and More", "system_settings/system/text_input").into());
    all
}

pub fn lock(p: &Phone) -> Rows {
    let text = p.file("/usr/share/lipstick/devicelock/devicelock_settings.conf");
    let get = |key: &str| line(&text, &format!("nemo\\devicelock\\{key}")).trim_matches('"').to_owned();
    let set = get("code_current_length").parse::<i64>().unwrap_or(0) > 0;
    let after = match get("automatic_locking").parse::<i64>() {
        Ok(-1) => "Never".into(),
        Ok(0) => "Immediately".into(),
        Ok(254..) => "Manual Only".into(), // only when somebody locks it
        Ok(n) => format!("After {}", seconds(60 * n)),
        Err(_) => String::new(),
    };
    let fingers = p.get("org.sailfishos.fingerprint1 /org/sailfishos/fingerprint1 org.sailfishos.fingerprint1.GetAll");
    let yes = |b: bool| if b { "On" } else { "Off" };
    let mut all: Rows = vec![Row::new("Security Code", Kind::Info).value(if set { "Set" } else { "Not Set" }).into()];
    all.extend(known("Automatic Lock", &Value::Text(after)));
    if fingers != Value::None {
        all.push(tell("Fingerprints", fingers.list().len().to_string()));
    }
    for (title, key) in [("Notifications on Lock Screen", "show_notification"), ("Quick Panel When Locked", "peeking_allowed")] {
        if !get(key).is_empty() {
            all.push(tell(title, yes(matches!(get(key).as_str(), "1" | "true"))));
        }
    }
    if !get("encrypt_home").is_empty() {
        all.push(tell("Encryption", yes(get("encrypt_home") == "true")));
    }
    all.push(note("Your phone asks for your security code before you can change these."));
    all.push(away("Security Code and Fingerprints", "system_settings/security/device_lock").into());
    all
}

pub fn about(p: &Phone) -> Rows {
    let value = |file: &str, key: &str| line(&p.file(file), key).trim_matches('"').to_owned();
    let number = |file: &str, key: &str| {
        let text = p.file(file);
        text.lines().find_map(|l| l.strip_prefix(key)?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0)
    };
    let memory = number("/proc/meminfo", "MemTotal:") * 1024;
    let kernel = p.file("/proc/version");
    let mut all: Rows = vec![];
    let mut add = |title: &str, text: String| all.extend(known(title, &Value::Text(text)));
    add("Model", value("/etc/hw-release", "NAME"));
    add("OS Version", value("/etc/sailfish-release", "PRETTY_NAME"));
    add("Hardware Adaptation", value("/etc/hw-release", "VERSION_ID"));
    add("Kernel", kernel.split_whitespace().nth(2).unwrap_or_default().into());
    add("Memory", if memory > 0 { format!("{} GB", memory.div_ceil(1 << 30)) } else { String::new() });
    add("Storage", bytes(p.space("/home").0 + p.space("/").0));
    add("Uptime", seconds(p.now().1 / 60 * 60));
    all.push(head("Numbers and Addresses"));
    all.extend(identifiers(p));
    all.push(head("Settings App"));
    // the package's version, which package.py gives; a build by hand has this crate's own
    all.push(tell("Version", option_env!("SHARAN_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))));
    all.push(open("Licenses", Page::Licenses).into());
    all
}
/// The numbers that tell this phone from others. Rows only for what can be read.
fn identifiers(p: &Phone) -> Rows {
    let imei = p.get("org.ofono / org.nemomobile.ofono.ModemManager.GetIMEI");
    let imei: Vec<&str> = imei.list().iter().map(Value::text).filter(|s| !s.is_empty()).collect();
    let mut all: Rows = vec![];
    for (n, number) in imei.iter().enumerate() {
        all.push(tell(&if imei.len() > 1 { format!("IMEI {}", n + 1) } else { "IMEI".into() }, *number));
    }
    let mut add = |title: &str, text: &str| all.extend(known(title, &Value::Text(text.trim_matches(['\0', ' ', '\n']).into())));
    // in the sandbox /sys/firmware is hidden: Sharan's service writes it into its status file
    let mut serial = p.file("/sys/firmware/devicetree/base/firmware/android/serialno");
    if serial.is_empty() {
        serial = sharan_now(p).get("serial").text().into();
    }
    add("Serial Number", &serial);
    add("Wi-Fi Address", &p.file("/sys/class/net/wlan0/address").to_uppercase());
    let blue = p.get("org.bluez / org.freedesktop.DBus.ObjectManager.GetManagedObjects");
    add(
        "Bluetooth Address",
        blue.map().iter().map(|o| o.1.get("org.bluez.Adapter1").get("Address").text()).find(|a| !a.is_empty()).unwrap_or(""),
    );
    let modem = p.get("org.ofono / org.ofono.Manager.GetModems");
    let modem = modem.list().first().map_or(String::new(), |m| m.at(0).text().to_owned());
    if !modem.is_empty() {
        add("Modem Firmware", p.get(&format!("org.ofono {modem} org.ofono.Modem.GetProperties")).get("Revision").text());
    }
    all
}
pub fn licenses() -> Rows {
    const INTER: &str = include_str!("../../../shared/ui/assets/LICENSE-Inter.txt");
    const TABLER: &str = include_str!("../../../shared/ui/assets/LICENSE-Tabler.txt");
    let text = |s: &str| -> Item<Act> {
        note(s.replace("\r\n", "\n").replace("---", "").split("\n\n").map(|p| p.replace('\n', " ")).collect::<Vec<_>>().join("\n\n"))
    };
    vec![
        head("Settings"),
        text(include_str!("../../../LICENSE")),
        head("Inter Font"),
        text(INTER),
        head("Tabler Icons"),
        text(TABLER),
        note("The licenses of the Rust libraries are in /usr/share/licenses/sharan-settings."),
    ]
}
