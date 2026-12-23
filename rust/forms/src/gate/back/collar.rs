//! The maze right round the gate's edge, between the rails and the blocks (today's `gateBack.ts` `collar`): its plain end by the chevron, the
//! replica's own plates, then others of the same kinds, turned by eighths, wherever there is room.
use std::collections::HashSet;

use base::stream::Stream;
use base::sums::{cos, sin};

use super::super::build::Build;
use super::super::layout::{COLLAR, DEG, polar};
use super::super::ring::{Relief, raise};
use super::super::signs::{Edge, grown};
use super::super::{V2, V3, mix, part, stone};
use super::carving::COLLAR_PLATES;
use super::{CORE, HALF, SIDES};

/// Plates such as the replica's collar has, the big ones first, and how many tries each kind has to find room; of a unit of `KIND`.
#[rustfmt::skip]
const KINDS: [(u32, &[V2]); 10] = [
    (200, &[[0.0, 0.0], [5.0, 0.0], [6.4, 1.4], [6.4, 4.2], [4.6, 4.2], [4.6, 2.2], [0.0, 2.2]]),
    (200, &[[0.0, 0.0], [6.0, 0.0], [6.0, 3.6], [4.8, 3.6], [4.8, 1.2], [1.2, 1.2], [1.2, 3.6], [0.0, 3.6]]),
    (300, &[[0.0, 0.0], [4.0, 0.0], [4.0, 2.4], [7.0, 2.4], [7.0, 3.6], [2.8, 3.6], [2.8, 1.2], [0.0, 1.2]]),
    (300, &[[0.0, 0.0], [7.0, 0.0], [7.0, 1.2], [1.2, 1.2], [1.2, 5.0], [0.0, 5.0]]),
    (300, &[[0.0, 0.0], [3.4, 0.0], [3.4, 3.0], [2.2, 4.2], [0.0, 4.2]]),
    (500, &[[0.0, 0.0], [6.5, 0.0], [7.7, 1.2], [0.0, 1.2]]),
    (500, &[[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [1.8, 3.0], [1.8, 1.2], [0.0, 1.2]]),
    (600, &[[0.0, 0.0], [2.2, 0.0], [2.2, 2.2], [0.0, 2.2]]),
    (800, &[[0.0, 0.0], [4.0, 0.0], [3.0, 1.0], [0.0, 1.0]]),
    (900, &[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]),
];
const KIND: f64 = 0.0024;
/// A bar on some of the broad ones: on the first kind, on the fifth.
const BAR: [V2; 4] = [[0.7, 0.6], [4.6, 0.6], [4.6, 1.5], [0.7, 1.5]];
const CROOK: [V2; 6] = [[0.7, 0.7], [2.6, 0.7], [2.6, 2.4], [1.7, 2.4], [1.7, 1.6], [0.7, 1.6]];

/// The little squares that tell what is taken; how far along the edge half a ninth goes; how far from the middle of the gate's depth plates go.
const CELL: f64 = 0.0008;
const REACH: f64 = HALF * DEG * COLLAR.floor;
const WIDE: f64 = COLLAR.wide - 0.0006;

/// A place of the collar: so far along the edge from the chevron's middle and towards the gate's front, so high over its floor.
fn on(side: f64, [u, z]: V2, up: f64) -> V3 {
    let [x, y] = polar(COLLAR.floor + up, (side * u) / COLLAR.floor);
    [x, y, z]
}
fn edge(at: &[V2]) -> Edge {
    Edge { hole: false, at: at.to_vec() }
}
/// A plate, on the floor (1) or on another (2).
fn lay(b: &mut Build, side: f64, level: f64, at: &[V2]) {
    let u = at.iter().fold(0.0, |sum, v| sum + v[0] / at.len() as f64);
    let relief = Relief { low: (level - 1.0) * COLLAR.tall, high: level * COLLAR.tall, fine: 0.0005, bevel: 0.0001, edge: 0.0 };
    let [x, y] = polar(1.0, (side * u) / COLLAR.floor);
    raise(b, &[edge(at)], &|q, up| on(side, q, up), &relief, stone::COLLAR_PLATE, [x, y, 0.0], stone::COLLAR_PLATE);
}

/// The little square a place is in.
fn square(x: f64, y: f64) -> i64 {
    ((x / CELL).floor() * 1000.0 + (y / CELL).floor() + 500.0) as i64
}
/// Those a plate takes, with a little room round it.
fn squares(plate: &[V2]) -> Vec<i64> {
    let at = grown(&edge(plate), 0.0006).at;
    let least = |k: usize| at.iter().fold(f64::INFINITY, |m, v| m.min(v[k]));
    let most = |k: usize| at.iter().fold(f64::NEG_INFINITY, |m, v| m.max(v[k]));
    let mut all = Vec::new();
    let mut i = (least(0) / CELL).floor();
    while i <= most(0) / CELL {
        let mut j = (least(1) / CELL).floor();
        while j <= most(1) / CELL {
            let (x, y) = ((i + 0.5) * CELL, (j + 0.5) * CELL);
            let mut within = false;
            for (n, &[ax, ay]) in at.iter().enumerate() {
                let [bx, by] = at[(n + 1) % at.len()];
                if (ay > y) != (by > y) && x < ax + ((bx - ax) * (y - ay)) / (by - ay) {
                    within = !within;
                }
            }
            if within {
                all.push(square(x, y));
            }
            j += 1.0;
        }
        i += 1.0;
    }
    all
}

/// Its plain end, as high as its highest plates; then its floor; the walls of both, down to the gate's edge.
fn floor(b: &mut Build, side: f64) {
    let down = CORE - COLLAR.floor;
    let many = 12;
    let mut ends = vec![COLLAR.from, COLLAR.plates - 0.001];
    ends.extend((0..many).map(|i| mix(COLLAR.plates - 0.001, REACH, f64::from(i + 1) / f64::from(many))));
    let wide = COLLAR.wide;
    for i in 1..ends.len() {
        let (was, u) = (ends[i - 1], ends[i]);
        let (up, of) = if i == 1 { (2.0 * COLLAR.tall, stone::COLLAR_PLATE) } else { (0.0, stone::COLLAR_FLOOR) };
        let [x, y] = polar(1.0, (side * (was + u)) / 2.0 / COLLAR.floor);
        b.face_as(&[on(side, [was, -wide], up), on(side, [u, -wide], up), on(side, [u, wide], up), on(side, [was, wide], up)], of, part::STONE, 0.0, [x, y, 0.0]);
        for way in SIDES {
            let wall = [on(side, [was, way * wide], up), on(side, [u, way * wide], up), on(side, [u, way * wide], down), on(side, [was, way * wide], down)];
            b.face_as(&wall, stone::COLLAR_FLOOR, part::STONE, 0.0, [0.0, 0.0, way]);
        }
    }
    for (u, low, way) in [(ends[0], down, -side), (ends[1], 0.0, side)] {
        let wall = [on(side, [u, -wide], low), on(side, [u, wide], low), on(side, [u, wide], 2.0 * COLLAR.tall), on(side, [u, -wide], 2.0 * COLLAR.tall)];
        b.face_as(&wall, stone::COLLAR_FLOOR, part::STONE, 0.0, [way, 0.0, 0.0]);
    }
}

/// The maze right round the gate's edge, on one side of a chevron.
pub(super) fn collar(b: &mut Build, side: f64) {
    floor(b, side);
    // What is taken already, in little squares.
    let mut taken: HashSet<i64> = HashSet::new();
    // (On the other side of the chevron, turned half round.)
    for plate in COLLAR_PLATES {
        let level = f64::from(plate[0]);
        // (Made to fit.)
        let at: Vec<V2> = plate[1..].chunks_exact(2).map(|q| [COLLAR.plates + (0.68 * (f64::from(q[0]) - 633.0)) / 10000.0, (-side * 0.68 * f64::from(q[1])) / 10000.0]).collect();
        lay(b, side, level, &at);
        if level == 1.0 {
            taken.extend(squares(&at));
        }
    }
    let mut random = Stream::new(17, if side > 0.0 { 8 } else { 9 });
    for (kind, (tries, shape)) in KINDS.into_iter().enumerate() {
        for _ in 0..tries {
            let (turn, flip) = ((random.share() * 8.0).floor() * 45.0 * DEG, if random.share() < 0.5 { -KIND } else { KIND });
            let u = mix(COLLAR.plates, REACH, random.share());
            let z = WIDE * (2.0 * random.share() - 1.0);
            let put = |[x, y]: V2| -> V2 {
                let (dx, dy) = ((x - 2.5) * flip, (y - 1.5) * KIND);
                [u + dx * cos(turn) - dy * sin(turn), z + dx * sin(turn) + dy * cos(turn)]
            };
            let at: Vec<V2> = shape.iter().map(|q| put(*q)).collect();
            if at.iter().any(|&[x, y]| x < COLLAR.plates || x > REACH - 0.0006 || y.abs() > WIDE || taken.contains(&square(x, y))) {
                continue;
            }
            let under = squares(&at);
            if under.iter().any(|c| taken.contains(c)) {
                continue;
            }
            taken.extend(under);
            lay(b, side, 1.0, &at);
            if kind == 0 {
                lay(b, side, 2.0, &BAR.map(put));
            }
            if kind == 4 {
                lay(b, side, 2.0, &CROOK.map(put));
            }
        }
    }
}
