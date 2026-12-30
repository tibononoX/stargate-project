//! The turns at the computer (scripts/turn.mjs, docs/WORKFLOW.md): who has one, who waits and in what order, what was done.
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::guess::{over, usual};
use super::laptop::{Asking, Laptop, Link};
use super::steps::{Step, steps};
use super::{guess::{late, short}, lines, mark, text, texts, whole, yes};

/// scripts/turn.mjs's own numbers: heavy jobs at once, how long a timing waits for others to join it.
pub const AT_ONCE: usize = 2;
/// One more, where the processor has room for it.
pub const WITH_ROOM: usize = 3;
/// How much of the computer the sessions may take, as the owner picks it (2026-12-24: "there'll be 3 modes "Slow, normal, full" to cap how much the sessions
/// can use from the computer"; the same day, their names: "Rename those in Slower, Slow, Normal"): scripts/turnLoad.mjs, `MODES`, whose figures these are.
/// Windows holds them under it (scripts/turnCap.ps1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Slower,
    #[default]
    Slow,
    Normal,
}
/// No limit for a third turn: the memory alone counts.
pub const FREE: i64 = i64::MAX;
impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Slower, Mode::Slow, Mode::Normal];
    pub fn name(self) -> &'static str {
        ["Slower", "Slow", "Normal"][self as usize]
    }
    /// Its word in the turns' script and in `mode.json`: those it had first, for a file or a script of before to be read right.
    pub fn word(self) -> &'static str {
        ["slow", "normal", "full"][self as usize]
    }
    /// The share of the processor's threads they are held to, percent; all of them, 0.
    pub fn cap(self) -> u32 {
        [50, 75, 0][self as usize]
    }
    /// Turns that run the game at once.
    pub fn games(self) -> usize {
        [1, 2, 2][self as usize]
    }
    /// In the first, no timing starts, and those that wait hold nobody back.
    pub fn timings(self) -> bool {
        self != Mode::Slower
    }
    /// A third turn may start while the processor stays under this, percent; never, 0; whatever it does, `FREE`.
    pub fn third(self) -> i64 {
        [0, 120, FREE][self as usize]
    }
}
/// The session that merges every branch (scripts/workflowHook.mjs), by its short name; those that did before it, whose notes still stand.
pub const MERGES: &str = "merging";
/// Who the owner is there, when they play: no session.
pub const OWNER: &str = "owner";
const MERGED: [&str; 2] = ["stargate-game", "optimization"];
/// How long a run of pictures lets others go before it while another one runs.
pub const PASSED_MS: i64 = 5 * 60_000;
/// A ticket is written again every 2 s as it waits, every 30 s as it runs: one older than this is a dead one's.
const DEAD_MS: i64 = 100_000;
/// A copy opened to be driven.
pub const OPENS: &str = "open";
/// What the script goes by for a third turn (scripts/turnLoad.mjs): "of late", the memory free it wants, what the owner's own programs take of the processor,
/// what a job of which nothing is known does.
pub const LATELY_MS: i64 = 30_000;
pub const FREE_GB: f32 = 12.0;
pub const REST: i64 = 8;
pub const UNKNOWN: i64 = 26;
/// Whether it is marked heavy: it builds, or has, whatever it is at now, or its mark would come and go.
pub fn heavy(t: &Ticket) -> bool {
    let builds = |kind: &str| kind == "build" || kind == "check";
    !(t.timing || t.play || t.kept) && (t.steps.iter().any(|s| builds(&s.kind)) || !t.brief && t.plan.iter().any(|k| builds(k)))
}
pub fn plays(t: &Ticket) -> bool {
    t.kind == "pictures" || t.kind == OPENS
}
/// How many of the last turns are kept whole, and how long all of them are, by their figures.
const KEPT: usize = 400;
const PAST: i64 = 31 * crate::clock::DAY;
/// How many of the last notes to the session that merges.
const NOTES: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ticket {
    pub id: String,
    pub who: String,
    /// Its session's title, on the laptop, which knows none.
    pub whose: String,
    pub timing: bool,
    /// Before all the others: a merge of this very app.
    pub first: bool,
    /// A short job, by its session's words and how its last ones turned out: before the longer ones.
    pub brief: bool,
    /// The owner put it before all others by hand: its place among those (`put_first`).
    pub put: Option<usize>,
    /// Its session is of a kind the owner favours.
    pub fav: bool,
    /// "pictures", "tests", "build", "open" (a copy to be driven), or nothing told.
    pub kind: String,
    /// Whose open copies a timing waits for.
    pub copies: Vec<String>,
    pub what: String,
    pub purpose: String,
    pub root: String,
    /// The steps it is to go through, by its scripts; those it went through; the crate or the tests it is at, or its own words (`read/steps.rs`).
    pub plan: Vec<String>,
    pub steps: Vec<Step>,
    pub now: String,
    pub asked: i64,
    pub started: Option<i64>,
    /// How long it should take, ms, as its ticket says it (`lasts` of scripts/turnTold.mjs).
    pub lasts: Option<i64>,
    /// `lasts` goes by the tests it is to run, not by its session's words (scripts/turnTests.mjs): what it came to as it was asked for.
    pub tested: Option<i64>,
    /// What it ran is over, but left a copy of the game or of the editor open: it holds the turn until that is closed.
    pub kept: bool,
    /// The owner's own game: a timing to the others, before all of them, until it is closed.
    pub play: bool,
    /// On the laptop: no place here is taken by it, nothing of what it took tells of this computer.
    pub away: bool,
    /// It may go there, once there is a place.
    pub far: bool,
    /// It takes so much memory that nothing goes beside it there (`big` of scripts/laptop.mjs).
    pub big: bool,
}
impl Turns {
    /// All that runs, the laptop's too.
    pub fn at_work(&self) -> impl Iterator<Item = &Ticket> {
        self.running.iter().chain(self.laptop.iter().flat_map(|l| &l.jobs))
    }
}
impl Ticket {
    pub fn tree(&self) -> &str {
        self.root.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("")
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    pub ticket: Ticket,
    pub ended: i64,
    pub good: bool,
    /// None for those before it was kept.
    pub load: Option<Load>,
}
/// What the whole computer did while a turn ran (scripts/turnLoad.mjs): its processor, percent, and at its height; the least memory free, GB; its
/// graphics card, percent; how long somebody waited with the processor little used, s.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Load {
    pub cpu: i64,
    pub high: i64,
    pub free: i64,
    pub card: Option<i64>,
    pub room: i64,
    /// The processor while nothing ran beside it, percent; none, where that was never or the slower mode held it.
    pub alone: Option<i64>,
}
fn load(v: &Value) -> Option<Load> {
    let of = |key: &str| whole(v, key);
    Some(Load { cpu: of("cpu")?, high: of("high")?, free: of("free")?, card: of("card"), room: of("room").unwrap_or(0), alone: of("alone") })
}
/// A turn done, by its figures alone: a month of them is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Past {
    pub who: String,
    /// The folder of the checkout it was asked from.
    pub tree: String,
    pub kind: String,
    pub timing: bool,
    pub play: bool,
    pub asked: i64,
    pub started: i64,
    pub ended: i64,
    pub good: bool,
    /// The laptop did it.
    pub away: bool,
    pub load: Option<Load>,
    /// What it was for, and the kinds of work it did: pictures or a copy driven, tests, a build.
    pub about: Arc<str>,
    pub does: [bool; 3],
}
impl Done {
    pub fn past(&self) -> Past {
        let t = &self.ticket;
        let kind = if t.timing {
            String::new()
        } else if several(t) {
            SEVERAL.into()
        } else if t.kind.is_empty() {
            guessed(t).into()
        } else {
            t.kind.clone()
        };
        let started = t.started.unwrap_or(self.ended);
        Past {
            who: t.who.clone(),
            tree: t.tree().into(),
            kind,
            timing: t.timing,
            play: t.play,
            asked: t.asked,
            started,
            ended: self.ended,
            good: self.good,
            away: t.away,
            load: self.load.clone(),
            about: plain(t).into(),
            does: does(t),
        }
    }
}
/// A turn that does more than one kind of work: told apart from those of one kind, or their time would seem that kind's.
pub const SEVERAL: &str = "several";
/// The kinds of work a text names, by the words scripts/turn.mjs goes by (`kindOf`), in its order.
fn kinds(text: &str) -> [bool; 3] {
    let text = text.to_lowercase();
    let word = |these: &[&str]| text.split(|c: char| !c.is_alphanumeric()).any(|w| these.contains(&w));
    [
        text.contains("pictur") || word(&["views"]) || text.contains("--shot") || text.contains("--pops"),
        word(&["test", "tests", "tested", "testing", "clippy", "lint", "linted", "check", "checks", "checked", "checking"]) || text.contains("vitest"),
        word(&["build", "built", "building"]),
    ]
}
/// Its kind, for one from before it was kept.
fn guessed(t: &Ticket) -> &'static str {
    let of = |text: &str| kinds(text).iter().zip(["pictures", "tests", "build"]).find(|k| *k.0).map(|k| k.1);
    of(&t.purpose).or_else(|| of(&t.what)).unwrap_or("")
}
/// The kinds of work it names, a copy driven and pictures being one, the game run. By what it is for; its command, where that names none.
fn does(t: &Ticket) -> [bool; 3] {
    let named = kinds(&t.purpose);
    let [pictures, tests, build] = if named.contains(&true) { named } else { kinds(&t.what) };
    let purpose = t.purpose.to_lowercase();
    let driven = t.kind == OPENS || ["driven copy", "copy opened", "opened once"].iter().any(|w| purpose.contains(w));
    [pictures || driven, tests, build]
}
fn several(t: &Ticket) -> bool {
    does(t).iter().filter(|k| **k).count() > 1
}
/// A note left to the session that merges: what is finished is handed over by one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub at: i64,
    pub from: String,
    pub text: String,
}
/// The kinds of sessions the owner favours in line, by the tag their titles begin with, and those sessions' short names (`favour`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Favour {
    pub tags: Vec<String>,
    pub whos: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turns {
    pub running: Vec<Ticket>,
    /// The laptop's place; none, there is no such thing.
    pub laptop: Option<Laptop>,
    pub next: Vec<Ticket>,
    /// Since when the owner has them paused: what runs ends, nothing new starts but their own game.
    pub paused: Option<i64>,
    /// The game's hidden runs are seen in a window.
    pub shown: bool,
    /// A session's open copy is heard while its window has the focus.
    pub heard: bool,
    pub mode: Mode,
    pub favour: Favour,
    /// What the sessions were last told of the plan's pace.
    pub pace: Option<Pace>,
    /// The last of them, from the oldest.
    pub done: Vec<Done>,
    /// The jobs the laptop gave back, done here after.
    pub back: Vec<Done>,
    /// All those of a month, from the oldest.
    pub past: Arc<Vec<Past>>,
    /// The jobs of a month found not to compile while they waited (scripts/turnCheck.mjs): when, whose.
    pub caught: Arc<Vec<(i64, String)>>,
    /// The short names met in the turns and the notes: the sessions that work by them.
    pub names: Vec<String>,
    /// From the oldest.
    pub notes: Vec<Note>,
}

