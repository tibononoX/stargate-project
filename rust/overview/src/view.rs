//! What the overview shows, in words, from what was read: no more is drawn than is here, and it is drawn again only once this has changed. So what
//! moves by itself (a time that runs) is said by the minute.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

pub mod alerts;
pub mod branches;
pub mod came;
pub mod laptop;
pub mod order;
pub mod plans;
pub mod players;
pub mod pace;
pub mod past;
pub mod runs;
pub mod sessions;
pub mod spending;
pub mod third;
pub mod tickets;
pub mod tokens;
pub mod trend;
pub mod week;
pub use branches::{Area, Feature, Knot, Live, Stand, Stem, Tree};

use crate::clock::{Clock, DAY, HOUR, MINUTE, ago, counted, span};
use crate::read::docs::{Budget, Bug, Later, Mend};
use crate::read::git::Trunk;
use crate::read::guess::usual;
use crate::read::issues::{Issue, OWNER, State};
use crate::read::logs::Log;
use crate::read::machine::Machine;
use crate::read::pictured::Sent;
use crate::read::place::key;
use crate::read::record::{At, left};
use crate::read::runs::Run;
use crate::read::sessions::Session;
use crate::read::steps::{Way, way};
use crate::read::told::{Figure, Told};
use crate::read::tokens::Tokens;
use crate::read::turns::{self, AT_ONCE, Turns, plain};

