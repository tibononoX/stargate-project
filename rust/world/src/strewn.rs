//! What lies and grows among the trees near an eye, tile by tile, by the processor's own rules: the big ones (rocks, bushes, stumps, shrubs), clear of
//! the trees and of one another, and the small ones (ferns, stones, tufts, flowers), on cells four times narrower. Each as its rule leaves it, read
//! apart: where it is, which kind, how big, how its ground lies, its cover, its year's warmth.
use std::f64::consts::PI;
use std::sync::Arc;

use crate::given::World_;
use crate::kept::kept;
use crate::map::ways::V3;
use crate::moment::Chart;
use crate::numbers::sown;
use crate::patch::around::Around;
use crate::patch::stand::{Cell, Maker};
use crate::patch::trees::{BLOCK, TILE, Tile, What};
use crate::tiles::{TileKey, TileNumbers};
use crate::woods::{clear_by, draw_of};
use crate::worlds::{Ground, Placed};

/// A climb is kept in steps of one over so many, level at so much; a year's warmth in eighths of a degree from so low.
const CLIMB: (f64, f64) = (64.0, 128.0);
const WARMTH: (f64, f64) = (-64.0, 8.0);
/// How many tiles are kept: those round the eye, and a few it has just left.
/// How many tiles are kept: those within reach are a dozen at the most (a big thing's model is seen 420 m off, a tile of them is 358 m wide; a
/// small one's 60 m off, its tile 90 m wide).
pub const KEPT: usize = 16;
/// How many things a tile's list has room for from the first: one a cell, the most there can be, so that none ever grows.
const ROOM: usize = (TILE * TILE) as usize;
/// One's own room at the gate: nothing small in its ring, at its DHD or where the kawoosh comes out.
const SMALL_ROOM: f64 = 0.15;