pub(super) fn ticket(v: &Value) -> Ticket {
    Ticket {
        id: text(v, "id"),
        who: text(v, "who"),
        whose: text(v, "whose"),
        timing: yes(v, "timing"),
        first: yes(v, "first"),
        brief: yes(v, "brief"),
        put: None,
        fav: false,
        kind: text(v, "kind"),
        copies: texts(v, "copies"),
        lasts: whole(v, "lasts"),
        tested: whole(v, "tested"),
        what: text(v, "what"),
        purpose: text(v, "purpose"),
        root: text(v, "root"),
        plan: texts(v, "plan"),
        steps: steps(v),
        now: String::new(),
        asked: whole(v, "asked").unwrap_or(0),
        started: whole(v, "started"),
        kept: v.get("kept").is_some(),
        play: yes(v, "play"),
        away: yes(v, "away"),
        far: yes(v, "far"),
        big: yes(v, "big"),
    }
}

/// Whether `t` may use what `o` makes, as `uses` of scripts/turn.mjs has it: an earlier job of its own session, in the same folder. It waits until that is over, and
/// is never put before it (the owner, 2026-12-25: "make sure runs that depends on other runs can't be pushed further up than the ones they depend on").
pub fn uses(t: &Ticket, o: &Ticket) -> bool {
    let before = (o.asked, &o.id) < (t.asked, &t.id);
    before && o.who == t.who && o.root == t.root && !o.timing && !o.play && !t.play && o.kind != OPENS && !(o.kept && o.started.is_some())
}
/// Those the owner put first by hand, each with what it waits for of its own session just before it: `lifted` of scripts/turn.mjs.
pub fn lifted(ids: &[String], tickets: &[Ticket]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for me in ids.iter().filter_map(|id| tickets.iter().find(|t| t.id == *id)) {
        let mut own: Vec<&Ticket> = tickets.iter().filter(|o| o.started.is_none() && uses(me, o)).collect();
        own.sort_by_key(|t| (t.asked, &t.id));
        for t in own.into_iter().chain([me]) {
            if !out.contains(&t.id) {
                out.push(t.id.clone());
            }
        }
    }
    out
}

