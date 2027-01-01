mod beside;

use core::f64::consts::PI;
use core::hash::{BuildHasherDefault, Hasher};
use core::ops::Range;
use std::collections::HashMap;

use base::sums::{self, smooth};

use super::beds::{Bare, UNDER, gully_of};
use super::chords::*;
use super::cones::{Cones, GULLY};
use crate::map::grain::Across;
use crate::map::ice::{fed_of, hangs_by, trough_of};
use crate::map::valleys::{bed_under, relief_of, ridge_over, river_number, side_of, sides_for, summit_over, wall_of, width_of};
use crate::map::ways::{V3, cross, dot, face_way, long, unit, way_face};

/// How many levels of streams under its first level's rivers: some 30 km apart, then some 8.
pub const TRIBUTARIES: u32 = 2;
/// A level's cells to a side of its parent's, and in all.
const SUB: u32 = 4;
const N: usize = 16;
/// A stream comes to its full width so far from its source, m (no further than most of its first piece).
pub const HEAD: f64 = 3500.0;
/// A river over its parent's edge takes a stream that is nearer to it by so much, and no further off than so much, of its own level's cells.
const OVER: [f64; 2] = [0.15, 1.5];
/// How much a stream keeps to the steepest way; how far a hash moves it towards another.
const ASIDE: f64 = 0.6;
/// How much longer a length across a world's own mountains is to its streams, and shorter one along them, where they lie all one way.
const GRAIN: f64 = 0.8;
/// How far a finer stream of a world's own land wanders from its cell's middle, of its cell: by less its valleys lay along the cells' rows.
pub(super) const WANDERS: f64 = 0.42;
const YEAR: f64 = 365.25 * 86_400.0;

/// Keys that are whole numbers already: their bits stirred, no more.
#[derive(Default)]
pub struct Stir(u64);
impl Hasher for Stir {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(u32::from(*b)));
    }
    fn write_u32(&mut self, v: u32) {
        let h = (self.0 ^ u64::from(v)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = h ^ (h >> 32);
    }
}
pub type Memo<T> = HashMap<u32, T, BuildHasherDefault<Stir>>;

/// A cell of its first level (0) or of a finer one (1 to `TRIBUTARIES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub level: u32,
    pub face: u32,
    pub i: u32,
    pub j: u32,
}
impl Spot {
    /// The cells along a face's side at a level, over a map of so many.
    pub fn side(size: usize, level: u32) -> u32 {
        size as u32 * SUB.pow(level)
    }
    pub fn of(size: usize, level: u32, d: V3) -> Spot {
        let g = Spot::side(size, level);
        let (face, s, t) = way_face(d);
        let at = |v: f64| ((v * f64::from(g)) as u32).min(g - 1);
        Spot { level, face: face as u32, i: at(s), j: at(t) }
    }
    pub fn key(self, size: usize) -> u32 {
        let g = Spot::side(size, self.level);
        ((self.face * g + self.j) * g + self.i) * 4 + self.level
    }
    /// The number of a stream of a world's own land that ends in it, or of its `n`th part that ends in another it crosses (`Twigs::part`): by where it lies among twelve by twelve cells, so that no
    /// two a place may be near have the same. (By a hash two had, now and then, and each was told the other's bed.)
    pub fn number(self, n: u32) -> u16 {
        let block = if n > 0 { 2 } else { self.level - 1 };
        (1 + block * STREAMS_NUMBERS as u32 / 3 + (self.i + 5 * n) % 12 + 12 * (self.j % 12)) as u16
    }
    /// Its first level's cell, by its number.
    pub fn cell(self, size: usize) -> usize {
        let by = SUB.pow(self.level);
        ((self.face as usize * size) + (self.j / by) as usize) * size + (self.i / by) as usize
    }
    fn above(self) -> Spot {
        Spot { level: self.level - 1, face: self.face, i: self.i / SUB, j: self.j / SUB }
    }
    /// Its place among its parent's children.
    fn child(self) -> usize {
        ((self.j % SUB) * SUB + self.i % SUB) as usize
    }
    /// Whether a stream of it that ends there is told to its end.
    fn tells(self, size: usize, end: V3, (face, s, t): (usize, f64, f64)) -> bool {
        let g = f64::from(Spot::side(size, self.level));
        if face as u32 != self.face {
            return self.round(size).contains(&Spot::of(size, self.level, end));
        }
        [(s, self.i), (t, self.j)].iter().all(|(v, at)| (v * g - f64::from(*at) - 0.5).abs() < TOLD)
    }
    /// Whether a place is in it, or no further off its edge than so much of its side.
    pub fn by(self, size: usize, d: V3, much: f64) -> bool {
        let (g, (face, s, t)) = (f64::from(Spot::side(size, self.level)), way_face(d));
        if face as u32 != self.face {
            return self.round(size).contains(&Spot::of(size, self.level, d));
        }
        [(s, self.i), (t, self.j)].iter().all(|(v, at)| (v * g - f64::from(*at) - 0.5).abs() < 0.5 + much)
    }
    /// The cells round it, its own in their middle, across its face's edges too; some twice at a cube's corner.
    pub fn round(self, size: usize) -> [Spot; 9] {
        let g = f64::from(Spot::side(size, self.level));
        let at = |v: u32, by: i32| (f64::from(v) + 0.5 + f64::from(by)) / g;
        core::array::from_fn(|k| {
            let (di, dj) = (k as i32 % 3 - 1, k as i32 / 3 - 1);
            if di == 0 && dj == 0 { self } else { Spot::of(size, self.level, face_way(self.face as usize, at(self.i, di), at(self.j, dj))) }
        })
    }
}

