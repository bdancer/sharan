//! The heavy part of making the package, on the computer that builds it (../../pack.py and ../../clean.py call it):
//!
//!   pack recipes PLACES OUT CACHE           the look in the phone's original apps as recipes: OUT gets recipes, parts, files/
//!   pack clean ORIGINALS [--list=FILE] PACKAGE...     is anything of the phone's original software in a package?
//!
//! recipes: for every file of ours, which pieces of it stand in the phone's own files (a piece of N bytes or more is taken from
//! there) and which bytes are ours. The format is in ../lib.rs, which the phone's program reads with. PLACES has one line for
//! each place, its fields between tabs: the place, its folder on the phone, the copy of that folder here, our folder, "all" or
//! "top" (only the files right in the copy, not those in folders under it), "core" or "-" (a folder that every phone has: a
//! piece of any file may come from there). It stops with 1 and says why when something of the phone's own software would go
//! into the package. What a file came to is kept in CACHE: it is made again only when its bytes, its place or the phone's
//! files change.
//!
//! clean: see ../../clean.py. ORIGINALS: the folder with the copies of the phone's folders (stock-*). A PACKAGE is a folder or
//! a .tar of the unpacked rpm, named as the rpm with .tar after it.
use rayon::prelude::*;
use regex::bytes::Regex;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::OnceLock;
use sync::{ours_line, place_line, rebuild, stock_line, sum, From, Result};

/// a piece this long that is the same in one of the phone's own files is taken from there
const N: usize = 24;
/// no piece of ours this long may be found in one of the original files
const LONG: usize = 40;
const TEXT: [&str; 6] = [".qml", ".js", ".qm", ".ttf", "", ".conf"];
/// Another one when the recipes are made in another way: then nothing of the cache is used
const VERSION: &[u8] = b"sharan recipes 1";

fn at<T>(path: &Path, r: io::Result<T>) -> Result<T> {
    r.map_err(|e| format!("{}: {e}", path.display()))
}

type Sha = [u8; 32];
/// how long a piece of the phone's is without its spaces, and the number of the file
type Found = Option<(usize, usize)>;

fn sha(data: &[u8]) -> Sha {
    Sha256::digest(data).into()
}

/// One sum of many things, each with its length so that two lists never give the same
fn key(parts: &[&[u8]]) -> Sha {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p);
    }
    h.finalize().into()
}

/// What bytes.split() and strip() take for white space, \x0b and \x0c too
fn space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// The end of a name after its last dot, as Python's Path.suffix
fn suffix(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 && i < name.len() - 1 => &name[i..],
        _ => "",
    }
}

/// The files in a folder (with all: in the folders under it too), in the order of Python's sorted() on the computer that the
/// recipes were first made on: by their names in small letters, folder by folder
fn files(folder: &Path, all: bool) -> Result<Vec<(String, PathBuf)>> {
    let mut found: Vec<(Vec<String>, PathBuf)> = vec![];
    let mut todo = vec![(vec![], folder.to_path_buf())];
    while let Some((names, dir)) = todo.pop() {
        let entries = match fs::read_dir(&dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && names.is_empty() => continue,
            r => at(&dir, r)?,
        };
        for e in entries {
            let e = at(&dir, e)?;
            let name = e.file_name().into_string().map_err(|n| format!("{}: a name that is no text: {n:?}", dir.display()))?;
            let mut names = names.clone();
            names.push(name);
            let path = e.path();
            if fs::metadata(&path).is_ok_and(|m| m.is_file()) {
                found.push((names, path));
            } else if all && at(&path, e.file_type())?.is_dir() {
                todo.push((names, path));
            }
        }
    }
    let low = |names: &[String]| names.iter().map(|n| n.to_lowercase()).collect::<Vec<_>>();
    found.sort_by_cached_key(|(names, _)| (low(names), names.clone()));
    Ok(found.into_iter().map(|(names, path)| (names.join("/"), path)).collect())
}

fn read_all(list: &[(String, PathBuf)]) -> Result<Vec<Vec<u8>>> {
    list.par_iter().map(|(_, p)| at(p, fs::read(p))).collect()
}

struct Place {
    name: String,
    target: String,
    copy: PathBuf,
    ours: PathBuf,
    all: bool,
    core: bool,
}

fn read_places(file: &Path) -> Result<Vec<Place>> {
    let text = at(file, fs::read_to_string(file))?;
    text.lines()
        .map(|line| match line.split('\t').collect::<Vec<_>>()[..] {
            [name, target, copy, ours, depth @ ("all" | "top"), core @ ("core" | "-")] if target.starts_with('/') => Ok(Place {
                name: name.into(),
                target: target.into(),
                copy: copy.into(),
                ours: ours.into(),
                all: depth == "all",
                core: core == "core",
            }),
            _ => Err(format!("a line of {} that can't be read: {line}", file.display())),
        })
        .collect()
}