/// Whether a timing that waits holds back the heavy jobs that have not started, but those `with_time` lets by; one that waits for open copies which hold no
/// turn, only the `opening` of one more.
pub fn door_closed(tickets: &[Ticket], opening: bool) -> bool {
    let turn = |who: &String| tickets.iter().any(|o| o.started.is_some() && o.who == *who);
    tickets.iter().any(|t| t.timing && t.started.is_none() && (opening || t.copies.iter().all(turn)))
}

/// Those that run the game, the owner's own apart.
fn games(tickets: &[Ticket]) -> impl Iterator<Item = &Ticket> {
    tickets.iter().filter(|t| t.started.is_some() && plays(t) && !t.play)
}

/// Those that wait in the order they are to start, as `line` of scripts/turn.mjs has it: each is chosen beside those before it.
pub fn queue(tickets: &[Ticket], now: i64, mode: Mode) -> Vec<Ticket> {
    // (In Slower those that time something stand behind all the others.)
    let (late, others): (Vec<Ticket>, Vec<Ticket>) = tickets.iter().cloned().partition(|t| t.timing && !t.play && t.started.is_none() && !mode.timings());
    let mut out = in_line(&others, now, mode);
    out.extend(late);
    out
}
fn in_line(tickets: &[Ticket], now: i64, mode: Mode) -> Vec<Ticket> {
    let waits = |timing: bool| tickets.iter().filter(|t| t.started.is_none() && t.timing == timing).cloned().collect::<Vec<Ticket>>();
    let (mut timings, mut left) = (waits(true), waits(false));
    let put = |t: &Ticket| t.put.unwrap_or(usize::MAX);
    let fair = |t: &Ticket, any: bool| any && !t.fav && now - t.asked < FAIR_MS;
    let any = timings.iter().any(|t| t.fav);
    timings.sort_by_key(|t| (!t.copies.is_empty(), put(t), fair(t, any), t.asked, t.id.clone()));
    let played: Vec<Ticket> = timings.extract_if(.., |t| t.play).collect();
    // (So many run the game at once: the others that do wait, whatever is free.)
    let mut room = mode.games().saturating_sub(games(tickets).count());
    // (A timing that waits for its own session's job shuts nobody out.)
    let free: Vec<Ticket> = tickets.iter().filter(|t| t.started.is_some() || !tickets.iter().any(|o| uses(t, o))).cloned().collect();
    let shut = door_closed(&free, true);
    let mut held: Vec<Ticket> = left.extract_if(.., |t| (room == 0 && plays(t)) || (shut && t.kind == OPENS)).collect();
    let games_out: Vec<String> = held.iter().filter(|t| room == 0 && plays(t)).map(|t| t.id.clone()).collect();
    let mut beside: Vec<Ticket> = tickets.iter().filter(|t| t.started.is_some()).cloned().collect();
    let running = beside.len();
    let favoured = left.iter().any(|t| t.fav);
    let short = free.iter().any(|t| t.brief && t.started.is_none() && !t.timing);
    let long = |t: &Ticket| short && !t.brief && now - t.asked < SOON_MS;
    while !left.is_empty() {
        let played = beside.iter().any(plays);
        let late = |t: &Ticket| played && plays(t) && now - t.asked < PASSED_MS;
        let after: Vec<String> = left.iter().filter(|t| left.iter().any(|o| uses(t, o))).map(|t| t.id.clone()).collect();
        left.sort_by_key(|t| (after.contains(&t.id), put(t), !t.first, fair(t, favoured), long(t), late(t), beside.iter().any(|r| r.who == t.who), t.asked, t.id.clone()));
        let next = left.remove(0);
        if plays(&next) {
            room = room.saturating_sub(1);
            if room == 0 {
                held.extend(left.extract_if(.., |t| plays(t)));
            }
        }
        beside.push(next);
    }
    held.sort_by_key(|t| (t.asked, t.id.clone()));
    let (first, heavy): (Vec<Ticket>, Vec<Ticket>) = beside.split_off(running).into_iter().partition(|t| t.first);
    let mut all = if door_closed(&free, false) { [played, first, timings, heavy, held].concat() } else { [played, first, heavy, timings, held].concat() };
    all.sort_by_key(|t| if t.play { 0 } else { put(t).saturating_add(1) });
    if shut {
        all = with_time(all, &free, now, mode, &games_out);
    }
    // (None before what it uses: the first whose own are all told already, each time.)
    let mut out: Vec<Ticket> = Vec::new();
    while !all.is_empty() {
        let k = (0..all.len()).find(|k| !all.iter().any(|o| uses(&all[*k], o))).unwrap_or(0);
        out.push(all.remove(k));
    }
    out
}

