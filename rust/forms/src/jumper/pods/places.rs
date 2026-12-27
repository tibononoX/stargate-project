//! Where each part of a drive pod is on its way out: its arm level all the way, one length out of another; the panel riding round the arm's end on
//! its two toothed racks as it goes, its top leaning out; the engine swinging up on its bars. The racks are the panel's own curve: a pinion at the
//! arm's end keeps so far off its inner face, and rolls up it. Not today's (docs/systems/the-jumper.md, "Why so"), but how the engine swings.
use super::arm::{AXLE, PITCH, SLIDES};
use super::{BAR, PIVOTS};
use crate::jumper::engine::{AFT, APART};
use crate::jumper::mesh::{add, cross, mul};
use crate::jumper::relief::{least as min, most as max};
use crate::jumper::shape::{SHAPE, section};
use crate::jumper::side::{flank_of, side_surface};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::{asin, atan2, length, power};
use std::f64::consts::PI;

const DEG: f64 = PI / 180.0;

/// Its moving parts: the arm's lengths from the hull out, the two pinions on its end (on one axle, turning together).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PodPart {
    Panel,
    Engine,
    Half,
    AftBar,
    ForeBar,
    Casing,
    Flare,
    Knuckle,
    Arm,
    Pinions,
}
pub const PARTS: usize = 10;
pub const POD_PARTS: [PodPart; PARTS] =
    [PodPart::Panel, PodPart::Engine, PodPart::Half, PodPart::AftBar, PodPart::ForeBar, PodPart::Casing, PodPart::Flare, PodPart::Knuckle, PodPart::Arm, PodPart::Pinions];
/// Where a part is: the ways its three axes point, and where its own origin is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub at: V3,
}
/// A place of a part, and a way, once it is there.
pub fn put(m: &Place, p: V3) -> V3 {
    add(m.at, facing(m, p))
}
pub fn facing(m: &Place, [x, y, z]: V3) -> V3 {
    [m.x[0] * x + m.y[0] * y + m.z[0] * z, m.x[1] * x + m.y[1] * y + m.z[1] * z, m.x[2] * x + m.y[2] * y + m.z[2] * z]
}
/// One after another: what `b` puts somewhere, put by `a`; what undoes one (of those that stretch nothing).
pub(crate) fn after(a: &Place, b: &Place) -> Place {
    Place { x: facing(a, b.x), y: facing(a, b.y), z: facing(a, b.z), at: put(a, b.at) }
}
fn undo(m: &Place) -> Place {
    let turned = Place { x: [m.x[0], m.y[0], m.z[0]], y: [m.x[1], m.y[1], m.z[1]], z: [m.x[2], m.y[2], m.z[2]], at: [0.0; 3] };
    Place { at: mul(facing(&turned, m.at), -1.0), ..turned }
}
/// The same on the other side of the ship.
pub fn across(&Place { x, y, z, at }: &Place) -> Place {
    Place { x: [x[0], -x[1], -x[2]], y: [-y[0], y[1], y[2]], z: [-z[0], z[1], z[2]], at: [-at[0], at[1], at[2]] }
}
/// Turned so far about a line along the ship (radians, its top inward), from one place across it to another, so far along.
fn about(turn: f64, [x, y]: P2, [tx, ty]: P2, along: f64) -> Place {
    let (c, s) = (cos(turn), sin(turn));
    Place { x: [c, s, 0.0], y: [-s, c, 0.0], z: [0.0, 0.0, 1.0], at: [tx - (x * c - y * s), ty - (x * s + y * c), along] }
}
fn out_by(x: f64) -> Place {
    about(0.0, [0.0; 2], [x, 0.0], 0.0)
}
fn soft(t: f64) -> f64 {
    let k = max([0.0, min([1.0, t])]);
    k * k * (3.0 - 2.0 * k)
}

/// How far the arm's end goes out, m: the one number to turn for a pod nearer the hull or further from it.
pub const REACH: f64 = 1.45;
/// How far the panel's top leans out on that way, quicker at first (`BENT`), and how much more as the engine swings up.
const TURN: P2 = [27.5 * DEG, 4.5 * DEG];
const BENT: f64 = 0.8;
/// How much of it all is the arm's way, from its start, and the engine's, to its end.
const SHARE: f64 = 0.56;
/// Round the panel, from where to where the pinions climb (m from the floor's middle); from how much of the arm's way on, the panel out of the
/// hull's side by then; how much of the climb while the bars still lie across the racks over them, the rest once these swing up, from how much of
/// their way on.
pub const CLIMB: P2 = [1.75, 2.12];
const CLIMBS: f64 = 0.3;
const UNDER_BARS: f64 = 0.3;
const PAST_BARS: f64 = 0.25;
/// Once up, the engine's half by the hull slides out of the other, from so much of the engine's way to so much, then comes aft; how far round it
/// all leans then.
const SLIDE: P2 = [0.35, 0.85];
/// How far out each of the engine's bars turns from `BAR.x`: the aft one inside the other, so that it goes by that one's pin.
pub(super) const BESIDE: [f64; 2] = [-0.0205, 0.0];
const ROLL: f64 = 16.0 * DEG;

/// The pinions' axle on the panel, all along the climb: where (across, up), which way the racks are from it, how far round it has turned there (radians).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Axle {
    at: P2,
    faces: f64,
    turned: f64,
}
const STEPS: usize = 64;