/// The phone's own files in the folders that we show, as they are on the phone
struct Stock {
    names: Vec<String>,
    data: Vec<Vec<u8>>,
    place: Vec<usize>,
    sums: Vec<Sha>,
    number: HashMap<String, usize>,
    core: Vec<bool>,
}

impl Stock {
    fn load(places: &[Place]) -> Result<Stock> {
        let (mut names, mut data, mut place) = (vec![], vec![], vec![]);
        for (i, p) in places.iter().enumerate() {
            let list = files(&p.copy, p.all)?;
            data.extend(read_all(&list)?);
            for (name, _) in list {
                names.push(format!("{}/{name}", &p.target[1..]));
                place.push(i);
            }
        }
        let sums = data.par_iter().map(|d| sha(d)).collect();
        // the last of two with the same name, as a dict of Python
        let number = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
        Ok(Stock { names, data, place, sums, number, core: places.iter().map(|p| p.core).collect() })
    }

    /// Everything that the recipes depend on besides our own files
    fn fingerprint(&self, places: &[Place]) -> Sha {
        let mut all: Vec<Vec<u8>> = vec![VERSION.into(), N.to_le_bytes().into(), LONG.to_le_bytes().into()];
        for p in places {
            all.push(format!("{} {}", p.name, p.core).into_bytes());
        }
        for i in 0..self.names.len() {
            all.push([self.names[i].as_bytes(), &self.place[i].to_le_bytes(), &self.sums[i]].concat());
        }
        key(&all.iter().map(Vec::as_slice).collect::<Vec<_>>())
    }
}

const NONE: u32 = u32::MAX;

/// Every eighth piece of N bytes of the phone's files, as pack.py had them: those with the same bytes together, in the order of
/// the files and of where they stand in them
struct Index<'a> {
    stock: &'a Stock,
    sorted: Vec<(u32, u32)>,
    /// first, how many, the first one in a place that every phone has
    groups: HashMap<&'a [u8], (u32, u32, u32)>,
}