/// How far off its cell's middle a stream may end, in cells: past the cells round it no square tells of it (`tiles/lists.rs` `around`), a mouth's width short of that.
const TOLD: f64 = 1.45;

/// The streams of a cell's children: sixteen from `first`, the one each leaves by; which of them its water goes to (under 0 none); where those they feed begin.
#[derive(Clone, Debug)]
struct Group {
    first: Option<u32>,
    down: [i8; N],
    fed: Range<u32>,
}
/// Where a river that begins in a cell really does: where the first of its finer streams runs into it, with how much of its width they bring.
#[derive(Clone, Copy, Debug)]
struct Fed {
    from: V3,
    a: V3,
    bed: f64,
    fed: f64,
    turns: i8,
}
/// A finer stream whose land lies so far under what it would run into, m, is none: its water had to climb out of a hollow of its own.
const HUNG: f64 = 20.0;
/// What a metre up a volcano counts to where a stream goes, m of its way: it runs down its sides, round and not over it. How far under one's sides a stream may run, m.
const CLIMB: f64 = 10.0;
const THROUGH: f64 = 700.0;
/// Where along it its land is asked after, from its source down.
const ASKED: [f64; 4] = [0.0, 0.25, 0.5, 0.75];

/// A chord told from where it is kept (`Twigs::all`): its number there, none for one made over.
type Known = (Chord, Option<u32>);

/// A tile's rivers and streams, each worked out once: room kept from one tile to the next.
#[derive(Default)]
pub struct Twigs {
    all: Vec<Chord>,
    cells: Memo<Range<u32>>,
    groups: Memo<Group>,
    feds: Vec<Fed>,
    /// Where its streams cross others, and each one's of them (`beside.rs`).
    cuts: Vec<beside::Cut>,
    parted: Memo<beside::Parted>,
    /// What is asked for, laid on what asked before.
    told: Vec<Known>,
    /// The finest level of streams the tile shows.
    most: u32,
}