/// Those that wait, `all`, with what should be over before the last of those that run is put before the timings, which wait for that one anyhow (`fits` of
/// scripts/turnTimed.mjs; the owner, 2026-12-26: "it should lock up much closer to the supposed end of long job"): as many as the turns that free
/// themselves until then have room for. `out`: those that wait for a game to be closed.
fn with_time(mut all: Vec<Ticket>, tickets: &[Ticket], now: i64, mode: Mode, out: &[String]) -> Vec<Ticket> {
    let ends: Vec<i64> = tickets.iter().filter_map(|t| t.started.filter(|_| !t.timing && !t.play).zip(t.lasts)).map(|(from, long)| from + long).collect();
    let (Some(last), Some(at)) = (ends.iter().copied().max(), all.iter().position(|t| t.timing && !t.play)) else { return all };
    if tickets.iter().any(|t| t.play || (t.started.is_some() && t.timing)) {
        return all;
    }
    // (One that runs past its time goes on for as much more as such ones did, for short tests and builds alone: the owner, 2026-12-30.)
    let late = tickets.iter().filter_map(|t| late(t, now)).fold(last, i64::max);
    let running = tickets.iter().filter(|t| t.started.is_some()).count();
    let most = if mode.third() == FREE { WITH_ROOM } else { AT_ONCE };
    // (One that runs past its time, or told none, keeps its turn to the end.)
    let mut turns: Vec<i64> = ends.into_iter().map(|e| if e > now { e } else { late }).collect();
    turns.resize(running.max(turns.len()), late);
    turns.resize(turns.len().max(most), now);
    let mut before: Vec<Ticket> = Vec::new();
    let mut k = at;
    while k < all.len() {
        let t = &all[k];
        let may = !t.timing && !out.contains(&t.id) && !tickets.iter().any(|o| o.started.is_none() && uses(t, o));
        let free = (0..turns.len()).min_by_key(|k| turns[*k]).filter(|k| may && t.lasts.is_some_and(|long| long > 0 && turns[*k] + long <= if short(t) { late } else { last }));
        if let Some(turn) = free {
            turns[turn] += t.lasts.unwrap_or(0);
            before.push(all.remove(k));
        } else {
            k += 1;
        }
    }
    all.splice(at..at, before);
    all
}

