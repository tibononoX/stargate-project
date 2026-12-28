//! The Tel'tak landed by a gate (the owner, 2026-12-27: "place the Tel'Tak on the left side of the Gate, as the jumper is on the right"): where it stands; what of it one
//! stands on and bumps into by a place (`forms::teltak::solid`), as the walker meets it (`foot::Solid`); how far a camera goes back before it meets it; its hatch and its
//! hold's door, looked at, asked to open or shut, on their way. It is not flown, and nothing of it is heard yet. Pure.
use forms::jumper::V3;
use forms::jumper::solid::{Solid as Box, clear_in};
use forms::teltak::bulkhead::AT;
use forms::teltak::hatch::{MIDDLE, OUT};
use forms::teltak::moves::{DOOR, HATCH, SLIDE, goes, stands_lower};
use forms::teltak::room::{AFT, FLOOR};
use forms::teltak::shape::placed;
use forms::teltak::solid::{HullSolid, SLIDES, STAGES, Spread, floor_in, room_at, sill, stage, used};

use crate::aboard::lamps::{CABIN, InCabin};
use crate::aboard::{REACH, Spot, through};
use crate::foot::{STEP, Solid, TALL};
use crate::ship::{Way, way_on};
use base::sums::length;

/// Where it stands on the gate's chart, m: to its left, its nose along -z as the jumper's, so that its hatch, to starboard, opens on the gate's side.
pub const SPOT: [f64; 2] = [-18.0, 2.0];
/// So much of its skids is in the ground, m: heavy, and its sill, 22 cm over what it stands on, a step from the ground by it, that climbs some 10 cm along it; where that is too high
/// a step all the same, up to so much more, till it is one.
pub const SINKS: f64 = 0.117;
const MORE: f64 = 0.03;
/// How bright its lamps are, 1 the jumper's.
pub const LAMPS: f64 = 1.0;
/// Of what is over one's feet and under them, so much is gathered, m: no more of it is met in a beat.
const OVER: f64 = 2.0 * TALL + 0.5;
const UNDER: f64 = 3.0;

