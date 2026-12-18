//! The apps of the phone: what they may do, and how to get rid of them.
use super::{away, head, hit, known, note, open, Page, Rows};
use crate::act::{ask, call, Act};
use crate::phone::{line, Phone};
use crate::pictures;
use crate::words::bytes;
use ui::bus::quote;
use ui::list::{Item, Kind, Row};
use ui::{icon, Value};

fn folders(p: &Phone) -> [String; 2] {
    ["/usr/share/applications".into(), format!("{}/.local/share/applications", p.home())]
}
pub fn apps(p: &Phone, words: &str) -> Rows {
    let mut all: Vec<(String, String, String)> = vec![];
    let style = style(p);
    for folder in folders(p) {
        for f in p.files(&folder).iter().filter(|f| f.ends_with(".desktop")) {
            let text = p.file(&format!("{folder}/{f}"));
            let text = entry(&text);
            let name = line(text, "Name");
            if name.is_empty() || line(text, "NoDisplay") == "true" || line(text, "Hidden") == "true" || line(text, "Type") != "Application"
            {
                continue;
            }
            all.push((name.into(), format!("{folder}/{f}"), line(text, "Icon").into()));
        }
    }
    all.sort_by_key(|a| a.0.to_lowercase());
    let row = |(name, file, picture): (String, String, String)| {
        open(&name, Page::App(file)).icon(icon::APPS, None).picture(pictures::app(p, &picture, &style, 86)).into()
    };
    let rows: Rows = all.into_iter().filter(|a| hit(&a.0, words)).map(row).collect();
    if rows.is_empty() {
        vec![note(if words.is_empty() { "No apps." } else { "Nothing found." })]
    } else {
        rows
    }
}
/// The icon style of the home screen.
fn style(p: &Phone) -> String {
    super::looks::chosen(p, super::looks::ICONS, "classic")
}
pub fn name(p: &Phone, file: &str) -> String {
    let text = p.file(file);
    let name = line(entry(&text), "Name");
    if name.is_empty() { "App" } else { name }.into()
}
/// Only the part about the app itself.
fn entry(text: &str) -> &str {
    let from = text.find("[Desktop Entry]").map_or(0, |i| i + 1);
    let part = &text[from..];
    &part[..part.find("\n[").unwrap_or(part.len())]
}

pub fn app(p: &Phone, file: &str) -> Rows {
    let text = p.file(file);
    let (name, id) = (line(entry(&text), "Name"), file.rsplit('/').next().unwrap_or(file));
    if name.is_empty() {
        return vec![note("This app isn't installed anymore.")];
    }
    let mut all: Rows = pictures::app(p, line(entry(&text), "Icon"), &style(p), 192).map(Item::Picture).into_iter().collect();
    // Android apps and others that sailjaild doesn't start are unknown to it: no answer then, and the file tells
    let jail = p
        .call(
            "org.sailfishos.sailjaild1 /org/sailfishos/sailjaild1 org.sailfishos.sailjaild1.GetAppInfo",
            "(s)",
            &format!("({},)", quote(id.trim_end_matches(".desktop"))),
        )
        .map(|v| v.at(0).clone())
        .unwrap_or_default();
    let data = [line(&text, "OrganizationName"), line(&text, "ApplicationName")];
    if data.iter().all(|s| !s.is_empty()) {
        let home = p.home();
        let size = [".local/share", ".cache", ".config"].iter().map(|d| p.size(&format!("{home}/{d}/{}", data.join("/")))).sum();
        all.extend(known("Data", &Value::Text(if size > 0 { bytes(size) } else { String::new() })));
    }
    all.push(head("Permissions"));
    let mut may: Vec<String> = jail.get("Permissions").list().iter().map(|v| v.text().to_owned()).collect();
    if may.is_empty() {
        may = line(&text, "Permissions").split(';').map(|s| s.trim().to_owned()).collect();
    }
    let describe = |id: &String| {
        // "Internet" is told by /etc/sailjail/permissions/Internet.permission
        let file = p.file(&format!("/etc/sailjail/permissions/{id}.permission"));
        let say = |what: &str| {
            file.lines().find_map(|l| l.strip_prefix(&format!("# x-sailjail-{what} = "))).unwrap_or_default().trim().to_owned()
        };
        (say("description"), say("long-description"))
    };
    let quiet = ["", "Base", "Privileged", "Compatibility"];
    for (short, long) in may.iter().filter(|m| !quiet.contains(&m.as_str())).map(describe).filter(|d| !d.0.is_empty()) {
        all.push(Row::new(short, Kind::Info).note(long).into());
    }
    if line(&text, "Sandboxing") == "Disabled" {
        all.push(note("This app runs without a sandbox, so it can access everything you can."));
    } else if matches!(all.last(), Some(Item::Heading(_))) {
        all.push(note("No special permissions."));
    }
    all.push(head("More"));
    all.push(away("More Settings", &format!("applications/{id}")).into());
    if id == "sharan-settings.desktop" {
        all.push(note("This app comes with Sharan's home screen."));
        return all;
    }
    // What the phone cannot do without is not offered. For the rest the phone's remover decides
    const STAYS: [&str; 5] =
        ["voicecall-ui.desktop", "jolla-messages.desktop", "jolla-contacts.desktop", "jolla-settings.desktop", "store-client.desktop"];
    if STAYS.contains(&id) {
        all.push(note("This app is part of the phone."));
        return all;
    }
    const HANDLER: &str = "~org.sailfishos.installationhandler /org/sailfishos/installationhandler org.sailfishos.installationhandler.removePackageByDesktopFile";
    let remove = Act::Last(Box::new(call(HANDLER, "(s)", format!("({},)", quote(file)))));
    let remove = ask(format!("Uninstall {name}?"), "The app will be removed. Its data may be deleted too.", "Uninstall", true, remove);
    all.push(Row::new("Uninstall", Kind::Danger(remove)).into());
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_entry() {
        let text = "# x\n[Desktop Entry]\nName=A\n[X-Sailjail]\nName=B\n";
        assert_eq!(crate::phone::line(super::entry(text), "Name"), "A");
        assert_eq!(super::entry("Name=C"), "Name=C");
    }
}