/// When each of those that wait should start, by how long those before it should still take (`guess`); none where that is not known.
/// (A third beside two is foreseen where the processor has no say in it.)
pub fn starts(running: &[Ticket], next: &[Ticket], done: &[Done], now: i64, mode: Mode) -> Vec<Option<i64>> {
    let most = if mode.third() == FREE { WITH_ROOM } else { AT_ONCE };
    let mut slots: Vec<Option<i64>> = running.iter().map(|t| over(done, t, now)).collect();
    if let Some(alone) = running.iter().position(|t| t.timing) {
        slots = vec![slots[alone]; most];
    }
    slots.resize(slots.len().max(most), Some(now));
    // When each of those that run the game should be over: with as many as may, another starts after the first of them only.
    let mut played: Vec<Option<i64>> = games(running).map(|t| over(done, t, now)).collect();
    played.resize(played.len().max(mode.games()), Some(now));
    // When each is over, for those that wait for it.
    let mut ends: Vec<(&Ticket, Option<i64>)> = running.iter().map(|t| (t, over(done, t, now))).collect();
    let mut one = |t: &Ticket, after: Option<i64>| {
        // (Until its copies are closed: the others go on.)
        if !t.copies.is_empty() || (t.timing && !t.play && !mode.timings()) {
            return None;
        }
        let long = usual(done, t);
        if t.timing {
            let start = slots.iter().copied().collect::<Option<Vec<i64>>>().and_then(|all| all.into_iter().max()).zip(after).map(|(a, b)| a.max(b));
            slots.fill(start.zip(long).map(|(s, l)| s + l));
            return start;
        }
        let soonest = |of: &[Option<i64>]| (0..of.len()).filter(|k| of[*k].is_some()).min_by_key(|k| of[*k]);
        let first = soonest(&slots)?;
        let game = if plays(t) { Some(soonest(&played)?) } else { None };
        let free = [slots[first], game.and_then(|g| played[g])].into_iter().flatten().max();
        let start = free.zip(after).map(|(a, b)| a.max(b));
        // (Held back, it takes the turn that is free last before it starts: one free sooner is another's.)
        let k = (0..slots.len()).filter(|k| slots[*k].is_some() && slots[*k] <= start).max_by_key(|k| slots[*k]).unwrap_or(first);
        slots[k] = start.zip(long).map(|(s, l)| s + l);
        if let Some(g) = game {
            played[g] = slots[k];
        }
        start
    };
    let mut out = Vec::new();
    for t in next {
        let after = ends.iter().filter(|(o, _)| uses(t, o)).try_fold(now, |a, (_, end)| end.map(|e| a.max(e)));
        let start = one(t, after);
        ends.push((t, start.zip(usual(done, t)).map(|(s, l)| s + l)));
        out.push(start);
    }
    out
}

pub const PARTS: [(&str, &str); 11] = [
    ("desk", "the game"),
    ("ascended", "the editor"),
    ("draw", "the drawing"),
    ("world", "the land"),
    ("forms", "the plants"),
    ("tools", "the docs tool"),
    ("sim", "the play"),
    ("rules", "the rules"),
    ("sound", "the sound"),
    ("ui", "the screens"),
    ("overview", "the overview"),
];

