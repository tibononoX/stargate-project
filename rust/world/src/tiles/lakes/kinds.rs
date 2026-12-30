//! The small lakes no district has (rust-plan/24, RW7): one in the bowl of a caldera or a crater, as high as its rim or the river out of it lets it stand; a tarn where a stream begins under the walls
//! the old ice left; one held up in such a valley by the rock its glacier pushed before it. Each stands or not by its own middle alone, as a district's do, and takes the shape of the land it lies in.
use base::num::{F8, M8};
use base::sums::{self, smooth};
use core::f64::consts::TAU;

use super::{BANK, HOLDS, Lake, Lakes, MAPS, SHORE, hashed, lakes_of, lowest_in};
use crate::map::fire::erupts;
use crate::map::lattices::span;
use crate::map::stands::cooling;
use crate::map::volcanoes::{Kind as Made, Volcano};
use crate::map::ways::{V3, cell_of, dot};
use crate::tile::eight::State;
use crate::tiles::chords::{Cutter, STREAMS_NUMBERS};
use crate::tiles::courses::back;
use crate::tiles::levels::Of;
use crate::tiles::twigs::{Spot, WANDERS, spot_way};

/// What holds a lake's water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// The bowl of a caldera, or of a crater a stone from space left.
    Bowl,
    /// The rock a glacier pushed before it, across its valley.
    Dammed,
    /// The hollow under the walls a glacier began at.
    Tarn,
    /// Its district: the ice's, the frozen ground's.
    Ice,
    Thaw,
}
impl Kind {
    pub(super) fn of_district(self) -> bool {
        self >= Kind::Ice
    }
    /// How ragged its shore is.
    pub(super) fn ragged(self) -> f64 {
        match self {
            Kind::Ice => super::RAGGED[0],
            Kind::Thaw => super::RAGGED[1],
            Kind::Bowl => 0.0,
            Kind::Dammed => 0.35,
            Kind::Tarn => 0.25,
        }
    }
    /// How deep it is in its middle, m, by its own draw.
    pub(super) fn deep(self, own: f64) -> f64 {
        match self {
            Kind::Ice => 4.0 + 16.0 * own,
            Kind::Thaw => 1.0 + 2.0 * own,
            Kind::Tarn => 6.0 + 18.0 * own,
            Kind::Dammed => 15.0 + 45.0 * own,
            Kind::Bowl => f64::INFINITY,
        }
    }
    /// How fast its land may rise past its bank: a district's lies in a plain; the others' stands up from the water.
    pub(super) fn walls(self) -> f64 {
        if self.of_district() { super::SLOPE } else { 0.7 }
    }
    /// How much further in its shore lies for so many m of land over its water: one in a valley takes that one's shape, but for the trough its ice dug along its middle; a tarn's hollow is all dug, round whatever lay there.
    pub(super) fn drawn_in(self, over: f64, (r, fine): (f64, f64)) -> f64 {
        match self {
            Kind::Dammed => (over.max(0.0) / 0.2).min((0.8 * r - TROUGH * fine).max(0.0)),
            _ => 0.0,
        }
    }
}

