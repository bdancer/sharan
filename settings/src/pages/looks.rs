//! The looks of the home screen, the display and the weather.
use super::{choices, head, note, open, Page, Rows, BLUE, GREY, TEAL};
use crate::act::{ask, mce, Act};
use crate::phone::Phone;
use crate::words::seconds;
use crate::{pictures, web};
use ui::bus::quote;
use ui::list::{Item, Kind, Row, Thumb, Tile};
use ui::{icon, rgb, Color, Value};

const THEME: &str = "/apps/phone-home/theme";
const COLORS: &str = "/apps/phone-home/colors";
pub const ICONS: &str = "/apps/phone-home/icon-set";
const WEATHER: &str = "/apps/phone-home/weather";

/// The home screen's own list, each as the JSON that it would write for the apps.
pub fn themes() -> Vec<Value> {
    let rows = include_str!("../../../phone/home/themes.js").lines().filter(|l| l.trim_start().starts_with("{ id:"));
    let json = |r: &str| {
        r.trim().trim_end_matches(',').replace("{ ", "{ \"").replace(", ", ", \"").replace(": ", "\": ").replace(", \"\"", ", \"")
    };
    rows.filter_map(|r| Value::parse(&json(r))).collect()
}
fn color(s: &str) -> Color {
    let hex = s.trim_start_matches('#');
    rgb(u32::from_str_radix(&hex[hex.len().saturating_sub(6)..], 16).unwrap_or(0))
}

fn dconf(key: &'static str, value: &str) -> Act {
    Act::Set(key, quote(value))
}
/// `first` as long as nothing was chosen.
pub fn chosen(p: &Phone, key: &str, first: &str) -> String {
    let now = p.setting(key);
    if now.text().is_empty() { first } else { now.text() }.into()
}
fn few(p: &Phone, key: &'static str, first: &str, all: &[(&str, &str)]) -> Rows {
    let now = chosen(p, key, first);
    choices(now.as_str(), all.iter().map(|(v, name)| (*v, (*name).to_owned(), dconf(key, v))))
}

pub fn looks(p: &Phone) -> Rows {
    let now = chosen(p, THEME, "tokyo-night");
    let tile = |t: &Value| {
        let (id, c) = (t.get("id").text(), |name: &str| color(t.get(name).text()));
        Tile {
            name: t.get("name").text().into(),
            back: if id == "glass" { GREY.unwrap_or_default() } else { c("menu") },
            on: c("on"),
            dots: [c("accent"), c("on"), c("bad")],
            chosen: id == now,
            // the colors as well: the apps follow them, also without the home screen
            act: Act::All(vec![dconf(THEME, id), dconf(COLORS, &t.json())]),
        }
    };
    let mut all = vec![head("Theme"), Item::Tiles(themes().iter().map(tile).collect()), head("Wallpaper")];
    let papers = [("dunes", "Dunes"), ("mist", "Mist"), ("horizon", "Horizon"), ("silk", "Silk"), ("own", "My Picture")];
    const PAPER: &str = "/apps/phone-home/wallpaper";
    let paper = chosen(p, PAPER, "dunes");
    let thumb = |(n, (id, name)): (usize, &(&str, &str))| Thumb {
        name: (*name).into(),
        picture: if *id == "own" { None } else { pictures::wallpaper(n, &now) },
        icon: icon::PHOTO,
        chosen: *id == paper,
        act: dconf(PAPER, id),
    };
    // five and four of them are as wide as a card
    all.push(Item::Thumbs((63.75, 86.0), papers.iter().enumerate().map(thumb).collect()));
    all.push(note("My Picture is the one set in Ambiences or Gallery."));
    all.push(head("Icon Style"));
    let sets = [("classic", "Classic"), ("night", "Night"), ("color", "Color"), ("water", "Water")];
    let style = chosen(p, ICONS, "classic");
    let thumb = |(n, (id, name)): (usize, &(&str, &str))| Thumb {
        name: (*name).into(),
        picture: pictures::icons(n),
        icon: icon::APPS,
        chosen: *id == style,
        act: dconf(ICONS, id),
    };
    all.push(Item::Thumbs((81.75, 48.0), sets.iter().enumerate().map(thumb).collect()));
    all.push(head("Icon Position"));
    all.extend(few(p, "/apps/phone-home/icons", "bottom", &[("bottom", "Bottom"), ("top", "Top")]));
    all.push(head("Icon Shadows"));
    all.extend(few(p, "/apps/phone-home/shadows", "slight", &[("off", "Off"), ("slight", "Slight"), ("strong", "Strong")]));
    all
}

