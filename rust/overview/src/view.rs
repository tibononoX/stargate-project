//! What the overview shows, in words, from what was read: no more is drawn than is here, and it is drawn again only once this has changed. So what
//! moves by itself (a time that runs) is said by the minute.
use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::clock::{Clock, DAY, HOUR, MINUTE, ago, span, took};
use crate::read::docs::{Budget, Bug, Later, Mend};
use crate::read::git::Trunk;
use crate::read::machine::Machine;
use crate::read::place::key;
use crate::read::record::{At, left};
use crate::read::sessions::Session;
use crate::read::told::{Figure, Told};
use crate::read::turns::{AT_ONCE, Done, Ticket, Turns, plain, usual};

/// A bar's segments: a part of the whole is told by them.
pub const SEGMENTS: usize = 40;
/// A session with nothing new for this long gives no sign.
const FRESH: i64 = 5 * MINUTE;
/// A session stopped with steps left is told the owner for so long, and is among those at work a while.
const TOLD_FOR: i64 = 4 * DAY;
const AMONG: i64 = 2 * HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A question its session's work stops for.
    Blocked,
    Question,
    Try,
    /// Stopped, or on hold, with steps left.
    Stopped,
}
/// Something that waits for the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct Wait {
    pub id: String,
    pub kind: Kind,
    pub who: String,
    pub text: String,
    pub more: String,
    pub answers: Vec<String>,
    pub since: String,
}
/// A turn at the computer, running.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub who: String,
    pub doing: String,
    pub command: String,
    pub time: String,
    /// How long such a one usually takes, and how much of that has gone, in segments.
    pub usual: Option<(String, usize)>,
    pub timing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Doing {
    Turn,
    Line,
    Work,
    Quiet,
}
/// A session at work.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub title: String,
    pub doing: Doing,
    pub tag: String,
    pub done: usize,
    pub of: usize,
    pub now: Vec<String>,
    pub ahead: Vec<String>,
    pub report: String,
}
/// A line of a list: when, whose, what, a last word, and all of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub when: String,
    pub who: String,
    pub text: String,
    pub end: String,
    pub good: bool,
    pub whole: String,
}
/// A name and its figure, along the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub name: &'static str,
    pub figure: String,
    /// It is one to look at.
    pub marked: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub clock: Clock,
    pub day: String,
    pub hour: String,
    pub waits: Vec<Wait>,
    pub slots: Vec<Slot>,
    pub free: usize,
    pub next: Vec<Row>,
    pub gather: Option<String>,
    pub done: Vec<Row>,
    pub cards: Vec<Card>,
    pub quiet: Vec<Row>,
    pub news: Vec<Row>,
    pub commits: Vec<Row>,
    pub branches: Vec<Row>,
    pub log: Vec<Row>,
    pub told: Told,
    pub bugs: Vec<Bug>,
    pub later: Vec<Later>,
    pub budgets: Vec<Budget>,
    pub figures: Vec<Figure>,
    pub machine: Machine,
    /// The games and tools open, and whose build each is.
    pub open: Vec<Row>,
    /// What jobs at the computer take, by what they are: how many, the middle one's time.
    pub jobs: Vec<Row>,
    pub tiles: Vec<Tile>,
}

/// What was read, all of it.
pub struct Read<'a> {
    pub turns: &'a Turns,
    pub sessions: &'a [Session],
    pub trunk: &'a Trunk,
    pub bugs: &'a [Bug],
    pub later: &'a [Later],
    pub budgets: &'a [Budget],
    pub told: &'a Told,
    pub machine: &'a Machine,
    /// Whom a short name stands for, once found.
    pub names: Names,
}
#[derive(Default)]
pub struct Names(RefCell<BTreeMap<String, String>>);

