//! The trees standing near an eye, tile by tile, by the processor's own rules: those drawn by their corners, and what one bumps into. Each as its rule
//! leaves it, read apart: where it is, how big, which of the pool, how its ground lies.
use std::f64::consts::PI;

use crate::grown::Grower;
use crate::given::{Frame, Lattices};
use crate::kept::{Had, had, kept};
use crate::map::ways::V3;
use crate::moment::Chart;
use crate::patch::around::Around;
use crate::patch::stand::Cell;
use crate::patch::trees::{BLOCK, TILE, Tile, What};
use crate::tiles::TileKey;
use crate::worlds::{Ground, Placed};

/// A tree's ages, as the pool has them: which of the pool it is is its kind times this and its age.
pub const AGES: usize = 7;
/// Sizes are kept in steps of so much; a climb in steps of one over so many, level at so much.
const SIZE_STEP: f64 = 0.01;
const CLIMB: (f64, f64) = (64.0, 128.0);
/// How many tiles are kept: those round the eye, and a few it has just left.
pub const KEPT: usize = 40;

/// What a gate keeps clear, m from it (x to its right, z towards who faces it): its ring's room, its DHD's (and where it stands), where the kawoosh comes
/// out (as wide and as long as the owner's numbers make it at the most: today's `lib/vortex.ts` `roomiest`, 2026-12-20) and so much more all round, the
/// jumper parked by it (its place, its half width, its nose's and its ramp's length, its margins at its sides and behind its ramp).
const GATE_ROOM: f64 = 3.6;
const DHD: ([f64; 2], f64) = ([-4.1, 4.6], 1.5);
const KAWOOSH: [f64; 3] = [3.6, 7.760_165_960_620_447, 2.0];
const SHIP: ([f64; 2], [f64; 3], [f64; 2]) = ([11.0, 2.0], [1.81, 4.56, 6.98], [1.0, 2.0]);
/// The Tel'tak landed on its left (`sim::craft::teltak`, its `spot`): its place, half its width, its nose's length and its tail's, its margins all round and before its hatch.
pub const TELTAK: ([f64; 2], [f64; 3], [f64; 2]) = ([-18.0, 2.0], [7.7, 11.9, 11.2], [1.0, 3.5]);
/// How wide a crown stands for at each age, against the grown's; how far it reaches as trees stand, of how far it does; the widest it may stand for, m.
const CROWN_AT: [f64; AGES] = [0.36, 0.64, 1.0, 1.32, 1.7, 0.3, 1.0];
const CROWN_OF: f64 = 0.87;
const WIDEST: f64 = 11.0;
/// How thick a trunk is at its foot at each age, against the grown's (today's `treePlaces.ts` `FOOT_AT`).
const FOOT_AT: [f64; AGES] = [0.31, 0.6, 1.0, 1.6, 2.8, 1.0, 2.8];

/// How thick the trunk of one of the pool is at its foot, m in its model's own size (its radius: today's `footOfTree`): its world's own species' of its
/// kind (`feet`, by kind: `numbers::trees::WorldTrees::foot`), else the kind's by hand, at its age.
pub fn trunk_of(feet: &[f32], tree: usize) -> f64 {
    let kind = tree / AGES;
    let own = feet.get(kind).map_or(0.0, |f| f64::from(*f));
    let by_hand = crate::numbers::kinds::TRUNK.get(kind).copied().unwrap_or(0.0);
    (if own > 0.0 { own } else { by_hand }) * FOOT_AT[tree % AGES]
}
/// A tile's patches, so many cells a side (today's `PATCH`), and how many of them a tile has.
pub const PATCH: i32 = 16;
pub const PATCHES: usize = ((TILE / PATCH) * (TILE / PATCH)) as usize;
/// Its ground is read every so many cells for what it hides (`Woods::lows`).
const LOW_STEP: i32 = 8;

