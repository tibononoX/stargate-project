//! The Tel'tak's inside (docs/TELTAK_PLAN.md, T4): its cockpit, up a step from its pod room, where the hatch is; a wall with a door in it; its hold. Gold walls in two
//! tiers of signs, a ledge between them, a dark coffered ceiling, a dark polished floor. In the pictures' unit as the hull is, but for what is told in m.
use super::cockpit::cockpit;
use super::cut::holed;
use super::fit::{Fit, on};
use super::hatch;
use super::hold::hold;
use super::marks::REVEAL;
use super::pod_room::pod_room;
use super::shape::{placed, shield_in, told};
use super::{bulkhead, paint};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::{P2, V3};

/// Its floor, the cockpit's, where the step between them is, where the hold ends aft, in the unit.
pub const FLOOR: f64 = -1.02;
pub const UP: f64 = -0.86;
pub const STEP: f64 = 2.9;
pub const AFT: f64 = -5.2;
/// Its section at a few places along it: how far along, its floor's edge (across, up), where its wall begins to lean, where it meets the ceiling, the ceiling's
/// middle. Each a hand's breadth or more within the hull.
const SECTIONS: [(f64, [P2; 4]); 8] = [
    (AFT, HOLD),
    (bulkhead::AT - bulkhead::HALF, HOLD),
    (bulkhead::AT + bulkhead::HALF, [[2.0, FLOOR], [2.0, 0.1], [1.1, 1.65], [0.0, 1.75]]),
    (1.4, [[2.0, FLOOR], [2.0, 0.05], [1.0, 1.55], [0.0, 1.7]]),
    (STEP, [[1.9, FLOOR], [1.55, 0.1], [0.78, 1.15], [0.0, 1.45]]),
    (4.4, [[1.45, FLOOR], [1.12, -0.05], [0.66, 0.84], [0.0, 1.1]]),
    (5.15, [[1.25, FLOOR], [0.88, -0.08], [0.6, 0.66], [0.0, 0.92]]),
    (9.0, [[1.25, FLOOR], [0.88, -0.08], [0.6, 0.66], [0.0, 0.92]]),
];
const HOLD: [P2; 4] = [[2.0, FLOOR], [2.0, 0.3], [1.2, 1.7], [0.0, 1.95]];
/// How many of them the room goes through; the first of the cockpit's; the wall's own thickness, not a room.
const THROUGH: usize = 7;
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
/// The front of it, behind the windshield: the ceiling's end, the windshield's lower corner and its foot's middle, the floor's corner.
const FRONT_TOP: V3 = [0.0, 0.75, 6.02];
const FRONT_LOW: V3 = [0.45, -0.06, 6.68];
const FRONT_MID: V3 = [0.0, 0.2, 6.6];
const FRONT_FLOOR: V3 = [0.9, FLOOR, 6.2];

