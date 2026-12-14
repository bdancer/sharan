//! Messages to other programs of the phone: its share menu and its photo editor.
use std::path::{Path, PathBuf};
use ui::bus::{call, quote, Bus, Who};

/// What kind of files these are, as the share menu wants to know it.
fn mime(paths: &[PathBuf]) -> &'static str {
    let one = |p: &PathBuf| match p.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "heic" | "heif" => "image/heic",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "3gp" => "video/3gpp",
        "mov" => "video/quicktime",
        _ => "video/mp4",
    };
    let kinds: Vec<&str> = paths.iter().map(one).collect();
    match kinds.first() {
        Some(k) if kinds.iter().all(|x| x == k) => k,
        _ if kinds.iter().all(|k| k.starts_with("image/")) => "image/*",
        _ if kinds.iter().all(|k| k.starts_with("video/")) => "video/*",
        _ => "*/*",
    }
}
/// Opens the phone's share menu above the app. Waits for the other program, so call it on a thread.
pub(crate) fn share(paths: &[PathBuf]) -> Result<(), String> {
    let list: Vec<String> = paths.iter().map(|p| format!("<{}>", quote(&p.to_string_lossy()))).collect();
    let text = format!("({{'resources': <[{}]>, 'mimeType': <'{}'>}},)", list.join(", "), mime(paths));
    const SHARE: Who = Who(Bus::Session, "org.sailfishos.share", "/", "org.sailfishos.share");
    call(&SHARE, "share", "(a{sv})", &text).map(drop)
}
/// Opens the photo in the editor of the phone's own gallery. It saves a copy beside the photo.
pub(crate) fn edit(path: &Path) -> Result<(), String> {
    let text = format!("({},)", quote(&path.to_string_lossy()));
    const GALLERY: Who = Who(Bus::Session, "com.jolla.gallery", "/com/jolla/gallery/ui", "com.jolla.gallery.ui");
    call(&GALLERY, "editFile", "(s)", &text).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinds() {
        let m = |l: &[&str]| mime(&l.iter().map(PathBuf::from).collect::<Vec<_>>());
        assert_eq!((m(&["a.JPG", "b.jpeg"]), m(&["a.jpg", "b.png"]), m(&["a.jpg", "b.mp4"])), ("image/jpeg", "image/*", "*/*"));
    }
}
