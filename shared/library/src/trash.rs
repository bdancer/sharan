//! Recently Deleted. A deleted photo is moved into the hidden folder `.recently-deleted` beside it: the same storage, so
//! nothing is copied, and the folder above is where it goes back to. Its name there begins with the time of the delete,
//! so there is no list that could be lost or be wrong. `look` removes for good what has been there for `KEEP`.
//!
//! A photo is removed in two places only: `Trash::remove`, after the user was asked, and `look`.
use crate::index::{is_video, read_new, stat, Item};
use std::{
    collections::{HashMap, HashSet},
    ffi::{CString, OsStr, OsString},
    fs, io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::Arc,
};

/// How long a deleted photo is kept, in seconds.
pub const KEEP: i64 = 30 * 86_400;
const FOLDER: &str = ".recently-deleted";

#[derive(Default)]
pub struct Trash {
    /// moved or removed files, hidden until the index has noticed
    gone: Vec<Arc<Item>>,
    /// what lies in the folders, the last deleted first
    deleted: Vec<Arc<Item>>,
}

/// What became of each photo.
pub type Done<T> = Vec<(Arc<Item>, io::Result<T>)>;

/// What `look` found.
#[derive(Default)]
pub struct Found {
    pub deleted: Vec<Arc<Item>>,
    /// Removed for good just now: their time was over.
    pub expired: Vec<Arc<Item>>,
}

impl Trash {
    /// The photos to show: all without the deleted ones.
    pub fn visible(&self, items: &[Arc<Item>]) -> Vec<Arc<Item>> {
        let hidden: HashSet<&Item> = self.gone.iter().map(|i| &**i).collect();
        items.iter().filter(|i| !hidden.contains(&***i)).cloned().collect()
    }

    /// The photos in Recently Deleted, as far as `set_deleted` and this program's own deletes say.
    pub fn deleted(&self) -> &[Arc<Item>] {
        &self.deleted
    }

    /// With what `look` found.
    pub fn set_deleted(&mut self, deleted: Vec<Arc<Item>>) {
        self.deleted = deleted;
    }

    /// Moves the photos to Recently Deleted. `now` is in seconds since 1970. For each one: where it is now, nothing if
    /// the file was gone already, or why it stays.
    pub fn delete(&mut self, items: Vec<Arc<Item>>, now: i64) -> Done<Option<Arc<Item>>> {
        let mut done = Vec::new();
        for item in items {
            let result = put_away(&item, now).map(|to| to.map(|path| Arc::new(Item { path, ..(*item).clone() })));
            if let Ok(moved) = &result {
                self.gone.push(item.clone());
                self.deleted.splice(0..0, moved.clone());
            }
            done.push((item, result));
        }
        done
    }

    /// Moves photos from Recently Deleted back to where they were. A photo that has taken the name since stays: the
    /// one that comes back gets a number behind its name. For each one: where it is now, or why it stays deleted.
    pub fn recover(&mut self, items: &[Arc<Item>]) -> Done<PathBuf> {
        let done: Vec<_> = items.iter().map(|i| (i.clone(), put_back(i))).collect();
        let back: HashSet<&Path> = done.iter().filter_map(|d| d.1.as_deref().ok()).collect();
        self.gone.retain(|i| !back.contains(&*i.path));
        self.forget(&done);
        done
    }

    /// Removes photos in Recently Deleted for good.
    pub fn remove(&mut self, items: &[Arc<Item>]) -> Done<()> {
        let done: Vec<_> = items.iter().map(|i| (i.clone(), remove(i))).collect();
        self.forget(&done);
        done
    }

    fn forget<T>(&mut self, done: &[(Arc<Item>, io::Result<T>)]) {
        let left: HashSet<&Path> = done.iter().filter(|d| d.1.is_ok()).map(|d| &*d.0.path).collect();
        self.deleted.retain(|i| !left.contains(&*i.path));
    }
}

/// Where a photo in Recently Deleted was before, and when it was deleted (seconds since 1970). None: it is not there, or
/// was not put there by `Trash::delete`.
pub fn origin(path: &Path) -> Option<(PathBuf, i64)> {
    let bin = path.parent().filter(|d| d.file_name() == Some(OsStr::new(FOLDER)))?;
    let name = path.file_name()?.as_bytes();
    let dash = name.iter().position(|&b| b == b'-').filter(|&n| n > 0 && name[..n].iter().all(u8::is_ascii_digit))?;
    let at = std::str::from_utf8(&name[..dash]).ok()?.parse().ok()?;
    let name = OsStr::from_bytes(&name[dash + 1..]);
    is_video(name)?;
    Some((bin.parent()?.join(name), at))
}

