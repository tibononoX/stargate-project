//! The places of a world the jumper tells of: what stands out on it (`world::tiles::sights`: the greatest few of each kind; the owner, 2026-12-26: "POIs should really
//! be stuff that stands out"), each said, then read on its true ground one by one on a job's thread: a peak's own summit, a glacier's own end, the height of all
//! (rust/docs/systems/the-jumpers-hud-places.md).
use core::fmt::Write;
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use forms::caves::sheets::Cave;
use world::caves::Site;
use world::caves::few::starts;
use world::map::volcanoes::State;
use world::numbers::covers::COVERS;
pub use world::tiles::sights::Kind;
use world::tiles::sights::sights;
use world::worlds::Placed;

use crate::displays::heights::{Reads, level};
use crate::hud_modes::has_gate;
use crate::hud_painter::Words;

type V3 = [f64; 3];
/// So many caves are looked for all over a world, its gate's among them; so many told of at the most, with those come near; how wide one is said to be, km.
const CAVES: usize = 8;
const MET: usize = 24;
const CAVE: f64 = 0.1;

/// A place of the land: its way from the planet's middle (the land's frame), how high (m over the gate's ground), what it is, its one fact, how big (km); its kind and
/// how great it is of it; whether it is told of: not a glacier till its ice is found, nor a cave till it is.
#[derive(Clone, Copy)]
pub struct Place {
    pub way: V3,
    pub high: f64,
    pub what: &'static str,
    pub fact: Words,
    pub size: f64,
    pub kind: Kind,
    great: f64,
    state: Option<State>,
    /// What a cave is called, by what it is in; nothing for any other.
    rock: &'static str,
    pub there: bool,
}

/// What it is called: the greatest of its kind of several, and any other.
fn called(k: Kind) -> [&'static str; 2] {
    match k {
        Kind::Burning => ["Erupting volcano"; 2],
        Kind::Volcano => ["Highest volcano", "Volcano"],
        Kind::Caldera => ["Widest caldera", "Caldera"],
        Kind::Crater => ["Widest crater", "Crater"],
        Kind::Basin => ["Widest basin", "Basin"],
        Kind::Canyon => ["Deepest canyon", "Canyon"],
        Kind::Peak => ["Highest peak", "Peak"],
        Kind::Glacier => ["Glacier"; 2],
        Kind::Delta => ["Greatest delta", "Delta"],
        Kind::Fjord => ["Deepest fjord", "Fjord"],
        Kind::Lake => ["Largest lake", "Lake"],
        Kind::SaltLake => ["Largest salt lake", "Salt lake"],
        Kind::FrozenLake => ["Largest frozen lake", "Frozen lake"],
        Kind::SaltFlat => ["Largest salt flat", "Salt flat"],
        Kind::Springs => ["Hot springs"; 2],
        // (By what it is in, `cave`.)
        Kind::Cave => ["Cave"; 2],
    }
}
/// Its fact, of its own numbers.
fn fact(p: &Place) -> Words {
    let mut w = Words::default();
    let great = |w: &mut Words, after: &str| {
        w.grouped(p.great);
        let _ = w.write_str(after);
    };
    match p.kind {
        Kind::Volcano => {
            let state = match p.state {
                Some(State::Active) => "active · ",
                Some(State::Dormant) => "dormant · ",
                _ => "extinct · ",
            };
            let _ = w.write_str(state);
            great(&mut w, " m");
        }
        Kind::Peak | Kind::Burning => great(&mut w, " m"),
        Kind::Glacier => {
            let _ = w.write_str("ends at ");
            great(&mut w, " m");
        }
        Kind::Caldera | Kind::Crater | Kind::Basin => great(&mut w, " km wide"),
        Kind::Canyon | Kind::Fjord => great(&mut w, " m deep"),
        Kind::Delta => great(&mut w, " km long"),
        Kind::Lake | Kind::SaltLake | Kind::FrozenLake | Kind::SaltFlat => great(&mut w, " km²"),
        Kind::Springs => great(&mut w, " m wide"),
        Kind::Cave => great(&mut w, " m long"),
    }
    w
}
/// Its fact told anew, its numbers changed.
#[cfg(feature = "driven")]
pub(crate) fn tells(p: &mut Place) {
    p.fact = fact(p);
}
/// All of them named: the greatest of each kind as that, where it has others.
fn named(list: &mut [Place]) {
    for k in 0..list.len() {
        let p = list[k];
        // (An erupting one may be the highest volcano. Of two as great, the first.)
        let of = |o: &(usize, &Place)| o.1.there && (o.1.kind == p.kind || (p.kind, o.1.kind) == (Kind::Volcano, Kind::Burning));
        let first = list.iter().enumerate().filter(of).count() > 1 && list.iter().enumerate().filter(of).all(|(j, o)| (o.great, k) <= (p.great, j));
        let what = if p.rock.is_empty() { called(p.kind)[usize::from(!first)] } else { p.rock };
        (list[k].what, list[k].fact) = (what, fact(&p));
    }
}

