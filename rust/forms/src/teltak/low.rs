//! What the Tel'tak is underneath, its port half: a keel hanging along its middle, two barred panes in its flank; the hull going up from there to the walls its
//! landing skids slide along: down along its foot once its wings are in, drawn up into the hull as it flies (the owner, 2026-12-27). Measured in the two stills
//! over the ice, their cameras worked out from the hull's own places: what is seen in both agrees to 0.1 of the unit (docs/TELTAK_PLAN.md, "Measured"); but under
//! its rooms, where it is a little fuller, for their floor to lie low.
use super::line::{Line, Over, mix, ruled, smooth, straight};
use super::shape::{LIP, metres, round_back};
use crate::jumper::V3;
use crate::jumper::mesh::add;

/// The keel's lowest line, from under the nose aft; the line its flank comes down from.
const KEEL: [V3; 8] =
    [[0.01, -1.1, 6.6], [0.08, -1.3, 5.4], [0.14, -1.57, 4.0], [0.15, -1.71, 2.4], [0.15, -1.89, 0.8], [0.15, -2.28, -0.9], [0.15, -2.52, -2.4], [0.15, KEEL_LOW, -4.4]];
const EDGE: [V3; 8] =
    [[0.02, -1.06, 6.6], [0.42, -1.1, 5.4], [0.68, -1.18, 4.0], [0.84, -1.40, 2.4], [0.95, -1.42, 0.8], [1.08, -1.46, -0.9], [1.22, -1.58, -2.4], [1.5, -1.9, -4.9]];
/// How low its keel hangs as it flies; the ground once it is down, that its skids stand on.
const KEEL_LOW: f64 = -2.7;
pub const GROUND: f64 = -2.02;
/// The line its keel draws up to, along the ship: how high at the middle, how much higher each step fore; how much is left of it.
pub const DRAWN: [f64; 3] = [-1.552, 0.0745, 0.12];
/// The top of the slope its keel ends in, on its middle.
const END: V3 = [0.0, -1.9, -5.2];
/// Where the side before the wing ends, a hair under it (`shape::SIDE_FOOT`): its thickness is not seen from under.
const SIDE: [V3; 6] = [[2.27, -1.22, 3.62], [2.54, -1.35, 2.97], [2.94, -1.50, 2.5], [3.32, -1.67, 2.12], [3.6, -1.80, 1.83], [3.86, -1.87, 1.57]];
/// The wall its skids slide along: its line from fore to aft, how high its top is; the ledge outside it, that it goes down to.
const WALL: [V3; 6] = [[3.45, -1.82, 1.3], [3.6, -1.6, -0.6], [3.75, -1.52, -2.3], [4.1, -1.4, -4.1], [4.35, -1.3, -5.8], [4.42, -1.3, -7.5]];
const LEDGE: f64 = -1.7;
/// What the ledge goes out to: the brow's foot, then the lip.
const LEDGE_FORE: [V3; 2] = [[3.86, -1.87, 1.57], [4.0, -1.74, -0.6]];
/// How far along its line each stretch of the underside begins and ends: the keel's edge by the side, then by the wall as far as the keel goes.
const ALONG: [f64; 2] = [4.0, 1.45];

/// How far along a line that goes aft it is so far along the ship.
fn reached(line: &Line, z: f64) -> f64 {
    let (mut a, mut b) = (0.0, 1.0);
    for _ in 0..40 {
        let m = (a + b) / 2.0;
        if line.at(m)[2] > z { a = m } else { b = m }
    }
    (a + b) / 2.0
}
/// The ledge's line along the wall: no higher than its top.
fn ledge_in() -> [V3; 6] {
    WALL.map(|p| [p[0], p[1].min(LEDGE), p[2]])
}
/// What it goes out to: from the side's foot under the brow, then along the lip.
fn ledge_out() -> Vec<V3> {
    LEDGE_FORE.iter().chain(&LIP).copied().collect()
}
/// The wall's line, as far aft as the keel's edge goes: so much of it.
const BY_KEEL: f64 = 0.72;