/// A bar's segments: a part of the whole is told by them.
pub const SEGMENTS: usize = 40;
/// A session with nothing new for this long gives no sign.
const FRESH: i64 = 5 * MINUTE;
/// A session stopped with steps left is told the owner for so long, and is among those at work a while.
const TOLD_FOR: i64 = 4 * DAY;
/// As many tickets to review as are told one by one.
const APART: usize = 2;
const AMONG: i64 = 2 * HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A question its session's work stops for.
    Blocked,
    Question,
    /// A ticket for them to review.
    Review,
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
    pub ticket: Option<u32>,
    /// Whose it is, by its name in the Claude app: a click opens it there.
    pub session: Option<String>,
}
/// A session a ticket can be given to: its title, the short name its notes are read by.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub title: String,
    pub short: String,
}
/// What kind of job a turn is, by the turns' own word: an icon each (`pages/jobs.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// The owner's own game.
    Yours,
    Timing,
    /// A copy of the game or of the editor, for a session to drive.
    Copy,
    Pictures,
    Tests,
    Build,
    /// Whatever the session that merges does: a finished work on its way into the game.
    Merge,
    Other,
}
fn job(t: &turns::Ticket) -> Job {
    jobbed(&t.who, &t.kind, t.timing, t.play)
}
fn jobbed(who: &str, kind: &str, timing: bool, play: bool) -> Job {
    match kind {
        _ if play => Job::Yours,
        _ if timing => Job::Timing,
        _ if who == turns::MERGES => Job::Merge,
        turns::OPENS => Job::Copy,
        "pictures" => Job::Pictures,
        "tests" => Job::Tests,
        "build" => Job::Build,
        _ => Job::Other,
    }
}
/// A turn at the computer, running.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub job: Job,
    pub who: String,
    pub doing: String,
    /// What it is for, whole, and what such a job does.
    pub about: String,
    /// Since when: how long is counted as it is drawn.
    pub since: i64,
    /// How long such a one usually takes, ms.
    pub usual: Option<i64>,
    /// How far it is, by its steps; none, where none was seen.
    pub way: Option<Way>,
    pub timing: bool,
    /// It builds Rust, on all the threads it may have (the owner, 2026-12-26: "have jobs marked as "heavy" display it in the turns tab").
    pub heavy: bool,
    /// It only holds its turn for the copy it left open.
    pub kept: bool,
    /// The owner's own game.
    pub play: bool,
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
    pub id: String,
    pub title: String,
    pub doing: Doing,
    pub tag: String,
    pub done: usize,
    pub of: usize,
    pub now: Vec<String>,
    pub ahead: Vec<String>,
    /// What its turn does, or waits for.
    pub turn: String,
    pub report: String,
}
/// A line of a list: when, whose, what, a last word, and all of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// Its day, where the list is cut by days: the hour is then all of `when`.
    pub day: String,
    pub when: String,
    /// A turn's.
    pub job: Option<Job>,
    pub who: String,
    pub text: String,
    pub end: String,
    /// In the place of `end`: how long since then, counted as it is drawn.
    pub since: Option<i64>,
    /// Under it, for one in line: when it should start, how long is left counted as it is drawn; how long it should take, ms.
    pub starts: Option<i64>,
    pub long: Option<i64>,
    /// A timing: it takes all turns, and stands out.
    pub timing: bool,
    /// A turn's that builds Rust: the same as a `Slot`'s.
    pub heavy: bool,
    /// The owner's own game: the same.
    pub play: bool,
    /// It has the laptop's icon: what the laptop has to do with it.
    pub laptop: Option<&'static str>,
    pub good: bool,
    pub whole: String,
    /// A turn in line that the owner may put first, or has: its number, and whether they have.
    pub put: Option<(String, bool)>,
    /// One in line: its number, where the owner may move it, and those it waits for of its own session.
    pub id: String,
    pub needs: Vec<String>,
}
/// A name, its figure, and a line more under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub name: &'static str,
    pub figure: String,
    pub under: String,
    /// It is one to look at.
    pub marked: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub come: crate::read::Come,
    pub clock: Clock,
    pub day: String,
    pub hour: String,
    pub waits: Vec<Wait>,
    /// What they are to see at once, over every page.
    pub alerts: Vec<alerts::Alert>,
    pub slots: Vec<Slot>,
    pub free: usize,
    /// The place of a third beside two; the laptop's, where there is one.
    pub third: third::Third,
    pub far: Option<laptop::Far>,
    /// It is the laptop's own overview: its page alone.
    pub small: bool,
    /// How much of the computer they may take.
    pub mode: turns::Mode,
    /// The owner has them paused; what a free one is told to be.
    pub paused: bool,
    /// The game's hidden runs are seen in a window.
    pub seen: bool,
    /// A session's open copy is heard while its window has the focus.
    pub heard: bool,
    /// The timings are on; off, how many wait to be let go.
    pub timings: bool,
    pub gathered: usize,
    pub idle: &'static str,
    /// Nothing can start in a turn that is free: it has its padlock, as the third has (the owner, 2026-12-24).
    pub shut: bool,
    pub next: Vec<Row>,
    /// The kinds of sessions there are, and whether each is favoured in line.
    pub kinds: Vec<(&'static str, bool)>,
    /// The same with the names of those sessions as they are now, for the turns' script.
    pub favour: turns::Favour,
    /// What a timing that waits means for the others.
    pub gather: Option<String>,
    pub done: Vec<Row>,
    pub cards: Vec<Card>,
    /// Every session, by name.
    pub sessions: Vec<sessions::One>,
    pub tree: Tree,
    pub plans: Vec<plans::Planned>,
    pub told: Told,
    pub tickets: Vec<tickets::Ticket>,
    pub people: Vec<Person>,
    /// The games' logs: when, whose, what it says of itself, where it lies.
    pub logs: Vec<Row>,
    /// The game's runs of the time asked for, and all of them together; none, while nobody asks.
    pub runs: Option<runs::Runs>,
    /// The turns looked back on over the time asked for; none, while nobody asks.
    pub past: Option<past::Back>,
    /// The tokens today, and over the time asked for; none of these, while nobody asks.
    pub tokens: tokens::Used,
    pub spent: Option<tokens::Used>,
    /// What changed in them against as long a time before.
    pub spending: Option<spending::Trend>,
    /// The week of the Claude plan; none, never told.
    pub week: Option<week::Week>,
    /// Those of docs/BUGS.md that are no ticket yet.
    pub bugs: Vec<Bug>,
    pub later: Vec<Later>,
    pub budgets: Vec<Budget>,
    pub figures: Vec<Figure>,
    pub machine: Machine,
    /// The games and tools open, and whose build each is.
    pub open: Vec<Row>,
    /// The turns done today, in words.
    pub today: String,
    pub counts: Counts,
}

/// What was read, all of it.
pub struct Read<'a> {
    pub turns: &'a Turns,
    pub sessions: &'a [Session],
    pub trunk: &'a Trunk,
    /// The files being written in the branches' folders, those looked at.
    pub written: &'a BTreeMap<PathBuf, Vec<String>>,
    pub issues: &'a [Issue],
    pub logs: &'a [Log],
    pub runs: &'a [Arc<Run>],
    pub mine: Option<&'a crate::read::mine::Played>,
    /// Which of them are shown, by when they were; none, while their page is not.
    pub span: Option<runs::Span>,
    pub players: Option<&'a crate::read::players::Told>,
    /// Over what time the turns are looked back on; none, while their page is not shown.
    pub over: Option<runs::Span>,
    pub tokens: &'a Tokens,
    /// The sessions' pictures, those kept.
    pub pictured: &'a [Sent],
    /// Over what time they are told; none, while their page is not shown.
    pub spent: Option<runs::Span>,
    pub bugs: &'a [Bug],
    pub later: &'a [Later],
    pub budgets: &'a [Budget],
    pub told: &'a Told,
    pub machine: &'a Machine,
    /// Whom a short name stands for, once found.
    pub names: Names,
}
#[derive(Default)]
pub struct Names(pub(crate) RefCell<BTreeMap<String, String>>);

