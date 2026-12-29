use core::f64::consts::PI;

use base::sums::{self, smooth};
use serde::Serialize;

use super::marks::mark_hash;
use super::valleys::{SEA_ROSE, Valleys, width_of};
use super::water::Water;
use super::ways::Grid;

/// A river's pattern by its number (0: no river there).
pub const STRAIGHT: u8 = 1;
pub const MEANDERING: u8 = 2;
pub const BRAIDED: u8 = 3;
pub const ANASTOMOSING: u8 = 4;
/// A mouth by what wins there: the river (long fingers), the waves (a smooth arc), the tides (a funnel with long islands); or drowned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MouthKind {
    River,
    Wave,
    Tide,
    Estuary,
}

/// The slope over which a river of so much flow braids, `BRAID × Q^−0.44` (Leopold and Wolman); its channel's, as much less than its valley's as it winds;
/// so much of it without plants to hold its banks.
pub const BRAID: f64 = 0.012;
pub const SINUOUS: f64 = 2.0;
pub const BARE_BANKS: f64 = 0.3;
/// So flat, in so wet a lowland, rivers run in several stable channels round wooded islands: its slope, its rain (m a year), its height, m.
const ANASTOMOSED: (f64, f64, f64) = (6e-5, 1.2, 200.0);
/// A river cut into its range's rock runs straight: so mountainous, its valley's floor no wider than so many of its widths.
const BEDROCK: (f64, f64) = (0.45, 6.0);
/// Rivers that make a delta or an estuary the map shows, m³/s; how far a funnel or an estuary goes in, km for each root of those; the least and the most a
/// mouth reaches, m.
pub const MOUTH_FLOW: f64 = 300.0;
const FUNNEL: f64 = 1.1;
const REACHES: [f64; 2] = [5000.0, 200_000.0];
/// A delta is its river's rock since the sea stood still, laid in water so deep, km; of its reach squared, what a wave's covers (half an oval, 0.55 as far
/// out as along its coast) and what a river's does (its fingers and the land between), as `rules/tileShapes.wgsl` draws them.
pub const LAID: f64 = 0.03;
pub const COVERS: [f64; 2] = [0.86, 0.55];
/// Tides that make a funnel of its mouth, against Earth's; how much its coast raises them; floods so big that the river wins.
pub const TIDAL: f64 = 1.2;
pub const COAST_TIDES: [f64; 2] = [0.3, 1.7];
const RIVER_WINS: f64 = 8000.0;
/// A fan: where a valley this mountainous opens on land this flat; its area from its basin's, wearing so fast, mm a year; its radius, m.
struct FanRule {
    from: f64,
    onto: f64,
    area: f64,
    wears: f64,
    least: f64,
    most: f64,
}
const FAN: FanRule = FanRule { from: 0.4, onto: 0.2, area: 0.5, wears: 0.05, least: 1000.0, most: 20_000.0 };
/// How much of a lake district is lake: the ice's, the frozen ground's.
const GLACIAL_SHARE: f64 = 0.12;
const THAW_SHARE: f64 = 0.07;
/// Of the streams that begin in its once icy mountains, how many begin in a tarn.
const TARNS: f64 = 0.45;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mouth {
    pub cell: u32,
    pub kind: MouthKind,
    pub flow: f64,
    pub radius: f64,
    pub fingers: Vec<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fan {
    pub cell: u32,
    pub radius: f64,
    pub slope: f64,
    pub dry: bool,
}
/// Each cell's river's pattern; its mouths at the sea, its fans at range fronts, and which each cell has (-1 none); its lake district (0 none, 1 the ice's, 2
/// the frozen ground's) and how much of it is lake.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shapes {
    pub pattern: Vec<u8>,
    pub mouths: Vec<Mouth>,
    pub fans: Vec<Fan>,
    pub mouth_of: Vec<i32>,
    pub fan_of: Vec<i32>,
    pub district: Vec<u8>,
    pub lake_share: Vec<f32>,
    /// Of its streams, how many begin in a tarn: where its old ice lay in mountains (rust-plan/24, RW7).
    #[serde(skip)]
    pub tarns: Vec<f32>,
}

/// What its rivers' and lakes' shapes come from: its ground, its climate (its year's and its summer's warmth, °C), whether plants hold its banks, its tides
/// against Earth's, where its last ice age's ice lay.
pub struct ShapeFacts<'a> {
    pub grid: &'a Grid,
    pub radius_km: f64,
    /// m² for each of the grid's units.
    pub per_area: f64,
    pub ground: &'a [f32],
    pub mountains: &'a [f32],
    pub rain: &'a [f32],
    pub warmth: &'a [f32],
    pub summer: &'a [f32],
    pub plants: bool,
    pub tides: f64,
    pub ice_lay: &'a [u8],
}

