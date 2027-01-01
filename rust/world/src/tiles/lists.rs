use core::f64::consts::PI;

use base::num::{V2, V4};
use base::sums;

use super::chords::{Chord, Cutter};
use super::laid::{Laid, Reach};
use super::twigs::{Memo, Spot, TRIBUTARIES, Twigs};
use super::{Planes, TILE, TileKey, cell_km, level_size};
use crate::given::Tile_;
use crate::map::climate::jet_at;
use crate::map::plates::finer_for;
use crate::map::shapes::MouthKind;
use crate::map::stands::cooling;
use crate::map::volcanoes::{State, Volcano};
use crate::map::ways::{V3, angle, face_way};
use crate::map::{GlobeMap, MapPlan};

/// How many rectangles of cells each level's lists are looked up in, at most: its own face's, and those of the faces a tile at its face's edge reaches.
const RECTS: usize = 3;
/// Its rivers' levels: the first level's rivers, then each level of streams.
const LEVELS: usize = 1 + TRIBUTARIES as usize;
/// A face's cells' mean side over its narrowest, at its corners.
const NARROW: f64 = 1.67;
/// A lake district's widest scale, m; how far from its shore a lake holds its land, of its half width and of the cells that read it.
pub const DISTRICT_SCALES: [f64; 3] = [16_000.0, 4000.0, 1000.0];
const LAKE_HOLDS: [f64; 2] = [0.8, 1.5];
/// How far apart its inselbergs' lattice's places are, m.
const DOMES_SPACING: f64 = 12_000.0;

type Texel = V4<f32>;
fn texel(v: [f64; 4]) -> Texel {
    let [x, y, z, w] = v.map(|v| v as f32);
    V4::new(x, y, z, w)
}

/// What a tile's cells are worked out from besides its numbers, four at a time: which of its rivers' pieces are round each cell, then those; its volcanoes; its
/// fans and its mouths. Kept from one tile to the next: filled again in the room it has.
#[derive(Default)]
pub struct Lists {
    pub texels: Vec<Texel>,
    twigs: Twigs,
    /// Each cell's own pieces, once a tile, by its key.
    pieces: Vec<Texel>,
    cells: Memo<(u32, u32)>,
    boxes: [Vec<Box>; LEVELS],
    /// What a tile held to its parents' is worked out in; the lake districts' lakes on it.
    pub(super) room: super::levels::Room,
    pub(super) lakes: super::lakes::Lakes,
}
/// The cells of a face a tile's own may be in.
#[derive(Clone, Copy, Debug)]
struct Box {
    face: u32,
    i: [u32; 2],
    j: [u32; 2],
}
impl Box {
    fn many(&self) -> u32 {
        (self.i[1] - self.i[0] + 1) * (self.j[1] - self.j[0] + 1)
    }
}

/// A volcano as the rule reads it (`world/rules/tilePlates.wgsl` `volcano`).
pub(super) fn told(v: &Volcano) -> [Texel; 3] {
    [
        texel([v.at[0], v.at[1], v.at[2], v.wide]),
        texel([v.high, f64::from(v.kind as u8), if v.state == State::Extinct { 1.0 } else { 0.0 }, v.crater]),
        texel([v.deep, 0.0, 0.0, 0.0]),
    ]
}

impl Lists {
    /// The small lakes on the tile made last: what holds each, where its middle is, half its width and its water's height, m.
    pub fn small_lakes(&self) -> impl Iterator<Item = (super::LakeKind, V3, f64, f64)> + '_ {
        self.lakes.stand()
    }
}