impl<'a> Index<'a> {
    fn new(stock: &'a Stock) -> Index<'a> {
        let piece = |&(i, at): &(u32, u32)| &stock.data[i as usize][at as usize..at as usize + N];
        let mut sorted: Vec<(u32, u32)> = (0..stock.data.len())
            .flat_map(|i| (0..stock.data[i].len().saturating_sub(N)).step_by(8).map(move |at| (i as u32, at as u32)))
            .collect();
        sorted.par_sort_by(|a, b| piece(a).cmp(piece(b))); // stable: the order in each group stays
        let mut groups = HashMap::with_capacity(sorted.len());
        let mut s = 0;
        while s < sorted.len() {
            let k = piece(&sorted[s]);
            let e = s + sorted[s..].iter().position(|x| piece(x) != k).unwrap_or(sorted.len() - s);
            let core = (s..e).find(|&j| stock.core[stock.place[sorted[j].0 as usize]]).map_or(NONE, |j| j as u32);
            groups.insert(k, (s as u32, (e - s) as u32, core));
            s = e;
        }
        Index { stock, sorted, groups }
    }

    fn group(&self, key: &[u8]) -> Option<(&[(u32, u32)], u32)> {
        let &(start, len, core) = self.groups.get(key)?;
        Some((&self.sorted[start as usize..(start + len) as usize], core))
    }

    /// The first one of a place
    fn near(&self, key: &[u8], place: usize) -> Option<(usize, usize)> {
        let (g, _) = self.group(key)?;
        let i = g.partition_point(|&(f, _)| self.stock.place[f as usize] < place);
        g.get(i).filter(|&&(f, _)| self.stock.place[f as usize] == place).map(|&(f, a)| (f as usize, a as usize))
    }

    /// The first one in a place that every phone has
    fn core(&self, key: &[u8]) -> Option<(usize, usize)> {
        let (_, core) = self.group(key)?;
        (core != NONE).then(|| self.sorted[core as usize]).map(|(f, a)| (f as usize, a as usize))
    }

    /// data as [bytes of ours | (file, from, length)]. From its own file first, from the same place, then from what every
    /// phone has: an app may have been removed.
    fn delta(&self, data: &[u8], own: Option<usize>, place: usize) -> Vec<Op> {
        let files = &self.stock.data;
        let mut local: HashMap<&[u8], (usize, usize)> = HashMap::new();
        if let Some(own) = own {
            let theirs = &files[own];
            for at in 0..theirs.len().saturating_sub(N) {
                local.entry(&theirs[at..at + N]).or_insert((own, at));
            }
        }
        let (mut ops, mut ours, mut p, mut last) = (vec![], vec![], 0, None::<(usize, usize)>);
        while p < data.len() {
            let mut hit = None;
            if p + N <= data.len() {
                let key = &data[p..p + N];
                // go on where the last piece ended
                hit = last.and_then(|(f, from)| memchr::memmem::find(&files[f][from..], key).map(|i| (f, from + i)));
                hit = hit.or_else(|| local.get(key).copied()).or_else(|| self.near(key, place)).or_else(|| self.core(key));
            }
            let Some((i, at)) = hit else {
                ours.push(data[p]);
                p += 1;
                continue;
            };
            let (theirs, mut length) = (&files[i], N);
            while p + length < data.len() && at + length < theirs.len() && data[p + length] == theirs[at + length] {
                length += 1;
            }
            if !ours.is_empty() {
                ops.push(Op::Ours(std::mem::take(&mut ours)));
            }
            ops.push(Op::Theirs(i, at, length));
            p += length;
            last = Some((i, at + length));
        }
        if !ours.is_empty() {
            ops.push(Op::Ours(ours));
        }
        ops
    }

    /// The longest piece of data that is in one of the phone's own files, if it is long: how long without its spaces, and where
    fn found(&self, data: &[u8]) -> Found {
        let (mut best, mut p) = ((0, 0), 0);
        while p + N < data.len() {
            let mut most = N;
            for &(i, at) in self.group(&data[p..p + N]).map_or(&[][..], |(g, _)| &g[..g.len().min(50)]) {
                let (i, at) = (i as usize, at as usize);
                let (theirs, mut a, mut z) = (&self.stock.data[i], 0, N);
                while a < p && a < at && data[p - a - 1] == theirs[at - a - 1] {
                    a += 1;
                }
                while p + z < data.len() && at + z < theirs.len() && data[p + z] == theirs[at + z] {
                    z += 1;
                }
                most = most.max(z);
                let piece = &data[p - a..p + z];
                let size = words(piece); // spaces are nobody's work
                if size > best.0 && !table(piece) {
                    best = (size, i);
                }
            }
            p += most - N + 1; // what begins before the end of this piece is also found from there, backwards
        }
        (best.0 >= LONG).then_some(best)
    }
}

/// The length of the words of a piece with one space between them
fn words(piece: &[u8]) -> usize {
    let (sizes, count) = piece.split(|&b| space(b)).filter(|w| !w.is_empty()).fold((0, 0), |(s, c), w| (s + w.len(), c + 1));
    sizes + count.max(1) - 1
}

/// Is it a row of numbers, 1 2 3 4, as in every font and picture?
fn table(piece: &[u8]) -> bool {
    let step = |n: usize| {
        let mut count = [0usize; 256];
        for (x, y) in piece.iter().zip(&piece[n..]) {
            count[y.wrapping_sub(*x) as usize] += 1;
        }
        count.iter().max().copied().unwrap_or(0) as f64 / piece.len() as f64
    };
    (piece.contains(&0) || !piece.is_ascii()) && step(1).max(step(2)) > 0.4
}

#[derive(Clone)]
enum Op {
    Ours(Vec<u8>),
    Theirs(usize, usize, usize),
}

/// What was made the last time, by the sums of what it was made from
#[derive(Default)]
struct Cache {
    delta: HashMap<Sha, Vec<Op>>,
    found: HashMap<Sha, Found>,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = (self.0.get(..n)?, self.0.get(n..)?);
        self.0 = b;
        Some(a)
    }
    fn number(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?) as usize)
    }
    fn sha(&mut self) -> Option<Sha> {
        self.bytes(32)?.try_into().ok()
    }
}

impl Cache {
    /// An empty one when there is none or it can't be read
    fn read(file: &Path) -> Cache {
        let data = fs::read(file).unwrap_or_default();
        let mut r = Reader(&data);
        let mut read = || -> Option<Cache> {
            let mut cache = Cache::default();
            (r.bytes(VERSION.len())? == VERSION).then_some(())?;
            for _ in 0..r.number()? {
                let k = r.sha()?;
                let ops = (0..r.number()?)
                    .map(|_| match r.bytes(1)?[0] {
                        0 => {
                            let n = r.number()?;
                            Some(Op::Ours(r.bytes(n)?.to_vec()))
                        }
                        _ => Some(Op::Theirs(r.number()?, r.number()?, r.number()?)),
                    })
                    .collect::<Option<_>>()?;
                cache.delta.insert(k, ops);
            }
            for _ in 0..r.number()? {
                let k = r.sha()?;
                let hit = if r.bytes(1)?[0] == 0 { None } else { Some((r.number()?, r.number()?)) };
                cache.found.insert(k, hit);
            }
            r.0.is_empty().then_some(cache)
        };
        read().unwrap_or_default()
    }

