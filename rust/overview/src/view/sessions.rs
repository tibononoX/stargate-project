//! Every session, one by one (the owner, 2026-12-24: "rethink/improve the sessions tab fully"): what each is at, what it last said and was told, its day at
//! the computer, what it brought to the game, its plans and tickets.
use super::branches::{Stem, line, session};
use super::plans::Planned;
use super::runs::Span;
use super::tokens::count;
use super::{Doing, Job, Read, Row, Slot, called, doing, held, jobbed, left, named, slot, turned};
use crate::clock::{Clock, HOUR, MINUTE, ago, counted, took};
use crate::read::git::{Branch, TRUNK};
use crate::read::issues::State as Ticketed;
use crate::read::record::{Ask, At, Step};
use crate::read::sessions::Session;
use crate::read::turns::{Past, Ticket, plain};

/// How a session is, by what the owner most wants to know of it first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It asks them something.
    Asks,
    Turn,
    Line,
    Work,
    /// Stopped with steps left.
    Stopped,
    /// Stopped with nothing left.
    Quiet,
}
/// A turn of its day, or the one that runs: asked, begun, ended.
#[derive(Clone, Debug, PartialEq)]
pub struct Stay {
    pub asked: i64,
    pub from: i64,
    pub to: i64,
    pub good: bool,
    pub tip: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    /// Midnight, and now by the minute.
    pub from: i64,
    pub now: i64,
    pub turns: Vec<Stay>,
    /// The tokens it wrote, each hour by when it begins.
    pub hours: Vec<(i64, i64)>,
    /// Its turns, its time at the computer, its time in line, its tokens: the figure, its words.
    pub figures: [(String, String); 4],
}
/// What a line of its work opens.
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    Plan(String),
    Ticket(u32),
    /// A branch, or a commit of the trunk's.
    Branch(String),
    Nothing,
}
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    pub id: String,
    pub title: String,
    pub how: How,
    pub tag: String,
    /// What it is at, in a line.
    pub now: String,
    pub list: Vec<Step>,
    pub done: usize,
    /// Its turn that runs; its place in line, as the turns' own page has it.
    pub turn: Option<Slot>,
    pub line: Option<Row>,
    pub ask: Option<Ask>,
    /// What the owner last told it, and its last answer, whole.
    pub told: Option<(i64, String)>,
    pub said: Option<(i64, String)>,
    pub day: Day,
    /// Its branch, its plans, its tickets: `who` is which of them.
    pub work: Vec<(Row, To)>,
    /// What it committed and wrote, the newest first.
    pub lately: Vec<(Row, To)>,
}

fn stays(r: &Read, s: &Session, over: &[(&Past, String)], now: i64, clock: Clock) -> Vec<Stay> {
    let words = |what: &str, good: bool, asked: i64, a: i64, b: Option<i64>| {
        let till = b.map_or("until now".to_string(), |b| format!("to {}, {}", clock.hour(b), counted(b - a)));
        let wait = if a - asked < 1000 { String::new() } else { format!("\nIt waited {} in line", counted(a - asked)) };
        format!("{what}\n\n{} {till}{}{wait}", clock.hour(a), if good { "" } else { ", failed" })
    };
    let mut out: Vec<Stay> = over
        .iter()
        .filter(|(_, who)| *who == s.title)
        .map(|(p, _)| {
            let known = r.turns.done.iter().rev().find(|d| d.ended == p.ended && d.ticket.who == p.who).map(|d| plain(&d.ticket));
            let what = known.unwrap_or_else(|| jobbed(&p.who, &p.kind, p.timing, p.play).name().into());
            Stay { asked: p.asked, from: p.started, to: p.ended, good: p.good, tip: words(&what, p.good, p.asked, p.started, Some(p.ended)) }
        })
        .collect();
    let its = |t: &&Ticket| named(r, &t.who).is_some_and(|o| o.id == s.id);
    out.extend(r.turns.at_work().filter(its).map(|t| {
        let a = t.started.unwrap_or(now);
        Stay { asked: t.asked, from: a, to: now.max(a), good: true, tip: words(&plain(t), true, t.asked, a, None) }
    }));
    out
}

