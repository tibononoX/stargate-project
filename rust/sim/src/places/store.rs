//! The player's own places, all in one store (docs/rust-plan/31-the-maps/05-marks.md): marks, each with its place, its name and its icon, held by where they are nested, so that
//! what asks for one world's reads that world's alone; as many as one makes, none ever dropped. As text: a first line that says what it is, then a line a change, the last of a mark
//! being the one that holds: a mark made or changed adds its line at the file's end, one taken off a `gone` line; the file is tidied (`written`) as the game opens. What cannot be
//! read, a line or a part of one that a later game wrote, is kept as it is and written back.
use core::fmt::Write;
use std::collections::BTreeMap;

use super::{Key, Place, Spot, V3, way};
use crate::way::{To, What};

/// Its first line, its number after it. A file of a later number is read for what is known of it.
const KIND: &str = "stargate places ";
const NUMBER: u32 = 1;
/// A name is so many letters at the most.
pub const LETTERS: usize = 24;

/// What a mark is shown by: the player's to choose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Icon {
    #[default]
    Pin,
    Water,
    Height,
    Wood,
    Ruin,
    Danger,
    Ship,
    Camp,
    View,
    Find,
    Question,
    /// The address book's: a bookmark.
    Star,
}
impl Icon {
    pub const ALL: [Icon; 12] =
        [Icon::Pin, Icon::Water, Icon::Height, Icon::Wood, Icon::Ruin, Icon::Danger, Icon::Ship, Icon::Camp, Icon::View, Icon::Find, Icon::Question, Icon::Star];
    pub fn name(self) -> &'static str {
        ["Pin", "Water", "Height", "Wood", "Ruin", "Danger", "Ship", "Camp", "View", "Find", "Question", "Star"][self as usize]
    }
    fn read(t: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|i| i.name().eq_ignore_ascii_case(t))
    }
    /// The one for what is there, in the land's words.
    pub fn of(fact: &str) -> Icon {
        let said = fact.to_lowercase();
        let any = |words: &[&str]| words.iter().any(|w| said.contains(w));
        if any(&["sea", "lake", "river", "water", "delta", "fjord", "spring", "shore", "beach"]) {
            Icon::Water
        } else if any(&["volcano", "peak", "crater", "caldera", "mountain", "canyon"]) {
            Icon::Height
        } else if any(&["forest", "wood", "taiga", "jungle"]) {
            Icon::Wood
        } else {
            Icon::Pin
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// Its own for good, given by who makes it: two copies of the game open at once never give the same.
    pub id: u64,
    pub place: Place,
    pub name: Box<str>,
    pub icon: Icon,
    /// On the compass, on foot.
    pub shown: bool,
    /// What was there, in the land's words; nothing: not said.
    pub fact: Box<str>,
    /// When it was made: the real moment, ms.
    pub made: f64,
    /// The land's rules it was last seen under.
    pub land: u32,
    /// Its body's name, as the map says it: should its place in its system ever change.
    pub body: Box<str>,
    /// What a later game wrote of it, as it was read.
    rest: Box<str>,
}
impl Mark {
    pub fn new(id: u64, place: Place, name: &str) -> Mark {
        Mark { id, place, name: clean(name, LETTERS), icon: Icon::Pin, shown: false, fact: "".into(), made: 0.0, land: 0, body: "".into(), rest: "".into() }
    }
    pub fn with(self, fact: &str, body: &str, (made, land): (f64, u32)) -> Mark {
        Mark { icon: Icon::of(fact), fact: clean(fact, usize::MAX), body: clean(body, usize::MAX), made, land, ..self }
    }
    pub fn named(self, name: &str) -> Mark {
        Mark { name: clean(name, LETTERS), ..self }
    }
    /// By that icon, whatever a later game had given it.
    pub fn iconed(self, icon: Icon) -> Mark {
        let rest: String = self.rest.split('\t').filter(|p| !p.is_empty() && !p.starts_with("icon=")).flat_map(|p| ["\t", p]).collect();
        Mark { icon, rest: rest.into(), ..self }
    }
    pub fn showing(self, shown: bool) -> Mark {
        Mark { shown, ..self }
    }
    /// Whether the land it is on was made by other rules than these when it was last looked at. (A place in space has none.)
    pub fn moved(&self, land: u32) -> bool {
        matches!(self.place.spot, Some(Spot::On { .. })) && self.land != land
    }
    fn line(&self) -> String {
        let mut t = format!("mark {:x}\t{}\tname={}\ticon={}", self.id, self.place, self.name, self.icon.name().to_lowercase());
        if self.shown {
            t += "\tshown=yes";
        }
        for (what, said) in [("fact", &self.fact), ("body", &self.body)] {
            if !said.is_empty() {
                let _ = write!(t, "\t{what}={said}");
            }
        }
        let _ = write!(t, "\tmade={}\tland={}", self.made, self.land);
        // (What a later game says last holds over what this one makes of it.)
        t += &self.rest;
        t
    }
    fn read(t: &str) -> Option<Mark> {
        let mut parts = t.strip_prefix("mark ")?.split('\t');
        let id = u64::from_str_radix(parts.next()?, 16).ok()?;
        let mut m = Mark::new(id, Place::read(parts.next()?)?, "");
        let mut rest = String::new();
        for part in parts {
            let known = match part.split_once('=') {
                Some(("name", v)) => {
                    m.name = clean(v, usize::MAX);
                    Some(())
                }
                Some(("icon", v)) => Icon::read(v).map(|i| m.icon = i),
                Some(("shown", v)) => {
                    m.shown = v == "yes";
                    Some(())
                }
                Some(("fact", v)) => {
                    m.fact = v.into();
                    Some(())
                }
                Some(("body", v)) => {
                    m.body = v.into();
                    Some(())
                }
                Some(("made", v)) => v.parse().ok().filter(|v: &f64| v.is_finite()).map(|v| m.made = v),
                Some(("land", v)) => v.parse().ok().map(|v| m.land = v),
                _ => None,
            };
            if known.is_none() {
                let _ = write!(rest, "\t{part}");
            }
        }
        m.rest = rest.into();
        Some(m)
    }
}
/// Words fit for a line: no tab nor line's end, so many letters at the most.
fn clean(t: &str, most: usize) -> Box<str> {
    let plain: String = t.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).take(most).collect();
    plain.trim_end().into()
}

