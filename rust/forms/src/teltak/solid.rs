//! The Tel'tak as one who walks meets it, landed (docs/TELTAK_PLAN.md, T5): worked out from its own triangles as the jumper is (`jumper::solid`), in its own frame, m. What
//! never moves, in columns (a camera's way through it) and in boxes one bumps into; what one stands on, its rooms' floors at their own height, the top of whatever has room
//! over it; its hatch, housing and leaves, and its hold's door's at so many steps of their way. All of it kept by the metre it is in: a hull this big is tens of thousands of boxes, one
//! by it meets some hundreds. And its hull as posts, coarsely, for what flies by. Pure.
use super::bulkhead;
use super::hatch::{DEEP, MIDDLE, OUT, WITHIN};
use super::moves::{Moves, place_of};
use super::room::{BY, FLOOR, STAIR, WELL, floors as storeys, section};
use super::shape::{SCALE, placed, told};
use crate::jumper::hull::Jumper;
use crate::jumper::mesh::STRIDE;
use crate::jumper::pods::{Place, put};
use crate::jumper::solid::{Cells, Floor, Solid, boxes_told, cells_of, tops_told};

/// How finely the heights of its boxes and of its tops are told, m: each by more, a curved hull is a box a column.
const ROUND: f64 = 0.06;
/// Over its floor by no more than this, m, a thing is stepped onto; lower over it than one stands and so much more, it is a wall down to it, as in the jumper
/// (`sim::aboard::low_of`): nobody is made to crouch by a beam's corner.
const STEPS: f64 = 0.22;
const TALL: f64 = 1.84;
const CLEARS: f64 = 0.1;
/// What lies within so much over its floor is the floor's, m.
const ON_FLOOR: f64 = 0.12;
/// A floor is told in pieces no longer than this along the ship, each as wide as the room is there, in the unit.
const PIECE: f64 = 0.3;
/// How many steps its hatch and its hold's door are told at, from shut to open: its housing comes out no more than 17 cm between two.
pub const STAGES: usize = 24;
/// How far apart its posts stand, and how wide each is, m.
const APART: f64 = 1.6;
const POST: f64 = 1.0;

/// Things kept by the metre their least corner is in, none wider than one.
#[derive(Clone, Debug)]
pub struct Spread<T> {
    x0: f64,
    z0: f64,
    nx: usize,
    nz: usize,
    at: Vec<u32>,
    all: Vec<T>,
}
/// What lies over a place: its plan, and it cut to a smaller one.
pub trait Lies: Copy {
    fn plan(&self) -> [f64; 4];
    fn cut(self, plan: [f64; 4]) -> Self;
}
impl Lies for Solid {
    fn plan(&self) -> [f64; 4] {
        [self.x0, self.x1, self.z0, self.z1]
    }
    fn cut(self, [x0, x1, z0, z1]: [f64; 4]) -> Solid {
        Solid { x0, x1, z0, z1, ..self }
    }
}
impl Lies for Floor {
    fn plan(&self) -> [f64; 4] {
        [self.x0, self.x1, self.z0, self.z1]
    }
    /// (Its tops alone are cut, that are level.)
    fn cut(self, [x0, x1, z0, z1]: [f64; 4]) -> Floor {
        Floor { x0, x1, z0, z1, ..self }
    }
}
impl<T: Lies> Spread<T> {
    fn of(things: Vec<T>) -> Spread<T> {
        let cut = |[a, b]: [f64; 2]| {
            let n = (b - a).ceil().max(1.0) as usize;
            (0..n).map(move |k| [a + (b - a) * k as f64 / n as f64, a + (b - a) * (k + 1) as f64 / n as f64])
        };
        let mut all: Vec<T> = Vec::with_capacity(things.len());
        for t in things {
            let [x0, x1, z0, z1] = t.plan();
            all.extend(cut([x0, x1]).flat_map(|x| cut([z0, z1]).map(move |z| t.cut([x[0], x[1], z[0], z[1]]))));
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for [x0, _, z0, _] in all.iter().map(Lies::plan) {
            (lo, hi) = ([lo[0].min(x0), lo[1].min(z0)], [hi[0].max(x0), hi[1].max(z0)]);
        }
        if all.is_empty() {
            return Spread { x0: 0.0, z0: 0.0, nx: 0, nz: 0, at: vec![0], all };
        }
        let [nx, nz] = [0, 1].map(|k| (hi[k] - lo[k]).floor() as usize + 1);
        let of = |t: &T| {
            let [x0, _, z0, _] = t.plan();
            (z0 - lo[1]).floor() as usize * nx + (x0 - lo[0]).floor() as usize
        };
        all.sort_by_key(of);
        let mut at = vec![0u32; nx * nz + 1];
        for t in &all {
            at[of(t) + 1] += 1;
        }
        for k in 0..nx * nz {
            at[k + 1] += at[k];
        }
        Spread { x0: lo[0], z0: lo[1], nx, nz, at, all }
    }
    pub fn all(&self) -> &[T] {
        &self.all
    }
    /// Those that reach within `reach` m of a place, across and along.
    pub fn near(&self, [x, z]: [f64; 2], reach: f64) -> impl Iterator<Item = &T> + '_ {
        let rows = |at: f64, from: f64, n: usize| {
            let k = |v: f64| (v - from).floor().clamp(0.0, n as f64) as usize;
            [k(at - reach - 1.0), k(at + reach + 1.0)]
        };
        let ([a, b], [from, to]) = (rows(x, self.x0, self.nx), rows(z, self.z0, self.nz));
        let row = move |j: usize| self.all[self.at[j * self.nx + a] as usize..self.at[j * self.nx + b] as usize].iter();
        (from..to).flat_map(row).filter(move |t| {
            let [x0, x1, z0, z1] = t.plan();
            x1 > x - reach && x0 < x + reach && z1 > z - reach && z0 < z + reach
        })
    }
}

