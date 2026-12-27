//! One land at every level (rust-plan/13, step 1; the owner, 2026-12-22: "There is still that weird issue where coastlines changes A LOT from further
//! away"). Each level worked out on its own was another land: at world 3000's coasts the second stood some 340 m (rms) off the first's heights, the
//! third 32 off the second's. Now each cell is the mean of its sixteen of the next level, to a hair (`world/tests/levels.rs`).
//! - The second level is the root: the coarsest whose lists hold all its world's streams. Its cells are what its own rule says at their middle
//!   (`world/rules/tile.wgsl`); where the land bends within them (a shelf's brink, a coast, a gorge), whose middle is not their mean, the mean of the
//!   next level's sixteen in each, read finer in their turn where they bend.
//! - The first level's are the mean of the second's, all of them worked out: some 0.3 s a tile, once a world (`Levels`), and only where it is drawn.
//! - The third's and the fourth's are their own rule's in the same way, given back what their parent has over their own mean: first where they are
//!   steep, the rest laid over them smoothly (`hold`). None by a river's bed, nor on a lake: those stand where the map has them at every level.
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use base::bytemuck;
use base::held::held;
use base::num::{F8, M8, Wide};

use super::lists::{Asked, lay};
use super::{CELLS, LEVELS, Lists, Planes, SIDE, TILE, TileKey, TileNumbers, cell_km, finest, level_size, put};
use crate::given::Tile_;
use crate::kept::{Kept, kept};
use crate::map::plates::finer_for;
use crate::map::{GlobeMap, MapPlan};
use crate::tile::eight::State;

/// The level the others are held to.
const ROOT: u32 = 2;
/// So many cells are worked out all round a tile held to its parents': its border's parents (two cells of them) and one more, whose means the smoothing
/// reads. Round one of the root's: its border's four by four.
const ROUND: usize = 8;
const ROOTS: usize = 4;
/// So many cells round a tile are kept of its heights.
pub(super) const KEPT: usize = 2;
const WIDE: usize = TILE as usize + 2 * ROUND;
/// So many round a coarser one's, for how high they stand over their streams' beds; that rises so fast up a valley's side at most (rise over run), and is
/// told to so many m at least.
const BESIDE: usize = 3;
const SIDE_RISES: f32 = 0.8;
const NONE_OVER: f32 = 2000.0;
pub(super) const KEPT_SIDE: usize = TILE as usize + 2 * KEPT;
/// The parents of all those, along a side.
const ABOVE: usize = WIDE / 4;

/// Under so many metres of sea, a metre counts as a hundredth in a cell's mean: the sea's colour is the same from some 260 m down (seaDepth.wgsl
/// `seaOver`), and a mean by the metre drew a shelf's brink (some 20 m to 1,000 within a cell, world 3000's at 1.16 N, 41.20 W) a cell's width into it.
const DEEP: f32 = 300.0;
const PAST: f32 = 0.01;
/// A height as a mean counts it; and the height told so.
pub fn told(h: f32) -> f32 {
    if h < -DEEP { -DEEP + (h + DEEP) * PAST } else { h }
}
pub fn height(told: f32) -> f32 {
    if told < -DEEP { -DEEP + (told + DEEP) / PAST } else { told }
}
/// A cell is read at the next level's sixteen where it bends (what its middle is off its two sides' mean, twice) by more than so much, m, so much of its
/// height, so much of its depth: a metre is seen in a shallow sea, not on a mountain, whose slopes take what is left (`TAKES`).
const BENDS: f32 = 4.0;
const HEIGHT: f32 = 0.15;
const DEPTH: f32 = 0.05;

/// What each of a parent's four cells along a side takes of what is left there: of the one before it, its own, the one after. The parabola whose mean
/// over each parent is its own and which meets the next one's at their edge, its mean over each quarter: their sum is the parent's, exactly.
const SHARES: [[f32; 3]; 4] =
    [[9.0 / 32.0, 26.0 / 32.0, -3.0 / 32.0], [-1.0 / 32.0, 38.0 / 32.0, -5.0 / 32.0], [-5.0 / 32.0, 38.0 / 32.0, -1.0 / 32.0], [-3.0 / 32.0, 26.0 / 32.0, 9.0 / 32.0]];