/// What is done to the store: a mark made, or put in the place of the one of its id; one taken off; a destination set, or let go.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Put(Mark),
    Gone(u64),
    To(Option<To>),
}
impl Change {
    /// The line it adds at the file's end.
    pub fn line(&self) -> String {
        match self {
            Change::Put(m) => m.line(),
            Change::Gone(id) => format!("gone {id:x}"),
            Change::To(to) => To::line(to.as_ref()),
        }
    }
    fn read(t: &str) -> Option<Change> {
        if let Some(to) = To::read(t) {
            return Some(Change::To(to));
        }
        match t.strip_prefix("gone ") {
            Some(id) => u64::from_str_radix(id, 16).ok().map(Change::Gone),
            None => Mark::read(t).map(Change::Put),
        }
    }
}

/// A system's marks: the system's own, and each of its bodies'.
#[derive(Clone, Debug, Default)]
struct Within {
    own: Vec<u64>,
    bodies: BTreeMap<Box<str>, Vec<(u64, [f32; 3])>>,
}

#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// Its first line, where it was not this game's.
    head: Option<Box<str>>,
    all: BTreeMap<u64, Mark>,
    /// Where one goes; none: nowhere set.
    pub to: Option<To>,
    within: BTreeMap<Key, Within>,
    /// Those shown on foot, wherever they are: few, and asked for each frame.
    shown: Vec<u64>,
    /// Lines that could not be read, as they are.
    others: Vec<Box<str>>,
    /// How many lines of changes were read or added since it was tidied.
    lines: usize,
    /// How many times it has changed: who shows some of it looks again when this moves.
    pub changes: u32,
}
impl Marks {
    /// A file's text. None: it is no file of places at all, and is not to be written over.
    pub fn read(t: &str) -> Option<Marks> {
        if t.trim().is_empty() {
            return Some(Marks::default());
        }
        let (first, rest) = t.split_once('\n').unwrap_or((t, ""));
        let first = first.trim_end();
        let number: u32 = first.strip_prefix(KIND)?.trim().parse().ok()?;
        let mut m = Marks { head: (number != NUMBER).then(|| first.into()), ..Marks::default() };
        m.read_on(rest);
        Some(m)
    }
    /// More of its lines, as another copy of the game added them.
    pub fn read_on(&mut self, t: &str) {
        for l in t.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
            match Change::read(l) {
                Some(c) => self.does(c),
                None => {
                    self.others.push(l.into());
                    self.lines += 1;
                }
            }
        }
    }
    /// All of it, tidied: a line a mark, in the order of their making, then what could not be read.
    pub fn written(&self) -> String {
        let mut t = self.head.as_deref().map_or_else(|| format!("{KIND}{NUMBER}"), str::to_string);
        t.push('\n');
        let mut all: Vec<&Mark> = self.all.values().collect();
        all.sort_by(|a, b| a.made.total_cmp(&b.made).then(a.id.cmp(&b.id)));
        for m in all {
            t += &m.line();
            t.push('\n');
        }
        if self.to.is_some() {
            t += &To::line(self.to.as_ref());
            t.push('\n');
        }
        for l in &self.others {
            t += l;
            t.push('\n');
        }
        t
    }
    /// Whether its file holds many more lines than it needs.
    pub fn untidy(&self) -> bool {
        self.lines > 2 * (self.all.len() + self.others.len()) + 64
    }
    pub fn does(&mut self, c: Change) {
        self.lines += 1;
        self.changes = self.changes.wrapping_add(1);
        match c {
            Change::Put(m) => {
                self.out(m.id);
                let within = self.within.entry(m.place.system.key()).or_default();
                match &m.place.body {
                    None => within.own.push(m.id),
                    Some(b) => within.bodies.entry(b.clone()).or_default().push((m.id, faced(&m.place))),
                }
                if m.shown {
                    self.shown.push(m.id);
                }
                self.all.insert(m.id, m);
            }
            Change::Gone(id) => {
                self.out(id);
                self.to.take_if(|to| to.what == What::Mark(id));
            }
            Change::To(to) => self.to = to,
        }
    }
    fn out(&mut self, id: u64) {
        let Some(m) = self.all.remove(&id) else { return };
        self.shown.retain(|i| *i != id);
        let key = m.place.system.key();
        let Some(within) = self.within.get_mut(&key) else { return };
        match &m.place.body {
            None => within.own.retain(|i| *i != id),
            Some(b) => {
                let left = within.bodies.get_mut(b).is_some_and(|on| {
                    on.retain(|(i, _)| *i != id);
                    !on.is_empty()
                });
                if !left {
                    within.bodies.remove(b);
                }
            }
        }
        if within.own.is_empty() && within.bodies.is_empty() {
            self.within.remove(&key);
        }
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    pub fn get(&self, id: u64) -> Option<&Mark> {
        self.all.get(&id)
    }
    /// Those of a system itself, none of its bodies': its bookmark among them.
    pub fn of_system(&self, system: Key) -> impl Iterator<Item = &Mark> {
        self.within.get(&system).into_iter().flat_map(|w| &w.own).filter_map(|id| self.all.get(id))
    }
    /// Those on a body and in space beside it.
    pub fn on(&self, system: Key, body: &str) -> impl Iterator<Item = &Mark> {
        self.body(system, body).iter().filter_map(|(id, _)| self.all.get(id))
    }
    /// Those of a body that are shown on foot.
    pub fn shown_on(&self, system: Key, body: &str) -> impl Iterator<Item = &Mark> {
        self.shown.iter().filter_map(|id| self.all.get(id)).filter(move |m| m.place.system.key() == system && m.place.body.as_deref() == Some(body))
    }
    fn body(&self, system: Key, body: &str) -> &[(u64, [f32; 3])] {
        self.within.get(&system).and_then(|w| w.bodies.get(body)).map_or(&[], Vec::as_slice)
    }
    /// How many a system has on its bodies, and on each of them: counted as they were made, nothing read through.
    pub fn many(&self, system: Key) -> usize {
        self.within.get(&system).map_or(0, |w| w.bodies.values().map(Vec::len).sum())
    }
    pub fn many_on(&self, system: Key, body: &str) -> usize {
        self.body(system, body).len()
    }
    /// The nearest of a body's to a way from its middle (`places::way`), so many at the most, the nearest first.
    pub fn nearest(&self, system: Key, body: &str, to: V3, most: usize) -> Vec<&Mark> {
        let mut near = Vec::with_capacity(most);
        self.nearest_in(&mut near, (system, body), to, most);
        near.iter().filter_map(|(_, id)| self.all.get(id)).collect()
    }
    /// The same in room already made: each its number, the nearer the less the figure before it. Asks for no memory where the room holds so many.
    pub fn nearest_in(&self, near: &mut Vec<(f32, u64)>, (system, body): (Key, &str), to: V3, most: usize) {
        let to = to.map(|v| v as f32);
        near.clear();
        for (id, w) in self.body(system, body) {
            // (The gap between the two ways, not how alike they are: that one says no difference under some 3 km, in numbers this short.)
            let far = (w[0] - to[0]).powi(2) + (w[1] - to[1]).powi(2) + (w[2] - to[2]).powi(2);
            if near.len() == most && near.last().is_none_or(|l| l.0 <= far) {
                continue;
            }
            near.truncate(most.saturating_sub(1));
            near.insert(near.partition_point(|n| n.0 <= far), (far, *id));
        }
    }
    /// The bookmark of a system, if it has one: the star of the address book.
    pub fn star(&self, system: Key) -> Option<&Mark> {
        self.of_system(system).find(|m| m.icon == Icon::Star)
    }
    /// A name for a new mark on a body: what is there and the first number free, "Lake 3".
    pub fn name_for(&self, place: &Place, fact: &str) -> String {
        let what = fact.split(['·', ',']).next().unwrap_or("").trim();
        let mut letters = what.chars();
        let what: String = letters.next().map_or_else(|| "Mark".into(), |c| c.to_uppercase().chain(letters).take(LETTERS - 6).collect());
        let taken: Vec<u32> = self.on(place.system.key(), place.body.as_deref().unwrap_or("")).filter_map(|m| m.name.strip_prefix(&*what)?.trim().parse().ok()).collect();
        let n = taken.iter().max().map_or(1, |n| n.saturating_add(1));
        format!("{what} {n}")
    }
}
/// The way to it from its body's middle; nought where it is no spot of the ground.
fn faced(p: &Place) -> [f32; 3] {
    match p.spot {
        Some(Spot::On { lat, lon, .. }) => way([lat, lon]).map(|v| v as f32),
        _ => [0.0; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{Star, System};

    fn spot(id: u64, world: &str, lat: f64, lon: f64) -> Mark {
        Mark::new(id, Place::world(world).unwrap().on(lat, lon, 0.0), &format!("Lake {id}")).with("frozen lake", "World 3000", (id as f64, 5))
    }
    fn of(all: impl IntoIterator<Item = Mark>) -> Marks {
        let mut m = Marks::default();
        all.into_iter().for_each(|a| m.does(Change::Put(a)));
        m
    }

    /// Those put on the compass are had by their body, till they are taken off it or off the map; it is written and read the same.
    #[test]
    fn marks_shown_on_foot_are_had_by_their_body() {
        let mut m = of([spot(1, "3000", 1.0, 2.0).showing(true), spot(2, "3000", 3.0, 4.0), spot(3, "3000,1", 3.0, 4.0).showing(true)]);
        let key = Place::world("3000").unwrap().system.key();
        let on = |m: &Marks, body: &str| m.shown_on(key, body).map(|a| a.id).collect::<Vec<_>>();
        let moon = Place::world("3000,1").unwrap().body.unwrap();
        assert_eq!([on(&m, ""), on(&m, &moon)], [vec![1], vec![3]]);
        assert_eq!(on(&Marks::read(&m.written()).unwrap(), ""), [1]);
        let again = m.get(2).unwrap().clone().showing(true);
        m.does(Change::Put(again));
        let off = m.get(1).unwrap().clone().showing(false);
        m.does(Change::Put(off));
        assert_eq!(on(&m, ""), [2]);
        m.does(Change::Gone(2));
        assert!(on(&m, "").is_empty());
    }
    /// Where one goes is a line of the same file, the last one's holding; the mark gone to taken off, it is let go.
    #[test]
    fn a_destination_goes_with_its_mark() {
        let mut m = of([spot(1, "3000", 1.0, 2.0), spot(2, "3000", 3.0, 4.0)]);
        let to = |id: u64| To::new(Place::world("3000").unwrap().on(1.0, 2.0, 0.0), What::Mark(id), "Lake");
        m.does(Change::To(Some(to(1))));
        assert_eq!(Marks::read(&m.written()).unwrap().to, Some(to(1)));
        m.does(Change::Gone(2));
        assert!(m.to.is_some());
        m.read_on(&format!("{}\n{}\n", Change::To(Some(to(2))).line(), Change::To(Some(to(1))).line()));
        assert_eq!(m.to, Some(to(1)));
        m.does(Change::Gone(1));
        assert_eq!((m.to.clone(), Marks::read(&m.written()).unwrap().to), (None, None));
    }
    /// At every depth, a star with no gate and a spot in space among them: written and read the same.
    #[test]
    fn marks_written_are_read_the_same() {
        let star = System::Star(Star { kind: 2, cube: [4, 5, -6], nth: 1, at: [1.0, 2.0, 3.0] });
        let space = Place { spot: Some(Spot::Space { way: [0.0, 1.0, 0.0], far: 2.5e7 }), ..Place::world("3000,1").unwrap() };
        let mut m = of([
            Mark { icon: Icon::Star, ..Mark::new(1, Place::system(System::Gate(41)), "Chulak") },
            Mark::new(2, Place::system(star), "No gate"),
            Mark::new(3, Place::world("3000,2").unwrap(), "A moon"),
            Mark { shown: true, ..spot(4, "3000", 12.345_678_9, -5.0) },
            Mark::new(5, space, "Beside it\tand\nmore"),
        ]);
        let again = Marks::read(&m.written()).unwrap();
        assert_eq!(again.all, m.all);
        assert_eq!(&*again.get(5).unwrap().name, "Beside it and more");
        assert_eq!(again.get(4).unwrap().icon, Icon::Water, "by what is there");
        assert_eq!((again.many(Key::Gate(3000)), again.many_on(Key::Gate(3000), ""), again.star(Key::Gate(41)).map(|m| m.id)), (3, 1, Some(1)));
        // (Renamed, taken off: a line each at the end, the last holds.)
        let mut file = m.written();
        for c in [Change::Put(m.get(4).unwrap().clone().named("Home")), Change::Gone(1)] {
            let line = c.line();
            assert!(!line.contains('\n'));
            file += &format!("{line}\n");
            m.does(c);
        }
        let again = Marks::read(&file).unwrap();
        assert_eq!((again.all.clone(), again.len()), (m.all.clone(), 4));
        assert!(again.star(Key::Gate(41)).is_none());
    }

    /// A later game's file: what this one knows of it is read, all the rest written back as it was, also after a change of ours.
    #[test]
    fn a_later_game_s_file_is_written_back_whole() {
        let lines = ["mark a\t3000 1.0000000N 2.0000000E\tname=Cave\ticon=cave\tshown=yes\tmade=7\tland=9\tglow=green", "mark b\t3000 1.0N 2.0E floor 3\tname=Below", "route 5 6 7"];
        let mut m = Marks::read(&format!("stargate places 2\n{}\n", lines.join("\n"))).unwrap();
        assert_eq!((m.len(), m.get(10).unwrap().icon, m.get(10).unwrap().shown), (1, Icon::Pin, true));
        let named = m.get(10).unwrap().clone().named("My cave");
        m.does(Change::Put(named));
        let t = m.written();
        assert!(t.starts_with("stargate places 2\n") && t.contains(lines[1]) && t.contains(lines[2]), "{t}");
        assert!(t.contains("name=My cave") && t.contains("\ticon=cave") && t.contains("\tglow=green"), "{t}");
        let ours = m.get(10).unwrap().clone().iconed(Icon::Camp).line();
        assert!(ours.contains("icon=camp") && !ours.contains("icon=cave") && ours.contains("glow=green"), "{ours}");
        assert!(Marks::read("{\"else\": 1}").is_none(), "another file: not ours to write over");
        assert!(Marks::read("").is_some_and(|m| m.is_empty()));
    }

    /// The nearest first, a few steps apart too.
    #[test]
    fn the_nearest_come_first_however_near() {
        let m = of([spot(1, "3000", -4.7800, 109.2711), spot(2, "3000", -4.78269, 109.27186), spot(3, "3000", -4.78263, 109.27182)]);
        let near = m.nearest(Key::Gate(3000), "", way([-4.7816, 109.2716]), 8);
        assert_eq!(near.iter().map(|m| m.id).collect::<Vec<_>>(), [3, 2, 1]);
    }

    /// Names go on from the last number of their kind on that body.
    #[test]
    fn a_new_mark_is_named_by_what_is_there() {
        let mut m = of([spot(1, "3000", 1.0, 1.0), spot(2, "3000", 2.0, 2.0), spot(3, "3000,1", 2.0, 2.0)]);
        let here = Place::world("3000").unwrap();
        assert_eq!(["lake", "taiga", "", "volcano · 3,000 m"].map(|f| m.name_for(&here, f)), ["Lake 3", "Taiga 1", "Mark 1", "Volcano 1"]);
        m.does(Change::Gone(1));
        assert_eq!(m.name_for(&here, "lake"), "Lake 3");
        assert!(m.get(2).unwrap().moved(6) && !m.get(2).unwrap().moved(5));
    }

    /// A hundred thousand: none dropped, a world's found without reading the others', one more a line of its own.
    #[test]
    fn a_hundred_thousand_marks_are_held() {
        const MANY: u64 = 100_000;
        let world = |k: u64| if k.is_multiple_of(10) { "3000".to_string() } else { format!("{},{}", k % 700, k % 5) };
        let m = of((0..MANY).map(|k| spot(k, &world(k), (k % 1799) as f64 * 0.1 - 89.9, (k % 3599) as f64 * 0.1 - 179.9)));
        let file = m.written();
        let mut again = Marks::read(&file).unwrap();
        assert_eq!((again.len(), again.many_on(Key::Gate(3000), "")), (MANY as usize, MANY as usize / 10));
        assert!(!again.untidy());
        let near = again.nearest(Key::Gate(3000), "", way([10.0, 20.0]), 24);
        let far = |m: &Mark| match m.place.spot {
            Some(Spot::On { lat, lon, .. }) => super::super::between(way([lat, lon]), way([10.0, 20.0]), 1.0),
            _ => f64::MAX,
        };
        let last = far(near[23]);
        assert_eq!(near.len(), 24);
        assert!(near.windows(2).all(|w| far(w[0]) <= far(w[1]) + 1e-3));
        assert!(again.on(Key::Gate(3000), "").filter(|m| far(m) < last - 1e-3).count() <= 24);
        let c = Change::Put(spot(MANY, "3000", 0.0, 0.0));
        assert_eq!(c.line().lines().count(), 1);
        again.does(c);
        assert_eq!(again.len(), MANY as usize + 1);
        println!("{} bytes a mark in the file", file.len() / MANY as usize);
    }
}