/// The session known by a short name: the one that calls itself so in the turns, else its title's, else that of the folder its turns are asked from, else the only one whose title begins so.
fn named<'a>(r: &Read<'a>, name: &str) -> Option<&'a Session> {
    let bare = name.strip_prefix("claude/").unwrap_or(name);
    // (Said by nobody: every session with no name of its own yet would be it.)
    if bare.is_empty() {
        return None;
    }
    let (tail, head) = (format!("/{bare}"), format!("{bare}-"));
    let itself = r.sessions.iter().find(|s| s.called == bare);
    let own = || r.sessions.iter().find(|s| s.short == bare || s.trees.iter().any(|t| t.ends_with(&tail)));
    let turns = || {
        let before = r.turns.done.iter().rev().map(|d| &d.ticket);
        r.turns.at_work().chain(&r.turns.next).chain(before).filter(|t| t.who == bare && !t.root.is_empty()).find_map(|t| rooted(r, &t.root))
    }
    // (A folder has had more than one session, and one session asks from another's: the name of its own tells.)
    .filter(|s| s.called.is_empty());
    let begins = || {
        let mut all = r.sessions.iter().filter(|s| s.short.starts_with(&head));
        all.next().filter(|_| all.next().is_none())
    };
    itself.or_else(own).or_else(turns).or_else(begins).or_else(|| lent(r, bare))
}
/// Whose a folder or a branch is that no session was opened in: the one that last had a turn from there, or whose name for the turns it begins with. (The
/// session that makes things faster was opened in the main folder, and works in one it made: all it did was told by that folder's name.)
fn lent<'a>(r: &Read<'a>, name: &str) -> Option<&'a Session> {
    let tail = format!("/{name}");
    let last = r.turns.at_work().chain(&r.turns.next).chain(r.turns.done.iter().rev().map(|d| &d.ticket)).find(|t| key(&t.root).ends_with(&tail));
    let asked = last.and_then(|t| r.sessions.iter().find(|s| s.called == t.who));
    let begins = |s: &&Session| !s.called.is_empty() && name.strip_prefix(s.called.as_str()).is_some_and(|rest| rest.starts_with('-'));
    asked.or_else(|| r.sessions.iter().filter(begins).max_by_key(|s| s.called.len()))
}
fn rooted<'a>(r: &Read<'a>, root: &str) -> Option<&'a Session> {
    r.sessions.iter().find(|s| s.trees.contains(&key(root)))
}
/// Its title, or the short name in words.
fn called(r: &Read, name: &str) -> String {
    if let Some(found) = r.names.0.borrow().get(name) {
        return found.clone();
    }
    let found = named(r, name).map_or_else(|| first_large(&bare(name).replace('-', " ")), |s| s.title.clone());
    r.names.0.borrow_mut().insert(name.into(), found.clone());
    found
}
/// What a session's title begins with (docs/WORKFLOW.md), in the order they are shown.
pub(crate) const TAGS: [&str; 6] = ["World", "Game", "UI", "Tool", "Debug", "Doc"];