fn day(r: &Read, s: &Session, over: &[(&Past, String)], clock: Clock, now: i64) -> Day {
    let (from, now) = (clock.midnight(now), now - now.rem_euclid(MINUTE));
    let turns = stays(r, s, over, now, clock);
    let mut hours: Vec<(i64, i64)> = Vec::new();
    let first = Span::Today.from(clock, now);
    for (o, spent) in r.tokens.by.iter().filter(|(o, _)| o.hour > first - HOUR && r.tokens.names.get(&o.who) == Some(&s.title)) {
        match hours.iter_mut().find(|h| h.0 == o.hour) {
            Some(h) => h.1 += spent.written,
            None => hours.push((o.hour, spent.written)),
        }
    }
    hours.sort_unstable();
    let failed = turns.iter().filter(|t| !t.good).count();
    let (ran, waited) = turns.iter().fold((0, 0), |a, t| (a.0 + t.to - t.from.max(from), a.1 + (t.from - t.asked).max(0)));
    let figures = [
        (turns.len().to_string(), if failed > 0 { format!("Turns, {failed} failed") } else { "Turns".into() }),
        (took(ran), "At the computer".into()),
        (took(waited), "Waited in line".into()),
        (count(hours.iter().map(|h| h.1).sum()), "Tokens written".into()),
    ];
    Day { from, now, turns, hours, figures }
}

fn work(r: &Read, s: &Session, stems: &[&Stem], plans: &[Planned]) -> Vec<(Row, To)> {
    let row = |who: &str, text: String, end: String, good| Row { who: who.into(), text, end, good, ..Row::default() };
    let mut out: Vec<(Row, To)> = Vec::new();
    for x in stems.iter().filter(|x| x.title == s.title) {
        out.push((Row { whole: format!("{}\n\n{}", x.name, x.under), ..row(&format!("Branch {}", x.name.trim_start_matches("claude/")), x.tag.clone(), String::new(), true) }, To::Branch(x.name.clone())));
    }
    for i in r.issues {
        let word = match i.state {
            Ticketed::Hand | Ticketed::Open if !i.hand.is_empty() && called(r, &i.hand) == s.title => "In hand",
            Ticketed::Review if !i.moved.is_empty() && called(r, &i.moved) == s.title => "To review",
            _ => continue,
        };
        out.push((row("Ticket", format!("{}. {}", i.n, i.title), word.into(), word != "In hand"), To::Ticket(i.n)));
    }
    for p in plans.iter().filter(|p| !p.sums() && p.at != At::Done) {
        for h in p.hands.iter().filter(|h| h.who == s.title) {
            // (In their order, the tenth after the second.)
            let mut phases = h.phases.clone();
            phases.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
            let what = if phases.is_empty() { p.plan.name.clone() } else { format!("{}: {}", p.plan.name, phases.join(", ")) };
            out.push((row("Plan", what, if p.at == At::Now { "In hand".into() } else { String::new() }, p.at != At::Now), To::Plan(p.plan.name.clone())));
        }
    }
    out
}

fn lately(r: &Read, s: &Session, clock: Clock, now: i64) -> Vec<(Row, To)> {
    const MOST: usize = 24;
    let mine = |b: &&Branch| session(r, b).is_some_and(|o| o.id == s.id);
    let own: Vec<&Branch> = r.trunk.branches.iter().filter(mine).collect();
    let mut all: Vec<(i64, Row, To)> = Vec::new();
    for b in &own {
        all.extend(b.own.iter().map(|c| (c.at, Row { end: "Not merged".into(), good: false, ..line(c, clock, now) }, To::Branch(b.name.clone()))));
    }
    // (Who works on the trunk itself brought all that came into it.)
    let trunk = Branch { name: TRUNK.into(), tree: r.trunk.tree.clone(), ..Branch::default() };
    let merges = mine(&&trunk);
    for c in &r.trunk.commits {
        let to = || To::Branch(c.id.clone());
        if merges && c.merged.is_some() {
            all.push((c.at, line(c, clock, now), to()));
        } else if c.merged.as_deref().is_some_and(|m| own.iter().any(|b| b.name == m)) {
            all.extend(c.brought.iter().map(|x| (x.at, Row { end: "Merged".into(), ..line(x, clock, now) }, to())));
        }
    }
    all.extend(r.told.log.iter().filter(|l| called(r, &l.who) == s.title).map(|l| {
        (l.at, Row { when: clock.when(l.at, now), text: l.text.clone(), whole: l.text.clone(), end: "Wrote".into(), good: true, ..Row::default() }, To::Nothing)
    }));
    all.sort_by_key(|x| -x.0);
    all.truncate(MOST);
    all.into_iter().map(|(_, row, to)| (row, to)).collect()
}

