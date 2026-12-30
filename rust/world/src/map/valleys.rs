use core::f64::consts::PI;

use base::sums::{self, smooth};
use serde::Serialize;

use super::ice::{fed_of, over_floor, trough_of};
use super::marks::CANYONS;
use super::water::Water;
use super::ways::{Grid, V3, noise3};

/// How its rivers' slope falls as what they drain grows (Hack, Flint).
pub const THETA: f64 = 0.45;
/// Its rivers' steepness, m^0.9: quiet land's, a range rising fast hundreds.
const QUIET: f64 = 30.0;
pub fn ks_of(mountains: f64, young: bool) -> f64 {
    QUIET + 450.0 * mountains * (if young { 1.0 } else { 0.3 })
}
/// A great river's across quiet land, m^0.9 (the Mississippi's: 82 m over its last 1,535 km), from the one drained land to the other, m²: over silt and sand
/// it needs less of a fall than its streams.
const GREAT: (f64, f64, f64) = (20.0, 3e9, 1e11);
/// How steep a river's bed runs on the map, rise over run.
pub fn fall_of(mountains: f64, young: bool, area: f64) -> f64 {
    let great = smooth(sums::log10(GREAT.1), sums::log10(GREAT.2), sums::log10(area.max(1.0)));
    (ks_of(mountains, young) - (QUIET - GREAT.0) * great) * sums::pow(area, -THETA)
}
/// Its valleys' sides at most, their slope: the angle its rock holds; a glacier's walls steeper.
pub fn side_of(mountains: f64, glacial: bool) -> f64 {
    if glacial { 1.0 } else { 0.08 + 0.52 * mountains.min(1.0) }
}
/// Up to its ridges, halfway to the next valley as far off as its streams are spaced (m), never steeper than `side_of`.
pub fn sides_for(most: f64, ridge: f64, bed: f64, spacing: f64) -> f64 {
    most.min((ridge - bed) / (spacing / 2.0)).max(0.005)
}
/// A river's width, m (Leopold), its flow in m³/s.
pub fn width_of(flow: f64) -> f64 {
    7.2 * sums::sqrt(flow.max(0.0))
}
/// Half its valley's floor, m: its floodplain some ten times its width where its bed is gentle, itself alone where steep.
pub fn floor_of(flow: f64, slope: f64) -> f64 {
    floor_by(0.5 * width_of(flow), slope)
}
/// The same by half the river's width, m.
pub fn floor_by(half: f64, slope: f64) -> f64 {
    half * (1.0 + 9.0 * smooth(0.004, 0.0005, slope))
}
/// How far its ridges stand over its valleys' floors at most, m, half of it over its land's mean and half under.
pub fn relief_of(mountains: f64) -> f64 {
    300.0 + 2700.0 * mountains.min(1.0)
}
/// A flat coast's own low bank, m, and how many times as fast as its land it rises.
pub const SHORE_BANK: f64 = 12.0;
pub const SHORE_RISE: f64 = 3.0;
/// How far its ridges stand over its land's mean there, m; none where that is under its sea.
pub fn ridge_over(mountains: f64, mean: f64) -> f64 {
    if mean > 0.0 { (relief_of(mountains) / 2.0).min(SHORE_BANK.min(SHORE_RISE * mean) + mean) } else { 0.0 }
}
/// A world's own land (`Facts::ranges`) as its streams leave it (rust-plan/18, A5): its summits stand so much of its relief over its mean...
pub const SUMMIT: f64 = 0.65;
/// ...higher and lower by so much, a country of some 26 km and one of 9 at a time...
const COUNTRIES: [(f64, f64, i32); 2] = [(26.0, 0.35, 2091), (9.0, 0.15, 2092)];
/// ...and a stream of each level, from its map's rivers on, begins at least so much of it under them, and runs at most so much.
const BEGINS: [f64; 3] = [0.6, 0.5, 0.42];
const DEEPEST: [f64; 3] = [1.0, 0.8, 0.72];
/// However deep it begins, it falls to the one it runs into by so much of what its water would have it fall: level with it, it lay in basins one after another.
const FALLS: f64 = 0.35;
/// Its finest streams' ridges stand so much of its relief under its summits: its side valleys, which its relief draws, take that of them.
const BARED: f64 = 0.06;
/// How far its summits stand over its land's mean the way d there, m (`rules/tile.wgsl` `summitOver`, the same).
pub fn summit_over(mountains: f64, mean: f64, d: V3, radius_km: f64) -> f64 {
    let by = |(km, much, n): (f64, f64, i32)| much * (2.0 * noise3(d[0] * radius_km / km, d[1] * radius_km / km, d[2] * radius_km / km, n) - 1.0);
    let by: f64 = 1.0 + COUNTRIES.into_iter().map(by).sum::<f64>();
    if mean > 0.0 { (SUMMIT * relief_of(mountains) * by).min(SHORE_BANK.min(SHORE_RISE * mean) + mean) } else { 0.0 }
}
/// What a stream's bed is where it begins: from the one it runs into (`base`, m), so far down it (m), what it drains (m²), under summits so high.
pub fn bed_under(summit: f64, mountains: f64, level: usize, (base, long, steady): (f64, f64, f64)) -> f64 {
    let relief = relief_of(mountains);
    let up = steady.min(0.7 * side_of(mountains, false)) * long;
    let least = base.max((base + FALLS * up).min(summit - BARED * relief));
    least.max((summit - BEGINS[level] * relief).min((base + up).max(summit - DEEPEST[level] * relief)))
}
/// Its valley's sides where its finer streams are not shown: their land's mean, up to its summits less what those valleys take.
pub fn wall_of(summit: f64, mountains: f64, bed: f64, spacing: f64) -> f64 {
    let most = 0.8 * side_of(mountains, false);
    most.min((summit - BARED * relief_of(mountains) - bed) / (spacing / 2.0)).max(0.005)
}
/// How much deeper than its low sea its glaciers cut where they met it, m; how long since its sea came back up, years.
pub const FJORD: f64 = 300.0;
pub const SEA_ROSE: f64 = 7000.0;
/// A meander's wavelength, in its river's widths.
pub const MEANDER: f64 = 10.0;

