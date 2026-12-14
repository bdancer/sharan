//! Lays out the interface: the phone's own folders as they are on this phone, with our files in them.
//!
//!   sync OURS OUT [ROOT]          OURS: recipes, parts, files/    OUT: gets one folder for each place
//!   sync --check OURS [ROOT]      only looks whether this phone has the files that the recipes were made from
//!
//! The phone's own files are only read. Before anything is written each one that a recipe uses must have the right sum: else it
//! names those that differ and ends with 2. It can run at any time and writes only what is not yet as it should be.
//!
//! The lines of "recipes" (a path is always the rest of the line):
//!   P <place> <folder of the phone>
//!   S <sum> <file of the phone, without the first />         numbered from 0
//!   F <sum> <S or -> <place>/<path>                          a whole file of ours: files/<sum>
//!   R <sum> <S or -> <op,op,...> <place>/<path>              made of c<S>:<from>:<length> and p<from>:<length> (of "parts")
//! The S after the sum is the file which ours stands for. When it is missing, the app was removed and ours is left out.
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{symlink, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, String>;

enum From {
    Stock(usize, usize, usize),
    Parts(usize, usize),
}
struct Ours {
    sum: String,
    stands_for: Option<usize>,
    /// None: a whole file
    made_of: Option<Vec<From>>,
}
#[derive(Default)]
struct Recipes {
    places: Vec<(String, String)>,
    stock: Vec<(String, String)>,
    /// by place and path
    ours: HashMap<String, HashMap<PathBuf, Ours>>,
}

fn sum(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Says which file an error is about
fn at<T>(path: &Path, r: io::Result<T>) -> Result<T> {
    r.map_err(|e| format!("{}: {e}", path.display()))
}

fn inside(path: &str) -> Result<PathBuf> {
    let p = PathBuf::from(path);
    if path.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("not a path inside a folder: {path}"));
    }
    Ok(p)
}

fn op(text: &str) -> Option<From> {
    let mut n = text.get(1..)?.split(':').map(str::parse);
    let mut next = || n.next()?.ok();
    match text.as_bytes().first()? {
        b'c' => Some(From::Stock(next()?, next()?, next()?)),
        b'p' => Some(From::Parts(next()?, next()?)),
        _ => None,
    }
}

fn read_recipes(text: &str) -> Result<Recipes> {
    let mut out = Recipes::default();
    for line in text.lines() {
        let bad = || format!("a line that can't be read: {line}");
        let (kind, rest) = line.split_once(' ').ok_or_else(bad)?;
        let (first, rest) = rest.split_once(' ').ok_or_else(bad)?;
        match kind {
            "P" => {
                inside(first)?;
                out.places.push((first.into(), rest.into()));
            }
            "S" => {
                inside(rest)?;
                out.stock.push((first.into(), rest.into()));
            }
            "F" | "R" => {
                let (base, mut rest) = rest.split_once(' ').ok_or_else(bad)?;
                let stands_for = if base == "-" { None } else { Some(base.parse().map_err(|_| bad())?) };
                let mut made_of = None;
                if kind == "R" {
                    let (ops, path) = rest.split_once(' ').ok_or_else(bad)?;
                    made_of = Some(ops.split(',').map(op).collect::<Option<Vec<_>>>().ok_or_else(bad)?);
                    rest = path;
                }
                let (place, path) = rest.split_once('/').ok_or_else(bad)?;
                if first.len() != 64 || !first.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(bad());
                }
                out.ours.entry(place.into()).or_default().insert(inside(path)?, Ours { sum: first.into(), stands_for, made_of });
            }
            _ => return Err(bad()),
        }
    }
    Ok(out)
}

/// The phone's own files that the recipes use: None for a missing one. Err: the names of those that are others.
fn read_stock(recipes: &Recipes, root: &Path) -> std::result::Result<Vec<Option<Vec<u8>>>, Vec<String>> {
    let (mut out, mut wrong) = (Vec::with_capacity(recipes.stock.len()), vec![]);
    for (want, name) in &recipes.stock {
        match fs::read(root.join(name)) {
            Ok(data) if sum(&data) == *want => out.push(Some(data)),
            Ok(_) => wrong.push(format!("changed /{name}")),
            Err(e) if e.kind() == ErrorKind::NotFound => out.push(None),
            Err(e) => wrong.push(format!("changed /{name} ({e})")),
        }
    }
    if wrong.is_empty() {
        Ok(out)
    } else {
        Err(wrong)
    }
}

