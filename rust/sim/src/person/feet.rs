//! A character's feet (today's `lib/character/anim/feet.ts`). The gait is a person's: the foot comes down on its heel, rolls over its sole and
//! leaves by the toes; its way forward, its height and the knee's follow measured walking and running, a step as long and as frequent as people
//! make it at that speed. A foot on the ground stays where it was put, whatever he does meanwhile (on a slope, its sole along it). Lengths in the
//! average man's. Pure.
//! As Play in 3D has the ground (`foot::Ground`): the land alone to stand on, nothing built with steps or ledges (today's `solids`: a parked ship's
//! floors alone, which are in the ground's height here); so no stride shortened for stairs, no place sought for a sole beside an edge (today's
//! `badly`, `putDown`'s search, `steepAt`, `carriedAt`).
pub(crate) mod swing;

use base::sums::{cos, sin, sqrt};
use forms::person::math::{Eased, RAD, V3, between, clamp, eased, least, mix, most, toward, turn, turn_to};
use forms::person::pose::{FootAt, Grade, tilt_of};
pub use swing::{Manner, stance_slope, swings};

/// His measures, m: the ankle's height over the sole; the heel's end behind the ankle; the ball of the foot and the toes' tip ahead of it.
pub struct Body {
    pub height: f64,
    pub ankle: f64,
    pub shin: f64,
    pub thigh: f64,
    pub hip: f64,
    pub heel: f64,
    pub ball: f64,
    pub toe: f64,
}
pub const BODY: Body = Body { height: 1.8, ankle: 0.095, shin: 0.425, thigh: 0.43, hip: 0.092, heel: 0.07, ball: 0.155, toe: 0.222 };
pub const LEG: f64 = BODY.ankle + BODY.shin + BODY.thigh;

/// The ground as someone `size` times as tall as the average man meets it, lengths in shares of their own size (today's `groundFor`): its height
/// at a place, and how much it rises a metre along x and z there.
#[derive(Clone, Copy)]
pub struct Land<'a> {
    pub earth: &'a dyn Fn(f64, f64) -> f64,
    pub size: f64,
}
const APART: f64 = 0.12;
impl Land<'_> {
    /// Today's `surfaceAt`.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        if self.size == 1.0 { (self.earth)(x, z) } else { (self.earth)(x * self.size, z * self.size) * (1.0 / self.size) }
    }
    /// Today's `gradeAt`.
    pub fn grade(&self, x: f64, z: f64) -> Grade {
        [(self.at(x + APART, z) - self.at(x - APART, z)) / (2.0 * APART), (self.at(x, z + APART) - self.at(x, z - APART)) / (2.0 * APART)]
    }
}
/// Him as the rules of walking have him (`foot::Mover`), in shares of his size (today's `moverFor`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Him {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub go: [f64; 2],
    pub landed: f64,
    pub facing: f64,
    pub grounded: bool,
    pub crouched: bool,
    pub wind: f64,
    /// He faces where he looks, whichever way he goes.
    pub looks: bool,
}
impl Him {
    pub fn of(m: &crate::foot::Mover, size: f64) -> Him {
        let k = |v: f64| if size == 1.0 { v } else { v / size };
        Him { x: k(m.x), y: k(m.y), z: k(m.z), vx: k(m.vx), vy: k(m.vy), vz: k(m.vz), go: [k(m.go[0]), k(m.go[1])], landed: k(m.landed), facing: m.facing, grounded: m.grounded, crouched: m.crouched, wind: m.wind, looks: m.looks }
    }
}

/// A foot on the ground at a slope (radians, toes up): how far its ankle is ahead of where it is with the sole flat, how high, and how far its
/// toes are bent. On its heel's end toes up; heel up, on the ball of the foot, then the toes' tip.
pub fn rocker(slope: f64) -> (f64, f64, f64) {
    let Body { ankle: h, heel, ball, toe, .. } = BODY;
    if slope >= 0.0 {
        return (heel * cos(slope) - h * sin(slope) - heel, h * cos(slope) + heel * sin(slope), 0.0);
    }
    let bend = least(-slope, TOES_BEND);
    let a = h * sin(bend) - ball * cos(bend);
    let u = h * cos(bend) + ball * sin(bend);
    let over = -slope - bend;
    if over <= 0.0 {
        return (a + ball, u, bend);
    }
    let back = a - (toe - ball);
    (back * cos(over) + u * sin(over) + toe, u * cos(over) - back * sin(over), bend)
}
/// How far the toes bend up as the heel rises, before the foot goes over their tip.
const TOES_BEND: f64 = 35.0 * RAD;