/// Whether something reaching so far round it would stand in front of the gate, where the kawoosh comes out, or within its margin.
fn before(x: f64, z: f64, room: f64) -> bool {
    x.abs() < KAWOOSH[0] + KAWOOSH[2] + room && z > -room && z < KAWOOSH[1] + KAWOOSH[2] + room
}
/// Whether a tree whose crown reaches so far keeps clear of the gate: half its crown over the edges of what stands there, none of it in front of the gate.
fn clear_of_gate(x: f64, z: f64, reach: f64) -> bool {
    clear_by(x, z, 0.5 * reach) && !before(x, z, reach)
}
/// Whether something so wide (its room, m) x and z m from the gate keeps clear of it, of the DHD, of where the kawoosh comes out, of the jumper
/// parked by it and of the Tel'tak landed there: what lies among the trees.
pub(crate) fn clear_by(x: f64, z: f64, room: f64) -> bool {
    let (ship, [half, nose, ramp], [side, behind]) = SHIP;
    let on_ship = (x - ship[0]).abs() < half + side + room && z > ship[1] - nose - side - room && z < ship[1] + ramp + behind + room;
    let (teltak, [wing, bow, tail], [round, hatch]) = TELTAK;
    let on_teltak = x > teltak[0] - wing - round - room && x < teltak[0] + wing + hatch + room && z > teltak[1] - bow - round - room && z < teltak[1] + tail + round + room;
    let off = |a: f64, b: f64| (a * a + b * b).sqrt();
    off(x, z) > GATE_ROOM + room && off(x - DHD.0[0], z - DHD.0[1]) > DHD.1 + room && !before(x, z, room) && !on_ship && !on_teltak
}

