//! Small pictures for the rows: the icons of the apps, and samples of the wallpapers and icon styles of the home screen.
use crate::phone::Phone;
use image::{imageops, RgbaImage};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use ui::list::Picture;
use ui::sys::lock;

/// Each is decoded once: the rows are made again and again.
fn kept(name: String, make: impl FnOnce() -> Option<RgbaImage>) -> Option<Arc<Picture>> {
    static KEPT: Mutex<BTreeMap<String, Option<Arc<Picture>>>> = Mutex::new(BTreeMap::new());
    if let Some(p) = lock(&KEPT).get(&name) {
        return p.clone();
    }
    let picture = make().map(|i| Arc::new(Picture { name: name.clone(), w: i.width() as i32, h: i.height() as i32, px: i.into_raw() }));
    lock(&KEPT).insert(name, picture.clone());
    picture
}

/// The icon of an app, as its .desktop file names it, `side` pixels wide. `style` is the home screen's icon style.
pub fn app(p: &Phone, icon: &str, style: &str, side: u32) -> Option<Arc<Picture>> {
    kept(format!("{icon} {style} {side}"), || {
        let files = match p {
            Phone::Demo(..) => vec![format!("demo/{icon}.png")], // beside the program, put there by check.py
            Phone::Real if icon.starts_with('/') => vec![icon.to_owned()],
            Phone::Real => {
                let name = icon.strip_prefix("icon-launcher-").or(icon.strip_prefix("sharan-")).unwrap_or(icon);
                let themes = "/usr/share/themes/sailfish-default/silica";
                let mut all = vec![format!("/var/lib/sharan/now/over-Silica/private/phone/art/{style}/{name}.png")];
                let sizes = ["172x172", "256x256", "128x128", "108x108", "86x86", "512x512", "64x64"];
                all.extend(sizes.iter().map(|s| format!("/usr/share/icons/hicolor/{s}/apps/{icon}.png")));
                all.extend(p.files(themes).iter().map(|z| format!("{themes}/{z}/icons/{icon}.png")));
                all
            }
        };
        let read = |f: &String| image::load_from_memory(&std::fs::read(f).ok()?).ok();
        let Some(image) = files.iter().find_map(read) else {
            crate::log("an app without a picture");
            return None;
        };
        let image = image.to_rgba8();
        Some(imageops::resize(&image, side, side, imageops::FilterType::CatmullRom))
    })
}

/// One of the four samples that a sheet has beside each other.
fn sample(name: String, sheet: &[u8], n: usize) -> Option<Arc<Picture>> {
    kept(name, || {
        let all = image::load_from_memory(sheet).ok()?.to_rgba8();
        let w = all.width() / 4;
        Some(imageops::crop_imm(&all, n as u32 * w, 0, w, all.height()).to_image())
    })
}
macro_rules! sheets {
    ($($theme:literal)*) => { [$(($theme, include_bytes!(concat!("looks/", $theme, ".jpg")).as_slice())),*] };
}
/// The wallpaper with this number, in the colors of a theme.
pub fn wallpaper(n: usize, theme: &str) -> Option<Arc<Picture>> {
    let all = sheets!(
        "glass" "carbon" "nord" "tokyo-night" "catppuccin-mocha" "gruvbox-dark" "one-dark" "dracula" "solarized-dark"
        "catppuccin-latte" "solarized-light" "github-light"
    );
    let sheet = all.iter().find(|s| s.0 == theme)?.1;
    sample(format!("wallpaper {n} {theme}"), sheet, n)
}
pub fn icons(n: usize) -> Option<Arc<Picture>> {
    sample(format!("icons {n}"), include_bytes!("looks/icons.png"), n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_theme_has_its_wallpapers() {
        for t in crate::pages::themes() {
            let p = wallpaper(3, t.get("id").text()).unwrap();
            assert_eq!((p.w, p.h, p.px.len()), (170, 230, 170 * 230 * 4));
        }
        assert!(icons(3).is_some_and(|p| p.px.iter().any(|b| *b != 0)) && wallpaper(0, "none").is_none());
        assert!(app(&Phone::demo(), "not-there", "", 8).is_none());
    }
}
