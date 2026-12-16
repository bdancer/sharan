//! The photo library: what is there (`index`), its pictures (`load`, `decode`),
//! favorites and albums (`store`), edits (`edits`) and Recently Deleted (`trash`). No interface code.
//!
//! The user's files are only read. `trash` alone moves a photo, and removes it in two places: `Trash::remove` and
//! `trash::look`. `edits` only writes new files: a saved copy beside the photo, and what is shared.
#![cfg(target_os = "linux")]
pub mod decode;
pub mod edits;
pub mod index;
pub mod load;
pub mod store;
pub mod trash;

use std::{
    fs,
    io::{self, Write},
    path::Path,
};

/// Replaces `path` as a whole: a reader sees the old or the new content, never a part.
/// `sync` also makes it survive a power loss.
fn write_atomic(path: &Path, bytes: &[u8], sync: bool) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    // one name per thread: two threads never write the same temporary file
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{}-{:?}.tmp", std::process::id(), std::thread::current().id()));
    let temp = Path::new(&name);
    let write = || {
        let mut f = fs::File::create(temp)?;
        f.write_all(bytes)?;
        if sync {
            f.sync_all()?;
        }
        fs::rename(temp, path)
    };
    if let Err(e) = write() {
        let _ = fs::remove_file(temp);
        return Err(e);
    }
    if sync {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// A folder for one test, under the system's folder for what need not stay. Files of the last run are
/// overwritten, not removed.
#[cfg(test)]
fn test_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("sharan-test/unit").join(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}
