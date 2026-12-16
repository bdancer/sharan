use super::*;
use crate::act::Question;

/// Every page that can be reached in the invented phone, from the main one.
fn all_pages(p: &Phone) -> Vec<(Page, Rows)> {
    let mut todo: Vec<Page> = Page::plain().collect();
    let mut seen: Vec<(Page, Rows)> = vec![];
    while let Some(page) = todo.pop() {
        if seen.iter().any(|s| s.0 == page) {
            continue;
        }
        let rows = page.rows(p, "");
        for i in &rows {
            if let Item::Row(Row { kind: Kind::Open(Act::Open(to)), .. }) = i {
                todo.push(to.clone());
            }
        }
        seen.push((page, rows));
    }
    seen
}
fn acts(i: &Item<Act>) -> Vec<&Act> {
    match i {
        Item::Row(r) => match &r.kind {
            Kind::Tap(a)
            | Kind::Danger(a)
            | Kind::Open(a)
            | Kind::Away(a)
            | Kind::Switch(_, a)
            | Kind::Choice(_, a)
            | Kind::Slide(_, _, a) => vec![a],
            _ => vec![],
        },
        Item::Tiles(t) => t.iter().map(|t| &t.act).collect(),
        Item::Thumbs(_, t) => t.iter().map(|t| &t.act).collect(),
        _ => vec![],
    }
}
/// What is done at once, without a question before.
fn at_once<'a>(a: &'a Act, out: &mut Vec<&'a Act>) {
    match a {
        Act::All(l) => l.iter().for_each(|a| at_once(a, out)),
        Act::Last(a) | Act::Range(_, _, a) => at_once(a, out),
        Act::Ask(_) => {}
        a => out.push(a),
    }
}
/// What must never happen by one tap.
fn risky(a: &Act) -> bool {
    let Act::Call(at, _, args) = a else { return false };
    let has = |l: &[&str]| l.iter().any(|w| at.contains(w));
    has(&[".Remove", "removePackage", "Reset", "Format", "reboot", "shutdown", "PowerOff"])
        || at.contains("StartUnit") && !args.contains("@check.")
        || args.contains("'OfflineMode', <true>")
        || args.contains("'Tethering', <true>")
        || args.contains("'RoamingAllowed', <true>")
        || at.contains("technology/wifi") && args.contains("'Powered', <false>")
}