/// A thing lying: its first number (its place in its block, what its chances are drawn from); where it is among its face's cells; its foot over the
/// gate's ground, m; its kind and its size, its model's times this; its cover, by number, and whether it keeps the south's seasons; its year's mean
/// warmth and half its swing, °C; how snow lies there (0 by the season, 1 never, 2 always); how its ground climbs along its face's two ways, m a
/// metre; how wooded it is there, 0 to 1; its turn, radians, how light it is, a chance of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub place: u32,
    pub face: usize,
    pub cell: [f64; 2],
    pub foot: f64,
    pub kind: usize,
    pub size: f64,
    pub cover: u8,
    pub south: bool,
    pub warm: [f64; 2],
    pub snow: u8,
    pub climb: [f64; 2],
    pub wooded: f64,
    pub turn: f64,
    pub light: f64,
    pub chance: f64,
    /// In a field of flowers; how far off it is drawn at all, m, where that is less than its like.
    pub field: bool,
    pub far: f64,
}
impl Lying {
    /// Its world's own kinds' sizes from its block (`numbers::sown`), today's others by their tables.
    fn of(c: &Cell, t: Tile, block: &World_) -> Lying {
        // (Its place across its block of cells, a tree's way: of its own lattice's, the small ones' four times finer.)
        let fine = f64::from(t.what.fine());
        let across = |w: u32, tile: i32| (f64::from(tile.div_euclid(BLOCK / TILE)) + ((f64::from(w) + 0.5) / 32768.0 - 1.0 + 1.0) / 2.0) * f64::from(BLOCK) / fine;
        let h = draw_of(c.x, 1);
        let climb = |b: u32| (f64::from(b & 255) - CLIMB.1) / CLIMB.0;
        let (own, more) = (c.z, c.w);
        let kind = ((own >> 7) & 63) as usize;
        // (Its year: its mean in ten bits, half its swing in eight, three of them with its mean and five with how its ground lies.)
        let half = (own >> 29) | (((more >> 1) & 31) << 3);
        Lying {
            place: c.x,
            face: t.face,
            cell: [across(c.x & 65535, t.i), across(c.x >> 16, t.j)],
            foot: f64::from(f32::from_bits(c.y)),
            kind,
            size: sown::size_of(block, kind, own),
            cover: ((own >> 13) & 31) as u8,
            south: (own >> 18) & 1 == 1,
            warm: [f64::from((own >> 19) & 1023) / WARMTH.1 + WARMTH.0, f64::from(half) / WARMTH.1],
            // (3: in a field of flowers, no snow.)
            snow: ((more >> 6) & 3) as u8 % 3,
            climb: [climb(more >> 8), climb(more >> 16)],
            wooded: f64::from(more >> 24) / 255.0,
            turn: f64::from(h & 1023) / 1024.0 * 2.0 * PI,
            light: 0.82 + 0.34 * f64::from((h >> 10) & 1023) / 1023.0,
            chance: f64::from(h >> 20) / 4096.0,
            // (No wood over it.)
            field: (more >> 6) & 3 == 3 && more >> 24 < 77,
            far: f64::INFINITY,
        }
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

/// How near the bushes of a thicket stand, m, and how many of its kind one has so near who is in one, itself among them (world/rules/bushPlaces.wgsl: a cell of 5.6 m each).
const BESIDE: f64 = 8.5;
const CROWDED: usize = 6;
/// How far from its foot the young ones round it stand, m; how big they are, of its size.
const ROUND_IT: [f64; 2] = [1.5, 2.9];
const YOUNG: [f64; 2] = [0.55, 0.95];

/// The thickets closed: a big cell has one bush, too few for them to meet, so round each of a thicket's two or three young ones, on its slope, by its own number.
/// `gathers`: the least size of a kind that stands so, m; `metre`: how long a cell is where a thing lies, along its face's two ways.
fn filled(lying: &mut Vec<Lying>, gathers: impl Fn(usize) -> Option<f64>, metre: impl Fn(&Lying) -> [f64; 2]) {
    let of: Vec<(Lying, f64)> = lying.iter().filter_map(|l| Some((*l, gathers(l.kind)?))).collect();
    // (Found by their cells, one bush a cell: those within two of one's own are all that may be so near.)
    let cell = |l: &Lying| l.cell.map(|v| v.floor() as i64);
    let by: std::collections::HashMap<[i64; 2], usize> = of.iter().enumerate().map(|(n, o)| (cell(&o.0), n)).collect();
    for (l, least) in &of {
        let (wide, [i, j]) = (metre(l), cell(l));
        let near = |o: &Lying| o.kind == l.kind && ((o.cell[0] - l.cell[0]) * wide[0]).hypot((o.cell[1] - l.cell[1]) * wide[1]) < BESIDE;
        // (Itself among them.)
        if (0..25).filter_map(|k| by.get(&[i + k % 5 - 2, j + k / 5 - 2])).filter(|n| near(&of[**n].0)).count() < CROWDED {
            continue;
        }
        let many = 2 + draw_of(l.place, 21) % 2;
        for k in 0..many {
            let h = draw_of(l.place, 22 + k);
            let share = |bits: u32| f64::from((h >> bits) & 1023) / 1023.0;
            let way = l.turn + 2.0 * PI * (f64::from(k) + 0.6 * share(0)) / f64::from(many);
            let off = ROUND_IT[0] + (ROUND_IT[1] - ROUND_IT[0]) * share(10);
            let by = [off * way.cos(), off * way.sin()];
            let turned = draw_of(l.place, 25 + k);
            lying.push(Lying {
                cell: [l.cell[0] + by[0] / wide[0], l.cell[1] + by[1] / wide[1]],
                foot: l.foot + l.climb[0] * by[0] + l.climb[1] * by[1],
                size: (l.size * (YOUNG[0] + (YOUNG[1] - YOUNG[0]) * share(20))).max(*least),
                turn: f64::from(turned & 1023) / 1024.0 * 2.0 * PI,
                light: 0.82 + 0.34 * f64::from((turned >> 10) & 1023) / 1023.0,
                chance: f64::from(turned >> 20) / 4096.0,
                ..*l
            });
        }
    }
}

/// How far round it a small plant's like are counted, in cells; how many of the 25 cells there hold one where it stands in a clump, how many more stand
/// round each for each cell over that, and at the most; how far off they stand, m; how big they are, of its size.
const AMONG: i64 = 2;
const CLUMPED: f64 = 2.0;
const EACH: f64 = 1.8;
const MORE: f64 = 14.0;
const ABOUT_IT: [f64; 2] = [0.2, 1.15];
const FELLOWS: [f64; 2] = [0.6, 1.15];

/// So many more of a small plant round it, on its slope, each its own turn, size and light, by its own number, none smaller than `least` m nor bigger than `most`; `wide`: how long a cell is there along its face's two ways, m.
fn about(l: &Lying, many: u32, [least, most]: [f64; 2], wide: [f64; 2]) -> impl Iterator<Item = Lying> + use<> {
    let l = *l;
    (0..many).map(move |k| {
        let (h, turned) = (draw_of(l.place, 32 + k), draw_of(l.place, 64 + k));
        let share = |bits: u32| f64::from((h >> bits) & 1023) / 1023.0;
        let way = l.turn + 2.0 * PI * (f64::from(k) + 0.8 * share(0)) / f64::from(many);
        let off = ABOUT_IT[0] + (ABOUT_IT[1] - ABOUT_IT[0]) * share(10);
        let by = [off * way.cos(), off * way.sin()];
        Lying {
            cell: [l.cell[0] + by[0] / wide[0], l.cell[1] + by[1] / wide[1]],
            foot: l.foot + l.climb[0] * by[0] + l.climb[1] * by[1],
            size: (l.size * (FELLOWS[0] + (FELLOWS[1] - FELLOWS[0]) * share(20))).clamp(least, most),
            turn: f64::from(turned & 1023) / 1024.0 * 2.0 * PI,
            light: 0.82 + 0.34 * f64::from((turned >> 10) & 1023) / 1023.0,
            chance: f64::from(turned >> 20) / 4096.0,
            ..l
        }
    })
}
/// How many more stand round each flower of a field (world/rules/fields.wgsl), which has one a small cell: the fewest, of those so big, m, and the most, of those so small.
const FIELDED: [(f64, f64); 2] = [(4.0, 0.6), (11.0, 0.2)];
fn fielded(size: f64) -> u32 {
    let [(few, big), (many, small)] = FIELDED;
    (few + (many - few) * ((big - size) / (big - small)).clamp(0.0, 1.0)).round() as u32
}
/// One of those, drawn no farther than so many times its height, the nearest and the most: from some ten pixels high to three, each at its own chance. Past there the
/// ground has the field's colour (world/rules/fieldsSeen.wgsl), and all of them to 250 m were the most of what a field cost.
const THINNED: [f64; 2] = [120.0, 400.0];
fn thinned(l: Lying) -> Lying {
    Lying { far: l.size * (THINNED[0] + (THINNED[1] - THINNED[0]) * l.chance * l.chance), ..l }
}

/// The clumps closed: a small cell of 1.4 m has one plant, too few for them to meet, so round each that stands among its like in a wood more of them stand,
/// the more the thicker they are: none round one alone. `soft`: whether a kind grows so there; `sizes`: how small and how big it may be, m; `metre` as `filled`'s, `own` the tile's
/// first cell.
fn clumped(lying: &mut Vec<Lying>, soft: impl Fn(&Lying) -> bool, sizes: impl Fn(usize) -> [f64; 2], metre: impl Fn(&Lying) -> [f64; 2], own: [i64; 2]) {
    let fine = f64::from(What::Small.fine());
    let side = i64::from(TILE);
    let cell = |l: &Lying| [0, 1].map(|k| (l.cell[k] * fine).floor() as i64 - own[k]);
    let mut by = vec![usize::MAX; (side * side) as usize];
    let inside = |[i, j]: [i64; 2]| (0..side).contains(&i) && (0..side).contains(&j);
    for l in lying.iter().filter(|l| soft(l)) {
        if inside(cell(l)) {
            by[(cell(l)[0] * side + cell(l)[1]) as usize] = l.kind;
        }
    }
    for n in 0..lying.len() {
        let l = lying[n];
        let [i, j] = cell(&l);
        if !soft(&l) || !inside([i, j]) {
            continue;
        }
        let near = (-AMONG..=AMONG).flat_map(|a| (-AMONG..=AMONG).map(move |b| [i + a, j + b])).filter(|c| inside(*c));
        // (By the cells that are the tile's: at its edge no fewer, or a thin line showed there.)
        let (seen, like) = near.fold((0.0, 0.0), |(s, k), c| (s + 1.0, k + f64::from(u8::from(by[(c[0] * side + c[1]) as usize] == l.kind))));
        let drawn = f64::from(draw_of(l.place, 31) & 1023) / 1023.0;
        let many = ((like * 25.0 / seen - CLUMPED + drawn) * EACH).clamp(0.0, MORE) as u32;
        lying.extend(about(&l, many, sizes(l.kind), metre(&l)));
    }
}

/// The things of the tiles round an eye, big or small, kept as the eye goes.
pub struct Strewn {
    what: What,
    maker: Maker,
    keys: Vec<TileKey>,
    cells: Vec<Cell>,
    held: Vec<(Tile, Vec<Lying>)>,
    /// The land's squares a tile is read from, and the lists of tiles let go: kept, so that a tile made asks for no memory once these are large enough.
    squares: Vec<(TileKey, Arc<TileNumbers>)>,
    spare: Vec<Vec<Lying>>,
    /// The tiles asked for last.
    near: Vec<Tile>,
}
impl Strewn {
    pub fn new(what: What) -> Strewn {
        let (held, near) = (Vec::with_capacity(KEPT + 1), Vec::with_capacity(KEPT));
        Strewn { held, spare: (0..KEPT).map(|_| Vec::with_capacity(ROOM)).collect(), near, ..Strewn::making(what) }
    }
    /// One that only makes tiles for others (`tile_into`), and holds none: without the 2 MB of lists for those held.
    pub fn making(what: What) -> Strewn {
        Strewn { what, maker: Maker::default(), keys: Vec::new(), cells: Vec::new(), held: Vec::new(), squares: Vec::new(), spare: Vec::new(), near: Vec::new() }
    }
    /// The tiles within `reach` of a place, the nearest first: of big things or of small ones.
    pub fn round(p: &Placed, d: V3, reach: f64, what: What, near: &mut Vec<Tile>) {
        Around::of(p, d, reach, what).list(near);
    }
    /// The tiles within `reach` (m) of the way d held: at most `most` made this time, the nearest first. False: more are to be made.
    pub fn hold(&mut self, p: &Placed, d: V3, reach: f64, most: usize) -> bool {
        let mut near = std::mem::take(&mut self.near);
        Strewn::round(p, d, reach, self.what, &mut near);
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
            if self.held.len() >= KEPT {
                let near = &self.near;
                if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                    let (_, room) = self.held.swap_remove(old);
                    self.spare.push(room);
                }
            }
            let mut lying = self.spare.pop().unwrap_or_default();
            self.tile_into(p, t, &mut lying);
            self.held.push((t, lying));
        }
        true
    }
    /// The tiles within `reach` m of the way `d` listed, and the nearest of them not held yet: for whoever has it made elsewhere (`tile_into`),
    /// then held (`put`), so that a beat makes none itself.
    pub fn wants(&mut self, p: &Placed, d: V3, reach: f64) -> Option<Tile> {
        let mut near = std::mem::take(&mut self.near);
        Strewn::round(p, d, reach, self.what, &mut near);
        self.near = near;
        self.near.iter().copied().find(|t| !self.held.iter().any(|h| h.0 == *t))
    }
    /// None asked for any more, the eye being farther than any reaches: none listed by `lying` (those held kept, for when it nears again).
    pub fn away(&mut self) {
        self.near.clear();
    }
    /// A tile's things, made elsewhere, held from now on: one no longer asked for let go once too many are kept. A list's room given back for the
    /// next, so that none is asked of memory once there are enough.
    pub fn put(&mut self, t: Tile, lying: Vec<Lying>) -> Vec<Lying> {
        if self.held.iter().any(|h| h.0 == t) {
            return lying;
        }
        if self.held.len() >= KEPT {
            let near = &self.near;
            if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                let (_, room) = self.held.swap_remove(old);
                self.spare.push(room);
            }
        }
        self.held.push((t, lying));
        self.spare.pop().unwrap_or_default()
    }
    /// One tile's things: with the gate's own room kept clear, on its world.
    pub fn tile(&mut self, p: &Placed, t: Tile) -> Vec<Lying> {
        let mut lying = Vec::new();
        self.tile_into(p, t, &mut lying);
        lying
    }
    /// The same into a list given, emptied first.
    pub fn tile_into(&mut self, p: &Placed, t: Tile, lying: &mut Vec<Lying>) {
        lying.clear();
        let mut cells = std::mem::take(&mut self.cells);
        let there = kept(p.kept.get(), (t.what as usize, false, &format!("lies-{}-{}-{}-{}", t.what as usize, t.face, t.i, t.j)), &mut cells, |cells| self.make(p, t, cells));
        self.cells = cells;
        if !there {
            return;
        }
        let gated = p.mapped.facts.which.body == crate::other_world::Body::Gate;
        let (r, small) = (p.globe.radius, t.what == What::Small);
        let keeps = |l: &Lying| {
            let d = l.way(p);
            let room = if small { SMALL_ROOM } else { sown::room_of(&p.numbers, l.kind).unwrap_or(0.5) * l.size };
            !gated || d[1] <= 0.0 || clear_by(d[0] * r, d[2] * r, room)
        };
        lying.extend(self.cells.iter().map(|c| Lying::of(c, t, &p.numbers)).filter(keeps));
        let metre = |l: &Lying| {
            let [a, b, c] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|[i, j]| p.lattice.way(l.face, l.cell[0] + i, l.cell[1] + j));
            [b, c].map(|o| (0..3).map(|k| (o[k] - a[k]).powi(2)).sum::<f64>().sqrt() * r)
        };
        if small {
            // (Under trees alone: a meadow's flowers stand as they did, but in its fields.)
            let soft = |l: &Lying| l.wooded > 0.3 && crate::numbers::herbs::which(&p.numbers, l.kind) && crate::numbers::herbs::room(&p.numbers, l.kind) == Some(0.0);
            let first = lying.len();
            let sizes = |kind: usize| crate::numbers::herbs::sized(&p.numbers, kind).map_or([0.0, f64::INFINITY], |[least, more]| [least, least + more]);
            clumped(lying, soft, sizes, metre, [t.i, t.j].map(|v| i64::from(v) * i64::from(TILE)));
            for i in 0..first {
                let l = lying[i];
                if l.field {
                    lying.extend(about(&l, fielded(l.size), sizes(l.kind), metre(&l)).map(thinned));
                }
            }
            let mut n = 0;
            lying.retain(|l| {
                n += 1;
                n <= first || keeps(l)
            });
        } else {
            filled(lying, |kind| crate::numbers::bushes::gathers(&p.numbers, kind), metre);
        }
        let wide = f64::from(TILE) / f64::from(t.what.fine());
        let bare = &mut self.maker.bare;
        Ground::lent(p, |ground| {
            bare.look(p, t, wide, ground);
            lying.retain(|l| bare.keeps(p, || l.way(p), if small { SMALL_ROOM } else { sown::room_of(&p.numbers, l.kind).unwrap_or(0.5) * l.size }, ground));
        });
    }
    /// What lies in each of a tile's cells, by the rules. False: its squares are not there.
    fn make(&mut self, p: &Placed, t: Tile, cells: &mut Vec<Cell>) -> bool {
        p.lattice.reads(t, &mut self.keys);
        // (Those it read before let go first: their room is another's.)
        self.squares.clear();
        self.squares.extend(self.keys.iter().map(|key| (*key, p.mapped.square(*key))));
        let (squares, maker) = (&self.squares, &mut self.maker);
        Ground::lent(p, |ground| {
            if !ground.hold_for(p, t, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)) {
                return false;
            }
            let wide = f64::from(TILE) / f64::from(t.what.fine());
            let middle = |v: i32| (f64::from(v) + 0.5) * wide;
            let high = p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j))));
            maker.make(&p.globe, t, high, ground.read(p), cells);
            cells.retain(|c| c.w != 0);
            true
        })
    }
    /// How many tiles are held, and which is the last: a number that changes as they are made.
    pub fn held(&self) -> (usize, Option<Tile>) {
        (self.held.len(), self.held.last().map(|h| h.0))
    }
    /// Those of the tiles asked for last.
    pub fn lying(&self) -> impl Iterator<Item = &Lying> {
        self.tiles().flat_map(|(_, l)| l.iter())
    }
    /// The same by the tile.
    pub fn tiles(&self) -> impl Iterator<Item = (Tile, &[Lying])> {
        self.held.iter().filter(|h| self.near.contains(&h.0)).map(|h| (h.0, &h.1[..]))
    }
}