/// Each cell's river: its number, its bed (m over the sea; NaN where none runs), its valley's sides and half its floor (m), whether glaciers carved it, and half
/// their trough (`trough_of`), m; its ice age's snow line and how low its tongues came, m (`line_of`);
/// which cells flow into each (`ups` from `up_from[c]` to `up_from[c + 1]`); its mouth's bed; its bends' phase, radians.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Valleys {
    pub stem: Vec<u16>,
    pub bed: Vec<f32>,
    pub side: Vec<f32>,
    pub floor: Vec<f32>,
    pub glacial: Vec<u8>,
    #[serde(skip)]
    pub trough: Vec<f32>,
    #[serde(skip)]
    pub ice: Vec<[f32; 2]>,
    pub up_from: Vec<i32>,
    pub ups: Vec<i32>,
    pub mouth: Vec<f32>,
    pub phase: Vec<f64>,
}
impl Valleys {
    pub fn runs(&self, c: usize) -> bool {
        !self.bed[c].is_nan()
    }
    /// The cells whose rivers flow into a cell, a lake's it leaves it by too (`Water::leaves_lake`: it has no bed).
    pub fn into_cell(&self, c: usize) -> &[i32] {
        &self.ups[self.up_from[c] as usize..self.up_from[c + 1] as usize]
    }
    /// The greatest of them: the one that goes on, the others end there.
    pub fn main_of(&self, c: usize, flow: &[f32]) -> Option<usize> {
        let greater = |best: Option<usize>, u: &i32| match best {
            Some(b) if flow[*u as usize] <= flow[b] => best,
            _ => Some(*u as usize),
        };
        self.into_cell(c).iter().fold(None, greater)
    }
}

