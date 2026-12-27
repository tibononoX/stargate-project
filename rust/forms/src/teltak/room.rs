//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): its cockpit, up two steps from its pod room, where the hatch is; a wall with a door in it; its hold. Gold walls in two
//! tiers of signs, a ledge between them, a dark coffered ceiling, a dark polished floor. In the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::cut::holed;
use super::fit::{Fit, on};
use super::hatch;
use super::hold::hold;
use super::pod_room::pod_room;
use super::shape::{pane_in, placed, told};
use super::{bulkhead, paint};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::{P2, V3};

/// Its floor, one from its hatch's sill to the hold's end; the cockpit's, over it as the nose is over the belly; where that begins, and the stair of two steps up to it;
/// where the hold ends aft; in the unit.
pub const FLOOR: f64 = -1.74;
pub const UP: f64 = -1.40;
pub const STEP: f64 = 2.6;
pub const STAIR: f64 = 2.34;
pub const AFT: f64 = -4.09;
/// How high the pod room's ledge is, where its walls begin to lean: the hatch's shoulders are at that height.
pub const LEDGE: f64 = -0.65;
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. Each a hand's breadth or more within the hull, as big as the show's sets are by the people in them.
const SECTIONS: [(f64, [P2; 4]); 9] = [
    (AFT, HOLD),
    (bulkhead::AT - bulkhead::HALF, HOLD),
    (bulkhead::AT + bulkhead::HALF, [[SIDE, FLOOR], [SIDE, LEDGE], [0.82, 0.40], [0.0, 0.49]]),
    (1.9, [[SIDE, FLOOR], [SIDE, LEDGE], [0.76, 0.38], [0.0, 0.50]]),
    (STEP, [[1.44, FLOOR], [1.38, LEDGE], [0.72, 0.38], [0.0, 0.54]]),
    (STEP + 0.001, [[1.44, UNDER], [1.38, LEDGE], [0.72, 0.38], [0.0, 0.54]]),
    (4.4, [[1.10, UNDER], [1.12, -0.56], [0.66, 0.50], [0.0, 0.78]]),
    (5.15, [[0.96, UNDER], [0.92, -0.44], [0.6, 0.54], [0.0, 0.82]]),
    (9.0, [[0.96, UNDER], [0.92, -0.44], [0.6, 0.54], [0.0, 0.82]]),
];
/// Where the cockpit's walls end, a hair under its floor.
const UNDER: f64 = UP - 0.02;
/// How high the hold's ledge is, where its walls begin to lean.
pub const HOLD_LEDGE: f64 = -0.66;
const HOLD: [P2; 4] = [[1.5, FLOOR], [1.5, HOLD_LEDGE], [0.90, 0.46], [0.0, 0.68]];
/// How far from the ship's middle the pod room's walls are, under its ledge.
const SIDE: f64 = 1.48;
/// How many of them the room goes through; the first of the cockpit's; the wall's own thickness, not a room.
const THROUGH: usize = 8;
const COCKPIT: usize = 4;
const WALL: usize = 1;
/// Its section anywhere along it.
pub fn section(z: f64) -> [P2; 4] {
    let k = SECTIONS.windows(2).position(|w| z <= w[1].0).unwrap_or(SECTIONS.len() - 2);
    let ((from, a), (to, b)) = (SECTIONS[k], SECTIONS[k + 1]);
    let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| [0, 1].map(|n| a[i][n] + (b[i][n] - a[i][n]) * t))
}
/// How far from the ship's middle its wall is, so far along it and up.
pub fn wall(z: f64, y: f64) -> f64 {
    let s = section(z);
    let k = if y < s[1][1] { 0 } else { 1 };
    let [a, b] = [s[k], s[k + 1]];
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
}
/// Where the front of it is, behind the windshield: how far behind that; where its floor ends and what goes up from there under the panel, as the nose does, the corner that
/// ends at.
pub const BEHIND: f64 = 0.04;
const TOE: V3 = [0.93, UP, 5.35];
const FRONT_FLOOR: V3 = [0.45, -0.97, 6.2];

/// The middle of it, for what faces in.
pub fn middle(z: f64) -> V3 {
    placed([0.0, -0.6, z])
}

