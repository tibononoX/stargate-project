//! A ship whose rooms are told by its `craft::Rooms` (the Tel'tak's; the jumper's have rules of their own, `aboard`): where it stands, however it is turned; what of it one stands on and bumps
//! into by a place (`forms::teltak::solid`), as the walker meets it (`foot::Solid`); how far a camera goes back before it meets it; its hatch, its door, its seats and what it is started by, looked at; its
//! hatch, its door and that one's hood asked to open or shut, on their way. Pure.
use forms::jumper::V3;
use forms::jumper::solid::{Floor, Solid as Box, clear_in};
use forms::jumper::told::{Parked, into_ship, out_of_ship};
use forms::teltak::solid::{HullSolid, SLIDES, STAGES, Spread, stage};

use crate::aboard::groups::Lit;
use crate::aboard::in_view::Gaze;
use crate::aboard::lamps::InCabin;
use crate::aboard::used::{ShipPart, Twice};
use crate::aboard::{REACH, Spot, block_by, floor_over, is_square};
use crate::craft::{Craft, Rooms};
use crate::foot::{Solid, TALL};
use crate::used::Met;
use crate::ship::{Body, STANDS, Way, matrix_of, way_on};
use crate::views::foot_of;

/// Of what is over one's feet and under them, so much is gathered, m: no more of it is met in a beat.
const OVER: f64 = 2.0 * TALL + 0.5;
const UNDER: f64 = 3.0;