/// The pods' ways, worked out once: the pinions' climb round the panel, and where each part is shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Ways {
    climb: Vec<Axle>,
    shut: [Place; PARTS],
}
impl Default for Ways {
    fn default() -> Ways {
        Ways::new()
    }
}
impl Ways {
    pub fn new() -> Ways {
        let climb = climb();
        let shut = posed(&climb, 0.0);
        Ways { climb, shut }
    }
    /// Where each part is made, shut.
    pub fn shut(&self, part: PodPart) -> Place {
        self.shut[part as usize]
    }
    /// Where the pinions' axle is, shut (across, up).
    pub fn axle(&self) -> P2 {
        self.climb[0].at
    }
    /// Which way the racks are from it, shut (radians).
    pub fn faces(&self) -> f64 {
        self.climb[0].faces
    }
    /// Where each part of the port pod is, so much of the way out (0 shut, 1 out), from where it is shut: by `PodPart as usize`.
    pub fn places(&self, out: f64) -> [Place; PARTS] {
        let now = posed(&self.climb, out);
        std::array::from_fn(|k| after(&now[k], &undo(&self.shut[k])))
    }
}
/// The axle rolls on the racks' pitch line, so far off the panel's inner face, without slipping.
fn climb() -> Vec<Axle> {
    let flank = flank_of(&SHAPE, &section(&SHAPE, 0.04, &[], &[]));
    let side = side_surface(&SHAPE, &flank, 1.0);
    let at = |k: usize| {
        let r = CLIMB[0] + (CLIMB[1] - CLIMB[0]) * (k as f64 / STEPS as f64);
        let (p, q, n) = (side.at(0.0, r, -super::THICK - AXLE), side.at(0.0, r, -super::THICK - AXLE + PITCH), side.out(0.0, r));
        ([p[0], p[1]], [q[0], q[1]], atan2(n[1], n[0]))
    };
    let (mut rolled, mut last, from) = (0.0, at(0).1, at(0).2);
    (0..=STEPS)
        .map(|k| {
            let (p, on, facing) = at(k);
            rolled += length([on[0] - last[0], on[1] - last[1]]);
            last = on;
            Axle { at: p, faces: facing, turned: facing - from - rolled / PITCH }
        })
        .collect()
}
fn climbed(climb: &[Axle], up: f64) -> Axle {
    let at = max([0.0, min([1.0, up])]) * STEPS as f64;
    let k = (at.floor() as usize).min(STEPS - 1);
    let (a, b, t) = (climb[k], climb[k + 1], at - k as f64);
    Axle { faces: a.faces, at: [a.at[0] + (b.at[0] - a.at[0]) * t, a.at[1] + (b.at[1] - a.at[1]) * t], turned: a.turned + (b.turned - a.turned) * t }
}

/// The frame each part is made in (the hull's own, but the bars'), so much of the way out.
fn posed(climb: &[Axle], out: f64) -> [Place; PARTS] {
    let (go, swing) = (soft(out / SHARE), soft((out - 1.0 + SHARE) / SHARE));
    let turn = (TURN[0] * (1.0 + BENT) * go) / (go + BENT) + TURN[1] * swing;
    let up = UNDER_BARS * soft((go - CLIMBS) / (1.0 - CLIMBS)) + (1.0 - UNDER_BARS) * soft((swing - PAST_BARS) / (1.0 - PAST_BARS));
    // Level, the arm's end carries the axle straight out; the panel lies so turned on it, by where the axle has climbed to.
    let (shut, axle) = (climb[0].at, climbed(climb, up));
    let end = [shut[0] + REACH * go, shut[1]];
    let panel = about(-turn, axle.at, end, 0.0);
    let arm = SLIDES.map(|share| out_by(REACH * share * go));
    // Its bars: up in a plane that leans in from the panel's own. (While the engine is still by the hull they hold it level, whatever the panel does.)
    let pin = put(&panel, [BAR.x, BAR.y, 0.0]);
    let low = max([0.0, BAR.y - pin[1]]) / BAR.long;
    let held = asin(low / power(1.0 + power(low / 0.22, 6.0), 1.0 / 6.0));
    let lift = held + (PI / 2.0 - held) * swing;
    let lean = turn - BAR.lean;
    let rise = [sin(lean), cos(lean), 0.0];
    let bz = add(mul([0.0, 0.0, 1.0], cos(lift)), mul(rise, sin(lift)));
    let bx = [cos(lean), -sin(lean), 0.0];
    let bar = |along: f64, by: f64| Place { x: bx, y: cross(bz, bx), z: bz, at: add([pin[0], pin[1], along], mul(bx, by)) };
    let top = put(&bar(PIVOTS[0], 0.0), [0.0, 0.0, BAR.long]);
    let engine = about(ROLL * swing, [BAR.x, BAR.y], [top[0], top[1]], top[2] - PIVOTS[0] - BAR.long);
    let slid = -APART * soft((swing - SLIDE[0]) / (SLIDE[1] - SLIDE[0]));
    let half = after(&engine, &about(0.0, [0.0; 2], [slid, 0.0], -AFT * soft((swing - SLIDE[1]) / (1.0 - SLIDE[1]))));
    [panel, engine, half, bar(PIVOTS[0], BESIDE[0]), bar(PIVOTS[1], BESIDE[1]), arm[0], arm[1], arm[2], arm[3], about(axle.turned - turn, shut, end, 0.0)]
}
