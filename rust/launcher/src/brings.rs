//! A release brought here: what is here already taken from the one before, the rest downloaded, each file looked at before it is taken; the game turned to
//! it only once all of it is there. Cut at any point, the one before is still whole, and what had come is not asked for again.
use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use flate2::read::GzDecoder;

use crate::home::{Game, Here, is, patient};
use crate::list::{Branch, File, Held, LONGEST, Told, held};
use crate::sums::Sum;

/// Whoever has the releases: the site, or a test's own.
pub trait Site: Sync {
    /// What the site has now of a branch, at most `most` bytes of it.
    fn now(&self, branch: Branch, most: usize) -> Result<Vec<u8>, Fault>;
    /// A file by its sum, from so many bytes on, given to `take` piece by piece. Whether it did begin there: else from its beginning, said to `take` first.
    fn file(&self, branch: Branch, sum: &str, from: u64, take: &mut dyn FnMut(Piece) -> io::Result<()>) -> Result<(), Fault>;
}
pub enum Piece<'a> {
    /// What comes begins at the beginning, whatever was asked for.
    Anew,
    Of(&'a [u8]),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// Nobody answers: no network, or the site is down.
    Nobody,
    /// The site has no release.
    None,
    /// What was given is not what it should be.
    Wrong(String),
    /// This computer's disk: no room, or a file that can't be written.
    Disk(String),
    /// Stopped, as the launcher is closed.
    Stopped,
}
impl From<io::Error> for Fault {
    fn from(e: io::Error) -> Fault {
        Fault::Disk(e.to_string())
    }
}

/// How far it is, told as it goes: bytes that came of those to come.
#[derive(Default)]
pub struct Way {
    pub came: AtomicU64,
    pub of: AtomicU64,
    pub stop: AtomicBool,
    /// Asks again at once, in place of a second later, then two: for the tests.
    pub hurried: bool,
}

/// How many files come at once.
const AT_ONCE: usize = 4;
/// How often one is asked for again.
const AGAIN: u32 = 4;

/// What the site has now, if it holds and is no older than what was taken here.
pub fn asked(site: &dyn Site, branch: Branch, key: &str, last: i64) -> Result<(Told, Held), Fault> {
    let bytes = site.now(branch, LONGEST)?;
    let told: Told = serde_json::from_slice(&bytes).map_err(|_| Fault::Wrong("its answer is no list of a release".into()))?;
    let h = held(&told, branch, key).map_err(Fault::Wrong)?;
    // (An old one given again by somebody else, for a fault it had: never gone back to.)
    if h.ordered < last { Err(Fault::Wrong("it is older than the one here".into())) } else { Ok((told, h)) }
}

/// Brings it whole into its folder. `was`: what is here already, of either branch. `room`: how much is free on the disk.
pub fn bring(site: &dyn Site, game: &Game, told: &Told, h: &Held, was: &[Here], way: &Way, room: Option<u64>) -> Result<(), Fault> {
    let (part, coming) = (game.games().join(format!("{}.part", h.is.number)), game.coming());
    fs::create_dir_all(&part)?;
    fs::create_dir_all(&coming)?;
    // What is there of an earlier try, then what the one before has the same, or the other branch's.
    let mut lacks: Vec<&File> = Vec::new();
    for f in &h.is.parts.game {
        let to = part.join(&f.path);
        if is(&to, f) || was.iter().any(|w| w.held.is.parts.game.iter().filter(|o| o.sum == f.sum).any(|o| same(&w.folder.join(&o.path), &to, f))) {
            continue;
        }
        lacks.push(f);
    }
    // (Two files alike are one, asked for once.)
    let mut packs: Vec<&File> = Vec::new();
    for f in &lacks {
        if !packs.iter().any(|p| p.packed.sum == f.packed.sum) {
            packs.push(f);
        }
    }
    let there = |f: &File| fs::metadata(coming.join(&f.packed.sum)).map_or(0, |m| m.len().min(f.packed.size));
    way.of.store(packs.iter().map(|f| f.packed.size).sum(), Ordering::Relaxed);
    way.came.store(packs.iter().map(|f| there(f)).sum(), Ordering::Relaxed);
    let needs: u64 = packs.iter().map(|f| f.packed.size - there(f)).sum::<u64>() + lacks.iter().map(|f| f.size).sum::<u64>();
    // (And as much again as a small world's own files take.)
    if let Some(room) = room.filter(|r| *r < needs + (200 << 20)) {
        return Err(Fault::Disk(format!("it needs {} MB, {} MB are free", (needs >> 20) + 200, room >> 20)));
    }
    let left = Mutex::new(packs.iter().rev().copied().collect::<Vec<_>>());
    let wrong: Mutex<Option<Fault>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..AT_ONCE.min(packs.len()) {
            s.spawn(|| {
                loop {
                    let ended = way.stop.load(Ordering::Relaxed) || lock(&wrong).is_some();
                    let Some(f) = (if ended { None } else { lock(&left).pop() }) else { return };
                    if let Err(e) = came(site, game.branch, f, &coming.join(&f.packed.sum), way) {
                        lock(&wrong).get_or_insert(e);
                    }
                }
            });
        }
    });
    if way.stop.load(Ordering::Relaxed) {
        return Err(Fault::Stopped);
    }
    if let Some(e) = lock(&wrong).take() {
        return Err(e);
    }
    for f in lacks {
        unpacked(&coming.join(&f.packed.sum), &part.join(&f.path), f)?;
    }
    let folder = game.folder(h.is.number);
    // (Its number was here, not whole: a file of it was taken away. What was whole is in the new one.)
    if folder.exists() {
        patient(|| fs::remove_dir_all(&folder))?;
    }
    patient(|| fs::rename(&part, &folder))?;
    game.turn_to(told)?;
    game.sweep(h.is.number);
    Ok(())
}
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A file of the release before, that this one has the same: the same on the disk, told apart by nothing; copied where the disk can't.
fn same(from: &Path, to: &Path, f: &File) -> bool {
    if !is(from, f) {
        return false;
    }
    to.parent().is_some_and(|d| fs::create_dir_all(d).is_ok()) && {
        fs::remove_file(to).ok();
        fs::hard_link(from, to).is_ok() || fs::copy(from, to).is_ok()
    }
}