pub fn display(p: &Phone) -> Rows {
    let number = |key: &str| p.mce(key).int().unwrap_or(0);
    let most = number("display/max_display_brightness_levels").max(2) as f32;
    let bright = (number("display/display_brightness") as f32 - 1.0) / (most - 1.0);
    let switch = |title: &str, key: &str| {
        let on = p.mce(key).on();
        Row::new(title, Kind::Switch(on, mce(key, &(!on).to_string())))
    };
    let slide = Act::Range(1.0, most, Box::new(mce("display/display_brightness", "{}")));
    let inhibit = number(INHIBIT);
    let stay = inhibit == 1;
    let after = |key: &str, never: bool| if never { "Never".to_owned() } else { seconds(number(key)) };
    let double = number("doubletap/mode") != 0;
    let mut all = vec![
        Row::new("Brightness", Kind::Slide(bright.clamp(0.0, 1.0), 0, slide)).icon(icon::SUN_FILLED, BLUE).into(),
        switch("Automatic Brightness", "display/als_autobrightness").into(),
        head("Screen Timeout"),
        open("Dim After", Page::DimAfter).value(after("display/display_dim_timeout", inhibit == 3)).into(),
        open("Turn Off After", Page::LockAfter).value(after("display/display_blank_timeout", inhibit >= 3)).into(),
        Row::new("Stay On While Charging", Kind::Switch(stay, mce(INHIBIT, if stay { "0" } else { "1" }))).into(),
        Row::new("Double Tap to Wake", Kind::Switch(double, mce("doubletap/mode", if double { "0" } else { "1" }))).into(),
        head("Rotation"),
    ];
    let ways = [("dynamic", "Automatic"), ("portrait", "Portrait"), ("landscape", "Landscape")];
    all.extend(few(p, "/lipstick/orientationLock", "dynamic", &ways));
    all
}
// mce's way to keep the screen awake: 1 and 2 only while charging, 3 stays bright, 4 dims but stays on
const INHIBIT: &str = "display/inhibit_blank_mode";
/// The times, and Never: what `never` keeps the screen at. A time ends Never, and keeps "Stay On While Charging".
fn times(p: &Phone, key: &str, possible: &str, never: i64) -> Rows {
    let inhibit = p.mce(INHIBIT).int().unwrap_or(0);
    let now = if (3..=never).contains(&inhibit) { -1 } else { p.mce(key).int().unwrap_or(0) };
    let mut all: Vec<i64> = p.mce(possible).list().iter().filter_map(Value::int).chain([now]).filter(|n| *n > 0).collect();
    all.sort_unstable();
    all.dedup();
    let keep = if inhibit < 3 { inhibit } else { 0 }.to_string();
    let times = all.into_iter().map(|n| (n, seconds(n), Act::All(vec![mce(key, &n.to_string()), mce(INHIBIT, &keep)])));
    choices(now, times.chain([(-1, "Never".to_owned(), mce(INHIBIT, &never.to_string()))]))
}
pub fn dim_after(p: &Phone) -> Rows {
    times(p, "display/display_dim_timeout", "display/possible_display_dim_timeouts", 3)
}
pub fn lock_after(p: &Phone) -> Rows {
    let mut all = times(p, "display/display_blank_timeout", "display/possible_display_blank_timeouts", 4);
    all.push(note("Counts from when the display dims."));
    all
}

/// The home screen's choice, with what it means where nothing was chosen.
/// Swipes, sensors and hints. What was never set is as the phone has it from the start.
pub fn gestures(p: &Phone) -> Rows {
    let switch = |title: &str, key: &'static str, first: bool| {
        let on = if let Value::Bool(v) = p.setting(key) { v } else { first };
        Row::new(title, Kind::Switch(on, Act::Set(key, (!on).to_string())))
    };
    let flip = p.mce("display/flipover_gesture_enabled").on();
    vec![
        head("Original Home Screen"),
        switch("Events from the Left Edge", "/desktop/lipstick-jolla-home/left_peek_to_events", false)
            .note("Swipe in from the left edge to look at your notifications.")
            .into(),
        switch("Camera on the Lock Screen", "/desktop/lipstick-jolla-home/lock_screen_camera", true)
            .note("Open the camera without unlocking.")
            .into(),
        note("Sharan's home screen doesn't use these two."),
        head("Calls"),
        Row::new("Flip to Silence", Kind::Switch(flip, mce("display/flipover_gesture_enabled", &(!flip).to_string())))
            .note("Placing it face down silences a call.")
            .into(),
        head("Hints"),
        switch("Hints and Tips", "/desktop/sailfish/silica/hints_enabled", true)
            .note("Short animations in the original apps show how to use them the first time.")
            .into(),
    ]
}