/// Where it is: the middle of its own frame on the chart, half a turn round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub at: V3,
}
impl Stands {
    /// At its spot, its skids on the highest ground under them (`ground`: the land's height on the chart): by that under its nose its sill would be too high a step
    /// (the ground by a gate climbs some 10 cm along it: measured at eight kinds of land, 2026-12-27).
    pub fn on(ground: &mut dyn FnMut(f64, f64) -> f64) -> Stands {
        let mut high = f64::NEG_INFINITY;
        for i in -2..=2 {
            for k in 0..=4 {
                high = high.max(ground(SPOT[0] + 2.85 * f64::from(i), SPOT[1] - 0.49 + 2.33 * f64::from(k)));
            }
        }
        let mut stands = Stands { at: [SPOT[0], high - SINKS - stands_lower(), SPOT[1]] };
        let sill = stands.out(placed([-(OUT + 0.3), FLOOR, MIDDLE]));
        stands.at[1] -= (sill[1] - ground(sill[0], sill[2]) - (STEP - 0.01)).clamp(0.0, MORE);
        stands
    }
    /// A place of its own frame on the chart, and back; the same turn takes a way there and back.
    pub fn out(&self, [x, y, z]: V3) -> V3 {
        [self.at[0] - x, self.at[1] + y, self.at[2] - z]
    }
    pub fn own(&self, [x, y, z]: V3) -> V3 {
        [self.at[0] - x, y - self.at[1], self.at[2] - z]
    }
    fn solid(&self, [x0, x1, z0, z1]: [f64; 4], [low, top]: [Option<f64>; 2]) -> Solid {
        let top = self.at[1] + top.unwrap_or(0.0);
        Solid {
            x0: self.at[0] - x1,
            x1: self.at[0] - x0,
            z0: self.at[2] - z1,
            z1: self.at[2] - z0,
            top0: top,
            top1: top,
            low: low.map(|y| self.at[1] + y),
            poly: None,
            surface: None,
        }
    }
    fn block(&self, b: &Box) -> Solid {
        self.solid([b.x0, b.x1, b.z0, b.z1], [Some(b.low), Some(b.top)])
    }
}
/// What of it the use key acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Hatch,
    Door,
}
/// Its hatch and its hold's door: how far open each is, on its way to where it was last sent; its sliding part, aft, out of the hatch's way, for as long as that is open or on
/// its way (`moves::goes`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Doors {
    hatch: (Way, f64),
    door: (Way, f64),
    slid: Way,
}
impl Doors {
    /// So long on; its hatch, shutting, waits for one who stands in its way (`met`), as its housing would leave him over nothing.
    pub fn beat(&mut self, dt: f64, met: bool) {
        if !(met && self.hatch.1 < 0.5) {
            let open = self.hatch.1 > 0.5;
            let [aft, out] = goes([open; 2], [self.slid.at, self.hatch.0.at]);
            (self.slid, self.hatch.0) = (way_on(self.slid, aft, dt, SLIDE), way_on(self.hatch.0, out, dt, HATCH));
        }
        self.door.0 = way_on(self.door.0, self.door.1, dt, DOOR);
    }
    /// Sent the other way.
    pub fn used(&mut self, part: Part) {
        let to = match part {
            Part::Hatch => &mut self.hatch.1,
            Part::Door => &mut self.door.1,
        };
        *to = 1.0 - *to;
    }
    /// How far open one of them is, its hatch with what slides before it, and where it goes.
    pub fn goes(&self, part: Part) -> [f64; 2] {
        match part {
            Part::Hatch => [0.5 * (self.slid.at + self.hatch.0.at), self.hatch.1],
            Part::Door => [self.door.0.at, self.door.1],
        }
    }
    /// How far aft its sliding part is.
    pub fn slid(&self) -> f64 {
        self.slid.at
    }
    /// How far open its hatch is, and its hold's door.
    pub fn open(&self) -> [f64; 2] {
        [self.hatch.0.at, self.door.0.at]
    }
    /// What the use key would do to one of them, as the key hints say it.
    pub fn says(&self, part: Part) -> &'static str {
        match (part, if part == Part::Hatch { self.hatch.1 } else { self.door.1 } > 0.0) {
            (Part::Hatch, false) => "Open the hatch",
            (Part::Hatch, true) => "Shut the hatch",
            (Part::Door, false) => "Open the door",
            (Part::Door, true) => "Shut the door",
        }
    }
    /// The boxes of its hatch and of its door's leaves as they are now.
    pub fn boxes<'a>(&self, s: &'a HullSolid) -> [&'a [Box]; 2] {
        [&s.hatch[stage(self.hatch.0.at, STAGES)], &s.door[stage(self.door.0.at, STAGES)]]
    }
    /// Where each is looked at to be used, a box of its own frame.
    pub fn spots(&self) -> [[V3; 2]; 2] {
        used([self.slid.at, self.hatch.0.at])
    }
    /// The boxes of its sliding part.
    pub fn slides<'a>(&self, s: &'a HullSolid) -> &'a Spread<Box> {
        &s.slides[stage(self.slid.at, SLIDES)]
    }
}
/// What of it one bumps into and what one stands on, within `reach` m of a place on the chart where one's feet are, added to those lists.
pub fn near_in((solids, blocks): (&mut Vec<Solid>, &mut Vec<Solid>), s: &HullSolid, doors: &Doors, stands: &Stands, feet: V3, reach: f64) {
    let [x, y, z] = stands.own(feet);
    let met = |b: &&Box| b.low < y + OVER && b.top > y;
    let by = |b: &&Box| b.x1 > x - reach && b.x0 < x + reach && b.z1 > z - reach && b.z0 < z + reach;
    blocks.extend(s.fixed.near([x, z], reach).chain(doors.slides(s).near([x, z], reach)).filter(met).map(|b| stands.block(b)));
    blocks.extend(doors.boxes(s).into_iter().flatten().filter(met).filter(by).map(|b| stands.block(b)));
    let way = sill(doors.open()[0]);
    let floors = s.floors.iter().chain([&way]).filter(|f| f.x1 > x - reach && f.x0 < x + reach && f.z1 > z - reach && f.z0 < z + reach);
    let tops = s.tops.near([x, z], reach).filter(|f| f.top0 < y + TALL && f.top0 > y - UNDER);
    solids.extend(floors.chain(tops).map(|f| stands.solid([f.x0, f.x1, f.z0, f.z1], [None, Some(f.top0)])));
}
/// How far a camera goes back from a place on the chart along a way (a unit long) before it meets it, at most `far`.
pub fn room(s: &HullSolid, doors: &Doors, stands: &Stands, from: V3, way: V3, far: f64) -> f64 {
    let (at, to, c) = (stands.own(from), [-way[0], way[1], -way[2]], &s.cells);
    let (x1, z1) = (c.x0 + c.nx as f64 * 0.04, c.z0 + c.nz as f64 * 0.04);
    let end = [at[0] + to[0] * far, at[2] + to[2] * far];
    if at[0].max(end[0]) < c.x0 || at[0].min(end[0]) > x1 || at[2].max(end[1]) < c.z0 || at[2].min(end[1]) > z1 {
        return far;
    }
    doors.boxes(s).into_iter().chain([doors.slides(s).all()]).map(|b| clear_in(c, b, at, to, far, 0.25)).fold(far, f64::min)
}
/// Its floor there, of its rooms or of its hatch's way in as far out as that is now.
fn floor_now(doors: &Doors, [x, z]: [f64; 2]) -> Option<f64> {
    floor_in([x, z]).filter(|_| x > sill(doors.open()[0]).x0)
}
/// Whether feet there on the chart are on the floor of its rooms, or of its hatch's way in.
pub fn within(doors: &Doors, stands: &Stands, feet: V3) -> bool {
    let [x, y, z] = stands.own(feet);
    floor_now(doors, [x, z]).is_some_and(|fl| y > fl - 0.3 && y < fl + 2.5)
}
/// Whether feet there on the chart are in its hatch's way in, out of its rooms' wall: that does not shut on them.
pub fn in_hatch(doors: &Doors, stands: &Stands, feet: V3) -> bool {
    let [x, _, z] = stands.own(feet);
    x < -room_at(z)[1] && within(doors, stands, feet)
}
/// Its rooms as the eye is in them, its lamps so bright (as they are dimmed): how much of what it sees is in there, so bright, and how much of the day comes in there: the
/// most in its cockpit, by its windshield; by its hatch as that is open; in its hold least. None: it is in none of them.
pub fn room_seen(doors: &Doors, stands: &Stands, power: f64, eye: V3) -> Option<InCabin> {
    let ([x, y, z], fl, aft) = (stands.own(eye), placed([0.0, FLOOR, 0.0])[1], placed([0.0, 0.0, AFT])[2]);
    let s = |a: f64, b: f64, v: f64| ((v - a) / (b - a)).clamp(0.0, 1.0);
    // (As high and as wide as they are there; out by the hatch's way in as far as that goes.)
    let ([top, wide], by) = (room_at(z), x < 0.0 && x.abs() > room_at(z)[1] && floor_now(doors, [x, z]).is_some());
    let across = if by { s(3.5, 2.36, -x) } else { s(wide + 0.3, wide, x.abs()) };
    let share = across * s(fl - 0.3, fl + 0.2, y) * s(top + 0.3, top, y) * s(aft, aft + 0.4, z) * s(10.0, 9.5, z);
    let [hatch, door] = doors.open();
    // (Its openings are small: with the jumper's shares its rooms were seen near black by day.)
    let out = 0.02 + 0.04 * hatch;
    let day = if z < placed([0.0, 0.0, AT])[2] { 0.012 + 0.3 * door * out } else { out.max(0.08 * s(2.95, 5.9, z)) };
    (share > 0.0).then_some(InCabin { share, lux: CABIN.lux * power, day })
}
/// What of it is in the middle of the view: an eye on the chart looking along a way (a unit long), within `reach` m, nothing of it before that; and how far off.
pub fn looked(s: &HullSolid, doors: &Doors, stands: &Stands, (eye, way): (V3, V3), reach: f64) -> Option<(Part, f64)> {
    let (from, to, boxes) = (stands.own(eye), [-way[0], way[1], -way[2]], doors.boxes(s));
    let mut best: Option<(Part, f64)> = None;
    for (k, (part, [lo, hi])) in [Part::Hatch, Part::Door].into_iter().zip(doors.spots()).enumerate() {
        // (Not from within it: in the way in, what is looked at is elsewhere.)
        let Some([at, _]) = through(from, to, &Spot { lo, hi }).filter(|h| h[0] > 0.0 && h[0] * length(to) <= reach) else { continue };
        if best.is_none_or(|b| at < b.1) && clear_in(&s.cells, boxes[1 - k], from, to, at + 0.05, 0.0) >= at - 0.05 {
            best = Some((part, at));
        }
    }
    best
}
/// The same within one's reach: what the use key acts on.
pub fn in_reach(s: &HullSolid, doors: &Doors, stands: &Stands, looks: (V3, V3)) -> Option<Part> {
    looked(s, doors, stands, looks, REACH).map(|l| l.0)
}