/// A cell's hash, 0 to 1 (a number of its own).
pub fn hash_of(c: usize, n: u32) -> f64 {
    mark_hash(c, n + 1)
}

/// Its rivers' patterns, mouths and fans, its lake districts.
pub fn shapes_of(w: &Water, v: &Valleys, f: &ShapeFacts<'_>) -> Shapes {
    let n = w.down.len();
    // (What each cell drains, m²: its own and all above it.)
    let mut drains = vec![0.0f64; n];
    for c in w.order.iter().rev().map(|c| *c as usize) {
        drains[c] += f.grid.area(c) * f.per_area;
        if let Some(d) = w.next(c) {
            drains[d] += drains[c];
        }
    }
    // (Whether a glacier lies just above it: its outwash plain braids, in front of the ice.)
    let mut iced = vec![false; n];
    for c in (0..n).filter(|c| v.glacial[*c] != 0) {
        if let Some(d) = w.next(c).filter(|d| v.glacial[*d] == 0) {
            iced[d] = true;
        }
    }
    let mut s = Shapes { pattern: vec![0; n], mouth_of: vec![-1; n], fan_of: vec![-1; n], ..Shapes::default() };
    for c in (0..n).filter(|c| !w.is_ocean(*c) && w.lake[*c] < 0 && v.runs(*c) && w.flow[*c] > 0.0) {
        let d = w.next(c);
        let Some(to) = d.or(usize::try_from(w.into[c]).ok()) else { continue };
        s.pattern[c] = f.pattern(w, v, c, (d, to), iced[c]);
        if d.is_none() && w.is_ocean(to) && f64::from(w.flow[c]) >= MOUTH_FLOW {
            s.mouth_of[c] = s.mouths.len() as i32;
            s.mouths.push(f.mouth(f64::from(w.flow[c]), f64::from(v.mouth[c]) < -5.0, c, (drains[c], f64::from(w.silt[c]))));
        }
        if let Some(d) = d
            && f64::from(f.mountains[c]) >= FAN.from
            && f64::from(f.mountains[d]) <= FAN.onto
            && !w.is_ocean(d)
            && w.lake[d] < 0
            && f.ground[d] > 0.0
        {
            s.fan_of[c] = s.fans.len() as i32;
            s.fans.push(f.fan(c, (drains[c], f64::from(w.silt[c])), f64::from(f.rain[d]) < 0.4));
        }
    }
    let districts: Vec<(u8, f32)> = (0..n).map(|c| if w.is_ocean(c) || w.lake[c] >= 0 { (0, 0.0) } else { f.district(c) }).collect();
    (s.district, s.lake_share) = districts.into_iter().unzip();
    s.tarns = (0..n).map(|c| if w.is_ocean(c) || w.lake[c] >= 0 || f.ground[c] <= 0.0 { 0.0 } else { f.tarns(c) }).collect();
    s
}

