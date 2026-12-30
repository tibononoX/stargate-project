//! What came into the game, for its page (the owner, 2026-12-26: "The game tab needs full rework"): what each merge says it changes, which of the nine areas it is of, and the
//! pictures its session made of it: those handed over with it, else those shown to the owner with words that are the merge's too.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::Read;
use crate::clock::{DAY, HOUR, MINUTE};
use crate::read::git::{Commit, Kind};
use crate::read::pictured::Sent;
use crate::read::told::Under;

/// A picture of what came in: its file, its size in pixels, what its session said of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub file: PathBuf,
    pub size: [u32; 2],
    pub words: String,
}
/// How many one merge has at most.
const MOST: usize = 8;
/// So long after a merge its session may still show what it was; no longer before one.
const AFTER: i64 = 40 * MINUTE;
const BEFORE: i64 = 2 * DAY;
/// One word alike tells it of the same thing no longer before it than this: a day apart, two sheets of the same session both say "ground".
const SOON: i64 = 6 * HOUR;

/// What a merge says it changes, whole: without what git's own words say.
pub fn says(text: &str) -> String {
    let t = text.strip_prefix("Merge ").and_then(|rest| rest.split_once(": ")).map_or(text, |x| x.1);
    // (What is of the docs stands over it already.)
    let t = t.split_once("; the docs alone").map_or(t, |x| x.0).replace('`', "");
    super::first_large(t.strip_prefix("The Rust game: ").unwrap_or(&t).trim())
}

/// Words that say nothing of what a thing is of.
const COMMON: &str = "the and its for with from that this are was were has have had not but than then there their they them one two three first second third last next each every all any more most less no \
own new old now today before after left right top bottom middle row side picture game world place see seen show shown same what when where which who how out into over under off back again only still \
once made make take taken open close near far like look some few other place while both between them his her you your our can may will done does part whole minute hour metre four five six seven eight nine ten ticket";
/// A word without its last s.
fn root(word: &str) -> String {
    let low = word.to_lowercase();
    low.strip_suffix('s').unwrap_or(&low).to_string()
}
/// The words that say nothing, and those an area is known by, made ready once for all the merges.
pub struct Known {
    common: BTreeSet<String>,
    areas: BTreeMap<String, i64>,
}
impl Default for Known {
    fn default() -> Known {
        let areas = AREAS.iter().flat_map(|(n, words)| words.split(' ').map(|w| (root(w), *n)));
        Known { common: COMMON.split(' ').map(root).collect(), areas: areas.collect() }
    }
}
impl Known {
    /// A text's words that tell what it is of, by their roots.
    pub fn roots(&self, text: &str) -> BTreeSet<String> {
        let words = text.split(|c: char| !c.is_alphanumeric()).map(root);
        words.filter(|w| w.chars().count() >= 3 && !self.common.contains(w) && !w.chars().all(|c| c.is_ascii_digit())).collect()
    }
}
/// Not of the game as it is: something to choose from, or the show itself.
fn proposed(words: &str) -> bool {
    const SAID: [&str; 19] = [
        "outside the game",
        "stand-in",
        "drawing",
        "rough try",
        "in the game yet",
        "not the game",
        "idea",
        "propos",
        "mockup",
        "sketch",
        "draft",
        "judge the",
        "to choose",
        "you pick",
        "test viewer",
        "the film",
        "the movie",
        "from the show",
        "not in the game",
    ];
    let low = words.to_lowercase();
    SAID.iter().any(|s| low.contains(s))
}