struct Sync<'a> {
    from: &'a Path,
    stock: &'a [Option<Vec<u8>>],
    parts: &'a [u8],
    written: usize,
}

impl Sync<'_> {
    /// Is this one of the phone's own files?
    fn has(&self, file: usize) -> bool {
        self.stock.get(file).is_some_and(Option::is_some)
    }

    fn content(&self, ours: &Ours) -> Result<Vec<u8>> {
        let data = match &ours.made_of {
            None => {
                let path = self.from.join("files").join(&ours.sum);
                at(&path, fs::read(&path))?
            }
            Some(ops) => {
                let mut data = vec![];
                for op in ops {
                    let (all, from, length) = match op {
                        From::Parts(from, length) => (self.parts, *from, *length),
                        From::Stock(file, from, length) => {
                            let all = self.stock.get(*file).and_then(Option::as_deref);
                            (all.ok_or("one of the phone's own files that we need is missing")?, *from, *length)
                        }
                    };
                    let piece = from.checked_add(length).and_then(|end| all.get(from..end));
                    data.extend_from_slice(piece.ok_or("a recipe asks for more than there is")?);
                }
                data
            }
        };
        if sum(&data) != ours.sum {
            return Err(format!("{} came out wrong", ours.sum));
        }
        Ok(data)
    }

    /// In one step: a program that reads the file now sees the old or the new one.
    fn write(&mut self, to: &Path, data: &[u8], mode: u32, time: Option<fs::FileTimes>) -> Result<()> {
        let mut name = to.file_name().unwrap_or_default().to_os_string();
        name.push(".sharan-new");
        let new = to.with_file_name(name);
        let mut f = at(&new, fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new))?;
        at(&new, f.write_all(data))?;
        at(&new, f.set_permissions(fs::Permissions::from_mode(mode)))?;
        if let Some(time) = time {
            at(&new, f.set_times(time))?;
        }
        if is_dir(to) {
            at(to, fs::remove_dir_all(to))?;
        }
        self.written += 1;
        at(to, fs::rename(&new, to))
    }

    /// A file that is not ours, as it is on the phone
    fn copy(&mut self, real: &Path, to: &Path, info: &fs::Metadata) -> Result<()> {
        let same = |m: &fs::Metadata| {
            m.is_file() && (m.len(), m.mtime(), m.mtime_nsec(), m.mode()) == (info.len(), info.mtime(), info.mtime_nsec(), info.mode())
        };
        if fs::symlink_metadata(to).is_ok_and(|m| same(&m)) {
            return Ok(());
        }
        let time = fs::FileTimes::new().set_modified(at(real, info.modified())?);
        self.write(to, &at(real, fs::read(real))?, info.mode() & 0o7777, Some(time))
    }

    fn folder(&mut self, to: &Path, mode: u32) -> Result<()> {
        if !is_dir(to) {
            if fs::symlink_metadata(to).is_ok() {
                at(to, fs::remove_file(to))?;
            }
            at(to, fs::create_dir(to))?;
            self.written += 1;
        }
        at(to, fs::set_permissions(to, fs::Permissions::from_mode(mode)))
    }

    /// The phone's own folder with ours in it
    fn place(&mut self, real: &Path, to: &Path, ours: &HashMap<PathBuf, Ours>) -> Result<()> {
        let ours: HashMap<&Path, &Ours> = ours
            .iter()
            .filter(|(_, o)| o.stands_for.is_none_or(|s| self.has(s)))
            // it takes a piece from a file of an app that was removed: the phone's own file stays
            .filter(|(_, o)| o.made_of.iter().flatten().all(|op| !matches!(op, From::Stock(s, ..) if !self.has(*s))))
            .map(|(p, o)| (p.as_path(), o))
            .collect();
        let mut kept: HashSet<PathBuf> = HashSet::new();
        self.folder(to, 0o755)?;
        // theirs; a folder comes before what is in it
        let mut todo = vec![PathBuf::new()];
        while let Some(folder) = todo.pop() {
            for e in at(real, fs::read_dir(real.join(&folder)))? {
                let e = at(real, e)?;
                let path = folder.join(e.file_name());
                let (from, dest) = (real.join(&path), to.join(&path));
                let info = at(&from, fs::symlink_metadata(&from))?;
                if ours.contains_key(path.as_path()) {
                    continue;
                } else if info.is_dir() {
                    self.folder(&dest, info.mode() & 0o7777)?;
                    todo.push(path.clone());
                } else if info.is_symlink() {
                    let target = at(&from, fs::read_link(&from))?;
                    if fs::read_link(&dest).ok().as_ref() != Some(&target) {
                        remove(&dest)?;
                        at(&dest, symlink(&target, &dest))?;
                        self.written += 1;
                    }
                } else if info.is_file() {
                    self.copy(&from, &dest, &info)?;
                } else {
                    continue;
                }
                kept.insert(path);
            }
        }
        for (path, o) in &ours {
            let mut above: Vec<_> = path.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty() && !kept.contains(*p)).collect();
            while let Some(p) = above.pop() {
                self.folder(&to.join(p), 0o755)?;
                kept.insert(p.into());
            }
            let dest = to.join(path);
            kept.insert(path.into());
            let there = fs::symlink_metadata(&dest).is_ok_and(|m| m.is_file() && m.mode() & 0o7777 == 0o644);
            if !there || !fs::read(&dest).is_ok_and(|d| sum(&d) == o.sum) {
                let data = self.content(o).map_err(|e| format!("{}: {e}", path.display()))?;
                self.write(&dest, &data, 0o644, None)?;
            }
        }
        // what is gone on the phone or no longer in our package
        let mut todo = vec![PathBuf::new()];
        while let Some(folder) = todo.pop() {
            for e in at(to, fs::read_dir(to.join(&folder)))? {
                let path = folder.join(at(to, e)?.file_name());
                if !kept.contains(&path) {
                    remove(&to.join(&path))?;
                    self.written += 1;
                } else if is_dir(&to.join(&path)) {
                    todo.push(path);
                }
            }
        }
        Ok(())
    }
}