/// What its valleys are made from, besides its water: how far apart its rivers are, m; each cell's ground (m), how mountainous, how low they came;
/// whether its ranges are young; how far its sea fell at its last ice age, m; the cells whose river runs in a canyon; how far a dried sea's mouths were cut.
pub struct ValleyFacts<'a> {
    pub grid: &'a Grid,
    pub radius_km: f64,
    pub spacing: f64,
    pub ground: &'a [f32],
    pub mountains: &'a [f32],
    pub ice: &'a [[f32; 2]],
    pub per_area: f64,
    pub young: bool,
    pub sea_fall: f64,
    pub canyon: &'a [u8],
    pub dried: &'a [f32],
}
impl ValleyFacts<'_> {
    fn metres(&self, a: usize, b: usize) -> f64 {
        self.grid.angle(a, b) * self.radius_km * 1000.0
    }
    /// The ice that came down to each cell from over its snow line, km² of it.
    fn fed(&self, w: &Water) -> Vec<f32> {
        let mut fed = vec![0.0f32; w.down.len()];
        for c in w.order.iter().rev().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
            fed[c] += (1e-6 * self.per_area * self.grid.area(c) * fed_of(self.ice[c], f64::from(self.ground[c]), f64::from(self.mountains[c]))) as f32;
            if let Some(d) = w.next(c) {
                fed[d] += fed[c];
            }
        }
        fed
    }
}

/// A river's number, 1 to 2,047 and never 1,024, by a number of its own.
pub fn river_number(n: u32) -> u16 {
    let h = ((n % 0x7fff_ffff).wrapping_add(1).wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995).wrapping_mul(0x85eb_ca6b);
    let k = 1 + (h >> 8) % 2046;
    (if k >= 1024 { k + 1 } else { k }) as u16
}

/// Each river's bed from its mouth up by its steady state (the stream-power law), and its valley's sides.
pub fn valleys_of(w: &Water, f: &ValleyFacts<'_>) -> Valleys {
    let n = w.down.len();
    let mut v = Valleys { bed: vec![f32::NAN; n], side: vec![0.0; n], floor: vec![0.0; n], mouth: vec![f32::NAN; n], glacial: vec![0; n], trough: vec![0.0; n], ice: f.ice.to_vec(), ..Valleys::default() };
    let fed = f.fed(w);
    for c in w.order.iter().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
        cut(w, f, &mut v, (c, f64::from(fed[c])));
    }
    join(w, &mut v);
    // Its bends' phase from its mouth up: as many of its meanders' wavelengths as it has run, unbroken from cell to cell however wide it grows.
    v.phase = vec![0.0; n];
    for c in w.order.iter().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
        let d = w.next(c);
        let Some(to) = d.or(usize::try_from(w.into[c]).ok()) else { continue };
        let flow = |c: usize| f64::from(w.flow[c]);
        let width = width_of((flow(c) + flow(d.unwrap_or(c))) / 2.0).max(1.0);
        v.phase[c] = d.map_or(0.0, |d| v.phase[d]) + (2.0 * PI * f.metres(c, to)) / (MEANDER * width);
    }
    // Which river each is: down from where it begins as long as it is the greatest of those that meet, its number its last cell's.
    v.stem = vec![0; n];
    for c in w.order.iter().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
        if v.runs(c) || w.leaves_lake(c) {
            let goes_on = w.next(c).filter(|d| v.runs(*d) && v.main_of(*d, &w.flow) == Some(c));
            v.stem[c] = goes_on.map_or_else(|| river_number(c as u32), |d| v.stem[d]);
        }
    }
    v
}

