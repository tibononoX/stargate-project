//! What the Tel'tak is underneath, its port half: a flat-bottomed pan under its cockpit, its belly flat and low under its rooms, a keel hanging along its middle, two
//! barred panes a side; the hull going up from there to the walls its landing skids slide along: down along its foot once its wings are in, drawn up into the hull as it
//! flies (the owner, 2026-12-27). Measured in the two stills over the ice, their cameras worked out from the hull's own places; but fuller than there under its rooms, as
//! the picture from in front has it, for their floor to lie low and to be one with its hatch's (docs/TELTAK_PLAN.md, "Measured").
use super::laps;
use super::line::{Along, Line, Over, mix, ruled, smooth, straight};
use super::shape::{CUT, GROUND, LIP, WHOLE, metres, round_back, tipped, tips, told};
use base::sums::sin;
use std::f64::consts::PI;

use crate::jumper::V3;
use crate::jumper::mesh::add;

/// How low its belly is under its rooms.
const LOW: f64 = -1.88;
/// The pan under its cockpit: where it comes out of the nose, inside that; its lower edge, down to the belly under the pod room and on along that.
const ROOT: [V3; 5] = tips([[0.42, -0.90, 6.45], [0.95, -0.95, 5.95], [1.22, -0.98, 5.45], [1.40, -1.02, 4.4], [1.64, -1.05, 3.3]], WHOLE);
const PAN: [V3; 8] = tips(
    [[0.30, -0.95, 6.45], [0.74, -1.25, 5.97], [0.98, -1.465, 5.52], [1.12, -1.48, 4.4], [1.32, -1.47, 3.3], [1.50, -1.70, 2.72], [1.60, LOW + 0.005, 2.52], [1.62, LOW, FROM]],
    (2, [2.72, FROM]),
);
/// Where the pan ends aft and the belly begins that goes on to the back.
const FROM: f64 = 1.6;
/// The keel's lowest line, aft along it; the line its flank comes down from.
const KEEL: [V3; 5] = [[0.10, LOW - 0.02, 1.85], [0.15, -2.044, 0.813], [0.15, -2.272, -0.901], [0.15, -2.462, -2.406], [0.15, KEEL_LOW, -4.4]];
const EDGE: [V3; 5] = [[0.55, LOW, 1.85], [0.865, LOW, 0.793], [1.102, LOW, -0.892], [1.197, LOW - 0.01, -2.405], [1.5, -1.9, -4.9]];
/// How low its keel hangs as it flies.
const KEEL_LOW: f64 = -2.7;
/// The line its keel draws up to, along the ship: how high at the middle, how much higher each step fore; how much is left of it.
pub const DRAWN: [f64; 3] = [-1.90, 0.0, 0.03];
/// The top of the slope its keel ends in, on its middle.
const END: V3 = [0.0, -1.9, -5.2];
/// Where the side before the wing ends aft, by its socket.
const SIDE_END: V3 = [3.660, -1.905, 1.42];
/// Where that side ends all along, a hair under it: its thickness is not seen from under.
fn side_foot() -> [V3; 6] {
    let side = laps::side();
    std::array::from_fn(|k| add(told(side(k as f64 / 5.0, 1.0)), [-0.004, -0.003, 0.0]))
}
/// The wall its skids slide along: its line from fore to aft, how high its top is; the ledge outside it, that it goes down to.
const WALL: [V3; 6] = [[3.45, -1.75, 1.3], [3.589, -1.603, -0.602], [3.773, -1.515, -2.296], [4.077, -1.406, -4.104], [4.362, -1.297, -5.798], [4.42, -1.3, -7.5]];
const LEDGE: f64 = -1.7;
/// What the ledge goes out to: the side's end, under the little wing, then the lip.
const LEDGE_FORE: [V3; 2] = [SIDE_END, [3.98, -1.76, -0.6]];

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
/// The line the flat of its belly ends at, in the plane its hull is cut in: outboard of it the belly goes up to the wall.
fn flat_out() -> Along {
    let (edge, wall) = (EDGE[4], Line::through(&WALL).at(BY_KEEL));
    let last = mix(edge, wall, (CUT - edge[0]) / (wall[0] - edge[0]));
    smooth(&[[CUT, LOW, FROM], [CUT, LOW, 0.2], [CUT, LOW, -1.5], [CUT, LOW, -3.0], [CUT, LOW, -4.4], last])
}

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
/// From that guide out over the belly's edge: nothing is seen through between them while the keel is drawn up.
pub fn keel_lip() -> Over {
    metres(ruled(smooth(&EDGE.map(|p| add(p, [0.06, 0.02, 0.0]))), smooth(&EDGE.map(|p| add(p, [-0.02, 0.0, 0.0])))))
}
/// The strip its two flanks meet at.
pub fn keel_foot() -> Over {
    metres(ruled(smooth(&KEEL), smooth(&KEEL.map(|p| [0.0, p[1], p[2]]))))
}
pub fn keel_end() -> Over {
    metres(ruled(straight(KEEL[4], EDGE[4]), straight(end_out(), EDGE[4])))
}
/// The strip its foot ends in, up that slope.
pub fn keel_tail() -> Over {
    let middle = |p: V3| [0.0, p[1], p[2]];
    metres(ruled(straight(middle(KEEL[4]), KEEL[4]), straight(END, end_out())))
}
/// Where the slope's top is, as far out as the foot's strip.
fn end_out() -> V3 {
    mix(END, EDGE[4], KEEL[4][0] / EDGE[4][0])
}
/// The pan's side, from the nose down; then what is flat of it, from the ship's middle out, and its slope down to the belly.
pub fn pan_side() -> Over {
    let line = Line::through(&PAN);
    let to = reached(&line, PAN[4][2]);
    // (Along the pan's own line, a hair within: nothing is open between the two, whatever their nets.)
    metres(ruled(smooth(&ROOT), Box::new(move |u| add(line.at(to * u), [-0.008, 0.002, 0.0]))))
}
pub fn pan() -> Over {
    let line = Line::through(&PAN);
    metres(Box::new(move |u, v| {
        let p = line.at(u);
        mix([0.0, p[1] - 0.015, p[2]], p, v)
    }))
}
/// On fore from it within the nose: or its rooms would be seen between the two.
pub fn pan_fore() -> Over {
    let [a, b] = [tipped([0.30, -0.93, 6.85]), PAN[0]];
    let mid = |p: V3| [0.0, p[1] - 0.015, p[2]];
    metres(ruled(straight(mid(a), mid(b)), straight(a, b)))
}
/// The belly under its rooms: from the keel's edge out to the plane its hull is cut in.
pub fn flat() -> Over {
    let edge = Line::through(&EDGE);
    let from = reached(&edge, FROM);
    let over = ruled(Box::new(move |u| edge.at(from + (1.0 - from) * u)), flat_out());
    // (From a little fore of it: under where the one before ends.)
    metres(Box::new(move |u, v| add(over(u, v), [0.0, 0.0, 0.06 * (1.0 - 20.0 * u).max(0.0)])))
}
/// Before the wing, from the pan out to the side's foot; the step from there in to the wall; along the wall; then aft to the back.
pub fn fore() -> Over {
    let line = Line::through(&PAN);
    let from = reached(&line, PAN[4][2]);
    // (From a little within the pan: no gap between the two, whatever their nets.)
    let over = ruled(Box::new(move |u| add(line.at(from + (1.0 - from) * u), [-0.04, 0.005, 0.0])), smooth(&side_foot()));
    // (A little fuller where its two lines part: its foot goes up aft evenly, as the bay's does in the show.)
    metres(Box::new(move |u, v| add(over(u, v), [0.0, -FULLER * sin(PI * u.powf(2.5)) * 4.0 * v * (1.0 - v), 0.0])))
}
const FULLER: f64 = 0.02;
/// How far fore, up and in from there it goes on, into the nose: no gap under its round side.
fn chin_told() -> Over {
    let up = |p: V3| [p[0] * 0.78, p[1] + 0.1, p[2] + 0.95];
    let side = side_foot()[0];
    // (From within the pan's side.)
    let over = ruled(straight(add(PAN[4], [-0.04, 0.005, 0.0]), side), straight(tipped([1.44, -1.0, 4.3]), up(side)));
    // (Sooner up by its outer side, or it would hang out under the nose's rim.)
    Box::new(move |u, v| add(over(u, v), [0.0, 0.045 * u * sin(PI * v), 0.0]))
}
pub fn chin() -> Over {
    metres(chin_told())
}
/// What closes its outer side, up into the nose's.
pub fn cheek() -> Over {
    let ([a, b], chin) = (tips([[2.12, -0.76, 2.85], [2.14, -1.0, 3.50]], WHOLE), chin_told());
    let [c, d, e, f] = [0.03, 0.3, 0.65, 1.0].map(|v| chin(1.0, v));
    let foot = [a, b, c, d, e, f];
    // (Lower where the nose is: over that is the cockpit's floor.)
    let up = [0.35, 0.35, 0.30, 0.25, 0.12, 0.12];
    let head: [V3; 6] = std::array::from_fn(|k| add(foot[k], [if k == 2 { -0.3 } else { -0.2 }, up[k], 0.0]));
    metres(ruled(smooth(&foot), smooth(&head)))
}
pub fn step() -> Over {
    let from = [CUT, LOW, FROM];
    metres(ruled(straight(from, SIDE_END), straight(from, WALL[0])))
}
pub fn along() -> Over {
    let wall = Line::through(&WALL);
    metres(ruled(flat_out(), Box::new(move |u| wall.at(BY_KEEL * u))))
}
/// The last of it, up to the back: behind the keel, then out from there. Two, for the line between them to start at the very corner of its edge, whatever their nets.
pub fn aft() -> [Over; 2] {
    let at = Line::through(&WALL).at(BY_KEEL);
    let back = |from: f64, to: f64| -> Along {
        let line = round_back(ledge_in()[5]);
        Box::new(move |u| line(from + (to - from) * u))
    };
    [metres(ruled(straight(END, EDGE[4]), back(0.0, BENT))), metres(ruled(straight(EDGE[4], at), back(BENT, 1.0)))]
}
/// How far round the back the line from the keel's own edge comes to it.
const BENT: f64 = 0.35;
pub fn wall() -> Over {
    metres(ruled(smooth(&WALL), smooth(&ledge_in())))
}
/// The skid, down: from over the ledge to the ground, from the panel's end to the back corner, upright, a hand out from the wall.
pub fn skid() -> Over {
    let wall = Line::through(&WALL);
    let (from, to) = (reached(&wall, -2.5), 1.0);
    let at = move |u: f64, y: f64| {
        let p = wall.at(from + (to - from) * u);
        [p[0] + 0.14, y, p[2]]
    };
    metres(Box::new(move |u, v| mix(at(u, GROUND + 0.32), at(u, GROUND), v)))
}
pub fn ledge() -> Over {
    metres(ruled(smooth(&ledge_in()), smooth(&ledge_out())))
}
pub fn ledge_back() -> Over {
    metres(ruled(round_back(ledge_in()[5]), round_back(LIP[6])))
}
/// The two barred panes, one behind the other: in the pan's side, in the keel's flank; their corners.
pub const PANES: [&[V3]; 2] =
    [&[[1.23, -1.18, 4.95], [1.47, -1.28, 3.80], [1.32, -1.42, 3.62], [1.15, -1.42, 4.70]], &[[0.80, -1.88, 0.15], [0.97, -1.96, -2.2], [0.36, -2.31, -1.85], [0.32, -2.01, 0.35]]];