/// Lists what lies in the Recently Deleted folders below `roots`, the last deleted first, and removes for good what
/// was deleted `KEEP` or longer before `now` (seconds since 1970). `known` is the list of the last time: what is still
/// the same is not opened again. Call it on a thread of its own.
// ponytail: walks through all folders again, as the index does; the index can collect them on its way if memory
// cards with thousands of folders ever make this slow
pub fn look(roots: &[PathBuf], now: i64, known: &[Arc<Item>]) -> Found {
    let mut bins = Vec::new();
    roots.iter().for_each(|r| find(r, &mut bins));
    let known: HashMap<&Path, &Arc<Item>> = known.iter().map(|i| (&*i.path, i)).collect();
    let (mut found, mut new) = (Found::default(), Vec::new());
    for bin in bins {
        for entry in fs::read_dir(&bin).into_iter().flatten().flatten() {
            let path = entry.path();
            let (Some((_, at)), Ok((size, mtime))) = (origin(&path), stat(&path)) else { continue };
            let video = is_video(entry.file_name().as_os_str()) == Some(true);
            let item = Item { path, size, mtime, video, ..Item::default() };
            // a clock that was wrong when the photo was deleted, or is wrong now, can end its time early:
            // nothing here knows a better one
            if at.saturating_add(KEEP) <= now && fs::remove_file(&item.path).is_ok() {
                found.expired.push(Arc::new(item));
                continue;
            }
            match known.get(&*item.path) {
                Some(k) if (k.size, k.mtime) == (size, mtime) => found.deleted.push((*k).clone()),
                _ => new.push(item),
            }
        }
        let _ = fs::remove_dir(&bin); // only an empty one goes
    }
    found.deleted.extend(read_new(new));
    found.deleted.sort_by_cached_key(|i| (std::cmp::Reverse(origin(&i.path).map(|o| o.1)), i.path.clone()));
    found
}

/// The Recently Deleted folders in the folders that the index looks into.
fn find(dir: &Path, bins: &mut Vec<PathBuf>) {
    if dir.join(".nomedia").exists() {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        // a link to a folder is not followed
        if !entry.file_type().is_ok_and(|k| k.is_dir()) {
            continue;
        }
        let name = entry.file_name();
        if name == FOLDER {
            bins.push(entry.path());
        } else if !name.as_bytes().starts_with(b".") {
            find(&entry.path(), bins);
        }
    }
}

/// The file must still be the one the user saw: not one that took its name since, never a folder.
fn same(item: &Item) -> io::Result<()> {
    match stat(&item.path)? {
        now if now == (item.size, item.mtime) => Ok(()),
        _ => Err(io::Error::other("the file has changed")),
    }
}

/// Renames within one storage. A file that has the new name already stays: `AlreadyExists` then.
fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let c = |p: &Path| CString::new(p.as_os_str().as_bytes()).map_err(io::Error::other);
    let (a, b) = (c(from)?, c(to)?);
    // SAFETY: two texts that end with a zero and live through the call
    if unsafe { libc::renameat2(libc::AT_FDCWD, a.as_ptr(), libc::AT_FDCWD, b.as_ptr(), libc::RENAME_NOREPLACE) } == 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    if ![Some(libc::EINVAL), Some(libc::ENOSYS)].contains(&e.raw_os_error()) {
        return Err(e);
    }
    // this storage cannot do it in one step: look first, then rename
    match fs::symlink_metadata(to) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => fs::rename(from, to),
        Err(e) => Err(e),
        Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
    }
}

