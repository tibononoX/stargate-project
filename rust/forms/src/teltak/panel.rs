//! The panel by a door of the Goa'uld's ships (the owner, 2026-12-28, with a photo of the prop: "this is the door panels for goauld ships by the way, use it to replace our current panels for hatch
//! and door"): a gold frame, a heavy block at each corner, its posts stepped in to a copper back; down its middle a gold post between two stepped blocks, five silver H on it; over its upper half
//! a silver A on a knuckle, amber glass lit under it; either side of the post three keys of green glass, a sign in each; silver ribs by those. Its parts' places are the photo's, in hundredths of
//! its height, from its middle: to the right, up, out of its wall.
use super::bulkhead::{self, AT, DOOR, HALF, LEAVES};
use super::console::foot_at;
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, wall};
use super::shape::SCALE;
use crate::jumper::mesh::{add, cross, mat, mul};
use crate::jumper::{P2, V3};

/// One on a wall: its middle, m, how high it is; the way out of that wall, the way up it.
#[derive(Clone, Copy)]
pub struct Hung {
    mid: V3,
    high: f64,
    ways: [V3; 2],
}
/// (A wall that looks to port, upright.)
const PORT: [V3; 2] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
/// How wide one is, half; how far its blocks stand out.
const WIDE: f64 = 33.0;
const OUT: f64 = 8.0;
/// The hatch's, on the wall aft of it; the hold door's, on its way's side, to the left as one faces it from the pod room: a hand's height over the floor.
pub fn hung() -> [Hung; 2] {
    let y = FLOOR + 1.30 / SCALE;
    let way = AT + 0.5 * (HALF + (LEAVES + bulkhead::LEAF - AT));
    [Hung { mid: on(-1.0, [wall(0.14, y), y, 0.14]), high: 0.38, ways: PORT }, Hung { mid: add(on(1.0, [DOOR[0], FLOOR, way]), [0.0, 1.40, 0.0]), high: 0.345, ways: PORT }]
}
/// One more on the console's smooth foot, under the point of its prow (the owner's still from behind, 2026-12-28): it opens nothing.
pub fn under_the_prow() -> Hung {
    let (mid, ways) = foot_at(0.197);
    Hung { mid, high: 0.40, ways }
}
/// Where the two are looked at: a box each of the ship's own frame.
pub fn spots() -> [[V3; 2]; 2] {
    hung().map(|h| {
        let [w, t, o] = [WIDE, 50.0, OUT].map(|v| v * h.high / 100.0);
        [add(h.mid, [-0.02, -t, -w]), add(h.mid, [o, t, w])]
    })
}

