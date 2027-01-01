//! What crossed the ground of each world (`sim::tracks`), kept from one run of the game to the next: a file a world, by its name, in a folder beside the settings
//! (docs/rust-plan/26-tracks.md, T7). Read as one comes to a world; written, where something new was left, each half minute, as one goes to another, as the game closes.
//! A file of another making, or one cut short, is none; no folder (a picture, a timing, a browser): kept as long as one plays.
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use sim::tracks::{Tracks, WORLDS, Worlds};
use world::other_world::Which;

use crate::resume::named;

/// In `rust/`, beside `settings.json`; out of git.
const FOLDER: &str = "tracks";
const KIND: &str = "tracks";
/// How often what is new is written, s.
const OFTEN: f64 = 30.0;

#[derive(Default)]
pub(crate) struct Walked {
    worlds: Worlds<Which>,
    folder: Option<PathBuf>,
    /// The world one is on, how many were ever left there as it was last written, and how long ago, s.
    here: Option<(Which, u64, f64)>,
    /// The last writing, which a frame does not wait for.
    writes: Option<JoinHandle<()>>,
}
impl Walked {
    /// Where they are kept from now on: a folder of `root`'s.
    pub fn keeps(&mut self, root: &Path) {
        self.folder = Some(root.join(FOLDER));
        // (Whatever was read before there was a folder is read again.)
        self.here = None;
    }
    /// Nothing ever crossed the ground of any world: its files gone too.
    pub fn forgets(&mut self) {
        self.waited();
        (self.worlds, self.here) = (Worlds::default(), None);
        let Some(there) = self.folder.as_ref().and_then(|f| fs::read_dir(f).ok()) else { return };
        for file in there.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == KIND)) {
            let _ = fs::remove_file(file);
        }
    }
    pub fn on(&self, world: &Which) -> Option<&Tracks> {
        self.worlds.on(world)
    }
    pub fn of(&mut self, world: Which) -> &mut Tracks {
        self.worlds.of(world)
    }
    /// A beat on a world, s long. Whether what was left there another time was read now.
    pub fn beat(&mut self, world: Which, s: f64) -> bool {
        let mut came = false;
        if self.here.is_none_or(|h| h.0 != world) {
            self.writes();
            if self.worlds.on(&world).is_none()
                && let Some(file) = self.file(world)
                && let Some(there) = fs::read(file).ok().and_then(|b| Tracks::read(&b))
            {
                *self.worlds.of(world) = there;
                came = true;
            }
            self.here = Some((world, self.left(world), 0.0));
        }
        if let Some(h) = &mut self.here {
            h.2 += s;
            if h.2 > OFTEN {
                h.2 = 0.0;
                self.writes();
            }
        }
        came
    }
    fn left(&self, world: Which) -> u64 {
        self.worlds.on(&world).map_or(0, Tracks::left)
    }
    fn file(&self, world: Which) -> Option<PathBuf> {
        Some(self.folder.as_ref()?.join(format!("{}.{KIND}", named(world))))
    }
    /// The world's one is on, if something was left there since.
    fn writes(&mut self) {
        let Some((world, was, _)) = self.here else { return };
        let left = self.left(world);
        let (Some(file), Some(all)) = (self.file(world), self.worlds.on(&world).filter(|_| left != was)) else { return };
        let all = all.clone();
        self.waited();
        self.writes = std::thread::Builder::new().name("the tracks' file".into()).spawn(move || put(&file, &all)).ok();
        if let Some(h) = &mut self.here {
            h.1 = left;
        }
    }
    /// All of it on the disk.
    pub fn ends(&mut self) {
        self.writes();
        self.waited();
    }
    fn waited(&mut self) {
        if let Some(w) = self.writes.take() {
            let _ = w.join();
        }
    }
}
impl Drop for Walked {
    fn drop(&mut self) {
        self.ends();
    }
}