/// Whose a turn is: never a session's that calls itself otherwise there, though its folder or its title has that name (one before it had them).
fn turned(r: &Read, who: &str) -> String {
    if who == turns::OWNER {
        return "You".into();
    }
    if named(r, who).is_some_and(|s| !s.called.is_empty() && s.called != who) { first_large(&bare(who).replace('-', " ")) } else { called(r, who) }
}
/// The sessions that ask for turns, by their short names, as they are named everywhere here.
pub fn titles(r: &Read) -> BTreeMap<String, String> {
    r.turns.names.iter().chain(r.turns.next.iter().map(|t| &t.who)).map(|who| (who.clone(), turned(r, who))).collect()
}
/// Whether a session's title is of a kind, by the tag it begins with.
fn is_of(title: &str, tag: &str) -> bool {
    title.strip_prefix(tag).is_some_and(|t| t.starts_with(" - "))
}
/// The kinds of sessions there are, whether each is favoured, and those sessions' names as they are now.
fn favoured(r: &Read) -> (Vec<(&'static str, bool)>, turns::Favour) {
    let liked = |tag: &str| r.turns.favour.tags.iter().any(|t| t == tag);
    let kinds = TAGS.into_iter().filter(|tag| liked(tag) || r.sessions.iter().any(|s| is_of(&s.title, tag))).map(|tag| (tag, liked(tag))).collect();
    let mut whos: Vec<String> = r.turns.names.iter().chain(r.turns.next.iter().map(|t| &t.who)).filter(|who| r.turns.favour.tags.iter().any(|tag| is_of(&turned(r, who), tag))).cloned().collect();
    whos.sort();
    whos.dedup();
    // (Before the sessions are read nobody has a kind: it is left as it was.)
    let favour = if r.sessions.is_empty() { r.turns.favour.clone() } else { turns::Favour { tags: r.turns.favour.tags.clone(), whos } };
    (kinds, favour)
}
/// A branch's name, or its folder's, without what the app adds at its ends.
fn bare(name: &str) -> &str {
    let name = name.strip_prefix("claude/").unwrap_or(name);
    name.rsplit_once('-').filter(|(_, end)| end.len() == 6 && end.bytes().all(|b| b.is_ascii_hexdigit())).map_or(name, |n| n.0)
}
pub fn first_large(t: &str) -> String {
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
                Wait {
                    id: format!("{}@{}", s.id, ask.at),
                    kind,
                    who: s.title.clone(),
                    text: ask.text.clone(),
                    more,
                    answers: ask.answers.clone(),
                    since: since(ask.at),
                    ticket: None,
                    session: Some(s.id.clone()),
                },
            ));
        } else if rec.stopped && left(&rec.list) && now - s.last < TOLD_FOR && !busy(r, s) {
            let steps = rec.list.iter().filter(|p| p.at != At::Done).count();
            let first = rec.list.iter().find(|p| p.at != At::Done).map_or("", |p| p.text.as_str());
            let text = format!("{}, {steps} step{} left. Next: {first}", if held(s) { "On hold" } else { "Stopped" }, if steps == 1 { "" } else { "s" });
            let wait = Wait {
                id: format!("{}@{}", s.id, rec.listed),
                kind: Kind::Stopped,
                who: s.title.clone(),
                text,
                more: s.report.clone(),
                answers: Vec::new(),
                since: since(s.last),
                ticket: None,
                session: Some(s.id.clone()),
            };
            out.push((Kind::Stopped, s.last, wait));
        }
    }
    for w in &r.told.waits {
        let kind = if w.to_try { Kind::Try } else { Kind::Question };
        out.push((
            kind,
            w.at,
            Wait { id: w.id.clone(), kind, who: called(r, &w.who), text: w.text.clone(), more: String::new(), answers: Vec::new(), since: ago(now - w.at), ticket: None, session: named(r, &w.who).map(|s| s.id.clone()) },
        ));
    }
    let name = |i: &Issue| format!("ticket{}@{}", i.n, given(i));
    let mut review: Vec<&Issue> = r.issues.iter().filter(|i| i.state == State::Review && i.moved != OWNER && !r.told.away.contains(&name(i))).collect();
    review.sort_by_key(|i| -given(i));
    // (The last ones each on its own, the others one line: the page Issues has them.)
    let many = review.split_off(if review.len() > APART + 1 { APART } else { review.len() });
    for i in review {
        let wait = Wait {
            id: name(i),
            kind: Kind::Review,
            who: called(r, &i.moved),
            text: i.title.clone(),
            more: i.given().map_or(String::new(), |s| s.text.clone()),
            answers: Vec::new(),
            since: ago(now - given(i)),
            ticket: Some(i.n),
            session: None,
        };
        out.push((Kind::Review, given(i), wait));
    }
    if let Some(first) = many.first() {
        let text = format!("{} more tickets to review", many.len());
        let more = many.iter().take(8).map(|i| i.title.as_str()).collect::<Vec<_>>().join("\n");
        let (id, last) = (many.iter().map(|i| name(i)).collect::<Vec<_>>().join("\n"), given(first));
        let wait = Wait { id, kind: Kind::Review, who: "Issues".into(), text, more, answers: Vec::new(), since: ago(now - last), ticket: Some(first.n), session: None };
        out.push((Kind::Review, last, wait));
    }
    out.retain(|(_, _, w)| !r.told.away.contains(&w.id));
    out.sort_by_key(|(kind, at, _)| (*kind, -at));
    out.into_iter().map(|w| w.2).collect()
}

