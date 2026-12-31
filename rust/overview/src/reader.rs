//! The reader: a thread that looks at what is kept, by slow beats, and sends what is shown when it has changed. Between two looks it sleeps; with
//! the window unseen it looks once a minute, for its title alone.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::clock::{Clock, MINUTE, now};
use crate::read::docs::{self, Budget, Bug, Later};
use crate::read::friends;
use crate::read::git::Trunk;
use crate::read::issues::Issue;
use crate::read::joined;
use crate::read::logs::Log;
use crate::read::machine::{self, Machine};
use crate::read::pictured::{self, Sent};
use crate::read::place::Place;
use crate::read::mine;
use crate::read::players;
use crate::read::sessions::Session;
use crate::read::told::Told;
use crate::read::tokens::Tokens;
use crate::read::{Come, mark};
use crate::read::turns::Turns;
use crate::read::{git, issues, logs, runs, sessions, swept, told, tokens, turns, written};
use crate::opens;
use crate::view::runs::Span;
use crate::view::{Names, Read, View, branches, view};

/// How often it looks, ms: whether the window is seen, with the turns and what was told; the sessions; git; the computer; all, unseen.
const BEAT: i64 = 2000;
const SESSIONS: i64 = 4000;
const GIT: i64 = 6000;
const MACHINE: i64 = 30_000;
const UNSEEN: i64 = 60_000;
/// How often the runs that are over are kept while their page is not shown, and how long after the start first, ms.
const KEEP: i64 = 30 * MINUTE;
/// How long a window that takes another's place waits for git, ms: that one is shown meanwhile. Then it shows itself without what git says, which comes at a later look.
const PATIENCE: i64 = 20_000;
/// How soon it looks again while not all has come, ms.
const SOON: i64 = 250;
/// How often it asks whether something came that is to be shown at once, ms: a file's date, the laptop's line.
const NEWS: i64 = 400;
/// How often the words are made again with nothing new read: a time in them may have moved.
const WORDS: i64 = 10_000;

/// What is looked at only while its page is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Want {
    /// How many of the branches' folders each look asks git of the files being written in.
    pub folders: usize,
    /// The game's runs, those of a time.
    pub runs: Option<Span>,
    /// With them, the friends' own, asked of the site.
    pub players: bool,
    /// The turns looked back on, over a time.
    pub turns: Option<Span>,
    /// The tokens, over a time.
    pub tokens: Option<Span>,
}

