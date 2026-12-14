// A home screen for the test machine: sees what the session sees, and answers like ours when the files are ours.
use std::{fs, io::Write, os::unix::net::UnixDatagram, path::Path, thread::sleep, time::Duration};
struct Home;
#[zbus::interface(name = "org.phonehome.shell")]
impl Home {
    #[zbus(name = "alive")]
    fn alive(&self) -> bool {
        if mode() == "freeze" {
            sleep(Duration::from_secs(3600));
        }
        true
    }
}
struct Notes;
#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notes {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app: String,
        id: u32,
        icon: String,
        title: String,
        text: String,
        actions: Vec<String>,
        hints: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
        time: i32,
    ) -> u32 {
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/home/defaultuser/notes")
            .unwrap();
        writeln!(
            log,
            "{app} {id} {icon} | {title} | {text} | {actions:?} {hints:?} {time}"
        )
        .unwrap();
        1
    }
}
fn mode() -> String {
    fs::read_to_string("/home/defaultuser/stub-mode")
        .unwrap_or_default()
        .trim()
        .to_string()
}
fn main() {
    let ours = Path::new("/usr/share/lipstick-jolla-home-qt5/home").exists();
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("/home/defaultuser/stub-log")
        .unwrap();
    writeln!(
        log,
        "{} pid {} mode '{}'",
        if ours { "OURS" } else { "JOLLA" },
        std::process::id(),
        mode()
    )
    .unwrap();
    let _bus = if ours && mode() != "silent" {
        Some(
            zbus::blocking::connection::Builder::session()
                .unwrap()
                .name("org.phonehome.shell")
                .unwrap()
                .serve_at("/", Home)
                .unwrap()
                .build()
                .unwrap(),
        )
    } else {
        None
    };
    let _notes = zbus::blocking::connection::Builder::session()
        .unwrap()
        .name("org.freedesktop.Notifications")
        .unwrap()
        .serve_at("/org/freedesktop/Notifications", Notes)
        .unwrap()
        .build();
    if let Ok(s) = std::env::var("NOTIFY_SOCKET") {
        let u = UnixDatagram::unbound().unwrap();
        if let Some(a) = s.strip_prefix('@') {
            use std::os::linux::net::SocketAddrExt;
            let a = std::os::unix::net::SocketAddr::from_abstract_name(a).unwrap();
            u.send_to_addr(b"READY=1", &a).unwrap();
        } else {
            u.send_to(b"READY=1", s).unwrap();
        }
    }
    loop {
        sleep(Duration::from_secs(8));
        if ours && mode() == "crash" {
            std::process::exit(1);
        }
    }
}