/// When a ticket was given to the owner to look at: what is said of it since doesn't bring it back.
fn given(i: &Issue) -> i64 {
    i.given().map_or(i.last, |s| s.at)
}
/// Whether a session last said that its work is on hold.
fn held(s: &Session) -> bool {
    s.report.to_lowercase().contains("on hold")
}
/// Whether one of these turns is a session's.
fn has<'a>(r: &Read, mut list: impl Iterator<Item = &'a turns::Ticket>, s: &Session) -> bool {
    list.any(|t| named(r, &t.who).is_some_and(|o| o.id == s.id))
}
/// Whether a session has a turn or waits for one.
fn busy(r: &Read, s: &Session) -> bool {
    has(r, r.turns.at_work(), s) || has(r, r.turns.next.iter(), s)
}
/// What a session does now, and in words.
fn doing(r: &Read, s: &Session, now: i64) -> (Doing, String) {
    let idle = now - s.last;
    if has(r, r.turns.at_work(), s) {
        (Doing::Turn, "Has a turn".into())
    } else if has(r, r.turns.next.iter(), s) {
        (Doing::Line, "Waits for a turn".into())
    } else if !s.record.stopped && idle < FRESH {
        (Doing::Work, "At work".into())
    } else if s.record.stopped {
        (Doing::Quiet, format!("Stopped {}", ago(idle)))
    } else {
        (Doing::Quiet, format!("No sign for {}", span(idle)))
    }
}
/// The same of the session the docs name by its title.
fn titled(r: &Read, title: &str, now: i64) -> (Doing, String) {
    let Some(s) = r.sessions.iter().find(|s| s.title == title) else { return (Doing::Quiet, "No such session now".into()) };
    let (doing, tag) = doing(r, s, now);
    (doing, if doing == Doing::Quiet && held(s) { "On hold".into() } else { tag })
}

fn cards(r: &Read, now: i64) -> Vec<Card> {
    let mut cards = Vec::new();
    for s in r.sessions {
        let (rec, idle) = (&s.record, now - s.last);
        let (doing, tag) = doing(r, s, now);
        if doing == Doing::Quiet && !(left(&rec.list) && idle < AMONG) {
            continue;
        }
        let of = |at: At| rec.list.iter().filter(|p| p.at == at).map(|p| p.text.clone()).collect::<Vec<_>>();
        let turn = r.turns.at_work().chain(&r.turns.next).find(|t| named(r, &t.who).is_some_and(|o| o.id == s.id)).map_or(String::new(), plain);
        cards.push(Card {
            id: s.id.clone(),
            turn,
            title: s.title.clone(),
            doing,
            tag,
            done: of(At::Done).len(),
            of: rec.list.len(),
            now: of(At::Now),
            ahead: of(At::Ahead),
            report: s.report.clone(),
        });
    }
    cards.sort_by_key(|c| c.doing);
    cards
}