/// Whether some words name a commit, by as much of its short name as is written.
pub(super) fn names(words: &str, id: &str) -> bool {
    let mut words = words.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| w.len() >= 7);
    words.any(|w| w.starts_with(id) || id.starts_with(w))
}
/// The merge that brought what a note names: one of its commits, or the branch's last as the merge itself writes it. It came after the note: those before are what
/// the piece caught up with (the owner, 2026-12-26: "it's not the right ones"; 8 of 23 stood with another's).
/// Where it names none that came in as it is (a catching up on top of the piece), its session's next.
fn handed(r: &Read, merges: &BTreeMap<&str, Vec<(usize, i64, BTreeSet<String>)>>, s: &Sent) -> Option<usize> {
    let trunk = &r.trunk.commits;
    let ids = s.note.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| w.len() >= 7 && w.chars().all(|c| c.is_ascii_hexdigit()) && w.chars().any(|c| c.is_ascii_digit()));
    let ids: Vec<&str> = ids.collect();
    // (The oldest that has it: a later merge's words may tell of it again.)
    let named = trunk.iter().rposition(|c| c.merged.is_some() && c.at > s.at && ids.iter().any(|id| c.brought.iter().any(|b| names(id, &b.id)) || c.text.split_once(" into ").is_some_and(|t| names(t.0, id))));
    let next = || merges.get(super::named(r, &s.who)?.title.as_str())?.iter().find(|m| m.1 > s.at && m.1 - s.at < BEFORE).map(|m| m.0);
    named.or_else(next)
}
/// The merge of its session's that some pictures shown to the owner are of, by the words both have, and how many: the one after them, the next, or the one just before.
fn shown(merges: &[(usize, i64, BTreeSet<String>)], known: &Known, s: &Sent) -> Option<(usize, usize)> {
    if proposed(&s.words) {
        return None;
    }
    let own = known.roots(&s.words);
    // (Those of a session come from its first merge to its last.)
    let next = merges.iter().position(|m| m.1 > s.at).unwrap_or(merges.len());
    let near = |m: &&(usize, i64, BTreeSet<String>)| (m.1 - s.at) < BEFORE && s.at - m.1 < AFTER;
    let of = [merges.get(next), merges.get(next + 1), next.checked_sub(1).and_then(|k| merges.get(k))];
    // (The first of those alike.)
    let alike = of.into_iter().flatten().filter(near).map(|m| (m.0, m.2.intersection(&own).count(), m.1 - s.at)).filter(|m| m.1 > 1 || m.1 == 1 && m.2 < SOON).map(|m| (m.0, m.1));
    alike.reduce(|a, b| if b.1 > a.1 { b } else { a })
}
/// The pictures of each of the trunk's commits, `who` their sessions by title.
pub fn pictures(r: &Read, known: &Known, who: &[String]) -> Vec<Vec<Picture>> {
    let trunk = &r.trunk.commits;
    let mut merges: BTreeMap<&str, Vec<(usize, i64, BTreeSet<String>)>> = BTreeMap::new();
    for (k, c) in trunk.iter().enumerate().rev().filter(|(_, c)| c.merged.is_some()) {
        let told = format!("{} {}", says(&c.text), super::branches::came(c).join(" "));
        merges.entry(&who[k]).or_default().push((k, c.at, known.roots(&told)));
    }
    let mut found: Vec<Vec<(usize, i64, &Sent)>> = vec![Vec::new(); trunk.len()];
    // (One shown to the owner that was handed over too is of that piece, whatever its words are like.)
    let mut given: BTreeMap<&PathBuf, Option<usize>> = BTreeMap::new();
    for s in r.pictured.iter().filter(|s| !s.note.is_empty()) {
        let of = handed(r, &merges, s);
        given.extend(s.files.iter().map(|f| (&f.0, of)));
    }
    for s in r.pictured {
        let one = if let Some(k) = s.files.iter().filter(|_| s.note.is_empty()).find_map(|f| given.get(&f.0)) {
            k.map(|k| (k, 1))
        } else if s.note.is_empty() {
            r.tokens.names.get(&s.who).and_then(|title| shown(merges.get(title.as_str())?, known, s))
        } else {
            handed(r, &merges, s).map(|k| (k, usize::MAX))
        };
        if let Some((k, alike)) = one {
            found[k].push((alike, s.at, s));
        }
    }
    let all = found.into_iter().map(|mut of| {
        of.sort_by_key(|(alike, at, _)| (std::cmp::Reverse(*alike), std::cmp::Reverse(*at)));
        // (A conversation copied showed them twice.)
        let mut met = BTreeSet::new();
        let each = of.iter().flat_map(|(_, _, s)| s.files.iter().map(|(file, size)| Picture { file: file.clone(), size: *size, words: s.words.clone() }));
        each.filter(|p| met.insert(p.file.clone())).take(MOST).collect()
    });
    all.collect()
}

