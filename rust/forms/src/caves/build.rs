//! How a cave's rock is built (docs/rust-plan/27-caves/09-the-walls-field.md): its beds, its cracks, the blocks that fell from between them. From its seed alone.
use base::stream::{Stream, cell};
use base::sums::{mix, sin_cos, smooth};
use core::f64::consts::{FRAC_PI_2, TAU};

use super::sheets::{length_of, over};

/// Its rule's own number (`Stream`), and that of the blocks that fell (`cell`).
const SALT: u32 = 272;
const FELL: i32 = 2720;
/// So many beds, and cracks of each set, before they come again.
const MANY: usize = 64;
/// How a kind of rock is built.
struct Rock {
    /// How thick its beds are, m, in three caves of five and in the others (0: none, one joint along its walls); how steeply they dip at the most, rise over run.
    thick: [[f64; 2]; 2],
    dips: f64,
    /// How many beds went back a `STEP`.
    went: f64,
    /// How deep a joint between two beds is, and how far its hollow reaches each way, m; the same of a crack; how much farther out than its joints a block swells.
    joint: [[f64; 2]; 2],
    crack: [[f64; 2]; 2],
    swells: f64,
    /// How far apart its cracks are, m.
    apart: [f64; 2],
    /// How many blocks fell of its roof and its upper walls, in a passage and in a hall; so far from the wall all of one is gone, m.
    gone: [f64; 2],
    far: f64,
}
/// **No step of a rock is smaller than this**, m: one that a cell of its mesh now caught and now missed had teeth like a saw's (`nets.rs`; the owner, 2026-12-30). What is
/// smaller has no step: a block swells between its joints, and is as far back on either side of one.
pub const STEP: f64 = 0.5;
/// The farthest any goes back, m.
pub const FAR: f64 = 1.2;
const LIMESTONE: Rock = Rock {
    thick: [[0.5, 1.5], [0.6, 3.0]],
    dips: 0.14,
    went: 0.24,
    joint: [[0.02, 0.2], [0.12, 0.3]],
    crack: [[0.08, 0.34], [0.2, 0.34]],
    swells: 0.12,
    apart: [2.0, 6.0],
    gone: [0.08, 0.25],
    far: FAR,
};
/// A tube's lining, in panels between the cracks it cooled by; where one fell, the rough rock behind. One joint runs along its walls, as they fall: a level one that met its
/// roof met it for metres, all rags.
const LAVA: Rock = Rock {
    thick: [[0.0; 2]; 2],
    dips: 0.0,
    went: 0.0,
    joint: [[0.0, 0.2], [0.05, 0.25]],
    crack: [[0.03, 0.25], [0.09, 0.3]],
    swells: 0.05,
    apart: [1.4, 3.8],
    gone: [0.13, 0.13],
    far: STEP,
};
/// The most a bed went back that begins lower over the floor than one's head, m, where one touches it; none of its blocks fell.
const LOW: f64 = 0.6;
const HEAD: f64 = 2.2;
/// How high a tube's one joint runs along its walls, of its height; its next is so much farther up, m, in no cave.
const JOINED: f64 = 0.45;
const ALONE: f64 = 100.0;

/// Planes one after another, uneven steps apart: where each begins, and what it is like.
#[derive(Clone, Debug, PartialEq)]
struct Planes {
    ends: [f64; MANY + 1],
    of: [f64; MANY],
}
impl Planes {
    /// (Most of them near the least, a few far more: all as far apart, they were courses of bricks.)
    fn new(r: &mut Stream, apart: [f64; 2], of: impl Fn(&mut Stream) -> f64) -> Planes {
        let mut ends = [0.0; MANY + 1];
        for k in 0..MANY {
            let t = r.share();
            ends[k + 1] = ends[k] + mix(apart[0], apart[1], t * t);
        }
        Planes { ends, of: core::array::from_fn(|_| of(r)) }
    }
    /// All as far apart.
    fn even(apart: f64) -> Planes {
        Planes { ends: core::array::from_fn(|k| k as f64 * apart), of: [1.0; MANY] }
    }
    /// Between which two a place lies: the first of them counted from 0 on, and how far past it, and before the next, it is.
    fn at(&self, x: f64) -> (i32, [f64; 2]) {
        let round = (x / self.ends[MANY]).floor();
        let on = x - round * self.ends[MANY];
        let k = self.ends[1..MANY].partition_point(|e| *e <= on);
        (round as i32 * MANY as i32 + k as i32, [on - self.ends[k], self.ends[k + 1] - on])
    }
    /// Where one begins.
    fn end(&self, k: i32) -> f64 {
        f64::from(k.div_euclid(MANY as i32)) * self.ends[MANY] + self.ends[k.rem_euclid(MANY as i32) as usize]
    }
    fn of(&self, k: i32) -> f64 {
        self.of[k.rem_euclid(MANY as i32) as usize]
    }
}