/// A real folder, not a link to one
fn is_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// Only used inside OUT
fn remove(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(_) => Ok(()),
        Ok(m) if m.is_dir() => at(path, fs::remove_dir_all(path)),
        Ok(_) => at(path, fs::remove_file(path)),
    }
}

fn run(ours: &Path, out: Option<&Path>, root: &Path) -> Result<ExitCode> {
    let list = ours.join("recipes");
    let recipes = read_recipes(&at(&list, fs::read_to_string(&list))?)?;
    let stock = match read_stock(&recipes, root) {
        Ok(s) => s,
        Err(wrong) => {
            println!("{}", wrong.join("\n"));
            return Ok(ExitCode::from(2));
        }
    };
    let Some(out) = out else { return Ok(ExitCode::SUCCESS) };
    let parts = at(ours, fs::read(ours.join("parts")))?;
    let mut sync = Sync { from: ours, stock: &stock, parts: &parts, written: 0 };
    at(out, fs::create_dir_all(out))?;
    let none = HashMap::new();
    for (place, folder) in &recipes.places {
        let real = root.join(folder.trim_start_matches('/'));
        if is_dir(&real) {
            sync.place(&real, &out.join(place), recipes.ours.get(place).unwrap_or(&none))?;
        } else {
            remove(&out.join(place))?; // its app was removed
        }
    }
    for e in at(out, fs::read_dir(out))? {
        let e = at(out, e)?;
        if !recipes.places.iter().any(|(p, _)| e.file_name() == p.as_str()) {
            remove(&e.path())?;
        }
    }
    println!("{} written", sync.written);
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let check = args.first().is_some_and(|a| a.as_os_str() == "--check");
    let (Some(first), Some(second)) = (args.first(), args.get(1)) else {
        eprintln!("sync OURS OUT [ROOT], or sync --check OURS [ROOT]");
        return ExitCode::FAILURE;
    };
    let root = args.get(2).map_or(Path::new("/"), PathBuf::as_path);
    let (ours, out) = if check { (second, None) } else { (first, Some(second.as_path())) };
    run(ours, out, root).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: &Path, data: &str) {
        fs::create_dir_all(path.parent().expect("a folder")).expect("created");
        fs::write(path, data).expect("written");
    }

    /// A phone with two places: everything comes out right, a second run writes nothing, and changes are followed.
    #[test]
    fn follows_the_phone() {
        let t = std::env::temp_dir().join(format!("sharan-sync-{}", std::process::id()));
        let (root, ours, out) = (t.join("root"), t.join("ours"), t.join("out"));
        put(&root.join("usr/a/x.qml"), "hello old world");
        put(&root.join("usr/a/deep/theirs"), "theirs");
        put(&root.join("usr/a/gone.qml"), "gone");
        symlink("x.qml", root.join("usr/a/link")).expect("linked");
        put(&ours.join("parts"), "new");
        let (made, whole) = (sum(b"hello new world"), sum(b"whole"));
        put(&ours.join("files").join(&whole), "whole");
        let text = format!(
            "P a /usr/a\nP b /usr/b\nS {} usr/a/x.qml\nS {} usr/a/missing.qml\nR {made} 0 c0:0:6,p0:3,c0:9:6 a/x.qml\nF {whole} - a/new/w h\nF {whole} 1 a/missing.qml\nF {whole} - b/y\nR {made} 0 c1:0:1 a/deep/theirs\nR {made} - c1:0:1 a/left out\n",
            sum(b"hello old world"),
            sum(b"x")
        );
        put(&ours.join("recipes"), &text);
        let go = || run(&ours, Some(&out), &root).expect("no error");
        let read = |p: &str| fs::read_to_string(out.join(p)).unwrap_or_default();
        assert_eq!(go(), ExitCode::SUCCESS);
        assert_eq!(
            (read("a/x.qml").as_str(), read("a/new/w h").as_str(), read("a/deep/theirs").as_str()),
            ("hello new world", "whole", "theirs")
        );
        assert!(!out.join("a/missing.qml").exists() && !out.join("a/left out").exists() && !out.join("b").exists());
        assert_eq!(fs::read_link(out.join("a/link")).ok(), Some(PathBuf::from("x.qml")));
        let inode = |p: &str| fs::symlink_metadata(out.join(p)).expect("there").ino();
        let before = (inode("a/x.qml"), inode("a/deep/theirs"), inode("a/link"));
        assert_eq!(go(), ExitCode::SUCCESS);
        assert_eq!(before, (inode("a/x.qml"), inode("a/deep/theirs"), inode("a/link")));
        // another package adds, changes and takes away; ours was damaged
        put(&root.join("usr/a/more/z"), "z");
        put(&root.join("usr/a/deep/theirs"), "theirs, newer");
        fs::remove_file(root.join("usr/a/gone.qml")).expect("removed");
        put(&out.join("a/x.qml"), "damaged");
        put(&out.join("old/place"), "");
        assert_eq!(go(), ExitCode::SUCCESS);
        assert_eq!(
            (read("a/more/z").as_str(), read("a/deep/theirs").as_str(), read("a/x.qml").as_str()),
            ("z", "theirs, newer", "hello new world")
        );
        assert!(!out.join("a/gone.qml").exists() && !out.join("old").exists());
        // A file that we need was changed: nothing is touched
        put(&root.join("usr/a/x.qml"), "hello other world");
        put(&root.join("usr/a/more/z"), "zz");
        assert_eq!(go(), ExitCode::from(2));
        assert_eq!(read("a/more/z"), "z");
        fs::remove_dir_all(&t).expect("cleaned");
    }

    #[test]
    fn refuses_bad_recipes() {
        for bad in ["X", "S abc ../etc/passwd", "S abc /etc/passwd", "F abc - a/b", "R 1 - z0 a/b", "P ../x /usr"] {
            assert!(read_recipes(bad).is_err(), "{bad}");
        }
    }
}