    fn write(&self, file: &Path) -> Result<()> {
        let mut out = VERSION.to_vec();
        let number = |out: &mut Vec<u8>, n: usize| out.extend_from_slice(&(n as u32).to_le_bytes());
        number(&mut out, self.delta.len());
        for (k, ops) in &self.delta {
            out.extend_from_slice(k);
            number(&mut out, ops.len());
            for op in ops {
                match op {
                    Op::Ours(b) => {
                        out.push(0);
                        number(&mut out, b.len());
                        out.extend_from_slice(b);
                    }
                    Op::Theirs(i, a, l) => {
                        out.push(1);
                        for n in [i, a, l] {
                            number(&mut out, *n);
                        }
                    }
                }
            }
        }
        number(&mut out, self.found.len());
        for (k, hit) in &self.found {
            out.extend_from_slice(k);
            out.push(hit.is_some().into());
            if let Some((size, i)) = hit {
                number(&mut out, *size);
                number(&mut out, *i);
            }
        }
        let new = file.with_extension("new");
        at(&new, fs::write(&new, out))?;
        at(file, fs::rename(&new, file))
    }
}

/// A file of ours
struct Mine {
    place: usize,
    path: String,
    data: Vec<u8>,
    own: Option<usize>,
    /// the key of its pieces in the cache; None: it is not text, so it goes whole
    key: Option<Sha>,
}