/// So much of what a cell is off those beside it may it be moved.
const TAKES: f32 = 0.25;
/// So far may a parent be off its cells' mean there, m: nothing under a hundredth of mountains, this much at a sixth, as far as it is from a third on.
/// (Held to 350 m there too, the few cells a gorge left free took what was over it, and stood in blocks along it.)
pub fn near(mount: f32) -> f32 {
    let much = (3.0 * mount - 0.03).clamp(0.0, 1.0);
    350.0 * much / (1.0 - much).max(1e-3)
}
/// Where less than so much of a parent's cells is free to take what is left (the rest a lake or beds), they take their share and no more.
const FREE: f32 = 0.2;
/// No cell ends further than this under the lowest of its own height and the nine parents' round it, nor over the highest, m: a hole or a peak of nobody's.
/// (Held to them exactly, a third of the parents were no longer their cells' mean: a crest is over all of them.)
const AWAY: f32 = 500.0;

/// A tile's heights, as means count them, and its mountains (in thousandths), two cells more all round: what the level under it is held to.
#[derive(Default)]
struct Slot {
    of: Option<TileKey>,
    told: Vec<f32>,
    mount: Vec<u16>,
}
/// The tiles' heights kept of a world for the levels under them: all the first level's, the last ones of the second and the third by where they lie, 8 by
/// 8 of them apart. Only ever what would be worked out again, so any number of threads may read and fill it: who asks for one being made waits for it (a
/// level only ever waits for a coarser one).
pub struct Levels {
    slots: Vec<Mutex<Slot>>,
    /// Where they are kept from one start to the next (`crate::kept`), told as its world is mapped, if at all.
    pub kept: OnceLock<Kept>,
}
const FIRST: usize = 6 * 6 * 6;
/// (The first level's tiles along a face's side.)
const _: () = assert!(level_size(1) == 6 * TILE);
const LATER: usize = 4 * 8 * 8;
impl Levels {
    pub(super) fn new() -> Levels {
        Levels { slots: (0..FIRST + (LEVELS as usize - 2) * LATER).map(|_| Mutex::default()).collect(), kept: OnceLock::new() }
    }
    fn slot(&self, key: TileKey) -> MutexGuard<'_, Slot> {
        let [face, i, j] = [key.face, key.i, key.j].map(|v| v as usize);
        let k = if key.level == 1 { (face * 6 + j) * 6 + i } else { FIRST + (key.level as usize - 2) * LATER + ((face % 4) * 8 + j % 8) * 8 + i % 8 };
        held(&self.slots[k]).unwrap_or_else(PoisonError::into_inner)
    }
}

/// What a tile is worked out in: kept from one to the next.
#[derive(Default)]
pub struct Room {
    /// Its parents' heights; its own and those round it, their mountains, how free each cell is to take what is left, how much its steepness takes.
    above: Vec<f32>,
    own: Vec<f32>,
    high: Vec<f32>,
    free: Vec<f32>,
    takes: Vec<f32>,
    /// How far off a lake each is, 0 on its shore to 1 (`hold`).
    ashore: Vec<f32>,
    /// How high each stands over its stream's bed, m, those round it too.
    under: Vec<f32>,
    /// Its heights at last and its mountains, two cells more all round.
    last: Vec<f32>,
    mount: Vec<f32>,
}
/// Of which world.
#[derive(Clone, Copy)]
pub struct Of<'a> {
    pub plan: &'a MapPlan,
    pub map: &'a GlobeMap,
    pub planes: &'a Planes,
}