/// Written whole beside it, then put in its place; past so many worlds, those longest not written let go.
fn put(file: &Path, all: &Tracks) {
    let Some(folder) = file.parent() else { return };
    let new = file.with_extension("new");
    if let Err(e) = fs::create_dir_all(folder).and_then(|()| fs::write(&new, all.written())).and_then(|()| fs::rename(&new, file)) {
        eprintln!("{}: {e}", file.display());
        return;
    }
    let Ok(there) = fs::read_dir(folder) else { return };
    let mut files: Vec<_> = there.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == KIND)).collect();
    files.sort_by_key(|p| std::cmp::Reverse(fs::metadata(p).and_then(|m| m.modified()).ok()));
    for old in files.iter().skip(WORLDS) {
        let _ = fs::remove_file(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::tracks::{Track, What};

    fn print(k: u32) -> Track {
        let a = f64::from(k) * 1e-6;
        Track { way: [a.sin(), 0.0, a.cos()], to: [1.0, 0.0, 0.0], what: What::Left, press: 1.0, at: 1000.0, lasts: 40.0 }
    }
    fn folder(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("stargate-{name}-{}", std::process::id()));
        fs::create_dir_all(&f).expect("a folder");
        f
    }

    /// Left on a world, the game closed: there again, on that world alone, and there as one comes back to it; a file cut short is none.
    #[test]
    fn what_was_left_is_there_the_next_time() {
        let at = folder("walked");
        let (home, away) = (Which::gate(3000), Which::gate(12));
        let opened = || {
            let mut w = Walked::default();
            w.keeps(&at);
            w
        };
        {
            let mut w = opened();
            w.beat(home, 0.1);
            (0..5).for_each(|k| assert!(w.of(home).leave(print(k), 6e6)));
            w.beat(away, 0.1);
            assert_eq!((w.on(&home).map(Tracks::len), w.on(&away).map(Tracks::len)), (Some(5), None));
            w.of(away).leave(print(9), 6e6);
        }
        {
            let mut w = opened();
            w.beat(away, 0.1);
            w.beat(home, 0.1);
            assert_eq!((w.on(&home).map(Tracks::len), w.on(&away).map(Tracks::len)), (Some(5), Some(1)));
        }
        let file = at.join(FOLDER).join("3000.tracks");
        // (Begun again: none of it is left, nor written as it closes. The file is then put back, for what follows.)
        let kept = fs::read(&file).expect("a file");
        {
            let mut w = opened();
            w.beat(home, 0.1);
            w.forgets();
            assert!(w.on(&home).is_none() && !file.exists());
        }
        assert!(!file.exists());
        fs::write(&file, kept).expect("put back");
        let whole = fs::read(&file).expect("a file");
        fs::write(&file, &whole[..whole.len() - 3]).expect("cut");
        let mut w = opened();
        w.beat(home, 0.1);
        assert!(w.on(&home).is_none());
        drop(w);
        fs::remove_dir_all(&at).expect("its own folder");
    }
    /// What a world full of them costs, told: in a frame (copied for the file), beside it (written), as one comes back (read).
    #[test]
    #[ignore = "a timing: in a --timing turn"]
    fn what_a_full_world_costs() {
        let at = folder("walked-full");
        let mut all = Tracks::default();
        (0..sim::tracks::MOST as u32).for_each(|k| assert!(all.leave(print(k), 6e6)));
        let file = at.join("full.tracks");
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let copy = all.clone();
            let copied = ms(t);
            put(&file, &copy);
            let written = ms(t) - copied;
            let t = std::time::Instant::now();
            let bytes = fs::read(&file).expect("a file");
            assert_eq!(Tracks::read(&bytes).map(|t| t.len()), Some(all.len()));
            println!("{} prints, {} bytes: copied in {copied:.3} ms, written in {written:.2}, read in {:.2}", all.len(), bytes.len(), ms(t));
        }
        fs::remove_dir_all(&at).expect("its own folder");
    }
    /// So many worlds' files are kept, no more; with no folder, nothing is written.
    #[test]
    fn so_many_worlds_and_no_more() {
        let at = folder("walked-many");
        let mut w = Walked::default();
        w.keeps(&at);
        for seed in 1..=WORLDS as u32 + 3 {
            w.beat(Which::gate(seed), 0.1);
            w.of(Which::gate(seed)).leave(print(seed), 6e6);
        }
        drop(w);
        assert_eq!(fs::read_dir(at.join(FOLDER)).expect("a folder").count(), WORLDS);
        fs::remove_dir_all(&at).expect("its own folder");
    }
}