/// A tile's numbers and its lists: `lists.texels` filled again.
pub fn set_up(plan: &MapPlan, map: &GlobeMap, planes: &Planes, key: TileKey, lists: &mut Lists) -> Tile_ {
    lay(plan, map, planes, key, lists, Asked { round: 1, next: false, ours: false })
}
/// What is asked of a tile's lists besides (`tiles/levels.rs`): so many cells all round it; the small volcanoes that the next level shows; whether they are a
/// world's own land's (`Facts::ranges`).
pub(super) struct Asked {
    pub round: u32,
    pub next: bool,
    pub ours: bool,
}
/// How far round a tile's middle its cells and one more all round lie, radians, its face `g` cells along a side.
pub(super) fn reach_of(g: f64) -> f64 {
    (1.6 * f64::from(TILE)) / g
}
pub(super) fn lay(plan: &MapPlan, map: &GlobeMap, planes: &Planes, key: TileKey, lists: &mut Lists, Asked { round, next, ours }: Asked) -> Tile_ {
    let ground = &plan.ground;
    let (g, km) = (f64::from(level_size(key.level)), cell_km(key.level, ground.radius_km));
    // (A world's own land: none of a size its cells are too wide to hold, four of them from one to the next: their valleys stand in the sides of the larger.)
    let streams = TRIBUTARIES.min(key.level - 1 + u32::from(next && !ours));
    let cut = Cutter::of(plan, map, planes, km * 1000.0, ours);
    let mut t = numbers(plan, map, key);
    t.streams = streams as i32;
    lists.clear(streams);
    // (A small moon's ground is its shape alone: `groundAt` reads no river there, no fan nor mouth, and the map's all took up to 200 MB.)
    let runs = ground.rock.is_none();
    if runs {
        lists.reach(&cut, key, streams, round);
    }
    let face_side = (PI / 2.0) * ground.radius_km * 1000.0;
    // (A world's own land's lakes are laid after, each by the ground at its own middle: `lakes.rs`. So far round it that is asked, m.)
    let margin = if ours { lists.lakes.margin(key) } else { 0.0 };
    let ponds = if ours { NARROW * margin } else if planes.ponds { NARROW * 0.3 * DISTRICT_SCALES[0] * (1.3 + LAKE_HOLDS[0]) + NARROW * LAKE_HOLDS[1] * cut.cell_m } else { 0.0 };
    for level in (0..LEVELS as u32).filter(|_| runs) {
        lists.rivers(&cut, level, (ponds, face_side), &mut t);
    }
    let middle = face_way(key.face as usize, ((f64::from(key.i) + 0.5) * f64::from(TILE)) / g, ((f64::from(key.j) + 0.5) * f64::from(TILE)) / g);
    let reach = reach_of(g) * f64::from(TILE / 2 + round) / f64::from(TILE / 2 + 1) + margin / cut.radius_m;
    let cell_rad = km / ground.radius_km;
    let from = lists.texels.len();
    let close = |v: &&Volcano| angle(v.at, middle) < reach + v.wide.max(1.2 * cell_rad);
    planes.bowls.volcanoes.iter().filter(close).for_each(|v| lists.volcano(v));
    planes.small(plan, middle, reach, if next { cell_km(key.level + 1, ground.radius_km) } else { km }, |v| lists.volcano(v));
    planes.bowls.craters.iter().filter(close).for_each(|v| lists.volcano(v));
    t.volcanoes = lists.told(from, 3);
    let near = Reach { cut: &cut, middle, reach };
    if runs {
        let from = lists.texels.len();
        near.fans().for_each(|l| lists.laid(&l));
        t.fans = lists.told(from, 6);
        let from = lists.texels.len();
        near.mouths().for_each(|l| lists.laid(&l));
        t.mouths = lists.told(from, 6);
    }
    t
}