/// Of the heads of the streams where the old ice lay in mountains, how many hold a tarn; of its streams of the level over them, how many are dammed (`map/shapes.rs` `tarns`).
const DAMMED: f64 = 2.2;
/// Half as wide as this at least, of the finest cells, is the trough a glacier dug: water in one cell alone is lost between it and those beside, which stand high over it.
const TROUGH: f64 = 2.0;
/// Half as wide as this at least and this at most, m; a tarn at least so many of the finest cells.
const TARN: [f64; 2] = [340.0, 620.0];
const IN_VALLEY: [f64; 2] = [900.0, 2400.0];
const LEAST: f64 = 1.15;
/// A bowl's lake: none in one that erupts (its lava's), none in one narrower than so many of a level's cells (`Volcano::rise` cuts none), where less than so much rain falls (m a year); its water stands so far up its walls.
const BOWL: f64 = 1.5;
const RAIN: f64 = 0.45;
const FULL: [f64; 2] = [0.3, 0.8];
/// As wide as this a river opens a bowl for good, m.
const GREAT: f64 = 60.0;
/// How far under its ice age's snow line its glaciers' hollows lie at the most, m; how far under its tongues' ends and over them the rock they left dams a valley.
const HOLLOWS: f64 = 700.0;
const DAMS: [f64; 2] = [60.0, 650.0];
/// How low and how high a lake its old ice left may stand, m, by its ice age's snow line and how low its tongues came (`map/ice.rs` `line_of`): a tarn where a glacier began, a dammed one where one
/// ended; none as high as today's tongues still come (`rules/glaciers.wgsl` `glacierAlong`), so many m over the old ones': one ran through a lake it had left (2026-12-29).
fn band_of(kind: Kind, [line, low]: [f32; 2], since: f64) -> [f64; 2] {
    let (line, low) = (f64::from(line), f64::from(low));
    match kind {
        Kind::Tarn => [low.max(line - HOLLOWS), low + since],
        _ => [low - DAMS[0], (low + DAMS[1]).min(low + since)],
    }
}
/// A lake's river may run so much over the land at its middle, or under its cell's river, m: it lies a little off it.
const ABOUT: f64 = 100.0;
/// How far the ways its rivers are told by lie aside at the most, m (`Cutter::warp`).
const ASIDE: f64 = 9000.0;