/// The finest level of a world.
fn last(of: Of<'_>) -> u32 {
    finest(of.plan.ground.radius_km).min(LEVELS)
}
/// A tile's settings and lists, what its cells are too wide to show standing in them as its mean.
fn meant(of: Of<'_>, key: TileKey, lists: &mut Lists, round: u32) -> Tile_ {
    let mut t = lay(of.plan, of.map, of.planes, key, lists, Asked { round, next: key.level < last(of), ours: true });
    t.meant = 1;
    t
}
/// Makes a tile, held to its parents', which are made first where they are not kept.
pub fn make(of: Of<'_>, key: TileKey, lists: &mut Lists, out: &mut TileNumbers) {
    let mut room = core::mem::take(&mut lists.room);
    out.room();
    lists.lakes.find(of, key);
    let t = if key.level >= last(of) {
        heights(of, key, lists, &mut room, Some(out))
    } else {
        let mut slot = of.planes.levels.slot(key);
        slot.fill(of, key, lists, &mut room);
        room.last.clone_from(&slot.told);
        room.mount.clear();
        room.mount.extend(slot.mount.iter().map(|m| f32::from(*m) / 1000.0));
        drop(slot);
        let t = meant(of, key, lists, BESIDE as u32);
        let side = TILE as usize + 2 * BESIDE;
        room.under.clear();
        ruled(&mut State::new(&t, &of.planes.cells, &lists.texels, &of.plan.summers), (BESIDE, [0, 0, side, side]), |s, at, lanes| {
            room.under.extend_from_slice(&s.g_under.array()[..lanes]);
            water(out, s, at, lanes);
        });
        t
    };
    eased(&room.under, t.cellM, out);
    if lists.lakes.any() {
        // (By the finest level's ground, whichever this one is: the same stand at every level.)
        let (fine, Lists { texels, lakes, .. }) = (finer(of.plan, &t, last(of)), &mut *lists);
        lakes.lay(of, key, &mut State::new(&fine, &of.planes.cells, texels, &of.plan.summers), &mut room.last, out);
    }
    land(&mut State::new(&t, &of.planes.cells, &lists.texels, &of.plan.summers), &room, out);
    lists.room = room;
}
impl Slot {
    /// A tile's, worked out if they are not its already, nor kept: the first level's, some 0.3 s each, never only to be compared.
    fn fill(&mut self, of: Of<'_>, key: TileKey, lists: &mut Lists, room: &mut Room) {
        if self.of == Some(key) {
            return;
        }
        self.of = None;
        let (told, mount) = (&mut self.told, &mut self.mount);
        let name = format!("heights-{}-{}-{}-{}", key.level, key.face, key.i, key.j);
        let mut both: Vec<u16> = Vec::new();
        kept(of.planes.levels.kept.get(), (0, key.level < ROOT, &name), &mut both, |both| {
            heights(of, key, lists, room, None);
            both.clear();
            both.extend_from_slice(bytemuck::cast_slice(&room.last));
            both.extend(room.mount.iter().map(|m| (m * 1000.0 + 0.5) as u16));
            true
        });
        // (Its heights, two halves each, then its mountains.)
        let (h, m) = both.split_at(both.len() / 3 * 2);
        told.clear();
        told.extend(h.chunks_exact(2).map(|v| f32::from_bits(u32::from(v[0]) | u32::from(v[1]) << 16)));
        mount.clear();
        mount.extend_from_slice(m);
        self.of = (told.len() == KEPT_SIDE * KEPT_SIDE).then_some(key);
    }
}
/// A tile's heights and its mountains, left in `room.last` and `room.mount`, two cells more all round; its water with them, if asked. Answers its settings.
fn heights(of: Of<'_>, key: TileKey, lists: &mut Lists, room: &mut Room, out: Option<&mut TileNumbers>) -> Tile_ {
    room.last.resize(KEPT_SIDE * KEPT_SIDE, 0.0);
    room.mount.resize(KEPT_SIDE * KEPT_SIDE, 0.0);
    if key.level < ROOT.min(last(of)) {
        return means(of, key, lists, room);
    }
    let round = if key.level > ROOT { ROUND } else { ROOTS };
    let side = TILE as usize + 2 * round;
    if key.level > ROOT {
        above(of, key, lists, room);
    }
    let t = own(of, key, lists, room, (round, [0, 0, side, side]), out);
    for k in 0..KEPT_SIDE * KEPT_SIDE {
        let c = (k / KEPT_SIDE + round - KEPT) * side + k % KEPT_SIDE + round - KEPT;
        // (In thousandths, as the rule tells them: the same kept or not.)
        (room.last[k], room.mount[k]) = (room.own[c], (room.high[c] * 1000.0 + 0.5).floor() / 1000.0);
    }
    if key.level > ROOT {
        hold(room, key.level == last(of));
    }
    t
}
/// Its parents' heights, told in `room.above`: a tile of 64 by 64 cells has 16 by 16, and two more all round.
fn above(of: Of<'_>, key: TileKey, lists: &mut Lists, room: &mut Room) {
    let up = TileKey { level: key.level - 1, i: key.i / 4, j: key.j / 4, ..key };
    let mut slot = of.planes.levels.slot(up);
    slot.fill(of, up, lists, room);
    room.above.clear();
    let from = [key.j, key.i].map(|v| (v % 4) as usize * 16);
    (0..ABOVE).for_each(|b| room.above.extend_from_slice(&slot.told[(from[0] + b) * KEPT_SIDE + from[1]..][..ABOVE]));
}
/// The first level's: the means of the root's, its sixteen tiles worked out one after another, those at its edge with the cells round them its border asks.
fn means(of: Of<'_>, key: TileKey, lists: &mut Lists, room: &mut Room) -> Tile_ {
    let (tile, mut t) = (TILE as usize, None);
    for n in 0..16usize {
        let (x, y) = (n % 4, n / 4);
        let edge = |v: usize| if v == 0 { (0, tile + ROUND) } else { (ROUND, if v == 3 { tile + 2 * ROUND } else { tile + ROUND }) };
        let ((x0, x1), (y0, y1)) = (edge(x), edge(y));
        let under = TileKey { level: key.level + 1, i: key.i * 4 + x as u32, j: key.j * 4 + y as u32, ..key };
        t = Some(own(of, under, lists, room, (ROUND, [x0, y0, x1, y1]), None));
        let wide = x1 - x0;
        for (a, b) in (0..(y1 - y0) / 4).flat_map(|b| (0..wide / 4).map(move |a| (a, b))) {
            let mean = |v: &[f32]| (0..4).map(|r| v[(4 * b + r) * wide + 4 * a..][..4].iter().sum::<f32>()).sum::<f32>() / 16.0;
            let at = ((y * tile + y0) / 4 + b) * KEPT_SIDE + (x * tile + x0) / 4 + a;
            (room.last[at], room.mount[at]) = (mean(&room.own), (mean(&room.high) * 1000.0 + 0.5).floor() / 1000.0);
        }
    }
    t.unwrap_or_else(|| unreachable!("sixteen of them"))
}