/// A command in plain words: what the session said it is for, else what can be read off it, else the command.
pub fn plain(t: &Ticket) -> String {
    if !t.purpose.is_empty() {
        return t.purpose.clone();
    }
    let what = t.what.as_str();
    let words: Vec<&str> = what.split([' ', '=']).filter(|w| !w.is_empty()).collect();
    let mut of: Vec<&str> = Vec::new();
    for k in words.windows(2).filter(|k| k[0] == "-p" || k[0] == "--package") {
        let name = PARTS.iter().find(|p| p.0 == k[1]).map_or(k[1], |p| p.1);
        if !of.contains(&name) && of.len() < 3 {
            of.push(name);
        }
    }
    let of = of.join(", ");
    let cargo = words.iter().position(|w| w.contains("cargo"));
    let does = |names: &[&str]| cargo.is_some_and(|c| words[c + 1..].iter().any(|w| names.contains(w)));
    if what.contains("npm run check") || what.contains("npm.cmd run check") {
        "The full check".into()
    } else if does(&["test", "nextest"]) {
        if of.is_empty() { "Tests".into() } else { format!("Tests of {of}") }
    } else if does(&["build", "run", "check", "clippy"]) {
        if of.is_empty() { "Building".into() } else { format!("Building {of}") }
    } else if what.contains("vitest") {
        "Tests of the web code".into()
    } else if words.iter().any(|w| ["--shot", "--rings", "--reference"].contains(w)) {
        "Pictures".into()
    } else if words.iter().any(|w| ["--time", "--tour", "--pops"].contains(w)) {
        "A flight, measured".into()
    } else if let Some(script) = script(&words) {
        format!("A script of its own, {script}")
    } else {
        what.into()
    }
}
/// The script a shell or node is given: its file's name.
fn script<'a>(words: &[&'a str]) -> Option<&'a str> {
    let first = words.first()?;
    if !(["bash", "sh", "node"].contains(first) || first.starts_with("powershell")) {
        return None;
    }
    let file = words[1..].iter().find(|w| !w.starts_with('-'))?.rsplit(['/', '\\']).next()?;
    [".sh", ".mjs", ".js", ".ps1"].iter().any(|e| file.ends_with(e)).then_some(file)
}

/// The lines added to a file since `at`, one cut short left for later; whether it is another file than it was, read whole.
fn fresh(file: &Path, at: &mut u64) -> (bool, Vec<Value>) {
    let mut bytes = Vec::new();
    let long = std::fs::metadata(file).map_or(0, |m| m.len());
    let anew = long < *at;
    if anew {
        *at = 0;
    }
    if let Ok(mut f) = std::fs::File::open(file) {
        let _ = f.seek(SeekFrom::Start(*at)).and_then(|_| f.read_to_end(&mut bytes));
    }
    bytes.truncate(bytes.iter().rposition(|b| *b == b'\n').map_or(0, |k| k + 1));
    *at += bytes.len() as u64;
    (anew, String::from_utf8_lossy(&bytes).lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
}

/// The owner's pause, as scripts/turn.mjs reads it: there, nothing new starts.
pub const PAUSED: &str = "paused.json";
/// The turns paused, or started again.
pub fn pause(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, PAUSED, on, now)
}
/// The game's hidden runs seen in a window (2026-12-25: "a switch somewhere to have all sessions show what they do"), as the game itself reads it
/// (`desk/src/shown.rs`, told where by scripts/turn.mjs): there, they are.
pub const SHOWN: &str = "show.json";
pub fn show(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, SHOWN, on, now)
}
/// A session's open copy heard while its window has the focus (the same day: "only the one I focus manually tho, and muted if not focused"), as the copy
/// reads it (`desk/src/ear.rs`).
pub const HEARD: &str = "sound.json";
pub fn hear(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    put_there(dir, HEARD, on, now)
}
pub(super) fn put_there(dir: &Path, name: &str, on: bool, now: i64) -> std::io::Result<()> {
    let file = dir.join(name);
    match on {
        true => std::fs::create_dir_all(dir).and_then(|()| std::fs::write(file, serde_json::json!({ "at": now }).to_string())),
        false => std::fs::remove_file(file),
    }
}