/// A river as a place knows it: which place's ring, how far it lies from the lake's middle, m; how far off it is, how wide, its line, its number, how much of a river it is yet.
struct River {
    ring: usize,
    far: f64,
    off: f64,
    wide: f64,
    line: f64,
    stem: u16,
    whole: f64,
}
/// So many places on a ring round a bowl, of the finest cell apart; the rings its rim is looked for on, of its half width: a gap as wide as a cell is found.
const APART: f64 = 0.8;
const RIM: [f64; 5] = [0.7, 0.85, 1.0, 1.15, 1.3];
/// Its cells are laid by the mean of their land, where a rim is as sharp as a crest up to so much lower, of a cell.
const CREST: f64 = 0.45;
/// So far under its level, m, a gap in a bowl's rim is filled no more: a gorge through it was dammed by a wall hundreds of metres high (2026-12-29).
const GAP: [f64; 2] = [4.0, 12.0];
/// How high water in a bowl stands before it finds a way out over its rim, m, by the ground there; none by a sea or a great lake.
fn spills(s: &mut State<'_>, l: &Lake, radius: f64) -> Option<f64> {
    let n = 8 * (TAU * l.r / (APART * l.fine) / 8.0).ceil().max(2.0) as usize;
    let mut high = vec![[0.0f64; RIM.len()]; n];
    for (ring, far) in RIM.into_iter().enumerate() {
        for eight in (0..n).step_by(8) {
            s.groundAt(M8::all(true), l.places(|k| (far * l.r, (eight + k) as f64 * TAU / n as f64), radius));
            let (h, still) = (s.g_h.array(), s.g_lake.x.array());
            if s.g_sea.any() || (0..8).any(|k| still[k] > 0.0) {
                return None;
            }
            (0..8).for_each(|k| high[eight + k][ring] = f64::from(h[k]));
        }
    }
    // (Each place's: the lowest it can be reached at from the first ring, over the places beside it.)
    let mut at: Vec<[f64; RIM.len()]> = high.iter().map(|h| core::array::from_fn(|r| if r == 0 { h[0] } else { f64::INFINITY })).collect();
    loop {
        let mut less = false;
        for k in 0..n {
            for r in 1..RIM.len() {
                let beside = at[(k + 1) % n][r].min(at[(k + n - 1) % n][r]).min(at[k][r - 1]).min(at[k].get(r + 1).copied().unwrap_or(f64::INFINITY));
                let over = beside.max(high[k][r]);
                if over < at[k][r] {
                    (at[k][r], less) = (over, true);
                }
            }
        }
        if !less {
            break;
        }
    }
    Some(at.iter().map(|a| a[RIM.len() - 1]).fold(f64::INFINITY, f64::min))
}
/// How much of what it lacks to a bowl's level, m, land beside its water is filled.
pub(super) fn stopped(under: f64) -> f64 {
    1.0 - smooth(GAP[0], GAP[1], under)
}
/// The land at a lake's middle and on rings round it (each eight places, the first's first its middle; two of one width stand between one another's), the rivers there; none by a sea or a
/// great lake.
fn seen<const N: usize>(s: &mut State<'_>, l: &Lake, rings: [f64; N], radius: f64) -> Option<(Vec<f64>, Vec<River>)> {
    let (mut high, mut rivers) = (vec![0.0; 8 * N], Vec::new());
    for (ring, far) in rings.into_iter().enumerate() {
        let far = |k: usize| if ring == 0 && k == 0 { 0.0 } else { far * l.r };
        s.groundAt(M8::all(true), l.places(|k| (far(k), (k as f64 + 0.5 * ring as f64) * TAU / 8.0), radius));
        let (h, still) = (s.g_h.array(), s.g_lake.x.array());
        if s.g_sea.any() || (0..8).any(|k| (h[k] <= 2.0 && l.kind != Kind::Bowl) || still[k] > 0.0) {
            return None;
        }
        (0..8).for_each(|k| high[8 * ring + k] = f64::from(h[k]));
        for (at, whose) in s.nearest_.map(|n| (n.x, n.y.array())) {
            if whose == [0; 8] {
                continue;
            }
            let way = s.nearWay_;
            let told = s.riverKept(M8::all(true), at, way, l.fine as f32, F8::all(0.0));
            let [off, wide, line] = [told.x, told.y, told.z].map(F8::array);
            rivers.extend((0..8).filter(|k| whose[*k] != 0).map(|k| River {
                ring,
                far: far(k),
                off: f64::from(off[k].abs()),
                wide: f64::from((wide[k] / 128.0).floor()) / 10.0,
                line: f64::from((line[k] / 64.0).floor()) / 8.0 - 12_000.0,
                stem: whose[k] as u16,
                whole: f64::from(wide[k] - 128.0 * (wide[k] / 128.0).floor()) / 127.0,
            }));
        }
    }
    Some((high, rivers))
}
/// The height of a lake's water that no district has, by the ground and the rivers there, and the number of the river it lies on; none: nothing there holds one.
pub(super) fn level_of(s: &mut State<'_>, l: &Lake, radius: f64) -> Option<(f64, u16)> {
    if l.kind == Kind::Bowl {
        let (high, rivers) = seen(s, l, [0.45, 1.0, 1.15], radius)?;
        // (One of its map's rivers through it fills it, whatever rain falls there, till it runs over its rim where that is lowest, or on at that river's own line: it went down to the floor of a dry
        // one, 900 m, and up again. The streams down its walls end in it.)
        if rivers.iter().any(|r| r.stem > STREAMS_NUMBERS && r.off + r.far < 0.9 * l.r) {
            let mut floor: [f64; 8] = core::array::from_fn(|k| high[k]);
            floor.sort_unstable_by(f64::total_cmp);
            let level = (spills(s, l, radius)? - CREST * l.fine).min(lowest_in(s, l, (l.r, MAPS), radius).0).floor();
            return (level > floor[3] + 4.0 && level > 2.0).then_some((level, 0));
        }
        if l.dry {
            return None;
        }
        // (None a great river runs through or close by: it has cut its rim, and a lake's bank lay across it.)
        if rivers.iter().any(|r| r.wide > GREAT && r.off < r.wide + 0.4 * l.r) {
            return None;
        }
        let mut floor: [f64; 8] = core::array::from_fn(|k| high[k]);
        floor.sort_unstable_by(f64::total_cmp);
        // (Its rim where it is lowest; no higher than the river that leaves it runs: its line is the lowest of those that cross it.)
        let rim = spills(s, l, radius)? - CREST * l.fine;
        let line = rivers.iter().filter(|r| r.off + r.far < l.r).map(|r| r.line).fold(f64::INFINITY, f64::min);
        let share = FULL[0] + (FULL[1] - FULL[0]) * hashed(l.id, 2411);
        let level = (floor[3] + share * (rim - floor[3])).min(line).floor();
        if level <= floor[3] + 4.0 {
            return None;
        }
        let (line, wide) = lowest_in(s, l, (l.r, 0), radius);
        let level = level.min(line).floor();
        return (level > floor[3] + 4.0 && wide <= GREAT).then_some((level, 0));
    }
    let (high, rivers) = seen(s, l, [0.55, 1.05, 1.05, SHORE + HOLDS, SHORE + HOLDS], radius)?;
    let mid = rivers.iter().filter(|r| r.far == 0.0).min_by(|a, b| a.off.total_cmp(&b.off)).filter(|r| r.off < 0.4 * l.r)?;
    let tarn = l.kind == Kind::Tarn;
    // (A tarn's is a stream that begins there; a dammed one's runs through, and falls little on its way.)
    if tarn != (mid.whole < 0.5) {
        return None;
    }
    let (stem, own) = (mid.stem, mid.line);
    if !(l.band[0]..l.band[1]).contains(&own) {
        return None;
    }
    let (mut low, mut top) = (own, own);
    rivers.iter().filter(|r| r.stem == stem && r.ring < 3).for_each(|r| (low, top) = (low.min(r.line), top.max(r.line)));
    let reach = SHORE * l.r + l.holds.min(super::holds_of(l.r, l.fine)) + super::BY_IT * l.fine;
    let others = rivers.iter().filter(|r| r.stem != stem && r.off + r.far < reach).map(|r| r.line).fold(f64::INFINITY, f64::min);
    let level = (own + 1.0).min(others).floor();
    let least = |of: &[f64]| of.iter().copied().fold(f64::INFINITY, f64::min);
    let lies = |level: f64| {
        let walls = high[8..24].iter().filter(|h| **h > level + if tarn { 20.0 } else { 12.0 }).count();
        // (How high its dam would stand, by its shore and where it holds its land no more.)
        let dam = [level - least(&high[8..24]), level - least(&high[24..])];
        let holds = if tarn { dam[0] < 0.1 * l.r && dam[1] < 0.25 * l.r + 60.0 } else { top - low < 0.05 * l.r && dam[0] < 0.03 * l.r + 5.0 && dam[1] < 0.08 * l.r + 20.0 };
        level > own - 4.0 && walls >= 6 && holds
    };
    if !lies(level) {
        return None;
    }
    let level = if l.r > super::WHOLE * l.fine { level.min(lowest_in(s, l, (reach, stem), radius).0).floor() } else { level };
    lies(level).then_some((level, stem))
}
/// The bed of a river in a lake's cell, so far past its shore, m, of its land laid so high: down to its water where it lies over it, up to it by its dam; its own again where it holds no land more.
pub(super) fn bed_by(l: &Lake, line: f64, (out, shore, high): (f64, f64, f64), (off, stem): (f64, u16)) -> f64 {
    if l.kind == Kind::Bowl {
        // (Those that cross it alone: one that runs by it outside keeps its own.)
        return if off < -out { line.min(l.level) } else { line };
    }
    if stem != l.stem {
        return line;
    }
    if shore < 0.0 {
        return line.clamp(high.min(l.level), l.level);
    }
    let bank = l.bank();
    let least = super::filled(out.max(0.0), (l.holds, l.cell, bank), l.level).min(l.level);
    let most = l.level + bank * shore + l.kind.walls() * (shore - BANK.1 * l.cell).max(0.0);
    line + (line.clamp(least, most.max(least)) - line) * (1.0 - smooth(0.6 * l.holds, l.holds, out))
}