/// Those in line, in the order they are to start.
fn in_line(r: &Read, now: i64) -> Vec<Row> {
    // (By the minute: the view stays as it is while nothing happens.)
    let starts = turns::starts(&r.turns.running, &r.turns.next, &r.turns.done, now - now.rem_euclid(MINUTE), r.turns.ways());
    r.turns.next.iter().zip(starts).enumerate().map(|(k, (t, start))| Row {
        when: (k + 1).to_string(),
        job: Some(job(t)),
        who: turned(r, &t.who),
        text: plain(t),
        timing: t.timing,
        heavy: turns::heavy(t),
        play: t.play,
        since: Some(t.asked),
        // (The one that goes next has nobody to pass; a timing the owner keeps waiting starts for nobody.)
        put: ((k > 0 || t.put.is_some()) && !t.play && r.turns.ways().count(t)).then(|| (t.id.clone(), t.put.is_some())),
        id: if t.play || !r.turns.ways().count(t) { String::new() } else { t.id.clone() },
        laptop: t.far.map(laptop::may),
        needs: r.turns.next.iter().filter(|o| turns::uses(t, o)).map(|o| o.id.clone()).collect(),
        starts: start.filter(|_| r.turns.paused.is_none()),
        long: usual(&r.turns.done, t),
        good: true,
        whole: match r.turns.at_work().chain(&r.turns.next).find(|o| turns::uses(t, o)) {
            Some(o) => format!("{}\n\nIt waits until its session's own job before it is over: {}", about(t), plain(o)),
            None => format!("{}{}", about(t), weighs(turns::heavy(t), HEAVY)),
        },
        ..Row::default()
    }).collect()
}
/// The places of those that run, side by side, by when each began and whose it is: one keeps its place until it is over, and a new one takes the first that
/// is free, so that none moves while it is read. `room`, how many there are at least.
pub fn places(before: &[Option<(i64, String)>], slots: &[Slot], room: usize) -> Vec<Option<(i64, String)>> {
    let of = |s: &Slot| (s.since, s.who.clone());
    let mut out: Vec<_> = before.iter().map(|p| p.clone().filter(|p| slots.iter().any(|s| of(s) == *p))).collect();
    while out.len() > room && out.last() == Some(&None) {
        out.pop();
    }
    out.resize(out.len().max(room), None);
    for s in slots.iter().map(of) {
        if out.contains(&Some(s.clone())) {
            continue;
        }
        match out.iter_mut().find(|p| p.is_none()) {
            Some(p) => *p = Some(s),
            None => out.push(Some(s)),
        }
    }
    out
}
fn slot(r: &Read, t: &turns::Ticket, now: i64) -> Slot {
    let usual = usual(&r.turns.done, t);
    Slot { job: job(t), who: turned(r, &t.who), doing: plain(t), about: format!("{}{}", about(t), weighs(turns::heavy(t), HEAVY)), since: t.started.unwrap_or(now), usual, way: way(&r.turns.done, t), timing: t.timing, heavy: turns::heavy(t), kept: t.kept && !t.play, play: t.play }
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

fn many(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}
/// What a job is for, as its session said it, and what one of its kind does: never its command, which is a script's name and says nothing.
fn about(t: &turns::Ticket) -> String {
    let does = match job(t) {
        Job::Yours => "Your own game: it goes before all, then nothing of the sessions' runs until you close it.",
        Job::Timing => "A timing: it takes all turns, or its figures would be wrong.",
        Job::Pictures => "It runs the game to take pictures.",
        Job::Tests => "It runs tests or checks.",
        Job::Build => "It builds a program.",
        Job::Merge => "It brings sessions' finished work into the game: put together, built, tested, looked at.",
        Job::Copy => "It opens a copy of the game or of the editor, for the session to drive.",
        Job::Other => return plain(t),
    };
    format!("{}\n\n{does}", plain(t))
}
/// What the weight beside a job stands for.
const HEAVY: &str = "It is heavy: it builds Rust";
fn weighs(on: bool, says: &str) -> String {
    if on { format!("\n\n{says}, on every thread there is.") } else { String::new() }
}
fn waited(t: &turns::Ticket) -> String {
    let long = t.started.unwrap_or(t.asked) - t.asked;
    if long < 1000 { String::new() } else { format!("\n\nIt waited {} in line.", counted(long)) }
}
/// What the computer did while a turn ran, in words.
fn meanwhile(l: &turns::Load) -> String {
    let card = l.card.map_or(String::new(), |c| format!(", its graphics card at {c} %"));
    format!("\n\nThe whole computer meanwhile: its processor at {} %, {} at its height{card}, {} GB of memory free at least.", l.cpu, l.high, l.free)
}
/// The turns done today: how many, how many failed, how long they waited in all, how long of it with the processor little used.
fn today(r: &Read, clock: Clock, now: i64) -> String {
    let done: Vec<&turns::Past> = r.turns.past.iter().filter(|d| d.ended >= clock.midnight(now)).collect();
    let failed = done.iter().filter(|d| !d.good).count();
    let waited: i64 = done.iter().map(|d| d.started - d.asked).sum();
    let mut out = format!("{} today", done.len());
    if failed > 0 {
        out.push_str(&format!(", {failed} failed"));
    }
    if waited >= MINUTE {
        out.push_str(&format!(", {} waited", span(waited)));
    }
    let room = 1000 * done.iter().filter_map(|d| d.load.as_ref()).map(|l| l.room).sum::<i64>();
    if room >= MINUTE {
        out.push_str(&format!(", {} to spare", span(room)));
    }
    out
}

/// The tickets and the bugs that are none yet, counted by where they stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub hand: usize,
    pub open: usize,
    /// Tickets for the owner to look at; bugs of docs/BUGS.md said mended, for them to see so.
    pub review: usize,
    pub confirm: usize,
    /// Closed today, mended.
    pub fixed: usize,
    /// Of those to look at, the ones not opened here yet.
    pub new: usize,
}
fn counts(r: &Read, clock: Clock, now: i64) -> Counts {
    let bugs = |m: Mend| r.bugs.iter().filter(|b| b.mend == m && ticketed(r, b).is_none()).count();
    let tickets = |of: State| r.issues.iter().filter(|i| i.state == of).count();
    Counts {
        hand: tickets(State::Hand),
        open: tickets(State::Open) + bugs(Mend::Open),
        review: tickets(State::Review),
        confirm: bugs(Mend::ToConfirm),
        fixed: r.issues.iter().filter(|i| i.state == State::Fixed && i.last >= clock.midnight(now)).count(),
        new: r.issues.iter().filter(|i| unseen(r, i).is_some()).count(),
    }
}

