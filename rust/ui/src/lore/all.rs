//! The lore itself: every entry, what it is tied to, the timeline and the net map's places, read once from the file the site's own reader writes
//! (`docs/lore/in-the-game.json`, by `lore/game.js`). The pages are drawn from a `Lore`, whatever it holds: one with less in it shows less, and a word that
//! leads to an entry it has not is a plain word.
use std::collections::HashMap;

use egui::{Color32, Pos2, pos2};
use serde::Deserialize;

static OURS: &str = include_str!("../../../../docs/lore/in-the-game.json");

/// Words; words that lead to an entry; the episodes that say what comes before them, each with its entry.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Words(String),
    Link(usize, String),
    From(Vec<(String, Option<usize>)>),
}
pub type Fact = Vec<Part>;

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub also: Vec<String>,
    /// The others that a word of it means too: a people, its world and the episode of that name.
    pub same: Vec<usize>,
    pub volume: usize,
    pub section: usize,
    /// One thing told to each, the first saying what it is.
    pub facts: Vec<Fact>,
    /// What more is told of it, subject by subject.
    pub more: Vec<(String, Vec<Fact>)>,
    /// The entries whose own lines speak of it.
    pub by: Vec<usize>,
    /// Those it is tied to, the closest first, no episode among them.
    pub near: Vec<usize>,
    /// An episode's marks (`6.04`, `Atl 1.01`, `Ark`): one told in two parts on the same evening has two.
    pub marks: Vec<String>,
    /// On the net map: its middle, how large, and its people's place among `races`.
    pub spot: Option<Spot>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Pos2,
    pub round: f32,
    pub race: usize,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Volume {
    pub key: String,
    pub name: String,
    pub holds: String,
    pub sections: Vec<String>,
}
/// An event of the timeline.
#[derive(Clone, Debug, Default)]
pub struct Time {
    pub age: usize,
    pub when: String,
    /// How many years before the last of them, as far as a number is told.
    pub ago: Option<f64>,
    pub title: String,
    /// The lines it is on, and those that stop there; where a line comes out of another: the new one, then the one it leaves.
    pub on: Vec<usize>,
    pub ends: Vec<usize>,
    pub out: Vec<(usize, usize)>,
    pub what: Fact,
}
/// A show's episodes by season; its films are told apart.
#[derive(Clone, Debug, Default)]
pub struct Show {
    pub name: &'static str,
    pub seasons: Vec<(u32, Vec<String>)>,
}