fn weather_now(p: &Phone) -> Value {
    Value::parse(p.setting(WEATHER).text()).unwrap_or_default()
}
fn changed(now: &Value, changes: &[(&str, Value)]) -> Act {
    let mut v = now.clone();
    changes.iter().for_each(|(k, new)| v.set(k, new.clone()));
    dconf(WEATHER, &v.json())
}
pub fn weather(p: &Phone) -> Rows {
    let now = weather_now(p);
    let places = now.get("list").list();
    let text = |s: &str| Value::Text(s.into());
    let mut all = vec![head("Location")];
    let own = now.get("own").on();
    let here = changed(&now, &[("own", Value::Bool(true))]);
    all.push(Row::new("My Location", Kind::Choice(own, here)).icon(icon::MAP_PIN, BLUE).into());
    for c in places {
        let at = c.get("at").text();
        let act = changed(&now, &[("main", text(at)), ("own", Value::Bool(false))]);
        all.push(
            Row::new(c.get("name").text(), Kind::Choice(!own && now.get("main").text() == at, act))
                .icon(icon::MAP_PIN, None)
                .note(c.get("region").text())
                .into(),
        );
    }
    all.push(open("Add City", Page::AddCity).icon(icon::PLUS, None).into());
    all.push(head("Show Weather On"));
    let shown = |title: &str, key: &str| {
        let on = now.get(key) != &Value::Bool(false);
        Row::new(title, Kind::Switch(on, changed(&now, &[(key, Value::Bool(!on))])))
            .icon(if key == "home" { icon::APPS } else { icon::LOCK }, TEAL)
    };
    all.push(shown("Home Screen", "home").into());
    all.push(shown("Lock Screen", "lock").into());
    all.push(head("Temperature"));
    all.extend(choices(
        now.get("f").on(),
        [(false, "°C"), (true, "°F")].map(|(f, s)| (f, s.to_owned(), changed(&now, &[("f", Value::Bool(f))]))),
    ));
    all.push(head("Wind Speed"));
    let wind = if now.get("wind").text().is_empty() { "km/h" } else { now.get("wind").text() };
    all.extend(choices(wind, ["km/h", "m/s", "mph"].map(|w| (w, w.to_owned(), changed(&now, &[("wind", text(w))])))));
    if places.len() > 1 {
        all.push(head("Manage Cities"));
        all.extend(places.iter().map(|c| open(c.get("name").text(), Page::City(c.get("at").text().into())).into()));
    }
    all.push(note("Weather from Open-Meteo. It only gets coordinates and the names you search for."));
    all
}
/// What was found under a name, each as the home screen writes a place down.
fn cities(text: &str) -> Option<Vec<Value>> {
    let place = |r: &Value| {
        let number = |k: &str| if let Value::Real(n) = r.get(k) { Some(*n) } else { r.get(k).int().map(|n| n as f64) };
        let (name, lat, lon) = (r.get("name").text(), number("latitude")?, number("longitude")?);
        let region = [r.get("admin1").text(), r.get("country").text()];
        let mut region: Vec<&str> = region.into_iter().filter(|s| !s.is_empty() && *s != name).collect();
        region.dedup();
        let mut v = Value::None;
        v.set("name", Value::Text(name.into()));
        v.set("region", Value::Text(region.join(", ")));
        v.set("at", Value::Text(format!("{lat:.2},{lon:.2}"))); // about a kilometer
        (!name.is_empty()).then_some(v)
    };
    Some(Value::parse(text)?.get("results").list().iter().filter_map(place).collect())
}
/// Searches with the home screen's service.
pub fn add_city(p: &Phone, words: &str) -> Rows {
    const NAMES: &str = "https://geocoding-api.open-meteo.com/v1/search?name=";
    const MOST: usize = 10;
    let now = weather_now(p);
    let list = now.get("list").list();
    if list.len() >= MOST {
        return vec![note(format!("You can have up to {MOST} cities. Remove one to add another."))];
    }
    let words = words.trim();
    if words.chars().count() < 2 {
        return vec![note("Type the name of a city.")];
    }
    let text = p.web(&format!("{NAMES}{}&count=8&language=en&format=json", web::escaped(words)));
    let found = match text.as_deref().map(cities) {
        Ok(Some(found)) if found.is_empty() => return vec![note("Nothing found.")],
        Ok(Some(found)) => found,
        other => {
            crate::log(&format!("no cities: {}", other.err().map_or("not understood", |e| e)));
            return vec![note("Couldn't search. Check your internet connection.")];
        }
    };
    let row = |c: &Value| {
        let row = |kind| Row::new(c.get("name").text(), kind).icon(icon::MAP_PIN, None).note(c.get("region").text()).into();
        if list.iter().any(|l| l.get("at") == c.get("at")) {
            return row(Kind::Choice(true, Act::All(vec![])));
        }
        let mut changes = vec![("list", Value::List(list.iter().chain([c]).cloned().collect()))];
        if list.is_empty() {
            changes.push(("main", c.get("at").clone()));
        }
        row(Kind::Choice(false, Act::Last(Box::new(changed(&now, &changes)))))
    };
    found.iter().map(row).collect()
}
pub fn city_name(p: &Phone, at: &str) -> String {
    let now = weather_now(p);
    now.get("list").list().iter().find(|c| c.get("at").text() == at).map_or("City", |c| c.get("name").text()).into()
}
pub fn city(p: &Phone, at: &str) -> Rows {
    let now = weather_now(p);
    let (gone, left): (Vec<&Value>, Vec<&Value>) = now.get("list").list().iter().partition(|c| c.get("at").text() == at);
    let (Some(c), Some(first)) = (gone.first(), left.first()) else { return vec![note("This city isn't in your list anymore.")] };
    let mut changes = vec![("list", Value::List(left.iter().map(|c| (*c).clone()).collect()))];
    if now.get("main").text() == at {
        changes.push(("main", first.get("at").clone()));
    }
    let act = ask("Remove This City?", "You can add it again later.", "Remove", true, Act::Last(Box::new(changed(&now, &changes))));
    super::known("Region", c.get("region")).into_iter().chain([Row::new("Remove", Kind::Danger(act)).into()]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_of_the_home_screen() {
        let all = themes();
        assert_eq!(all.len(), 12);
        for t in &all {
            assert!(t.get("accent").text().starts_with('#') && t.get("ink").list().len() == 8 && !t.get("name").text().is_empty(), "{t:?}");
        }
        assert_eq!(color("#d9232323"), rgb(0x232323));
    }
    #[test]
    fn adding_a_city() {
        let p = Phone::demo();
        let found = |words: &str| -> Vec<(bool, Act)> {
            let one = |i| if let Item::Row(Row { kind: Kind::Choice(on, a), .. }) = i { Some((on, a)) } else { None };
            add_city(&p, words).into_iter().filter_map(one).collect()
        };
        found("por ")[0].1.run(&p).unwrap();
        let after = weather_now(&p);
        let new = after.get("list").at(3);
        assert_eq!((new.get("name").text(), new.get("region").text()), ("Porto", "Porto District, Portugal"));
        assert_eq!((new.get("at").text(), after.get("main").text()), ("41.15,-8.61", "60.39,5.32"));
        assert!(found("por")[0].0, "it is there now");
        // the first one is the one that is shown
        p.set(WEATHER, "'{}'").unwrap();
        found("por")[0].1.run(&p).unwrap();
        assert_eq!(weather_now(&p).get("main").text(), "41.15,-8.61");
        assert!(found("p").is_empty() && found("xyzzy").is_empty() && cities("<html>").is_none());
    }
    #[test]
    fn removing_a_place() {
        let p = Phone::demo();
        let before = weather_now(&p);
        let main = before.get("main").text().to_owned();
        let Some(Item::Row(Row { kind: Kind::Danger(Act::Ask(q)), .. })) = city(&p, &main).pop() else { panic!() };
        q.act.run(&p).unwrap();
        let after = weather_now(&p);
        assert_eq!(after.get("list").list().len() + 1, before.get("list").list().len());
        assert!(after.get("main").text() != main && after.get("wind") == before.get("wind"));
    }
}