impl ShapeFacts<'_> {
    fn pattern(&self, w: &Water, v: &Valleys, c: usize, (d, to): (Option<usize>, usize), iced: bool) -> u8 {
        let (flow, bed) = (f64::from(w.flow[c]), f64::from(v.bed[c]));
        let below = match d {
            Some(d) if v.runs(d) => f64::from(v.bed[d]),
            Some(_) => bed,
            None => f64::from(v.mouth[c]),
        };
        let slope = (bed - below).max(0.0) / (self.grid.angle(c, to) * self.radius_km * 1000.0).max(1.0);
        let braids = BRAID * sums::pow(flow, -0.44) * (if self.plants { 1.0 } else { BARE_BANKS });
        let mountains = f64::from(self.mountains[c]);
        match () {
            () if mountains > BEDROCK.0 && f64::from(v.floor[c]) * 2.0 + 0.5 * f64::from(v.trough[c]) < BEDROCK.1 * width_of(flow) => STRAIGHT,
            () if slope / SINUOUS > braids || (iced && mountains < BEDROCK.0) => BRAIDED,
            () if !self.plants => STRAIGHT,
            () if slope < ANASTOMOSED.0 && f64::from(self.rain[c]) > ANASTOMOSED.1 && f64::from(self.ground[c]) < ANASTOMOSED.2 => ANASTOMOSING,
            () => MEANDERING,
        }
    }
    /// A delta where its rock is laid faster than the sea takes it, else (drowned at its last ice age, not yet filled) an estuary. What it drains, m², and
    /// the rock it brings, km³ a year.
    fn mouth(&self, flow: f64, drowned: bool, c: usize, (drains, load): (f64, f64)) -> Mouth {
        // (How far the tide keeps its funnel open: farther below mountains.)
        let carries = 0.35 + 0.65 * smooth(0.0, 0.5, f64::from(self.mountains[c]) + 0.5 * smooth(0.0, 1.0, sums::log10(drains / 1e9 + 1.0)));
        let tides = self.tides * (COAST_TIDES[0] + (COAST_TIDES[1] - COAST_TIDES[0]) * hash_of(c, 0));
        let kind = match () {
            () if drowned => MouthKind::Estuary,
            () if tides >= TIDAL => MouthKind::Tide,
            () if flow >= RIVER_WINS && tides < 1.0 => MouthKind::River,
            () => MouthKind::Wave,
        };
        let built = |covers: f64| sums::sqrt(load * SEA_ROSE / LAID / covers) * 1000.0;
        let radius = match kind {
            MouthKind::Wave => built(COVERS[0]),
            MouthKind::River => built(COVERS[1]),
            _ => FUNNEL * 1000.0 * sums::sqrt(flow) * carries * (if drowned { 0.5 } else { 1.0 }),
        };
        let radius = radius.clamp(REACHES[0], REACHES[1]);
        let count = 3 + (hash_of(c, 1) * 3.0) as u32;
        let finger = |k: u32| ((f64::from(k) + 0.5) / f64::from(count) - 0.5) * 1.7 + (hash_of(c, 2 + k) - 0.5) * 0.35;
        let fingers = if kind == MouthKind::River { (0..count).map(finger).collect() } else { Vec::new() };
        Mouth { cell: c as u32, kind, flow, radius, fingers }
    }
    /// Where its valley opens from its range on a flat basin (in dry lands, joined along the front: bajadas).
    fn fan(&self, c: usize, (drains, load): (f64, f64), dry: bool) -> Fan {
        // (As much rock as its basin gives; each its own by a little, its storms not the next one's.)
        let wears = load * 1e6 / (drains / 1e6);
        let gives = sums::sqrt(wears / FAN.wears).clamp(0.6, 1.25);
        let area = FAN.area * sums::pow(drains / 1e6, 0.9);
        let radius = ((sums::sqrt((2.0 * area) / PI) * 1000.0).min(FAN.most) * gives * (0.63 + 0.19 * hash_of(c, 9))).max(FAN.least);
        // (The smaller, the steeper: some 10° at 1 km, 2° at 20.)
        let slope = sums::tan(((10.0 - 8.0 * smooth(FAN.least, FAN.most, radius)) * PI) / 180.0);
        Fan { cell: c as u32, radius, slope, dry }
    }
    /// How many of its streams begin in a tarn: where its old ice lay in mountains, which its summers have bared; none where its glaciers still lie, as far down as they are fed
    /// (`glacierReach`, iceYears.wgsl): one ran through a lake it had left (2026-12-29).
    fn tarns(&self, c: usize) -> f32 {
        let (m, summer) = (f64::from(self.mountains[c]), f64::from(self.summer[c]));
        let rain = f64::from(self.rain[c]);
        let bared = 2.0 + 5.0 * smooth(0.2, 1.5, rain);
        if self.ice_lay[c] == 0 { 0.0 } else { (TARNS * smooth(0.25, 0.45, m) * smooth(bared, bared + 2.0, summer) * smooth(0.1, 0.4, rain)) as f32 }
    }
    /// The ice's where its ice sheets lay and the land is low, the frozen ground's where it thaws each summer on flat land.
    fn district(&self, c: usize) -> (u8, f32) {
        let (m, summer) = (f64::from(self.mountains[c]), f64::from(self.summer[c]));
        if self.ground[c] <= 0.0 {
            (0, 0.0)
        } else if self.ice_lay[c] != 0 && m < 0.35 && summer > -1.0 {
            (1, (GLACIAL_SHARE * (1.0 - smooth(0.1, 0.35, m))) as f32)
        } else if self.warmth[c] < -2.0 && summer > 0.0 && m < 0.2 && f64::from(self.rain[c]) > 0.2 {
            (2, (THAW_SHARE * (1.0 - smooth(0.05, 0.2, m)) * smooth(0.0, 3.0, summer)) as f32)
        } else {
            (0, 0.0)
        }
    }
}