/// A file as it is packed, whole and looked at: from where it was cut, a few times over.
pub fn came(site: &dyn Site, branch: Branch, f: &File, to: &Path, way: &Way) -> Result<(), Fault> {
    let mut again = 0;
    loop {
        match once(site, branch, f, to, way) {
            Ok(()) => return Ok(()),
            Err(e @ (Fault::Disk(_) | Fault::Stopped)) => return Err(e),
            Err(e) if again == AGAIN => return Err(e),
            Err(_) => {
                again += 1;
                for _ in 0..5 * again {
                    if way.stop.load(Ordering::Relaxed) {
                        return Err(Fault::Stopped);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(if way.hurried { 1 } else { 200 }));
                }
            }
        }
    }
}
fn once(site: &dyn Site, branch: Branch, f: &File, to: &Path, way: &Way) -> Result<(), Fault> {
    let (all, came) = (f.packed.size, &way.came);
    let mut sum = Sum::new();
    let mut has = 0;
    if let Ok(mut old) = fs::File::open(to) {
        has = io::copy(&mut old, &mut sum)?;
        if has > all {
            came.fetch_sub(all, Ordering::Relaxed);
            fs::remove_file(to)?;
            (sum, has) = (Sum::new(), 0);
        }
    }
    if has < all {
        let mut long = false;
        // (Not `append`: Windows lets no one shorten a file opened so.)
        let mut file = patient(|| fs::OpenOptions::new().create(true).truncate(false).write(true).open(to))?;
        file.seek(SeekFrom::End(0))?;
        let asked = site.file(branch, &f.packed.sum, has, &mut |piece| match piece {
            Piece::Anew => {
                came.fetch_sub(has, Ordering::Relaxed);
                (sum, has) = (Sum::new(), 0);
                file.set_len(0)?;
                file.rewind()
            }
            Piece::Of(bytes) => {
                if way.stop.load(Ordering::Relaxed) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                if has + bytes.len() as u64 > all {
                    long = true;
                    return Err(io::ErrorKind::InvalidData.into());
                }
                file.write_all(bytes)?;
                sum.write_all(bytes)?;
                has += bytes.len() as u64;
                came.fetch_add(bytes.len() as u64, Ordering::Relaxed);
                Ok(())
            }
        });
        if way.stop.load(Ordering::Relaxed) {
            return Err(Fault::Stopped);
        }
        if long {
            came.fetch_sub(has, Ordering::Relaxed);
            fs::remove_file(to)?;
            return Err(Fault::Wrong(format!("{} came longer than it is", f.path)));
        }
        asked?;
        if has < all {
            // (Cut: what came is kept, and the next try goes on from there.)
            return Err(Fault::Nobody);
        }
    }
    if sum.done() != f.packed.sum {
        came.fetch_sub(all, Ordering::Relaxed);
        fs::remove_file(to)?;
        return Err(Fault::Wrong(format!("{} was changed on the way", f.path)));
    }
    Ok(())
}

/// Unpacked into its place, never more of it than its list says, and looked at.
pub fn unpacked(from: &Path, to: &Path, f: &File) -> Result<(), Fault> {
    if let Some(d) = to.parent() {
        fs::create_dir_all(d)?;
    }
    let packed = io::BufReader::new(fs::File::open(from)?);
    let mut raw: Box<dyn Read> = if f.packed.how == "gzip" { Box::new(GzDecoder::new(packed)) } else { Box::new(packed) };
    // (Never written into a file another release has too: a new one in its place.)
    fs::remove_file(to).ok();
    let mut out = patient(|| fs::File::create(to))?;
    let mut sum = Sum::new();
    let (mut all, mut piece) = (0u64, vec![0; 1 << 16]);
    let changed = || Fault::Wrong(format!("{} is not what its list says", f.path));
    loop {
        let n = raw.read(&mut piece).map_err(|_| changed())?;
        if n == 0 {
            break;
        }
        all += n as u64;
        if all > f.size {
            break;
        }
        out.write_all(&piece[..n])?;
        sum.write_all(&piece[..n])?;
    }
    if all != f.size || sum.done() != f.sum {
        drop(out);
        fs::remove_file(to).ok();
        return Err(changed());
    }
    out.sync_all()?;
    Ok(())
}
/// The game's files looked at one by one, and those changed or gone let go of: what is asked for again brings them back.
pub fn mended(here: &Here) -> usize {
    let wrong: Vec<&File> = here.held.is.parts.game.iter().filter(|f| !is(&here.folder.join(&f.path), f)).collect();
    wrong.iter().for_each(|f| _ = fs::remove_file(here.folder.join(&f.path)));
    wrong.len()
}