#[cfg(test)]
mod tests {
    use super::{ABOUT_IT, BESIDE, Lying, MORE, ROUND_IT, about, clumped, fielded, filled, thinned};

    fn at(place: u32, kind: usize, cell: [f64; 2]) -> Lying {
        Lying { place, face: 0, cell, foot: 0.0, kind, size: 2.0, cover: 0, south: false, warm: [9.0, 9.0], snow: 0, climb: [0.5, 0.0], wooded: 0.0, turn: 1.0, light: 1.0, chance: 0.5, field: false, far: f64::INFINITY }
    }

    /// Round each of a field's flowers more of its kind, the smaller the more, near its foot and on its slope, the same each time.
    #[test]
    fn a_field_s_flowers_meet() {
        assert_eq!([0.1, 0.2, 0.4, 0.6, 1.5].map(fielded), [11, 11, 8, 4, 4]);
        let one = at(77, 10, [0.5, 0.5]);
        let all: Vec<Lying> = about(&one, 11, [1.5, 2.1], [5.6, 5.6]).collect();
        assert!(all.len() == 11 && all == about(&one, 11, [1.5, 2.1], [5.6, 5.6]).collect::<Vec<_>>());
        assert!(all.iter().map(|l| thinned(*l)).all(|l| (120.0 * l.size..=400.0 * l.size).contains(&l.far)) && one.far == f64::INFINITY);
        for l in &all {
            let by = [0, 1].map(|k| 5.6 * (l.cell[k] - one.cell[k]));
            assert!((ABOUT_IT[0] - 1e-9..ABOUT_IT[1] + 1e-9).contains(&by[0].hypot(by[1])) && (l.foot - one.foot - 0.5 * by[0]).abs() < 1e-9 && l.kind == 10 && (1.5..=2.1).contains(&l.size));
        }
    }