/// The middle of it, for what faces in.
pub fn middle(z: f64) -> V3 {
    placed([0.0, 0.1, z])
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
/// Its walls, its ceilings and its floor, the hatch's doorway and the hole over its steps cut in them.
fn walls(level: Level) -> Vec<f32> {
    let [sides, floors] = [Mesh::new(level), Mesh::new(level)];
    let (dark, script) = ((paint::ROOM, mat::ROOM), (paint::GILT, mat::SCRIPT));
    for side in [1.0, -1.0] {
        for (k, w) in SECTIONS[..THROUGH].windows(2).enumerate().filter(|(k, _)| *k != WALL) {
            let ((za, a), (zb, b)) = (w[0], w[1]);
            let within = middle((za + zb) / 2.0);
            let at = |s: &[P2; 4], i: usize, z: f64| on(side, [s[i][0], s[i][1], z]);
            let f = Fit { to: &sides, level };
            let (low, high) = if k >= COCKPIT { (dark, dark) } else { (script, if k == 0 { (paint::BLOCK, mat::ROOM) } else { script }) };
            for (i, paint) in [(0, low), (1, high), (2, dark)] {
                // (Not flat where its sections differ: as two pieces.)
                let c = [at(&a, i, za), at(&b, i, zb), at(&b, i + 1, zb), at(&a, i + 1, za)];
                f.piece(&[c[0], c[1], c[2]], within, paint);
                f.piece(&[c[0], c[2], c[3]], within, paint);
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
    all.extend(holed(&floors.data(), &hatch::well(), |p| [flat(p)[0], flat(p)[2]]));
    all
}
/// The front of it, the cockpit's floor and its step; its aft wall.
fn front(f: &Fit) {
    let (dark, floor) = ((paint::ROOM, mat::ROOM), (paint::DECK, mat::DECKED));
    for side in [1.0, -1.0] {
        let edge = [on(side, [1.84, UP, STEP]), on(side, [1.4, UP, 4.4]), on(side, [1.2, UP, 5.15]), on(side, [0.88, UP, 6.2])];
        f.piece(&[on(0.0, [0.0, UP, STEP]), edge[0], edge[1], edge[2], edge[3], on(0.0, [0.0, UP, 6.2])], middle(4.5), floor);
        let last = section(5.15);
        let of = |k: usize| on(side, [last[k][0], last[k][1], 5.15]);
        let [top, low, mid, foot] = [FRONT_TOP, FRONT_LOW, FRONT_MID, FRONT_FLOOR].map(|p| on(side, p));
        for c in [&[of(2), of(3), top][..], &[of(1), of(2), low], &[of(0), of(1), low, foot]] {
            f.piece(c, middle(5.4), dark);
        }
        // (And from there to the frame's own edges.)
        let [high, out, down] = shield_in(REVEAL).map(|p| on(side, p));
        for c in [[of(2), top, high], [of(2), high, out], [of(2), out, down], [of(2), down, low]] {
            f.piece(&c, middle(5.4), dark);
        }
        f.piece(&[foot, low, mid, on(0.0, [0.0, FLOOR, 6.2])], middle(5.0), dark);
        let riser = |x: f64, y: f64| on(side, [x, y, STEP]);
        f.piece(&[riser(0.0, FLOOR), riser(1.88, FLOOR), riser(1.82, UP), riser(0.0, UP)], middle(0.0), dark);
        // (Plated along its edge, as the drawing has it.)
        f.plated([riser(0.02, FLOOR + 0.08), riser(1.82, FLOOR + 0.08)], [0.145, 0.05], [0.0, 0.0, -1.0]);
        // Its aft wall: signs under the ledge, blocks over it.
        let end = |x: f64, y: f64| on(side, [x, y, AFT]);
        let [foot, knee, top, mid] = HOLD;
        f.piece(&[end(0.0, FLOOR), end(foot[0], FLOOR), end(knee[0], knee[1]), end(0.0, knee[1])], middle(0.0), (paint::GILT, mat::SCRIPT));
        f.piece(&[end(0.0, knee[1]), end(knee[0], knee[1]), end(top[0], top[1]), end(0.0, mid[1])], middle(0.0), (paint::BLOCK, mat::ROOM));
    }
}
/// The ledge between a wall's two tiers, from one place along the ship to another: a border of leaves over a rounded rail.
pub fn ledge(f: &Fit, side: f64, [a, b]: P2) {
    let at = |z: f64, out: f64, up: f64| {
        let [x, y] = section(z)[1];
        on(side, [x - out, y + up, z])
    };
    let seen = middle((a + b) / 2.0);
    f.piece(&[at(a, 0.02, 0.03), at(b, 0.02, 0.03), at(b, 0.1, 0.0), at(a, 0.1, 0.0)], [seen[0], seen[1] + 9.0, seen[2]], (paint::GILT, mat::GILT));
    f.piece(&[at(a, 0.02, -0.17), at(b, 0.02, -0.17), at(b, 0.1, -0.14), at(a, 0.1, -0.14)], [seen[0], seen[1] - 9.0, seen[2]], (mul(paint::GILT, 0.5), mat::GILT));
    let up = [0.0, 0.14 * super::shape::SCALE, 0.0];
    f.leafed([at(a, 0.1, -0.14), at(b, 0.1, -0.14)], up, seen);
}