/// A tile's numbers that hang on no list.
pub(super) fn numbers(plan: &MapPlan, map: &GlobeMap, key: TileKey) -> Tile_ {
    let (ground, s) = (&plan.ground, &plan.standing);
    let (land, km) = (&ground.land, cell_km(key.level, ground.radius_km));
    let mut t: Tile_ = base::bytemuck::Zeroable::zeroed();
    t.tile = V4::new(key.level as i32, key.face as i32, key.i as i32, key.j as i32);
    t.standing = texel([s.inside, s.up, s.down, s.scale]);
    let sun = plan.sunward.unwrap_or([0.0, 1.0, 0.0]);
    t.sunward = texel([sun[0], sun[1], sun[2], if plan.sunward.is_some() { 1.0 } else { 0.0 }]);
    for (k, p) in ground.plates.iter().enumerate() {
        t.plateAt[k] = texel([p.at[0], p.at[1], p.at[2], p.weight]);
        t.plateSpin[k] = texel([p.spin[0], p.spin[1], p.spin[2], if p.continent { 1.0 } else { 0.0 }]);
    }
    (t.beltSalt, t.beltLean) = (ground.belts.salt, ground.belts.lean as f32);
    for (k, draw) in ground.belts.draws.iter().enumerate() {
        t.plateDraw[k].x = *draw;
    }
    for (k, p) in ground.belts.olds.iter().enumerate() {
        t.oldAt[k] = texel([p.at[0], p.at[1], p.at[2], p.weight]);
        t.oldSpin[k] = texel([p.spin[0], p.spin[1], p.spin[2], 0.0]);
    }
    t.olds = ground.belts.olds.len() as i32;
    if let Some(r) = &ground.rock {
        t.rock = texel([r.axes[0], r.axes[1], r.axes[2], r.radius]);
        t.rockMeridian = texel([r.meridian[0], r.meridian[1], 0.0, 0.0]);
        for (k, l) in r.lumps.iter().enumerate() {
            t.lumps[k] = texel([l.way[0], l.way[1], l.way[2], l.wide]);
        }
        t.lumpsHigh = core::array::from_fn(|j| texel(core::array::from_fn(|i| r.lumps[4 * j + i].high)));
    }
    let f = finer_for(km, ground.radius_km);
    for (k, n) in [f.warp, f.crust, f.interior, f.floor, f.rift, f.swell, f.rough].into_iter().enumerate() {
        t.finer[k].x = n as i32;
    }
    let side = (PI / 2.0) * ground.radius_km * 1000.0;
    let across = |m: f64| super::lakes::across(ground.radius_km, m);
    t.districtG = V4::new(across(DISTRICT_SCALES[0]), across(DISTRICT_SCALES[1]), across(DISTRICT_SCALES[2]), 0);
    t.domesG = across(DOMES_SPACING);
    let h = &plan.history;
    let worn = h.ice_ages != rules::history::IceAges::None || h.climate == rules::history::ClimateAge::Frozen;
    t.ice = V2::new(cooling(h.ice_ages) as f32, if worn { 1.0 } else { 0.0 });
    (t.G, t.radiusKm, t.cellM, t.cellRad) = (level_size(key.level) as f32, ground.radius_km as f32, (km * 1000.0) as f32, (km / ground.radius_km) as f32);
    (t.step, t.faceSide) = ((280.0 / ground.radius_km) as f32, side as f32);
    (t.peak, t.lapse, t.level, t.spread) = (land.peak as f32, land.lapse as f32, plan.level as f32, ground.spread as f32);
    t.tropics = plan.tropics as f32;
    t.lastJet = if plan.jets == 0 { -1.0 } else { jet_at(plan.tropics, plan.jets, plan.jets - 1) as f32 };
    t.spin = if plan.retrograde { -1.0 } else { 1.0 };
    (t.size, t.saltN, t.own, t.plates) = (map.size as i32, (land.salt % 997) as i32, ground.own_salt(), ground.plates.len() as i32);
    t.beside = 1;
    t
}

