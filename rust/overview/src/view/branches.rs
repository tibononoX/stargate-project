//! The game's own branch as it is shown: what is in it, what came into it and what of that is new since the owner last played, each branch with where it
//! stands on its way there.
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::came::{self, Picture, names};
use super::{FRESH, Read, Row, called, first_large, many, named, plain, rooted, words};
use crate::clock::{Clock, DAY, ago};
use crate::read::friends::Web;
use crate::read::git::{Branch, Commit, Kind, TRUNK};
use crate::read::place::key;
use crate::read::released::{self, Released};
use crate::read::record::At;
use crate::read::sessions::Session;
use crate::read::told::Under;
use crate::read::turns::{Note, Ticket};

/// One nobody has touched for this long is left; its files are looked at no more.
const FORGOTTEN: i64 = DAY;

/// Where a branch stands, the nearest to the trunk first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stand {
    Merging,
    /// All of it handed over to the session that merges.
    Waits,
    Committed,
    /// Nothing committed that the trunk hasn't.
    #[default]
    Written,
    /// Work not merged that nobody touches.
    Left,
}
/// A branch with work of its own, or a session on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stem {
    pub name: String,
    /// Its session's title, or its own name in words.
    pub title: String,
    /// What it brings, a few words each: never none.
    pub features: Vec<String>,
    pub stand: Stand,
    pub tag: String,
    /// What is on it: its last commit's words, or the step its session is at.
    pub last: String,
    pub under: String,
    /// Its turn at the computer, or its place in line.
    pub turn: String,
    /// The trunk's commit it last met, by its place there.
    pub met: Option<usize>,
    pub commits: Vec<Row>,
    /// Its files being written, those known.
    pub files: Vec<String>,
    /// More of it, a name and its words each.
    pub facts: Vec<(&'static str, String)>,
    /// What was said as it was handed over.
    pub note: String,
}
/// A commit of the trunk's; what it brought, if it is a merge.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Knot {
    pub id: String,
    pub at: i64,
    /// What it brought, a few words each: never none.
    pub features: Vec<String>,
    pub row: Row,
    /// Its commits name what it brings; the page's first view has it: it changes the game and names it (every one that does, of before they named anything).
    pub named: bool,
    pub front: bool,
    pub kind: Kind,
    /// Come in since the owner last began to play.
    pub fresh: bool,
    /// In the release the friends have; and which it first came out in, empty while in none.
    pub live: bool,
    pub version: String,
    pub brought: Vec<Row>,
    /// What it changes, in a sentence or two; which of the areas it is of, by its place among them; its pictures.
    pub says: String,
    /// The same for the owner's friends, where its commits say it.
    pub friends: String,
    pub area: Option<usize>,
    pub pictures: Vec<Picture>,
}
/// One of the nine areas of the game: what is in it, what is being built for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub name: String,
    pub features: Vec<Feature>,
    /// The phases in hand of its plans: the plan, the phase.
    pub building: Vec<(String, String)>,
    /// What is missing, in the player's words: what those bring, and what comes later.
    pub now: Vec<String>,
    pub later: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feature {
    pub name: String,
    pub words: String,
    pub fresh: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    /// The trunk itself: who works on it, what is being written there.
    pub trunk: Stem,
    pub stems: Vec<Stem>,
    pub knots: Vec<Knot>,
    pub areas: Vec<Area>,
    /// When the owner last began to play, in words; none known, empty.
    pub played: String,
    /// How many stand how.
    pub counts: Vec<(usize, &'static str)>,
    /// How many of those new to the owner are of each area, the most first.
    pub news: Vec<(String, usize)>,
    /// What friends see of it on the web.
    pub web: Web,
    /// The release the friends have; none known, none.
    pub live: Option<Live>,
}
/// The release that is live: "0.2.0, Thu 31 Dec, 13:20"; how much of what came into the game it hasn't; all of them, it first, each with its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub when: String,
    pub to_come: usize,
    pub all: Vec<(Released, String)>,
}

/// Whose work a folder holds: the session that has it open, else that known by its branch's name, else by the folder's own.
pub(super) fn session<'a>(r: &Read<'a>, b: &Branch) -> Option<&'a Session> {
    rooted(r, &b.tree.to_string_lossy()).or_else(|| named(r, &b.name)).or_else(|| named(r, &b.tree.file_name()?.to_string_lossy()))
}
fn title(r: &Read, b: &Branch) -> String {
    let bare = |n: &str| first_large(&n.rsplit('/').next().unwrap_or(n).replace('-', " "));
    session(r, b).map_or_else(|| bare(&b.name), |s| s.title.clone())
}