/// A world's: what stands out on it, as its map alone has it.
pub fn found(place: &Placed) -> Vec<Place> {
    let m = &place.mapped;
    let sea = place.globe.land[0];
    let dry = m.map.kit.no_water > 0.5;
    let over = |at: V3| Some(place.high(place.globe.from_map(at))).filter(|h| dry || *h >= 0.0);
    let mut list: Vec<Place> = sights(&m.plan, &m.map, &m.planes, &over)
        .into_iter()
        .map(|s| {
            let way = place.globe.from_map(s.at);
            let high = sea + s.top.unwrap_or_else(|| place.high(way));
            Place { way, high, what: "", fact: Words::default(), size: s.wide, kind: s.kind, great: s.great, state: s.state, rock: "", there: s.kind != Kind::Glacier }
        })
        .collect();
    // (Last: each is told of only once it is found, and what is before it in the list keeps its place.)
    let gate = has_gate(place).then(|| place.globe.from_map(place.gate.place.up));
    list.extend(starts(place, gate, CAVES).into_iter().map(|way| sought(place, way)));
    list.reserve(MET);
    named(&mut list);
    list
}
/// A cave still to be found, looked for round a place.
pub(crate) fn sought(place: &Placed, way: V3) -> Place {
    Place { way, high: place.high(way), what: "", fact: Words::default(), size: CAVE, kind: Kind::Cave, great: 0.0, state: None, rock: "", there: false }
}
/// One found.
fn cave(s: &Site) -> Place {
    let rock = if matches!(s.cave, Cave::Lava(_)) { "Lava tube" } else { "Limestone cave" };
    Place { way: s.chart.turn[1], high: s.land(), what: "", fact: Words::default(), size: CAVE, kind: Kind::Cave, great: s.cave.line().long(), state: None, rock, there: true }
}
/// One come near (`caved.rs`) told of too, if it is not: with `MET` of them already, in place of the one farthest from `up`. Whether the list changed.
pub(crate) fn met(list: &mut Vec<Place>, s: &Site, up: V3) -> bool {
    let (of, near) = (cave(s), |p: &Place| p.way[0] * up[0] + p.way[1] * up[1] + p.way[2] * up[2]);
    let there = |p: &&mut Place| p.kind == Kind::Cave && p.there;
    if list.iter_mut().filter(there).any(|p| p.way == of.way) {
        return false;
    }
    if list.iter_mut().filter(there).count() < MET {
        list.push(of);
    } else if let Some(far) = list.iter_mut().filter(there).min_by(|a, b| near(a).total_cmp(&near(b))) {
        *far = of;
    }
    named(list);
    true
}

