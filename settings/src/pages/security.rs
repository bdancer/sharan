//! The PIN of the SIM cards, warnings of the authorities, and the authorities that the phone trusts.
use super::{away, head, hit, note, open, tell, Page, Rows, ORANGE};
use crate::act::{ask, call, Act, Form, PIN_FIELDS};
use crate::phone::Phone;
use ui::bus::quote;
use ui::icon;
use ui::keyboard::Kind as Keys;
use ui::list::{Kind, Row};

pub fn pin(p: &Phone) -> Rows {
    let cards = super::net::cards(p);
    if cards.is_empty() {
        return vec![note("No SIM card.")];
    }
    let mut all: Rows = vec![];
    for (n, (modem, card)) in cards.iter().enumerate().take(PIN_FIELDS.len()) {
        if cards.len() > 1 {
            all.push(head(&format!("SIM {}", n + 1)));
        }
        // a card that waits for a code is answered in the phone's own window, which comes by itself
        match card.get("PinRequired").text() {
            "" | "none" => {}
            "pin" => {
                all.push(note("This SIM card waits for its PIN. Your phone asks for it."));
                continue;
            }
            _ => {
                all.push(note("This SIM card is locked. It needs the PUK code from your carrier."));
                all.push(away("Unlock with PUK", "system_settings/security/pin_code").into());
                continue;
            }
        }
        let on = card.get("LockedPins").list().iter().any(|v| v.text() == "pin");
        let left = card.get("Retries").get("pin").int();
        let form = |method: &'static str| Act::Send(Form::Pin(modem.clone(), n, method, left == Some(1)));
        let fields = PIN_FIELDS[n];
        all.push(tell("SIM Lock", if on { "On" } else { "Off" }));
        all.extend(left.map(|n| tell("PIN Attempts Left", n.to_string())));
        all.push(Row::new("PIN", Kind::Field(fields[0], Keys::Code)).into());
        let (word, method) = if on { ("Turn Off SIM Lock", "UnlockPin") } else { ("Turn On SIM Lock", "LockPin") };
        all.push(Row::new(word, Kind::Tap(form(method))).into());
        if on {
            all.push(head(&if cards.len() > 1 { format!("Change PIN of SIM {}", n + 1) } else { "Change PIN".into() }));
            all.push(Row::new("Current PIN", Kind::Field(fields[1], Keys::Code)).into());
            all.push(Row::new("New PIN", Kind::Field(fields[2], Keys::Code)).into());
            all.push(Row::new("New PIN Again", Kind::Field(fields[3], Keys::Code)).into());
            all.push(Row::new("Change PIN", Kind::Tap(form("ChangePin"))).into());
        }
    }
    all.push(note(
        "With the SIM lock on, your phone asks for the PIN when it starts. After too many wrong PINs, the SIM card needs the PUK code from your carrier.",
    ));
    all
}

const ALERTS: &str = "~org.nemomobile.voicecall /cellbroadcast org.nemomobile.voicecall.CellBroadcast";
pub fn alerts(p: &Phone) -> Rows {
    let on = p.get(&format!("{ALERTS}.alertsEnabled")).on();
    let set = |on: bool| call(format!("{ALERTS}.setAlertsEnabled"), "(b)", format!("({on},)"));
    let off = || ask("Turn Off Emergency Alerts?", "You won't get warnings about dangers near you.", "Turn Off", false, set(false));
    let mut all: Rows = vec![
        Row::new("Emergency Alerts", Kind::Switch(on, if on { off() } else { set(true) })).icon(icon::ALERT_TRIANGLE, ORANGE).into(),
        note("Warnings from the authorities, which your carrier sends to every phone in the area."),
    ];
    if !on {
        return all;
    }
    let cards = super::net::cards(p);
    for (n, (modem, _)) in cards.iter().enumerate() {
        let now = p.ask(&format!("{ALERTS}.modemState"), "(s)", &format!("({},)", quote(modem)));
        if !now.get("available").on() {
            continue;
        }
        all.push(head(&if cards.len() > 1 { format!("SIM {}", n + 1) } else { "Alerts".into() }));
        for c in now.get("mandatoryChannels").list() {
            all.push(Row::new(c.get("name").text(), Kind::Info).value("Always On").into());
        }
        for c in now.get("optionalChannels").list() {
            let on = c.get("enabled").on();
            let (id, scope) = (quote(c.get("id").text()), quote(c.get("scope").text()));
            let args = format!("({}, {id}, {scope}, {})", quote(modem), !on);
            all.push(Row::new(c.get("name").text(), Kind::Switch(on, call(format!("{ALERTS}.setChannelEnabled"), "(sssb)", args))).into());
        }
        if !now.get("errorString").text().is_empty() {
            all.push(note("The alerts of this SIM card can't be read right now."));
        }
    }
    all
}

/// What the phone trusts each one for, and the file that has them.
const BUNDLES: [(&str, &str); 3] = [("Websites", "tls"), ("Email", "email"), ("Software", "objsign")];
pub fn bundle_name(kind: &str) -> String {
    BUNDLES.iter().find(|b| b.1 == kind).map_or("Certificates", |b| b.0).into()
}
/// The names of the authorities in a bundle. The system writes each one's name above it.
fn authorities(p: &Phone, kind: &str) -> Vec<String> {
    let text = p.file(&format!("/etc/pki/ca-trust/extracted/pem/{kind}-ca-bundle.pem"));
    let mut all: Vec<String> = text.lines().filter_map(|l| l.strip_prefix("# ")).map(|s| s.trim().to_owned()).collect();
    all.sort_by_key(|s| s.to_lowercase());
    all.dedup();
    all
}
pub fn certificates(p: &Phone) -> Rows {
    let mut all: Rows =
        vec![note("Your phone trusts these authorities to confirm who a website, a mail server, or the maker of an app is.")];
    let found: Rows = BUNDLES
        .iter()
        .map(|(title, kind)| (title, kind, authorities(p, kind).len()))
        .filter(|b| b.2 > 0)
        .map(|(title, kind, n)| open(title, Page::Bundle((*kind).into())).value(n.to_string()).into())
        .collect();
    if found.is_empty() {
        all.push(note("No certificates found."));
    }
    all.extend(found);
    all
}
pub fn bundle(p: &Phone, kind: &str, words: &str) -> Rows {
    let all: Rows = authorities(p, kind).into_iter().filter(|s| hit(s, words)).map(|s| Row::new(s, Kind::Info).into()).collect();
    if all.is_empty() {
        vec![note(if words.is_empty() { "No certificates." } else { "Nothing found." })]
    } else {
        all
    }
}