#[test]
fn every_page_has_rows() {
    let p = Phone::demo();
    let all = all_pages(&p);
    assert!(all.len() > 60, "{}", all.len());
    for (page, rows) in &all {
        assert!(!rows.is_empty() && !page.name(&p).is_empty(), "{page:?}");
        for i in rows {
            if let Item::Row(r) = i {
                assert!(!r.title.is_empty(), "{page:?} has a row without a name: {r:?}");
            }
        }
    }
    // nothing of the invented phone was missing
    let failed = ui::sys::lock(&crate::FAILED);
    assert!(failed.is_empty(), "{failed:#?}");
}
#[test]
fn risky_acts_ask_before() {
    let p = Phone::demo();
    let (mut asked, mut count) = (0, 0);
    for (page, rows) in all_pages(&p) {
        for a in rows.iter().flat_map(acts) {
            let mut now = vec![];
            at_once(a, &mut now);
            count += now.len();
            assert!(!now.iter().any(|a| risky(a)), "{page:?} does this without asking: {a:?}");
            if let Act::Ask(q) = a {
                let Question { title, yes, act, .. } = q.as_ref();
                let mut now = vec![];
                at_once(act, &mut now);
                assert!(title.ends_with('?') && !yes.is_empty() && !now.is_empty(), "{q:?}");
                asked += 1;
            }
        }
    }
    assert!(asked > 10 && count > 100, "{asked} {count}");
}
/// What the phone cannot do without has no Uninstall; another app has.
#[test]
fn no_uninstall_for_the_phone_itself() {
    let p = Phone::demo();
    let offers = |file: &str| {
        let rows = super::apps::app(&p, &format!("/usr/share/applications/{file}"));
        rows.iter().any(|i| matches!(i, Item::Row(r) if r.title == "Uninstall"))
    };
    assert_eq!((offers("jolla-settings.desktop"), offers("demo-calculator.desktop")), (false, true));
}
/// Whatever a row does in the invented phone works, and a switch then stands the other way.
#[test]
fn switches_switch() {
    let names = |p: &Phone, page: &Page| -> Vec<(String, bool, Act)> {
        let rows = page.rows(p, "").into_iter().filter_map(|i| match i {
            Item::Row(Row { title, kind: Kind::Switch(on, a), .. }) => Some((title, on, a)),
            _ => None,
        });
        rows.collect()
    };
    let pages = Page::plain().filter(|p| !matches!(p, Page::Sharan | Page::Vpn | Page::Main));
    for page in pages {
        for (n, (title, on, act)) in names(&Phone::demo(), &page).into_iter().enumerate() {
            let p = Phone::demo();
            let act = if let Act::Ask(q) = act { q.act } else { act };
            act.run(&p).unwrap_or_else(|e| panic!("{page:?}, {title}: {e}"));
            // a page may have fewer rows then, and a keyboard goes to the other group
            let after = names(&p, &page);
            let is = if page == Page::Keyboards { after.iter().find(|r| r.0 == title) } else { after.get(n) };
            assert_eq!(is.map(|r| (r.0.clone(), r.1)), Some((title.clone(), !on)), "{page:?}");
        }
    }
}
#[test]
fn searching() {
    let p = Phone::demo();
    let names = |words| -> Vec<String> {
        let rows = Page::Main.rows(&p, words).into_iter().filter_map(|i| if let Item::Row(r) = i { Some(r.title) } else { None });
        rows.collect()
    };
    assert!(names("bright").starts_with(&["Display".into(), "Brightness".into(), "Automatic Brightness".into()]), "{:?}", names("bright"));
    assert!(names("wi-fi").contains(&"Wi-Fi Hotspot".to_owned()) && names("dim").contains(&"Dim After".to_owned()));
    // what things were called before, and what others call them
    for (words, row) in [
        ("wifi", "Wi-Fi"),
        ("flight mode", "Airplane Mode"),
        ("wlan", "Wi-Fi"),
        ("dnd", "Do Not Disturb"),
        ("when it rings", "Vibrate on Ring"),
        ("save power", "Battery Saver"),
        ("apps from elsewhere", "Untrusted Software"),
        ("running for", "Uptime"),
        ("satellites", "GPS"),
        ("rotation", "Landscape"),
        ("by the network", "Set Time Automatically"),
    ] {
        assert!(names(words).contains(&row.to_owned()), "{words}: {:?}", names(words));
    }
    assert!(names("xyzzy").is_empty());
    assert!(names("oslo").contains(&"Oslo".to_owned()));
}
/// Without the phone's own Settings there is no row that leads there.
#[test]
fn nothing_points_to_what_is_not_there() {
    let Phone::Demo(all, asks) = Phone::demo() else { panic!() };
    ui::sys::lock(&all).remove("file /usr/share/applications/jolla-settings.desktop");
    let p = Phone::Demo(all, asks);
    for page in [Page::Main, Page::Wifi, Page::Lock] {
        assert!(!page.rows(&p, "").iter().flat_map(acts).any(|a| matches!(a, Act::Away(_))), "{page:?}");
    }
}