/// What each area is known by, where its session's plans don't tell.
const AREAS: [(i64, &str); 8] = [
    (1, "land ground mountain hill river lake ice glacier stone rock snow soil moss sand bog shore volcano crater mud stick crack earth terrain"),
    (2, "tree grass plant leaf leave bush wood bark creeping creeper liana mushroom forest crown cactu cacti reed trunk flower"),
    (3, "sun star light sky moon planet shadow night northern galaxy pulsar magnetar eclipse dusk orbit space clock"),
    (4, "rain cloud fog storm weather"),
    (5, "gate wormhole dhd kawoosh dial walk arrival chevron stargate"),
    (6, "jumper hud pod ramp cabin flight climb windshield seat spaceship tak cockpit hull"),
    (7, "sound heard hear bird footstep song voice louder"),
    (9, "frame load loading start faster quicker smoother lighter controller menu option key crash browser fast timing cost"),
];
/// Those of things in the world; the others are how it is heard, made and run, of any of them.
const THINGS: std::ops::RangeInclusive<i64> = 1..=6;
/// Which of the nine areas a merge is of: the one its session is named after (the owner, 2026-12-27: "stuff coming from the Game - Spaceships sessions should be
/// labeled as Spaceships"); else that of its session's plans, where they are of one, but for a merge named by
/// another's things alone and that says more of them (a DHD, by the session that has the Tel'tak); else the one whose words it, its names and its session have the most of.
pub fn area(r: &Read, known: &Known, who: &str, c: &Commit) -> Option<i64> {
    match c.kind {
        Kind::Docs => return None,
        // (The game's own editor, of the tools.)
        Kind::Tool => return ["editor", "tuner", "ascended"].iter().any(|w| format!("{who} {}", c.text).to_lowercase().contains(w)).then_some(8),
        Kind::Game => {}
    }
    let called = who.rsplit(" - ").next().unwrap_or(who);
    if let Some(a) = r.trunk.features.iter().find(|a| a.name.eq_ignore_ascii_case(called)) {
        return Some(a.n);
    }
    let plans = r.trunk.hands.iter().filter(|h| h.who == who).filter_map(|h| r.trunk.plans.iter().find(|p| p.name == h.plan));
    let own: BTreeSet<i64> = plans.filter_map(|p| if let Under::Category(n) = p.under { Some(n) } else { None }).collect();
    let names = super::branches::came(c).join(" ");
    let tally = |texts: &[(&str, usize)]| {
        let mut by: BTreeMap<i64, usize> = BTreeMap::new();
        for (text, weighs) in texts {
            for n in known.roots(text).iter().filter_map(|w| known.areas.get(w)) {
                *by.entry(*n).or_default() += weighs;
            }
        }
        by
    };
    let most = |by: &BTreeMap<i64, usize>, of: &dyn Fn(i64) -> bool| by.iter().filter(|x| of(*x.0)).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|x| *x.0);
    let says = says(&c.text);
    if let (1, Some(n)) = (own.len(), own.first()) {
        let (named, all) = (tally(&[(&names, 1)]), tally(&[(&says, 1), (&names, 2)]));
        let other = if THINGS.contains(n) && !named.contains_key(n) { most(&named, &|k| THINGS.contains(&k)) } else { None };
        return other.filter(|o| all.get(o) > all.get(n)).or(Some(*n));
    }
    most(&tally(&[(&says, 1), (&names, 2), (called, 3)]), &|n| own.is_empty() || own.contains(&n))
}