/// Reads each on its true ground, one after another, off the frame's thread.
pub struct Truing {
    hand: Hand<Room>,
    /// The next to be read; the one being read.
    next: usize,
    asked: bool,
}
struct Room {
    reads: Reads,
    ask: Option<(Arc<Placed>, Place)>,
    told: Option<Place>,
}
impl Default for Truing {
    fn default() -> Truing {
        Truing { hand: Hand::new(Room { reads: Reads::default(), ask: None, told: None }, read), next: 0, asked: false }
    }
}
impl Truing {
    /// Another list: from its first.
    pub fn begins(&mut self) {
        self.next = 0;
    }
    /// Whether all of the list has been read.
    pub fn done(&self, list: &[Place]) -> bool {
        !self.asked && self.next >= list.len()
    }
    /// A frame: what was read put in the list, the next asked for. Whether the list changed.
    pub fn beat(&mut self, pool: &Pool, place: &Arc<Placed>, list: &mut [Place]) -> bool {
        let mut changed = false;
        if self.asked {
            match self.hand.take(|room| room.told.take()) {
                At::Working => return false,
                At::Done(Some(p)) => {
                    // (Its own: the list may be another world's by now.)
                    // (A cave come near in the meantime is in it already.)
                    let twice = p.kind == Kind::Cave && list.iter().any(|q| q.there && q.way == p.way);
                    if let Some(was) = self.next.checked_sub(1).and_then(|k| list.get_mut(k)).filter(|q| q.kind == p.kind && q.size == p.size && !twice) {
                        *was = p;
                        named(list);
                        changed = true;
                    }
                }
                At::Done(None) | At::Free | At::Failed => {}
            }
            self.asked = false;
        }
        // (A cave there is read already.)
        while list.get(self.next).is_some_and(|p| p.kind == Kind::Cave && p.there) {
            self.next += 1;
        }
        if let Some(p) = list.get(self.next).copied()
            && self.hand.ask(pool, Need::Idle, |room| (room.ask, room.told) = (Some((place.clone(), p)), None))
        {
            (self.next, self.asked) = (self.next + 1, true);
        }
        changed
    }
}
/// The job: one place read.
fn read(r: &mut Room, wanted: &Wanted<'_>) {
    let Some((place, p)) = r.ask.take() else { return };
    r.told = trued(&mut r.reads, &place, p, &|| wanted.still());
}
/// A summit is looked for over its cell (a volcano's, on its crater's rim: so much of how wide it is), then closer and closer round the highest found, each time as far
/// as the last one's next place: so many places a side.
const SUMMIT: [i32; 4] = [25, 19, 17, 9];
const RIM: f64 = 0.25;
/// A glacier's end is looked for so far round, m, then so near the lowest ice found.
const ICE: [(f64, i32); 3] = [(9_000.0, 31), (700.0, 15), (100.0, 9)];
/// One read on its true ground; none: not wanted any more, or its ground cannot be held.
pub(crate) fn trued(reads: &mut Reads, place: &Placed, mut p: Place, still: &dyn Fn() -> bool) -> Option<Place> {
    let radius = place.globe.radius;
    // (The place round `way` that is the best by `of`, its number: the higher the better.)
    let mut best = |way: V3, half: f64, n: i32, of: &dyn Fn(&world::worlds::Here) -> Option<f64>| -> Option<Option<(V3, f64)>> {
        let [x, z] = level(way);
        let mut most: Option<(V3, f64)> = None;
        for j in 0..n {
            if !still() {
                return None;
            }
            for i in 0..n {
                let [a, b] = [i, j].map(|k| half / radius * (2.0 * f64::from(k) / f64::from(n - 1) - 1.0));
                let d: V3 = core::array::from_fn(|k| way[k] + a * x[k] + b * z[k]);
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let d = d.map(|v| v / l);
                if let Some(v) = of(&reads.here(place, d)?).filter(|v| most.is_none_or(|m| *v > m.1)) {
                    most = Some((d, v));
                }
            }
        }
        Some(most)
    };
    match p.kind {
        Kind::Peak | Kind::Volcano => {
            let cell = radius * core::f64::consts::FRAC_PI_2 / place.mapped.map.size as f64;
            let mut half = if p.kind == Kind::Peak { 0.5 * cell } else { (RIM * 1000.0 * p.size).min(0.5 * cell) };
            for n in SUMMIT {
                (p.way, p.high) = best(p.way, half, n, &|h| Some(h.bed))??;
                half *= 2.1 / f64::from(n - 1);
            }
            p.great = p.high - place.globe.land[0];
        }
        Kind::Glacier => {
            // (Its lowest ice: its end, where it breaks off or thins out in its valley.)
            // (The first of the covers.)
            let ice = |h: &world::worlds::Here| (h.cover == COVERS[0] && h.water < -59.0 && !h.sea).then_some(-h.bed);
            let mut at = p.way;
            for (half, n) in ICE {
                match best(at, half, n, &ice)? {
                    Some((d, low)) => (at, p.high, p.there) = (d, -low, true),
                    None => return Some(p),
                }
            }
            p.way = at;
            p.great = p.high - place.globe.land[0];
        }
        Kind::Cave => p = reads.cave(place, p.way, still)?.map_or(p, |s| cave(&s)),
        _ => {
            let (high, _) = reads.at(place, p.way)?;
            p.high = high;
            if p.kind == Kind::Burning {
                p.great = high - place.globe.land[0];
            }
        }
    }
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cave come near is told of once; past so many, in place of the farthest, all else where it was in the list.
    #[test]
    fn a_cave_come_near_is_told_of_once() {
        use forms::caves::tube::{Mouth, Tube};
        let of = |a: f64| {
            let mut s = Site { cell: world::caves::Cell { face: 0, i: 0, j: 0 }, chart: Default::default(), high: 5.0, cave: Cave::Lava(Tube::new(7, 9.81, Mouth::Fallen { deep: 8.0, leans: [0.0; 2] })) };
            s.chart.turn = s.chart.frame([a.sin(), a.cos(), 0.0]);
            s
        };
        let peak = Place { way: [0.0, 1.0, 0.0], high: 0.0, what: "", fact: Words::default(), size: 1.0, kind: Kind::Peak, great: 5_000.0, state: None, rock: "", there: true };
        let mut list = vec![peak];
        for k in 0..MET {
            let (s, up) = (of(0.01 * k as f64), [0.0, 1.0, 0.0]);
            assert!(met(&mut list, &s, up) && !met(&mut list, &s, up));
        }
        assert_eq!((list.len(), list[1].what, list[1].high), (MET + 1, "Lava tube", 13.0));
        assert!(list[1].fact.as_str().ends_with(" m long"), "{}", list[1].fact.as_str());
        // (One more, far along the way: the first, left behind, gives its place to it.)
        let (new, last) = (of(1.0), list[MET].way);
        assert!(met(&mut list, &new, new.chart.turn[1]));
        assert_eq!((list.len(), list[0].kind, list[1].way, list[MET].way), (MET + 1, Kind::Peak, new.chart.turn[1], last));
    }
    /// The greatest of a kind is called so, where it has others that are there; each has its fact.
    #[test]
    fn the_greatest_of_a_kind_is_called_so() {
        let of = |kind, great, there| Place { way: [0.0, 1.0, 0.0], high: 0.0, what: "", fact: Words::default(), size: 1.0, kind, great, state: None, rock: "", there };
        let mut list = [of(Kind::Peak, 5_210.0, true), of(Kind::Peak, 6_104.0, true), of(Kind::Canyon, 900.0, true), of(Kind::Lake, 82_000.0, true), of(Kind::Lake, 90_000.0, false)];
        named(&mut list);
        assert_eq!(list.map(|p| p.what), ["Peak", "Highest peak", "Canyon", "Lake", "Lake"]);
        assert_eq!([1, 2, 3].map(|k| list[k].fact.as_str().to_string()), ["6,104 m", "900 m deep", "82,000 km²"]);
    }
}