/// The eight round a cell.
const ROUND: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// What the children of a cell are worked out from.
struct Children {
    ways: [V3; N],
    pot: [f64; N],
    joined: [Known; N],
    join: [V3; N],
    join_bed: [f64; N],
    ground: [f64; N],
    mount: [f64; N],
    down: [i8; N],
    /// Which of these it meets on its way, and how far along that one.
    met: [i8; N],
    along: [f64; N],
    order: [usize; N],
    /// Whether its cell tells of its way straight to the river it would join, to the end (`Spot::tells`); and to which of these, a bit each.
    near: [bool; N],
    may: [u16; N],
    /// Its land along each, m (`ASKED`).
    land: [[f32; 4]; N],
    /// How high a volcano lifts the land at each, m.
    rise: [f64; N],
}
impl Children {
    /// What its bed may be at its source, running into one so high (m), for its line to lie under its land all along; how far under that one its land lies, m.
    fn lets(&self, k: usize, base: f64) -> (f64, f64) {
        ASKED.into_iter().zip(self.land[k]).fold((f64::INFINITY, 0.0), |(most, low): (f64, f64), (t, land)| {
            let over = f64::from(land) - UNDER - base;
            (most.min(base + over.max(0.0) / (1.0 - t)), low.max(-over))
        })
    }
    /// Where its land is asked after along it.
    fn places(&self, k: usize) -> [V3; 4] {
        let (a, b) = (self.ways[k], self.end(k));
        ASKED.map(|t| unit(core::array::from_fn(|i| a[i] + t * (b[i] - a[i]))))
    }
    /// Its land along them all, once where each ends is known.
    fn crossed(&mut self, bare: &Bare<'_>) {
        for two in (0..N).step_by(2) {
            let by = [self.places(two), self.places(two + 1)];
            let high = bare.high(&core::array::from_fn(|i| by[i / 4][i % 4]));
            (0..2).for_each(|j| self.land[two + j].copy_from_slice(&high[4 * j..][..4]));
        }
    }
    /// Half the trough of a child's stream, m, 0 where its glaciers never came down to it: its bed half way along it, m, what it drains, m².
    fn trough(&self, k: usize, ice: [f32; 2], (bed, area): (f64, f64)) -> f64 {
        trough_of(ice, bed, self.mount[k], 1e-6 * area * fed_of(ice, self.ground[k], self.mount[k]))
    }
    /// Which river's trough (0: none) a child is over where it joins a stream past the brink that one falls into it from: up in the air there, it falls by itself (`Twigs::part`).
    fn past_brink(&self, k: usize, told: &[Known], radius_m: f64) -> u16 {
        let into = self.joined[k].0.into;
        let trough = told.iter().map(|r| &r.0).filter(|r| into != 0 && r.stem == into && r.trough > 0.0);
        if self.join_bed[k] - beside::left_by(self.join[k], radius_m, trough) > beside::HANGS { into } else { 0 }
    }
    /// How high over the river it joins, in that one's trough, a child's stream ends, m, its bed there and what it drains (m²) told: no higher than half way up to its own land, and none by that
    /// river's source, where it is that river going on (`Twigs::feed`).
    fn hangs(&self, k: usize, ice: [f32; 2], (bed, area): (f64, f64), radius_m: f64) -> f64 {
        let river = &self.joined[k].0;
        if river.trough <= 0.0 || (river.head && long(sub(self.join[k], river.a)) * radius_m < HEAD.min(0.8 * length(river) * radius_m)) {
            return 0.0;
        }
        let least = self.land[k][1..].iter().fold(f64::INFINITY, |m, v| m.min(f64::from(*v)));
        hangs_by(self.trough(k, ice, (bed, area)), river.trough).min(0.5 * (least - UNDER - bed)).max(0.0)
    }
    /// What each child's stream drains, those that run into it too, m²: cells so wide, m.
    fn drained(&self, cell_m: f64) -> [f64; N] {
        let mut area = [cell_m * cell_m; N];
        for k in self.order.into_iter().rev() {
            let to = if self.down[k] >= 0 { self.down[k] } else { self.met[k] };
            if to >= 0 {
                area[to as usize] += area[k];
            }
        }
        area
    }
    /// Whether a child's stream, its bed from `most` down to `base`, m, would run under a volcano, across its side or over a narrow one.
    fn through(&self, k: usize, cut: &Cutter<'_>, (most, base): (f64, f64), cell_m: f64) -> bool {
        let (way, to, at, cones) = (self.ways[k], self.end(k), self.places(k), cut.cones);
        let deep = |i: usize| f64::from(self.land[k][i]) - (most + (base - most) * ASKED[i]) > THROUGH;
        // (Where one stands highest over it, too: a narrow one lies between those places.)
        let under = |(t, up): (f64, f64)| {
            let p = unit(core::array::from_fn(|i| way[i] + t * (to[i] - way[i])));
            up > THROUGH / 2.0 && coarse(cut.map, p).0 + up - cones.rise(p, cut.cell_rad, true) - (most + (base - most) * t) > THROUGH
        };
        cones.narrow(way, to, cell_m)
            || at.iter().any(|p| cones.aslant(*p, (way, to)))
            || cones.over(way, to).is_some_and(under)
            || (0..4).any(|i| deep(i) && cones.rise(at[i], 0.0, false) > THROUGH / 2.0)
    }
    /// Where a child's stream ends.
    fn end(&self, k: usize) -> V3 {
        if self.down[k] >= 0 { self.ways[self.down[k] as usize] } else { self.join[k] }
    }
}

/// A length as streams take it where there are so many mountains: more across them than along them.
fn far(grain: Option<&Across>, mount: f64, v: V3) -> V3 {
    grain.map_or(v, |g| g.stretched(v, GRAIN * smooth(0.05, 0.25, mount)))
}
fn hashed(a: u32) -> f64 {
    f64::from(a.wrapping_mul(0x27d4_eb2f)) / 4_294_967_296.0
}
/// A finer cell's middle, wandered off it by its hash.
pub(super) fn spot_way(size: usize, p: Spot, wander: f64) -> V3 {
    let g = f64::from(Spot::side(size, p.level));
    let w = face_way(p.face as usize, (f64::from(p.i) + 0.5) / g, (f64::from(p.j) + 0.5) / g);
    let id = p.key(size);
    let e1 = unit(cross(if w[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }, w));
    let e2 = cross(w, e1);
    let (r, a, b) = ((2.0 * wander * PI) / 2.0 / g, wandering(id, 1), wandering(id, 2));
    unit(core::array::from_fn(|k| w[k] + r * (a * e1[k] + b * e2[k])))
}