/// Where it is: which ship, as it is parked (`boarding::parked_of`: its own frame's foot, its turn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub craft: Craft,
    pub parked: Parked,
}
impl Stands {
    pub fn of(b: &Body) -> Stands {
        Stands { craft: b.craft, parked: Parked { at: foot_of(b), turn: matrix_of(b.q) } }
    }
    /// A place of its own frame on the chart, and back.
    pub fn out(&self, [x, y, z]: V3) -> V3 {
        out_of_ship(&self.parked, [x, y + STANDS, z])
    }
    pub fn own(&self, at: V3) -> V3 {
        let [x, y, z] = into_ship(&self.parked, at, false);
        [x, y - STANDS, z]
    }
    /// A way on the chart, in its own frame.
    pub fn own_way(&self, way: V3) -> V3 {
        into_ship(&self.parked, way, true)
    }
    /// How high it is there, the middle of its own frame.
    pub fn high(&self) -> f64 {
        self.out([0.0; 3])[1]
    }
    /// Its rooms: only a ship that has them is stood so.
    fn rooms(&self) -> Option<&'static Rooms> {
        self.craft.rooms()
    }
}
/// Its hatch, its door and the hood over what it is started by: how far open each is, on its way to where it was last sent; its landing gear, with what slides out of the hatch's way: how far out,
/// whether its player has it out, and what it has to do whatever that says (`gear_must`); its hatch asked for once off the ground, where it is asked twice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doors {
    hatch: (Way, f64),
    door: (Way, f64),
    hood: (Way, f64),
    gear: (Way, bool),
    must: Option<bool>,
    twice: Twice,
}
impl Default for Doors {
    /// Stood on its gear, all else of it shut.
    fn default() -> Doors {
        let shut = Default::default();
        Doors { hatch: shut, door: shut, hood: shut, gear: (Way { at: 1.0, speed: 0.0 }, true), must: Some(true), twice: Twice::default() }
    }
}
/// Nearer the ground than this, m, its landing gear is out; and by this much sooner, s, than it would have to be, coming down on it.
const NEAR: f64 = 1.0;
const SOONER: f64 = 2.0;
/// What its landing gear has to do whatever its player has it at (`over`: how high its belly is over the ground, m; `seconds`: how long it takes to come out): out while it stands, near the ground or
/// coming down on it; in as it flies, its wings out; none: as it is had.
pub fn gear_must(b: &Body, over: impl FnOnce() -> f64, seconds: f64) -> Option<bool> {
    match (b.touching, b.flies) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => (over() < NEAR.max(-b.v[1] * (seconds + SOONER))).then_some(true),
    }
}
impl Doors {
    /// So long on; its hatch, shutting, waits for one who stands in its way (`met`), as its housing would leave him over nothing; `aloft`: off the ground; what its landing gear has to do.
    pub fn beat(&mut self, rooms: &Rooms, dt: f64, (met, aloft): (bool, bool), must: Option<bool>) {
        self.must = must;
        // (Come out by itself, it stays out till it is asked in.)
        self.gear.1 |= must == Some(true);
        if !(met && self.hatch.1 < 0.5) {
            let (time, goes) = rooms.gear;
            let [down, out] = goes([self.gear_out(), self.hatch.1 > 0.5], self.way_in());
            (self.gear.0, self.hatch.0) = (way_on(self.gear.0, down, dt, time), way_on(self.hatch.0, out, dt, rooms.doors[0].time));
        }
        self.door.0 = way_on(self.door.0, self.door.1, dt, rooms.doors[1].time);
        if let Some(start) = &rooms.start {
            self.hood.0 = way_on(self.hood.0, self.hood.1, dt, start.hood.time);
        }
        self.twice = self.twice.beat(aloft, dt);
    }
    fn gear_out(&self) -> bool {
        self.must.unwrap_or(self.gear.1)
    }
    /// Its landing gear sent the other way, its hatch shut first for it to go in; where it has no choice, why.
    pub fn gear(&mut self) -> Option<&'static str> {
        match self.must {
            Some(true) => Some("Near the ground: the landing gear stays out"),
            Some(false) => Some("In flight mode: the landing gear stays in"),
            None => {
                self.gear.1 = !self.gear.1;
                if !self.gear.1 {
                    self.hatch.1 = 0.0;
                }
                None
            }
        }
    }
    /// How far out its landing gear is, and where it goes.
    pub fn gear_goes(&self) -> [f64; 2] {
        [self.gear.0.at, if self.gear_out() { 1.0 } else { 0.0 }]
    }
    /// Its hatch sent the other way: off the ground it opens only asked twice, its landing gear out first, and not at all with its wings out, that it slides out past.
    pub fn hatch(&mut self, aloft: bool, wings: f64) {
        if self.hatch.1 < 0.5 && wings > 0.0 {
            return;
        }
        let goes;
        (self.twice, goes) = self.twice.asked(self.hatch.1 < 0.5, aloft);
        if goes {
            self.hatch.1 = 1.0 - self.hatch.1;
            self.gear.1 |= self.hatch.1 > 0.5;
        }
    }
    pub fn door(&mut self) {
        self.door.1 = 1.0 - self.door.1;
    }
    /// The hood over what it is started by, sent the other way.
    pub fn hood(&mut self) {
        self.hood.1 = 1.0 - self.hood.1;
    }
    /// Its hatch shut, whatever it was asked: before its wings come out.
    pub fn shuts(&mut self) {
        self.hatch.1 = 0.0;
    }
    /// Its hatch in, for good: its landing gear may be on its way still, that is in no wing's way.
    pub fn is_shut(&self) -> bool {
        self.hatch == Default::default()
    }
    /// Whether its hatch waits to be asked again before it opens.
    pub fn waits(&self) -> bool {
        self.twice.waits()
    }
    /// How far open one of them is, and where it goes.
    pub fn goes(&self, part: ShipPart) -> [f64; 2] {
        match part {
            ShipPart::Ramp => [self.hatch.0.at, self.hatch.1],
            ShipPart::Hood => [self.hood.0.at, self.hood.1],
            _ => [self.door.0.at, self.door.1],
        }
    }
    /// How far aside what slides before its hatch is, that goes with its landing gear, and how far open that is.
    pub fn way_in(&self) -> [f64; 2] {
        [self.gear.0.at, self.hatch.0.at]
    }
    /// Its landing gear, its hatch and its door on their ways: how far, how fast.
    pub fn ways(&self) -> [Way; 3] {
        [self.gear.0, self.hatch.0, self.door.0]
    }
    /// How far open its hatch is, and its door.
    pub fn open(&self) -> [f64; 2] {
        [self.hatch.0.at, self.door.0.at]
    }
    /// What the use key would do to a part of it, its engine on or off, as the key hints say it.
    pub fn says(&self, craft: Craft, part: ShipPart, runs: bool) -> &'static str {
        let of = |k: usize, to: f64| craft.rooms().map_or("", |r| r.doors[k].says[usize::from(to > 0.0)]);
        let start = craft.rooms().and_then(|r| r.start);
        match part {
            ShipPart::Ramp if self.waits() => "Confirm: open the hatch",
            ShipPart::Ramp => of(0, self.hatch.1),
            ShipPart::Door => of(1, self.door.1),
            ShipPart::Place(k) => craft.seats().get(k).map_or("", |p| p.name),
            ShipPart::Hood => start.map_or("", |s| s.hood.says[usize::from(self.hood.1 > 0.0)]),
            ShipPart::Starter => start.map_or("", |s| s.says[usize::from(runs)]),
        }
    }
    /// The boxes of its hatch and of its door's leaves as they are now.
    pub fn boxes<'a>(&self, s: &'a HullSolid) -> [&'a [Box]; 2] {
        [&s.hatch[stage(self.hatch.0.at, STAGES)], &s.door[stage(self.door.0.at, STAGES)]]
    }
    /// The boxes of what slides before its hatch.
    pub fn slides<'a>(&self, s: &'a HullSolid) -> &'a Spread<Box> {
        &s.slides[stage(self.gear.0.at, SLIDES)]
    }
}
/// The floors one walks on in it, its hatch's way in as far out as it is, the last of them, into `out`.
pub fn floors_in(out: &mut Vec<Floor>, craft: Craft, s: &HullSolid, doors: &Doors) {
    out.clear();
    out.extend(s.floors.iter().chain(craft.rooms().map(|r| (r.sill)(doors.open()[0])).as_ref()));
}
/// What of it one bumps into and what one stands on, within `reach` m of a place on the chart where one's feet are, added to those lists; stood otherwise than square to the chart, what one
/// stands on is told by `floor` alone.
pub fn near_in((solids, blocks): (&mut Vec<Solid>, &mut Vec<Solid>), s: &HullSolid, floors: &[Floor], doors: &Doors, stands: &Stands, feet: V3, reach: f64) {
    let ([x, y, z], p) = (stands.own(feet), &stands.parked);
    let met = |b: &&Box| b.low < y + OVER && b.top > y;
    let by = |b: &&Box| b.x1 > x - reach && b.x0 < x + reach && b.z1 > z - reach && b.z0 < z + reach;
    let block = |b: &Box| block_by(b, b.low, p, [0.0; 2]);
    blocks.extend(s.fixed.near([x, z], reach).chain(doors.slides(s).near([x, z], reach)).filter(met).map(block));
    blocks.extend(doors.boxes(s).into_iter().flatten().filter(met).filter(by).map(block));
    if !is_square(p) {
        return;
    }
    let near = floors.iter().filter(|f| f.x1 > x - reach && f.x0 < x + reach && f.z1 > z - reach && f.z0 < z + reach);
    solids.extend(near.chain(tops(s, [x, z], reach, y)).map(|f| crate::aboard::floor_of(f, p, [0.0; 2])));
}
/// The tops of what stands in it near a place of its frame, that one could step on or fall on from there.
fn tops(s: &HullSolid, at: [f64; 2], reach: f64, y: f64) -> impl Iterator<Item = &Floor> + '_ {
    s.tops.near(at, reach).filter(move |f| f.top0 < y + TALL && f.top0 > y - UNDER)
}
/// How high what one stands on in it is under a place on the chart, his feet as high as `y` there, it standing otherwise than square; none, or square: -∞.
pub fn floor(s: &HullSolid, floors: &[Floor], stands: &Stands, [x, y, z]: V3) -> f64 {
    if is_square(&stands.parked) {
        return f64::NEG_INFINITY;
    }
    let own = stands.own([x, y, z]);
    // (Leaning, a floor lies aside of where the upright through its foot meets it, by no more than this.)
    let near = floors.iter().filter(|f| f.x1 > own[0] - 1.0 && f.x0 < own[0] + 1.0 && f.z1 > own[2] - 1.0 && f.z0 < own[2] + 1.0);
    floor_over(near.chain(tops(s, [own[0], own[2]], 0.5, own[1])), &stands.parked, x, z)
}
/// How far a camera goes back from a place on the chart along a way (a unit long) before it meets it, at most `far`.
pub fn room(s: &HullSolid, doors: &Doors, stands: &Stands, from: V3, way: V3, far: f64) -> f64 {
    let (at, to, c) = (stands.own(from), stands.own_way(way), &s.cells);
    let (x1, z1) = (c.x0 + c.nx as f64 * 0.04, c.z0 + c.nz as f64 * 0.04);
    let end = [at[0] + to[0] * far, at[2] + to[2] * far];
    if at[0].max(end[0]) < c.x0 || at[0].min(end[0]) > x1 || at[2].max(end[1]) < c.z0 || at[2].min(end[1]) > z1 {
        return far;
    }
    doors.boxes(s).into_iter().chain([doors.slides(s).all()]).map(|b| clear_in(c, b, at, to, far, 0.25)).fold(far, f64::min)
}
/// Its floor there, of its rooms or of its hatch's way in as far out as that is now.
fn floor_now(rooms: &Rooms, doors: &Doors, [x, z]: [f64; 2]) -> Option<f64> {
    (rooms.floor)([x, z]).filter(|_| x > (rooms.sill)(doors.open()[0]).x0)
}
/// Whether feet there on the chart are on the floor of its rooms, or of its hatch's way in.
pub fn within(doors: &Doors, stands: &Stands, feet: V3) -> bool {
    let [x, y, z] = stands.own(feet);
    stands.rooms().and_then(|r| floor_now(r, doors, [x, z])).is_some_and(|fl| y > fl - 0.3 && y < fl + 2.5)
}
/// Whether feet there on the chart are in its hatch's way in, out of its rooms' wall: that does not shut on them.
pub fn in_hatch(doors: &Doors, stands: &Stands, feet: V3) -> bool {
    let [x, _, z] = stands.own(feet);
    stands.rooms().is_some_and(|r| x < -(r.room)(z)[1]) && within(doors, stands, feet)
}
/// Its rooms as the eye is in them, its lights so bright by groups (as they are dimmed): how much of what it sees is in there, so bright, and how much of the day comes in there. None: it is in none of
/// them.
pub fn room_seen(doors: &Doors, stands: &Stands, lit: &Lit, eye: &Gaze) -> Option<InCabin> {
    (stands.rooms()?.seen)(doors.open(), lit, &eye.told(|at| stands.own(at), |way| stands.own_way(way)))
}
/// What of it is in the middle of the view: an eye on the chart looking along a way (a unit long), within `reach` m, nothing of it before that; and how far off.
pub fn looked(s: &HullSolid, doors: &Doors, stands: &Stands, (eye, way): (V3, V3), reach: f64) -> Option<Met<ShipPart>> {
    let (from, to, boxes) = (stands.own(eye), stands.own_way(way), doors.boxes(s));
    let hood = doors.goes(ShipPart::Hood)[0];
    let inside = within(doors, stands, eye);
    let used = (stands.rooms()?.used)(doors.way_in()).map(|[lo, hi]| Spot { lo, hi });
    let doors = [ShipPart::Ramp, ShipPart::Door].into_iter().zip(used).enumerate().map(|(k, (part, spot))| ((part, k), spot));
    let panels = [ShipPart::Ramp, ShipPart::Door].into_iter().zip((stands.rooms()?.panels)()).map(|(part, [lo, hi])| ((part, 2), Spot { lo, hi }));
    let seats = stands.craft.seats().iter().enumerate().map(|(k, p)| ((ShipPart::Place(k), 2), p.spot));
    let start = stands.rooms()?.start.map(|s| (s.used)(hood)).unwrap_or_default();
    let start = [ShipPart::Hood, ShipPart::Starter].into_iter().zip(start).filter_map(|(part, b)| b.map(|[lo, hi]| ((part, 2), Spot { lo, hi })));
    // (What is in its rooms, only from in them: landed, its windshield is as high as one's eyes.)
    let all = doors.chain(panels).chain(seats).chain(start).filter(|l| inside || l.0.0 == ShipPart::Ramp);
    // (A door's own leaves are not in its way, nor a seat's own back in its.)
    let met = crate::used::looked(all, (from, to, from), reach, |(_, k), at| {
        let clear = |b: &[Box]| clear_in(&s.cells, b, from, to, at + 0.05, 0.0) >= at - 0.05;
        if k < 2 { clear(boxes[1 - k]) } else { boxes.into_iter().all(clear) }
    })?;
    Some(Met { what: met.what.0, off: met.off, spot: met.spot })
}
/// How far along a look what is solid of it is met, its doors as they are; `far` at the most.
pub fn met_at(s: &HullSolid, doors: &Doors, stands: &Stands, (eye, way): (V3, V3), far: f64) -> f64 {
    let (from, to) = (stands.own(eye), stands.own_way(way));
    doors.boxes(s).into_iter().map(|b| clear_in(&s.cells, b, from, to, far, 0.0)).fold(far, f64::min)
}
/// The same within one's reach: what the use key acts on.
pub fn in_reach(s: &HullSolid, doors: &Doors, stands: &Stands, looks: (V3, V3)) -> Option<ShipPart> {
    looked(s, doors, stands, looks, REACH).map(|l| l.what)
}