/// All that is shown, at `now`.
pub fn view(r: &Read, clock: Clock, now: i64) -> View {
    let cards = cards(r, now);
    let tree = branches::tree(r, clock, now);
    let when = |at: i64| clock.when(at, now);
    let alone = r.turns.running.iter().any(|t| t.timing);
    let log = |l: &crate::read::logs::Log| Row { when: when(l.at), who: called(r, &l.tree), text: l.words.clone(), whole: l.path.to_string_lossy().into_owned(), good: true, ..Row::default() };
    let next = in_line(r, now);
    let (kinds, favour) = favoured(r);
    let plans = plans::all(&plans::Of { told: &r.told.plans, read: &r.trunk.plans, categories: &r.trunk.categories, hands: &r.trunk.hands }, r.told.pinned.as_deref(), |who| titled(r, who, now));
    let stems: Vec<&Stem> = tree.stems.iter().chain([&tree.trunk]).collect();
    let sessions = sessions::all(r, &next, &stems, &plans, clock, now);
    // (Those the laptop gave back among them, where they ended there: done here since, or in line again.)
    let mut over: Vec<&turns::Done> = r.turns.done.iter().chain(&r.turns.back).collect();
    over.sort_by_key(|d| d.ended);
    let done = over.into_iter().rev().take(40).map(|d| Row {
        when: when(d.ended),
        job: Some(job(&d.ticket)),
        who: turned(r, &d.ticket.who),
        text: plain(&d.ticket),
        timing: d.ticket.timing,
        heavy: turns::heavy(&d.ticket),
        play: d.ticket.play,
        laptop: d.ticket.away.then_some(if laptop::gave(d) { "The laptop gave it back" } else { "Done on the laptop" }),
        end: format!("{}{}", if d.good { "" } else if laptop::gave(d) { "given back, " } else { "failed, " }, counted(d.ended - d.ticket.started.unwrap_or(d.ended))),
        good: d.good,
        whole: format!("{}{}{}{}{}", about(&d.ticket), laptop::did(d), weighs(turns::heavy(&d.ticket), "It was heavy: it built Rust"), waited(&d.ticket), d.load.as_ref().map_or(String::new(), meanwhile)),
        ..Row::default()
    });
    let game = |t: &&turns::Ticket| turns::plays(t) && !t.play;
    let held_game = r.turns.running.iter().filter(game).count() >= r.turns.mode.games() && r.turns.next.iter().any(|t| game(&t));
    let timings = r.turns.next.iter().filter(|t| t.timing && !t.play);
    let (kept, let_go) = timings.partition::<Vec<_>, _>(|t| !r.turns.ways().count(t));
    let late = !kept.is_empty() && let_go.is_empty();
    // (Those that wait for no copy stand before those that do.)
    let held: Vec<String> = r.turns.next.iter().find(|t| t.timing).map_or(Vec::new(), |t| t.copies.iter().map(|who| called(r, who)).collect());
    View {
        come: crate::read::Come::All,
        clock,
        day: clock.day(now),
        hour: clock.hour(now),
        waits: waits(r, now),
        alerts: alerts::alerts(r, clock, now),
        slots: r.turns.running.iter().map(|t| slot(r, t, now)).collect(),
        third: third::third(r.turns),
        far: laptop::far(r, now),
        small: false,
        mode: r.turns.mode,
        free: if alone { 0 } else { AT_ONCE.saturating_sub(r.turns.running.len()) },
        next,
        kinds,
        favour,
        paused: r.turns.paused.is_some(),
        seen: r.turns.shown,
        heard: r.turns.heard,
        timings: r.turns.off.is_none(),
        gathered: if r.turns.mode.timings() { kept.len() } else { 0 },
        idle: if r.turns.next.first().is_some_and(|t| t.play) { "Kept for your game" } else if r.turns.paused.is_some() { "Paused: nothing starts here" } else if third::timing_next(r.turns) { "Locked: a timing is next, alone" } else { "Free: the next heavy job starts at once" },
        shut: r.turns.next.first().is_some_and(|t| t.play) || r.turns.paused.is_some() || third::timing_next(r.turns),
        gather: match () {
            _ if r.turns.next.first().is_some_and(|t| t.play) => Some("Your game opens once what runs is done; nothing else starts before it. To open it at once: Enter, in the window it is started from.".into()),
            _ if r.turns.paused.is_some() => Some(if r.turns.running.is_empty() { "Paused: nothing starts until you press Start." } else { "Paused: what runs ends, then nothing starts until you press Start." }.into()),
            _ if !alone && !held.is_empty() => Some(format!("The timing waits for an open copy: {}. {}", held.join(", "), if third::shuts(r.turns) { "Only shorter jobs still start." } else { "Others go on." })),
            _ if !alone && !late && r.turns.next.first().is_some_and(|t| t.timing) => Some("The timing is next: until it is done, only what should be over before it can start does.".into()),
            _ if !alone && !late && third::shuts(r.turns) => Some("The timing is next. What is before it here should be over by the time it can start.".into()),
            _ if late && !r.turns.mode.timings() => Some("Slower: timings wait until you pick another mode. Others go on.".into()),
            _ if late => Some(format!("Timings are off: {} until you let {} go. Others go on.", if kept.len() == 1 { "one waits".into() } else { format!("{} wait", kept.len()) }, if kept.len() == 1 { "it" } else { "them" })),
            _ if !alone && held_game => Some(if r.turns.mode.games() == 1 { "Slower: one turn at a time runs the game, the next waits for it. Others go on." } else { "Two turns run the game, the most at once: the next waits for one of them. Others go on." }.into()),
            // (While one runs its card says it takes all turns, and the line has what follows.)
            _ => None,
        },
        done: done.collect(),
        cards,
        sessions,
        counts: counts(r, clock, now),
        tree,
        plans,
        told: r.told.clone(),
        tickets: r.issues.iter().map(|i| tickets::ticket(r, i, clock, now)).collect(),
        people: people(r),
        logs: r.logs.iter().map(log).collect(),
        runs: r.span.map(|s| runs::all(r, s, clock, now)),
        past: r.over.map(|s| past::back(r, s, clock, now)),
        tokens: tokens::used(r, runs::Span::Today, clock, now),
        spent: r.spent.map(|s| tokens::used(r, s, clock, now)),
        spending: r.spent.and_then(|s| spending::trend(r, s, clock, now)),
        week: week::week(r, clock, now),
        bugs: r.bugs.iter().filter(|b| ticketed(r, b).is_none()).cloned().collect(),
        later: r.later.to_vec(),
        budgets: r.budgets.to_vec(),
        figures: r.told.figures.clone(),
        machine: r.machine.clone(),
        open: r.machine.open.iter().map(|o| Row { who: o.name.clone(), text: built_by(r, &o.path), whole: o.path.clone(), good: true, ..Row::default() }).collect(),
        today: today(r, clock, now),
    }
}