/// The session known by a short name: its title's, else that of the folder its turns are asked from, else the only one whose title begins so.
fn named<'a>(r: &Read<'a>, name: &str) -> Option<&'a Session> {
    let bare = name.strip_prefix("claude/").unwrap_or(name);
    let (tail, head) = (format!("/{bare}"), format!("{bare}-"));
    let own = r.sessions.iter().find(|s| s.short == bare || s.trees.iter().any(|t| t.ends_with(&tail)));
    let turns = || {
        let before = r.turns.done.iter().rev().map(|d| &d.ticket);
        r.turns.running.iter().chain(&r.turns.next).chain(before).filter(|t| t.who == bare && !t.root.is_empty()).find_map(|t| rooted(r, &t.root))
    };
    let begins = || {
        let mut all = r.sessions.iter().filter(|s| s.short.starts_with(&head));
        all.next().filter(|_| all.next().is_none())
    };
    own.or_else(turns).or_else(begins)
}
fn rooted<'a>(r: &Read<'a>, root: &str) -> Option<&'a Session> {
    r.sessions.iter().find(|s| s.trees.contains(&key(root)))
}
/// Its title, or the short name in words.
fn called(r: &Read, name: &str) -> String {
    if let Some(found) = r.names.0.borrow().get(name) {
        return found.clone();
    }
    let found = named(r, name).map_or_else(|| first_large(&name.strip_prefix("claude/").unwrap_or(name).replace('-', " ")), |s| s.title.clone());
    r.names.0.borrow_mut().insert(name.into(), found.clone());
    found
}
fn first_large(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// What waits for the owner, the ones that stop a session's work first, then the newest.
pub fn waits(r: &Read, now: i64) -> Vec<Wait> {
    let mut out: Vec<(Kind, i64, Wait)> = Vec::new();
    for s in r.sessions {
        let rec = &s.record;
        let since = |at: i64| ago(now - at);
        if let Some(ask) = &rec.ask {
            let kind = if ask.blocked { Kind::Blocked } else { Kind::Question };
            let more = if rec.recap.is_empty() { s.report.clone() } else { rec.recap.clone() };
            out.push((
                kind,
                ask.at,
                Wait { id: format!("{}@{}", s.id, ask.at), kind, who: s.title.clone(), text: ask.text.clone(), more, answers: ask.answers.clone(), since: since(ask.at) },
            ));
        } else if rec.stopped && left(&rec.list) && now - s.last < TOLD_FOR && !busy(r, s) {
            let steps = rec.list.iter().filter(|p| p.at != At::Done).count();
            let first = rec.list.iter().find(|p| p.at != At::Done).map_or("", |p| p.text.as_str());
            let held = s.report.to_lowercase().contains("on hold");
            let text = format!("{}, {steps} step{} left. Next: {first}", if held { "On hold" } else { "Stopped" }, if steps == 1 { "" } else { "s" });
            let wait =
                Wait { id: format!("{}@{}", s.id, rec.listed), kind: Kind::Stopped, who: s.title.clone(), text, more: s.report.clone(), answers: Vec::new(), since: since(s.last) };
            out.push((Kind::Stopped, s.last, wait));
        }
    }
    for w in &r.told.waits {
        let kind = if w.to_try { Kind::Try } else { Kind::Question };
        out.push((kind, w.at, Wait { id: w.id.clone(), kind, who: called(r, &w.who), text: w.text.clone(), more: String::new(), answers: Vec::new(), since: ago(now - w.at) }));
    }
    out.retain(|(_, _, w)| !r.told.away.contains(&w.id));
    out.sort_by_key(|(kind, at, _)| (*kind, -at));
    out.into_iter().map(|w| w.2).collect()
}

/// Whether a session has a turn or waits for one.
fn busy(r: &Read, s: &Session) -> bool {
    r.turns.running.iter().chain(&r.turns.next).any(|t| named(r, &t.who).is_some_and(|o| o.id == s.id))
}

fn cards(r: &Read, now: i64) -> (Vec<Card>, Vec<Row>) {
    let has = |list: &[Ticket], s: &Session| list.iter().any(|t| named(r, &t.who).is_some_and(|o| o.id == s.id));
    let (mut cards, mut quiet) = (Vec::new(), Vec::new());
    for s in r.sessions {
        let (rec, idle) = (&s.record, now - s.last);
        let fresh = !rec.stopped && idle < FRESH;
        let (doing, tag) = if has(&r.turns.running, s) {
            (Doing::Turn, "Has a turn".to_string())
        } else if has(&r.turns.next, s) {
            (Doing::Line, "Waits for a turn".to_string())
        } else if fresh {
            (Doing::Work, "At work".to_string())
        } else if rec.stopped {
            (Doing::Quiet, format!("Stopped {}", ago(idle)))
        } else {
            (Doing::Quiet, format!("No sign for {}", span(idle)))
        };
        if doing == Doing::Quiet && !(left(&rec.list) && idle < AMONG) {
            quiet.push(Row { who: s.title.clone(), end: ago(idle), whole: s.report.clone(), good: true, ..Row::default() });
            continue;
        }
        let of = |at: At| rec.list.iter().filter(|p| p.at == at).map(|p| p.text.clone()).collect::<Vec<_>>();
        cards.push(Card { title: s.title.clone(), doing, tag, done: of(At::Done).len(), of: rec.list.len(), now: of(At::Now), ahead: of(At::Ahead), report: s.report.clone() });
    }
    cards.sort_by_key(|c| c.doing);
    (cards, quiet)
}

fn slot(r: &Read, t: &Ticket, now: i64) -> Slot {
    let ran = now - t.started.unwrap_or(now);
    let usual = usual(&r.turns.done, t).map(|u| (took(u), ((ran * SEGMENTS as i64) / u.max(1)).clamp(0, SEGMENTS as i64) as usize));
    Slot { who: called(r, &t.who), doing: plain(t), command: t.what.clone(), time: span(ran), usual, timing: t.timing }
}

/// A commit's words without what git's own say, and its first ones.
fn words(text: &str) -> String {
    let t = match text.strip_prefix("Merge ") {
        Some(rest) => rest.split_once(": ").map_or(rest, |x| x.1),
        None => text,
    };
    let t = t.strip_prefix("The Rust game: ").unwrap_or(t);
    crate::read::docs::short(&first_large(t))
}

/// By what the command is: what each was for differs every time, and a script's name says nothing.
fn jobs(done: &[Done]) -> Vec<Row> {
    let mut by: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for d in done.iter().filter(|d| d.good) {
        let what = plain(&Ticket { purpose: String::new(), ..d.ticket.clone() });
        let what = if what.starts_with("A script of its own") { "The sessions' own scripts".into() } else { what };
        by.entry(what).or_default().push(d.ended - d.ticket.started.unwrap_or(d.ended));
    }
    let mut all: Vec<(i64, Row)> = by
        .into_iter()
        .map(|(what, mut t)| {
            t.sort_unstable();
            let mid = t[t.len() / 2];
            (mid * t.len() as i64, Row { text: what, end: took(mid), when: format!("{} ×", t.len()), good: true, ..Row::default() })
        })
        .collect();
    all.sort_by_key(|(sum, _)| -sum);
    all.into_iter().map(|x| x.1).collect()
}

fn tiles(r: &Read, clock: Clock, now: i64, open: usize) -> Vec<Tile> {
    let today: Vec<&Done> = r.turns.done.iter().filter(|d| d.ended >= clock.midnight(now)).collect();
    let failed = today.iter().filter(|d| !d.good).count();
    let waited = today.iter().map(|d| d.ticket.started.unwrap_or(d.ended) - d.ticket.asked).sum();
    let mut out: Vec<Tile> = Vec::new();
    let mut tile = |name, figure, marked| out.push(Tile { name, figure, marked });
    tile("Turns today", today.len().to_string(), false);
    tile("Of them failed", failed.to_string(), false);
    tile("Waited in line today", if waited < MINUTE { "0 min".into() } else { span(waited) }, false);
    tile("Bugs open", r.bugs.iter().filter(|b| b.mend == Mend::Open).count().to_string(), false);
    tile("Mended, to confirm", r.bugs.iter().filter(|b| b.mend == Mend::ToConfirm).count().to_string(), false);
    tile("Games and tools open", open.to_string(), open > 0);
    for d in &r.machine.disks {
        tile(if d.name == 'C' { "Free on C:" } else { "Free on F:" }, format!("{} GB", d.free), d.free < 30);
    }
    out
}

/// All that is shown, at `now`.
pub fn view(r: &Read, clock: Clock, now: i64) -> View {
    let (cards, quiet) = cards(r, now);
    let when = |at: i64| clock.when(at, now);
    let alone = r.turns.running.iter().any(|t| t.timing);
    let line = |l: &crate::read::told::Line| Row { when: when(l.at), who: called(r, &l.who), text: l.text.clone(), whole: l.text.clone(), good: true, ..Row::default() };
    let next = r.turns.next.iter().enumerate().map(|(k, t)| Row {
        when: (k + 1).to_string(),
        who: called(r, &t.who),
        text: format!("{}{}", plain(t), if t.timing { ", a timing, alone" } else { "" }),
        end: span(now - t.asked),
        good: true,
        whole: t.what.clone(),
    });
    let done = r.turns.done.iter().rev().take(40).map(|d| Row {
        when: when(d.ended),
        who: called(r, &d.ticket.who),
        text: plain(&d.ticket),
        end: format!("{}{}", if d.good { "" } else { "failed, " }, took(d.ended - d.ticket.started.unwrap_or(d.ended))),
        good: d.good,
        whole: d.ticket.what.clone(),
    });
    let commits = r.trunk.commits.iter().map(|c| Row {
        when: format!("{} {}", clock.day(c.at), clock.hour(c.at)),
        who: c.merged.as_deref().map(|b| called(r, b)).unwrap_or_default(),
        text: words(&c.text),
        end: c.id.clone(),
        good: true,
        whole: c.text.clone(),
    });
    let branches = r.trunk.branches.iter().map(|b| Row {
        when: ago(now - b.at),
        who: called(r, &b.name),
        text: words(&b.text),
        end: format!("{} commit{}", b.ahead, if b.ahead == 1 { "" } else { "s" }),
        good: true,
        whole: format!("{} at {}: {}", b.name, b.id, b.text),
    });
    View {
        clock,
        day: clock.day(now),
        hour: clock.hour(now),
        waits: waits(r, now),
        slots: r.turns.running.iter().map(|t| slot(r, t, now)).collect(),
        free: if alone { 0 } else { AT_ONCE.saturating_sub(r.turns.running.len()) },
        next: next.collect(),
        gather: r.turns.gather.map(|t| clock.hour(t)),
        done: done.collect(),
        cards,
        quiet,
        news: r.told.news.iter().map(line).collect(),
        commits: commits.collect(),
        branches: branches.collect(),
        log: r.told.log.iter().map(line).collect(),
        told: r.told.clone(),
        bugs: r.bugs.to_vec(),
        later: r.later.to_vec(),
        budgets: r.budgets.to_vec(),
        figures: r.told.figures.clone(),
        machine: r.machine.clone(),
        open: r.machine.open.iter().map(|o| Row { who: o.name.clone(), text: built_by(r, &o.path), whole: o.path.clone(), good: true, ..Row::default() }).collect(),
        jobs: jobs(&r.turns.done),
        tiles: tiles(r, clock, now, r.machine.open.len()),
    }
}

/// Whose build an open program is: the session of the worktree it was built in, else the folder of builds it lies in.
fn built_by(r: &Read, path: &str) -> String {
    match path.split("/worktrees/").nth(1).and_then(|p| p.split('/').next()) {
        Some(tree) => called(r, tree),
        None => path.split("/stargate-build/").nth(1).unwrap_or(path).split('/').next().unwrap_or("").to_string(),
    }
}