#[derive(Clone, Debug, Default)]
pub struct Lore {
    pub volumes: Vec<Volume>,
    pub entries: Vec<Entry>,
    /// The peoples whose lines the timeline draws, from left to right, each with its colour.
    pub lines: Vec<(String, Color32)>,
    pub times: Vec<Time>,
    pub ages: Vec<String>,
    pub races: Vec<(String, Color32)>,
    /// Lines in a square 24 wide, by a volume's key.
    pub drawings: HashMap<String, Vec<Vec<Pos2>>>,
    /// The net map's links, each once.
    pub links: Vec<(usize, usize)>,
    pub episodes: HashMap<String, usize>,
    pub shows: Vec<Show>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum WrittenPart {
    Words(String),
    Link(String, String),
    From { from: Vec<String> },
}
#[derive(Deserialize)]
struct WrittenMore {
    name: String,
    facts: Vec<Vec<WrittenPart>>,
}
#[derive(Deserialize)]
struct WrittenEntry {
    id: String,
    name: String,
    kind: String,
    #[serde(default)]
    also: Vec<String>,
    #[serde(default)]
    same: Vec<String>,
    volume: usize,
    section: usize,
    facts: Vec<Vec<WrittenPart>>,
    #[serde(default)]
    more: Vec<WrittenMore>,
}
#[derive(Deserialize)]
struct WrittenTime {
    age: usize,
    when: String,
    ago: Option<f64>,
    title: String,
    on: Vec<usize>,
    ends: Vec<usize>,
    out: Vec<(usize, usize)>,
    what: Vec<WrittenPart>,
}
#[derive(Deserialize)]
struct WrittenLine {
    name: String,
}
#[derive(Deserialize)]
struct WrittenDrawing {
    name: String,
    lines: Vec<Vec<f32>>,
}
#[derive(Deserialize)]
struct Written {
    volumes: Vec<Volume>,
    entries: Vec<WrittenEntry>,
    episodes: HashMap<String, String>,
    lines: Vec<WrittenLine>,
    times: Vec<WrittenTime>,
    ages: Vec<String>,
    races: Vec<(String, String)>,
    map: HashMap<String, (f32, f32, usize)>,
    drawings: Vec<WrittenDrawing>,
}

/// What a fact says, its episodes left out.
pub fn words(f: &Fact) -> String {
    f.iter().map(|p| if let Part::Words(w) | Part::Link(_, w) = p { w.as_str() } else { "" }).collect()
}
impl Entry {
    /// All that is told of it.
    pub fn told(&self) -> impl Iterator<Item = &Fact> {
        self.facts.iter().chain(self.more.iter().flat_map(|m| &m.1))
    }
}

/// A season and an episode of it, from its mark: `Atl 1.01` is (1, 1).
fn number(mark: &str) -> Option<(u32, u32)> {
    let (a, b) = mark.rsplit(' ').next()?.split_once('.')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

impl Lore {
    /// The game's own, as its file has it.
    pub fn ours() -> Lore {
        Lore::read(OURS).unwrap_or_default()
    }
    pub fn read(text: &str) -> Result<Lore, String> {
        let w: Written = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let place: HashMap<String, usize> = w.entries.iter().enumerate().map(|(i, e)| (e.id.clone(), i)).collect();
        let episodes: HashMap<String, usize> = w.episodes.iter().filter_map(|(mark, id)| Some((mark.clone(), *place.get(id)?))).collect();
        let part = |p: WrittenPart| match p {
            WrittenPart::Words(words) => Part::Words(words),
            WrittenPart::Link(id, words) => place.get(&id).map_or(Part::Words(words.clone()), |i| Part::Link(*i, words)),
            WrittenPart::From { from } => Part::From(from.into_iter().map(|m| (m.clone(), episodes.get(&m).copied())).collect()),
        };
        let fact = |f: Vec<WrittenPart>| -> Fact { f.into_iter().map(part).collect() };
        let races: Vec<(String, Color32)> = w.races.into_iter().map(|(name, c)| (name, Color32::from_hex(&c).unwrap_or(Color32::GRAY))).collect();
        let mut entries: Vec<Entry> = w
            .entries
            .into_iter()
            .map(|e| Entry {
                spot: w.map.get(&e.id).map(|&(x, y, race)| Spot { at: pos2(x, y), round: 0.0, race: race.min(races.len().saturating_sub(1)) }),
                facts: e.facts.into_iter().map(fact).collect(),
                more: e.more.into_iter().map(|m| (m.name, m.facts.into_iter().map(fact).collect())).collect(),
                id: e.id,
                name: e.name,
                kind: e.kind,
                also: e.also,
                same: e.same.iter().filter_map(|id| place.get(id).copied()).collect(),
                volume: e.volume.min(w.volumes.len().saturating_sub(1)),
                section: e.section,
                ..Entry::default()
            })
            .collect();
        let mut marks: Vec<(&String, usize)> = episodes.iter().map(|(m, i)| (m, *i)).collect();
        marks.sort();
        marks.into_iter().for_each(|(m, i)| entries[i].marks.push(m.clone()));
        let links = tied(&mut entries);
        // (A people's line on the timeline has the colour it has on the net map.)
        let colour = |name: &str| races.iter().find(|r| r.0 == name).map_or(Color32::GRAY, |r| r.1);
        let lines = w.lines.into_iter().map(|l| (l.name.clone(), colour(&l.name))).collect();
        let times = w.times.into_iter().map(|t| Time { age: t.age, when: t.when, ago: t.ago, title: t.title, on: t.on, ends: t.ends, out: t.out, what: fact(t.what) }).collect();
        let drawn = |lines: Vec<Vec<f32>>| lines.iter().map(|l| l.chunks_exact(2).map(|p| pos2(p[0], p[1])).collect()).collect();
        let drawings = w.drawings.into_iter().map(|d| (d.name, drawn(d.lines))).collect();
        let shows = shows(&episodes);
        Ok(Lore { volumes: w.volumes, entries, lines, times, ages: w.ages, races, drawings, links, episodes, shows })
    }
    pub fn is_episode(&self, i: usize) -> bool {
        !self.entries[i].marks.is_empty()
    }
    /// The films' marks that are there, the first before SG-1's seasons (true) or the two after them.
    pub fn films(&self, first: bool) -> impl Iterator<Item = &'static str> {
        let all: &[&str] = if first { &["Film 1994"] } else { &["Ark", "Continuum"] };
        all.iter().copied().filter(|m| self.episodes.contains_key(*m))
    }
}

/// Every show's seasons, in order.
fn shows(episodes: &HashMap<String, usize>) -> Vec<Show> {
    let of = |(name, pre): (&'static str, &str)| {
        let mut all: Vec<((u32, u32), &String)> = episodes.keys().filter(|m| m.rsplit_once(' ').map_or("", |p| p.0) == pre).filter_map(|m| Some((number(m)?, m))).collect();
        all.sort();
        let mut seasons: Vec<(u32, Vec<String>)> = Vec::new();
        for ((season, _), mark) in all {
            if seasons.last().is_none_or(|s| s.0 != season) {
                seasons.push((season, Vec::new()));
            }
            seasons.last_mut().into_iter().for_each(|s| s.1.push(mark.clone()));
        }
        Show { name, seasons }
    };
    [("SG-1", ""), ("Atlantis", "Atl"), ("Universe", "Uni")].map(of).into_iter().filter(|s| !s.seasons.is_empty()).collect()
}

/// Who speaks of whom, whom each is most tied to (how often its own lines name them, and whether theirs name it: as the site's page has it, `lore/page/tied.js`),
/// and so how large it is on the net map. Gives that map's links.
fn tied(entries: &mut [Entry]) -> Vec<(usize, usize)> {
    let named: Vec<Vec<usize>> = entries.iter().map(|e| e.told().flatten().filter_map(|p| if let Part::Link(to, _) = p { Some(*to) } else { None }).collect()).collect();
    for (i, to) in named.iter().enumerate() {
        let from: Vec<usize> = entries[i].told().flatten().flat_map(|p| if let Part::From(all) = p { all.iter().filter_map(|m| m.1).collect() } else { Vec::new() }).collect();
        for to in to.iter().chain(&from).filter(|to| **to != i) {
            if entries[*to].by.last() != Some(&i) {
                entries[*to].by.push(i);
            }
        }
    }
    let mut links = Vec::new();
    for i in 0..entries.len() {
        let mut much: Vec<(usize, f32)> = Vec::new();
        for (to, n) in named[i].iter().map(|to| (*to, 2.0)).chain(entries[i].by.iter().map(|by| (*by, 1.5))) {
            if to == i || !entries[to].marks.is_empty() {
                continue;
            }
            match much.iter_mut().find(|m| m.0 == to) {
                Some(m) => m.1 += n,
                None => much.push((to, n)),
            }
        }
        // (Sorted without changing the order of those alike.)
        much.sort_by(|a, b| b.1.total_cmp(&a.1));
        entries[i].near = much.into_iter().map(|m| m.0).collect();
        if entries[i].marks.is_empty() {
            links.extend(entries[i].near.iter().filter(|to| **to > i).map(|to| (i, *to)));
        }
    }
    for e in entries {
        let n = e.near.len() as f32;
        e.spot.iter_mut().for_each(|s| s.round = 3.5 + 2.3 * n.sqrt());
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_file_is_read_whole() {
        let l = Lore::read(OURS).expect("the lore's file");
        assert!(l.entries.len() > 1000 && l.volumes.len() >= 17, "{} entries", l.entries.len());
        // (Not one word leads nowhere, nor one episode is unknown.)
        let lost = |f: &Fact| f.iter().any(|p| matches!(p, Part::From(all) if all.iter().any(|m| m.1.is_none())));
        assert!(!l.entries.iter().any(|e| e.told().any(lost)));
        assert_eq!(l.shows.iter().map(|s| (s.name, s.seasons.len())).collect::<Vec<_>>(), [("SG-1", 10), ("Atlantis", 5), ("Universe", 2)]);
        assert_eq!((l.films(true).count(), l.films(false).count()), (1, 2));
        // (On the net map, all that is linked there and nothing else, as the site's reader placed them.)
        let linked = l.links.iter().flat_map(|&(a, b)| [a, b]).collect::<std::collections::HashSet<_>>();
        let placed = l.entries.iter().enumerate().filter(|(_, e)| e.spot.is_some()).map(|(i, _)| i).collect();
        assert_eq!(linked, placed);
        // (Each volume has its drawing, each line its people's colour.)
        assert!(l.volumes.iter().all(|v| l.drawings.contains_key(super::super::drawn::key(&v.key))));
        assert!(!l.lines.is_empty() && l.lines.iter().all(|x| x.1 != Color32::GRAY));
    }
    #[test]
    fn what_names_it_ties_it_and_a_link_to_what_is_not_there_is_a_plain_word() {
        let text = r#"{"volumes":[{"key":"earth","name":"Earth","holds":"","sections":[""]}],
            "entries":[{"id":"a","name":"A","kind":"","volume":0,"section":0,"facts":[["Met ",["b","B"]," and ",["gone","C"],{"from":["1.02"]}]]},
            {"id":"b","name":"B","kind":"","volume":0,"section":0,"facts":[["Alone."]]},{"id":"e","name":"E","kind":"1.02","volume":0,"section":0,"facts":[["Of ",["a","A"]]]}],
            "episodes":{"1.02":"e"},"lines":[],"times":[],"ages":[],"races":[["X","ff0000"]],"map":{"a":[0,0,0],"b":[9,0,0]},"drawings":[]}"#;
        let l = Lore::read(text).expect("a small lore");
        let [a, b, e] = [0, 1, 2].map(|i| &l.entries[i]);
        assert_eq!(a.facts[0][3], Part::Words("C".into()));
        assert_eq!((a.near.as_slice(), b.near.as_slice(), e.near.as_slice()), (&[1][..], &[0][..], &[0][..]));
        assert_eq!((a.by.as_slice(), b.by.as_slice(), e.by.as_slice()), (&[2][..], &[0][..], &[0][..]));
        assert_eq!((l.links.as_slice(), words(&a.facts[0]).as_str()), (&[(0, 1)][..], "Met B and C"));
    }
}