impl Lists {
    /// How much memory it keeps for the next tile, bytes: its long lists'.
    pub(super) fn held(&self) -> usize {
        (self.texels.capacity() + self.pieces.capacity()) * size_of::<Texel>() + self.twigs.held()
    }
    fn clear(&mut self, streams: u32) {
        self.texels.clear();
        self.twigs.clear(streams);
        self.pieces.clear();
        self.cells.clear();
        self.boxes.iter_mut().for_each(Vec::clear);
    }
    /// Where what was put since `from` begins, and how many of them, each of so many texels.
    fn told(&self, from: usize, each: usize) -> V2<i32> {
        V2::new(from as i32, ((self.texels.len() - from) / each) as i32)
    }
    /// Which cells of each river level a tile's own may be in, once wandered aside, by face.
    fn reach(&mut self, cut: &Cutter<'_>, key: TileKey, streams: u32, round: u32) {
        let g = f64::from(level_size(key.level));
        let tiles = level_size(key.level) / TILE;
        // (A tile within its face: its edge's cells alone, what they reach bounds what its inner cells reach. One at its face's edge: all of them, those
        // wandered across it too.)
        let inner = key.i > 0 && key.j > 0 && key.i < tiles - 1 && key.j < tiles - 1;
        let at = |tile: u32, k: usize| (f64::from(tile * TILE) - f64::from(round) + k as f64 + 0.5) / g;
        let side = (TILE + 2 * round) as usize;
        for b in 0..side {
            let step = if inner && b > 0 && b < side - 1 { side - 1 } else { 1 };
            for a in (0..side).step_by(step) {
                let d = cut.warp(face_way(key.face as usize, at(key.i, a), at(key.j, b)));
                for level in 0..=streams {
                    let p = Spot::of(cut.map.size, level, d);
                    let boxes = &mut self.boxes[level as usize];
                    if let Some(b) = boxes.iter_mut().find(|b| b.face == p.face) {
                        b.i = [b.i[0].min(p.i), b.i[1].max(p.i)];
                        b.j = [b.j[0].min(p.j), b.j[1].max(p.j)];
                    } else {
                        boxes.push(Box { face: p.face, i: [p.i, p.i], j: [p.j, p.j] });
                    }
                }
            }
        }
    }
    /// A river level's lists: each of its cells (where its pieces begin, how many), then those. One cell more all round, and those a lake district's lake's
    /// middle may be in, off the tile's edge (`ponds`, m).
    fn rivers(&mut self, cut: &Cutter<'_>, level: u32, (ponds, face_side): (f64, f64), t: &mut Tile_) {
        let side = Spot::side(cut.map.size, level);
        let more = 1 + ((ponds * f64::from(side)) / face_side).ceil() as u32;
        let mut boxes = core::mem::take(&mut self.boxes[level as usize]);
        let wide = |v: [u32; 2]| [v[0].saturating_sub(more), (v[1] + more).min(side - 1)];
        boxes.iter_mut().for_each(|b| (b.i, b.j) = (wide(b.i), wide(b.j)));
        // (The most of a face first: a tile at a cube's corner reaches three faces, never more.)
        boxes.sort_by_key(|b| core::cmp::Reverse(b.many()));
        self.cells.clear();
        for (k, b) in boxes.iter().take(RECTS).enumerate() {
            let at = self.texels.len();
            let (w, h) = (b.i[1] - b.i[0] + 1, b.j[1] - b.j[0] + 1);
            self.texels.resize(at + (w * h) as usize, V4::all(0.0));
            for n in 0..w * h {
                let here = Spot { level, face: b.face, i: b.i[0] + n % w, j: b.j[0] + n / w };
                let from = self.texels.len();
                self.around(cut, here);
                let many = (self.texels.len() - from) / PIECE;
                if many > 0 {
                    self.texels[at + n as usize] = texel([from as f64, many as f64, 0.0, 0.0]);
                }
            }
            let place = 3 * level as usize + k;
            t.rects[place] = V4::new(b.face as i32, b.i[0] as i32, b.j[0] as i32, w as i32);
            t.rectsAt[place] = V4::new(h as i32, at as i32, 0, 0);
        }
        self.boxes[level as usize] = boxes;
    }
    /// The pieces of the rivers round a cell, its own and its neighbours': what a sample in it may be near.
    fn around(&mut self, cut: &Cutter<'_>, here: Spot) {
        if here.level == 0 {
            // (Its own, then its neighbours' in their order.)
            let size = cut.map.size;
            self.own(cut, here);
            for c in crate::map::ways::beside(&cut.grid.neighbours, here.cell(size)) {
                let (c, n) = (c as u32, size as u32);
                self.own(cut, Spot { level: 0, face: c / n / n, i: c % n, j: c / n % n });
            }
            return;
        }
        let all = here.round(cut.map.size);
        for n in (0..all.len()).filter(|n| !all[..*n].contains(&all[*n])) {
            self.own(cut, all[n]);
        }
        if !cut.ours {
            return;
        }
        // (And those of the cells past them that end near enough: a stream may end in the next cell but its own, and told by the cells round its own alone it was let go of as little as a twentieth
        // of a cell past its end, its valley there in a scarp of 200 m, ticket 203. A tile's cells so far off are worked out in fours with those it asks for already.)
        let g = f64::from(Spot::side(cut.map.size, here.level));
        let at = |v: u32, by: i32| (f64::from(v) + 0.5 + f64::from(by)) / g;
        let far: [Spot; 25] = core::array::from_fn(|k| Spot::of(cut.map.size, here.level, face_way(here.face as usize, at(here.i, k as i32 % 5 - 2), at(here.j, k as i32 / 5 - 2))));
        for n in (0..far.len()).filter(|n| !all.contains(&far[*n]) && !far[..*n].contains(&far[*n])) {
            let (from, to) = self.told_of(cut, far[n]);
            for k in (from as usize..to as usize).step_by(PIECE) {
                let ends = |t: &Texel| here.by(cut.map.size, [t.x, t.y, t.z].map(f64::from), BY);
                if self.pieces[k..k + 2].iter().any(ends) {
                    self.texels.extend_from_slice(&self.pieces[k..k + PIECE]);
                }
            }
        }
    }
    fn own(&mut self, cut: &Cutter<'_>, p: Spot) {
        let (from, to) = self.told_of(cut, p);
        self.texels.extend_from_slice(&self.pieces[from as usize..to as usize]);
    }
    /// A cell's own pieces, where they are kept.
    fn told_of(&mut self, cut: &Cutter<'_>, p: Spot) -> (u32, u32) {
        let key = p.key(cut.map.size);
        *self.cells.entry(key).or_insert_with(|| {
            let (from, mark, most) = (self.pieces.len() as u32, self.twigs.mark(), self.twigs.most());
            if cut.ours && cut.streams.lent(p, most, &mut self.pieces) {
                return (from, self.pieces.len() as u32);
            }
            self.twigs.fed(cut, p);
            if cut.ours {
                self.twigs.part(cut, p, mark);
            }
            self.pieces.extend(self.twigs.told(mark).flat_map(|k| k.whole(cut.radius_m)).flatten().flat_map(|k| piece(&k)));
            self.twigs.forget(mark);
            if cut.ours {
                cut.streams.keep(p, most, &self.pieces[from as usize..]);
            }
            (from, self.pieces.len() as u32)
        })
    }
    fn volcano(&mut self, v: &Volcano) {
        self.texels.extend(told(v));
    }
    fn laid(&mut self, l: &Laid<'_>) {
        let three = |v: V3, w: f64| texel([v[0], v[1], v[2], w]);
        let kind = match l.kind {
            None => 0.0,
            Some(MouthKind::Wave) => 1.0,
            Some(MouthKind::River) => 2.0,
            Some(MouthKind::Tide) => 3.0,
            Some(MouthKind::Estuary) => 4.0,
        };
        let f = |k: usize| l.fingers.get(k).copied().unwrap_or(0.0);
        self.texels.extend([
            three(l.at, kind),
            three(l.way, l.radius),
            three(l.across, l.bed),
            texel([l.slope, if l.dry { 1.0 } else { 0.0 }, l.wide, f64::from(l.cell)]),
            texel([l.fingers.len() as f64, f(0), f(1), f(2)]),
            texel([f(3), f(4), 0.0, 0.0]),
        ]);
    }
}
/// How far off a cell's edge a stream from two cells off may end and be told in it, of its side.
const BY: f64 = 0.5;
/// How many texels a piece of a river takes (`world/rules/tileRivers.wgsl` `valleys`).
const PIECE: usize = 5;
fn piece(k: &Chord) -> [Texel; PIECE] {
    let flag = |is: bool, v: f64| if is { v } else { 0.0 };
    // (One that begins there: 16 more; that ends there: 32; whose meanders show: 64; then its river's number; by which side it comes into another; how much of its
    // width it begins with, in 31 steps.)
    let told = f64::from(k.pattern) + flag(k.head, 16.0) + flag(k.last, 32.0) + flag(k.wave > 0.0, 64.0) + 128.0 * f64::from(k.stem);
    let told = told + flag(k.left, 262_144.0) + 524_288.0 * sums::round(31.0 * flag(k.head, k.fed));
    [
        texel([k.a[0], k.a[1], k.a[2], k.bed_a]),
        texel([k.b[0], k.b[1], k.b[2], k.bed_b]),
        texel([k.side, k.floor, k.reach, k.wide]),
        texel([told, k.phase, f64::from(k.into), k.step]),
        // (Half its trough, where a glacier carved it: `map/ice.rs`. Its outer sides past its ends; how far, round and round, so that it is whole to a metre in 32 bits: `FAR_ROUND`.)
        texel([k.far.rem_euclid(262_144.0), f64::from(k.turns[0]), f64::from(k.turns[1]), k.trough]),
    ]
}
