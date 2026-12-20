//! Where each part of a drive pod is on its way out (today's `ships/pods.ts` `podPlaces`): the panel out, down and round, the engine swinging up on
//! its bars, the carriage riding up the panel, the piston straightening in step, clear of the bay's floor. Sums in today's order, to the bit.
use super::{BAR, HINGE, PIVOTS, ROOT, SINK, carriage_long, carriage_way, slide_long};
use crate::jumper::engine::{RAILS_SHORT, plate_of};
use crate::jumper::mesh::{add, cross, mul};
use crate::jumper::relief::{least as min, most as max};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::{asin, atan2, exp, length, power, tan};
use std::f64::consts::PI;

const DEG: f64 = PI / 180.0;

/// Its moving parts: the piston's rails and its lengths from the hull's pin out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PodPart {
    Panel,
    Carriage,
    Engine,
    Half,
    AftBar,
    ForeBar,
    Socket,
    Rails,
    Stage1,
    Stage2,
    Stage3,
}
pub const POD_PARTS: [PodPart; 11] = [
    PodPart::Panel,
    PodPart::Carriage,
    PodPart::Engine,
    PodPart::Half,
    PodPart::AftBar,
    PodPart::ForeBar,
    PodPart::Socket,
    PodPart::Rails,
    PodPart::Stage1,
    PodPart::Stage2,
    PodPart::Stage3,
];
impl PodPart {
    /// Today's name of it.
    pub fn name(self) -> &'static str {
        ["panel", "carriage", "engine", "half", "aftBar", "foreBar", "socket", "rails", "stage1", "stage2", "stage3"][self as usize]
    }
}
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
/// One after another: what `b` puts somewhere, put by `a`; what undoes one (none of them stretches anything).
fn after(a: &Place, b: &Place) -> Place {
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
fn soft(t: f64) -> f64 {
    let k = max([0.0, min([1.0, t])]);
    k * k * (3.0 - 2.0 * k)
}
/// The panel's way: out so far and down so far (m), its top leaning out by so much, quicker at first; straight out for the first hand's breadth.
/// Then, as the engine swings up, a little more (`LAST`: out, up, turn). It turns about `HUB` (across, up).
const HUB: P2 = [1.75, 1.0];
struct Way {
    out: f64,
    down: f64,
    turn: f64,
    straight: f64,
    bent: f64,
}
const WAY: Way = Way { out: 1.32, down: 0.48, turn: 27.5 * DEG, straight: 0.06, bent: 0.8 };
const LAST: [f64; 3] = [0.01, 0.03, 4.5 * DEG];
/// How much of it all is the panel's way, from its start, and the engine's, to its end; how far into the engine's the carriage takes the rest of
/// its way up; how gently it comes to the top of its way before that; how far up its way it may go while the bars lie along the panel over it.
const SHARE: f64 = 0.56;
const RISE: f64 = 0.5;
const EASE: f64 = 0.12;
const UNDER_BARS: f64 = 0.55;
/// How far the half of its engine by the hull slides out of the other, once up; how far round it leans then.
const APART: f64 = 0.19;
const ROLL: f64 = 16.0 * DEG;
/// How far each of the piston's lengths is drawn out of the rails, as a share of the last's way (the rails', then each length's).
pub const SHARES: [f64; 4] = [0.0, 0.345, 0.86, 1.0];
/// So much, kept between 0 and 1, eased into 1 over so much either side of it.
fn within(k: f64, e: f64) -> f64 {
    if k < 0.0 {
        0.0
    } else if k < 1.0 - e {
        k
    } else if k > 1.0 + e {
        1.0
    } else {
        k - power(k - 1.0 + e, 2.0) / (4.0 * e)
    }
}
/// The less of two, eased where they meet over so much.
fn lesser(a: f64, b: f64, e: f64) -> f64 {
    let h = max([0.0, min([1.0, 0.5 + (b - a) / (2.0 * e)])]);
    b + (a - b) * h - e * h * (1.0 - h)
}

/// The panel so much of the way out: how far along its own way and the engine's, how far turned, its place.
struct Panel {
    go: f64,
    swing: f64,
    turn: f64,
    panel: Place,
}
fn panel_at(out: f64) -> Panel {
    let (go, swing) = (soft(out / SHARE), soft((out - 1.0 + SHARE) / SHARE));
    let down = |k: f64| k - WAY.straight * (1.0 - exp(-k / WAY.straight));
    let turn = (WAY.turn * (1.0 + WAY.bent) * go) / (go + WAY.bent) + LAST[2] * swing;
    let by = [WAY.out * go + LAST[0] * swing, (-WAY.down * down(go)) / down(1.0) + LAST[1] * swing];
    Panel { go, swing, turn, panel: about(-turn, HUB, [HUB[0] + by[0], HUB[1] + by[1]], 0.0) }
}
/// The carriage so much of the way out, and the panel's pin on it: up the panel as the panel goes down, keeping that pin as high as it was, as far
/// as the bars lying over it let it; what is left of its way once the engine is up.
fn carriage_at(panel: &Place, swing: f64) -> (Place, V3) {
    let (way, long) = (carriage_way(), carriage_long());
    let foot = put(panel, [HINGE[0], HINGE[1], 0.0]);
    let wanted = within((HINGE[1] - foot[1]) / (facing(panel, [way[0], way[1], 0.0])[1] * long), EASE);
    let kept = max([0.0, lesser(wanted, UNDER_BARS + swing, 0.08)]);
    let last = kept + (1.0 - kept) * soft((swing - RISE) / (1.0 - RISE));
    let carriage = after(panel, &about(0.0, HINGE, [HINGE[0] + way[0] * long * last, HINGE[1] + way[1] * long * last], 0.0));
    (carriage, put(&carriage, [HINGE[0], HINGE[1], 0.0]))
}
/// The piston passes over the bay floor's outer edge (`LEDGE`: across, up), and over its floor by the hole to the well: so much clear of them.
pub const LEDGE: P2 = [1.475, 0.099];
const BY_WELL: f64 = 0.12;
const CLEAR: f64 = 0.006;
/// How little the piston can slope down so much of the way out, its root no lower than it sinks, clear of the bay's floor.
fn flattest(out: f64) -> f64 {
    let Panel { panel, swing, .. } = panel_at(out);
    let (_, tip) = carriage_at(&panel, swing);
    let (dx, t) = (tip[0] - ROOT[0], plate_of(1, slide_long())[0]);
    let mut root = ROOT[1] - SINK;
    for _ in 0..3 {
        let reach = length([dx, tip[1] - root]);
        // (Over each, the piston's middle at least so high: its depth under that, straight down.)
        let over = |x: f64, floor: f64, deep: f64| {
            let a = (x - ROOT[0]) / dx;
            (floor + (deep * reach) / dx + CLEAR - tip[1] * a) / (1.0 - a)
        };
        let rails = ROOT[0] + ((slide_long() - RAILS_SHORT) * dx) / reach;
        root = max([ROOT[1] - SINK, over(LEDGE[0], LEDGE[1], t), over(rails, BY_WELL, t + 0.006)]);
    }
    atan2(tip[1] - root, dx)
}
/// From each moment on (so far out, so many steps along the way), the steepest it must still be: it only ever straightens.
const STEPS: usize = 400;
/// How much of the panel's way the piston takes to straighten from how it lies shut to that.
const BEND: f64 = 0.6;

/// The pods' ways, worked out once: the steepest the piston must still be from each moment on, and where each part is shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Ways {
    ahead: Vec<f64>,
    shut: [Place; 11],
}
impl Default for Ways {
    fn default() -> Ways {
        Ways::new()
    }
}
impl Ways {
    pub fn new() -> Ways {
        let mut ahead: Vec<f64> = (0..=STEPS).map(|k| flattest(k as f64 / STEPS as f64)).collect();
        for k in (0..STEPS).rev() {
            ahead[k] = min([ahead[k], ahead[k + 1]]);
        }
        let shut = posed(&ahead, 0.0);
        Ways { ahead, shut }
    }
    /// Where each part is made, shut (today's `SHUT`).
    pub fn shut(&self, part: PodPart) -> Place {
        self.shut[part as usize]
    }
    /// Where each part of the port pod is, so much of the way out (0 shut, 1 out), from where it is shut: by `PodPart as usize`.
    pub fn places(&self, out: f64) -> [Place; 11] {
        let now = posed(&self.ahead, out);
        std::array::from_fn(|k| after(&now[k], &undo(&self.shut[k])))
    }
}
/// The same, its ways worked out for this once (today's `podPlaces`): `Ways::new` once, then `places`, where it is asked often.
pub fn pod_places(out: f64) -> [Place; 11] {
    Ways::new().places(out)
}
fn ahead_at(ahead: &[f64], out: f64) -> f64 {
    let at = max([0.0, min([STEPS as f64, out * STEPS as f64])]);
    let k = min([(STEPS - 1) as f64, at.floor()]);
    let i = k as usize;
    ahead[i] + (ahead[i + 1] - ahead[i]) * (at - k)
}