/// The ticket made from a bug of docs/BUGS.md, if there is one.
fn ticketed<'a>(r: &Read<'a>, b: &Bug) -> Option<&'a Issue> {
    r.issues.iter().find(|i| i.bug == b.short)
}
/// The name a ticket given to the owner is kept under once they have opened it; none, for any other and for one they have.
fn unseen(r: &Read, i: &Issue) -> Option<String> {
    // (Those made to review from docs/BUGS.md came all at once, fifty of them: always lit, the notice would tell nothing.)
    let brought = !i.bug.is_empty() && given(i) == i.at;
    let own = i.state == State::Review && i.moved != OWNER && !brought;
    own.then(|| format!("seen{}@{}", i.n, given(i))).filter(|name| !r.told.away.contains(name))
}
/// The sessions, the last at work first, each by the short name it is known by in the turns, else its title's.
fn people(r: &Read) -> Vec<Person> {
    const MOST: usize = 12;
    let mut short: BTreeMap<&str, &str> = BTreeMap::new();
    for name in &r.turns.names {
        if let Some(s) = named(r, name) {
            short.entry(&s.id).or_insert(name);
        }
    }
    let read_by = |s: &Session| short.get(s.id.as_str()).filter(|_| s.called.is_empty()).map_or_else(|| s.name().to_string(), |n| (*n).to_string());
    r.sessions.iter().take(MOST).map(|s| Person { title: s.title.clone(), short: read_by(s) }).collect()
}

/// Whose build an open program is: the session of the worktree it was built in, else the folder of builds it lies in.
fn built_by(r: &Read, path: &str) -> String {
    match path.split("/worktrees/").nth(1).and_then(|p| p.split('/').next()) {
        Some(tree) => called(r, tree),
        None => path.split("/stargate-build/").nth(1).unwrap_or(path).split('/').next().unwrap_or("").to_string(),
    }
}
