//! The ships one flies (the owner, 2026-12-27: "Make the spaceships coding modular, we'll add more ships in the future so make it with scaling in mind"). What is a ship's own is told in
//! one file, its `Spec`: its numbers in flight, its size and what of it meets the ground, where it is parked, its seats, its rooms and their doors, its model. All that flies, walks in, draws
//! or shows a ship asks that, by the craft its body is of (`ship::Body::craft`), never which ship it is. Another ship: its model (`forms`), its file here, its name in `Craft` and `ALL`.
//! Pure.
use std::sync::LazyLock;

use forms::jumper::hull::Jumper as Model;
use forms::jumper::lit::Lit;
use forms::jumper::solid::Floor;
use forms::teltak::solid::HullSolid;

use crate::aboard::groups;
use crate::aboard::in_view::Gaze;
use crate::aboard::lamps::InCabin;
use crate::seated::Place;
use crate::ship::{Body, Flight, V3};

pub mod jumper;
pub mod known;
pub mod plan;
pub mod teltak;
pub use known::ShipId;
pub use plan::Plan;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Craft {
    #[default]
    Jumper,
    Teltak,
}
/// All of them, as they are parked by a gate; the first is the one at hand there.
pub const ALL: [Craft; 2] = [Craft::Jumper, Craft::Teltak];

