//! Volumes, tones, vibration and notifications.
use super::{choices, head, note, open, Page, Rows, BLUE, GREEN, INDIGO, ORANGE, PINK, TEAL};
use crate::act::{call, mce, sound, Act};
use crate::phone::{Phone, PROFILE};
use ui::icon;
use ui::list::{Kind, Row};

const TONES: &str = "/usr/share/sounds/jolla-ringtones/stereo";
/// Title and name in the profile.
const KINDS: [(&str, &str); 6] =
    [("Ringtone", "ringing"), ("Messages", "sms"), ("Chats", "im"), ("Email", "email"), ("Calendar", "calendar"), ("Alarm", "clock")];
fn name(file: &str) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    let words = file.rsplit_once('.').map_or(file, |f| f.0).replace(['-', '_'], " ");
    let word = |w: &str| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>();
    words.split_whitespace().map(word).collect::<Vec<_>>().join(" ")
}

pub fn sounds(p: &Phone) -> Rows {
    let silent = p.get(&format!("{PROFILE}.get_profile")).text() == "silent";
    let profile = call(format!("{PROFILE}.set_profile"), "(s)", if silent { "('general',)" } else { "('silent',)" });
    let ring = p.sound("ringing.alert.volume").parse::<f32>().unwrap_or(0.0) / 100.0;
    let mut all: Rows = vec![
        Row::new("Silent Mode", Kind::Switch(silent, profile)).icon(icon::VOLUME_OFF, PINK).into(),
        head("Volume"),
        Row::new("Ringtone and Alerts", Kind::Slide(ring, 11, Act::Range(0.0, 100.0, Box::new(sound("ringing.alert.volume", "{}")))))
            .icon(icon::PHONE, GREEN)
            .into(),
    ];
    match p.volume() {
        Ok((now, steps @ 2..)) => {
            let last = (steps - 1) as f32;
            let slide = Kind::Slide(now as f32 / last, steps as u32, Act::Range(0.0, last, Box::new(Act::Volume(String::new()))));
            all.push(Row::new("Media", slide).icon(icon::VOLUME, PINK).into());
        }
        Ok(_) => {}
        Err(e) => crate::failed(&format!("the volume: {e}")),
    }
    all.push(head("Vibration"));
    // the same in both, as there is one switch
    let vibrate =
        |profile: &str, key: &str| p.ask(&format!("{PROFILE}.get_value"), "(ss)", &format!("('{profile}', '{key}')")).text().to_owned();
    const CALLS: &str = "vibrating.alert.enabled";
    for (title, profile) in [("Vibrate on Ring", "general"), ("Vibrate on Silent", "silent")] {
        let on = vibrate(profile, CALLS) == "On";
        let set = format!("('{profile}', '{CALLS}', '{}')", if on { "Off" } else { "On" });
        all.push(Row::new(title, Kind::Switch(on, call(format!("{PROFILE}.set_value"), "(sss)", set))).into());
    }
    let level = |title: &str, key: &str, steps: u32| {
        let at = p.sound(key).parse::<f32>().unwrap_or(0.0) / (steps - 1) as f32;
        Row::new(title, Kind::Slide(at, steps, Act::Range(0.0, (steps - 1) as f32, Box::new(sound(key, "{}")))))
    };
    all.push(level("Touch Vibration", "touchscreen.vibration.level", 3).into());
    all.push(head("System Sounds"));
    all.push(level("Touch Sounds", "touchscreen.sound.level", 3).into());
    let system = p.sound("system.sound.level") != "0";
    all.push(
        Row::new("Charging and Lock Sounds", Kind::Switch(system, sound("system.sound.level", if system { "0" } else { "1" }))).into(),
    );
    all.push(head("Calls"));
    let flip = p.mce("display/flipover_gesture_enabled").on();
    all.push(
        Row::new("Flip to Silence", Kind::Switch(flip, mce("display/flipover_gesture_enabled", &(!flip).to_string())))
            .note("Placing it face down silences a call.")
            .into(),
    );
    all.push(head("Ringtones and Alerts"));
    for (title, kind) in KINDS {
        let tone =
            if p.sound(&format!("{kind}.alert.enabled")) == "Off" { "None".into() } else { name(&p.sound(&format!("{kind}.alert.tone"))) };
        all.push(open(title, Page::Tones(kind, title)).value(tone).into());
    }
    all
}
pub fn tones(p: &Phone, kind: &str) -> Rows {
    let (tone, on) = (format!("{kind}.alert.tone"), format!("{kind}.alert.enabled"));
    let now = if p.sound(&on) == "Off" { String::new() } else { p.sound(&tone) };
    let mut files: Vec<String> =
        p.files(TONES).iter().filter(|f| f.ends_with(".ogg") || f.ends_with(".wav")).map(|f| format!("{TONES}/{f}")).collect();
    if !now.is_empty() && !files.contains(&now) {
        files.insert(0, now.clone());
    }
    let tone = files.iter().map(|f| (f.clone(), name(f), Act::All(vec![sound(&on, "On"), sound(&tone, f), Act::Play(f.clone())])));
    let none = (kind != "clock").then(|| (String::new(), "None".to_owned(), Act::All(vec![sound(&on, "Off"), Act::Quiet])));
    let mut all = vec![note("Tap a tone to hear it. Tap again to stop.")];
    all.extend(choices(now, none.into_iter().chain(tone)));
    all
}

pub fn notifications(p: &Phone) -> Rows {
    const QUIET: &str = "/lipstick/do_not_disturb";
    let quiet = p.setting(QUIET).on();
    let mut all: Rows = vec![
        Row::new("Do Not Disturb", Kind::Switch(quiet, Act::Set(QUIET, (!quiet).to_string()))).icon(icon::MOON, INDIGO).into(),
        note("Notifications arrive silently and don't light up the display."),
        head("Notification Light"),
    ];
    let kinds = [
        ("Missed Calls", "Call", icon::PHONE, GREEN),
        ("Messages", "SMS", icon::MESSAGE, BLUE),
        ("Chats", "IM", icon::MESSAGES, TEAL),
        ("Email", "Email", icon::MAIL, ORANGE),
    ];
    for (title, what, sign, color) in kinds {
        let key = format!("leds/PatternCommunication{what}");
        let on = p.mce(&key).on();
        all.push(Row::new(title, Kind::Switch(on, mce(&key, &(!on).to_string()))).icon(sign, color).into());
    }
    // the light that stays on while it charges, also on a locked phone, and the one when it is full
    let charging = ["leds/PatternBatteryCharging", "leds/PatternBatteryChargingFlat", "leds/PatternBatteryFull"];
    let on = p.mce(charging[0]).on();
    let set = Act::All(charging.iter().map(|key| mce(key, &(!on).to_string())).collect());
    all.push(Row::new("Charging", Kind::Switch(on, set)).icon(icon::BATTERY_3_FILLED, GREEN).into());
    all.push(note("The light stays on while the phone charges, also when it is locked."));
    all.push(head("Sounds"));
    all.push(open("Sound and Vibration", Page::Sounds).icon(icon::VOLUME, PINK).into());
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn names() {
        assert_eq!(super::name("/a/jolla-ring_tone.ogg"), "Jolla Ring Tone");
        assert_eq!(super::name(""), "");
    }
}