/// All of them by name: one's place never changes, whatever it does.
pub fn all(r: &Read, next: &[Row], stems: &[&Stem], plans: &[Planned], clock: Clock, now: i64) -> Vec<One> {
    // (Whose each turn of today was, found once for all of them.)
    let today = clock.midnight(now);
    let over: Vec<(&Past, String)> = r.turns.past.iter().filter(|p| p.ended >= today).map(|p| (p, turned(r, &p.who))).collect();
    let mut out: Vec<One> = r.sessions.iter().map(|s| one(r, s, &over, (next, stems, plans), clock, now)).collect();
    out.sort_by(|a, b| a.title.cmp(&b.title).then_with(|| a.id.cmp(&b.id)));
    out
}

fn one(r: &Read, s: &Session, over: &[(&Past, String)], (next, stems, plans): (&[Row], &[&Stem], &[Planned]), clock: Clock, now: i64) -> One {
    let rec = &s.record;
    let its = |t: &Ticket| named(r, &t.who).is_some_and(|o| o.id == s.id);
    let runs = r.turns.at_work().find(|t| its(t));
    let waits = r.turns.next.iter().position(its);
    // (One the owner took off the list of what waits is asked no more.)
    let ask = rec.ask.as_ref().filter(|a| !r.told.away.contains(&format!("{}@{}", s.id, a.at)));
    let (does, mut tag) = doing(r, s, now);
    let how = match does {
        _ if ask.is_some() => How::Asks,
        Doing::Turn => How::Turn,
        Doing::Line => How::Line,
        Doing::Work => How::Work,
        Doing::Quiet if left(&rec.list) => How::Stopped,
        Doing::Quiet => How::Quiet,
    };
    match how {
        How::Asks => tag = "Asks you".into(),
        How::Stopped if held(s) => tag = "On hold".into(),
        How::Stopped | How::Quiet if super::order::awaits(r, s) => tag = "Waits for the plan".into(),
        How::Quiet => tag = ago(now - s.last),
        _ => {}
    }
    let step = |at: At| rec.list.iter().find(|p| p.at == at).map(|p| p.text.clone());
    let at = match how {
        How::Asks => ask.map(|a| a.text.clone()).unwrap_or_default(),
        How::Turn => runs.map(plain).unwrap_or_default(),
        How::Line => waits.map(|k| plain(&r.turns.next[k])).unwrap_or_default(),
        How::Work => step(At::Now).or_else(|| step(At::Ahead)).unwrap_or_else(|| s.report.clone()),
        How::Stopped => format!("Next: {}", step(At::Now).or_else(|| step(At::Ahead)).unwrap_or_default()),
        How::Quiet => s.report.clone(),
    };
    // (A record not read yet, or none: the app's own first words of it.)
    let said = rec.closing.clone().or_else(|| Some((s.last, s.report.clone())).filter(|x| !x.1.is_empty()));
    One {
        id: s.id.clone(),
        title: s.title.clone(),
        how,
        tag,
        now: at,
        done: rec.list.iter().filter(|p| p.at == At::Done).count(),
        list: rec.list.clone(),
        turn: runs.map(|t| slot(r, t, now)),
        line: waits.and_then(|k| next.get(k)).cloned(),
        ask: ask.cloned(),
        told: rec.owner.clone(),
        said,
        day: day(r, s, over, clock, now),
        work: work(r, s, stems, plans),
        lately: lately(r, s, clock, now),
    }
}

impl Job {
    /// Where nothing more is known of what it was for.
    pub fn name(self) -> &'static str {
        match self {
            Job::Yours => "Your game",
            Job::Timing => "A timing",
            Job::Copy => "A copy of the game or the editor",
            Job::Pictures => "Pictures",
            Job::Tests => "Tests",
            Job::Build => "A build",
            Job::Merge => "A merge",
            Job::Other => "A job of its own",
        }
    }
}
