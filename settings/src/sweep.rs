//! `sharan-settings sweep`: presses the buttons of every page on this phone, from inside the sandbox the app runs in, and says
//! what each did. A switch is switched and switched back, of choices and sliders the chosen value is set again; what would
//! cut the phone off, restart it or cannot be undone is not pressed. One line each: page, row, what happened, the phone's words.
use crate::act::Act;
use crate::pages::Page;
use crate::phone::Phone;
use std::time::Duration;
use ui::list::{Item, Kind, Row};

pub fn sweep(p: &Phone) {
    let mut todo: Vec<Page> = Page::plain().collect();
    todo.reverse();
    let mut seen: Vec<Page> = vec![];
    while let Some(page) = todo.pop() {
        if seen.contains(&page) {
            continue;
        }
        seen.push(page.clone());
        crate::take_failed();
        let rows = page.rows(p, "");
        let name = page.name(p);
        let say = |row: &str, what: &str, words: &str| println!("{page:?}\t{name}\t{row}\t{what}\t{}", words.replace(['\n', '\t'], " "));
        say("", "PAGE", &format!("{} rows", rows.len()));
        for f in crate::take_failed() {
            say("", "READ", &f);
        }
        for i in &rows {
            match i {
                Item::Row(Row { kind: Kind::Open(Act::Open(to)), .. }) => todo.push(to.clone()),
                Item::Row(r) => row(p, &page, r, &say),
                Item::Tiles(t) => t.iter().filter(|t| t.chosen).for_each(|t| {
                    done(p, &t.act, &format!("theme {}", t.name), &say);
                }),
                Item::Thumbs(_, t) => t.iter().filter(|t| t.chosen).for_each(|t| {
                    done(p, &t.act, &format!("picture {}", t.name), &say);
                }),
                _ => {}
            }
        }
    }
}

/// Runs it and says how that went.
fn done(p: &Phone, act: &Act, row: &str, say: &dyn Fn(&str, &str, &str)) -> bool {
    let act = plain(act);
    let r = act.run(p);
    if matches!(act, Act::Play(_)) || matches!(&act, Act::All(l) if l.iter().any(|a| matches!(a, Act::Play(_)))) {
        std::thread::sleep(Duration::from_millis(300));
        let _ = Act::Quiet.run(p);
    }
    match &r {
        Ok(()) => say(row, "OK", ""),
        Err(e) => say(row, "FAIL", e),
    }
    r.is_ok()
}
/// What is done once the question is answered.
fn plain(a: &Act) -> Act {
    match a {
        Act::Ask(q) => plain(&q.act),
        Act::Last(a) => plain(a),
        a => a.clone(),
    }
}

fn row(p: &Phone, page: &Page, r: &Row<Act>, say: &dyn Fn(&str, &str, &str)) {
    let t = r.title.as_str();
    let (act, on) = match &r.kind {
        Kind::Away(_) => return say(t, "AWAY", "opens the original Settings"),
        Kind::Danger(_) => return say(t, "NOT", "cannot be undone"),
        Kind::Tap(a) => (a.clone(), None),
        Kind::Switch(on, a) => (a.clone(), Some(*on)),
        Kind::Choice(true, a) => (a.clone(), None),
        Kind::Slide(at, _, a) => (a.at(*at), None),
        _ => return,
    };
    if let Some(why) = never(page, t, &plain(&act), on) {
        return say(t, "NOT", why);
    }
    if !done(p, &act, t, say) {
        return;
    }
    let Some(on) = on else { return };
    // the switch stands the other way now, and back again
    for want in [!on, on] {
        let mut is = None;
        for _ in 0..10 {
            let now = page.rows(p, "");
            is = now.iter().find_map(|i| match i {
                Item::Row(Row { title, kind: Kind::Switch(o, a), .. }) if title == t => Some((*o, a.clone())),
                _ => None,
            });
            if is.as_ref().is_some_and(|i| i.0 == want) {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        match is {
            Some((o, _)) if o != want => return say(t, "STUCK", &format!("still {}", if o { "on" } else { "off" })),
            None => return say(t, "STUCK", "the row is gone"),
            Some((_, back)) if want != on => {
                if let Err(e) = plain(&back).run(p) {
                    return say(t, "FAIL", &format!("switching back: {e}"));
                }
            }
            _ => {}
        }
    }
    say(t, "BACK", "");
}

/// Why this is not pressed: it cuts the phone off, restarts something, installs, or needs what only a person types.
fn never(page: &Page, title: &str, act: &Act, on: Option<bool>) -> Option<&'static str> {
    let text = format!("{act:?}");
    let has = |w: &str| text.contains(w);
    if has("Send(") || has("Answer") || has("Clock(") {
        return Some("needs typing");
    }
    Some(match page {
        Page::Main if title == "Airplane Mode" => "airplane mode",
        Page::Wifi | Page::Network(_) | Page::Hotspot if title != "Scan Again" => "Wi-Fi",
        Page::Bluetooth if title == "Bluetooth" => "would disconnect Bluetooth devices",
        Page::Bluetooth if has("Pair") => "pairs a device",
        Page::Device(_) if title != "Connect Automatically" => "Bluetooth device",
        Page::Sim | Page::Mobile(_) | Page::Context(_) => "mobile network",
        Page::Pin => "SIM PIN attempts",
        Page::Alerts => "warnings of the authorities",
        Page::Proxy => "would send all connections through a proxy",
        Page::Vpn => "connects a VPN",
        Page::Usb => "USB",
        Page::Zone => "would turn off the automatic time zone",
        Page::Storage if has("UDisks2") => "memory card",
        Page::Sharan if title != "Check for Updates" => "restarts the home screen or installs",
        Page::Keyboards if on == Some(true) && has("enabled_layouts") => "would change the order of your layouts",
        _ => return None,
    })
}