/// Renames to the first of the names that is free.
fn rename_to_free(from: &Path, names: impl Iterator<Item = PathBuf>) -> io::Result<PathBuf> {
    for to in names.take(1000) {
        match rename(from, &to) {
            Ok(()) => return Ok(to),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// None: the file was gone already.
fn put_away(item: &Item, now: i64) -> io::Result<Option<PathBuf>> {
    match same(item) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    }
    let (Some(dir), Some(name)) = (item.path.parent(), item.path.file_name()) else { return Err(io::ErrorKind::InvalidInput.into()) };
    if dir.file_name() == Some(OsStr::new(FOLDER)) {
        return Err(io::Error::other("it is deleted already"));
    }
    let bin = dir.join(FOLDER);
    match fs::create_dir(&bin) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    // the same name was deleted in this second before: a second later then
    let names = (now..).map(|at| {
        let mut to = OsString::from(format!("{at}-"));
        to.push(name);
        bin.join(to)
    });
    rename_to_free(&item.path, names).map(Some)
}

fn put_back(item: &Item) -> io::Result<PathBuf> {
    let (home, _) = origin(&item.path).ok_or(io::ErrorKind::InvalidInput)?;
    same(item)?;
    let numbered = (2..).map(|n| {
        let mut name = home.file_stem().unwrap_or_default().to_owned();
        name.push(format!("-{n}"));
        let mut name = name.into_vec();
        if let Some(e) = home.extension() {
            name.push(b'.');
            name.extend(e.as_bytes());
        }
        home.with_file_name(OsString::from_vec(name))
    });
    let to = rename_to_free(&item.path, std::iter::once(home.clone()).chain(numbered))?;
    if let Some(bin) = item.path.parent() {
        let _ = fs::remove_dir(bin); // only an empty one goes
    }
    Ok(to)
}

fn remove(item: &Item) -> io::Result<()> {
    origin(&item.path).ok_or(io::ErrorKind::InvalidInput)?;
    match same(item) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        other => {
            other?;
            fs::remove_file(&item.path)?;
        }
    }
    if let Some(bin) = item.path.parent() {
        let _ = fs::remove_dir(bin);
    }
    Ok(())
}

/// Only made-up files in the test folder.
#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_800_000_000;
    const DAY: i64 = 86_400;

    /// A folder with nothing left in Recently Deleted from the last run.
    fn dir(name: &str) -> PathBuf {
        let dir = crate::test_dir(name);
        assert!(look(std::slice::from_ref(&dir), i64::MAX, &[]).deleted.is_empty());
        dir
    }
    fn file(dir: &Path, name: &str, content: &str) -> Arc<Item> {
        let path = dir.join(name);
        fs::write(&path, content).unwrap();
        let (size, mtime) = stat(&path).unwrap();
        Arc::new(Item { path, size, mtime, ..Item::default() })
    }
    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }
    /// Deletes one photo, which must work.
    fn delete(trash: &mut Trash, item: &Arc<Item>, at: i64) -> Arc<Item> {
        trash.delete(vec![item.clone()], at).remove(0).1.unwrap().unwrap()
    }

    #[test]
    fn a_deleted_photo_lies_beside_its_folder_and_comes_back() {
        let dir = dir("trash-back");
        let all = [file(&dir, "a.jpg", "a"), file(&dir, "b.jpg", "b"), file(&dir, "c.mp4", "c")];
        let mut trash = Trash::default();
        let there = delete(&mut trash, &all[1], T);
        assert_eq!(there.path, dir.join(".recently-deleted").join(format!("{T}-b.jpg")));
        assert_eq!((read(&there.path).as_str(), all[1].path.exists()), ("b", false));
        assert_eq!((there.size, there.mtime), (all[1].size, all[1].mtime));
        // the index still lists it for a moment: it must not flash up
        assert_eq!(trash.visible(&all), [all[0].clone(), all[2].clone()]);
        assert_eq!(trash.deleted(), std::slice::from_ref(&there));
        assert_eq!(origin(&there.path), Some((all[1].path.clone(), T)));

        // the next start finds it, and what it knows already is the same thing
        let found = look(std::slice::from_ref(&dir), T + KEEP - 1, trash.deleted());
        assert!(found.expired.is_empty() && Arc::ptr_eq(&found.deleted[0], &there) && found.deleted.len() == 1);

        let back = trash.recover(std::slice::from_ref(&there));
        assert_eq!(back[0].1.as_ref().unwrap(), &all[1].path);
        assert_eq!((read(&all[1].path).as_str(), stat(&all[1].path).unwrap()), ("b", (all[1].size, all[1].mtime)));
        assert!(trash.visible(&all).len() == 3 && trash.deleted().is_empty());
        assert!(!dir.join(".recently-deleted").exists(), "an empty folder stays behind");
        // not twice, and nothing that is not deleted
        assert!(trash.recover(&[there])[0].1.is_err() && trash.recover(&[all[0].clone()])[0].1.is_err());
        assert!(trash.remove(&[all[0].clone()])[0].1.is_err() && all.iter().all(|i| i.path.exists()));
    }

    #[test]
    fn no_photo_is_ever_overwritten() {
        let dir = dir("trash-names");
        let mut trash = Trash::default();
        // the same name deleted twice in one second
        let first = delete(&mut trash, &file(&dir, "a.jpg", "first"), T);
        let second = delete(&mut trash, &file(&dir, "a.jpg", "second"), T);
        assert_eq!((read(&first.path).as_str(), read(&second.path).as_str()), ("first", "second"));
        assert_eq!(origin(&second.path), Some((dir.join("a.jpg"), T + 1)));
        assert_eq!(trash.deleted(), [second.clone(), first.clone()]);
        // a new photo has the name when the old ones come back
        file(&dir, "a.jpg", "third");
        let back = trash.recover(&[first, second]);
        let names: Vec<_> = back.iter().map(|b| b.1.as_ref().unwrap().file_name().unwrap().to_str().unwrap()).collect();
        assert_eq!(names, ["a-2.jpg", "a-3.jpg"]);
        let now = ["a.jpg", "a-2.jpg", "a-3.jpg"].map(|n| read(&dir.join(n)));
        assert_eq!(now, ["third", "first", "second"]);
        ["a.jpg", "a-2.jpg", "a-3.jpg"].iter().for_each(|n| fs::remove_file(dir.join(n)).unwrap());
    }

    #[test]
    fn another_file_under_the_same_name_stays() {
        let dir = dir("trash-changed");
        let (a, gone, b) = (file(&dir, "a.jpg", "a"), file(&dir, "gone.jpg", "gone"), file(&dir, "b.jpg", "b"));
        let mut trash = Trash::default();
        fs::write(&a.path, "a new photo").unwrap();
        fs::remove_file(&gone.path).unwrap();
        let done = trash.delete(vec![a.clone(), gone.clone()], T);
        assert!(done[0].1.is_err() && read(&a.path) == "a new photo");
        assert!(matches!(done[1].1, Ok(None)));
        assert_eq!(trash.visible(&[a, gone]).len(), 1);
        // and in Recently Deleted
        let there = delete(&mut trash, &b, T);
        fs::write(&there.path, "something else").unwrap();
        assert!(trash.remove(std::slice::from_ref(&there))[0].1.is_err() && trash.recover(std::slice::from_ref(&there))[0].1.is_err());
        assert_eq!((read(&there.path).as_str(), trash.deleted().len()), ("something else", 1));
        // a folder is never moved, and nothing is deleted out of Recently Deleted into another one
        let folder = Arc::new(Item { path: dir.clone(), ..Item::default() });
        let inside = file(&dir.join(".recently-deleted"), "5-x.jpg", "x");
        assert!(trash.delete(vec![folder, inside.clone()], T).iter().all(|d| d.1.is_err()) && inside.path.exists());
    }

    #[test]
    fn only_what_is_older_than_thirty_days_goes() {
        let dir = dir("trash-old");
        let (inner, hidden) = (dir.join("Camera"), dir.join(".hidden"));
        [&inner, &hidden].iter().for_each(|d| fs::create_dir_all(d).unwrap());
        let mut trash = Trash::default();
        let old = delete(&mut trash, &file(&dir, "old.jpg", "old"), T);
        let young = delete(&mut trash, &file(&inner, "young.mp4", "young"), T + DAY);
        let kept = file(&inner, "kept.jpg", "kept");
        // things in the folder that `delete` did not put there
        let bin = dir.join(".recently-deleted");
        let strangers = ["notes.txt", "1-notes.txt", "photo.jpg", "-1-photo.jpg", "x1-photo.jpg"].map(|n| bin.join(n));
        strangers.iter().for_each(|s| fs::write(s, "stranger").unwrap());
        // a folder that the index does not look into either
        let elsewhere = delete(&mut trash, &file(&hidden, "old.jpg", "elsewhere"), T);

        let found = look(std::slice::from_ref(&dir), T + KEEP - 1, &[]);
        assert_eq!((found.expired.len(), found.deleted.len()), (0, 2));
        let found = look(std::slice::from_ref(&dir), T + KEEP, &[]);
        assert_eq!(found.expired.iter().map(|i| &*i.path).collect::<Vec<_>>(), [&*old.path]);
        assert_eq!(found.deleted.iter().map(|i| (&*i.path, i.video)).collect::<Vec<_>>(), [(&*young.path, true)]);
        assert!(!old.path.exists() && young.path.exists() && kept.path.exists() && elsewhere.path.exists());
        assert!(strangers.iter().all(|s| read(s) == "stranger"));

        // for good, after the question: only this one
        trash.set_deleted(found.deleted);
        assert!(trash.remove(std::slice::from_ref(&young))[0].1.is_ok() && trash.deleted().is_empty());
        assert!(!young.path.exists() && !inner.join(".recently-deleted").exists() && kept.path.exists());
        strangers.iter().chain([&elsewhere.path, &kept.path]).for_each(|s| fs::remove_file(s).unwrap());
    }
}