impl Twigs {
    /// How much memory it keeps for the next tile, bytes: its rivers'.
    pub fn held(&self) -> usize {
        self.all.capacity() * size_of::<Chord>() + self.told.capacity() * size_of::<Known>() + self.groups.capacity() * size_of::<Group>()
    }
    /// Begun again for another tile, which shows so many levels of streams.
    pub fn clear(&mut self, most: u32) {
        self.all.clear();
        self.cells.clear();
        self.groups.clear();
        self.feds.clear();
        self.cuts.clear();
        self.parted.clear();
        self.told.clear();
        self.most = most;
    }
    fn cell(&mut self, cut: &Cutter<'_>, p: Spot) -> Range<u32> {
        let c = p.cell(cut.map.size);
        if let Some(r) = self.cells.get(&(c as u32)) {
            return r.clone();
        }
        let from = self.all.len() as u32;
        cut.chords(c, &mut self.all);
        let r = from..self.all.len() as u32;
        self.cells.insert(c as u32, r.clone());
        r
    }
    /// A finer cell's own stream.
    fn own(&mut self, cut: &Cutter<'_>, p: Spot) -> Option<u32> {
        self.group(cut, p.above()).first.map(|f| f + p.child() as u32)
    }
    /// The rivers a cell's children drain to: its first level's cell's, or its own stream and those coming into it. Onto `told`.
    fn rivers(&mut self, cut: &Cutter<'_>, p: Spot) {
        if p.level == 0 {
            for k in self.cell(cut, p) {
                self.told.push((self.all[k as usize], Some(k)));
            }
            return;
        }
        let g = self.group(cut, p.above());
        let Some(first) = g.first else { return };
        let own = p.child();
        let mut put = |k: usize| self.told.push((self.all[first as usize + k], Some(first + k as u32)));
        put(own);
        (0..N).filter(|k| g.down[*k] == own as i8).for_each(put);
    }
    /// A cell's rivers as they are once its finer streams are known: one that begins there, from where it is fed. Onto `told`.
    pub fn fed(&mut self, cut: &Cutter<'_>, p: Spot) {
        let from = self.told.len();
        if p.level == 0 {
            // (Asked over: no longer the very ones its children drain to.)
            for k in self.cell(cut, p) {
                self.told.push((self.all[k as usize], None));
            }
        } else if let Some(k) = self.own(cut, p) {
            self.told.push((self.all[k as usize], Some(k)));
        }
        if p.level >= self.most || !self.told[from..].iter().any(|(k, _)| k.head && k.wide >= NARROWEST) {
            return;
        }
        let begun = self.group(cut, p).fed;
        for (k, known) in self.told[from..].iter_mut().filter(|(k, _)| k.head) {
            if let Some(f) = self.feds[begun.start as usize..begun.end as usize].iter().find(|f| f.from == k.a) {
                (k.a, k.bed_a, k.fed, k.turns[0], *known) = (f.a, f.bed, f.fed, f.turns, None);
            }
        }
    }
    /// Those told since `from`, let go.
    pub fn told(&self, from: usize) -> impl Iterator<Item = &Chord> {
        self.told[from..].iter().map(|k| &k.0)
    }
    /// The finest level of streams the tile shows.
    pub fn most(&self) -> u32 {
        self.most
    }
    pub fn mark(&self) -> usize {
        self.told.len()
    }
    pub fn forget(&mut self, from: usize) {
        self.told.truncate(from);
    }
    /// The greater rivers round a cell, what its children may meet on their way: its first level's, then each level's own streams, down to its own level's, its
    /// neighbours' too; those as wide as a river is told from. Onto `told`.
    fn round(&mut self, cut: &Cutter<'_>, p: Spot) {
        let size = cut.map.size;
        let from = self.told.len();
        for level in 0..=p.level {
            let by = SUB.pow(p.level - level);
            let all = Spot { level, face: p.face, i: p.i / by, j: p.j / by }.round(size);
            for n in (0..all.len()).filter(|n| !all[..*n].contains(&all[*n])) {
                let at = all[n];
                // (Its own level's as they would be alone: where they are fed hangs on these very streams.)
                if level < p.level {
                    self.fed(cut, at);
                } else if level == 0 {
                    for k in self.cell(cut, at) {
                        self.told.push((self.all[k as usize], None));
                    }
                } else if let Some(k) = self.own(cut, at) {
                    self.told.push((self.all[k as usize], Some(k)));
                }
            }
        }
        let mut to = from;
        for k in from..self.told.len() {
            if self.told[k].0.wide >= NARROWEST {
                self.told[to] = self.told[k];
                to += 1;
            }
        }
        self.told.truncate(to);
    }