/// Which cells are worked out: how many round a tile there are, then a box of them alone (from its left and its top to its right and its bottom, its sides
/// a parent's each: four cells).
type Span = (usize, [usize; 4]);
/// The rule at each of those, eight at a time: told where the first is among the tile's and its border's, and how many of the eight are.
fn ruled(s: &mut State<'_>, (round, [x0, y0, x1, y1]): Span, mut each: impl FnMut(&State<'_>, [i32; 2], usize)) {
    let at = |v: usize| v as i32 - round as i32 + 1;
    for (a, b) in (y0..y1).flat_map(|b| (x0..x1).step_by(8).map(move |a| (a, b))) {
        let lanes = (x1 - a).min(8);
        s.tileCell(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| at(a + k.min(lanes - 1))), at(b));
        each(s, [at(a), at(b)], lanes);
    }
}
/// What a tile's own rule says of its cells and of those round it: their heights as means count them, their mountains, how free each is; its water, if asked.
fn own(of: Of<'_>, key: TileKey, lists: &mut Lists, room: &mut Room, span: Span, mut out: Option<&mut TileNumbers>) -> Tile_ {
    let (round, [x0, y0, x1, y1]) = span;
    let (wide, last) = (x1 - x0, last(of));
    let t = meant(of, key, lists, round as u32);
    for v in [&mut room.own, &mut room.high, &mut room.free, &mut room.ashore] {
        v.resize(wide * (y1 - y0), 0.0);
    }
    let mut c = 0;
    room.under.clear();
    ruled(&mut State::new(&t, &of.planes.cells, &lists.texels, &of.plan.summers), span, |s, at, lanes| {
        let (h, mount, free) = (s.g_h.array(), s.g_mount.array(), free(s, if key.level == last { t.cellM } else { 0.0 }));
        let lake = s.g_lake.x.array();
        for k in 0..lanes {
            (room.own[c], room.high[c], room.free[c]) = (told(h[k]), mount[k], free[k] * inside(&t, at, k));
            room.ashore[c] = 1.0 - ease(0.0, 0.3, lake[k]);
            c += 1;
        }
        room.under.extend_from_slice(&s.g_under.array()[..lanes]);
        if let Some(out) = &mut out {
            water(out, s, at, lanes);
        }
    });
    if key.level < last {
        let finer: [Tile_; LEVELS as usize - 1] = core::array::from_fn(|k| finer(of.plan, &t, (key.level + 1 + k as u32).min(last)));
        let mut by = finer.each_ref().map(|t| State::new(t, &of.planes.cells, &lists.texels, &of.plan.summers));
        let from = [(t.tile.z, x0), (t.tile.w, y0)].map(|(tile, v)| (tile * TILE as i32 + v as i32 - round as i32) as f32);
        read(&t, &mut by[..(last - key.level) as usize], (from, wide), room);
    }
    t
}
/// The water of those of eight cells that are the tile's own or its border's, and the rivers beside them; how much of their stream's side is under them.
fn water(out: &mut TileNumbers, s: &State<'_>, at: [i32; 2], lanes: usize) {
    if at[1] < 0 || at[1] >= SIDE as i32 {
        return;
    }
    for (n, v) in [s.water_, s.beside_[0], s.beside_[1], s.beside_[2]].into_iter().enumerate() {
        let parts = [v.x, v.y, v.z, v.w].map(F8::array);
        for (k, a) in (0..lanes).map(|k| (k, at[0] + k as i32)).filter(|(_, a)| (0..SIDE as i32).contains(a)) {
            let c = 4 * (n * CELLS + at[1] as usize * SIDE + a as usize);
            (0..4).for_each(|p| out.water[c + p] = parts[p][k]);
        }
    }
    let over = s.g_over.array();
    for (k, a) in (0..lanes).map(|k| (k, at[0] + k as i32)).filter(|(_, a)| (0..SIDE as i32).contains(a)) {
        out.lies[4 * (at[1] as usize * SIDE + a as usize) + 3] = over[k];
    }
    let runs = [s.runs_.x, s.runs_.y, s.runs_.z, s.runs_.w].map(F8::array);
    for (k, a) in (0..lanes).map(|k| (k, at[0] + k as i32)).filter(|(_, a)| (0..SIDE as i32).contains(a)) {
        let c = 4 * (at[1] as usize * SIDE + a as usize);
        (0..4).for_each(|p| out.runs[c + p] = runs[p][k]);
    }
}
/// How high a tile's cells stand over their streams' beds, m, let rise from the lowest round them no faster than the side of a valley does, and no higher
/// than those round them are known: each is told by the one stream that keeps it lowest, and a small one's, beside a gorge's, told a few hundred m amid
/// thousands. The side valleys are as deep as that lets them be (`world/rules/gullies.wgsl` `spursOf`): one cell stood uncut among its neighbours, square, with
/// cliffs all round it (ticket 181).
fn eased(under: &[f32], cell: f32, out: &mut TileNumbers) {
    let across = under.len().isqrt();
    let round = (across - SIDE) / 2;
    let reach = round as i32;
    let rises = cell * SIDE_RISES.max(NONE_OVER / (cell * (round + 1) as f32));
    let near: Vec<(isize, f32)> = (-reach..=reach)
        .flat_map(|y| (-reach..=reach).map(move |x| (y as isize * across as isize + x as isize, rises * ((x * x + y * y) as f32).sqrt())))
        .filter(|n| n.1 < rises * (round + 1) as f32)
        .collect();
    for n in 0..CELLS {
        let c = (n / SIDE + round) * across + n % SIDE + round;
        out.lies[4 * n] = near.iter().fold(rises * (round + 1) as f32, |low, (off, more)| low.min(under[c.wrapping_add_signed(*off)] + more));
    }
}
/// How far inside its face of the cube a cell is, 1 from a parent's side in: at its very edge it takes nothing, and the two faces' lands meet there as their
/// rule has them (what is left by the parents past it is not the next face's own, whose cells are laid out otherwise).
fn inside(t: &Tile_, at: [i32; 2], k: usize) -> f32 {
    let along = |tile: i32, v: i32| (tile * TILE as i32 - 1 + v) as f32 + 0.5;
    let off = |v: f32| v.min(t.G - v);
    ease(0.0, 4.0, off(along(t.tile.z, at[0] + k as i32)).min(off(along(t.tile.w, at[1]))))
}
fn ease(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// How free eight cells are to take what is left there: not on a lake, nor by a river's bed on land (`cell`, m: none asked where 0).
fn free(s: &State<'_>, cell: f32) -> [f32; 8] {
    let (lake, still, off, h) = (s.g_lake.x.array(), s.water_.x.array(), s.beside_[0].x.array(), s.g_h.array());
    core::array::from_fn(|k| {
        if lake[k] <= 0.0 && still[k] > 0.0 { 0.0 } else { (1.0 - ease(0.05, 0.3, lake[k])) * if cell > 0.0 && h[k] > 0.0 { ease(0.5, 2.5, off[k].abs() / cell) } else { 1.0 } }
    })
}
/// The tile's settings as a finer level has them: its noises as fine, its cells as small.
fn finer(plan: &MapPlan, t: &Tile_, level: u32) -> Tile_ {
    let radius_km = plan.ground.radius_km;
    let mut fine = *t;
    let km = cell_km(level, radius_km);
    let f = finer_for(km, radius_km);
    for (k, n) in [f.warp, f.crust, f.interior, f.floor, f.rift, f.swell, f.rough].into_iter().enumerate() {
        fine.finer[k].x = n as i32;
    }
    (fine.cellM, fine.cellRad) = ((km * 1000.0) as f32, (km / radius_km) as f32);
    fine
}
/// Whether the four by four cells of a parent bend at each: along its row, down its column.
fn bent(own: &[f32; 16]) -> [bool; 16] {
    core::array::from_fn(|k| {
        let (x, y) = (k % 4, k / 4);
        let bend = |a: usize, step: usize| (own[a] - 2.0 * own[a + step] + own[a + 2 * step]).abs();
        bend(y * 4 + usize::from(x > 1), 1).max(bend(usize::from(y > 1) * 4 + x, 4)) > BENDS + (HEIGHT * own[k]).max(-DEPTH * own[k])
    })
}
/// Its cells whose middle is not their mean, read finer: where they bend, as the four by four of their parent tell it (so that a tile and the one beside
/// it, which both work a cell out, agree). `from`: the first cell's place along its face, `wide`: how many a row has.
fn read(t: &Tile_, by: &mut [State<'_>], (from, wide): ([f32; 2], usize), room: &mut Room) {
    for (x, y) in (0..room.own.len() / wide).step_by(4).flat_map(|y| (0..wide).step_by(4).map(move |x| (x, y))) {
        let cells: [usize; 16] = core::array::from_fn(|k| (y + k / 4) * wide + x + k % 4);
        for (c, _) in cells.into_iter().zip(bent(&cells.map(|c| room.own[c]))).filter(|c| c.1) {
            (room.own[c], room.high[c]) = mean(t, by, [from[0] + (c % wide) as f32, from[1] + (c / wide) as f32], 1.0);
        }
    }
}
/// The mean of a cell from its sixteen of the next level, each of them as that level's own tile has it: at its middle, or read finer in its turn where it
/// bends. `at`: its first corner, in the tile's cells along its face; `wide`: its side, in the same.
fn mean(t: &Tile_, by: &mut [State<'_>], at: [f32; 2], wide: f32) -> (f32, f32) {
    let Some((s, finer)) = by.split_first_mut() else { unreachable!("the finest level's cells are read by none") };
    let (mut high, mut mount) = ([0.0f32; 16], [0.0f32; 16]);
    for half in 0..2 {
        let on = M8::all(true);
        let along = |k: usize, n: usize| 2.0 * ((at[k] + (n as f32 + 0.5) / 4.0 * wide) / t.G) - 1.0;
        let way = s.faceVec(on, i32::lanes(|_| t.tile.y), f32::lanes(|n| along(0, n % 4)), f32::lanes(|n| along(1, half * 2 + n / 4)));
        let d = s.unit(on, way);
        s.groundAt(on, d);
        high[8 * half..][..8].copy_from_slice(&s.g_h.array().map(told));
        mount[8 * half..][..8].copy_from_slice(&s.g_mount.array());
    }
    if !finer.is_empty() {
        for (k, _) in bent(&high).into_iter().enumerate().filter(|b| b.1) {
            (high[k], mount[k]) = mean(t, finer, [at[0] + (k % 4) as f32 / 4.0 * wide, at[1] + (k / 4) as f32 / 4.0 * wide], wide / 4.0);
        }
    }
    (high.iter().sum::<f32>() / 16.0, mount.iter().sum::<f32>() / 16.0)
}
/// Its cells held to their parents': what is left of each parent, less its cells' mean. First to its steep cells, as much as they can take (`TAKES`): it is
/// there that a middle is not a mean. The rest laid over them all smoothly, with what the parents beside have left.
/// `finest`: its folds are rounded (`rounded`).
fn hold(room: &mut Room, finest: bool) {
    let mut left = [0.0f32; ABOVE * ABOVE];
    for (p, left) in left.iter_mut().enumerate() {
        let sum: f32 = (0..4).map(|b| room.own[first(p) + b * WIDE..][..4].iter().sum::<f32>()).sum();
        *left = 16.0 * room.above[p] - sum;
        // (In mountains, whose valleys its parents do not know, a parent is no more than near their mean: a valley's floor falls some metres a km, and
        // moved by a hundred to fit it held hollows all along it. Seen from where the coarser is drawn, that is no third of a pixel.)
        let mount = (0..4).map(|b| room.high[first(p) + b * WIDE..][..4].iter().sum::<f32>()).sum::<f32>() / 16.0;
        // (Down to a coast, never: its shore is one at every level. A coast is where both have it: a mountain of 1,300 m by the sea whose parent told 107
        // was dragged down to it, a few cells of it for all, 364 km deep: a sea stood there under a cliff, ticket 178.)
        let let_be = 16.0 * near(mount).min((room.above[p].max(sum / 16.0) - 100.0).max(0.0));
        *left -= left.clamp(-let_be, let_be);
        // (By a lake as little of it as there is land off its shore: a shore is not where so wide a cell had it, and what that left, laid on the few cells beside it that could take it, stood
        // them in squares.)
        *left *= (0..4).map(|b| room.ashore[first(p) + b * WIDE..][..4].iter().sum::<f32>()).sum::<f32>() / 16.0;
    }
    room.takes.clear();
    room.takes.resize(WIDE * WIDE, 0.0);
    for (p, left) in left.iter_mut().enumerate() {
        let can: [f32; 16] = core::array::from_fn(|k| can(room, first(p) + k / 4 * WIDE + k % 4));
        let all: f32 = can.iter().sum();
        let now = left.clamp(-all, all);
        if all > 0.0 {
            can.into_iter().enumerate().for_each(|(k, can)| room.takes[first(p) + k / 4 * WIDE + k % 4] = can * (now / all));
        }
        *left = (*left - now) / 16.0;
    }
    for p in (1..ABOVE - 1).flat_map(|b| (1..ABOVE - 1).map(move |a| b * ABOVE + a)) {
        let cells: [usize; 16] = core::array::from_fn(|k| first(p) + k / 4 * WIDE + k % 4);
        let laid: [f32; 16] = core::array::from_fn(|k| {
            let (x, y) = (SHARES[k % 4], SHARES[k / 4]);
            let smooth: f32 = (0..3).map(|j| y[j] * (0..3).map(|i| x[i] * left[p + (j * ABOVE + i) - ABOVE - 1]).sum::<f32>()).sum();
            room.free[cells[k]] * smooth
        });
        let free: f32 = cells.iter().map(|c| room.free[*c]).sum();
        // (None is taken further than `AWAY` past its own height and its parents' round it: under `DEEP` a metre too far is a hundred.)
        let round = |k: usize| room.above[p + k / 3 * ABOVE + k % 3 - ABOVE - 1];
        let (low, high) = (1..9).fold((round(0), round(0)), |(low, high), k| (low.min(round(k)), high.max(round(k))));
        let more = if free >= 16.0 * FREE { (16.0 * left[p] - laid.iter().sum::<f32>()) / free } else { 0.0 };
        for (c, laid) in cells.into_iter().zip(laid) {
            let (x, y) = ((c % WIDE).wrapping_sub(ROUND - KEPT), (c / WIDE).wrapping_sub(ROUND - KEPT));
            if x < KEPT_SIDE && y < KEPT_SIDE {
                let own = room.own[c] + if finest { rounded(room, c) } else { 0.0 };
                room.last[y * KEPT_SIDE + x] = (own + room.takes[c] + laid + more * room.free[c]).clamp(told(height(low.min(own)) - AWAY), told(height(high.max(own)) + AWAY));
            }
        }
    }
}
/// By how much a cell of the finest level is moved for its mountains' folds to be round over a cell: a ridge between two streams is where their two sides
/// meet, a sharp line, and one that runs slantwise over the cells stood in teeth of a cell's width. A river's bed is let be.
fn rounded(room: &Room, c: usize) -> f32 {
    let much = room.free[c] * (3.0 * room.high[c]).clamp(0.0, 1.0);
    if much <= 0.0 {
        return 0.0;
    }
    let row = |c: usize| room.own[c - 1] + 2.0 * room.own[c] + room.own[c + 1];
    much * ((row(c - WIDE) + 2.0 * row(c) + row(c + WIDE)) / 16.0 - room.own[c])
}
/// The first cell of a parent's sixteen.
fn first(p: usize) -> usize {
    (p / ABOVE * WIDE + p % ABOVE) * 4
}
/// How much a cell can take of what is left before the rest is laid: so much of what it is off the cells beside it, never over the sea from under it, nor
/// under from over.
fn can(room: &Room, c: usize) -> f32 {
    let (own, x, y) = (room.own[c], c % WIDE, c / WIDE);
    // (Those of its own parent alone: a tile and the one beside it, which both work it out, agree.)
    let beside = [(x % 4 > 0, c.wrapping_sub(1)), (x % 4 < 3, c + 1), (y % 4 > 0, c.wrapping_sub(WIDE)), (y % 4 < 3, c + WIDE)];
    let steep = beside.into_iter().filter(|b| b.0).fold(0.0f32, |most, (_, n)| most.max((room.own[n] - own).abs()));
    room.free[c] * (TAKES * steep).min(0.5 * own.abs())
}
/// A tile's land at the heights it ends with, its warmth and its rain by them; how it slopes there.
fn land(s: &mut State<'_>, room: &Room, out: &mut TileNumbers) {
    for (a, b) in (0..SIDE).flat_map(|b| (0..SIDE).step_by(8).map(move |a| (a, b))) {
        let lanes = (SIDE - a).min(8);
        let along = |k: usize| a + k.min(lanes - 1);
        let at = |k: usize| (b + KEPT - 1) * KEPT_SIDE + along(k) + KEPT - 1;
        let (h, mount) = (f32::lanes(|k| height(room.last[at(k)])), f32::lanes(|k| room.mount[at(k)]));
        s.landHeld(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| along(k) as i32), b as i32, h, mount);
        put(&mut out.land, b * SIDE + a, lanes, s.land_);
        // (Over the three rows and the three columns round it, the middle one twice: no fold of a cell's own.)
        let by = |way: usize, side: usize| f32::lanes(|k| [at(k) - side, at(k), at(k), at(k) + side].map(|c| room.last[c + way] - room.last[c - way]).iter().sum::<f32>() / 8.0);
        // (How far over its stream's bed, m, till its slope is laid with it: `eased`.)
        let under = f32::lanes(|k| out.lies[4 * (b * SIDE + along(k))]);
        s.uphillAt(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| along(k) as i32), b as i32, by(1, KEPT_SIDE), by(KEPT_SIDE, 1), under);
        for (p, part) in [s.uphill.x, s.uphill.y, s.uphill.z].map(F8::array).into_iter().enumerate() {
            (0..lanes).for_each(|k| out.lies[4 * (b * SIDE + a + k) + p] = part[k]);
        }
    }
}