/// The turns the owner put first by hand, the first of them first, as scripts/turn.mjs reads them.
pub const FIRST: &str = "first.json";
fn put(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join(FIRST)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map_or(Vec::new(), |v| texts(&v, "ids"))
}
/// How freely the sessions are to use the plan (the owner, 2026-12-24: "sessions becomes more inclined to used tokens (use workers etc) when we're short of
/// where we should be to hit the target, and slow down a bit when we're ahead"). Its words are scripts/workflowHook.mjs's, which tells them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Nearly used up: each ends the piece in hand, and begins nothing.
    Land,
    Tight,
    Save,
    #[default]
    Usual,
    More,
}
impl Level {
    const WORDS: [(Level, &str); 5] = [(Level::Land, "land"), (Level::Tight, "tight"), (Level::Save, "save"), (Level::Usual, "usual"), (Level::More, "more")];
    pub fn word(self) -> &'static str {
        Self::WORDS[self as usize].1
    }
}
/// A level, since when, and the figures it comes from, percent: written while the overview is open, for the sessions' hook, which believes none that is old.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pace {
    pub level: Level,
    pub since: i64,
    pub at: i64,
    /// Used; where it ends as things go; the goal; what the last 24 hours took, and what a day may take.
    pub figures: [i64; 5],
    /// How much of what goes now may go, percent: 50, half as much.
    pub times: i64,
    /// The level the Claude app's last figures ask for alone, and when they were told: it turns if the next ones do too.
    pub asks: Option<(Level, i64)>,
    /// Since when today's plan is counted; what each session may take of it and has taken, by its id, in tenths of a percent; what one not named may.
    pub from: i64,
    pub shares: Vec<(String, [i64; 2])>,
    pub another: i64,
}
impl Pace {
    fn of(v: &Value) -> Option<Pace> {
        let word = |key: &str| Level::WORDS.iter().find(|w| w.1 == text(v, key)).map(|w| w.0);
        let level = word("level")?;
        let shares =
            v.get("shares").and_then(Value::as_object).into_iter().flatten().filter_map(|(id, t)| Some((id.clone(), [t.get(0)?.as_i64()?, t.get(1)?.as_i64()?]))).collect();
        Some(Pace {
            level,
            since: whole(v, "since")?,
            at: whole(v, "at")?,
            figures: ["used", "ends", "goal", "day", "may"].map(|k| whole(v, k).unwrap_or(0)),
            times: whole(v, "times").unwrap_or(100),
            asks: word("asks").zip(whole(v, "asked")),
            from: whole(v, "from").unwrap_or(0),
            shares,
            another: whole(v, "another").unwrap_or(0),
        })
    }
}
pub const PACE: &str = "pace.json";
pub fn pace(dir: &Path, p: &Pace) -> std::io::Result<()> {
    let [used, ends, goal, day, may] = p.figures;
    let shares: serde_json::Map<String, Value> = p.shares.iter().map(|(id, t)| (id.clone(), Value::from(t.to_vec()))).collect();
    let asks = p.asks.map(|a| a.0.word());
    let what = serde_json::json!({
        "level": p.level.word(), "since": p.since, "at": p.at, "used": used, "ends": ends, "goal": goal, "day": day, "may": may, "times": p.times,
        "asks": asks, "asked": p.asks.map(|a| a.1), "from": p.from, "shares": shares, "another": p.another,
    });
    std::fs::write(dir.join(PACE), what.to_string())
}
/// What waited this long is passed no more by the short jobs: scripts/turn.mjs, `SOON_MS`.
pub const SOON_MS: i64 = 15 * 60_000;
/// What waited this long is passed no more by those favoured: scripts/turn.mjs, `FAIR_MS`.
pub const FAIR_MS: i64 = 20 * 60_000;
/// The kinds of sessions the owner favours: that script knows them by their short names alone. None: no file.
pub const FAVOUR: &str = "favour.json";
pub fn favour(dir: &Path, f: &Favour) -> std::io::Result<()> {
    let file = dir.join(FAVOUR);
    if f.tags.is_empty() { std::fs::remove_file(file) } else { std::fs::write(file, serde_json::json!({ "tags": f.tags, "whos": f.whos }).to_string()) }
}
/// Puts one before all that wait, those put first earlier too.
pub fn put_first(dir: &Path, id: &str) -> std::io::Result<()> {
    // (Those that wait no more are let go.)
    let mut ids: Vec<String> = put(dir).into_iter().filter(|o| o != id && dir.join(format!("{o}.ticket")).exists()).collect();
    ids.insert(0, id.into());
    put_order(dir, &ids)
}
/// Those the owner put first by hand, all of them, in the order they laid them in.
pub fn put_order(dir: &Path, ids: &[String]) -> std::io::Result<()> {
    std::fs::write(dir.join(FIRST), serde_json::json!({ "ids": ids }).to_string())
}

/// The mode the owner picked, as scripts/turn.mjs and its helper read it; as usual, no file.
pub const MODE: &str = "mode.json";
pub fn pick(dir: &Path, mode: Mode, now: i64) -> std::io::Result<()> {
    let file = dir.join(MODE);
    match mode {
        Mode::Slow => std::fs::remove_file(file),
        _ => std::fs::create_dir_all(dir).and_then(|()| std::fs::write(file, serde_json::json!({ "mode": mode.word(), "at": now }).to_string())),
    }
}

