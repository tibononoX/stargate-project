//! A place of a world found by what it is (docs/ascended-editor-plan/13-driving-better.md, DG8): "a lake", "badlands steep", "a river 5 m wide", "the nearest birch",
//! "a volcano 2". By what the world itself holds: the sights its ships tell of, its ground's covers (`land.rs`) and its waters (`waters.rs`) as the ground is drawn by,
//! what grows and lies on it as it is placed (`grown.rs`). Sought by a job, off the frame's thread, a few seconds at the most.
mod cells;
mod grown;
mod land;
mod said;
mod sights;
mod waters;

pub use cells::told;
pub use grown::{Kinds, kinds};
pub use said::{NOTHING, Sought, What};

use std::sync::Arc;
use std::time::Duration;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use web_time::Instant;
use world::numbers::covers::Cover;
use world::sky::seasons::Year;
use world::worlds::Placed;

use crate::displays::heights::Reads;

type V3 = [f64; 3];

/// How tall a tree is at each of its ages, of a grown one's height: its living ones, then a snag and one fallen.
pub(super) const AGED: [f64; world::woods::AGES] = [0.35, 0.65, 1.0, 1.2, 1.35, 0.6, 0.1];
/// It reads no more squares of the ground than this for a better one, or for any; what grows, whose woods are laid at each place looked at, for so many.
/// Never by the clock: the same place is found on a busy computer as on a quiet one, and a before and an after show the same ground. A square and
/// what is worked out by it took 20 to 110 ms alone (2026-12-30).
const BETTER: usize = 40;
const ANY: usize = 60;
const GROWN: usize = 60;
/// Round fires alone, a few of a world's: a flow is a narrow thing.
const FIRES: usize = 240;
/// Past this it is given up, whatever was read.
const LONGEST: Duration = Duration::from_secs(30);

/// One found: its middle (the gate's land's frame) and how high that is, m over the gate's ground; how large it is, m; the place to stand to see it, or how far off
/// and how high over the ground; what is to be said of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub at: V3,
    pub high: f64,
    pub size: f64,
    pub stand: Option<V3>,
    pub far: f64,
    pub up: f64,
    /// Which way one backs off over dry ground, by the compass, degrees, and how far one can, m: off it, or off the place to stand by a water.
    pub back: (f64, f64),
    pub says: String,
}

/// What is asked of the job: whose world, from where, its north's season.
struct Asked {
    place: Arc<Placed>,
    sought: Sought,
    from: V3,
    season: f64,
}
/// Who looks: the ground read a place at a time, till when.
struct Looks<'a> {
    place: &'a Placed,
    reads: &'a mut Reads,
    still: &'a dyn Fn() -> bool,
    year: Year,
    from: V3,
    began: Instant,
    most: usize,
}
impl Looks<'_> {
    /// Whether to go on, one at hand already or none.
    fn goes_on(&self, has: bool) -> bool {
        (self.still)() && self.reads.asked < if has { BETTER } else { self.most } && self.began.elapsed() < LONGEST
    }
}
impl Looks<'_> {
    /// Off a water, over its bank; else the way that stays dry the farthest, the south first (what one looks at is lit there, in the north).
    fn back_from(&mut self, found: &Found) -> (f64, f64) {
        let bank = found.stand.filter(|_| found.far > 0.0);
        let from = bank.unwrap_or(found.at);
        // (Past `BACK`, as far as one likes.)
        let mut dry = |way: f64| {
            let mut far = 0.0;
            while far < BACK {
                let next = far + if far < 60.0 { 2.0 } else { 10.0 };
                if self.reads.here(self.place, from_there(self.place, from, next, way)).is_none_or(|h| h.water > 0.0) {
                    return far;
                }
                far = next;
            }
            f64::INFINITY
        };
        if let Some(bank) = bank {
            let way = to_there(self.place, found.at, bank).1;
            return (way, dry(way));
        }
        let ways = [180.0, 135.0, 225.0, 90.0, 270.0, 45.0, 315.0, 0.0];
        let mut best = (180.0, 0.0);
        for way in ways {
            let far = dry(way);
            if far > best.1 {
                best = (way, far);
            }
            if far > BACK {
                break;
            }
        }
        best
    }
}
/// How far back it is seen whether it is dry, m.
const BACK: f64 = 200.0;
/// Where it is, or why it is not told: the whole of the work, on whatever thread.
pub fn sought(place: &Arc<Placed>, s: &Sought, (from, season): (V3, f64), reads: &mut Reads, still: &dyn Fn() -> bool) -> Result<Found, String> {
    let most = match s.what {
        What::Grown(_) => GROWN,
        What::Cover(Cover::FreshLava | Cover::OldLava) if !place.mapped.map.fires.is_empty() => FIRES,
        _ => ANY,
    };
    let l = &mut Looks { place, reads, still, year: Year::now(place, season), from, began: Instant::now(), most };
    let mut found = match &s.what {
        What::Sight(kinds) => sights::sight(l, kinds, s),
        What::Cover(c) => land::cover(l, *c, s),
        What::Water(w) => waters::water(l, *w, s),
        What::Foot(on) => land::foot(l, on, s),
        What::Grown(name) => grown::grown(l, name, s),
    }?;
    found.back = l.back_from(&found);
    Ok(found)
}

