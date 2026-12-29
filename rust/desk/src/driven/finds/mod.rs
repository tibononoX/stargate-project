//! A place of a world found by what it is (docs/ascended-editor-plan/13-driving-better.md, DG8): "a lake", "badlands steep", "a river 5 m wide", "the nearest birch",
//! "a volcano 2". By what the world itself holds: the sights its ships tell of, its ground's covers and its waters as the ground is drawn by (`land.rs`), what grows
//! and lies on it as it is placed (`grown.rs`). Sought by a job, off the frame's thread, a few seconds at the most.
mod grown;
mod land;

pub use grown::{Kinds, kinds};
pub use land::told;

use std::sync::Arc;
use std::time::Duration;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use sound::foley::Ground as Foot;
use web_time::Instant;
use world::numbers::covers::{COVERS, Cover};
use world::sky::seasons::Year;
use world::tiles::sights::Kind;
use world::worlds::Placed;

use crate::displays::heights::Reads;

type V3 = [f64; 3];

/// How tall a tree is at each of its ages, of a grown one's height: its living ones, then a snag and one fallen.
pub(super) const AGED: [f64; world::woods::AGES] = [0.35, 0.65, 1.0, 1.2, 1.35, 0.6, 0.1];
/// It looks no longer than this for a better one, or for any.
const BETTER: Duration = Duration::from_millis(1500);
const ANY: Duration = Duration::from_millis(4500);
/// What grows, whose woods are laid at each place looked at, up to this.
const GROWN: Duration = Duration::from_millis(9000);

/// How the ground lies there, if that was asked: over so much, or under it, rise over run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lies {
    Steep,
    Flat,
}
const LIES: [f32; 2] = [0.5, 0.05];

/// A water's side, or its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Water {
    /// Far out over the sea; on its shore; on a lake's.
    Sea,
    Shore,
    LakeShore,
    River,
}
/// What is sought.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Sight(&'static [Kind]),
    Cover(Cover),
    Water(Water),
    /// The ground as boots meet it.
    Foot(&'static [Foot]),
    /// A plant or a stone, by the name its world has for it.
    Grown(String),
}
/// What is asked for: what, by the name it was given; which of them; how wide, m; how its ground lies; the nearest first, not the best.
#[derive(Clone, Debug, PartialEq)]
pub struct Sought {
    pub what: What,
    pub name: String,
    pub nth: usize,
    pub wide: Option<f64>,
    pub lies: Option<Lies>,
    pub nearest: bool,
}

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
    pub says: String,
}

const SIGHTS: [(&str, &[Kind]); 17] = [
    ("volcano", &[Kind::Volcano, Kind::Burning]),
    ("erupting volcano", &[Kind::Burning]),
    ("caldera", &[Kind::Caldera]),
    ("crater", &[Kind::Crater]),
    ("basin", &[Kind::Basin]),
    ("canyon", &[Kind::Canyon]),
    ("peak", &[Kind::Peak]),
    ("mountain", &[Kind::Peak]),
    ("glacier", &[Kind::Glacier]),
    ("delta", &[Kind::Delta]),
    ("fjord", &[Kind::Fjord]),
    // (Fresh water first.)
    ("lake", &[Kind::Lake, Kind::FrozenLake, Kind::SaltLake]),
    ("salt lake", &[Kind::SaltLake]),
    ("frozen lake", &[Kind::FrozenLake]),
    ("salt flat", &[Kind::SaltFlat]),
    ("hot spring", &[Kind::Springs]),
    ("hot springs", &[Kind::Springs]),
];
const WATERS: [(&str, Water); 9] = [
    ("sea", Water::Sea),
    ("ocean", Water::Sea),
    ("shore", Water::Shore),
    ("coast", Water::Shore),
    ("sea shore", Water::Shore),
    ("lake shore", Water::LakeShore),
    ("lakeside", Water::LakeShore),
    ("river", Water::River),
    ("river bank", Water::River),
];
const FEET: [(&str, &[Foot]); 6] = [
    ("snow", &[Foot::Snow, Foot::HardSnow, Foot::Slush]),
    ("sand", &[Foot::Sand, Foot::DampSand]),
    ("mud", &[Foot::Mud]),
    ("gravel", &[Foot::Gravel]),
    ("moss", &[Foot::Moss]),
    ("ash", &[Foot::Ash]),
];
/// How it is begun to be said that a name is none of a world's.
pub const NOTHING: &str = "nothing is called";
/// Other words for a cover than its own.
const CALLED: [(&str, &str); 5] = [("dunes", "sand sea"), ("forest", "woods"), ("heath", "heath and moor"), ("moor", "heath and moor"), ("green ribbon", "green river bank")];
const RANKS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];

/// What a name says by itself, whatever the world: a sight, a cover, a water, a ground; one of several ("lakes") as one.
fn known(name: &str) -> Option<What> {
    let one = |n: &str| {
        let cover = |n: &str| COVERS.into_iter().find(|c| world::tried::ground(*c) == n).map(What::Cover);
        None.or_else(|| SIGHTS.iter().find(|s| s.0 == n).map(|s| What::Sight(s.1)))
            .or_else(|| WATERS.iter().find(|s| s.0 == n).map(|s| What::Water(s.1)))
            .or_else(|| cover(n))
            .or_else(|| CALLED.iter().find(|s| s.0 == n).and_then(|s| cover(s.1)))
            .or_else(|| FEET.iter().find(|s| s.0 == n).map(|s| What::Foot(s.1)))
    };
    one(name).or_else(|| one(name.strip_suffix("es")?)).or_else(|| one(name.strip_suffix('s')?))
}
/// All that may be sought by a name of its own on any world.
pub fn names() -> Vec<String> {
    let covers = COVERS.into_iter().map(world::tried::ground);
    SIGHTS.iter().map(|s| s.0).chain(WATERS.iter().map(|w| w.0)).chain(FEET.iter().map(|f| f.0)).map(String::from).chain(covers).collect()
}

