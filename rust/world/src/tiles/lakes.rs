//! A lake district's lakes, laid on a square's land once it is finished (ticket 42): each stands or not by its own middle alone, whichever square or cell asks,
//! and the land it holds round it goes over into its own. Until 2026-12-24 each cell asked for itself (`tileShapes.wgsl` `districtLake`, which today's land
//! keeps): by its own district, by the nine places of the lattice round it, by its own share of lake. Two cells side by side could answer otherwise, and a
//! lake was cut straight along the map's cells, the lattice's or a face's edge; its water was told as far as it held its land, which lay under it out there:
//! a band of water that ended in a wall. What a cell read finer then had no lake at all (`levels.rs` `read`), and what was left of its parent's height
//! was put on the cells just past it (`hold`).
mod kinds;

use core::f64::consts::{FRAC_PI_2, TAU};

use base::num::{F8, M8, V3 as Way, Wide};
use base::sums::{self, sin_cos, smooth};

use super::chords::STREAMS_NUMBERS;
use super::levels::{KEPT, KEPT_SIDE, Of};
use super::lists::{DISTRICT_SCALES, reach_of};
use super::{CELLS, LEVELS, RIVERS_KEPT, SIDE, TILE, TileKey, TileNumbers, cell_km, level_size};
use crate::map::lattices::span;
use crate::map::ways::{V3, around, cross, dot, face_way, noise3, unit};
use crate::tile::eight::State;
pub use kinds::Kind;

/// How much oftener than its district's share asks a place of a lattice has a lake: some give way to another, some would lie too steep.
const OFTEN: f64 = 7.0;
/// The most of a district's share there is (`map/shapes.rs`: the ice's 0.12, and a little).
const SHARE: f64 = 0.126;
/// Half as wide as this at least and this at most, of its lattice's step.
const HALF: [f64; 2] = [0.15, 0.3];
/// How ragged its shore is: the ice's, the frozen ground's; so its shore is this far from its middle at the most, of its half width.
const RAGGED: [f64; 2] = [0.55, 0.15];
const SHORE: f64 = 1.0 + 0.5 * RAGGED[0];
/// How far from its shore it holds its land, of its half width, and of the cells it is laid on at the least: the cell beside its water is held too.
const HOLDS: f64 = 0.8;
const CELLS_HELD: f64 = 2.8;
/// None on land that rises more over its water within its shore than this, of its half width, nor lies further from it where it holds its land no more.
const STEEP: f64 = 0.07;
const APART: f64 = 0.12;
/// The rise its land is held to, the fall of the bank round a hollow it fills.
const SLOPE: f64 = 0.12;
/// Its land rises no more than this for so many cells past its shore, nor than its own floor falls by it (`Lake::bank`): its shore lies between the cells,
/// where the two meet. Where the land beside rose faster, or was filled to hardly over its water, the shore kept to the cells' edges, in square corners.
const BANK: (f64, f64) = (0.03, 1.2);
/// Its shore's bends are at least so many of the finest cells wide: narrower than the cells can tell, single cells stood out of it.
const BENDS: f64 = 2.5;
/// Its water is told so far over its shore at least, m: what the land's own bumps round it are kept over.
const OVER: f64 = 0.5;
/// How far under the sea its water is told where it holds its land no more, m: from there on its land stands over the sea alone.
const SUNK: f64 = 30.0;
/// From so many cells past its shore to so many its told water sinks there: the cells round a place in its water all tell it. Its land's hills go by how
/// high it stands over that water: they are let be only from about there on (`HILLS`), slowly. Let be before it sank, they came back all at once, in a
/// wall along the cells round each lake (ticket 42).
const SINKS: [f64; 2] = [1.42, 2.0];
/// Its land's hills are let be from so many cells past its shore, whole so many past where it holds its land no more.
const HILLS: [f64; 2] = [1.2, 0.4];