struct Room {
    reads: Reads,
    ask: Option<Asked>,
    told: Option<Result<Found, String>>,
}
fn work(r: &mut Room, wanted: &Wanted<'_>) {
    let Some(a) = r.ask.take() else { return };
    // (None held from the search before, which would count for less.)
    let from = Instant::now();
    r.reads = Reads::default();
    r.told = Some(sought(&a.place, &a.sought, (a.from, a.season), &mut r.reads, &|| wanted.still()));
    println!("sought {}: {:.2} s, {} squares of the ground read", a.sought.name, from.elapsed().as_secs_f64(), r.reads.asked);
}
/// The job, and whether it was asked.
pub struct Finder {
    hand: Hand<Room>,
    asked: bool,
}
impl Default for Finder {
    fn default() -> Finder {
        Finder { hand: Hand::new(Room { reads: Reads::default(), ask: None, told: None }, work), asked: false }
    }
}
impl Finder {
    /// Sought anew: what an order before this one asked is not waited for.
    pub fn begins(&mut self) {
        self.hand.stop();
        self.asked = false;
    }
    /// A frame: it, once it is found, from where the eye is.
    pub fn beat(&mut self, pool: &Pool, place: &Arc<Placed>, s: &Sought, (from, season): (V3, f64)) -> Option<Result<Found, String>> {
        if !self.asked {
            let _ = self.hand.take(|_| ());
            self.asked = self.hand.ask(pool, Need::UnderTheFeet, |r| (r.ask, r.told) = (Some(Asked { place: place.clone(), sought: s.clone(), from, season }), None));
            return None;
        }
        match self.hand.take(|r| r.told.take()) {
            At::Working => None,
            At::Done(Some(told)) => {
                self.asked = false;
                Some(told)
            }
            At::Done(None) | At::Free | At::Failed => {
                self.asked = false;
                Some(Err("the search was broken off".into()))
            }
        }
    }
}

/// So far from a place by the compass (degrees from the north round by the east), m, on its world.
pub(super) fn from_there(p: &Placed, at: V3, far: f64, way: f64) -> V3 {
    let seed = p.mapped.facts.seed;
    let [lat, lon] = world::other_world::lat_lon_on_planet(seed, p.globe.to_map(at));
    let (a, (s, c)) = (far / p.globe.radius, way.to_radians().sin_cos());
    let there = (lat.sin() * a.cos() + lat.cos() * a.sin() * c).clamp(-1.0, 1.0).asin();
    let round = lon + (s * a.sin() * lat.cos()).atan2(a.cos() - lat.sin() * there.sin());
    p.globe.from_map(world::other_world::way_on_planet(seed, there.to_degrees(), round.to_degrees()))
}
/// How far another place is, m, and which way by the compass.
pub(super) fn to_there(p: &Placed, at: V3, to: V3) -> (f64, f64) {
    let seed = p.mapped.facts.seed;
    let [[a, x], [b, y]] = [at, to].map(|v| world::other_world::lat_lon_on_planet(seed, p.globe.to_map(v)));
    let d = y - x;
    let way = (d.sin() * b.cos()).atan2(a.cos() * b.sin() - a.sin() * b.cos() * d.cos());
    (world::map::ways::angle(at, to) * p.globe.radius, way.to_degrees().rem_euclid(360.0))
}
