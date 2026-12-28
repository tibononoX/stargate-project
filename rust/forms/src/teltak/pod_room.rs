//! The Tel'tak's pod room: against the wall before the hold five bays alike between four arches, a pod in each but the middle one, which is the door's (the owner, 2026-12-28); two leaning beams,
//! a coffered ceiling with small lamps, low over the pods. Measured on S03E07, 5:17 and S03E12, 6:53 (docs/TELTAK_PLAN.md).
use super::bulkhead::{AT, HALF};
use super::fit::{Fit, on};
use super::paint;
use super::pod::pod;
use super::room::{CEILING, DECK, FLOOR, LEDGE, LOW, SOFFIT, ledge, middle, wall};
use super::shape::SCALE;
use crate::jumper::mesh::{add, mat, mul};
use crate::jumper::{P2, V3};

/// From one arch's middle to the next one's, m, the door's bay as wide as a pod's (the owner: "the width of between each arches is the same"); how wide an arch is; how far fore of the wall it
/// stands, and where it reaches the low ceiling, leaning from the ledge's height.
pub const BAY: f64 = 1.10;
pub const ARCH: f64 = 0.17;
const STANDS: f64 = 0.25;
const LEANS: f64 = 0.87;
/// The middle of the bay between the last arch and the side wall.
const LAST: f64 = 2.217;