/// A tree standing: its first number (its place in its block, what its chances are drawn from); where it is among its face's cells; its foot over the gate's
/// ground, m; its size, its model's times this; which of the pool; whether it keeps the south's seasons; how its ground climbs along its face's two ways, m a
/// metre; its turn, radians, and how light it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub place: u32,
    pub face: usize,
    pub cell: [f64; 2],
    pub foot: f64,
    pub size: f64,
    pub tree: usize,
    pub south: bool,
    pub climb: [f64; 2],
    pub turn: f64,
    pub light: f64,
    /// A chance of its own, 0 to 1; how thick its wood is round it, 0 to 1.
    pub chance: f64,
    pub thick: f64,
    /// How full its wood is there, of eight.
    pub grove: u8,
    /// How far its winter is too cold for what climbs its kind, of three: so much less of it there (world/rules/creepPlaces.wgsl `climbCold_`).
    pub cold: u8,
    /// From which season on snow lies where it stands, of fifteen: 0 never, 15 all year (world/rules/creepPlaces.wgsl `snowTold_`).
    pub snow: u8,
}
/// One of a tree's own draws, by its first number (today's `drawOf`).
pub fn draw_of(h: u32, k: u32) -> u32 {
    let mut v = h.wrapping_add(k.wrapping_mul(0x9e37_79b9));
    v = (v ^ (v >> 16)).wrapping_mul(0x85eb_ca6b);
    v = (v ^ (v >> 13)).wrapping_mul(0xc2b2_ae35);
    v ^ (v >> 16)
}
/// Which of sixteen looks a tree has, by its cell (one tree at most stands in each, 5.6 m across): one never comes back within the three cells beside it, over
/// tiles and blocks alike, so that no two neighbours are one tree twice (docs/seeded-trees-plan/11-no-two-neighbours-alike.md). Its first two bits are
/// another's than any of the eight cells' round it.
pub fn look_of([i, j]: [f64; 2]) -> u32 {
    let [i, j] = [i, j].map(|v| v.floor() as i64);
    (((i + 2 * j) & 3) + 4 * (j & 3)) as u32
}
/// How much broader and taller than its model a tree of each look stands, by eye (draw/shaders/shaped.wgsl `SHAPES_`, the same); the most any does.
pub const SHAPES: [[f64; 2]; 16] = [
    [1.0, 1.0], [1.08, 0.94], [0.93, 1.06], [1.04, 1.08],
    [0.96, 0.92], [1.1, 1.0], [0.9, 1.0], [1.0, 1.1],
    [1.06, 1.04], [0.94, 0.97], [1.02, 0.9], [0.97, 1.12],
    [1.12, 0.96], [0.92, 1.09], [1.0, 0.95], [1.05, 1.02],
];
pub const SHAPED: f64 = 1.12;
/// How a tree of a look is turned, radians, by a share of its own: into its look's quarter of the way round, clear of the next one's.
fn turned(look: u32, share: f64) -> f64 {
    (f64::from(look & 3) + 0.15 + 0.7 * share) * PI / 2.0
}
impl Standing {
    pub fn of(c: &Cell, t: Tile) -> Standing {
        let across = |w: u32, tile: i32| (f64::from(tile.div_euclid(BLOCK / TILE)) + ((f64::from(w) + 0.5) / 32768.0 - 1.0 + 1.0) / 2.0) * f64::from(BLOCK);
        let h = draw_of(c.x, 1);
        let climb = |b: u32| (f64::from(b & 255) - CLIMB.1) / CLIMB.0;
        let cell = [across(c.x & 65535, t.i), across(c.x >> 16, t.j)];
        Standing {
            place: c.x,
            face: t.face,
            cell,
            foot: f64::from(f32::from_bits(c.y)),
            size: f64::from(c.z & 127) * SIZE_STEP,
            tree: ((c.z >> 7) & 511) as usize,
            south: (c.z >> 19) & 1 == 1,
            climb: [climb(c.w >> 8), climb(c.w >> 16)],
            turn: turned(look_of(cell), f64::from(h & 1023) / 1024.0),
            light: 0.82 + 0.34 * f64::from((h >> 10) & 1023) / 1023.0,
            chance: f64::from(h >> 20) / 4096.0,
            thick: f64::from(c.w >> 24) / 255.0,
            grove: ((c.z >> 16) & 7) as u8,
            cold: ((c.w >> 4) & 3) as u8,
            snow: (((c.w >> 6) & 3) << 2 | ((c.w >> 24) & 3)) as u8,
        }
    }
    /// Its look: the dead as their models were made (what lies goes by which way its model does).
    fn look(&self) -> u32 {
        if self.tree % AGES >= 5 { 0 } else { look_of(self.cell) }
    }
    /// Its turn as the card is told it: its look by so many whole turns more, which turn it no further (draw/shaders/shaped.wgsl), and how cold it stands by so many
    /// times sixteen (draw/shaders/climbers.wgsl `climbNot_`), its snow by so many times sixty-four (draw/shaders/snowed.wgsl).
    pub fn told(&self) -> f64 {
        self.turn + 2.0 * PI * f64::from(self.look() + 16 * u32::from(self.cold) + 64 * u32::from(self.snow))
    }
    /// What a place in its model's frame is times as it stands, before it is turned: across it, up it; under 0 along its x, every other look's mirror image.
    pub fn shape(&self) -> [f64; 3] {
        let look = self.look();
        let [broad, tall] = SHAPES[look as usize];
        [if (look ^ (look >> 2)) & 1 == 1 { -broad } else { broad }, tall, broad]
    }
    /// Where a place in its model's frame is as it stands, from its foot, m.
    pub fn stood(&self, p: [f64; 3]) -> [f64; 3] {
        let ([x, y, z], (s, c)) = (core::array::from_fn(|k| p[k] * self.shape()[k] * self.size), self.turn.sin_cos());
        [x * c - z * s, y, x * s + z * c]
    }
    /// The way to it from its world's middle, the gate's land's frame.
    pub fn way(&self, p: &Placed) -> V3 {
        p.globe.from_map(p.lattice.way(self.face, self.cell[0], self.cell[1]))
    }
    /// Where it is on a chart, m, and how its ground slopes along the chart's x and z there, m a metre.
    pub fn on(&self, p: &Placed, chart: &Chart) -> ([f64; 2], [f64; 2]) {
        let r = p.globe.radius;
        let flat = |i: f64, j: f64| chart.flat(p.globe.from_map(p.lattice.way(self.face, i, j)), r);
        let [i, j] = self.cell;
        let at = flat(i, j);
        // (Its face's two ways as they lie on the chart there, each a unit long.)
        let along = |to: [f64; 2]| {
            let d = [to[0] - at[0], to[1] - at[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
            [d[0] / l, d[1] / l]
        };
        let ([sx, sz], [tx, tz]) = (along(flat(i + 1.0, j)), along(flat(i, j + 1.0)));
        let k = 1.0 / (sx * tz - sz * tx);
        let [a, b] = self.climb;
        (at, [(a * tz - b * sz) * k, (b * sx - a * tx) * k])
    }
}

/// The slope a tree that lies is laid by (today's `trees/lay.ts` `leanOn`, its numbers): `g` its foot's, m a metre along x and z; its foot at `at`
/// on the chart, its wood reaching `end` from it; `high`, the ground's height at a place of the chart. Along its trunk it rests on its two ends, or
/// on a hump between them (more than 0.1 m over the line between); across it, its foot's slope. None where the ground is not known there.
pub fn lean_on(mut high: impl FnMut(f64, f64) -> Option<f64>, g: [f64; 2], [x, z]: [f64; 2], end: [f64; 2]) -> Option<[f64; 2]> {
    let far = end[0].hypot(end[1]);
    if far < 0.5 {
        return Some(g);
    }
    let d = [end[0] / far, end[1] / far];
    let foot = high(x, z)?;
    let up = (high(x + end[0], z + end[1])? - foot) / far;
    let hump = high(x + end[0] / 2.0, z + end[1] / 2.0)? - foot - up * far / 2.0;
    let along = up + 2.0 * (hump - 0.1).max(0.0) / far - (g[0] * d[0] + g[1] * d[1]);
    Some([g[0] + d[0] * along, g[1] + d[1] * along])
}

/// How far a tree stands from what is open of a cave, m.
const TRUNK: f64 = 0.8;
/// What a tile's cells are kept as.
fn kept_as(t: Tile) -> String {
    format!("trees-{}-{}-{}", t.face, t.i, t.j)
}
/// The trees of the tiles round an eye, kept as the eye goes.
pub struct Woods {
    grower: Grower,
    cells: Vec<Cell>,
    held: Vec<(Tile, Vec<Standing>)>,
    /// The tiles asked for last.
    near: Vec<Tile>,
    /// How far each kind's crown reaches as its trees stand on this world, m: what its gate keeps off goes by it. None: not asked yet.
    crowns: Option<Vec<f64>>,
}
impl Default for Woods {
    fn default() -> Woods {
        Woods { grower: Grower::default(), cells: Vec::new(), held: Vec::with_capacity(KEPT + 1), near: Vec::with_capacity(4 * KEPT), crowns: None }
    }
}
impl Woods {
    /// Another world's forgotten.
    pub fn clear(&mut self) {
        self.held.clear();
        self.near.clear();
        self.crowns = None;
    }
    /// The tiles within `reach` m of the way `d` (the gate's land's frame): so many of those not there yet made (a tile is some 15 ms of one thread).
    /// True: all are there.
    pub fn hold(&mut self, p: &Placed, d: V3, reach: f64, most: usize) -> bool {
        let mut near = std::mem::take(&mut self.near);
        Woods::round(p, d, reach, &mut near);
        self.near = near;
        let mut made = 0;
        for k in 0..self.near.len() {
            let t = self.near[k];
            if self.held.iter().any(|h| h.0 == t) {
                continue;
            }
            if made == most {
                return false;
            }
            made += 1;
            let trees = self.made(p, t);
            self.put(t, trees);
        }
        true
    }
    /// The tiles within `reach` m of the way `d` listed, and the nearest of them not held yet: for whoever has it made elsewhere (`tile`), then held
    /// (`put`), so that a beat makes none itself.
    pub fn wants(&mut self, p: &Placed, d: V3, reach: f64) -> Option<Tile> {
        let mut near = std::mem::take(&mut self.near);
        Woods::round(p, d, reach, &mut near);
        self.near = near;
        self.near.iter().copied().find(|t| !self.held.iter().any(|h| h.0 == *t))
    }
    /// A tile's trees, made elsewhere, held from now on: one no longer asked for let go once too many are kept.
    pub fn put(&mut self, t: Tile, trees: Vec<Standing>) {
        if self.held.iter().any(|h| h.0 == t) {
            return;
        }
        if self.held.len() >= KEPT {
            let near = &self.near;
            if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                self.held.swap_remove(old);
            }
        }
        self.held.push((t, trees));
    }
    /// One tile's trees, whoever asks: for a thread of its own.
    pub fn tile(&mut self, p: &Placed, t: Tile) -> Vec<Standing> {
        self.made(p, t)
    }
    /// The same of one already made, as it was kept. None: it is to be made, its numbers told (`told`), for what would grow there to be worked out by the card
    /// (`tile_of`).
    pub fn tile_or_told(&mut self, p: &Placed, t: Tile) -> Option<Vec<Standing>> {
        match had(p.kept.get(), (0, &kept_as(t)), &mut self.cells) {
            Had::Whole => Some(self.stand(p, t)),
            Had::Doubted => Some(self.made(p, t)),
            Had::Nothing => {
                self.grower.tell(p, t);
                None
            }
        }
    }
    /// The numbers of the tile told last, and the land's squares it reads.
    pub fn told(&self) -> (&Frame, &Lattices, &[TileKey]) {
        self.grower.told()
    }
    /// A tile's trees by what the card found would grow there. Never kept: the processor's own are, to the bit, and the two differ by the last of them.
    pub fn tile_of(&mut self, p: &Placed, t: Tile, grown: &[Cell]) -> Vec<Standing> {
        if self.grower.make_of(p, t, grown, &mut self.cells) { self.stand(p, t) } else { Vec::new() }
    }
    /// The tiles within `reach` of a place, the nearest first.
    pub fn round(p: &Placed, d: V3, reach: f64, near: &mut Vec<Tile>) {
        Around::of(p, d, reach, What::Trees).list(near);
    }
    /// The ground's lowest under each of a tile's patches (`PATCHES`, the first row first), m over the gate's ground: what hides what is behind it
    /// (`sim::skyline`). Read every `LOW_STEP` cells, each patch lowered by half the steepest step between two readings next to each other in it, as the
    /// ground may dip between them. None: its squares are not there.
    pub fn lows(&mut self, p: &Placed, t: Tile) -> Option<[f64; PATCHES]> {
        const N: usize = (TILE / LOW_STEP) as usize + 1;
        let squares = self.grower.squares(p, t);
        let middle = |v: i32| (f64::from(v) + 0.5) * f64::from(TILE);
        let d = p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j)));
        let mut bed = [[0.0; N]; N];
        let read = Ground::lent(p, |ground| {
            let there = ground.hold(p, d, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1));
            for (b, row) in bed.iter_mut().enumerate().filter(|_| there) {
                for (a, h) in row.iter_mut().enumerate() {
                    let (i, j) = (t.i * TILE + a as i32 * LOW_STEP, t.j * TILE + b as i32 * LOW_STEP);
                    *h = ground.bed(p, p.globe.from_map(p.lattice.way(t.face, f64::from(i), f64::from(j))));
                }
            }
            there
        });
        if !read {
            return None;
        }
        let (each, across) = ((PATCH / LOW_STEP) as usize, (TILE / PATCH) as usize);
        Some(core::array::from_fn(|k| {
            let (a0, b0) = ((k % across) * each, (k / across) * each);
            let (mut low, mut step) = (f64::INFINITY, 0.0f64);
            for b in b0..=b0 + each {
                for a in a0..=a0 + each {
                    low = low.min(bed[b][a]);
                    if a < a0 + each {
                        step = step.max((bed[b][a + 1] - bed[b][a]).abs());
                    }
                    if b < b0 + each {
                        step = step.max((bed[b + 1][a] - bed[b][a]).abs());
                    }
                }
            }
            low - step / 2.0
        }))
    }
    fn made(&mut self, p: &Placed, t: Tile) -> Vec<Standing> {
        let mut cells = std::mem::take(&mut self.cells);
        let there = kept(p.kept.get(), (0, false, &kept_as(t)), &mut cells, |cells| self.grower.make(p, Tile { what: What::Trees, ..t }, cells));
        self.cells = cells;
        if there { self.stand(p, t) } else { Vec::new() }
    }
    /// A tile's trees by its cells where one stands, but those its gate or a cave's mouth keeps off.
    fn stand(&mut self, p: &Placed, t: Tile) -> Vec<Standing> {
        // (Its gate's clearing: only on the gate's own world, and near it.)
        let crowns = self.crowns.get_or_insert_with(|| {
            let own = p.mapped.trees().map(|t| t.reach);
            crate::numbers::kinds::CROWN.iter().enumerate().map(|(k, by_hand)| WIDEST.min(own.map_or(*by_hand, |r| if r[k] > 0.0 { CROWN_OF * f64::from(r[k]) } else { *by_hand }))).collect()
        });
        let gated = p.mapped.facts.which.body == crate::other_world::Body::Gate;
        let (r, glade) = (p.globe.radius, p.gate.glade);
        let keeps = |s: &Standing| {
            let d = s.way(p);
            let reach = crowns.get(s.tree / AGES).map_or(0.0, |c| c * CROWN_AT[s.tree % AGES].max(1.0)) * s.shape()[2] * s.size;
            !gated || d[1] <= 0.0 || clear_of_gate(d[0] * r, d[2] * r, reach) && !crate::glade::clears(glade, [d[0] * r, d[2] * r], s.chance)
        };
        // (Its room had once: nearly all are kept.)
        let mut all = Vec::with_capacity(self.cells.len());
        all.extend(self.cells.iter().map(|c| Standing::of(c, t)).filter(keeps));
        let bare = &mut self.grower.maker.bare;
        Ground::lent(p, |ground| {
            bare.look(p, t, f64::from(TILE), ground);
            all.retain(|s| bare.keeps(p, || s.way(p), TRUNK, ground));
        });
        all
    }
    /// How many tiles are held, and which is the last: a number that changes as they are made.
    pub fn held(&self) -> (usize, Option<Tile>) {
        (self.held.len(), self.held.last().map(|h| h.0))
    }
    /// How a tree that lies is laid, its wood reaching `end` from its foot on the chart: the ground's slope, but along its trunk from end to end, over
    /// any hump between (`lean_on`); none while the land there is not at hand, or not at its finest yet (its foot 0.3 m off it, as today's
    /// `forest.ts` `leanAt`): its foot's slope meanwhile. Those `lie` of one tile `t`, whose squares are read once, each with its end; into `out`.
    pub fn lying(&mut self, p: &Placed, chart: &Chart, t: Tile, lie: &[(Standing, [f64; 2])], out: &mut Vec<Option<[f64; 2]>>) {
        let squares = self.grower.squares(p, t);
        out.clear();
        Ground::lent_to_frame(p, |ground| {
            let mut high = |x: f64, z: f64| {
                let d = chart.way([x, z], p.globe.radius);
                ground.hold(p, d, |k| squares.iter().find(|q| q.0 == k).map(|q| &*q.1)).then(|| ground.bed(p, d))
            };
            out.extend(lie.iter().map(|(s, end)| {
                let (at, g) = s.on(p, chart);
                if high(at[0], at[1]).is_none_or(|h| (h - s.foot).abs() > 0.3) {
                    return None;
                }
                lean_on(&mut high, g, at, *end)
            }));
        });
    }
    /// Every tile kept, asked for last or not.
    pub fn kept(&self) -> impl Iterator<Item = Tile> + '_ {
        self.held.iter().map(|h| h.0)
    }
    /// Those of the tiles asked for last.
    pub fn standing(&self) -> impl Iterator<Item = &Standing> {
        self.held.iter().filter(|h| self.near.contains(&h.0)).flat_map(|h| h.1.iter())
    }
    /// The same, by their tile.
    pub fn tiles(&self) -> impl Iterator<Item = (Tile, &[Standing])> {
        self.held.iter().filter(|h| self.near.contains(&h.0)).map(|h| (h.0, &h.1[..]))
    }
}