pub struct Build {
    rock: &'static Rock,
    dips: [f64; 2],
    beds: Planes,
    /// Where the first of them begins, m; from how high over its floor on its blocks fell.
    from: f64,
    head: f64,
    /// Its two sets of cracks, each with its way across.
    cracks: [([f64; 2], Planes); 2],
    own: u32,
}
/// A place in its rock: which bed, between which cracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub bed: i32,
    pub between: [i32; 2],
}
/// What is the same all the way up over a place: how much higher its beds lie; of each set of cracks, between which it is, the nearest one's own number and how it is,
/// how far off that is and how far along it, m.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub dips: f64,
    pub between: [i32; 2],
    near: [(i32, f64, f64, f64); 2],
}
/// Rows of cells along one of its ways: where each begins, m; of which bed, or between which cracks, that is; the joint in the middle of it, if one is, and where.
pub struct Rows {
    pub at: Vec<f64>,
    pub of: Vec<i32>,
    pub joints: Vec<Option<(i32, f64)>>,
}
impl Rows {
    /// How large a cell is, m; the row that has a joint in its middle; the least of them.
    pub const CELL: f64 = 0.26;
    pub const JOINT: f64 = 0.2;
    pub const LEAST: f64 = 0.2;
}
impl Build {
    /// Limestone's, by its cave's seed.
    pub fn new(seed: u32) -> Build {
        Build::of(&LIMESTONE, seed)
    }
    /// A lava tube's, so high, its floor as high as told where its middle line begins to run level and near its end.
    pub fn lava(seed: u32, high: f64, [a, b]: [([f64; 2], f64); 2]) -> Build {
        let way: [f64; 2] = core::array::from_fn(|k| b.0[k] - a.0[k]);
        let falls = (a.1 - b.1) / (way[0] * way[0] + way[1] * way[1]).max(1.0);
        let dips = way.map(|w| w * falls);
        let from = a.1 + a.0[0] * dips[0] + a.0[1] * dips[1] + JOINED * high;
        Build { dips, from, head: HEAD.min((JOINED - 0.2) * high), beds: Planes::even(ALONE), ..Build::of(&LAVA, seed) }
    }
    fn of(rock: &'static Rock, seed: u32) -> Build {
        let r = &mut Stream::new(seed, SALT);
        let ((sin, cos), dips) = (sin_cos(r.share() * TAU), r.share() * rock.dips);
        let thick = rock.thick[usize::from(r.share() > 0.6)];
        let beds = Planes::new(r, thick, Stream::share);
        let first = r.share() * TAU;
        let ways = [first, first + r.between(FRAC_PI_2 * 2.0 / 3.0, FRAC_PI_2)];
        let cracks = ways.map(|a| {
            let (sin, cos) = sin_cos(a);
            ([sin, cos], Planes::new(r, rock.apart, Stream::share))
        });
        Build { rock, dips: [sin * dips, cos * dips], beds, from: 0.0, head: HEAD, cracks, own: seed }
    }
    pub fn post(&self, [x, z]: [f64; 2]) -> Post {
        let all = [0, 1].map(|n| {
            let (way, planes) = &self.cracks[n];
            let (k, [past, before]) = planes.at(x * way[0] + z * way[1]);
            let (near, off) = if past < before { (k, past) } else { (k + 1, before) };
            (k, (near, planes.of(near), off, x * way[1] - z * way[0]))
        });
        Post { dips: x * self.dips[0] + z * self.dips[1], between: all.map(|a| a.0), near: all.map(|a| a.1) }
    }
    /// A block's own draws, 0 to 1: whether it fell, how far it stands back.
    fn block(&self, c: Cell) -> [f64; 2] {
        let h = cell(c.bed, c.between[0], c.between[1], FELL ^ self.own as i32);
        [h >> 16, h & 0xffff].map(|v| f64::from(v) / 65535.0)
    }
    /// A place by its rock's own three ways: along its first cracks' way, up through its beds, along its other cracks'.
    pub fn told(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let along = |n: usize| x * self.cracks[n].0[0] + z * self.cracks[n].0[1];
        [along(0), y + x * self.dips[0] + z * self.dips[1], along(1)]
    }
    /// The place told so; `up` 0: at no height, over its ground alone.
    pub fn place(&self, [a, h, b]: [f64; 3], up: f64) -> [f64; 3] {
        let [[ax, az], [bx, bz]] = [self.cracks[0].0, self.cracks[1].0];
        let of = ax * bz - az * bx;
        let (x, z) = ((a * bz - b * az) / of, (b * ax - a * bx) / of);
        [x, up * (h - x * self.dips[0] - z * self.dips[1]), z]
    }
    /// Whether those three ways turn the other way round from x, y and z.
    pub fn turned(&self) -> bool {
        let [[ax, az], [bx, bz]] = [self.cracks[0].0, self.cracks[1].0];
        ax * bz - az * bx < 0.0
    }
    /// How fast its beds climb along x and along z, m a m.
    pub fn climbs(&self) -> [f32; 2] {
        self.dips.map(|d| d as f32)
    }
    /// Where so many of its beds begin, from the one the lowest of these places is in up, as high in them as `told` tells.
    pub fn from<const N: usize>(&self, places: &[[f32; 3]]) -> [f32; N] {
        let low = places.iter().map(|p| self.told(p.map(f64::from))[1]).fold(f64::MAX, f64::min);
        let (first, _) = self.beds.at(low - self.from);
        core::array::from_fn(|k| (self.beds.end(first + k as i32) + self.from) as f32)
    }
    /// The rows of cells along one of those ways, from before one place to past another.
    pub fn rows(&self, way: usize, [from, to]: [f64; 2]) -> Rows {
        let planes = [&self.cracks[0].1, &self.beds, &self.cracks[1].1][way];
        let first = if way == 1 { self.from } else { 0.0 };
        let (from, to) = (from - first, to - first);
        // (Its beds may be far thicker than a cave is high: no rows but where it lies.)
        let mut rows = Rows { at: Vec::new(), of: Vec::new(), joints: Vec::new() };
        for k in planes.at(from).0..=planes.at(to).0 + 1 {
            let [a, b] = [planes.end(k) + Rows::JOINT / 2.0, planes.end(k + 1) - Rows::JOINT / 2.0];
            let many = ((b - a) / Rows::CELL).round().max(1.0) as usize;
            for n in 0..=many {
                let at = a + (b - a) * n as f64 / many as f64;
                if at > from - 1.0 && at < to + 1.0 {
                    rows.at.push(at + first);
                    rows.of.push(k);
                    rows.joints.push((n == many).then(|| (k + 1, planes.end(k + 1) + first)));
                }
            }
        }
        rows
    }
    /// Whether a block lies high enough to have fallen; how far it went back, whole: all of it gone, its bed a step, or not.
    fn went(&self, c: Cell, dips: f64, (floor, hall): (f64, f64)) -> (bool, f64) {
        let rock = self.rock;
        let high = self.beds.end(c.bed) + self.from - dips - floor > self.head;
        let [falls, own] = self.block(c);
        // (A soft bed went back along most of its length, a hard one here and there: whole, it was a shelf as long as the cave.)
        let goes = if self.beds.of(c.bed) < rock.went { 0.62 } else { 0.35 * rock.went };
        let far = if high && falls < mix(rock.gone[0], rock.gone[1], hall) { rock.far } else if (own * 7.31) % 1.0 < goes { STEP } else { 0.0 };
        (high, far)
    }
    /// How far its wall went back over there at a height, m; its floor; how much of a hall it is in.
    pub fn back(&self, post: &Post, y: f64, room: (f64, f64)) -> f64 {
        let rock = self.rock;
        let (bed, [past, before]) = self.beds.at(y + post.dips - self.from);
        let own = Cell { bed, between: post.between };
        let (high, went) = self.went(own, post.dips, room);
        if went >= rock.far {
            return rock.far;
        }
        let swells = self.block(own)[1];
        // (A joint between two that went back unlike has no hollow: its edge is the step. One as shallow as a cell of its mesh, on that edge, was caught and missed by turns.)
        let level = |c: Cell| self.went(c, post.dips, room).1 == went;
        // (A joint's own number, the same from both its sides.)
        let hollow = |[deep, wide]: [[f64; 2]; 2], of: f64, off: f64| mix(deep[0], deep[1], of * of) * (1.0 - off / mix(wide[0], wide[1], of)).max(0.0);
        let joint = |k: i32| f64::from(cell(k, 7, 7, FELL ^ self.own as i32) & 0xffff) / 65535.0;
        let bedded = |k: i32, on: i32, off: f64| {
            let deep = hollow(rock.joint, joint(k), off);
            if deep > 0.0 && level(Cell { bed: bed + on, ..own }) { deep } else { 0.0 }
        };
        let mut back = went + bedded(bed, -1, past) + bedded(bed + 1, 1, before);
        let mut inner = (past.min(before) / 0.25).min(1.0);
        for (n, (k, of, off, along)) in post.near.into_iter().enumerate() {
            // (It opens and closes along its way.)
            let open = || smooth(-0.5, 0.1, over([along / 5.0 + f64::from(k) * 3.7, y / 4.0], self.own ^ (20 + n as u32)));
            let one = hollow(rock.crack, of, off);
            let beside = || { let mut c = own; c.between[n] += if k == c.between[n] { -1 } else { 1 }; c };
            back += if one > 0.0 && level(beside()) { one * open() } else { 0.0 };
            inner *= (off / 0.35).min(1.0);
        }
        back += rock.swells * (1.0 - swells * inner);
        back.min(if high { rock.far } else { LOW })
    }
}
/// How far from one place to another, and the way there.
pub(super) fn toward(from: [f64; 3], to: [f64; 3]) -> ([f64; 3], f64) {
    let v: [f64; 3] = core::array::from_fn(|k| to[k] - from[k]);
    let far = length_of(v);
    (v.map(|c| c / far.max(1e-9)), far)
}