/// A stride (two steps): its time, s, and its length, m; how much of it each foot is on the ground; how far ahead of the hips a foot comes down,
/// its sole flat, m; 0 a walk, 1 a run; how full the motion is: small at small steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    pub period: f64,
    pub stride: f64,
    pub duty: f64,
    pub front: f64,
    pub run: f64,
    pub full: f64,
}
/// How people go at a speed, m/s: longer and quicker steps as they walk faster, then running.
pub fn gait_of(speed: f64) -> Gait {
    let run = between(1.95, 2.8, speed);
    // Walking, a step's length is in proportion to its pace (0.0065 m for each step a minute); running, the pace hardly changes.
    let steps = mix(most(62.0, sqrt((60.0 * speed) / 0.0065)), 150.0 + 4.4 * speed, run);
    let stride = most(0.02, (speed * 120.0) / steps);
    let period = 120.0 / steps;
    let walking = (0.198 * stride, clamp(0.685 - 0.053 * speed, 0.58, 0.67));
    let front = 0.27 + 0.011 * speed;
    let running = (front, clamp((front + 0.605) / stride, 0.22, 0.6));
    Gait { period, stride, duty: mix(walking.1, running.1, run), front: mix(least(0.32, walking.0), running.0, run), run, full: mix(clamp(stride / 1.45, 0.12, 1.08), clamp(0.5 + 0.1 * speed, 0.6, 1.1), run) }
}

/// A place for a sole: under its ankle, the ground's height and its slope there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub grade: Grade,
}
/// The ways ahead and to the left of a heading: fx, fz, lx, lz.
#[derive(Clone, Copy)]
pub struct Ways {
    pub fx: f64,
    pub fz: f64,
    pub lx: f64,
    pub lz: f64,
}
pub fn ways(heading: f64) -> Ways {
    Ways { fx: sin(heading), fz: cos(heading), lx: cos(heading), lz: -sin(heading) }
}
/// Where the ankle is, the foot on that place, pointing there, its sole at that slope.
pub fn ankle_on(s: &Spot, heading: f64, slope: f64) -> V3 {
    let roll = rocker(slope);
    let w = ways(heading);
    let off = turn(tilt_of(s.grade), [w.fx * roll.0, roll.1, w.fz * roll.0]);
    [s.x + off[0], s.y + off[1], s.z + off[2]]
}
/// Where a foot goes down near (x, z) (today's `putDown`, on the land alone).
pub fn put_down(g: &Land, x: f64, z: f64) -> Spot {
    Spot { x, y: g.at(x, z), z, grade: g.grade(x, z) }
}