    /// The streams of a cell's children, a level finer: each child's water goes to the one round it nearer its parent's rivers, or straight to them; what each
    /// drains added down; each one's bed from where it joins up by the rivers' law.
    fn group(&mut self, cut: &Cutter<'_>, parent: Spot) -> Group {
        let key = parent.key(cut.map.size);
        if let Some(g) = self.groups.get(&key) {
            return g.clone();
        }
        let from = self.told.len();
        self.rivers(cut, parent);
        let rivers = self.told.len();
        let mut g = Group { first: None, down: [-1; N], fed: 0..0 };
        if rivers > from {
            self.round(cut, parent);
            let mut c = self.children(cut, parent, from..rivers, rivers..self.told.len());
            c.meet(&self.told[rivers..]);
            if cut.ours {
                c.crossed(&cut.bare());
            }
            g = self.lay(cut, parent, c, (from..rivers, self.told.len()));
        }
        self.told.truncate(from);
        self.groups.insert(key, g.clone());
        g
    }
    /// Where each child's stream would join its parent's rivers, and which way its water goes. In a world's own land one near its parent's edge joins a river
    /// over it that is nearer (of the `greater` round it): its divides lie half way between its rivers, never along the edges of cells.
    fn children(&self, cut: &Cutter<'_>, parent: Spot, rivers: Range<usize>, greater: Range<usize>) -> Children {
        let size = cut.map.size;
        let cell_m = ((PI / 2.0) * cut.radius_m) / f64::from(Spot::side(size, parent.level + 1));
        let none = (Chord::default(), None);
        // (In a world's own mountains its streams go along them, wherever that is down too.)
        let grain = cut.ours.then(|| cut.plan.grain.get(parent.cell(size))).flatten();
        let mut c = Children {
            ways: [[0.0; 3]; N],
            pot: [0.0; N],
            joined: [none; N],
            join: [[0.0; 3]; N],
            join_bed: [0.0; N],
            ground: [0.0; N],
            mount: [0.0; N],
            down: [-1; N],
            met: [-1; N],
            along: [0.0; N],
            order: core::array::from_fn(|k| k),
            near: [true; N],
            may: [u16::MAX; N],
            land: [[0.0; 4]; N],
            rise: [0.0; N],
        };
        for k in 0..N {
            let p = Spot { level: parent.level + 1, face: parent.face, i: parent.i * SUB + k as u32 % SUB, j: parent.j * SUB + k as u32 / SUB };
            let w = spot_way(size, p, if cut.ours { WANDERS } else { WANDER });
            let (mut best, mut at) = (f64::INFINITY, w);
            let round = if cut.ours { greater.clone() } else { 0..0 };
            (c.ground[k], c.mount[k]) = coarse(cut.map, w);
            if cut.ours && !cut.cones.near(w).is_empty() {
                // (Its map holds the great ones alone, spread over its cells.)
                c.rise[k] = cut.cones.rise(w, 0.0, false);
                c.ground[k] += c.rise[k] - cut.cones.rise(w, cut.cell_rad, true);
            }
            let mount = c.mount[k];
            let far = |v: V3| far(grain, mount, v);
            for (r, own) in self.told[rivers.clone()].iter().map(|r| (r, true)).chain(self.told[round].iter().map(|r| (r, false))) {
                let (ab, off) = (far(sub(r.0.b, r.0.a)), far(sub(w, r.0.a)));
                let len2 = dot(ab, ab);
                let t = if len2 > 0.0 { (dot(off, ab) / len2).max(0.0).min(1.0) } else { 0.0 };
                let q: V3 = core::array::from_fn(|i| r.0.a[i] + t * (r.0.b[i] - r.0.a[i]));
                let off = long(core::array::from_fn::<f64, 3, _>(|i| off[i] - t * ab[i]));
                if off < best - if own { 0.0 } else { OVER[0] * cell_m / cut.radius_m } && (own || off * cut.radius_m < OVER[1] * cell_m) {
                    (best, at, c.join_bed[k], c.joined[k]) = (off, unit(q), r.0.bed_a + (r.0.bed_b - r.0.bed_a) * t, *r);
                }
            }
            c.pot[k] = best * cut.radius_m + 0.6 * cell_m * (hashed(p.key(size) % 0x7fff_ffff) - 0.5) + CLIMB * c.rise[k];
            (c.ways[k], c.join[k], c.near[k]) = (w, at, !cut.ours || p.tells(size, at, way_face(at)));
        }
        if cut.ours {
            let at = c.ways.map(way_face);
            for k in 0..N {
                let p = Spot { level: parent.level + 1, face: parent.face, i: parent.i * SUB + k as u32 % SUB, j: parent.j * SUB + k as u32 / SUB };
                c.may[k] = (0..N).filter(|m| *m != k && p.tells(size, c.ways[*m], at[*m])).fold(0, |all, m| all | 1 << m);
            }
            c.shortened();
        }
        c.fall(parent.key(size), cell_m, (grain, cut.ours.then_some(cut.cones)));
        c
    }