pub fn pod_room(f: &Fit) {
    let from = AT + HALF;
    for side in [1.0, -1.0] {
        for x in [BAY, LAST] {
            pod(f, add(on(0.0, [0.0, FLOOR, from]), [side * x, 0.0, 0.0]));
        }
        for x in [0.5 * BAY, 1.5 * BAY] {
            arch(f, side * x);
        }
        // (The hatch's doorway parts it, to starboard.)
        let along: &[P2] = if side > 0.0 { &[[from, DECK - 0.01]] } else { &[[from, 0.31], [1.85, DECK - 0.01]] };
        for w in along {
            ledge(f, side, *w);
        }
        // From the floor, where the cockpit's walls begin, leaning aft up to the ceiling.
        let at = on(side, [1.43, FLOOR, 2.44]);
        f.block((at, [0.19, 0.27]), (add(at, [0.0, 0.17, 0.0]), [0.17, 0.25]), (paint::GILT, mat::GILT));
        f.beam([on(side, [1.43, FLOOR + 0.045, 2.44]), on(side, [1.02, 0.59, 1.42])], [0.30, 0.34], false);
        low(f, side);
        ceiling(f, side);
    }
    by_the_hatch(f);
}
/// How high the ceiling is there, fore of where it is low, in the unit.
fn over(x: f64) -> f64 {
    CEILING[0] - CEILING[1] * x
}
/// An arch, so far from the ship's middle, m: up from the floor, from the ledge's height leaning out over the pods, level along the low ceiling, then up again with it (the owner's lines on the
/// show's still, 2026-12-28): gold plates on its front, its sides dark, back to the wall.
fn arch(f: &Fit, x: f64) {
    let wall = AT + HALF;
    let out = |y: f64, m: f64| add(on(0.0, [0.0, y, wall]), [x, 0.0, m]);
    let line = [out(FLOOR, STANDS), out(LEDGE, STANDS), out(SOFFIT, LEANS), out(SOFFIT, (LOW[0] - wall) * SCALE), out(over(x.abs() / SCALE), (LOW[1] - wall) * SCALE)];
    for s in [1.0, -1.0] {
        let aside = |p: V3| add(p, [s * ARCH * 0.46, 0.0, 0.0]);
        let seen = add(line[1], [s * 9.0, 0.0, 0.0]);
        for c in [[out(FLOOR, 0.0), line[0], line[1], out(LEDGE, 0.0)], [out(LEDGE, 0.0), line[1], line[2], out(SOFFIT, 0.0)]] {
            f.piece(&c.map(aside), seen, (paint::SMOKE, mat::ROOM));
        }
    }
    for w in line.windows(2) {
        // (Out of it: fore, as it goes up; down, as it goes along.)
        let way = [w[1][1] - w[0][1], w[1][2] - w[0][2]];
        f.plated([w[0], w[1]], [ARCH, 0.09], [0.0, -way[1], way[0]]);
    }
}
/// The low ceiling over the pods and the door, and where it goes up again: a dark panel in each bay with a small lamp, signs on the slope, a rib from wall to wall along each of its two edges.
fn low(f: &Fit, side: f64) {
    let (down, wall_at) = ([0.0, -1.0, 0.0], wall(LOW[0], SOFFIT));
    f.plated([on(side, [0.0, SOFFIT, LOW[0]]), on(side, [wall_at, SOFFIT, LOW[0]])], [0.17, 0.115], [0.0, -1.0, 0.45]);
    f.plated([on(side, [0.0, over(0.0), LOW[1]]), on(side, [1.18, over(1.18), LOW[1]])], [0.16, 0.09], down);
    if f.level > 1 {
        return;
    }
    let half = 0.5 * (BAY - ARCH) / SCALE - 0.03;
    // (The door's bay in two halves.)
    let last = (LAST - 1.5 * BAY - 0.5 * ARCH) / SCALE - 0.03;
    for (mid, [a, b]) in [(0.0, [0.0, half]), (BAY / SCALE, [half, half]), (LAST / SCALE, [last, wall_at - 0.03 - LAST / SCALE])] {
        let [l, r] = [mid - a, mid + b];
        let seen = middle(0.0);
        let level = |x: f64, z: f64| on(side, [x, SOFFIT - 0.009, z]);
        let [near, far] = [AT + HALF + (LEANS + 0.05) / SCALE, LOW[0] - 0.09];
        f.piece(&[level(l, near), level(r, near), level(r, far), level(l, far)], seen, (mul(paint::ROOM, 0.7), mat::ROOM));
        let lamp = [[0.0, 0.45], [0.06, 0.45], [0.06, 0.62], [0.0, 0.62]]
            .map(|[x, t]| on(side, [mid + if mid > 0.0 { x - 0.03 } else { 0.5 * x }, SOFFIT - 0.014, near + (far - near) * t]));
        f.board(&lamp, seen, (paint::LIT, mat::LIT));
        // (To starboard, where what the hatch slides back into comes in, no wider than that leaves it.)
        let slope = |x: f64, t: f64| {
            let y = SOFFIT + (over(x) - SOFFIT) * t;
            on(side, [x.min(wall(LOW[0] + (LOW[1] - LOW[0]) * t, y) - 0.03), y - 0.007, LOW[0] + (LOW[1] - LOW[0]) * t + 0.007])
        };
        f.upright([slope(l, 0.12), slope(r, 0.12), slope(r, 0.92), slope(l, 0.92)], seen, (paint::GILT, mat::SCRIPT));
    }
}
/// Coffers of dark plates between gold ribs, a small lamp in some: where it is high.
fn ceiling(f: &Fit, side: f64) {
    let from = LOW[1];
    let at = |t: f64, z: f64, down: f64| {
        // (To where what the hatch slides back into comes up to it, on either side.)
        let x = 1.18 * t;
        on(side, [x, over(x) - down, z])
    };
    let down = [0.0, -1.0, 0.0];
    for t in [0.04, 0.96] {
        f.plated([at(t, from, 0.0), at(t, DECK, 0.0)], [0.16, 0.09], down);
    }
    let many = 2;
    let z = |k: f64| from + (DECK - from) * k / f64::from(many);
    for k in 1..many {
        f.plated([at(0.08, z(f64::from(k)), 0.0), at(0.92, z(f64::from(k)), 0.0)], [0.16, 0.09], down);
    }
    if f.level > 1 {
        return;
    }
    for k in 0..many {
        let (k, seen) = (f64::from(k), middle(z(f64::from(k))));
        for [a, b] in [[0.12, 0.48], [0.52, 0.88]] {
            let c = [[a, 0.12], [b, 0.12], [b, 0.88], [a, 0.88]].map(|[t, s]| at(t, z(k + s), 0.026));
            f.piece(&c, seen, (mul(paint::ROOM, 0.7), mat::ROOM));
        }
        let lamp = [[0.46, 0.44], [0.54, 0.44], [0.54, 0.56], [0.46, 0.56]].map(|[t, s]| at(t, z(k + s), 0.037));
        f.board(&lamp, seen, (paint::LIT, mat::LIT));
    }
}
/// On the wall aft of the hatch: what opens it.
fn by_the_hatch(f: &Fit) {
    let wall = on(-1.0, [wall(0.14, -1.10), -1.10, 0.14]);
    let at = |x: f64, y: f64, z: f64| add(wall, [x, y, z]);
    f.piece(&[at(0.03, -0.2, -0.12), at(0.03, -0.2, 0.12), at(0.03, 0.14, 0.12), at(0.03, 0.14, -0.12)], middle(1.0), (paint::GILT, mat::GILT));
    for k in 0..6 {
        let (y, z) = (-0.13 + 0.09 * f64::from(k / 2), -0.045 + 0.09 * f64::from(k % 2));
        let c = [[-0.028, -0.026], [0.028, -0.026], [0.028, 0.026], [-0.028, 0.026]].map(|[a, b]| at(0.036, y + b, z + a));
        f.board(&c, middle(1.0), if k == 5 { (paint::RED, mat::LIT) } else { (paint::ROOM, mat::ROOM) });
    }
}