impl Hung {
    fn right(&self) -> V3 {
        cross(self.ways[1], self.ways[0])
    }
    fn at(&self, [x, y]: P2, out: f64) -> V3 {
        let [o, u] = self.ways;
        add(self.mid, mul(add(add(mul(o, out), mul(u, y)), mul(self.right(), x)), self.high / 100.0))
    }
    /// A flat shape that stands out from so far to so far: its face, its sides.
    fn raised(&self, f: &Fit, ring: &[P2], [low, high]: P2, paint: (V3, f64)) {
        let n = ring.len() as f64;
        let heart = ring.iter().fold([0.0; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
        let face: Vec<V3> = ring.iter().map(|p| self.at(*p, high)).collect();
        match <[V3; 4]>::try_from(&face[..]) {
            Ok(c) => f.plate(c, self.at(heart, 900.0), paint),
            Err(_) => f.piece(&face, self.at(heart, 900.0), paint),
        }
        for (k, a) in ring.iter().enumerate() {
            let b = ring[(k + 1) % ring.len()];
            let beyond = [0, 1].map(|i| heart[i] + 9.0 * (0.5 * (a[i] + b[i]) - heart[i]));
            f.piece(&[self.at(*a, low), self.at(b, low), self.at(b, high), self.at(*a, high)], self.at(beyond, high), paint);
        }
    }
    /// The same of a square one, from side to side, from its foot to its top.
    fn block(&self, f: &Fit, [l, r]: P2, [foot, top]: P2, deep: P2, paint: (V3, f64)) {
        self.raised(f, &[[l, foot], [r, foot], [r, top], [l, top]], deep, paint);
    }
    /// A key: its face, told which it is and where on it a place is, its four slanted sides.
    fn key(&self, f: &Fit, which: usize, [l, r]: P2, [foot, top]: P2) {
        let (seen, glass) = (self.at([0.5 * (l + r), 0.5 * (foot + top)], 900.0), (paint::KEY, mat::PANES));
        let round = |by: f64| [[l + by, foot + by], [r - by, foot + by], [r - by, top - by], [l + by, top - by]];
        let (rim, face) = (round(0.0).map(|p| self.at(p, 2.8)), round(1.0).map(|p| self.at(p, 4.7)));
        let on_it = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        f.told_as(face, on_it, [which as f64, 2.0], seen, glass);
        for k in 0..4 {
            let n = (k + 1) % 4;
            f.told_as([rim[k], rim[n], face[n], face[k]], on_it, [which as f64, 3.0], seen, glass);
        }
    }
}
/// The three rows its keys stand in; how high each H's middle is.
const ROWS: [P2; 3] = [[-8.5, 0.2], [-20.2, -11.5], [-31.7, -23.1]];
const HS: [f64; 5] = [14.2, 2.1, -9.9, -21.8, -33.7];

pub fn panel(f: &Fit, h: Hung) {
    let [gold, silver] = [paint::GILT, paint::SILVER].map(|p| (p, mat::SATIN));
    if f.level > 1 {
        // (From afar: its frame, its green.)
        h.block(f, [-WIDE, WIDE], [-50.0, 50.0], [-1.0, 5.0], gold);
        if f.level == 2 {
            [[-17.4, -4.1], [4.1, 17.4]].into_iter().for_each(|x| h.key(f, 0, x, [ROWS[2][0], ROWS[0][1]]));
        }
        return;
    }
    h.raised(f, &[[-21.5, -47.0], [21.5, -47.0], [21.5, 47.0], [-21.5, 47.0]], [-1.0, 1.5], (paint::COPPER, mat::SATIN));
    for s in [1.0, -1.0] {
        let x = |a: f64, b: f64| if s > 0.0 { [a, b] } else { [-b, -a] };
        let up = |a: f64, b: f64| if s > 0.0 { [a, b] } else { [-b, -a] };
        // (Its frame: a block at either corner, the post between them in three steps, the bar at its head or its foot.)
        for y in [[38.5, 50.0], [-50.0, -39.0]] {
            h.block(f, x(21.5, WIDE), y, [-1.0, OUT], gold);
        }
        for (from, to, out) in [(25.0, 32.0, 6.5), (23.2, 25.0, 5.0), (21.5, 23.2, 3.5)] {
            h.block(f, x(from, to), [-39.0, 38.5], [-1.0, out], gold);
        }
        h.block(f, [-21.5, 21.5], up(46.0, 49.0), [-1.0, 4.5], gold);
        for (wide, from, out) in [(9.5, 34.8, 2.3), (8.2, 36.1, 3.1), (6.8, 37.4, 4.4), (5.3, 38.8, OUT)] {
            h.block(f, [-wide, wide], up(from, 48.5), [1.5, out], gold);
        }
        // (The A's leg, the lit glass under it, its sill.)
        let of = |ring: &[P2]| ring.iter().map(|[a, y]| [s * a, *y]).collect::<Vec<P2>>();
        h.raised(f, &of(&[[3.8, 29.8], [19.7, 2.9], [19.7, 1.8], [15.4, 1.8], [3.8, 22.4]]), [1.5, 5.6], silver);
        let glass: Vec<V3> = of(&[[3.7, 22.4], [15.2, 1.8], [3.7, 1.8]]).iter().map(|p| h.at(*p, 2.2)).collect();
        f.piece(&glass, h.at([0.0, 0.0], 900.0), (mul(paint::AMBER, 0.4), mat::LIT));
        h.block(f, x(3.7, 21.5), [0.6, 1.8], [1.5, 3.6], gold);
        for (row, y) in ROWS.into_iter().enumerate() {
            h.key(f, 2 * row + usize::from(s > 0.0), x(4.1, 17.4), y);
            h.block(f, x(3.7, 19.5), [y[0] - 2.8, y[0] - 0.3], [1.5, 4.4], gold);
        }
        ribs(f, h, s, silver);
        if f.level == 0 {
            let pale = (paint::ROSY, mat::SATIN);
            let ridge = [[9.4, 45.4], [18.6, 28.0], [18.6, 5.0]].map(|[a, y]| h.at([s * a, y], 1.5));
            for w in ridge.windows(2) {
                f.bar([w[0], w[1]], [0.9, 0.8].map(|v| v * h.high / 100.0), h.ways[0], pale);
            }
            h.raised(f, &of(&[[10.8, 45.8], [21.4, 45.8], [21.4, 41.5], [18.4, 38.0], [14.8, 35.8], [13.2, 40.0]]), [1.5, 2.6], (paint::BRONZE, mat::SATIN));
        }
    }
    // (Its middle post, what the A turns on, the silver H.)
    h.block(f, [-3.7, 3.7], [-42.0, 38.0], [1.5, 4.0], gold);
    let round: &[P2] = if f.level == 0 {
        &[[0.0, 0.0], [0.0, 3.2], [1.8, 3.2], [2.3, 3.9], [3.0, 2.9], [6.2, 2.9], [6.9, 3.9], [7.4, 3.2], [9.2, 3.2], [9.2, 0.0]]
    } else {
        &[[0.0, 0.0], [0.0, 3.3], [9.2, 3.3], [9.2, 0.0]]
    };
    let round: Vec<P2> = round.iter().map(|p| p.map(|v| v * h.high / 100.0)).collect();
    f.to.rounded(50.0, || f.turned((h.at([-4.6, 27.2], 4.0), h.right()), &round, 10, silver));
    for y in HS {
        for x in [[-3.0, -1.0], [1.0, 3.0]] {
            h.block(f, x, [y - 4.3, y + 4.3], [4.0, 5.4], silver);
        }
        h.block(f, [-1.0, 1.0], [y - 1.3, y + 1.3], [4.0, 5.4], silver);
    }
}
/// The ribbed silver by its keys, on one side.
fn ribs(f: &Fit, h: Hung, s: f64, silver: (V3, f64)) {
    let [near, far] = [17.4, 21.5].map(|x| s * x);
    h.block(f, [near.min(far), near.max(far)], [-34.0, 0.6], [1.5, 2.6], (mul(silver.0, 0.55), silver.1));
    let many = if f.level == 0 { 12 } else { 0 };
    for k in 0..many {
        let y = -32.6 + 32.0 * f64::from(k) / f64::from(many - 1);
        f.bar([h.at([near, y], 2.6), h.at([far, y], 2.6)], [2.1, 1.0].map(|v| v * h.high / 100.0), h.ways[0], silver);
    }
}