/// A session's step beside what the session is for: "Read the rules" alone says nothing of what is on its way.
fn about(title: &str, step: &str) -> String {
    title.split_once(" - ").map_or(step.into(), |(_, of)| format!("{of}: {}", first_small(step)))
}
/// The first words of a commit that say what it is about: "Clear ice lighter: cracks out of sight let go first" is "Clear ice lighter".
pub fn brief(text: &str) -> String {
    let text = text.replace('`', "");
    let mut t = text.trim();
    // (What is said of the work's state comes first, or in the middle: "WIP: the sea", "Not looked at yet: the page Game".)
    while let Some((state, rest)) = t.split_once(": ") {
        if !["WIP", "Work in hand", "Not ", "Begun", "In hand"].iter().any(|s| state.starts_with(s)) {
            break;
        }
        t = rest.trim();
    }
    let ends = [": ", "; ", ", ", ". ", " ("].iter().filter_map(|e| t.match_indices(e).map(|m| m.0).find(|at| t[..*at].split(' ').count() > 1)).min();
    first_large(t[..ends.unwrap_or(t.len())].trim_end_matches('.'))
}
/// What some commits bring, the newest first: what they name themselves, each once; else the first words of the newest that changes the game, or a tool.
fn features(all: &[Commit]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for f in all.iter().flat_map(|c| &c.features).map(|f| f.replace('`', "")) {
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&f)) {
            out.push(f);
        }
    }
    let of = |k: Kind| all.iter().find(|c| c.kind == k);
    if let (true, Some(c)) = (out.is_empty(), of(Kind::Game).or_else(|| of(Kind::Tool)).or_else(|| all.first())) {
        out.push(brief(&words(&c.text)));
    }
    out
}
/// Whether it, or what it brought, names a feature.
fn named_so(c: &Commit) -> bool {
    std::iter::once(c).chain(&c.brought).any(|c| !c.features.is_empty())
}
/// What a commit of the trunk's brought: as the merge names it, else as its commits do (both tell the same thing twice, in other words); where nothing names it, of what
/// the merge says and the last commit it brought, the shorter.
pub(super) fn came(c: &Commit) -> Vec<String> {
    if !c.features.is_empty() {
        return features(std::slice::from_ref(c));
    }
    let all: Vec<Commit> = std::iter::once(c).chain(&c.brought).cloned().collect();
    if all.iter().any(|c| !c.features.is_empty()) {
        return features(&all);
    }
    let last = c.brought.iter().find(|b| !b.text.starts_with("WIP") && !b.text.starts_with("Not "));
    let both = std::iter::once(c).chain(last).map(|c| brief(&words(&c.text)));
    both.min_by_key(|t| t.chars().count()).into_iter().collect()
}
/// What it changes, for the owner's friends: as the merge says it, else as each commit it brought does, the first first.
fn for_friends(c: &Commit) -> String {
    let each = || c.brought.iter().rev().map(|b| b.friends.as_str()).filter(|f| !f.is_empty()).collect::<Vec<_>>().join(" ");
    if c.friends.is_empty() { each() } else { c.friends.clone() }
}
fn first_small(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_lowercase().chain(c).collect()).unwrap_or_default()
}
/// What a session with nothing committed yet works at: the phases in hand of the plans that are its own, each after its plan's name ("The polish" says nothing alone); else its step.
fn at_work(r: &Read, title: &str, step: &str) -> Vec<String> {
    let own = |plan: &str, phase: &str| r.trunk.hands.iter().any(|h| h.who == title && h.plan == plan && (h.phase.is_empty() || h.phase == phase));
    let phases = r.trunk.plans.iter().flat_map(|p| p.phases.iter().filter(|x| x.at() == At::Now && own(&p.name, &x.name)).map(|x| format!("{}: {}", p.name, first_small(&brief(&x.name)))));
    let mut out: Vec<String> = phases.take(2).collect();
    if out.is_empty() {
        out.push(if step.is_empty() { "Nothing told yet".into() } else { about(title, &brief(step)) });
    }
    out
}

/// How many of a branch's commits the session that merges was told of, from its oldest; and the note that told it of the newest.
fn handed<'a>(notes: &'a [Note], b: &Branch) -> (usize, Option<&'a Note>) {
    let of = |id: &str| notes.iter().rev().find(|n| names(&n.text, id));
    if let Some(n) = of(&b.id) {
        return (b.own.len(), Some(n));
    }
    b.own.iter().enumerate().find_map(|(k, c)| of(&c.id).map(|n| (b.own.len() - k, Some(n)))).unwrap_or((0, None))
}