    /// Round each small plant of a full clump twelve more and up, near its foot and on its slope, at the tile's edge as in its middle; none round one alone, nor round
    /// what does not grow so; the same each time.
    #[test]
    fn a_clump_is_closed_and_one_alone_is_not() {
        let small = |place: u32, kind: usize, i: u32, j: u32| at(place, kind, [(f64::from(i) + 0.5) / 4.0, (f64::from(j) + 0.5) / 4.0]);
        let clump = |kind: usize, i0: u32| (0..25).map(move |n| small(9 + 7 * n + i0, kind, i0 + n % 5, n / 5));
        let first: Vec<Lying> = clump(10, 0).chain(clump(1, 30)).chain([small(900, 10, 50, 50)]).collect();
        let closed = || {
            let mut all = first.clone();
            clumped(&mut all, |l| l.kind == 10, |_| [1.5, 2.1], |_| [5.6, 5.6], [0, 0]);
            all
        };
        let all = closed();
        assert!(all == closed() && all[..first.len()] == first[..]);
        let more = &all[first.len()..];
        // (Its corner on the tile's edge no thinner; the one across from it, nine of its 25 cells full, the thinnest.)
        let round = |place: u32| more.iter().filter(|l| l.place == place).count();
        assert!(round(9) == MORE as usize && (0..25).all(|n| (12..=14).contains(&round(9 + 7 * n))) && round(900) == 0);
        for l in more {
            let from = first.iter().find(|o| o.place == l.place).expect("one's own");
            let off = 5.6 * (l.cell[0] - from.cell[0]).hypot(l.cell[1] - from.cell[1]);
            assert!(l.kind == 10 && (1.5..=2.1).contains(&l.size) && off <= ABOUT_IT[1] + 1e-9 && (l.foot - 0.5 * 5.6 * (l.cell[0] - from.cell[0])).abs() < 1e-9);
        }
    }