/// What asks git, in a thread of its own: git comes after everything else that runs, so a build holds it up for seconds, and the rest never waits for it.
#[derive(Default)]
struct Beside<T> {
    /// (Empty while it asks.)
    kept: T,
    asks: Option<JoinHandle<T>>,
}
impl<T: Default + Send + 'static> Beside<T> {
    /// Asks, unless it still does.
    fn ask(&mut self, does: impl FnOnce(&mut T) + Send + 'static) {
        if self.asks.is_none() {
            let mut kept = std::mem::take(&mut self.kept);
            self.asks = Some(std::thread::spawn(move || {
                does(&mut kept);
                kept
            }));
        }
    }
    fn free(&self) -> bool {
        self.asks.is_none()
    }
    /// Waits for what it asks, till `most` ms have gone.
    fn wait(&self, most: i64) {
        let from = now();
        while self.asks.as_ref().is_some_and(|a| !a.is_finished()) && now() - from < most {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    /// What it was told, once it has been; `waits`: however long it takes.
    fn told(&mut self, waits: bool) -> Option<&T> {
        let done = self.asks.take_if(|a| waits || a.is_finished())?;
        self.kept = done.join().unwrap_or_default();
        Some(&self.kept)
    }
}

/// Everything read, each kept until its own next look.
#[derive(Default)]
pub struct Reader {
    /// Git is not waited for: what it says comes at a later look.
    beside: bool,
    /// Its first look is waited for, all of it, for a while; else the turns are told before the rest is read.
    patient: bool,
    come: Come,
    want: Want,
    written: (Beside<written::Reading>, BTreeMap<PathBuf, Vec<String>>),
    clock: Clock,
    looked: [i64; 3],
    /// When the words were last made.
    said: i64,
    turns: (turns::Reading, Turns),
    /// The sessions' titles as last written for the laptop.
    titles: BTreeMap<String, String>,
    sessions: (sessions::Reading, Vec<Session>),
    git: (Beside<git::Reading>, Trunk),
    told: (told::Reading, Told),
    tokens: (tokens::Reading, Tokens),
    /// The sessions' pictures: made small beside the rest, a large one takes a while.
    pictured: (Beside<pictured::Reading>, Arc<Vec<Sent>>),
    issues: (issues::Reading, Vec<Issue>),
    logs: (logs::Reading, Vec<Log>),
    /// The game's runs, and when their folders were last looked through.
    runs: (runs::Reading, Vec<std::sync::Arc<runs::Run>>, i64),
    /// The friends' own, and when the site was last asked for them.
    players: (players::Reading, i64),
    /// The last game of the release played here.
    mine: Option<mine::Played>,
    bugs: Vec<Bug>,
    later: Vec<Later>,
    budgets: Vec<Budget>,
    machine: Machine,
    web: friends::Telling,
}

/// Takes what was read in the place of what it was; whether it differs.
fn taken<T: PartialEq>(old: &mut T, new: T) -> bool {
    let differs = *old != new;
    if differs {
        *old = new;
    }
    differs
}

impl Reader {
    /// What is wanted from now on: said at the next look, whether anything new was read or not.
    pub fn ask(&mut self, want: Want) {
        (self.want, self.said) = (want, 0);
    }
    /// What is shown, now; none, with nothing new read and no time to say again.
    pub fn look(&mut self, place: &Place, now: i64) -> Option<View> {
        let first = self.come == Come::Nothing;
        if first && self.beside && !self.patient {
            return Some(self.begin(place, now));
        }
        // (A little early rather than a whole beat late.)
        let mut due = |k: usize, every: i64| {
            let due = now - self.looked[k] > every - BEAT / 2;
            if due {
                self.looked[k] = now;
            }
            due
        };
        let (people, git, machine) = (due(0, SESSIONS), due(1, GIT), due(2, MACHINE));
        let mut new = taken(&mut self.turns.1, self.turns.0.read(&place.turns, now));
        if git {
            let repo = place.repo.clone();
            self.git.0.ask(move |g| {
                g.read(&repo);
            });
        }
        if first && self.beside {
            self.git.0.wait(PATIENCE);
        }
        let told = self.git.0.told(!self.beside).map(git::Reading::trunk);
        let come = if told.is_some() { Come::All } else { self.come.max(Come::Own) };
        new |= taken(&mut self.come, come);
        if let Some(trunk) = told.filter(|t| **t != self.git.1).cloned() {
            (self.bugs, self.later, self.budgets) = (docs::bugs(&trunk.bugs), docs::later(&trunk.later), docs::budgets(&trunk.budgets));
            self.git.1 = trunk;
            new = true;
        }
        if people {
            // (After git: the docs name some that nothing else tells to be the Rust game's.)
            let named = self.git.1.hands.iter().map(|h| sessions::slug(&h.who));
            let names: Vec<String> = self.turns.1.names.iter().cloned().chain(named).collect();
            new |= taken(&mut self.sessions.1, self.sessions.0.read(place, &names, now));
        }
        if machine {
            self.clock = machine::clock();
            let read = Machine { cleared: swept::since(&place.turns, self.clock.midnight(now)), ..machine::read(&self.machine, ['C', 'F']) };
            new |= taken(&mut self.machine, read);
            new |= taken(&mut self.logs.1, self.logs.0.read(&place.repo)) | taken(&mut self.mine, place.game.as_deref().and_then(mine::last));
        }
        new |= taken(&mut self.issues.1, self.issues.0.read(&place.issues));
        if self.runs.2 == 0 && self.want.runs.is_none() {
            self.runs.2 = now - KEEP + MINUTE;
        }
        let again = now - self.runs.2 >= if self.want.runs.is_some() { MACHINE } else { KEEP };
        if again {
            self.runs.2 = now;
        }
        if again || self.want.runs.is_some() {
            new |= taken(&mut self.runs.1, self.runs.0.read(&place.repo, &place.runs, again, now).to_vec());
        }
        new |= self.friends(place, now);
        if self.want.folders > 0 {
            let (trees, most) = (branches::looked(&self.git.1, &self.sessions.1, now), self.want.folders);
            self.written.0.ask(move |w| w.read(&trees, now, most));
        }
        if let Some(w) = self.written.0.told(!self.beside) {
            new |= taken(&mut self.written.1, w.files().clone());
        }
        let told = self.told.0.read(&place.told);
        if *told != self.told.1 {
            self.told.1 = told.clone();
            new = true;
        }
        if people {
            let read = self.tokens.0.read(place, &self.sessions.0.titles, now);
            if *read != self.tokens.1 {
                self.tokens.1 = read.clone();
                new = true;
            }
        }
        new |= self.pictures(place, people);
        if !new && now - self.said < WORDS {
            return None;
        }
        self.said = now;
        let seen = View { come: self.come, ..view(&self.read(), self.clock, now) };
        if self.beside && !self.sessions.1.is_empty() {
            let titles = crate::view::titles(&self.read());
            if titles != self.titles && crate::read::laptop::names(&place.turns, &titles).is_ok() {
                self.titles = titles;
            }
        }
        // (A session favoured by its kind is new, or named anew: the turns' script knows its name alone. By the window alone, never by a picture of it.)
        if self.beside && seen.favour != self.turns.1.favour {
            turns::favour(&place.turns, &seen.favour).ok();
        }
        let first = if self.beside && self.told.1.order.is_empty() { crate::view::order::first(&self.read(), now) } else { Vec::new() };
        if !first.is_empty() {
            crate::read::told::rank(&place.told, &first).ok();
        }
        if let Some(pace) = seen.week.as_ref().and_then(|w| w.pace.clone()).filter(|p| self.beside && self.turns.1.pace.as_ref() != Some(p)) {
            turns::pace(&place.turns, &pace).ok();
        }
        Some(self.web_told(place, seen, now))
    }
    /// The turns and the computer, before the rest is read; git is asked meanwhile.
    fn begin(&mut self, place: &Place, now: i64) -> View {
        let repo = place.repo.clone();
        self.git.0.ask(move |g| {
            g.read(&repo);
        });
        (self.clock, self.come) = (machine::clock(), Come::Turns);
        self.turns.1 = self.turns.0.read(&place.turns, now);
        self.machine = machine::read(&self.machine, ['C', 'F']);
        View { come: self.come, ..view(&self.read(), self.clock, now) }
    }
    fn read(&self) -> Read<'_> {
        Read {
            turns: &self.turns.1,
            sessions: &self.sessions.1,
            trunk: &self.git.1,
            written: &self.written.1,
            issues: &self.issues.1,
            logs: &self.logs.1,
            runs: &self.runs.1,
            mine: self.mine.as_ref(),
            span: self.want.runs,
            players: self.want.players.then(|| self.players.0.told()),
            over: self.want.turns,
            tokens: &self.tokens.1,
            pictured: &self.pictured.1,
            spent: self.want.tokens,
            bugs: &self.bugs,
            later: &self.later,
            budgets: &self.budgets,
            told: &self.told.1,
            machine: &self.machine,
            names: Names::default(),
        }
    }
    /// The friends' runs, while they are shown: the site is asked for them, by the window alone; whether any more are here.
    fn friends(&mut self, place: &Place, now: i64) -> bool {
        if !self.want.players {
            return false;
        }
        if self.beside && !place.own && now - self.players.1 >= players::ASK {
            self.players.1 = now;
            opens::players(&place.repo);
        }
        self.players.0.read(&place.players)
    }
    /// What the friends' page is to show, sent once it is due: by the window alone.
    fn web_told(&mut self, place: &Place, mut seen: View, now: i64) -> View {
        seen.tree.web = friends::web(&place.web);
        if self.beside && self.web.due(&place.web, &seen.tree, now) {
            opens::progress(&place.repo);
        }
        seen
    }
    /// The sessions' pictures: those shown or handed over since are asked for, if it is time to; whether any more are kept.
    fn pictures(&mut self, place: &Place, due: bool) -> bool {
        if due && self.pictured.0.free() {
            // (By the window alone: a picture of a page would take from it what was handed over.)
            let (takes, shown, place) = (self.beside || place.own, std::mem::take(&mut self.tokens.0.shown), place.clone());
            self.pictured.0.ask(move |p| p.read(&place, shown, pictured::ROOM, takes));
        }
        self.pictured.0.told(!self.beside).map(pictured::Reading::kept).is_some_and(|kept| taken(&mut self.pictured.1, kept))
    }
}