fn recipes(places_file: &Path, out: &Path, cache_file: &Path) -> Result<ExitCode> {
    let places = read_places(places_file)?;
    let stock = Stock::load(&places)?;
    let fingerprint = stock.fingerprint(&places);
    let old = Cache::read(cache_file);
    let lazy = OnceLock::new();
    let index = || lazy.get_or_init(|| Index::new(&stock));
    let mut mine = vec![];
    for (i, p) in places.iter().enumerate() {
        let list = files(&p.ours, true)?;
        for ((path, _), data) in list.iter().zip(read_all(&list)?) {
            let own = stock.number.get(&format!("{}/{path}", &p.target[1..])).copied();
            if own.is_some_and(|o| stock.data[o] == data) {
                continue;
            }
            let base = path.rsplit('/').next().unwrap_or_default();
            let own_key = own.map_or(u64::MAX, |o| o as u64).to_le_bytes();
            let key = TEXT.contains(&suffix(base)).then(|| key(&[b"delta", &fingerprint, p.name.as_bytes(), &own_key, &sha(&data)]));
            mine.push(Mine { place: i, path: path.clone(), data, own, key });
        }
    }
    let made: Vec<Option<Vec<Op>>> = mine
        .par_iter()
        .map(|m| {
            let k = m.key?;
            Some(old.delta.get(&k).cloned().unwrap_or_else(|| index().delta(&m.data, m.own, m.place)))
        })
        .collect();
    let from_cache = mine.iter().filter(|m| m.key.is_some_and(|k| old.delta.contains_key(&k))).count();

    // in the order of the files, as the phone reads them: the numbers of the phone's files and where each piece of ours is
    let name: Vec<String> = places.iter().map(|p| p.name.replace('/', "-")).collect();
    let (mut parts, mut lines, mut used, mut number) = (vec![], vec![], vec![], HashMap::new());
    let mut use_file = |i: usize| {
        *number.entry(i).or_insert_with(|| {
            used.push(i);
            used.len() - 1
        })
    };
    let (mut whole, mut whole_order) = (HashMap::new(), vec![]);
    let mut where_: HashMap<&[u8], usize> = HashMap::new();
    let mut of: Vec<(&[u8], &str)> = vec![]; // each piece of ours, with the first file it is in
    let mut check: Vec<Vec<From>> = vec![];
    for (m, ops) in mine.iter().zip(&made) {
        let base = m.own.map(&mut use_file);
        let to = format!("{}/{}", name[m.place], m.path);
        let taken: usize = ops.iter().flatten().map(|o| if let Op::Theirs(_, _, l) = o { *l } else { 0 }).sum();
        let s = sum(&m.data);
        if taken < N {
            if whole.insert(s.clone(), &m.data[..]).is_none() {
                whole_order.push(s.clone());
            }
            lines.push(ours_line(&s, base, None, &to));
            continue;
        }
        let mut recipe = vec![];
        for o in ops.iter().flatten() {
            recipe.push(match o {
                Op::Theirs(i, from, length) => From::Stock(use_file(*i), *from, *length),
                Op::Ours(b) => {
                    let at = *where_.entry(b).or_insert_with(|| {
                        of.push((b, &m.path));
                        parts.extend_from_slice(b);
                        parts.len() - b.len()
                    });
                    From::Parts(at, b.len())
                }
            });
        }
        lines.push(ours_line(&s, base, Some(&recipe), &to));
        check.push(recipe);
    }

    // nothing of the phone's own software
    let theirs: HashSet<&Sha> = stock.sums.iter().collect();
    let maker = Regex::new(r"(?i-u)copyright[^\n]{0,40}jolla|jolla ltd").map_err(|e| e.to_string())?;
    let based = Regex::new(r"(?-u)// Based on [^\n]*").map_err(|e| e.to_string())?;
    let mut items: Vec<(&str, &[u8])> = of.iter().map(|&(b, path)| (path, b)).collect();
    for h in &whole_order {
        items.push((lines.iter().find(|x| x.contains(h.as_str())).map_or("", String::as_str), whole[h]));
    }
    let looked: Vec<Option<(Sha, Found)>> = items
        .par_iter()
        .map(|&(what, data)| {
            if data.len() < LONG || what.contains("OFL-") || what.ends_with(".ttf") {
                return None;
            }
            let k = key(&[b"found", &fingerprint, &sha(data)]);
            Some((k, old.found.get(&k).copied().unwrap_or_else(|| index().found(data))))
        })
        .collect();
    let mut bad = vec![];
    for (&(what, data), hit) in items.iter().zip(&looked) {
        if theirs.contains(&sha(data)) {
            bad.push(format!("this is a file of the phone: {what}"));
        }
        if let Some((_, Some((size, i)))) = hit {
            bad.push(format!("{size} bytes of {what} are in the phone's {}", stock.names[*i]));
        }
        if maker.is_match(&based.replace_all(data, &b""[..])) {
            bad.push(format!("the maker's name as the author: {what}"));
        }
    }
    if !bad.is_empty() {
        eprintln!("{}", bad.join("\n"));
        return Ok(ExitCode::FAILURE);
    }
    // each recipe gives the file back, as the phone will make it
    let numbered = |s: usize| used.get(s).map(|&i| &stock.data[i][..]);
    for (recipe, line) in check.iter().zip(lines.iter().filter(|l| l.starts_with('R'))) {
        let data = rebuild(recipe, numbered, &parts)?;
        if !line.starts_with(&format!("R {} ", sum(&data))) {
            return Err(format!("a recipe that does not give its file back: {line}"));
        }
    }

    at(&out.join("files"), fs::create_dir_all(out.join("files")))?;
    for h in &whole_order {
        let f = out.join("files").join(h);
        at(&f, fs::write(&f, whole[h]))?;
    }
    at(&out.join("parts"), fs::write(out.join("parts"), &parts))?;
    let text: Vec<String> = places
        .iter()
        .zip(&name)
        .map(|(p, n)| place_line(n, &p.target))
        .chain(used.iter().map(|&i| stock_line(&sum(&stock.data[i]), &stock.names[i])))
        .chain(lines.iter().cloned())
        .collect();
    at(&out.join("recipes"), fs::write(out.join("recipes"), text.join("\n") + "\n"))?;

    // only what this build used, so that the cache does not grow
    let mut cache = Cache::default();
    for (m, ops) in mine.iter().zip(&made) {
        if let (Some(k), Some(ops)) = (m.key, ops) {
            cache.delta.insert(k, ops.clone());
        }
    }
    cache.found.extend(looked.into_iter().flatten());
    cache.write(cache_file)?;
    println!(
        "{} files: {} different whole ones ({} KB), the rest from {} of the phone's with {} KB of ours",
        lines.len(),
        whole.len(),
        whole.values().map(|d| d.len()).sum::<usize>() >> 10,
        used.len(),
        parts.len() >> 10
    );
    println!(
        "{from_cache} of {} texts as the last time, {} made again",
        mine.iter().filter(|m| m.key.is_some()).count(),
        mine.iter().filter(|m| m.key.is_some()).count() - from_cache
    );
    Ok(ExitCode::SUCCESS)
}

// ---- clean ----

/// no CN characters in a row of an original text
const CN: usize = 40;
/// file names in the package, each with its reason: it holds sums, numbers and the names of the phone's files that the look is
/// made from
const ALLOWED: [&str; 1] = ["usr/share/sharan/recipes"];
/// The home screen's own pages and keyboard, see clean.py: counted, and a finding only from LONGEST on
const OWN: &str = "usr/share/sharan-home/";
const LONGEST: usize = 200;
const STEP: u64 = 1099511628211;