/// The turn at the computer asked from a folder: whether it has begun, what is said of it.
fn turn(r: &Read, b: &Branch, s: Option<&Session>) -> Option<(bool, String)> {
    let root = key(&b.tree.to_string_lossy());
    let its = |t: &&Ticket| if t.root.is_empty() { s.is_some_and(|s| named(r, &t.who).is_some_and(|o| o.id == s.id)) } else { key(&t.root) == root };
    let runs = r.turns.at_work().find(its).map(|t| (true, format!("Has a turn: {}", plain(t))));
    runs.or_else(|| {
        let k = r.turns.next.iter().position(|t| its(&t))?;
        Some((false, format!("Waits for a turn, {} in line: {}", ["1st", "2nd", "3rd"].get(k).map_or_else(|| format!("{}th", k + 1), |n| (*n).into()), plain(&r.turns.next[k]))))
    })
}

pub(super) fn line(c: &Commit, clock: Clock, now: i64) -> Row {
    Row { when: clock.when(c.at, now), text: words(&c.text), whole: c.text.clone(), good: true, ..Row::default() }
}

fn stem(r: &Read, b: &Branch, clock: Clock, now: i64) -> Option<Stem> {
    let s = session(r, b);
    let turn = turn(r, b, s);
    let files = r.written.get(&b.tree).cloned().unwrap_or_default();
    let idle = s.map_or(now - b.at, |s| (now - s.last).min(now - b.at));
    let works = turn.is_some() || s.is_some_and(|s| !s.record.stopped && now - s.last < FRESH);
    if b.own.is_empty() && !works && (files.is_empty() || idle > FORGOTTEN) {
        return None;
    }
    let (told, note) = handed(&r.turns.notes, b);
    let all = b.own.len();
    let (stand, tag) = if b.merging {
        (Stand::Merging, "Being merged".to_string())
    } else if all == 0 {
        (Stand::Written, if files.is_empty() { "At work, nothing new yet" } else { "Not committed yet" }.into())
    } else if told == all {
        (Stand::Waits, "Waits to be merged".into())
    } else if idle > FORGOTTEN {
        (Stand::Left, format!("Left {}", ago(idle)))
    } else if told > 0 {
        (Stand::Committed, format!("Committed, {told} of {all} handed over"))
    } else {
        (Stand::Committed, "Committed, not handed over".into())
    };
    let step = s.and_then(|s| s.record.list.iter().find(|p| p.at == At::Now)).filter(|_| works).map(|p| p.text.clone()).unwrap_or_default();
    let last = b.own.first().map_or_else(|| step.clone(), |c| words(&c.text));
    let title = title(r, b);
    let features = if all > 0 { features(&b.own) } else { at_work(r, &title, &step) };
    let mut under = Vec::new();
    if all > 0 {
        under.push(format!("{}, {}", many(all, "commit"), ago(now - b.at)));
    }
    if b.behind > 0 && all > 0 {
        under.push(format!("{} behind the game", b.behind));
    }
    if !files.is_empty() {
        under.push(format!("{} being written", many(files.len(), "file")));
    }
    let mut facts = vec![("Its branch", b.name.clone())];
    if !step.is_empty() {
        facts.push(("Its session is at", step));
    }
    if let Some((_, t)) = &turn {
        facts.push(("The computer", t.clone()));
    }
    if let Some(n) = note {
        facts.push(("Handed over", clock.when(n.at, now)));
    }
    let met = b.met.and_then(|k| r.trunk.commits.get(k));
    let there = met.map_or_else(|| "Longer ago than is shown here".to_string(), |c| format!("{}, at \"{}\"", clock.when(c.at, now), words(&c.text)));
    facts.push(("Last met the game's branch", there));
    if b.behind > 0 {
        facts.push(("The game has since", many(b.behind, "commit")));
    }
    let commits = b.own.iter().enumerate().map(|(k, c)| Row { end: if all - k <= told { "Handed over".into() } else { String::new() }, ..line(c, clock, now) });
    Some(Stem {
        name: b.name.clone(),
        title,
        features,
        stand,
        tag,
        last,
        under: under.join(", "),
        turn: turn.map(|t| t.1).unwrap_or_default(),
        met: b.met,
        commits: commits.collect(),
        files,
        facts,
        note: note.map(|n| n.text.clone()).unwrap_or_default(),
    })
}

