//! The format of "recipes", in one place for the program that makes them (src/bin/pack.rs, on the computer that builds the
//! package) and the one that follows them (src/main.rs, on the phone).
//!
//! The lines of "recipes" (a path is always the rest of the line):
//!   P <place> <folder of the phone>
//!   S <sum> <file of the phone, without the first />         numbered from 0
//!   F <sum> <S or -> <place>/<path>                          a whole file of ours: files/<sum>
//!   R <sum> <S or -> <op,op,...> <place>/<path>              made of c<S>:<from>:<length> and p<from>:<length> (of "parts")
//! The S after the sum is the file which ours stands for. When it is missing, the app was removed and ours is left out.
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt;
use std::path::{Component, PathBuf};

pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    Stock(usize, usize, usize),
    Parts(usize, usize),
}

impl fmt::Display for From {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            From::Stock(file, from, length) => write!(f, "c{file}:{from}:{length}"),
            From::Parts(from, length) => write!(f, "p{from}:{length}"),
        }
    }
}

pub struct Ours {
    pub sum: String,
    pub stands_for: Option<usize>,
    /// None: a whole file
    pub made_of: Option<Vec<From>>,
}

#[derive(Default)]
pub struct Recipes {
    pub places: Vec<(String, String)>,
    pub stock: Vec<(String, String)>,
    /// by place and path
    pub ours: HashMap<String, HashMap<PathBuf, Ours>>,
}

pub fn sum(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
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

pub fn place_line(place: &str, folder: &str) -> String {
    format!("P {place} {folder}")
}

pub fn stock_line(sum: &str, file: &str) -> String {
    format!("S {sum} {file}")
}

/// A whole file of ours (made_of None) or one made of pieces
pub fn ours_line(sum: &str, stands_for: Option<usize>, made_of: Option<&[From]>, path: &str) -> String {
    let base = stands_for.map_or_else(|| "-".to_string(), |s| s.to_string());
    match made_of {
        None => format!("F {sum} {base} {path}"),
        Some(ops) => {
            let ops: Vec<String> = ops.iter().map(From::to_string).collect();
            format!("R {sum} {base} {} {path}", ops.join(","))
        }
    }
}

pub fn read_recipes(text: &str) -> Result<Recipes> {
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

/// A file of ours from its pieces. stock: the phone's own file with that number, None when it is missing.
pub fn rebuild<'a>(made_of: &[From], stock: impl Fn(usize) -> Option<&'a [u8]>, parts: &[u8]) -> Result<Vec<u8>> {
    let mut data = vec![];
    for op in made_of {
        let (all, from, length) = match op {
            From::Parts(from, length) => (parts, *from, *length),
            From::Stock(file, from, length) => {
                (stock(*file).ok_or("one of the phone's own files that we need is missing")?, *from, *length)
            }
        };
        let piece = from.checked_add(length).and_then(|end| all.get(from..end));
        data.extend_from_slice(piece.ok_or("a recipe asks for more than there is")?);
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_bad_recipes() {
        for bad in ["X", "S abc ../etc/passwd", "S abc /etc/passwd", "F abc - a/b", "R 1 - z0 a/b", "P ../x /usr"] {
            assert!(read_recipes(bad).is_err(), "{bad}");
        }
    }

    /// What the maker writes, the phone reads back the same
    #[test]
    fn lines_read_back() {
        let s = sum(b"x");
        let ops = [From::Stock(3, 10, 24), From::Parts(0, 5)];
        let text = [
            place_line("over-Silica", "/usr/lib64/qt5/qml/Sailfish/Silica"),
            stock_line(&s, "usr/share/a b.qml"),
            ours_line(&s, Some(0), Some(&ops), "ui/x y.qml"),
            ours_line(&s, None, None, "ui/w"),
        ]
        .join("\n");
        let r = read_recipes(&text).expect("read");
        assert_eq!(r.places, [("over-Silica".into(), "/usr/lib64/qt5/qml/Sailfish/Silica".into())]);
        assert_eq!(r.stock, [(s.clone(), "usr/share/a b.qml".into())]);
        let ui = &r.ours["ui"];
        assert_eq!(ui[&PathBuf::from("x y.qml")].made_of.as_deref(), Some(&ops[..]));
        assert_eq!(ui[&PathBuf::from("x y.qml")].stands_for, Some(0));
        assert!(ui[&PathBuf::from("w")].made_of.is_none() && ui[&PathBuf::from("w")].stands_for.is_none());
        let theirs = b"0123456789abcdefghijklmnopqrstuvwxyz0123456789";
        let made = rebuild(&ops, |i| (i == 3).then_some(&theirs[..]), b"hello");
        assert_eq!(made.as_deref(), Ok(&b"abcdefghijklmnopqrstuvwxhello"[..]));
        assert!(rebuild(&[From::Parts(3, 5)], |_| None, b"hello").is_err());
    }
}