#[cfg(test)]
mod tests {
    use super::lean_on;

    /// A log laid as today's `trees/lay.ts` `leanOn` lays it: on a plane, the plane's slope; on a hump between its ends, resting on its top; across
    /// it, its foot's slope; none where the ground is not known.
    #[test]
    fn a_log_rests_on_its_ends_or_a_hump() {
        let plane = |x: f64, z: f64| Some(0.2 * x - 0.1 * z);
        let laid = lean_on(plane, [0.2, -0.1], [3.0, 4.0], [10.0, 0.0]).expect("known");
        assert!((laid[0] - 0.2).abs() < 1e-12 && (laid[1] + 0.1).abs() < 1e-12, "{laid:?}");
        // (Its foot level, a hump of 1 m halfway along x, its far end level: it rests on the hump, 2 · (1 − 0.1) / 10 up along it.)
        let hump = |x: f64, _: f64| Some(if (x - 5.0).abs() < 1e-9 { 1.0 } else { 0.0 });
        let laid = lean_on(hump, [0.0, 0.3], [0.0, 0.0], [10.0, 0.0]).expect("known");
        assert!((laid[0] - 0.18).abs() < 1e-12 && (laid[1] - 0.3).abs() < 1e-12, "{laid:?}");
        // (Its far end 2 m lower than its foot, whose own slope is level: down along it, as the land between its ends.)
        let down = |x: f64, _: f64| Some(-0.2 * x);
        let laid = lean_on(down, [0.0, 0.0], [0.0, 0.0], [10.0, 0.0]).expect("known");
        assert!((laid[0] + 0.2).abs() < 1e-12, "{laid:?}");
        // (A short one, its foot's slope; the ground unknown, none.)
        assert_eq!(lean_on(plane, [0.5, 0.5], [0.0, 0.0], [0.3, 0.0]), Some([0.5, 0.5]));
        assert_eq!(lean_on(|_, _| None, [0.5, 0.5], [0.0, 0.0], [10.0, 0.0]), None);
    }
}