/// The trunk's own line: who works on it.
fn trunk(r: &Read, now: i64) -> Stem {
    let own = Branch { name: TRUNK.into(), tree: r.trunk.tree.clone(), at: r.trunk.commits.first().map_or(0, |c| c.at), ..Branch::default() };
    let s = session(r, &own);
    let turn = turn(r, &own, s).map(|t| t.1).unwrap_or_default();
    let files = r.written.get(&own.tree).cloned().unwrap_or_default();
    let merging = r.trunk.branches.iter().find(|b| b.merging).map(|b| format!("Merging {}", title(r, b)));
    let mut under = vec![format!("{TRUNK}, last commit {}", ago(now - own.at))];
    if !files.is_empty() {
        under.push(format!("{} being written", many(files.len(), "file")));
    }
    let mut facts = vec![("Its branch", own.name.clone())];
    facts.extend(s.map(|s| ("Who merges into it", s.title.clone())));
    facts.extend((!turn.is_empty()).then(|| ("The computer", turn.clone())));
    Stem { name: own.name, title: "The game".into(), stand: Stand::Merging, tag: merging.unwrap_or_default(), under: under.join(", "), turn, files, facts, ..Stem::default() }
}

/// A session's feature told once, where it is the nearest to the game: of branches made one on another, each has the work of those before it.
fn once(stems: &mut [Stem]) {
    let near = |s: Stand| [Stand::Merging, Stand::Waits, Stand::Committed, Stand::Left, Stand::Written].iter().position(|x| *x == s);
    let mut order: Vec<usize> = (0..stems.len()).collect();
    order.sort_by_key(|k| near(stems[*k].stand));
    let mut told = std::collections::BTreeSet::new();
    for k in order {
        let who = stems[k].title.clone();
        stems[k].features.retain(|f| told.insert((who.clone(), f.to_lowercase())));
    }
}

