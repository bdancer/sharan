//! Favorites and the user's own albums: one small text file of ours. Photos are only named by
//! their path, never changed or moved. Photos that are missing (memory card taken out) stay listed.
//!
//! The file: one `*name` line per album, the favorites first with an empty name, and one path per
//! line below it. `\` and line breaks inside a name are written as `\\` and `\n`.
use crate::write_atomic;
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs, io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

const HEAD: &[u8] = b"gallery albums 1";

pub struct Album {
    pub name: String,
    pub photos: BTreeSet<PathBuf>,
}

pub struct Store {
    file: PathBuf,
    /// [0] is the favorites
    lists: Vec<Album>,
}

impl Store {
    /// An error means the file is there but can't be used: don't go on with an empty store,
    /// the next change would overwrite the user's albums.
    pub fn open(file: PathBuf) -> io::Result<Store> {
        let lists = match fs::read(&file) {
            Ok(bytes) => parse(&bytes).ok_or(io::Error::new(io::ErrorKind::InvalidData, "not an album list"))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![Album { name: String::new(), photos: BTreeSet::new() }],
            Err(e) => return Err(e),
        };
        Ok(Store { file, lists })
    }

    /// Takes over what other programs have changed. Every change begins with it, or it would undo theirs.
    // ponytail: two changes in the same few ms can still lose one; a lock on the file if that ever happens
    pub fn reload(&mut self) -> io::Result<()> {
        self.lists = Store::open(self.file.clone())?.lists;
        Ok(())
    }

    pub fn favorites(&self) -> &BTreeSet<PathBuf> {
        &self.lists[0].photos
    }

    pub fn albums(&self) -> &[Album] {
        &self.lists[1..]
    }

    pub fn set_favorite(&mut self, photos: &[&Path], on: bool) -> io::Result<()> {
        self.reload()?;
        self.put(0, photos, on)
    }

    /// Makes the album if there is none with this name. An empty name is refused.
    pub fn add_to_album(&mut self, name: &str, photos: &[&Path]) -> io::Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "an album needs a name"));
        }
        self.reload()?;
        let i = self.album(name).unwrap_or_else(|| {
            self.lists.push(Album { name: name.into(), photos: BTreeSet::new() });
            self.lists.len() - 1
        });
        self.put(i, photos, true)
    }

    pub fn remove_from_album(&mut self, name: &str, photos: &[&Path]) -> io::Result<()> {
        self.reload()?;
        match self.album(name) {
            Some(i) => self.put(i, photos, false),
            None => Ok(()),
        }
    }

    /// Removes the list only, the photos stay.
    pub fn remove_album(&mut self, name: &str) -> io::Result<()> {
        self.reload()?;
        if let Some(i) = self.album(name) {
            self.lists.remove(i);
        }
        self.save()
    }

    /// After a delete: a new photo under an old name must not be a favorite.
    pub fn forget(&mut self, photos: &[&Path]) -> io::Result<()> {
        self.reload()?;
        for list in &mut self.lists {
            list.photos.retain(|p| !photos.contains(&p.as_path()));
        }
        self.save()
    }

    fn album(&self, name: &str) -> Option<usize> {
        (1..self.lists.len()).find(|&i| self.lists[i].name == name)
    }

    fn put(&mut self, list: usize, photos: &[&Path], on: bool) -> io::Result<()> {
        let set = &mut self.lists[list].photos;
        for p in photos {
            if on {
                set.insert(p.to_path_buf())
            } else {
                set.remove(*p)
            };
        }
        self.save()
    }

    fn save(&self) -> io::Result<()> {
        let mut out = HEAD.to_vec();
        out.push(b'\n');
        for list in &self.lists {
            out.push(b'*');
            escape(list.name.as_bytes(), &mut out);
            list.photos.iter().for_each(|p| escape(p.as_os_str().as_bytes(), &mut out));
        }
        write_atomic(&self.file, &out, true)
    }
}

fn escape(text: &[u8], out: &mut Vec<u8>) {
    for &b in text {
        match b {
            b'\\' => out.extend(b"\\\\"),
            b'\n' => out.extend(b"\\n"),
            _ => out.push(b),
        }
    }
    out.push(b'\n');
}

fn unescape(line: &[u8]) -> Option<Vec<u8>> {
    let (mut out, mut it) = (Vec::with_capacity(line.len()), line.iter());
    while let Some(&b) = it.next() {
        out.push(match b {
            b'\\' => match it.next()? {
                b'n' => b'\n',
                b'\\' => b'\\',
                _ => return None,
            },
            _ => b,
        });
    }
    Some(out)
}

fn parse(bytes: &[u8]) -> Option<Vec<Album>> {
    let mut lines = bytes.strip_suffix(b"\n")?.split(|&b| b == b'\n');
    if lines.next()? != HEAD {
        return None;
    }
    let mut lists: Vec<Album> = Vec::new();
    for line in lines {
        match line.strip_prefix(b"*") {
            Some(name) => lists.push(Album { name: String::from_utf8(unescape(name)?).ok()?, photos: BTreeSet::new() }),
            None => {
                lists.last_mut()?.photos.insert(OsString::from_vec(unescape(line)?).into());
            }
        }
    }
    lists.first()?.name.is_empty().then_some(lists)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_everything_and_never_overwrites_what_it_cannot_read() {
        let file = crate::test_dir("store").join("albums");
        let _ = fs::remove_file(&file);
        let (a, odd) = (Path::new("/p/a.jpg"), Path::new(std::ffi::OsStr::from_bytes(b"/p/*x\\n\n\xff.jpg")));
        let mut s = Store::open(file.clone()).unwrap();
        s.set_favorite(&[a, odd], true).unwrap();
        s.add_to_album(" Greece ", &[odd]).unwrap();
        s.add_to_album("Greece", &[a]).unwrap();
        s.add_to_album("Line\nbreak \\n", &[a]).unwrap();
        assert!(s.add_to_album("  ", &[a]).is_err());

        let mut s = Store::open(file.clone()).unwrap();
        assert!(s.favorites().contains(a) && s.favorites().contains(odd));
        assert_eq!(s.albums().iter().map(|a| (&*a.name, a.photos.len())).collect::<Vec<_>>(), [("Greece", 2), ("Line\nbreak \\n", 1)]);
        s.forget(&[a]).unwrap();
        s.remove_album("Line\nbreak \\n").unwrap();
        s.remove_album("").unwrap();
        s.remove_from_album("Greece", &[odd]).unwrap();
        let s = Store::open(file.clone()).unwrap();
        assert!(s.favorites().len() == 1 && s.albums().len() == 1 && s.albums()[0].photos.is_empty());

        // two programs have it open, and each changes something
        let (mut one, mut two) = (Store::open(file.clone()).unwrap(), Store::open(file.clone()).unwrap());
        one.set_favorite(&[a], true).unwrap();
        two.add_to_album("Both", &[a]).unwrap();
        one.remove_from_album("Both", &[odd]).unwrap();
        let s = Store::open(file.clone()).unwrap();
        assert!(s.favorites().contains(a) && s.albums().iter().any(|l| l.name == "Both" && l.photos.contains(a)));

        fs::write(&file, "something else\n").unwrap();
        assert!(Store::open(file.clone()).is_err() && one.set_favorite(&[a], false).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"something else\n");
    }
}