/// All of it, both sides.
pub fn room(to: &Mesh, level: Level) -> Vec<f32> {
    let f = Fit { to, level };
    front(&f);
    bulkhead::bulkhead(&f);
    hatch::passage(&f);
    if level < 3 {
        pod_room(&f);
        hold(&f);
        cockpit(&f);
    }
    walls(level)
}
/// Its walls, its ceilings and its floor, the hatch's doorway cut in them.
fn walls(level: Level) -> Vec<f32> {
    let [sides, floors] = [Mesh::new(level), Mesh::new(level)];
    let (dark, script, panes) = ((paint::ROOM, mat::ROOM), (paint::GILT, mat::SCRIPT), (paint::SMOKED, mat::ROOM));
    for side in [1.0, -1.0] {
        for (k, w) in SECTIONS[..THROUGH].windows(2).enumerate().filter(|(k, _)| *k != WALL) {
            let ((za, a), (zb, b)) = (w[0], w[1]);
            let within = middle((za + zb) / 2.0);
            let at = |s: &[P2; 4], i: usize, z: f64| on(side, [s[i][0], s[i][1], z]);
            let f = Fit { to: &sides, level };
            let (low, high) = if k >= COCKPIT { (panes, panes) } else { (script, if k == 0 { (paint::SMOKE, mat::ROOM) } else { script }) };
            for (i, paint) in [(0, low), (1, high), (2, if k >= COCKPIT { panes } else { dark })] {
                f.bent([at(&a, i, za), at(&b, i, zb), at(&b, i + 1, zb), at(&a, i + 1, za)], within, paint);
            }
            if k < COCKPIT {
                let f = Fit { to: &floors, level };
                f.piece(&[on(0.0, [0.0, FLOOR, za]), on(0.0, [0.0, FLOOR, zb]), at(&b, 0, zb), at(&a, 0, za)], within, (paint::DECK, mat::DECKED));
            }
        }
    }
    // (To starboard alone.)
    let far = |x: f64| if x > 0.0 { 1e3 } else { 0.0 };
    let flat = |p: V3| told([p[0], p[1], p[2]]);
    let mut all = holed(&sides.data(), &hatch::doorway(), |p| [flat(p)[2] + far(p[0]), flat(p)[1]]);
    all.extend(floors.data());
    all
}
/// The front of it, the cockpit's floor and the stair to it; its aft wall.
fn front(f: &Fit) {
    let (dark, floor) = ((paint::SMOKED, mat::ROOM), (paint::DECK, mat::DECKED));
    for side in [1.0, -1.0] {
        let edge = [[1.44, UP, STEP], [1.10, UP, 4.4], [0.96, UP, 5.15], TOE].map(|p| on(side, p));
        let [toe, end] = [TOE, FRONT_FLOOR].map(|p| on(0.0, [0.0, p[1], p[2]]));
        f.piece(&[on(0.0, [0.0, UP, STEP]), edge[0], edge[1], edge[2], edge[3], toe], middle(4.5), floor);
        f.piece(&[toe, edge[3], on(side, FRONT_FLOOR), end], middle(4.5), floor);
        let last = section(5.15);
        let of = |k: usize| on(side, [last[k][0], last[k][1], 5.15]);
        let [head, sill, low, out] = pane_in(BEHIND).map(|p| on(side, p));
        let [over, under] = [head, sill].map(|p| [0.0, p[1], p[2]]);
        let foot = on(side, FRONT_FLOOR);
        for c in [
            [of(3), of(2), out],
            [of(3), out, head],
            [of(3), head, over],
            [of(2), of(1), low],
            [of(2), low, out],
            [of(1), low, foot],
            [of(0), of(1), foot],
            [of(0), edge[3], foot],
            [foot, low, end],
            [low, under, end],
            [low, sill, under],
        ] {
            f.piece(&c, middle(5.4), dark);
        }
        // (The post between its two panes.)
        f.piece(&[over, head, sill, under], middle(5.4), (mul(paint::GILT, 0.45), mat::GILT));
        stair(f, side);
        // Its aft wall: signs under the ledge, dark over it.
        let end = |x: f64, y: f64| on(side, [x, y, AFT]);
        let [foot, knee, top, mid] = HOLD;
        f.piece(&[end(0.0, FLOOR), end(foot[0], FLOOR), end(knee[0], knee[1]), end(0.0, knee[1])], middle(0.0), (paint::GILT, mat::SCRIPT));
        f.piece(&[end(0.0, knee[1]), end(knee[0], knee[1]), end(top[0], top[1]), end(0.0, mid[1])], middle(0.0), (paint::SMOKE, mat::ROOM));
    }
}
/// The stair to the cockpit, two steps as high as each other: of plain stone, their edges cut off.
fn stair(f: &Fit, side: f64) {
    let (stone, bright) = ((paint::KERB, mat::ROOM), (mul(paint::KERB, 1.2), mat::ROOM));
    let (cut, sky) = (0.026, on(0.0, [0.0, 9.0, STEP]));
    for (z, foot, top, to) in [(STAIR, FLOOR, (FLOOR + UP) / 2.0, STEP), (STEP, (FLOOR + UP) / 2.0, UP, STEP + 0.02)] {
        let across = |y: f64, z: f64| [0.0, wall(STEP, FLOOR)].map(|x| on(side, [x, y, z]));
        let ([a, b], [c, d]) = (across(foot, z - cut), across(top - cut, z - cut));
        f.piece(&[a, b, d, c], middle(0.0), stone);
        let [e, g] = across(top + 0.002, z);
        f.piece(&[c, d, g, e], sky, bright);
        let [h, i] = across(top + 0.002, to);
        f.piece(&[e, g, i, h], sky, stone);
    }
}
/// The ledge between a wall's two tiers, from one place along the ship to another: a border of leaves over a rounded rail.
pub fn ledge(f: &Fit, side: f64, [a, b]: P2) {
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = section(z)[1];
        on(side, [x - out, y + up, z])
    };
    let seen = middle((a + b) / 2.0);
    f.piece(&[at(a, 0.015, 0.022), at(b, 0.015, 0.022), at(b, 0.074, 0.0), at(a, 0.074, 0.0)], [seen[0], seen[1] + 9.0, seen[2]], (paint::GILT, mat::GILT));
    f.piece(&[at(a, 0.015, -0.125), at(b, 0.015, -0.125), at(b, 0.074, -0.103), at(a, 0.074, -0.103)], [seen[0], seen[1] - 9.0, seen[2]], (mul(paint::GILT, 0.5), mat::GILT));
    let up = [0.0, 0.103 * super::shape::SCALE, 0.0];
    f.leafed([at(a, 0.074, -0.103), at(b, 0.074, -0.103)], up, seen);
}