impl Lakes {
    /// Those no district has that may stand within so far of a square's middle, m: its calderas and its craters, the heads and the streams of its once icy mountains. Onto `near`.
    pub(super) fn gather_kinds(&mut self, of: Of<'_>, middle: V3, (near, cell, fine): (f64, f64, f64)) {
        let (plan, size) = (of.plan, of.map.size);
        let radius_km = plan.ground.radius_km;
        let radius = radius_km * 1000.0;
        let shown = |r: f64| r >= 0.8 * cell;
        let widest = |r: f64| (1..=crate::tiles::LEVELS).map(|l| crate::tiles::cell_km(l, radius_km) * 1000.0).find(|c| r >= 0.8 * c).unwrap_or(fine);
        // (As far as one that reaches the square may give way to it, the ice's widest too: a small one let out of the way on one square alone cut that lake along the edge of the next.)
        let most_wide = if of.planes.ponds { super::HALF[1] * super::DISTRICT_SCALES[0] } else { IN_VALLEY[1] };
        let round = |r: f64| near + SHORE * (r + 2.0 * most_wide.max(r)) + super::holds_of(most_wide.max(r), widest(most_wide.max(r))) + super::holds_of(r, widest(r));
        // (Today's tongues end so much higher: as much colder as it was, and the degree under theirs today's keep.)
        let since = 1000.0 * (cooling(plan.history.ice_ages) + 1.0) / plan.ground.land.lapse;
        let mut put = |at: V3, r: f64, id: u32, (kind, dry, band): (Kind, bool, [f64; 2])| {
            let far = round(r);
            if shown(r) && dot(at, middle) > sums::cos((far / radius).min(3.0)) {
                self.near.push(Lake { dry, band, room: super::holds_of(r, widest(r)), holds: super::holds_of(r, cell), cell, fine, ..lakes_of(at, r, id, kind) });
            }
        };
        let any = [f64::NEG_INFINITY, f64::INFINITY];
        let bowl = |v: &Volcano| {
            let c = cell_of(v.at, size);
            let r = v.crater * radius;
            let wet = f64::from(of.map.cells[4 * c + 2]) > RAIN && f64::from(plan.water.runoff[c]) > 0.0;
            let land = f64::from(of.map.cells[4 * c]) > 0.0 && (wet || plan.valleys.runs(c));
            (matches!(v.kind, Made::Caldera | Made::Impact) && !erupts(v) && land && r > BOWL * cell).then_some((v.at, r, (v.at[0].to_bits() >> 20) as u32, !wet))
        };
        // (Its great ones hold no lake: wider than a square knows its land.)
        let most = crate::tiles::bowls::GREAT;
        let all = plan.volcanoes.iter().chain(&plan.craters);
        all.filter_map(bowl).filter(|b| b.1 < most).for_each(|(at, r, id, dry)| put(at, r, id, (Kind::Bowl, dry, any)));
        of.planes.small(plan, middle, (near + 6.0 * most) / radius, cell / 1000.0, |v| {
            if let Some((at, r, id, dry)) = bowl(v) {
                put(at, r, id, (Kind::Bowl, dry, any));
            }
        });
        if !of.planes.tarns {
            return;
        }
        let cut = Cutter::of(plan, of.map, of.planes, fine, true);
        for (level, kind, [least, most], often) in [(1, Kind::Dammed, IN_VALLEY, DAMMED), (2, Kind::Tarn, [TARN[0].max(LEAST * fine), TARN[1].max(1.6 * LEAST * fine)], 1.0)] {
            if !shown(most) {
                continue;
            }
            let n = Spot::side(size, level);
            let far = round(most);
            for (face, [i0, i1, j0, j1]) in (0..6).filter_map(|face| Some((face, span(face, middle, (far + ASIDE) / radius, n as i32)?))) {
                for (i, j) in (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| (i, j))) {
                    let p = Spot { level, face: face as u32, i: i as u32, j: j as u32 };
                    let id = p.key(size);
                    if hashed(id, 2401) >= often * f64::from(plan.shapes.tarns[p.cell(size)]) {
                        continue;
                    }
                    let own = spot_way(size, p, WANDERS);
                    let at = (0..8).fold(own, |d, _| back(own, d, cut.warp(d)));
                    // (Its stream runs under its land and over the river of its cell: one that cannot stand where it must is dropped before the streams round it are worked out, half the time of a
                    // square in such mountains (2026-12-30), and keeps no other out of its way.)
                    let band = band_of(kind, plan.valleys.ice[cell_of(at, size)], since);
                    let c = p.cell(size);
                    let over = plan.valleys.runs(c) && f64::from(cut.beds.leaves[c]) - ABOUT > band[1];
                    if over || f64::from(cut.bare().high(&[own; 8])[0]) + ABOUT < band[0] {
                        continue;
                    }
                    put(at, least + (most - least) * sums::pow(hashed(id, 2403), 2.0), id, (kind, false, band));
                }
            }
        }
    }
}