    /// Round each of a thicket's two or three more, near its foot and on its slope; none round one that stands alone, nor round what gathers nowhere; the same each time.
    #[test]
    fn a_thicket_is_filled_and_nothing_else_is() {
        let (gathers, metre) = (|kind| (kind == 18).then_some(1.5), |_: &Lying| [5.6, 5.6]);
        let block = |kind| (0..9).map(move |i| at(7 + 13 * i, kind, [f64::from(i % 3), f64::from(i / 3)]));
        let first: Vec<Lying> = block(18).chain(block(0)).chain((0..4).map(|i| at(500 + i, 18, [40.0 + f64::from(i), 40.0]))).collect();
        let (mut one, mut other) = (first.clone(), first.clone());
        filled(&mut one, gathers, metre);
        filled(&mut other, gathers, metre);
        assert!(one == other && one[..22] == first[..]);
        let more = &one[22..];
        // (Of three rows of three, those at the four corners have too few round them; and each of a row of four.)
        assert!(BESIDE < 11.2 && (10..=15).contains(&more.len()), "{}", more.len());
        for l in more {
            let (from, off) = first[..9].iter().map(|o| (o, 5.6 * (l.cell[0] - o.cell[0]).hypot(l.cell[1] - o.cell[1]))).min_by(|a, b| a.1.total_cmp(&b.1)).expect("nine");
            assert!(l.kind == 18 && l.size >= 1.5 && l.size < 2.0 && off <= ROUND_IT[1] + 1e-9);
            if l.place == from.place {
                assert!((l.foot - 0.5 * 5.6 * (l.cell[0] - from.cell[0])).abs() < 1e-9, "on its slope");
            }
        }
    }
}