    /// Their beds, their widths and which river each is.
    fn lay(&mut self, cut: &Cutter<'_>, parent: Spot, mut c: Children, (rivers, round): (Range<usize>, usize)) -> Group {
        let size = cut.map.size;
        let level = parent.level + 1;
        let cell_m = ((PI / 2.0) * cut.radius_m) / f64::from(Spot::side(size, level));
        let cell = parent.cell(size);
        let runoff = f64::from(cut.plan.water.runoff[cell]);
        let pattern = match cut.plan.shapes.pattern[cell] {
            // (Too small to show a meander: a meandering river's streams run straight.)
            2 => 1,
            p => p,
        };
        let step = f64::from(cut.plan.marks.step[cell]).max(0.0);
        let young = cut.plan.ground.land.young;
        let area = c.drained(cell_m);
        let main = mains(&c.down, &area);
        // (Which river's trough each hangs over, with all that runs into it: that one's wall is no land it must lie under.)
        let (mut bed, mut owns, mut over, ice) = ([0.0; N], [Chord::default(); N], [0; N], cut.plan.valleys.ice[cell]);
        for (n, k) in c.order.into_iter().enumerate() {
            let (d, m) = (usize::try_from(c.down[k]).ok(), usize::try_from(c.met[k]).ok());
            let (way, to) = (c.ways[k], c.end(k));
            // (What it runs into: the one that goes on where two meet, the one it met on its way, its parent's.)
            let other = d.or(m).map_or(c.joined[k].0, |o| owns[o]);
            let base = match (d, m) {
                (Some(d), _) => bed[d],
                (None, Some(_)) => other.bed_a + (other.bed_b - other.bed_a) * c.along[k],
                _ => c.join_bed[k],
            };
            let hang = if cut.ours && d.is_none() && m.is_none() { c.hangs(k, ice, (base, area[k]), cut.radius_m) } else { 0.0 };
            over[k] = match d.or(m) {
                Some(o) => over[o],
                None if hang > 0.0 => other.stem,
                None => c.past_brink(k, &self.told[rivers.start..round], cut.radius_m),
            };
            let base = base + hang;
            let (steep, down) = (steady(c.mount[k], young, area[k]), long(sub(to, way)) * cut.radius_m);
            let ours = cut.ours.then(|| c.ground[k] + summit_over(c.mount[k], c.ground[k], way, cut.radius_m / 1000.0));
            let ridge = c.ground[k] + ridge_over(c.mount[k], c.ground[k]);
            // (Never over the land it crosses, all along; where that lies far under what it runs into, no water: nor in those that run into it.)
            let (most, low) = if cut.ours {
                // (As the valleys of the rivers round it leave it, those of its own level laid already too.)
                let hangs_over = over[k];
                let laid = || self.told[rivers.start..round].iter().map(|r| &r.0).chain(c.order[..n].iter().map(|o| &owns[*o])).filter(|r| hangs_over == 0 || r.stem != hangs_over);
                let cuts = c.places(k).map(|p| beside::left_by(p, cut.radius_m, laid()));
                (0..4).for_each(|i| c.land[k][i] = c.land[k][i].min(cuts[i] as f32));
                c.lets(k, base)
            } else {
                (f64::INFINITY, 0.0)
            };
            // (Nor under a volcano, nor across its side, on a wall of its own (world 114, 39.19 N 137.89 W): one that would is none. Its water runs straight down.)
            let hung = low > HUNG || (cut.ours && (other.wide <= 0.0 || c.through(k, cut, (most, base), cell_m)));
            bed[k] = match ours {
                Some(summit) => bed_under(summit, c.mount[k], level as usize, (base, down, steep)),
                None => base.max(ridge.min((base + steep * down).max(ridge - relief_of(c.mount[k]) / f64::from(1 << level)))),
            }
            .min(most);
            if c.rise[k] > 0.0 {
                // (Down a volcano's side a gully, however steep: it has cut no valley there. Where the old ice came down it, one its ice lies in: in a gully alone it stood out of it as a
                // slab with walls of its own.)
                let gully = gully_of(c.trough(k, ice, (most - GULLY, area[k])));
                bed[k] += smooth(50.0, 400.0, c.rise[k]) * (most - gully - bed[k]).max(0.0);
            }
            let trough = c.trough(k, ice, (0.5 * (bed[k] + base), area[k]));
            let side = match ours {
                Some(_) if level < self.most => side_of(c.mount[k], trough > 0.0),
                Some(summit) => wall_of(summit, c.mount[k], bed[k].min(base), cell_m),
                None => sides_for(side_of(c.mount[k], false), ridge, bed[k].min(base), cell_m),
            };
            let goes_on = d.filter(|d| main[*d] == Some(k));
            let before = d.and_then(|d| main[d]).map_or(other.a, |m| c.ways[m]);
            let spot = Spot { level, face: parent.face, i: parent.i * SUB + k as u32 % SUB, j: parent.j * SUB + k as u32 / SUB };
            owns[k] = Chord {
                a: way,
                b: to,
                bed_a: bed[k],
                bed_b: base,
                side,
                trough,
                reach: if cut.ours { NEXT } else { REACH } * cell_m,
                wide: if hung { 0.0 } else { width_of((runoff * area[k]) / YEAR) / 2.0 },
                pattern,
                step,
                stem: goes_on.map_or_else(|| if cut.ours { spot.number(0) } else { river_number(spot.key(size)) }, |d| owns[d].stem),
                into: if goes_on.is_some() { 0 } else { other.stem },
                left: goes_on.is_some() || left_of_bend(before, to, other.b, way),
                last: goes_on.is_none(),
                // (On from where it comes to the other, down that one.)
                far: other.far + (1.0 - beside::nearest(&other, to)) * length(&other) * cut.radius_m,
                ..Chord::default()
            };
        }
        turned(&mut owns, &c.down, &main);
        let fed = self.feed(cut, &c, &mut owns, parent, rivers);
        for k in 0..N {
            // (Those nothing runs into, or nothing as wide as a river is told from: where they begin.)
            owns[k].head = !(0..N).any(|u| c.down[u] == k as i8 && owns[u].wide >= NARROWEST);
        }
        let first = self.all.len() as u32;
        self.all.extend(owns);
        Group { first: Some(first), down: c.down, fed }
    }
    /// A river of its parent's that begins here, fed at its source by one of these, is that one going on: the first that runs into it, the greatest where several
    /// do. From there it has at least as much of its width as any of them brings before it is whole.
    fn feed(&mut self, cut: &Cutter<'_>, c: &Children, owns: &mut [Chord; N], parent: Spot, rivers: Range<usize>) -> Range<u32> {
        let begun = self.feds.len() as u32;
        for (n, (source, known)) in self.told[rivers].iter().enumerate() {
            // (Of a finer cell its own stream alone: those coming into it begin in theirs.)
            if !source.head || source.wide < NARROWEST || (parent.level > 0 && n > 0) {
                continue;
            }
            let reach = HEAD.min(0.8 * (length(source) * cut.radius_m));
            let at = |k: usize, owns: &[Chord; N]| long(sub(owns[k].b, source.a)) * cut.radius_m;
            let feeds = |k: &usize, owns: &[Chord; N]| {
                let joins = c.joined[*k].1 == *known && c.down[*k] < 0 && c.met[*k] < 0;
                owns[*k].last && joins && owns[*k].wide >= NARROWEST && at(*k, owns) < reach
            };
            let nearest = c.order.iter().filter(|k| feeds(k, owns)).fold(f64::INFINITY, |m, k| m.min(at(*k, owns)));
            if nearest.is_infinite() {
                continue;
            }
            let widest = c.order.iter().filter(|k| feeds(k, owns)).fold(f64::NEG_INFINITY, |m, k| m.max(owns[*k].wide));
            let heads: [bool; N] = core::array::from_fn(|k| feeds(&k, owns) && at(k, owns) < nearest + 1.0);
            let greater = |best: Option<usize>, k: &usize| if best.is_none_or(|b| owns[*k].wide > owns[b].wide) { Some(*k) } else { best };
            let Some(upper) = c.order.iter().filter(|k| heads[**k]).fold(None, greater) else { continue };
            let was = owns[upper].stem;
            for k in owns.iter_mut() {
                k.stem = if k.stem == was { source.stem } else { k.stem };
                k.into = if k.into == was { source.stem } else { k.into };
            }
            for k in (0..N).filter(|k| heads[*k] && *k != upper) {
                owns[k].left = left_of_bend(owns[upper].a, owns[upper].b, source.b, owns[k].a);
            }
            (owns[upper].into, owns[upper].left, owns[upper].last) = (0, true, false);
            let fed = sums::round((31.0 * widest) / source.wide).max(1.0).min(31.0) / 31.0;
            let turns = outer(owns[upper].a, owns[upper].b, source.b);
            owns[upper].turns[1] = turns;
            for k in (0..N).filter(|k| heads[*k]) {
                owns[k].goes = owns[k].under(turns, (source.b, source.bed_b));
            }
            self.feds.push(Fed { from: source.a, a: owns[upper].b, bed: owns[upper].bed_b, fed, turns });
        }
        begun..self.feds.len() as u32
    }
}

