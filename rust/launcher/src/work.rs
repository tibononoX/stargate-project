//! What the launcher does, in a thread beside its window: installs itself, asks the site, brings what is new, starts the game, waits for its end.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use crate::brings::{self, Fault, Site, Way};
use crate::folders::{self, Which};
use crate::home::{Game, Here, Home, LAUNCHER, NEXT, OLD, patient};
use crate::list::{Branch, Held, Release, Version};
use crate::{marks, runs, sums};

/// How far it is, as the window shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum At {
    /// Asks the site what there is.
    #[default]
    Looking,
    /// Opened from where it was downloaded: not on this computer yet.
    New,
    /// What is new comes (`Way`).
    Coming,
    /// The game, or the player's own files, put in another folder (`Way`).
    Moving,
    Ready,
    Playing,
    /// Nothing to play, and why.
    Stuck(String),
}
/// A release as the window tells it: its version, when it was made, its changelog.
pub type Said = (String, i64, Vec<Version>);
/// What the window shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub at: At,
    /// Which of the two games it is about.
    pub branch: Branch,
    /// The release here, or the one that comes.
    pub release: Option<Said>,
    /// Another is out, told the same way: it comes if the player asks for it, the one here is played meanwhile.
    pub next: Option<Said>,
    /// A word beside: no network, a game that stopped.
    pub word: Option<String>,
    /// Where the game is, or will be; where the player's own files are.
    pub places: Option<[PathBuf; 2]>,
}
/// What the player asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// `desktop`: a shortcut there too. `places`: of the game, of the player's own files.
    Install { desktop: bool, branch: Branch, places: [PathBuf; 2] },
    /// The other game from now on: brought if it is not here, the one before left as it is.
    Turn(Branch),
    /// One of the two folders is another from now on.
    Move(Which, PathBuf),
    Look,
    /// What is out brought, the launcher's own first.
    Update,
    /// Of a seed: that world visited, the player's save left alone.
    Play(Option<u32>),
    /// Every file of the game looked at, and those that are wrong brought again.
    Mend,
}
/// What the window is told.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "a few told a second, one at a time: nothing gained by a box")]
pub enum Say {
    State(State),
    /// Nothing more to do: another launcher took over.
    Over,
}

/// Said where the game can never run: nothing more is asked of it then.
pub const UNABLE: &str = "The game needs a processor with AVX2: most of those made since 2013.";

pub struct Work {
    pub home: Home,
    pub site: Arc<dyn Site + Send>,
    pub key: String,
    /// This very program, and whether it is the one installed.
    pub own: PathBuf,
    /// Whether Windows is told of it (not in a try, in a folder of its own).
    pub marked: bool,
    /// The launcher this one was opened in place of already asked for this sum: never twice, or two would open each other without end.
    pub renewed: Option<String>,
    /// Opened in the middle of an update the player asked for: it goes on with it.
    pub updates: bool,
    /// What it was opened with, for the one that takes over: but its folder (`--home`), said anew.
    pub with: Vec<String>,
    pub way: Arc<Way>,
    pub able: bool,
    pub state: State,
}

impl Work {
    pub fn installed(&self) -> bool {
        alike(&self.own, &self.home.launcher())
    }
    fn say(&mut self, at: At, say: &dyn Fn(Say)) {
        self.state.at = at;
        say(Say::State(self.state.clone()));
    }
    fn of(&mut self, r: &Release) {
        self.state.release = Some(said(r));
    }

    fn game(&self) -> Game {
        self.home.game(self.state.branch)
    }