/// The layouts and the rows about typing are there while Sharan's own keyboard is switched on, the switch whenever it is installed,
/// and the rows work from settings that were never touched.
#[test]
fn own_keyboard() {
    let titles = |p: &Phone| -> Vec<String> {
        Page::Keyboards.rows(p, "").into_iter().filter_map(|i| if let Item::Row(r) = i { Some(r.title) } else { None }).collect()
    };
    let has = |p: &Phone, title: &str| titles(p).contains(&title.to_owned());
    let p = Phone::demo();
    let list = p.file(system::LAYOUTS);
    let layout = list.lines().next().and_then(|l| l.split_once('\t')).unwrap().1;
    assert!(has(&p, "Sharan Keyboard") && has(&p, "Comma Key") && has(&p, layout) && has(&p, "Text Prediction and More"));
    p.command("keyboard off").unwrap();
    assert!(has(&p, "Sharan Keyboard") && !has(&p, "Comma Key") && !has(&p, layout) && has(&p, "Text Prediction and More"));
    p.command("keyboard on").unwrap();
    assert!(has(&p, "Comma Key"));
    p.set(&format!("file {}", system::LAYOUTS), "''").unwrap(); // not installed
    assert!(!has(&p, "Sharan Keyboard") && !has(&p, "Comma Key") && has(&p, "Text Prediction and More"));
    for (title, first) in [("Comma Key", true), ("Number Row", false), ("Correct Words on Space", false)] {
        let p = Phone::demo();
        for want in [first, !first, first] {
            let rows = Page::Keyboards.rows(&p, "");
            let row = rows.iter().find_map(|i| if let Item::Row(r) = i { (r.title == title).then_some(r) } else { None });
            let Some(Row { kind: Kind::Switch(on, act), .. }) = row else { panic!("no {title}") };
            assert_eq!(*on, want, "{title}");
            act.run(&p).unwrap();
        }
        assert!(titles(&p).contains(&"Long".to_owned()));
    }
    // the keyboard on its side: across the whole width until another is chosen
    let p = Phone::demo();
    let on = |p: &Phone| -> Vec<String> {
        let rows = Page::Keyboards.rows(p, "");
        rows.into_iter()
            .filter_map(|i| if let Item::Row(Row { title, kind: Kind::Choice(true, _), .. }) = i { Some(title) } else { None })
            .collect()
    };
    assert!(on(&p).contains(&"Full Width".to_owned()));
    for (title, value) in [("Split", "split"), ("Floating Halves", "float"), ("Full Width", "full")] {
        let rows = Page::Keyboards.rows(&p, "");
        let row = rows.iter().find_map(|i| if let Item::Row(r) = i { (r.title == title).then_some(r) } else { None });
        let Some(Row { kind: Kind::Choice(false, act), .. }) = row else { panic!("no {title}") };
        act.run(&p).unwrap();
        assert_eq!(p.setting("/apps/phone-keyboard/landscape").text(), value);
        assert!(on(&p).contains(&title.to_owned()), "{title}");
    }
    // key vibration: Light until another is chosen, and Off for whoever had switched the old "vibrate" off
    assert!(on(&p).contains(&"Light".to_owned()));
    let rows = Page::Keyboards.rows(&p, "");
    let row = rows.iter().find_map(|i| if let Item::Row(r) = i { (r.title == "Strong").then_some(r) } else { None });
    let Some(Row { kind: Kind::Choice(false, act), .. }) = row else { panic!("no Strong") };
    act.run(&p).unwrap();
    assert_eq!(p.setting("/apps/phone-keyboard/vibration").text(), "strong");
    let p = Phone::demo();
    p.set("/apps/phone-keyboard/vibrate", "false").unwrap();
    assert!(on(&p).contains(&"Off".to_owned()));
}

/// Every other word that finds a row belongs to one that is there.
#[test]
fn no_words_for_rows_that_are_gone() {
    let p = Phone::demo();
    let mut rows: Vec<String> =
        all_pages(&p).into_iter().flat_map(|p| p.1).filter_map(|i| if let Item::Row(r) = i { Some(r.title) } else { None }).collect();
    rows.extend(["USB Tethering", "Automatic Lock"].map(str::to_owned)); // not in the invented phone
    let text = include_str!("../pages.rs");
    let table = text.split("fn also").nth(1).and_then(|t| t.split("_ => \"\"").next()).unwrap();
    for l in table.lines().filter_map(|l| l.split_once(" => ")) {
        for name in l.0.split('"').skip(1).step_by(2) {
            assert!(rows.iter().any(|r| r == name), "{name}");
        }
    }
}

/// The home screen asks for these by name, see `pages` in ../home/qml/System.qml.
#[test]
fn pages_for_the_home_screen() {
    for name in ["Wifi", "Bluetooth", "Sim", "Vpn", "Hotspot", "Location"] {
        assert!(Page::named(name).is_some(), "{name}");
    }
}