/// Which river each is: the greatest of those that meet goes on.
fn mains(down: &[i8; N], area: &[f64; N]) -> [Option<usize>; N] {
    let mut main = [None; N];
    for k in (0..N).filter(|k| down[*k] >= 0) {
        let d = down[k] as usize;
        if main[d].is_none_or(|m: usize| area[k] > area[m]) {
            main[d] = Some(k);
        }
    }
    main
}
/// The corners of a cell's streams: where the one that goes on (`main`, of each) turns back into the next, its outer side; the others that come to it there from out there go on under it.
fn turned(owns: &mut [Chord; N], down: &[i8; N], main: &[Option<usize>; N]) {
    for (d, k) in main.iter().enumerate().filter_map(|(d, k)| k.map(|k| (d, k))) {
        let turns = outer(owns[k].a, owns[d].a, owns[d].b);
        (owns[k].turns[1], owns[d].turns[0]) = (turns, turns);
        for u in (0..N).filter(|u| down[*u] == d as i8) {
            owns[u].goes = owns[u].under(turns, (owns[d].b, owns[d].bed_b));
        }
    }
}

impl Children {
    /// None left to join a river too far off for its own cell to tell of all the way (`near`): it goes by its neighbours to one that may, each raised over the one it goes to.
    /// (Such a stream ended in nothing, in a gorge of its own.)
    fn shortened(&mut self) {
        let (n, near) = (SUB as i32, self.near);
        if near.iter().all(|n| *n) || !near.iter().any(|n| *n) {
            return;
        }
        let mut to: [f64; N] = core::array::from_fn(|k| if near[k] { self.pot[k] } else { f64::INFINITY });
        let mut done = [false; N];
        for _ in 0..N {
            let Some(k) = (0..N).filter(|k| !done[*k]).min_by(|a, b| to[*a].total_cmp(&to[*b])) else { break };
            done[k] = true;
            for (da, db) in ROUND {
                let (x, y) = (k as i32 % n + da, k as i32 / n + db);
                let m = (y * n + x) as usize;
                if (0..n).contains(&x) && (0..n).contains(&y) && self.may[m] >> k & 1 == 1 {
                    to[m] = to[m].min(self.pot[m].max(to[k] + 1.0));
                }
            }
        }
        self.pot = to;
    }
    /// Where each child's water goes: to the neighbour that pulls it most nearer its parent's rivers, or straight to them.
    fn fall(&mut self, parent: u32, cell_m: f64, (grain, cones): (Option<&Across>, Option<&Cones>)) {
        let (n, pot) = (SUB as i32, self.pot);
        for k in 0..N {
            let mut most = 0.0;
            for (da, db) in ROUND {
                let (x, y) = (k as i32 % n + da, k as i32 / n + db);
                if x < 0 || y < 0 || x >= n || y >= n {
                    continue;
                }
                let m = (y * n + x) as usize;
                if pot[m] >= pot[k] || self.may[k] >> m & 1 == 0 {
                    continue;
                }
                // (Not through a volcano that stands between them.)
                if cones.and_then(|c| c.over(self.ways[k], self.ways[m])).is_some_and(|(_, up)| up > self.rise[k].max(self.rise[m]) + THROUGH / 2.0) {
                    continue;
                }
                let hash = (k as u32 + 1).wrapping_mul(0x85eb_ca6b) ^ (m as u32 + 1).wrapping_mul(0xc2b2_ae35) ^ parent;
                // (How far off it is, in cells: as its mountains lie, where they do.)
                let away = long([f64::from(da), f64::from(db)]);
                let away = grain.map_or(away, |_| {
                    let to = sub(self.ways[m], self.ways[k]);
                    away * long(far(grain, self.mount[k], to)) / long(to)
                });
                let pull = ((pot[k] - pot[m]) / away) * (ASIDE + hashed(hash));
                if pull > most {
                    (most, self.down[k]) = (pull, m as i8);
                }
            }
            // (Its parent's river is nearer than any of them: it joins it.)
            if self.down[k] >= 0 && self.near[k] && pot[k] - 0.6 * cell_m < 0.0 {
                self.down[k] = -1;
            }
        }
        self.order.sort_unstable_by(|x, y| (pot[*x] + 0.0).total_cmp(&(pot[*y] + 0.0)).then(x.cmp(y)));
    }
    /// None over another river: the first it meets on its way, a greater one or one of these already laid, it joins there.
    fn meet(&mut self, greater: &[Known]) {
        for o in 0..N {
            let k = self.order[o];
            let (a, b) = (self.ways[k], self.end(k));
            let (mut first, mut by, mut at) = (1.0 - 1e-6, None, 0.0);
            for (n, r) in greater.iter().enumerate() {
                if let Some(x) = crossing(a, b, r.0.a, r.0.b).filter(|x| x.0 < first) {
                    (first, by, at) = (x.0, Some(Err(n)), x.1);
                }
            }
            for m in self.order[..o].iter().copied().filter(|m| *m as i8 != self.down[k]) {
                if let Some(x) = crossing(a, b, self.ways[m], self.end(m)).filter(|x| x.0 < first) {
                    (first, by, at) = (x.0, Some(Ok(m)), x.1);
                }
            }
            let Some(by) = by else { continue };
            self.down[k] = -1;
            self.join[k] = unit(core::array::from_fn(|i| a[i] + first * (b[i] - a[i])));
            match by {
                Ok(m) => (self.met[k], self.along[k]) = (m as i8, at),
                Err(n) => {
                    let r = greater[n];
                    (self.joined[k], self.join_bed[k]) = (r, r.0.bed_a + (r.0.bed_b - r.0.bed_a) * at);
                }
            }
        }
    }
}