/// White space counts as one space
fn squeezed(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for &b in data {
        if !space(b) {
            out.push(b);
        } else if out.last() != Some(&b' ') {
            out.push(b' ');
        }
    }
    out
}

/// A number for every run of CN bytes (it wraps around on purpose), as clean.py had them with numpy
fn hashes(data: &[u8]) -> Vec<u64> {
    if data.len() < CN {
        return vec![];
    }
    let top = STEP.wrapping_pow(CN as u32 - 1);
    let mut h = data[..CN].iter().fold(0u64, |h, &b| h.wrapping_mul(STEP).wrapping_add(b.into()));
    let mut out = Vec::with_capacity(data.len() - CN + 1);
    out.push(h);
    for p in 0..data.len() - CN {
        h = h.wrapping_sub(u64::from(data[p]).wrapping_mul(top)).wrapping_mul(STEP).wrapping_add(data[p + CN].into());
        out.push(h);
    }
    out
}

fn strip(r: &[u8]) -> &[u8] {
    let a = r.iter().position(|&b| !space(b)).unwrap_or(r.len());
    let z = r.iter().rposition(|&b| !space(b)).map_or(a, |z| z + 1);
    &r[a..z]
}

/// The pieces of this text that stand in an original one: how many, how long the longest is, and how many more are single names
fn shared(data: &[u8], known: &(dyn Fn(u64) -> bool + Sync)) -> (usize, usize, usize) {
    let data = squeezed(data);
    // (two different pieces with the same number: once in more files than there are atoms. Then it says so for nothing.)
    let hit: Vec<usize> = hashes(&data).iter().enumerate().filter(|(_, h)| known(**h)).map(|(i, _)| i).collect();
    let (mut rows, mut first) = (vec![], None);
    for (k, &at) in hit.iter().enumerate() {
        let f = *first.get_or_insert(at);
        if hit.get(k + 1) != Some(&(at + 1)) {
            rows.push(&data[f..at + CN]);
            first = None;
        }
    }
    rows.retain(|r| r.iter().collect::<HashSet<_>>().len() > 4); // a line of = or -
    let names = rows.iter().filter(|r| !strip(r).contains(&b' ')).count(); // how the system calls a thing
    let texts: Vec<usize> = rows.iter().filter(|r| strip(r).contains(&b' ')).map(|r| r.len()).collect();
    (texts.len(), texts.iter().copied().max().unwrap_or(0), names)
}

/// The files of an unpacked package: a folder, or a tar with "./" before each name
fn unpacked(package: &Path) -> Result<(String, BTreeMap<String, Vec<u8>>)> {
    let name = package.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if package.is_dir() {
        let list = files(package, true)?;
        let data = read_all(&list)?;
        return Ok((name, list.into_iter().map(|(n, _)| n).zip(data).collect()));
    }
    let mut out = BTreeMap::new();
    let mut tar = tar::Archive::new(at(package, fs::File::open(package))?);
    for e in at(package, tar.entries())? {
        let mut e = at(package, e)?;
        if !matches!(e.header().entry_type(), tar::EntryType::Regular | tar::EntryType::Continuous | tar::EntryType::GNUSparse) {
            continue;
        }
        let file = String::from_utf8_lossy(&e.path_bytes()).chars().skip(2).collect();
        let mut data = vec![];
        at(package, e.read_to_end(&mut data))?;
        out.insert(file, data);
    }
    Ok((name.strip_suffix(".tar").unwrap_or(&name).into(), out))
}

/// What one file of a package shares with the originals
enum Seen {
    Original,
    Shared { pieces: usize, longest: usize, names: usize, own: bool },
}