pub fn tree(r: &Read, clock: Clock, now: i64) -> Tree {
    let mut stems: Vec<(i64, Stem)> = r.trunk.branches.iter().filter_map(|b| stem(r, b, clock, now).map(|s| (b.at, s))).collect();
    stems.sort_by_key(|(at, s)| (s.stand, -at));
    let mut stems: Vec<Stem> = stems.into_iter().map(|s| s.1).collect();
    once(&mut stems);
    // (The branch itself showed them all that was in it then; a release, what that one has.)
    let own = super::runs::played(r);
    let release = r.mine.and_then(|m| Some((m, r.trunk.released.iter().find(|o| o.version == m.version)?)));
    let seen = own.max(release.map(|(_, o)| o.till));
    let fresh = |at: i64| seen.is_some_and(|p| at > p);
    let played = match release {
        Some((m, _)) if own.is_none_or(|p| m.at > p) => format!("{} ({})", clock.when(m.at, now), m.version),
        _ => own.map_or(String::new(), |p| clock.when(p, now)),
    };
    let whose: BTreeMap<&str, &Branch> = r.trunk.branches.iter().map(|b| (b.name.as_str(), b)).collect();
    let who: Vec<String> = r.trunk.commits.iter().map(|c| c.merged.as_deref().map(|b| whose.get(b).map_or_else(|| called(r, b), |b| title(r, b))).unwrap_or_default()).collect();
    let known = came::Known::default();
    let pictures = came::pictures(r, &known, &who);
    let began = r.trunk.commits.iter().filter(|c| c.merged.is_some() && named_so(c)).map(|c| c.at).min();
    let place = |n: i64| r.trunk.features.iter().position(|a| a.n == n);
    let out = |k: usize| released::of(&r.trunk.released, k);
    let knots = r.trunk.commits.iter().enumerate().zip(who).zip(pictures).map(|(((k, c), who), pictures)| Knot {
        says: came::says(&c.text),
        area: came::area(r, &known, &who, c).and_then(place),
        pictures,
        id: c.id.clone(),
        at: c.at,
        friends: for_friends(c),
        features: came(c),
        named: named_so(c),
        front: c.merged.is_some() && c.kind == Kind::Game && (named_so(c) || began.is_none_or(|b| c.at < b)),
        kind: c.kind,
        fresh: fresh(c.at),
        live: out(k).is_some(),
        version: out(k).map_or(String::new(), |r| r.version.clone()),
        row: Row {
            day: clock.day(c.at),
            when: clock.hour(c.at),
            who,
            text: words(&c.text),
            end: if c.brought.is_empty() { String::new() } else { many(c.brought.len(), "commit") },
            good: true,
            whole: c.text.clone(),
            ..Row::default()
        },
        brought: c.brought.iter().map(|c| line(c, clock, now)).collect(),
    });
    // (What each brings, as the page Game counts them, not the branches they are in: the first page said 6 where that one said 16.)
    let of = |s: Stand| stems.iter().filter(|x| x.stand == s).map(|x| x.features.len()).sum::<usize>();
    let knots: Vec<Knot> = knots.collect();
    let (mut new, mut by) = (std::collections::BTreeSet::new(), BTreeMap::new());
    for (k, f) in knots.iter().filter(|k| k.fresh && k.front).flat_map(|k| k.features.iter().map(move |f| (k, f))) {
        if new.insert(f) {
            *by.entry(k.area).or_insert(0) += 1;
        }
    }
    let new = new.len();
    let mut news: Vec<(String, usize)> = by.into_iter().filter_map(|(a, n)| Some((r.trunk.features.get(a?)?.name.clone(), n))).collect();
    news.sort_by_key(|n| std::cmp::Reverse(n.1));
    let counts = vec![
        (of(Stand::Merging), "being merged"),
        (of(Stand::Waits), "waiting to be merged"),
        (of(Stand::Committed), "committed, not handed over"),
        (of(Stand::Written), "at work, not committed yet"),
        (of(Stand::Left), "left with work not merged"),
        (new, "new in the game since it was last played"),
    ];
    let areas = r.trunk.features.iter().map(|a| {
        let (now, later) = missing(r, a);
        Area {
            now,
            later,
            name: a.name.clone(),
            features: a.features.iter().map(|f| Feature { name: f.name.clone(), words: f.words.clone(), fresh: f.since.is_some_and(fresh) }).collect(),
            building: r.trunk.plans.iter().filter(|p| p.under == Under::Category(a.n)).flat_map(|p| p.phases.iter().filter(|x| x.at() == At::Now).map(|x| (p.name.clone(), x.name.clone()))).collect(),
        }
    });
    let words = |o: &Released| format!("{}, {}, {}", o.version, clock.day(o.at), clock.hour(o.at));
    let live = r.trunk.released.first().map(|now| {
        let to_come: std::collections::BTreeSet<&String> = knots.iter().filter(|k| k.front && !k.live).flat_map(|k| &k.features).collect();
        Live { when: words(now), to_come: to_come.len(), all: r.trunk.released.iter().map(|o| (o.clone(), words(o))).collect() }
    });
    Tree { live, trunk: trunk(r, now), areas: areas.collect(), played, knots, stems, counts, news, web: Web::default() }
}

/// What an area lacks: what its plans in hand bring, then what comes later. What a finished plan brought is there; a plan in hand of which nothing is said there, by its name.
fn missing(r: &Read, a: &crate::read::features::Area) -> (Vec<String>, Vec<String>) {
    let in_hand = |p: &crate::read::told::Plan| p.phases.iter().any(|x| x.at() == At::Now);
    let (mut now, mut later) = (Vec::new(), Vec::new());
    for (words, plan) in &a.to_come {
        match r.trunk.plans.iter().find(|p| p.name == *plan) {
            Some(p) if in_hand(p) => now.push(words.clone()),
            Some(p) if p.part() >= 1.0 => {}
            _ => later.push(words.clone()),
        }
    }
    let told = |p: &str| a.to_come.iter().any(|t| t.1 == p);
    now.extend(r.trunk.plans.iter().filter(|p| p.under == Under::Category(a.n) && in_hand(p) && !told(&p.name)).map(|p| p.name.clone()));
    (now, later)
}

/// The folders whose files being written are looked at: the trunk's, and those of the branches moved, or worked on, today.
pub fn looked(trunk: &crate::read::git::Trunk, sessions: &[Session], now: i64) -> Vec<PathBuf> {
    let live = |b: &&Branch| {
        let root = key(&b.tree.to_string_lossy());
        !root.is_empty() && (now - b.at < FORGOTTEN || sessions.iter().any(|s| now - s.last < FORGOTTEN && s.trees.contains(&root)))
    };
    let own = Some(trunk.tree.clone()).filter(|t| !t.as_os_str().is_empty());
    own.into_iter().chain(trunk.branches.iter().filter(live).map(|b| b.tree.clone())).collect()
}