/// All of it as one meets it, landed.
#[derive(Clone, Debug)]
pub struct HullSolid {
    pub cells: Cells,
    pub fixed: Spread<Solid>,
    pub tops: Spread<Floor>,
    pub floors: Vec<Floor>,
    /// Its hatch, housing and leaves, and its hold's door's leaves, shut first, open last.
    pub hatch: Vec<Vec<Solid>>,
    pub door: Vec<Vec<Solid>>,
    /// Its hull as posts: where each stands, x and z, how high its top is, how wide it is.
    pub posts: Vec<([f64; 2], f64, f64)>,
}
/// Triangles where a part of it is.
fn moved(data: &[f32], place: &Place) -> Vec<f32> {
    let mut to = data.to_vec();
    for c in to.chunks_exact_mut(STRIDE) {
        let at = put(place, [0, 1, 2].map(|k| f64::from(c[k])));
        (c[0], c[1], c[2]) = (at[0] as f32, at[1] as f32, at[2] as f32);
    }
    to
}
/// How wide its rooms are there, half of it, by their floor or the ledge over it, in the unit.
fn wide(z: f64) -> f64 {
    let s = section(z);
    s[0][0].max(s[1][0])
}
/// How high the floor is there of what one walks in, its rooms, its hatch's way in and the alcove across from that, m; none: it is not in them.
pub fn floor_in([x, z]: [f64; 2]) -> Option<f64> {
    let [u, _, w] = told([x, 0.0, z]);
    let within = |[a, b]: [f64; 2], v: f64| (a..b).contains(&v);
    let room = storeys().into_iter().find(|s| within(s.along, w) && within(s.out, u.abs()) && u.abs() < wide(w)).map(|s| s.high);
    let high = room.or(((-OUT..DEEP).contains(&u) && (w - MIDDLE).abs() < WITHIN[1][0]).then_some(FLOOR))?;
    Some(placed([0.0, high, 0.0])[1])
}
/// How high the ceiling is over the middle of its rooms there, and how far out they go, m.
pub fn room_at(z: f64) -> [f64; 2] {
    let w = told([0.0, 0.0, z])[2];
    [placed([0.0, section(w)[3][1], 0.0])[1], wide(w) * SCALE]
}
/// A box of its floor between two corners of its plan, in the unit, so high.
fn level([x0, x1]: [f64; 2], [z0, z1]: [f64; 2], y: f64) -> Floor {
    let ([x0, y, z0], [x1, _, z1]) = (placed([x0, y, z0]), placed([x1, y, z1]));
    Floor { x0, x1, z0, z1, top0: y, top1: y }
}
/// Its floors that stay: its rooms', each storey in pieces as wide as they are there; the alcove's.
fn floors() -> Vec<Floor> {
    let sill = [MIDDLE - WITHIN[2][0], MIDDLE + WITHIN[2][0]];
    let mut all = vec![level([BY - 0.05, DEEP], sill, FLOOR)];
    for s in storeys() {
        let [from, to] = s.along;
        let n = ((to - from) / PIECE).ceil().max(1.0) as usize;
        for k in 0..n {
            let at = |k: usize| from + (to - from) * k as f64 / n as f64;
            let (along, far) = ([at(k), at(k + 1)], s.out[1].min(wide(0.5 * (at(k) + at(k + 1)))));
            if s.out[0] > 0.0 {
                all.extend([[-far, -s.out[0]], [s.out[0], far]].map(|x| level(x, along, s.high)));
            } else {
                all.push(level([-far, far], along, s.high));
            }
        }
    }
    all
}
/// How far its hatch's housing is from all the way out, so far open, m.
fn drawn_in(hatch: f64) -> f64 {
    place_of(Moves::Frame, 0.0, hatch, 0.0).at[0]
}
/// The floor of its hatch's way in, as far out as its housing is.
pub fn sill(hatch: f64) -> Floor {
    let way = level([-OUT, 0.05 - BY], [MIDDLE - WITHIN[2][0], MIDDLE + WITHIN[2][0]], FLOOR);
    Floor { x0: way.x0 + drawn_in(hatch), ..way }
}
/// How much lower than its steps a stair is as what one bumps into, m: he who is as wide as a step is long would be stopped by the one after the next.
const UNDER_STEP: f64 = 0.2;
/// Whether a place is on the stair, or where one comes up from it, the last of its steps still under him.
fn on_stair([x, z]: [f64; 2]) -> bool {
    let [u, _, w] = told([x, 0.0, z]);
    u.abs() < WELL - 0.03 && (STAIR[0]..STAIR[1] + 0.3).contains(&w)
}
/// What of a run is in one's way: over a floor of its own, what hangs lower than one stands goes down to it, what hangs higher lets one by.
fn hangs(at: [f64; 2], [from, to]: [f64; 2]) -> [f64; 2] {
    match floor_in(at) {
        // (Its steps' own stone, whose top may be told a hair over its floor.)
        Some(fl) if to < fl + 0.3 && on_stair(at) => [from.min(fl - UNDER_STEP - 0.01), fl - UNDER_STEP],
        Some(fl) if from > fl + STEPS && from < fl + TALL => [fl, to],
        // (Rounded out after, it still does.)
        Some(fl) if from >= fl + TALL => [from.max(fl + TALL + CLEARS + ROUND), to.max(fl + TALL + CLEARS + ROUND)],
        _ => [from, to],
    }
}
/// The boxes of some of its parts, its leaves so far open.
fn leaves(j: &Jumper, of: impl Fn(Moves) -> bool, open: f64) -> Vec<Solid> {
    let data: Vec<f32> = j.moved.iter().filter(|m| of(m.what)).flat_map(|m| moved(&m.data, &place_of(m.what, 0.0, open, open))).collect();
    boxes_told(&cells_of(&data, [f64::NEG_INFINITY, f64::INFINITY]), ROUND, |at, run| Some(hangs(at, run)))
}
/// Its hull as posts, one wherever there is some of it, as high as its highest there.
fn posts(c: &Cells) -> Vec<([f64; 2], f64, f64)> {
    let (long, wide) = (c.nz as f64 * 0.04, c.nx as f64 * 0.04);
    let many = |far: f64| ((far / APART).ceil() as i32).max(1);
    let (nx, nz) = (many(wide), many(long));
    (0..nx * nz)
        .filter_map(|k| {
            let [x, z] = [c.x0 + (f64::from(k % nx) + 0.5) * wide / f64::from(nx), c.z0 + (f64::from(k / nx) + 0.5) * long / f64::from(nz)];
            let mut high = f64::NEG_INFINITY;
            for a in -2..=2 {
                for b in -2..=2 {
                    high = c.runs_at(x + 0.15 * f64::from(a), z + 0.15 * f64::from(b)).last().map_or(high, |t| high.max(f64::from(*t)));
                }
            }
            high.is_finite().then_some(([x, z], high, POST))
        })
        .collect()
}
/// Worked out from its model (one of its two finest levels, that have its rooms).
pub fn solid_of(j: &Jumper) -> HullSolid {
    let hatch = |m: Moves| matches!(m, Moves::Frame | Moves::Leaf(_));
    let still = |m: Moves| !hatch(m) && !matches!(m, Moves::Door(_));
    let mut data: Vec<f32> = [&j.outside, &j.fore, &j.glass].into_iter().flatten().copied().collect();
    data.extend(j.moved.iter().filter(|m| still(m.what)).flat_map(|m| moved(&m.data, &place_of(m.what, 0.0, 0.0, 0.0))));
    let cells = cells_of(&data, [f64::NEG_INFINITY, f64::INFINITY]);
    let fixed = Spread::of(boxes_told(&cells, ROUND, |at, run| Some(hangs(at, run))));
    // (Its rooms' floors are their own; what is on them has its top.)
    let tops = Spread::of(tops_told(&cells, ROUND, |at, top| floor_in(at).is_none_or(|fl| top > fl + ON_FLOOR)));
    let stages = |of: fn(Moves) -> bool| (0..=STAGES).map(|k| leaves(j, of, k as f64 / STAGES as f64)).collect();
    let posts = posts(&cells);
    HullSolid { cells, fixed, tops, floors: floors(), hatch: stages(hatch), door: stages(|m| matches!(m, Moves::Door(_))), posts }
}
/// Which of those steps its leaves are at, so far open: open, only once they are.
pub fn stage(open: f64) -> usize {
    (open.clamp(0.0, 1.0) * STAGES as f64).floor() as usize
}
/// Where its hatch's leaves are looked at, that so far open, and its hold's door: a box of its own frame each, least corner and greatest.
pub fn used(open: f64) -> [[[f64; 3]; 2]; 2] {
    let (hatch, door) = ([WITHIN[1][0], WITHIN[0][1]], bulkhead::DOOR);
    let out = OUT - drawn_in(open) / SCALE;
    let of = |a: [f64; 3], b: [f64; 3]| [placed(a), placed(b)];
    [
        of([-out - 0.03, FLOOR, MIDDLE - hatch[0]], [-out + 0.24, hatch[1], MIDDLE + hatch[0]]),
        of([door[0], FLOOR, bulkhead::AT - 0.08], [door[1], bulkhead::DOOR_HIGH, bulkhead::AT + 0.08]),
    ]
}