/// The frame each part is made in (the panel, the engine and its half: the hull's own), so much of the way out.
fn posed(ahead: &[f64], out: f64) -> [Place; 11] {
    let Panel { go, swing, turn, panel } = panel_at(out);
    // Its bars: up in a plane that leans in from the panel's own. (While the engine is still by the hull they hold it level, whatever the panel does.)
    let pin = put(&panel, [BAR.x, BAR.y, 0.0]);
    let low = max([0.0, BAR.y - pin[1]]) / BAR.long;
    let held = asin(low / power(1.0 + power(low / 0.22, 6.0), 1.0 / 6.0));
    let lift = held + (PI / 2.0 - held) * swing;
    let lean = turn - BAR.lean;
    let up = [sin(lean), cos(lean), 0.0];
    let bz = add(mul([0.0, 0.0, 1.0], cos(lift)), mul(up, sin(lift)));
    let bx = [cos(lean), -sin(lean), 0.0];
    let bar = |along: f64| Place { x: bx, y: cross(bz, bx), z: bz, at: [pin[0], pin[1], along] };
    let end = put(&bar(PIVOTS[0]), [0.0, 0.0, BAR.long]);
    let engine = about(ROLL * swing, [BAR.x, BAR.y], [end[0], end[1]], end[2] - PIVOTS[0] - BAR.long);
    let slid = APART * soft((swing - 0.35) / 0.65);
    // Its piston, straight from the hull's pin to the carriage's, turning about the one: from how it lies shut to the steepest it must still be.
    let (carriage, tip) = carriage_at(&panel, swing);
    let shut_slope = atan2(HINGE[1] - ROOT[1], HINGE[0] - ROOT[0]);
    let steep = shut_slope + (ahead_at(ahead, out) - shut_slope) * soft(go / BEND);
    let root = [ROOT[0], max([ROOT[1] - SINK, min([ROOT[1], tip[1] - tan(steep) * (tip[0] - ROOT[0])])])];
    let reach = length([tip[0] - root[0], tip[1] - root[1]]);
    let sx = [(tip[0] - root[0]) / reach, (tip[1] - root[1]) / reach, 0.0];
    let long = |k: usize| {
        let at = SHARES[k] * (reach - slide_long());
        Place { x: sx, y: [-sx[1], sx[0], 0.0], z: [0.0, 0.0, 1.0], at: [root[0] + sx[0] * at, root[1] + sx[1] * at, 0.0] }
    };
    [
        panel,
        carriage,
        engine,
        after(&engine, &about(0.0, [0.0, 0.0], [-slid, 0.0], 0.0)),
        bar(PIVOTS[0]),
        bar(PIVOTS[1]),
        about(0.0, ROOT, root, 0.0),
        long(0),
        long(1),
        long(2),
        long(3),
    ]
}