pub fn keel() -> Over {
    metres(ruled(smooth(&EDGE), smooth(&KEEL)))
}
/// What its flank slides up along as it draws in: the hull's own, a hair within it, down to where it then ends.
pub fn keel_guide() -> Over {
    let within = |p: V3| add(p, [-0.02, 0.0, 0.0]);
    let foot: Vec<V3> = EDGE
        .iter()
        .zip(KEEL)
        .map(|(e, k)| {
            let line = DRAWN[0] + DRAWN[1] * e[2];
            within(mix(*e, k, ((e[1] - line) / (e[1] - k[1])).max(0.0) + 0.04))
        })
        .collect();
    metres(ruled(smooth(&EDGE.map(within)), smooth(&foot)))
}
/// The strip its two flanks meet at.
pub fn keel_foot() -> Over {
    metres(ruled(smooth(&KEEL), smooth(&KEEL.map(|p| [0.0, p[1], p[2]]))))
}
pub fn keel_end() -> Over {
    metres(ruled(straight(KEEL[7], EDGE[7]), straight(end_out(), EDGE[7])))
}
/// The strip its foot ends in, up that slope.
pub fn keel_tail() -> Over {
    let middle = |p: V3| [0.0, p[1], p[2]];
    metres(ruled(straight(middle(KEEL[7]), KEEL[7]), straight(END, end_out())))
}
/// Where the slope's top is, as far out as the foot's strip.
fn end_out() -> V3 {
    mix(END, EDGE[7], KEEL[7][0] / EDGE[7][0])
}
/// The underside: before the wing, from the keel out to the side's foot; the step from there in to the wall; along the wall; then aft to the back.
pub fn fore() -> Over {
    let edge = Line::through(&EDGE);
    let [a, b] = ALONG.map(|z| reached(&edge, z));
    metres(ruled(Box::new(move |u| edge.at(mix([a; 3], [b; 3], u)[0])), smooth(&SIDE)))
}
/// How far fore, up and in from there it goes on, into the nose: no gap under its round side.
pub fn chin() -> Over {
    let edge = Line::through(&EDGE);
    let from = edge.at(reached(&edge, ALONG[0]));
    let up = |p: V3| [p[0] * 0.78, p[1] + 0.1, p[2] + 0.95];
    metres(ruled(straight(from, SIDE[0]), straight(up(from), up(SIDE[0]))))
}
/// What closes its outer side, up into the nose's.
pub fn cheek() -> Over {
    let foot = [[2.12, -0.76, 2.85], [2.14, -0.93, 3.34], [2.2, -1.2, 3.62], [2.03, -1.14, 4.1], [SIDE[0][0] * 0.78, SIDE[0][1] + 0.1, SIDE[0][2] + 0.95]];
    metres(ruled(smooth(&foot), smooth(&foot.map(|p| add(p, [-0.2, 0.35, 0.0])))))
}
pub fn step() -> Over {
    let edge = Line::through(&EDGE);
    let from = edge.at(reached(&edge, ALONG[1]));
    metres(ruled(straight(from, SIDE[5]), straight(from, WALL[0])))
}
pub fn along() -> Over {
    let (edge, wall) = (Line::through(&EDGE), Line::through(&WALL));
    let from = reached(&edge, ALONG[1]);
    metres(ruled(Box::new(move |u| edge.at(from + (1.0 - from) * u)), Box::new(move |u| wall.at(BY_KEEL * u))))
}
pub fn aft() -> Over {
    let at = Line::through(&WALL).at(BY_KEEL);
    let fore = move |u: f64| if u < BENT { mix(END, EDGE[7], u / BENT) } else { mix(EDGE[7], at, (u - BENT) / (1.0 - BENT)) };
    metres(ruled(Box::new(fore), round_back(ledge_in()[5])))
}
/// Where across the last of it the keel's own edge comes.
const BENT: f64 = 0.35;
pub fn wall() -> Over {
    metres(ruled(smooth(&WALL), smooth(&ledge_in())))
}
/// The skid, down: from over the ledge to the ground, from the panel's end to the back corner, upright, a hand out from the wall.
pub fn skid() -> Over {
    let wall = Line::through(&WALL);
    let (from, to) = (reached(&wall, -2.2), 1.0);
    let at = move |u: f64, y: f64| {
        let p = wall.at(from + (to - from) * u);
        [p[0] + 0.14, y, p[2]]
    };
    metres(Box::new(move |u, v| mix(at(u, GROUND + 0.35), at(u, GROUND), v)))
}
pub fn ledge() -> Over {
    metres(ruled(smooth(&ledge_in()), smooth(&ledge_out())))
}
pub fn ledge_back() -> Over {
    metres(ruled(round_back(ledge_in()[5]), round_back(LIP[6])))
}
/// The two barred panes in the keel's flank, one behind the other: their corners, as cast on it from both stills.
pub const PANES: [&[V3]; 2] = [
    &[[0.25, -1.64, 3.42], [0.62, -1.2, 3.08], [0.80, -1.18, 1.5], [0.78, -1.42, 0.45], [0.30, -1.89, 1.15]],
    &[[0.34, -1.93, 0.88], [0.76, -1.5, 0.33], [0.86, -1.75, -2.3], [0.36, -2.28, -1.8]],
];