/// On its way: where its ankle was as it left, how it was turned and bent, the ground it left; whether it is a stride's or a small step of one
/// who stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaving {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub heading: f64,
    pub slope: f64,
    pub bend: f64,
    pub ground: Spot,
    pub small: bool,
}
/// A foot: where it is (`at`); on the ground at `on`, where it stays, or on its way: how far along (`u`, 0 to 1), from where, and where to
/// (`on`); how much of its way it goes a second; on its way, where it makes for (`aim`: `on` follows it); how much higher it goes than it would,
/// to clear what is in between, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub at: FootAt,
    pub planted: bool,
    pub on: Spot,
    pub u: f64,
    pub from: Option<Leaving>,
    pub rate: f64,
    pub aim: Spot,
    pub over: Eased,
}
/// How he stands: each foot's place from under him (to his left, ahead, m), turned out this much (radians); his left's, his right's.
pub type Stance = [[f64; 3]; 2];
/// Standing with their feet so far from their middle (m), the legs even.
pub fn even_at(apart: f64) -> Stance {
    [[apart, 0.018, 9.0 * RAD], [-apart, -0.018, -9.0 * RAD]]
}
/// Where a foot belongs when he stands still, the ground there, and the way it points.
pub fn home(m: &Him, g: &Land, side: usize, stance: &Stance) -> (Spot, f64) {
    let [aside, ahead, out] = stance[side];
    let w = ways(m.facing);
    (put_down(g, m.x + w.lx * aside + w.fx * ahead, m.z + w.lz * aside + w.fz * ahead), m.facing + out)
}
pub(super) fn placed(f: &Foot, on: Spot, heading: f64, slope: f64) -> Foot {
    let [x, y, z] = ankle_on(&on, heading, slope);
    Foot { at: FootAt { x, y, z, heading, slope, bend: rocker(slope).2, grade: on.grade, knee: f.at.knee }, planted: true, on, u: 0.0, from: None, ..*f }
}
/// A foot standing where it belongs.
pub fn foot_at_home(m: &Him, g: &Land, side: usize, stance: &Stance) -> Foot {
    let (h, heading) = home(m, g, side, stance);
    let blank = Foot { at: FootAt { x: 0.0, y: 0.0, z: 0.0, heading: 0.0, slope: 0.0, bend: 0.0, grade: [0.0; 2], knee: None }, planted: true, on: h, u: 0.0, from: None, rate: 0.0, aim: h, over: eased(0.0) };
    placed(&blank, h, heading, 0.0)
}
/// A foot come down where it is (off a jump): its sole on what is under it.
pub fn come_down(f: &Foot, g: &Land, m: &Him) -> Foot {
    let w = ways(f.at.heading);
    let roll = rocker(f.at.slope);
    let (x, z) = (f.at.x - w.fx * roll.0, f.at.z - w.fz * roll.0);
    let mut on = Spot { x, y: g.at(x, z), z, grade: g.grade(x, z) };
    // (Beside something narrow he came down on: on it, with him.)
    if on.y < m.y - 0.25 {
        on = put_down(g, x, z);
    }
    Foot { at: FootAt { knee: None, ..f.at }, planted: true, on, u: 0.0, from: None, rate: 0.0, aim: on, over: eased(0.0) }
}
/// Off the ground, from where it is; `small`: a small step of one who stands.
pub fn lifted(f: &Foot, small: bool) -> Foot {
    let a = f.at;
    Foot { planted: false, u: 0.0, from: Some(Leaving { x: a.x, y: a.y, z: a.z, heading: a.heading, slope: a.slope, bend: a.bend, ground: f.on, small }), over: eased(0.0), ..*f }
}

/// His legs reach this far, m, from the hip's joint to the ankle.
pub const REACHES: f64 = BODY.thigh + BODY.shin - 0.004;
/// How much too high a hip is to reach an ankle there.
pub fn too_high(hip: V3, a: V3, reach: f64) -> f64 {
    hip[1] - a[1] - sqrt(most(0.03, reach * reach - (hip[0] - a[0]) * (hip[0] - a[0]) - (hip[2] - a[2]) * (hip[2] - a[2])))
}
/// Over its toes no further than this.
const TIPTOE: f64 = -70.0 * RAD;
/// The sole's slope a foot on the ground needs for the hip to reach it: its heel up, as little as does.
pub fn heel_for(f: &Foot, hip: V3) -> f64 {
    let high = |slope: f64| too_high(hip, ankle_on(&f.on, f.at.heading, slope), REACHES);
    let flat = high(0.0);
    if flat <= 0.0 || high(TIPTOE) > flat - 0.01 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, TIPTOE);
    for _ in 0..7 {
        let mid = (lo + hi) / 2.0;
        if high(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
        debug_assert!(lo >= hi);
    }
    hi
}
/// On the ground: it stays there, its sole at `slope`, turning on its ball towards `heading` at most `pivot` radians.
pub fn stays(f: &Foot, slope: f64, dt: f64, heading: f64, pivot: f64) -> Foot {
    let mut on = f.on;
    let mut h = f.at.heading;
    let round = clamp(turn_to(h, heading), -pivot, pivot);
    if round.abs() > 1e-4 {
        let (a, b) = (ways(h), ways(h + round));
        on = Spot { x: on.x + (a.fx - b.fx) * BODY.ball, z: on.z + (a.fz - b.fz) * BODY.ball, ..on };
        h += round;
    }
    let to = f.at.slope + (slope - f.at.slope) * toward(38.0, dt);
    placed(f, on, h, if to.abs() < 1e-4 { 0.0 } else { to })
}