    pub fn run(mut self, asked: &Receiver<Do>, say: &dyn Fn(Say)) {
        if !self.able {
            return self.say(At::Stuck(UNABLE.into()), say);
        }
        self.state.branch = self.home.branch();
        // (Of a game the launcher was not there to see the end of, or with no network then.)
        self.sends();
        self.state.places = Some([self.home.0.clone(), self.home.saved()]);
        let first = if self.updates { Do::Update } else { Do::Look };
        let mut next = self.installed().then_some(first);
        if next.is_none() {
            self.say(At::New, say);
        }
        loop {
            let does = match next.take().map_or_else(|| asked.recv_timeout(HOUR), Ok) {
                Ok(does) => does,
                Err(RecvTimeoutError::Timeout) => {
                    self.glances(say);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            let over = match does {
                Do::Install { desktop, branch, places } => self.installs(desktop, branch, places, say),
                Do::Turn(branch) => self.turns(branch, say),
                Do::Move(which, to) => self.moves(which, &to, say),
                Do::Look => self.looks(false, say),
                Do::Update => self.looks(true, say),
                Do::Play(seed) => {
                    let over = self.plays(seed, say);
                    // (Pressed twice: the game that has just ended is not opened again.)
                    asked.try_iter().for_each(drop);
                    over
                }
                Do::Mend => self.mends(say),
            };
            if over || self.way.stop.load(Ordering::Relaxed) {
                return say(Say::Over);
            }
        }
    }

    /// Put in its own folder, Windows told; the one there opened, this one over.
    fn installs(&mut self, desktop: bool, branch: Branch, places: [PathBuf; 2], say: &dyn Fn(Say)) -> bool {
        self.home = Home(places[0].clone());
        (self.state.places, self.state.branch) = (Some(places.clone()), branch);
        let put = || -> Result<(), String> {
            let words = |e: io::Error| e.to_string();
            for d in &places {
                fs::create_dir_all(d).map_err(words)?;
            }
            self.home.saves(&places[1]).and_then(|()| self.home.plays(branch)).map_err(words)?;
            let next = self.home.0.join(NEXT);
            fs::copy(&self.own, &next).map_err(words)?;
            self.takes(&next).map_err(words)?;
            if self.marked {
                marks::set(&self.home, desktop)?;
            }
            self.opens(&self.home, &[AFTER.into()]).map_err(words)
        };
        match put() {
            Ok(()) => true,
            Err(e) => {
                self.state.word = Some(format!("It couldn't be installed: {e}"));
                self.say(At::New, say);
                false
            }
        }
    }
    /// The launcher of that folder opened, as this one was.
    pub fn opens(&self, home: &Home, more: &[String]) -> io::Result<()> {
        // (Windows told nothing: only a word can say its folder to it.)
        let place = (!self.marked).then(|| format!("--home={}", home.0.display()));
        Command::new(home.launcher()).args(&self.with).args(place).args(more).current_dir(&home.0).spawn().map(drop)
    }
    fn turns(&mut self, branch: Branch, say: &dyn Fn(Say)) -> bool {
        if let Err(e) = self.home.plays(branch) {
            self.state.word = Some(format!("This computer's disk: {e}"));
            self.say(self.state.at.clone(), say);
            return false;
        }
        (self.state.branch, self.state.release) = (branch, None);
        self.looks(false, say)
    }
    /// One of the two folders changed. The game's: the launcher is there too, so the new one is opened, and this one is over.
    fn moves(&mut self, which: Which, to: &Path, say: &dyn Fn(Say)) -> bool {
        self.state.word = None;
        self.say(At::Moving, say);
        let done = match which {
            _ if self.home.played() => Err(Fault::Disk("the game is open".into())),
            Which::Saved => folders::saved_to(&self.home, to, &self.way).map(Some),
            Which::Game => folders::game_to(&self.home, to, &self.way).and_then(|new| {
                let opened = if self.marked { marks::set(&new, marks::desktop()) } else { Ok(()) };
                let opened = opened.and_then(|()| self.opens(&new, &[format!("--left={}", self.home.0.display())]).map_err(|e| e.to_string()));
                opened.map(|()| None).map_err(|e| {
                    if self.marked {
                        marks::set(&self.home, marks::desktop()).ok();
                    }
                    new.left();
                    Fault::Disk(e)
                })
            }),
        };
        self.state.word = match done {
            Ok(None) => return true,
            Ok(said) => said,
            Err(Fault::Stopped) => return true,
            Err(Fault::Disk(e) | Fault::Wrong(e)) => Some(format!("Nothing was moved: {e}")),
            Err(Fault::Nobody | Fault::None) => None,
        };
        self.state.places = Some([self.home.0.clone(), self.home.saved()]);
        let playable = self.game().here(&self.key).is_some_and(|h| h.whole());
        let word = self.state.word.clone().unwrap_or_default();
        self.say(if playable { At::Ready } else { At::Stuck(word) }, say);
        false
    }
    /// The new launcher in the place of the one there, which may be this one, running: Windows lets it be renamed, not deleted.
    fn takes(&self, next: &Path) -> io::Result<()> {
        let (to, old) = (self.home.launcher(), self.home.0.join(OLD));
        fs::remove_file(&old).ok();
        if to.exists() {
            patient(|| fs::rename(&to, &old))?;
        }
        patient(|| fs::rename(next, &to)).inspect_err(|_| _ = patient(|| fs::rename(&old, &to)))
    }

    /// What the site has. Nothing here yet, it comes; another than the one here is told, and comes if the player asked for it (`update`).
    fn looks(&mut self, update: bool, say: &dyn Fn(Say)) -> bool {
        (self.state.word, self.state.next) = (None, None);
        for left in [OLD, NEXT] {
            fs::remove_file(self.home.0.join(left)).ok();
        }
        let game = self.game();
        let here = game.here(&self.key);
        if let Some(h) = &here {
            self.of(&h.held.is);
        }
        self.say(At::Looking, say);
        let new = brings::asked(self.site.as_ref(), game.branch, &self.key, here.as_ref().map_or(0, |h| h.held.ordered));
        let fault = match new {
            Ok((told, held)) => {
                let other = here.as_ref().filter(|h| h.held.is != held.is);
                if let Some(h) = other.filter(|_| !update) {
                    self.offers(h, &held.is, say);
                    return false;
                }
                if self.renews(&held, say) {
                    return true;
                }
                if here.as_ref().is_some_and(|h| h.whole() && h.held.is == held.is) {
                    // (The order may be a newer one, of the same release: kept, so that none older is ever taken.)
                    game.turn_to(&told).ok();
                    game.sweep(held.is.number);
                    self.say(At::Ready, say);
                    return false;
                }
                self.of(&held.is);
                self.say(At::Coming, say);
                let was: Vec<Here> = Branch::ALL.iter().filter_map(|b| self.home.game(*b).here(&self.key)).collect();
                match brings::bring(self.site.as_ref(), &game, &told, &held, &was, &self.way, marks::free(&self.home.0)) {
                    Ok(()) => {
                        self.say(At::Ready, say);
                        return false;
                    }
                    Err(e) => {
                        self.state.next = other.map(|_| said(&held.is));
                        e
                    }
                }
            }
            Err(e) => e,
        };
        self.fails(&fault, here.as_ref(), say);
        false
    }
    /// The player's to choose: the one here stays, what it lacks brought again, and `out` is told.
    fn offers(&mut self, here: &Here, out: &Release, say: &dyn Fn(Say)) {
        self.state.next = Some(said(out));
        if !here.whole() {
            self.say(At::Coming, say);
            let (game, was) = (self.game(), [here.clone()]);
            match brings::bring(self.site.as_ref(), &game, &here.told, &here.held, &was, &self.way, marks::free(&self.home.0)) {
                Ok(()) => {}
                // (The site keeps the last two alone.)
                Err(Fault::None) => return self.say(At::Stuck("Files of the game are gone, and the site has them no more: update to play".into()), say),
                Err(e) => return self.fails(&e, None, say),
            }
        }
        self.say(At::Ready, say);
    }
    /// Asked now and then while the launcher stays open: another is out, or nothing is said.
    pub fn glances(&mut self, say: &dyn Fn(Say)) {
        let game = self.game();
        let Some(here) = game.here(&self.key).filter(|_| self.state.at == At::Ready) else { return };
        let Ok((_, held)) = brings::asked(self.site.as_ref(), game.branch, &self.key, here.held.ordered) else { return };
        let next = (held.is != here.held.is).then(|| said(&held.is));
        if next != self.state.next {
            self.state.next = next;
            self.say(At::Ready, say);
        }
    }
    /// The one here is played on, if it is whole; and why there is none newer.
    fn fails(&mut self, fault: &Fault, here: Option<&Here>, say: &dyn Fn(Say)) {
        let playable = here.filter(|h| h.whole());
        let words = match fault {
            Fault::Nobody if playable.is_some() => "The site can't be reached: this is the last version that came".to_string(),
            Fault::Nobody => "The site can't be reached. Is this computer online?".into(),
            Fault::None => format!("There is no {} version to download yet", self.state.branch.name()),
            Fault::Wrong(e) => format!("Nothing was changed. What the site gave was refused: {e}"),
            Fault::Disk(e) => format!("This computer's disk: {e}"),
            Fault::Stopped => String::new(),
        };
        if let Some(h) = playable {
            self.of(&h.held.is);
            self.state.word = Some(words);
            self.say(At::Ready, say);
        } else {
            self.say(At::Stuck(words), say);
        }
    }

    /// The launcher itself brought up to date first, whatever the game's (never by one made before its own, of the other branch): the new one is opened and goes on with the update, this one is over. It couldn't be: this one goes on.
    fn renews(&mut self, held: &Held, say: &dyn Fn(Say)) -> bool {
        let Some(f) = held.is.parts.launcher.iter().find(|f| f.path == LAUNCHER) else { return false };
        if sums::of_file(&self.own).is_ok_and(|s| s == f.sum) {
            self.home.launches(held.is.at).ok();
            return false;
        }
        if self.renewed.as_ref() == Some(&f.sum) || held.is.at <= self.home.launched() {
            return false;
        }
        self.way.of.store(f.packed.size, Ordering::Relaxed);
        self.way.came.store(0, Ordering::Relaxed);
        self.say(At::Coming, say);
        let coming = self.game().coming();
        let (next, packed) = (self.home.0.join(NEXT), coming.join(&f.packed.sum));
        let done = || -> Result<(), Fault> {
            fs::create_dir_all(&coming)?;
            brings::came(self.site.as_ref(), self.state.branch, f, &packed, &self.way)?;
            brings::unpacked(&packed, &next, f)?;
            self.takes(&next)?;
            if let Err(e) = self.opens(&self.home, &[format!("--renewed={}", f.sum), UPDATE.into()]) {
                let (to, old) = (self.home.launcher(), self.home.0.join(OLD));
                fs::remove_file(&to).ok();
                patient(|| fs::rename(&old, &to))?;
                return Err(e.into());
            }
            Ok(())
        };
        done().is_ok()
    }

    fn mends(&mut self, say: &dyn Fn(Say)) -> bool {
        self.say(At::Looking, say);
        let wrong = self.game().here(&self.key).map_or(0, |h| brings::mended(&h));
        let over = self.looks(false, say);
        if self.state.at == At::Ready && self.state.word.is_none() {
            self.state.word = Some(match wrong {
                0 => "Every file of the game is as it should be".into(),
                1 => "One file was wrong, and was brought again".into(),
                n => format!("{n} files were wrong, and were brought again"),
            });
            self.say(At::Ready, say);
        }
        over
    }

    /// The runs sent, by this very program opened with no window: neither the player nor the launcher's own end waits for it.
    pub fn sends(&self) {
        if self.installed() && runs::due(&self.home) {
            self.opens(&self.home, &[SEND.into()]).ok();
        }
    }
    fn plays(&mut self, seed: Option<u32>, say: &dyn Fn(Say)) -> bool {
        self.state.word = None;
        if self.home.playing(self.state.branch) {
            self.state.word = Some("The game is open already".into());
            self.say(At::Ready, say);
            return false;
        }
        let Some(here) = self.game().here(&self.key).filter(Here::whole) else {
            let over = self.looks(false, say);
            if self.state.at == At::Ready && self.state.word.is_none() {
                self.state.word = Some("A file of the game was gone, and was brought again. If it goes once more, an antivirus may be taking it".into());
                self.say(At::Ready, say);
            }
            return over;
        };
        // (Its disk taken away: the game would begin anew elsewhere, as if all was lost.)
        let saved = self.home.saved().join(self.state.branch.name());
        if fs::create_dir_all(&saved).is_err() {
            self.state.word = Some(format!("The folder of your files can't be reached: {}", saved.display()));
            self.say(At::Ready, say);
            return false;
        }
        let from = runs::now();
        let began = Command::new(here.game()).args(seed.map(visit).into_iter().flatten()).current_dir(&here.folder).spawn();
        let ended = began.and_then(|mut game| {
            self.say(At::Playing, say);
            game.wait()
        });
        if let Ok(how) = &ended {
            runs::ended(&self.home, self.state.branch, from, how.code());
            self.sends();
        }
        self.state.word = match ended {
            // (Back on the launcher, as the owner has it, 2026-12-31; and told of what came out while they played.)
            Ok(how) if how.success() => return self.looks(false, say),
            Ok(_) => Some("The game stopped by a fault. What it knew is kept beside your settings".into()),
            Err(e) => Some(format!("The game couldn't be started: {e}")),
        };
        self.say(At::Ready, say);
        false
    }
}

/// How long the launcher stays open before it asks again what is out.
const HOUR: Duration = Duration::from_secs(3600);
/// Said to the launcher that takes over in the middle of an update.
pub const UPDATE: &str = "--update";
fn said(r: &Release) -> Said {
    let alone = || vec![Version { version: r.version.clone(), at: r.at, news: r.news.clone() }];
    (r.version.clone(), r.at, if r.log.is_empty() { alone() } else { r.log.clone() })
}

/// What the game is told to begin at the gate of that world, its player's save neither read nor written (desk/src/told.rs).
pub fn visit(seed: u32) -> [String; 2] {
    [format!("--world={seed}"), "--visit".into()]
}

/// A game that can be picked: what the site has of it, or what is here where it doesn't answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub branch: Branch,
    pub version: String,
    pub made: i64,
}
pub fn offered(site: &dyn Site, home: &Home, key: &str) -> Vec<Offer> {
    let of = |branch| {
        let here = || home.game(branch).here(key).filter(Here::whole).map(|h| h.held);
        let is = brings::asked(site, branch, key, 0).ok().map(|(_, h)| h).or_else(here)?.is;
        Some(Offer { branch, version: is.version, made: is.at })
    };
    Branch::ALL.into_iter().filter_map(of).collect()
}
/// The same file, by its place.
fn alike(a: &Path, b: &Path) -> bool {
    fs::canonicalize(a).ok().zip(fs::canonicalize(b).ok()).is_some_and(|(a, b)| a == b)
}

/// How long what is still held is asked for again as all is removed.
pub const HELD: Duration = Duration::from_secs(30);
/// All of it taken off this computer but the player's own folder; this very program is put out of the way first, for Windows deletes none that runs.
pub fn removed(home: &Home, marked: bool) -> io::Result<()> {
    let away = std::env::temp_dir().join(format!("stargate-galaxy-removed-{}.exe", std::process::id()));
    let here = fs::rename(home.launcher(), &away).is_ok();
    if !here {
        // (On another disk: a copy of it there does it all, once this one has closed.)
        let old = home.0.join(OLD);
        patient(|| fs::rename(home.launcher(), &old))?;
        fs::copy(&old, &away)?;
        Command::new(&away).arg(format!("--gone={}", home.0.display())).current_dir(std::env::temp_dir()).spawn()?;
    }
    if marked {
        marks::unset();
    }
    if here { home.cleared(HELD) } else { Ok(()) }
}
/// Said to the one opened by one that closes.
pub const AFTER: &str = "--after";
/// Said to one opened to send the player's runs, and no more than that.
pub const SEND: &str = "--send";
/// One launcher at a time: held as long as this is. `wait`: the one before it is just closing.
pub fn alone(home: &Home, wait: bool) -> Option<fs::File> {
    held(home, "launcher", wait)
}
/// One at a time of what that names, of one folder.
pub fn held(home: &Home, what: &str, wait: bool) -> Option<fs::File> {
    let dir = std::env::temp_dir();
    let name = sums::of(home.0.to_string_lossy().to_lowercase().as_bytes());
    let f = fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(format!("stargate-{what}-{}.lock", &name[..12]))).ok()?;
    for _ in 0..if wait { 50 } else { 3 } {
        if f.try_lock().is_ok() {
            return Some(f);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}