/// What was read of the turns, kept from one look to the next.
#[derive(Default)]
pub struct Reading {
    marks: [Option<(i64, u64)>; 2],
    /// How far the turns done were read.
    at: u64,
    done: Vec<Done>,
    past: Arc<Vec<Past>>,
    checked: u64,
    at_work: BTreeMap<String, (Vec<Step>, String)>,
    caught: Arc<Vec<(i64, String)>>,
    names: Vec<String>,
    notes: Vec<Note>,
    laptop: Asking,
}
impl Reading {
    pub fn read(&mut self, dir: &Path, now: i64) -> Turns {
        let mut tickets = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = e.path();
            if file.extension().is_none_or(|x| x != "ticket") {
                continue;
            }
            // (One being written at that moment is read at the next look. The owner's game has its place while its window is open, whatever writes it.)
            let one = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).map(|v| ticket(&v));
            tickets.extend(one.filter(|t| t.play || mark(&file).is_some_and(|m| now - m.0 <= DEAD_MS)));
        }
        for t in tickets.iter_mut().filter(|t| t.started.is_some()) {
            // (Being written: as it was at the last look, or its bar would leap.)
            let of = std::fs::read_to_string(dir.join(format!("{}.steps", t.id))).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
            let of = of.map(|v| (steps(&v), text(&v, "now"))).or_else(|| self.at_work.remove(&t.id));
            (t.steps, t.now) = of.unwrap_or_default();
        }
        self.at_work = tickets.iter().filter(|t| !t.steps.is_empty() || !t.now.is_empty()).map(|t| (t.id.clone(), (t.steps.clone(), t.now.clone()))).collect();
        let first = lifted(&put(dir), &tickets);
        let told = std::fs::read_to_string(dir.join(FAVOUR)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
        let pace = std::fs::read_to_string(dir.join(PACE)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| Pace::of(&v));
        let favour = Favour { tags: texts(&told, "tags"), whos: texts(&told, "whos") };
        for t in &mut tickets {
            t.fav = favour.whos.contains(&t.who);
            t.put = first.iter().position(|id| *id == t.id);
        }
        let files = [dir.join("done.jsonl"), dir.join("notes.jsonl")];
        let marks = [mark(&files[0]), mark(&files[1])];
        if marks != self.marks {
            self.marks = marks;
            let (anew, added) = fresh(&files[0], &mut self.at);
            if anew {
                (self.done, self.past) = Default::default();
            }
            if !added.is_empty() {
                let done = |v: &Value| Done {
                    ticket: ticket(v),
                    ended: whole(v, "ended").unwrap_or(0),
                    good: whole(v, "code") == Some(0),
                    load: v.get("load").and_then(load).map(|l| Load { alone: l.alone.filter(|_| !yes(v, "slow")), ..l }),
                };
                let added: Vec<Done> = added.iter().map(done).collect();
                let past = Arc::make_mut(&mut self.past);
                past.extend(added.iter().map(Done::past));
                past.retain(|t| now - t.ended < PAST);
                self.done.extend(added);
                self.done.drain(..self.done.len().saturating_sub(KEPT));
            }
            let notes = lines(&files[1]);
            let told = notes.iter().filter(|n| (text(n, "to") == MERGES || MERGED.contains(&text(n, "to").as_str())) && text(n, "from") != MERGES);
            self.notes = told.map(|n| Note { at: whole(n, "at").unwrap_or(0), from: text(n, "from"), text: text(n, "text") }).collect();
            self.notes.drain(..self.notes.len().saturating_sub(NOTES));
            self.names = self.done.iter().map(|d| d.ticket.who.clone()).chain(notes.iter().flat_map(|n| [text(n, "from"), text(n, "to")])).filter(|n| n != OWNER).collect();
            self.names.sort();
            self.names.dedup();
        }
        let (anew, added) = fresh(&dir.join("checks.jsonl"), &mut self.checked);
        let wrong: Vec<(i64, String)> = added.iter().filter(|v| whole(v, "wrong").is_some_and(|n| n > 0)).map(|v| (whole(v, "at").unwrap_or(0), text(v, "who"))).collect();
        if anew || !wrong.is_empty() {
            let caught = Arc::make_mut(&mut self.caught);
            caught.retain(|c| !anew && now - c.0 < PAST);
            caught.extend(wrong);
        }
        let told = std::fs::read_to_string(dir.join(MODE)).ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(String::new(), |v| text(&v, "mode"));
        let mode = Mode::ALL.into_iter().find(|m| m.word() == told).unwrap_or_default();
        let (mut jobs, tickets): (Vec<Ticket>, Vec<Ticket>) = tickets.into_iter().partition(|t| t.away && t.started.is_some());
        jobs.sort_by_key(|t| t.started);
        // (Its file taken away while it has a job, that is still told.)
        let link = self.laptop.look(dir, &jobs, now);
        let laptop = (link.is_some() || !jobs.is_empty()).then(|| Laptop { link: link.unwrap_or(Link::Off), jobs });
        let next = queue(&tickets, now, mode);
        let paused = std::fs::read_to_string(dir.join(PAUSED)).ok().map(|t| serde_json::from_str(&t).ok().and_then(|v| whole(&v, "at")).unwrap_or(now));
        let mut running: Vec<Ticket> = tickets.into_iter().filter(|t| t.started.is_some()).collect();
        running.sort_by_key(|t| t.started);
        Turns {
            running,
            laptop,
            next,
            paused,
            shown: dir.join(SHOWN).exists(),
            heard: dir.join(HEARD).exists(),
            mode,
            favour,
            pace,
            done: self.done.clone(),
            back: super::laptop::back(dir),
            past: self.past.clone(),
            caught: self.caught.clone(),
            names: self.names.clone(),
            notes: self.notes.clone(),
        }
    }
}