/// Which HUD it has: lines on its windshield along that one's rim; or a sheet of light that stands over its console, its screens on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hud {
    Rim,
    Tablet,
}
/// Where each part of a ship in small is, its way in so far open, its pods or its wings so far out, its landing gear so far out (each 0 to 1): how many there are. Made once, with what it needs worked out.
pub type Posed = Box<dyn Fn([f64; 3], &mut [forms::jumper::pods::Place; LITTLE]) -> usize + Send + Sync>;
/// It in small, in light, as its HUD shows it: what it is made of, its parts told apart; where each of those is, its way in so far open, its pods or its wings so far out (each 0 to 1), and
/// how many there are; which of its four colours each has (its hull's, its glass', its way in's, its pods' or its wings'); how much of its size it is drawn at, so as to look as large as the
/// jumper, and how much lower, m; the corners it then reaches to, its way in so far open (port's: its starboard is the same).
pub struct Little {
    pub lit: fn() -> Lit,
    pub posed: fn() -> Posed,
    pub of: fn(usize) -> usize,
    pub size: f64,
    pub lower: f64,
    pub corners: fn(f64) -> [V3; 7],
    /// It as a solid of three sections, as the ground right under it is shown: each so far along it from its middle, over its length, so wide and so tall, over its own.
    pub sections: [V3; 3],
}
/// So many parts at the most.
pub const LITTLE: usize = forms::jumper::lit::PARTS;
/// How a ship is seen from outside: how much farther off it is than the jumper, and all of that view's own lengths with it; how far under the window's middle, over
/// how far the jumper is (under 0, over it); how much farther down on it the eye looks, radians (under 0: up at it, from lower).
pub struct FromOutside {
    pub far: f64,
    pub low: f64,
    pub down: f64,
}
/// What a ship is.
pub struct Spec {
    /// Its name as it is said ("the Tel'tak"), and as it is kept in a file.
    pub name: &'static str,
    /// What the show's ship has that the game's has not, or not yet: what, and what of it (the Spaceship editor's sheet).
    pub known: &'static [(&'static str, &'static str)],
    pub key: &'static str,
    pub hud: Hud,
    /// Its name on a display, where it stands among other things; how high it is over what it stands on, m.
    pub sign: &'static str,
    pub tall: f64,
    pub flight: Flight,
    pub shape: Shape,
    /// The room it takes on the ground as it lands, its wings or its pods in, m: across, up, along.
    pub room: V3,
    /// Its wings kept out in orbit mode (the owner, 2026-12-28: "Orbit mode in the tel'tak should keep its wings out"); the jumper's pods go in.
    pub orbits_open: bool,
    /// Where it is parked by a gate: on the gate's chart, m, and how it is turned, radians about the upright.
    pub spot: ([f64; 2], f64),
    /// Its places to sit; those it is flown from have a pilot in their name (`seated::flies`).
    pub seats: LazyLock<Vec<Place>>,
    /// What the outside is seen through from its rooms, about, each by its corners in its own frame (`aboard::in_view`): its windshield's panes, two at the most; its way in; then the doorway
    /// between its rooms.
    pub openings: LazyLock<[[V3; 6]; 4]>,
    /// The pilot's eyes in its own frame (port, up, nose; m, over its foot as it stands parked: `ship::STANDS` under that frame); whether the view from its seats is from his own eyes as he
    /// sits there, or from where it was settled whoever sits in it.
    pub eyes: V3,
    pub own_eyes: bool,
    /// It at a level of detail, 0 the finest; how far from its foot any of it reaches, m, all of it out.
    pub model: fn(usize) -> Model,
    /// How open the places by it are to the light all round (`forms::nooks`), worked out from its model; none: its surfaces guess it.
    pub nooks: Option<fn() -> forms::nooks::Nooks>,
    pub reach: f64,
    pub little: Little,
    /// How it is seen from outside.
    pub outside: FromOutside,
    /// Its headlight: where it is in the frame it is made in, the way it points.
    pub headlight: fn() -> [V3; 2],
    /// What its player sets of it, its lights by groups and its doors, and where all that is, seen from above.
    pub plan: Plan,
    /// Its rooms, where they are walked in by `rooms`; none: they have rules of their own (the jumper's: `aboard`).
    pub rooms: Option<Rooms>,
}
/// Its size, m: how high the middle it turns about is over its foot, where it stands; how high over the frame it is made in; how big it is, across, up, along, for how it turns; its points
/// that meet the ground, from its middle, and where its weight lies among them; what of the ground it stands on, in its own frame (port from and to, nose from and to); its hull as balls:
/// their middles from its own, how far each reaches, how far from its middle any of them does; how long its pods, or its wings, take out and in, s, and how much of that at either end.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub stands: f64,
    pub over: f64,
    pub size: V3,
    pub feet: [V3; 6],
    pub heavy: V3,
    pub lies: [f64; 4],
    pub balls: [V3; 8],
    pub ball: f64,
    pub hull: f64,
    pub pods: [f64; 2],
}
/// Its hull's balls, two at each of four places along it.
const fn eight([x, y]: [f64; 2], along: [f64; 4]) -> [V3; 8] {
    let [a, b, c, d] = along;
    [[-x, y, a], [x, y, a], [-x, y, b], [x, y, b], [-x, y, c], [x, y, c], [-x, y, d], [x, y, d]]
}
/// Rooms one walks in: what of them is solid, from its model; the floor under a place of its own frame, none where it is in no room; how high its ceiling is there along it, and how far out
/// its walls are; the floor of its hatch's way in, that so far open; how bright they are to an eye there and how much of the day comes in, its lights so bright by groups (`plan`); its hatch and its door
/// (`DOORS` of them, the hatch first).
#[derive(Clone, Copy)]
pub struct Rooms {
    pub solid: fn(&Model) -> HullSolid,
    pub floor: fn([f64; 2]) -> Option<f64>,
    pub room: fn(f64) -> [f64; 2],
    pub sill: fn(f64) -> Floor,
    pub used: fn([f64; 2]) -> [[V3; 2]; 2],
    /// How the first of them is outlined as it is looked at; and a pilot's seat, from its side: fore of the middle of that, over its floor.
    pub mouth: fn([f64; 2]) -> [V3; 6],
    pub seat: &'static [[f64; 2]],
    /// Where the panel by each of the two is looked at: the use key does to it what it does to them.
    pub panels: fn() -> [[V3; 2]; 2],
    pub seen: fn([f64; 2], &groups::Lit, &Gaze) -> Option<InCabin>,
    pub doors: [Door; 2],
    /// Its landing gear, and what slides aside with it, that its hatch comes out past: how long that takes, as a door's; where it and the hatch are to go, asked out and open or not, from where they are.
    pub gear: ([f64; 2], fn([bool; 2], [f64; 2]) -> [f64; 2]),
    /// How bright its lamps are, 1 the jumper's.
    pub lamps: f64,
    pub start: Option<Start>,
}
/// What it is started by with one's hand, as from its pilot's seat: a hood, told as a door is; what is under it, its name, what the use key does to that, its engine off and on; where the two are looked
/// at, a box each of its own frame, the hood so far open (none: not now).
#[derive(Clone, Copy)]
pub struct Start {
    pub hood: Door,
    pub name: &'static str,
    pub says: [&'static str; 2],
    pub used: fn(f64) -> [Option<[V3; 2]>; 2],
}
/// A door: its name; how long it takes, s, and how much of that at either end; what the use key does to it, shut and open.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub name: &'static str,
    pub time: [f64; 2],
    pub says: [&'static str; 2],
}
impl Craft {
    pub fn spec(self) -> &'static Spec {
        match self {
            Craft::Jumper => &jumper::SPEC,
            Craft::Teltak => &teltak::SPEC,
        }
    }
    pub fn flight(self) -> &'static Flight {
        &self.spec().flight
    }
    pub fn shape(self) -> &'static Shape {
        &self.spec().shape
    }
    pub fn seats(self) -> &'static [Place] {
        &self.spec().seats
    }
    pub fn rooms(self) -> Option<&'static Rooms> {
        self.spec().rooms.as_ref()
    }
    /// Its place among them all.
    pub fn number(self) -> usize {
        ALL.iter().position(|c| *c == self).unwrap_or(0)
    }
    /// The one a file names so.
    pub fn keyed(key: &str) -> Option<Craft> {
        ALL.into_iter().find(|c| c.spec().key == key)
    }
}
impl Body {
    /// How it is turned about the upright: the cosine and the sine.
    pub fn round(&self) -> [f64; 2] {
        let m = crate::ship::matrix_of(self.q);
        let level = m[0].hypot(m[2]).max(1e-9);
        [m[0] / level, -m[2] / level]
    }
    /// One parked by a gate, at its spot there, its foot on the highest ground under what it stands on (`ground`: the land's height on the gate's chart).
    pub fn by_gate(craft: Craft, ground: &mut dyn FnMut(f64, f64) -> f64) -> Body {
        let (([x, z], yaw), [x0, x1, z0, z1]) = (craft.spec().spot, craft.shape().lies);
        let (sin, cos) = (yaw.sin(), yaw.cos());
        let mut high = f64::NEG_INFINITY;
        for i in 0..=4 {
            for j in 0..=8 {
                let (a, b) = (x0 + (x1 - x0) * f64::from(i) / 4.0, z0 + (z1 - z0) * f64::from(j) / 8.0);
                high = high.max(ground(x + cos * a + sin * b, z - sin * a + cos * b));
            }
        }
        Body::parked_as(craft, [x, high, z], yaw)
    }
    pub fn flight(&self) -> &'static Flight {
        self.craft.flight()
    }
    pub fn shape(&self) -> &'static Shape {
        self.craft.shape()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seated::{flies, pilot_of};

    /// Every ship is whole: a pilot's seat it is flown from; a foot under its middle; its weight over what it stands on; its hull within what its balls are looked for in; none parked in another.
    #[test]
    fn each_ship_is_told_whole() {
        for c in ALL {
            let (s, spec) = (c.shape(), c.spec());
            assert!(flies(&c.seats()[pilot_of(c)]) && Craft::keyed(spec.key) == Some(c), "{}", spec.name);
            assert!(s.stands > 0.0 && s.feet.iter().all(|f| (f[1] + s.stands).abs() < 0.05), "{}: its feet", spec.name);
            let out = |k: usize| s.feet.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], f| [a.min(f[k]), b.max(f[k])]);
            assert!([0, 2].iter().all(|k| (out(*k)[0]..out(*k)[1]).contains(&s.heavy[*k])), "{}: its weight", spec.name);
            assert!(s.balls.iter().all(|b| base::sums::length(*b) + s.ball <= s.hull + 0.6), "{}: its balls", spec.name);
        }
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                let ([ax, az], [bx, bz]) = (a.spec().spot.0, b.spec().spot.0);
                assert!((ax - bx).hypot(az - bz) > 0.5 * (a.shape().size[0] + b.shape().size[0]) + 3.0);
            }
        }
    }
}