/// The laptop's own overview: its jobs and its disks, nothing else.
#[derive(Default)]
pub struct Small {
    turns: turns::Reading,
    machine: Machine,
    looked: i64,
}
impl Small {
    pub fn look(&mut self, place: &Place, now: i64) -> View {
        // (By its own beat: what the processor does is told from one look to the next.)
        if now - self.looked >= BEAT / 2 {
            (self.machine, self.looked) = (machine::read(&self.machine, ['C', 'D']), now);
        }
        let line = joined::there(&place.turns, now);
        let mut turns = self.turns.read(&place.turns, now);
        crate::read::laptop::as_there(&place.turns, &mut turns.running, line.as_ref());
        let seen = Reader { turns: (turns::Reading::default(), turns), machine: self.machine.clone(), clock: machine::clock(), ..Reader::default() };
        let read = seen.read();
        // (Whose they are, as the desktop names them.)
        for t in read.turns.running.iter().chain(read.turns.done.iter().map(|d| &d.ticket)).filter(|t| !t.whose.is_empty()) {
            read.names.0.borrow_mut().insert(t.who.clone(), t.whose.clone());
        }
        let mut v = View { small: true, ..view(&read, seen.clock, now) };
        if let Some(f) = &mut v.far {
            // (Its jobs are its own turns here.)
            (f.big, f.silent) = (seen.turns.1.running.iter().any(|t| t.far == Some(crate::read::laptop::Takes::Whole)), crate::read::laptop::silent(&place.turns, line.as_ref(), now));
            f.paused = line.is_some_and(|l| l.holds && l.paused);
        }
        v
    }
}

