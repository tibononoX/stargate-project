//! The launcher's folder at a player's, wherever they chose it: itself, and a folder a branch, `Live` and `Dev`, each a game of its own: a folder a release, what the
//! site told last, what is on its way, what the game keeps to load faster. The player's own files are in a folder of their own, `player` beside them unless they chose
//! another (`places.json`, which the game reads too), a folder a branch there as well.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::list::{Branch, File, Held, Told, held};
use crate::runs::FILES;
use crate::sums;

pub const GAME: &str = "Stargate Galaxy.exe";
pub const LAUNCHER: &str = "Stargate Galaxy Launcher.exe";
/// The same as the game's (desk/src/away.rs, `OWN`), in Windows' own folder for what is of this computer and this user alone.
pub const FOLDER: &str = "Stargate Galaxy";
const TOLD: &str = "release.json";
const PLACES: &str = "places.json";
/// A branch's save, among the player's own files (desk/src/away.rs, `SAVE`).
pub const SAVE: &str = "save";
/// The file a game that is open has to itself, in its player's folder (desk/src/away.rs, `alone`).
pub const OPEN: &str = "open.txt";
/// The launcher of before, which Windows lets no one delete while it runs; the one that comes.
pub const OLD: &str = "Stargate Galaxy Launcher.old.exe";
pub const NEXT: &str = "Stargate Galaxy Launcher.new.exe";
/// All that is ours in it, and may be moved and removed: never the player's own.
pub const OURS: [&str; 9] = [Branch::ALL_NAMES[0], Branch::ALL_NAMES[1], PLACES, LAUNCHER, "places.part", FILES[0], FILES[1], "runs.part", "sent.part"];

#[derive(Clone, Debug)]
pub struct Home(pub PathBuf);
/// A branch's own folder in it.
#[derive(Clone, Debug)]
pub struct Game {
    pub at: PathBuf,
    pub branch: Branch,
}
/// What is kept for both branches.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct Places {
    /// Where the player's own files are.
    saved: Option<PathBuf>,
    /// The one they play.
    branch: Branch,
    /// When the release this launcher came with was made: the two branches' would else take each other's place at every turn.
    launcher: i64,
}

/// The release that is here.
#[derive(Clone, Debug)]
pub struct Here {
    pub told: Told,
    pub held: Held,
    pub folder: PathBuf,
}
impl Here {
    pub fn game(&self) -> PathBuf {
        self.folder.join(GAME)
    }
    /// Whether it can be played: each of its files there, as long as it is to be.
    pub fn whole(&self) -> bool {
        self.held.is.parts.game.iter().all(|f| fs::metadata(self.folder.join(&f.path)).is_ok_and(|m| m.is_file() && m.len() == f.size))
    }
}