/// Where its middle is, half its width (m), which of the lattices it is of, which there; what holds it; its water's height, m; the number of the river it lies on (0: none, a district's or a bowl's).
#[derive(Clone, Copy, Debug)]
struct Lake {
    at: V3,
    r: f64,
    scale: usize,
    id: u32,
    kind: Kind,
    level: f64,
    stem: u16,
    /// Too dry a bowl to hold water of its own: it has some where a river runs through it alone.
    dry: bool,
    /// How low and how high its water may stand, m: where its glacier ended, or began (`kinds::band_of`).
    band: [f64; 2],
    /// How far from its shore it holds its land, m: on the widest cells that show it, for which gives way to which; on this square's, as it is laid.
    room: f64,
    holds: f64,
    /// How wide this square's cells are, m.
    cell: f64,
    /// And its world's finest: its shore is the same at every level.
    fine: f64,
}
fn lakes_of(at: V3, r: f64, id: u32, kind: Kind) -> Lake {
    Lake { at, r, scale: 0, id, kind, level: 0.0, stem: 0, dry: false, band: [f64::NEG_INFINITY, f64::INFINITY], room: 0.0, holds: 0.0, cell: 0.0, fine: 0.0 }
}
fn holds_of(r: f64, cell: f64) -> f64 {
    (HOLDS * r).max(CELLS_HELD * cell)
}
/// Whether cells so wide show a lake of a lattice, and one so wide of it: over 0.8 of a cell in half its width, the lattice twice as wide.
fn shown(step: f64, r: f64, cell: f64) -> bool {
    step >= 2.0 * cell && r >= 0.8 * cell
}
/// A square's lakes, kept from one square to the next for their room.
#[derive(Default)]
pub struct Lakes {
    /// Of which square; how far round it their ground is asked, m.
    of: Option<TileKey>,
    margin: f64,
    /// All that may stand near it, the widest first; those that reach it, as they are laid: the widest last.
    near: Vec<Lake>,
    laid: Vec<Lake>,
    ways: Vec<V3>,
}
/// (As the rules' own `hashed`, tileShapes.wgsl.)
fn hashed(id: u32, n: u32) -> f64 {
    let h = (id.wrapping_add(1).wrapping_mul(0x9e37_79b1) ^ n.wrapping_mul(0x632b_e5ab)).wrapping_mul(0x85eb_ca6b);
    f64::from(h) / 4_294_967_296.0
}
/// How many places of a lattice so wide (m) a face's side has.
pub(super) fn across(radius_km: f64, step: f64) -> i32 {
    sums::round(FRAC_PI_2 * radius_km * 1000.0 / step).max(1.0) as i32
}
fn apart(a: V3, b: V3) -> f64 {
    sums::length([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

impl Lakes {
    /// Those that stand on the square laid last: what holds each, where, half its width, m, its water's height.
    pub fn stand(&self) -> impl Iterator<Item = (Kind, V3, f64, f64)> + '_ {
        self.laid.iter().map(|l| (l.kind, l.at, l.r, l.level))
    }
    /// How far round a square its ground is asked, m: so far do its lists go on past it (`lists.rs` `lay`).
    pub(super) fn margin(&self, key: TileKey) -> f64 {
        if self.of == Some(key) { self.margin } else { 0.0 }
    }
    /// Whether any is to be laid on it.
    pub(super) fn any(&self) -> bool {
        !self.laid.is_empty()
    }
    /// Which lakes may reach a square, by their middles alone: asked before its lists are made.
    pub(super) fn find(&mut self, of: Of<'_>, key: TileKey) {
        (self.of, self.margin) = (Some(key), 0.0);
        self.near.clear();
        self.laid.clear();
        let (radius_km, g) = (of.plan.ground.radius_km, f64::from(level_size(key.level)));
        let (radius, cell) = (radius_km * 1000.0, cell_km(key.level, radius_km) * 1000.0);
        // (`meres.wgsl` draws the others near.)
        let ever = |step: f64, cell: f64| shown(step, HALF[1] * step, cell);
        let widest = |step: f64, r: f64| (1..=LEVELS).map(|l| cell_km(l, radius_km) * 1000.0).find(|c| shown(step, r, *c)).unwrap_or(cell);
        let at = |tile: u32| (f64::from(tile) + 0.5) * f64::from(TILE) / g;
        let (middle, reach) = (face_way(key.face as usize, at(key.i), at(key.j)), reach_of(g));
        for (scale, step) in DISTRICT_SCALES.into_iter().enumerate().take_while(|s| of.planes.ponds && ever(s.1, cell)) {
            // (Those that reach it, then those that they may give way to.)
            let (r, room) = (HALF[1] * step, holds_of(HALF[1] * step, widest(step, HALF[1] * step)));
            self.gather(of, scale, middle, reach + (3.0 * SHORE * r + 2.0 * room) / radius);
        }
        self.near.iter_mut().for_each(|l| {
            (l.room, l.holds, l.cell, l.fine) = (holds_of(l.r, widest(DISTRICT_SCALES[l.scale], l.r)), holds_of(l.r, cell), cell, cell_km(LEVELS, radius_km) * 1000.0)
        });
        self.gather_kinds(of, middle, (reach * radius, cell, cell_km(LEVELS, radius_km) * 1000.0));
        self.near.sort_unstable_by(|a, b| a.kind.min(Kind::Ice).cmp(&b.kind.min(Kind::Ice)).then(a.scale.cmp(&b.scale)).then(b.r.total_cmp(&a.r)).then(a.id.cmp(&b.id)));
        for (n, l) in self.near.iter().enumerate().rev() {
            let land = SHORE * l.r + l.holds;
            // (None whose water another's land would reach: each decides by its own middle and theirs, the same wherever it is asked.)
            let gives_way = || self.near[..n].iter().any(|b| apart(b.at, l.at) * radius < SHORE * (b.r + l.r) + b.room);
            if l.r >= 0.8 * cell && apart(l.at, middle) * radius < reach * radius + land && !gives_way() {
                self.margin = self.margin.max(2.0 * land);
                self.laid.push(*l);
            }
        }
    }
    /// A lattice's lakes within so far of a way, radians.
    fn gather(&mut self, of: Of<'_>, scale: usize, middle: V3, far: f64) {
        let (shapes, size, step) = (&of.plan.shapes, of.map.size, DISTRICT_SCALES[scale]);
        let n = across(of.plan.ground.radius_km, step);
        for (face, [i0, i1, j0, j1]) in (0..6).filter_map(|face| Some((face, span(face, middle, far, n)?))) {
            for (i, j) in (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| (i, j))) {
                let id = ((face as i64 * i64::from(n) + i64::from(j)) * i64::from(n) + i64::from(i)) as u32;
                let own = |k: u32| hashed(id, 2053 + 31 * scale as u32 + k);
                if own(0) > OFTEN * SHARE {
                    continue;
                }
                let at = face_way(face, (f64::from(i) + own(1)) / f64::from(n), (f64::from(j) + own(2)) / f64::from(n));
                let four = around(size, at);
                let share = four.mix(|c| f64::from(shapes.lake_share[c]));
                if own(0) > OFTEN * share || dot(at, middle) < sums::cos(far) {
                    continue;
                }
                let ice = 2.0 * four.mix(|c| if shapes.district[c] == 1 { f64::from(shapes.lake_share[c]) } else { 0.0 }) >= share;
                self.near.push(Lake { scale, ..lakes_of(at, step * (HALF[0] + (HALF[1] - HALF[0]) * own(3)), id, if ice { Kind::Ice } else { Kind::Thaw }) });
            }
        }
    }
    /// Those whose own ground holds a lake, each at its water's height, laid on a square's heights (`last`: `KEPT` cells more all round it) and its water.
    pub(super) fn lay(&mut self, of: Of<'_>, key: TileKey, s: &mut State<'_>, last: &mut [f32], out: &mut TileNumbers) {
        let radius = of.plan.ground.radius_km * 1000.0;
        let g = f64::from(level_size(key.level));
        let at = |tile: u32, k: usize| (f64::from(tile * TILE) + k as f64 - KEPT as f64 + 0.5) / g;
        self.ways.clear();
        self.ways.extend((0..KEPT_SIDE * KEPT_SIDE).map(|k| face_way(key.face as usize, at(key.i, k % KEPT_SIDE), at(key.j, k / KEPT_SIDE))));
        let ways = &self.ways;
        self.laid.retain_mut(|l| {
            // (Those that touch it alone: past what its lists reach the ground is told without its rivers.)
            if !ways.iter().any(|d| apart(*d, l.at) * radius < SHORE * l.r + l.holds) {
                return false;
            }
            let level = if l.kind.of_district() { level_of(s, l, radius).map(|v| (v, 0)) } else { kinds::level_of(s, l, radius) };
            (l.level, l.stem) = level.unwrap_or((0.0, 0));
            level.is_some()
        });
        for l in &self.laid {
            let far = SHORE * l.r + l.holds;
            for (k, d) in self.ways.iter().enumerate() {
                let off = apart(*d, l.at) * radius;
                if off < far {
                    l.on(k, *d, off, radius, last, out);
                }
            }
        }
    }
}
/// So many cells off the land it holds a river still counts as by it: the near land reads a river's bed over nine cells, and what a lake had raised of it there (`Lake::on`) lifted a river that ran by
/// one 113 m over it, by 12 m and down again.
const BY_IT: f64 = 2.2;
/// Half as wide as so many of the finest cells, a lake is looked over whole for the rivers through it, a place each so many: a place knows its three nearest alone, and a great river ran under a lake
/// 210 m over it, hidden by streams from the few places asked (ticket 211).
const WHOLE: f64 = 2.0;
const LOOKS: f64 = 3.0;
/// In place of the number of a river left out: its map's alone count, no stream of its own.
const MAPS: u16 = u16::MAX;
/// The lowest line of the rivers within so far of its middle, m, but one's (or `MAPS`), and half as wide as the widest, m.
fn lowest_in(s: &mut State<'_>, l: &Lake, (reach, but): (f64, u16), radius: f64) -> (f64, f64) {
    let step = LOOKS * l.fine;
    let (mut least, mut most) = (f64::INFINITY, 0.0f64);
    for ring in 1..=(reach / step).ceil() as usize {
        let far = (ring as f64 * step).min(reach);
        let n = 8 * (TAU * far / step / 8.0).ceil() as usize;
        for eight in (0..n).step_by(8) {
            s.groundAt(M8::all(true), l.places(|k| (far, (eight + k) as f64 * TAU / n as f64), radius));
            let (line, wide) = lines_by(s, l, (reach, but), |_| far);
            (least, most) = (least.min(line), most.max(wide));
        }
    }
    (least, most)
}
/// The same of those the eight places asked last know, so far from its middle (m): each where it runs nearest to them.
fn lines_by(s: &mut State<'_>, l: &Lake, (reach, but): (f64, u16), far: impl Fn(usize) -> f64) -> (f64, f64) {
    let (mut least, mut most) = (f64::INFINITY, 0.0f64);
    for (at, whose) in s.nearest_.map(|n| (n.x, n.y.array())) {
        if whose == [0; 8] {
            continue;
        }
        let way = s.nearWay_;
        let told = s.riverKept(M8::all(true), at, way, l.fine as f32, F8::all(0.0));
        let [off, wide, line] = [told.x, told.y, told.z].map(F8::array);
        for k in (0..8)
            .filter(|k| whose[*k] != 0 && (if but == MAPS { whose[*k] as u16 > STREAMS_NUMBERS } else { whose[*k] as u16 != but }) && f64::from(off[*k].abs()) + far(*k) < reach)
        {
            least = least.min(f64::from((line[k] / 64.0).floor()) / 8.0 - 12_000.0);
            most = most.max(f64::from((wide[k] / 128.0).floor()) / 10.0);
        }
    }
    (least, most)
}
/// The height of its water by the ground its rule tells there: a quarter up of what lies within its shore, never over a river that runs by (rust-plan/24, RW1: it was dammed up to it, by
/// 195 m in a gorge). None: it lies too steep, or by a sea or a lake.
fn level_of(s: &mut State<'_>, l: &Lake, radius: f64) -> Option<f64> {
    let (mut high, mut line) = ([0.0f64; 24], f64::INFINITY);
    let reach = SHORE * l.r + holds_of(l.r, l.fine) + BY_IT * l.fine;
    // (Its middle and seven half way to its shore, eight by its shore, eight where it holds its land no more.)
    for (ring, far) in [0.55, 1.05, SHORE + HOLDS].into_iter().enumerate() {
        let far = |k: usize| if ring == 0 && k == 0 { 0.0 } else { far * l.r };
        s.groundAt(M8::all(true), l.places(|k| (far(k), (k as f64 + 0.5 * ring as f64) * TAU / 8.0), radius));
        let (h, still) = (s.g_h.array(), s.g_lake.x.array());
        if s.g_sea.any() || (0..8).any(|k| h[k] <= 2.0 || still[k] > 0.0) {
            return None;
        }
        (0..8).for_each(|k| high[8 * ring + k] = f64::from(h[k]));
        line = line.min(lines_by(s, l, (reach, 0), far).0);
    }
    let (within, round) = high.split_at_mut(16);
    within.sort_unstable_by(f64::total_cmp);
    let level = (within[4] + 0.5).min(line).floor();
    let wide = |of: f64| of * l.r + 10.0;
    let lies = |level: f64| within[15] - level < wide(STEEP) && round.iter().all(|h| (h - level).abs() < wide(APART));
    if !lies(level) {
        return None;
    }
    let level = if l.r > WHOLE * l.fine { level.min(lowest_in(s, l, (reach, 0), radius).0).floor() } else { level };
    lies(level).then_some(level)
}
impl Lake {
    /// Eight places round its middle: how far off, m, and which way each.
    fn places(&self, of: impl Fn(usize) -> (f64, f64), radius: f64) -> Way<F8> {
        let side = unit(cross(self.at, if self.at[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
        let up = cross(self.at, side);
        Way::<f32>::lanes(|k| {
            let (far, turn) = of(k);
            let (sin, cos) = sin_cos(turn);
            let d = unit(core::array::from_fn(|c| self.at[c] + far / radius * (cos * side[c] + sin * up[c])));
            Way::new(d[0] as f32, d[1] as f32, d[2] as f32)
        })
    }
    /// Laid on a cell: which of the square's heights, its way, how far from its middle, m.
    fn on(&self, k: usize, d: V3, off: f64, radius: f64, last: &mut [f32], out: &mut TileNumbers) {
        let noise = |wide: f64, n: i32| noise3(d[0] * radius / wide, d[1] * radius / wide, d[2] * radius / wide, n + self.scale as i32);
        let edge = off / self.r + self.kind.ragged() * (noise((0.6 * self.r).max(BENDS * self.fine), 2055) - 0.5);
        let (out_, holds) = ((edge - 1.0) * self.r, self.holds);
        let own = f64::from(last[k]);
        // (A district's as far past its shore as its own edge says; the others' by their land too, which stands up out of their water.)
        let shore =
            if self.kind == Kind::Bowl && own > self.level { (own - self.level) / self.kind.walls() } else { out_ + self.kind.drawn_in(own - self.level, (self.r, self.fine)) };
        let (x, y) = ((k % KEPT_SIDE).wrapping_sub(KEPT - 1), (k / KEPT_SIDE).wrapping_sub(KEPT - 1));
        let c = (x < SIDE && y < SIDE).then_some(4 * (y.min(SIDE) * SIDE + x.min(SIDE)));
        // (An inlet's end or a gorge's foot under the sea's level too: let be, its water stood over it in a wall. None is judged to lie by more of it.)
        if out_ >= holds {
            return;
        }
        let high = if shore < 0.0 { self.floor(1.0 + shore / self.r, own, &noise) } else { self.held(shore, own) };
        last[k] = high as f32;
        let Some(c) = c else { return };
        if shore < 0.0 {
            (out.water[c], out.water[c + 1]) = (self.level as f32, 0.0);
        } else {
            // (Told past its shore, so that it is found between the cells, never over lower land; then under its land, soon to under the sea:
            // its land's relief goes by how high it stands over water told, `overWater`, and stood up in a step along the cells where it was told no more.)
            let stands = if high >= self.level + OVER.min(self.bank() * shore) { self.level } else { (high - OVER).min(self.level) };
            out.water[c] = (stands + (stands.min(0.0) - SUNK - stands) * smooth(SINKS[0] * self.cell, SINKS[1] * self.cell, out_)) as f32;
        }
        // (No river's bed beside under what its land is filled to: the valley was dug down to it again, and stood full of the lake's water, cut off where that
        // is told no more. Up to its water at the most, or it climbed out over its bank. A bed is kept over -12,000 m, an eighth of a metre at a time: `riverKept`.)
        let least = if shore < 0.0 { high } else { filled(shore, (holds, self.cell, self.bank()), self.level).min(self.level) };
        let least = ((least + 12_000.0) * 8.0).floor() as f32;
        for z in (1..=RIVERS_KEPT).map(|n| 4 * CELLS * n + c + 2) {
            if out.water[z - 1] != 0.0 && !self.kind.of_district() {
                let (kept, by) = ((out.water[z] / 64.0).floor(), (f64::from(out.water[z - 2].abs()), (out.water[z + 1] as i32 & 2047) as u16));
                let bed = kinds::bed_by(self, f64::from(kept) / 8.0 - 12_000.0, (out_, shore, high), by);
                out.water[z] += 64.0 * (((bed + 12_000.0) * 8.0).floor() as f32 - kept);
            } else if out.water[z - 1] != 0.0 {
                out.water[z] += 64.0 * (least - (out.water[z] / 64.0).floor()).max(0.0);
            }
        }
        // (How far its land's relief is let be: a 63rd at a time, in the spare room of the first river beside, `besideOf`.)
        let z = &mut out.water[4 * CELLS + c + 2];
        let whole = (*z / 64.0).floor() * 64.0;
        *z = whole + (*z - whole).min((63.0 * smooth(HILLS[0] * self.cell, holds + HILLS[1] * self.cell, shore) + 0.5).floor() as f32);
    }
    /// How deep it is in its middle, m.
    fn deep(&self) -> f64 {
        let own = hashed(self.id, 2057 + 31 * self.scale as u32);
        self.kind.deep(own)
    }
    /// How fast the land beside it rises: as its floor falls by its shore.
    fn bank(&self) -> f64 {
        (2.0 * self.deep() / self.r).clamp(0.004, BANK.0)
    }
    /// Its floor, or an island of it.
    fn floor(&self, edge: f64, own: f64, noise: &impl Fn(f64, i32) -> f64) -> f64 {
        if self.kind == Kind::Bowl {
            return own.min(self.level - 0.2);
        }
        let deep = (1.0 - edge * edge) * self.deep();
        // (None in one too narrow for an island the cells can tell.)
        let bends = BENDS * self.fine;
        let isle = if self.kind == Kind::Ice && self.r >= 2.0 * bends { noise((0.25 * self.r).max(bends), 2063) } else { 0.0 };
        if isle > 0.8 { self.level + 20.0 * (isle - 0.8) } else { self.level - (deep * (1.0 - smooth(0.7, 0.8, isle))).max(0.2) }
    }
}
impl Lake {
    /// The land so far past its shore (m), its own told: a bowl's walls stand as they are, a gap in them filled.
    fn held(&self, shore: f64, own: f64) -> f64 {
        let by = (self.holds, self.cell, self.bank());
        match self.kind {
            Kind::Bowl => own + (own.max(filled(shore, by, self.level)) - own) * kinds::stopped(self.level - own) * (1.0 - smooth(0.6 * self.holds, self.holds, shore)),
            _ => held(shore, by, (self.level, self.kind.walls()), own),
        }
    }
}
/// What the land so far past its shore (m) is filled to at least.
fn filled(shore: f64, (holds, cell, bank): (f64, f64, f64), level: f64) -> f64 {
    level + bank * shore.min(BANK.1 * cell) - SLOPE * (shore - 0.6 * holds).max(0.0)
}
/// The land so far past its shore (m), its water's height and its own told: its hollows filled, its rises held; its own again where it holds it no more.
fn held(shore: f64, (holds, cell, bank): (f64, f64, f64), (level, walls): (f64, f64), own: f64) -> f64 {
    let kept = own.max(filled(shore, (holds, cell, bank), level)).min(level + bank * shore + walls * (shore - BANK.1 * cell).max(0.0));
    kept + (own - kept) * smooth(0.6 * holds, holds, shore)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From its shore out its land rises no faster than it is held to, is never under its water where that is told, and is its own at the end.
    #[test]
    fn its_land_goes_over_into_its_own() {
        for own in [-80.0, -5.0, 0.0, 3.0, 60.0, 200.0] {
            let (holds, level) = (960.0, 100.0);
            let mut was = held(0.0, (holds, 460.0, BANK.0), (level, SLOPE), level + own);
            for m in 1..=960 {
                let now = held(f64::from(m), (holds, 460.0, BANK.0), (level, SLOPE), level + own);
                assert!((now - was).abs() < 0.8, "{own}: {was} to {now} at {m} m");
                assert!(f64::from(m) > 0.5 * holds || now > level, "{own}: under its water at {m} m");
                was = now;
            }
            assert!((was - level - own).abs() < 1e-9);
        }
    }
}