/// Reads until the window is gone (`ask` hung up), `patient` where it takes another's place: what `ask` says, look now, and at what is wanted from then on. `send` is given each view that differs from the last.
pub fn run(place: &Place, patient: bool, ask: &Receiver<Want>, mut send: impl FnMut(View)) {
    let mut small = Small::default();
    let mut reader = Reader { beside: true, patient, ..Reader::default() };
    let mut last: Option<View> = None;
    let mut looked = 0;
    let mut open = 0;
    // (What is told is watched with the window put away too: a notice waits for nobody to look.)
    let words = place.told.join("told.jsonl");
    let mut told = mark(&words);
    let mut line = joined::Line::default();
    loop {
        let at = now();
        if place.small {
            crate::read::laptop::open(&place.turns, &mut open, at);
        }
        // (On the laptop, where little is written, by the folder of its jobs: each is told the moment it begins or ends.)
        let new = mark(if place.small { &place.turns } else { &words });
        let laptop = !place.small && line.keep(&place.turns, at, || reader.turns.0.laptop.line(&place.turns));
        reader.turns.0.laptop.joined = line.said();
        if std::mem::replace(&mut told, new) != new || laptop {
            looked = 0;
        }
        if last.is_none() || at - looked >= if machine::seen() { BEAT - NEWS / 2 } else { UNSEEN } {
            looked = at;
            let seen = if place.small { Some(small.look(place, at)) } else { reader.look(place, at) };
            if let Some(v) = seen.filter(|v| last.as_ref() != Some(v)) {
                last = Some(v.clone());
                send(v);
            }
        }
        let soon = !place.small && reader.come < Come::All;
        if soon {
            looked = 0;
        }
        match ask.recv_timeout(Duration::from_millis(if soon { SOON } else { NEWS } as u64)) {
            Ok(want) => {
                reader.ask(want);
                looked = 0;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