impl Home {
    pub fn usual() -> Option<Home> {
        std::env::var_os("LOCALAPPDATA").map(|l| Home(PathBuf::from(l).join(FOLDER)))
    }
    pub fn launcher(&self) -> PathBuf {
        self.0.join(LAUNCHER)
    }
    /// The launcher's own folder, for the one that is installed.
    pub fn of(own: &Path) -> Option<Home> {
        own.parent().filter(|d| d.join(PLACES).is_file()).map(|d| Home(d.into()))
    }
    /// Whether a launcher was put here.
    pub fn there(&self) -> bool {
        self.launcher().is_file() && self.0.join(PLACES).is_file()
    }
    /// Whether it may be used: nothing there yet, or nothing but ours and the player's.
    pub fn ours(&self) -> bool {
        let known = |n: &std::ffi::OsStr| OURS.iter().chain(&["player", OLD, NEXT]).any(|o| n.eq_ignore_ascii_case(o));
        self.there() || fs::read_dir(&self.0).map_or(true, |all| all.flatten().all(|e| known(&e.file_name())))
    }
    /// Where the player's own files are: where they chose, else in Windows' own folder for them.
    pub fn saved(&self) -> PathBuf {
        let chosen = self.places().saved.filter(|p| p.is_absolute());
        chosen.or_else(|| Home::usual().map(|h| h.0.join("player"))).unwrap_or_else(|| self.0.join("player"))
    }
    /// Whether the game of a branch is open, whoever opened it: it has that file of its player's folder to itself till it ends (desk: `away::alone`).
    pub fn playing(&self, branch: Branch) -> bool {
        let mut file = fs::OpenOptions::new();
        file.write(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut file, 0);
        file.open(self.saved().join(branch.name()).join(OPEN)).is_err_and(|e| e.raw_os_error() == Some(32))
    }
    /// Whether either is.
    pub fn played(&self) -> bool {
        Branch::ALL.iter().any(|b| self.playing(*b))
    }
    fn save(&self, branch: Branch) -> PathBuf {
        self.saved().join(branch.name()).join(SAVE)
    }
    /// Whether there is a game to go on with.
    pub fn has_save(&self, branch: Branch) -> bool {
        self.save(branch).is_dir()
    }
    /// The save erased: whole or not at all, for half of one is nobody's game.
    pub fn erases(&self, branch: Branch) -> io::Result<()> {
        if self.playing(branch) {
            return Err(io::Error::other("the game is open"));
        }
        let (save, gone) = (self.save(branch), self.saved().join(branch.name()).join("save.erased"));
        if gone.exists() {
            patient(|| fs::remove_dir_all(&gone))?;
        }
        patient(|| fs::rename(&save, &gone))?;
        patient(|| fs::remove_dir_all(&gone)).or(Ok(()))
    }
    /// They are there from now on.
    pub fn saves(&self, to: &Path) -> io::Result<()> {
        self.says(&Places { saved: Some(to.into()), ..self.places() })
    }
    fn places(&self) -> Places {
        fs::read(self.0.join(PLACES)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn says(&self, p: &Places) -> io::Result<()> {
        write_whole(&self.0.join(PLACES), &serde_json::to_vec(p).map_err(io::Error::other)?)
    }
    pub fn branch(&self) -> Branch {
        self.places().branch
    }
    pub fn plays(&self, branch: Branch) -> io::Result<()> {
        self.says(&Places { branch, ..self.places() })
    }
    /// When the newest release this launcher came with was made.
    pub fn launched(&self) -> i64 {
        self.places().launcher
    }
    pub fn launches(&self, made: i64) -> io::Result<()> {
        if made <= self.launched() { Ok(()) } else { self.says(&Places { launcher: made, ..self.places() }) }
    }
    pub fn game(&self, branch: Branch) -> Game {
        Game { at: self.0.join(branch.name()), branch }
    }
    /// All of ours let go of, the player's own left; the folder too if nothing else is in it.
    pub fn left(&self) -> bool {
        for name in OURS.iter().chain(&[OLD, NEXT]) {
            let at = self.0.join(name);
            if at.is_dir() {
                patient(|| fs::remove_dir_all(&at)).ok();
            } else if at.exists() {
                patient(|| fs::remove_file(&at)).ok();
            }
        }
        fs::remove_dir(&self.0).ok();
        !OURS.iter().any(|n| self.0.join(n).exists())
    }
}
impl Home {
    /// The same for good, asked again as long as `most` whatever refuses it; else what is still held, and why.
    pub fn cleared(&self, most: Duration) -> io::Result<()> {
        let end = Instant::now() + most;
        loop {
            let mut held = None;
            for at in OURS.iter().chain(&[OLD, NEXT]).map(|n| self.0.join(n)).filter(|a| a.exists()) {
                let done = if at.is_dir() { fs::remove_dir_all(&at) } else { fs::remove_file(&at) };
                held = done.err().filter(|_| at.exists()).map(|e| (first(&at), e)).or(held);
            }
            fs::remove_dir(&self.0).ok();
            match held {
                None => return Ok(()),
                Some((at, e)) if Instant::now() > end => return Err(io::Error::new(e.kind(), format!("{}: {e}", at.display()))),
                Some(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }
}
/// The first file left in it, however deep; itself if there is none.
fn first(at: &Path) -> PathBuf {
    let within = fs::read_dir(at).ok().and_then(|mut d| d.next()?.ok());
    within.map_or_else(|| at.into(), |e| first(&e.path()))
}
impl Game {
    pub fn coming(&self) -> PathBuf {
        self.at.join("coming")
    }
    pub fn games(&self) -> PathBuf {
        self.at.join("game")
    }
    pub fn folder(&self, number: u64) -> PathBuf {
        self.games().join(number.to_string())
    }

    /// The release taken last, whole or not (`Here::whole`).
    pub fn here(&self, key: &str) -> Option<Here> {
        let told: Told = serde_json::from_slice(&fs::read(self.at.join(TOLD)).ok()?).ok()?;
        let held = held(&told, self.branch, key).ok()?;
        let folder = self.folder(held.is.number);
        Some(Here { told, held, folder })
    }
    /// From now on this one is played: said only once all of it is there.
    pub fn turn_to(&self, told: &Told) -> io::Result<()> {
        write_whole(&self.at.join(TOLD), &serde_json::to_vec(told).map_err(io::Error::other)?)
    }
    /// The releases of before let go of, and what was on its way for them. One still played stays till the next time.
    pub fn sweep(&self, now: u64) {
        let all = fs::read_dir(self.games()).into_iter().flatten().flatten();
        for d in all.filter(|d| d.file_name() != *now.to_string()) {
            // (Its program first: held by a game that runs, all of it is left as it is.)
            let game = d.path().join(GAME);
            if !game.exists() || fs::remove_file(&game).is_ok() {
                fs::remove_dir_all(d.path()).ok();
            }
        }
        fs::remove_dir_all(self.coming()).ok();
    }
}

/// A file written whole or not at all: a power cut leaves the one before.
pub fn write_whole(to: &Path, what: &[u8]) -> io::Result<()> {
    let part = to.with_extension("part");
    let mut f = fs::File::create(&part)?;
    io::Write::write_all(&mut f, what)?;
    f.sync_all()?;
    drop(f);
    patient(|| fs::rename(&part, to))
}
/// Asked again for some seconds while Windows refuses: what was just written is still held by whoever looks through every new file (an antivirus), and can't
/// be renamed, written again nor deleted meanwhile.
pub fn patient<T>(does: impl Fn() -> io::Result<T>) -> io::Result<T> {
    // (Access denied; used by another; a folder whose files are not gone yet.)
    const HELD: [i32; 3] = [5, 32, 145];
    for k in 1..=30 {
        match does() {
            Err(e) if e.raw_os_error().is_some_and(|c| HELD.contains(&c)) => std::thread::sleep(Duration::from_millis(10 * k)),
            done => return done,
        }
    }
    does()
}
/// Whether that very file is there.
pub fn is(path: &Path, f: &File) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == f.size) && sums::of_file(path).is_ok_and(|s| s == f.sum)
}