fn clean(originals: &Path, list: Option<&Path>, packages: &[PathBuf]) -> Result<ExitCode> {
    let mut tops: Vec<PathBuf> = vec![];
    for e in at(originals, fs::read_dir(originals))? {
        let e = at(originals, e)?;
        if e.file_name().to_string_lossy().starts_with("stock-") && e.path().is_dir() {
            tops.push(e.path());
        }
    }
    let mut all = vec![];
    for top in &tops {
        all.extend(files(top, true)?);
    }
    let data = read_all(&all)?;
    let sums: HashSet<Sha> = data.par_iter().map(|d| sha(d)).collect();
    let mut known: Vec<u64> = data.par_iter().filter(|d| !d.contains(&0)).flat_map_iter(|d| hashes(&squeezed(d))).collect();
    if !data.iter().any(|d| !d.contains(&0)) {
        return Err("the copies of the phone's folders (stock-*) are not here".into());
    }
    known.par_sort_unstable();
    known.dedup();
    let own_lines = Regex::new(r"(?m-u)^\s*\.?(import|pragma)\b[^\n]*$").map_err(|e| e.to_string())?;
    let (mut bad, mut lines) = (0, vec![]);
    for package in packages {
        let (rpm, files) = unpacked(package)?;
        // what the package's own license texts say is not the phone maker's, wherever it stands
        let licenses: HashSet<u64> =
            files.iter().filter(|(n, _)| n.starts_with("usr/share/licenses/")).flat_map(|(_, d)| hashes(&squeezed(d))).collect();
        let is_known = |h: u64| known.binary_search(&h).is_ok() && !licenses.contains(&h);
        let all: Vec<(&String, &Vec<u8>)> = files.iter().collect();
        let seen: Vec<Seen> = all
            .par_iter()
            .map(|&(name, data)| {
                if sums.contains(&sha(data)) && !strip(data).is_empty() {
                    return Seen::Original;
                }
                let (pieces, longest, names) = shared(data, &is_known);
                // the lines that name the modules can be written in one way only: a long row of them is no copied block
                let own = pieces > 0 && name.starts_with(OWN) && shared(&own_lines.replace_all(data, &b"\0"[..]), &is_known).1 < LONGEST;
                Seen::Shared { pieces, longest, names, own }
            })
            .collect();
        let (mut own, mut named) = (vec![], vec![]);
        for ((name, _), seen) in files.iter().zip(seen) {
            let Seen::Shared { pieces, longest, names, own: is_own } = seen else {
                bad += 1;
                println!("{rpm}: {name} is an original file");
                continue;
            };
            if ALLOWED.contains(&name.as_str()) {
                continue;
            }
            if names > 0 {
                named.push(format!("{rpm}: {name}: {names} name(s) of the system's files, keys or pages"));
            }
            if pieces == 0 {
                continue;
            }
            if is_own {
                own.push((longest, pieces, name.clone()));
                continue;
            }
            bad += 1;
            println!("{rpm}: {name} holds {pieces} piece(s) of an original text, the longest of {longest} characters");
        }
        if let Some(most) = own.iter().max() {
            println!(
                "{rpm}: {} of our own pages share {} short pieces with original texts, the longest of {} characters in {}: counted, not a finding (see OWN)",
                own.len(),
                own.iter().map(|o| o.1).sum::<usize>(),
                most.0,
                most.2
            );
            lines.extend(
                own.iter().map(|(longest, pieces, name)| format!("{rpm}: {name}: {pieces} piece(s), the longest of {longest} characters")),
            );
        }
        println!("{rpm}: {} files hold names that the system has for its files, keys and pages: counted, not a finding", named.len());
        lines.extend(named);
        println!("{rpm}: {} files looked at", files.len());
    }
    if let Some(list) = list {
        at(list, fs::write(list, lines.join("\n") + "\n"))?;
    }
    Ok(if bad > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["recipes", places, out, cache] => recipes(Path::new(places), Path::new(out), Path::new(cache)),
        ["clean", originals, ref rest @ ..] if !rest.is_empty() => {
            let list = rest.iter().find_map(|a| a.strip_prefix("--list=")).map(Path::new);
            let packages: Vec<PathBuf> = rest.iter().filter(|a| !a.starts_with("--list=")).map(PathBuf::from).collect();
            clean(Path::new(originals), list, &packages)
        }
        _ => Err("pack recipes PLACES OUT CACHE, or pack clean ORIGINALS [--list=FILE] PACKAGE...".into()),
    };
    done.unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sync::read_recipes;

    fn put(path: &Path, data: &[u8]) {
        fs::create_dir_all(path.parent().expect("a folder")).expect("created");
        fs::write(path, data).expect("written");
    }

    /// Made-up texts: our files come back from their recipes, a second run gives the same from the cache, and a file of the
    /// phone is refused
    #[test]
    fn recipes_give_the_files_back() {
        let t = std::env::temp_dir().join(format!("sharan-pack-{}", std::process::id()));
        let line = |i: usize| format!("    property int number{i}: {i} * width // a line of the phone's own text\n");
        let theirs: String = (0..200).map(line).collect();
        put(&t.join("copy/a/Page.qml"), theirs.as_bytes());
        put(&t.join("copy/a/Same.qml"), b"the same in both, it is left out\n");
        put(&t.join("ours/a/Same.qml"), b"the same in both, it is left out\n");
        let mine = theirs.replace("number7:", "ours7:").replace(&line(150), "    color: \"red\"\n");
        put(&t.join("ours/a/Page.qml"), mine.as_bytes());
        put(&t.join("ours/a/new/Other.qml"), format!("Item {{\n{}}}\n", line(42)).as_bytes());
        put(&t.join("ours/a/picture.png"), &[0, 1, 2, 3]);
        let places = format!("x/a\t/usr/share/a\t{}\t{}\tall\tcore\n", t.join("copy/a").display(), t.join("ours/a").display());
        put(&t.join("places"), places.as_bytes());
        let go = |out: &str| recipes(&t.join("places"), &t.join(out), &t.join("cache")).expect("made");
        assert_eq!(go("one"), ExitCode::SUCCESS);
        assert_eq!(go("two"), ExitCode::SUCCESS);
        for f in ["recipes", "parts"] {
            assert_eq!(fs::read(t.join("one").join(f)).ok(), fs::read(t.join("two").join(f)).ok(), "{f}");
        }
        let r = read_recipes(&fs::read_to_string(t.join("one/recipes")).expect("read")).expect("readable");
        assert_eq!(r.places, [("x-a".into(), "/usr/share/a".into())]);
        assert_eq!(r.stock.len(), 1);
        let parts = fs::read(t.join("one/parts")).expect("parts");
        let theirs = theirs.as_bytes();
        let ours = &r.ours["x-a"];
        assert!(!ours.contains_key(Path::new("Same.qml")));
        for (path, want) in [("Page.qml", mine.as_bytes()), ("new/Other.qml", format!("Item {{\n{}}}\n", line(42)).as_bytes())] {
            let o = &ours[Path::new(path)];
            let made = rebuild(o.made_of.as_deref().expect("pieces"), |i| (i == 0).then_some(theirs), &parts).expect("made");
            assert_eq!(made, want, "{path}");
        }
        assert_eq!(ours[Path::new("Page.qml")].stands_for, Some(0));
        assert!(parts.len() < 60, "only our own words: {}", parts.len());
        assert!(ours[Path::new("picture.png")].made_of.is_none());
        // a long piece of ours that is in the phone's files although no piece of N bytes was taken from there
        put(&t.join("ours/a/picture.png"), &[theirs, &[0]].concat());
        assert_eq!(go("three"), ExitCode::FAILURE);
        fs::remove_dir_all(&t).expect("cleaned");
    }

    #[test]
    fn numbers_as_numpy_had_them() {
        let data: Vec<u8> = (0..100u8).map(|b| b.wrapping_mul(37)).collect();
        let h = hashes(&data);
        assert_eq!(h.len(), data.len() - CN + 1);
        for (p, x) in h.iter().enumerate() {
            let direct = data[p..p + CN].iter().fold(0u64, |h, &b| h.wrapping_mul(STEP).wrapping_add(b.into()));
            assert_eq!(*x, direct);
        }
        assert_eq!(squeezed(b"a \t\n b\x0b\x0cc  "), b"a b c ");
        assert_eq!(words(b"  a\x0bbc  d "), 6);
        assert_eq!(suffix("x.qml"), ".qml");
        assert_eq!((suffix("qmldir"), suffix(".hidden"), suffix("a.")), ("", "", ""));
    }

    #[test]
    fn clean_finds_a_copied_text() {
        let t = std::env::temp_dir().join(format!("sharan-clean-{}", std::process::id()));
        let text = "Every word of this sentence was written by the maker of the phone, long enough to count.\n";
        put(&t.join("stock-1/a.qml"), text.as_bytes());
        put(&t.join("stock-1/b.bin"), b"\0binary");
        put(&t.join("good.rpm/usr/x.qml"), b"Item { width: 100 }\n");
        put(&t.join("good.rpm/usr/share/sharan/recipes"), format!("{text}.").as_bytes());
        put(&t.join("good.rpm/usr/share/sharan-home/Own.qml"), format!("import QtQuick 2.0\n{}", &text[..60]).as_bytes());
        put(&t.join("bad.rpm/usr/y.qml"), format!("// {text}").as_bytes());
        put(&t.join("bad.rpm/usr/b.bin"), b"\0binary");
        let list = t.join("list.txt");
        assert_eq!(clean(&t, Some(&list), &[t.join("good.rpm")]).expect("looked"), ExitCode::SUCCESS);
        assert!(fs::read_to_string(&list).expect("listed").contains("good.rpm: usr/share/sharan-home/Own.qml: 1 piece(s)"));
        assert_eq!(clean(&t, None, &[t.join("bad.rpm")]).expect("looked"), ExitCode::FAILURE);
        fs::remove_dir_all(&t).expect("cleaned");
    }
}