impl Sought {
    /// As one says it: "the nearest birch", "badlands steep", "a river 5 m wide", "a lake 2", "the second lake".
    pub fn read(text: &str) -> Result<Sought, String> {
        let low = text.to_lowercase();
        let mut words: Vec<&str> = low.split_whitespace().collect();
        let mut s = Sought { what: What::Grown(String::new()), name: String::new(), nth: 1, wide: None, lies: None, nearest: false };
        if words.len() > 1 && ["a", "an", "the", "some"].contains(&words[0]) {
            words.remove(0);
        }
        // ("5 m wide", "2 km wide".)
        if let Some(k) = words.iter().position(|w| *w == "wide") {
            let (number, unit) = match words[..k] {
                [.., v, u @ ("m" | "km")] => (v, u),
                [.., v] => v.strip_suffix("km").map_or((v.trim_end_matches('m'), "m"), |v| (v, "km")),
                [] => return Err("how wide? (\"a river 5 m wide\")".into()),
            };
            let v: f64 = number.parse().map_err(|_| format!("{number} m wide? (\"a river 5 m wide\")"))?;
            s.wide = Some(if unit == "km" { 1000.0 * v } else { v });
            let from = k - if matches!(words[k - 1], "m" | "km") { 2 } else { 1 };
            words.drain(from..=k);
        }
        // (A whole name first: a salt flat is no flat salt.)
        while words.len() > 1 && known(&words.join(" ")).is_none() {
            let (first, last) = (words[0], words[words.len() - 1]);
            let lies = |w: &str| if w == "steep" { Some(Lies::Steep) } else { (w == "flat").then_some(Lies::Flat) };
            if first == "nearest" {
                s.nearest = true;
                words.remove(0);
            } else if let Some(k) = RANKS.iter().position(|r| *r == first) {
                s.nth = k + 1;
                words.remove(0);
            } else if let Some(l) = lies(first) {
                s.lies = Some(l);
                words.remove(0);
            } else if let Some(l) = lies(last) {
                s.lies = Some(l);
                words.pop();
            } else if let Some(n) = last.parse::<usize>().ok().filter(|n| (1..=20).contains(n)) {
                s.nth = n;
                words.pop();
            } else {
                break;
            }
        }
        if words.is_empty() {
            return Err("what? (find \"a lake\", \"badlands steep\", \"a river 5 m wide\", \"the nearest birch\")".into());
        }
        s.name = words.join(" ");
        s.what = known(&s.name).unwrap_or_else(|| What::Grown(s.name.clone()));
        Ok(s)
    }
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
    most: Duration,
}
impl Looks<'_> {
    /// Whether to go on, one at hand already or none.
    fn goes_on(&self, has: bool) -> bool {
        (self.still)() && self.began.elapsed() < if has { BETTER } else { self.most }
    }
}
/// Where it is, or why it is not told: the whole of the work, on whatever thread.
pub fn sought(place: &Arc<Placed>, s: &Sought, (from, season): (V3, f64), reads: &mut Reads, still: &dyn Fn() -> bool) -> Result<Found, String> {
    let l = &mut Looks { place, reads, still, year: Year::of(place, season), from, began: Instant::now(), most: if matches!(s.what, What::Grown(_)) { GROWN } else { ANY } };
    match &s.what {
        What::Sight(kinds) => land::sight(l, kinds, s),
        What::Cover(c) => land::cover(l, *c, s),
        What::Water(w) => land::water(l, *w, s),
        What::Foot(on) => land::foot(l, on, s),
        What::Grown(name) => grown::grown(l, name, s),
    }
}

struct Room {
    reads: Reads,
    ask: Option<Asked>,
    told: Option<Result<Found, String>>,
}
fn work(r: &mut Room, wanted: &Wanted<'_>) {
    let Some(a) = r.ask.take() else { return };
    r.told = Some(sought(&a.place, &a.sought, (a.from, a.season), &mut r.reads, &|| wanted.still()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sought_is_read_as_it_is_said() {
        let of = |t: &str| Sought::read(t).unwrap();
        assert_eq!(of("a salt lake").what, What::Sight(&[Kind::SaltLake]));
        assert_eq!((of("the second lake").nth, of("a lake 2").nth, of("lakes").nth), (2, 2, 1));
        // (Its own name, no flat salt; and the ground's own flatness after it.)
        assert_eq!((of("a salt flat").what, of("a salt flat").lies), (What::Sight(&[Kind::SaltFlat]), None));
        let s = of("badlands steep");
        assert_eq!((s.lies, world::tried::ground(COVERS[10])), (Some(Lies::Steep), "badlands".into()));
        assert_eq!((of("steep snow").lies, of("snow").what), (Some(Lies::Steep), What::Foot(FEET[0].1)));
        for t in ["a river 5 m wide", "a river 5m wide", "river 0.005 km wide"] {
            assert_eq!((of(t).what, of(t).wide), (What::Water(Water::River), Some(5.0)), "{t}");
        }
        let s = of("the nearest birch");
        assert_eq!((s.what, s.nearest), (What::Grown("birch".into()), true));
        assert!(Sought::read("").is_err() && Sought::read("a river what wide").is_err());
    }

    /// Each of the 32 covers has a name of its own, and that name is a cover's or a sight's.
    #[test]
    fn every_cover_is_known_by_its_name() {
        for c in COVERS {
            let name = world::tried::ground(c);
            assert!(known(&name) == Some(What::Cover(c)), "{name}");
        }
        assert!(names().iter().all(|n| known(n).is_some()));
    }
}