fn cut(w: &Water, f: &ValleyFacts<'_>, v: &mut Valleys, (c, fed): (usize, f64)) {
    let (ground, mountains) = (f64::from(f.ground[c]), f64::from(f.mountains[c]));
    // (A glacier's where its bed is no lower than its ice came: by its land's height until its bed is known.)
    let carved = |v: &mut Valleys, bed: f64| {
        let trough = trough_of(f.ice[c], bed, mountains, fed);
        (v.trough[c], v.glacial[c], v.side[c]) = (trough as f32, u8::from(trough > 0.0), side_of(mountains, trough > 0.0) as f32);
    };
    let area = f64::from(w.drains[c]).max(1.0) * 1e6;
    let slope = fall_of(mountains, f.young, area);
    carved(v, ground);
    v.floor[c] = floor_of(f64::from(w.flow[c]), slope) as f32;
    // In its lakes' water no river; across its plains and salt flats, level with them (the dry land of a closed lake's hollow is land like any other: its rivers run down to it).
    if w.stands(c) {
        return;
    }
    if w.lake_of(c).is_some_and(|l| !l.frozen && (!l.closed || w.next(c).is_none())) {
        v.bed[c] = f.ground[c];
        return;
    }
    let (mut base, mut length) = (ground, 0.0);
    if let Some(d) = w.next(c) {
        base = match w.lake_of(d) {
            Some(l) if w.stands(d) => l.level,
            _ if !v.runs(d) => f64::from(f.ground[d]),
            _ => f64::from(v.bed[d]),
        };
        length = f.metres(c, d);
    } else if let Ok(sea) = usize::try_from(w.into[c]) {
        // Its mouth: cut down to its low sea of its last ice age, glaciers deeper; drowned since, unless its rock has filled it (a delta).
        carved(v, 0.0);
        let fell = if f.sea_fall > 0.0 { f.sea_fall + if v.glacial[c] != 0 { FJORD } else { 0.0 } } else { 0.0 };
        let deep = f64::from(f.dried[c]).max(fell);
        let wide = 2.0 * (f64::from(v.floor[c]) + filled_to(deep, f64::from(v.side[c]), f64::from(v.trough[c])));
        let drowned = if deep > 0.0 { (0.5 * deep * (deep / slope) * wide) / 1e9 } else { 0.0 };
        let filled = if drowned > 0.0 { ((f64::from(w.silt[c]) * SEA_ROSE) / drowned).min(1.0) } else { 1.0 };
        base = if deep > 0.0 { -deep * (1.0 - filled) } else { 0.0 };
        v.mouth[c] = base as f32;
        length = f.metres(c, sea) / 2.0;
    }
    let bed = |deep: f64| ground.min((base + slope * length).max(ground - deep)) as f32;
    if f.canyon[c] != 0 {
        // A canyon: its river cut as far down as its fall to the next lets it, its walls steep, its floor its river's own.
        v.bed[c] = bed(CANYONS.deep);
        (v.glacial[c], v.trough[c]) = (0, 0.0);
        v.side[c] = CANYONS.side as f32;
        v.floor[c] = (0.5 * width_of(f64::from(w.flow[c]))) as f32;
        return;
    }
    v.bed[c] = bed(relief_of(mountains) / 2.0);
    carved(v, f64::from(v.bed[c]));
    v.side[c] = sides_for(f64::from(v.side[c]), ground + ridge_over(mountains, ground), f64::from(v.bed[c]), f.spacing) as f32;
}
/// How far out of its floor a valley's side reaches on the mean, m, up to so high over its bed (m).
fn filled_to(deep: f64, side: f64, trough: f64) -> f64 {
    if deep <= 0.0 {
        return 0.0;
    }
    // (Its walls' end, its section's half less what stands in it, by its height: a parabola's first.)
    let u = over_floor(trough, side, trough);
    if deep < u { (2.0 / 3.0) * sums::sqrt(2.0 * trough * deep / side) } else { ((2.0 / 3.0) * trough * u + (deep - u) * (trough + (deep - u) / (2.0 * side))) / deep }
}
/// Which cells flow into each.
fn join(w: &Water, v: &mut Valleys) {
    let n = w.down.len();
    let runs = |v: &Valleys, c: usize| w.next(c).filter(|d| v.runs(c) || (w.leaves_lake(c) && v.runs(*d)));
    v.up_from = vec![0; n + 1];
    for c in 0..n {
        if let Some(d) = runs(v, c) {
            v.up_from[d + 1] += 1;
        }
    }
    for c in 0..n {
        v.up_from[c + 1] += v.up_from[c];
    }
    v.ups = vec![0; v.up_from[n] as usize];
    let mut fill = v.up_from[..n].to_vec();
    for c in 0..n {
        if let Some(d) = runs(v, c) {
            v.ups[fill[d] as usize] = c as i32;
            fill[d] += 1;
        }
    }
}
