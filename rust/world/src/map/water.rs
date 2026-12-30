use core::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

use base::sums;
use serde::Serialize;

use super::ways::{Grid, beside};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LakeKind {
    Rift,
    Ice,
    Basin,
}
/// A hollow the flood found, filled to its rim: the cell it spills over (-1 none), how high its rim and its water stand (m over the sea), its area full and
/// now (km²), what comes in and goes out (m³/s), how much of it its rivers have filled; whether under ice, closed and salt, a salt flat, a filled plain.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lake {
    pub cells: Vec<u32>,
    pub outlet: i32,
    pub kind: LakeKind,
    pub rim: f64,
    pub level: f64,
    pub full: f64,
    pub area: f64,
    pub inflow: f64,
    pub outflow: f64,
    pub silted: f64,
    pub frozen: bool,
    pub closed: bool,
    pub flat: bool,
    pub plain: bool,
}

/// What made a cell's hollows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hollow {
    #[default]
    Basin,
    Ice,
    Rift,
}
/// How long since its ice left a hollow it scoured, years; the widest it can have dug, km².
pub const ICE_LEFT: f64 = 15_000.0;
pub const DUG: f64 = 250_000.0;
/// A lake with no way out that fills so much of its hollow has spilled over it in wetter ages, and cut its way out since (Lake Bonneville's flood).
pub const SPILLED: f64 = 0.5;
/// How long a basin between ranges, or a rift, has been one, years; how fast a rift's floor sinks, mm a year.
pub const BASIN_AGE: f64 = 10_000_000.0;
pub const SINKING: f64 = 0.5;
/// How much of the rock it wears its rain (m a year) carries off: most where the land is semi-dry (Langbein and Schumm).
pub fn carrying(rain: f64) -> f64 {
    (2.0 * (rain / 0.3)) / (1.0 + sums::pow(rain / 0.3, 2.0))
}
/// What a place loses to the air of its rain, m a year (Budyko's curve, Fu's form), by what its sun and air could evaporate there.
pub fn evaporated(rain: f64, pet: f64) -> f64 {
    if rain <= 0.0 {
        return 0.0;
    }
    let dryness = pet / rain;
    rain * (1.0 + dryness - sums::pow(1.0 + sums::pow(dryness, 2.6), 1.0 / 2.6))
}

/// Numbers a cell of `Water::channels`: its standing water's depth (m), its salt (0 to 1), its flow (log10 of 1 + m³/s), whether it drains to no sea.
pub const WATER: usize = 4;

/// Each cell: where its water goes (-1: the sea), the sea's cell where it meets it; the flood's order, downstream first; its ground once its rivers' rock
/// settled; its runoff (m a year), the rock its rivers carry (km³ a year), its flow (m³/s), what it drains (km²), the longest way water comes (km); its
/// lake (-1 none); whether it reaches no sea, whether it is one.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Water {
    pub down: Vec<i32>,
    pub into: Vec<i32>,
    pub order: Vec<i32>,
    pub ground: Vec<f32>,
    pub runoff: Vec<f32>,
    pub silt: Vec<f32>,
    pub flow: Vec<f32>,
    pub drains: Vec<f32>,
    pub longest: Vec<f32>,
    pub lake: Vec<i32>,
    pub lakes: Vec<Lake>,
    pub closed: Vec<u8>,
    pub ocean: Vec<u8>,
    pub channels: Vec<f32>,
}
impl Water {
    /// The lake a cell is in.
    pub fn lake_of(&self, c: usize) -> Option<&Lake> {
        usize::try_from(self.lake[c]).ok().map(|l| &self.lakes[l])
    }
    pub fn is_ocean(&self, c: usize) -> bool {
        self.ocean[c] != 0
    }
    /// Whether water stands there.
    pub fn stands(&self, c: usize) -> bool {
        self.channels[c * WATER] > 0.0
    }
    /// Whether it is a lake's cell its water leaves it by, into a cell of land.
    pub fn leaves_lake(&self, c: usize) -> bool {
        !self.is_ocean(c) && self.stands(c) && self.next(c).is_some_and(|d| !self.stands(d) && !self.is_ocean(d))
    }
    /// The cell its water goes to.
    pub fn next(&self, c: usize) -> Option<usize> {
        usize::try_from(self.down[c]).ok()
    }
}

/// Open water evaporates a little more than the land round it.
const OPEN: f64 = 1.2;
/// A sea of at least this share of the planet is an ocean; smaller, a hollow under the sea's level.
const OCEAN: f64 = 0.003;
/// A closed lake under this share of its hollow's lowest cell is a salt flat.
const FLAT: f64 = 0.3;
/// How uneven the ground under a filled hollow is taken to be, m (its water's way only).
const UNEVEN: f64 = 30.0;
/// How much a place's water keeps to the steepest way: its pull down each lower neighbour is its slope times this and a hash from 0 to 1.
const ASIDE: f64 = 0.6;
const YEAR: f64 = 365.25 * 86_400.0;

/// What a map's water comes from, cell by cell: its height over the sea (m), its rain (m a year), its summer's warmth (°C), what its sun and air could
/// evaporate (m a year), what made its hollows, how fast its rock wears where water runs (mm a year); whether water runs there at all.
pub struct WaterFacts<'a> {
    pub grid: &'a Grid,
    pub over: &'a [f32],
    pub rain: &'a [f32],
    pub summer: &'a [f32],
    pub pet: &'a [f32],
    pub kind: &'a [Hollow],
    pub wear: &'a [f32],
    pub liquid: bool,
    pub km: f64,
}

/// The seas big enough to be oceans, where rivers end (none so big: the biggest): 1 for an ocean's cell.
pub fn oceans_of(over: &[f32], grid: &Grid) -> Vec<u8> {
    let n = over.len();
    let (mut ocean, mut seen) = (vec![0; n], vec![false; n]);
    let (mut biggest, mut most) = (Vec::new(), 0.0);
    for c in 0..n {
        if seen[c] || over[c] > 0.0 {
            continue;
        }
        seen[c] = true;
        let (mut part, mut area, mut k) = (vec![c], 0.0, 0);
        while k < part.len() {
            let a = part[k];
            k += 1;
            area += grid.area(a);
            for b in beside(&grid.neighbours, a) {
                if !seen[b] && over[b] <= 0.0 {
                    seen[b] = true;
                    part.push(b);
                }
            }
        }
        if area >= OCEAN * grid.total {
            part.iter().for_each(|a| ocean[*a] = 1);
        }
        if area > most {
            (biggest, most) = (part, area);
        }
    }
    if most < OCEAN * grid.total {
        biggest.iter().for_each(|a| ocean[*a] = 1);
    }
    ocean
}

/// A cell waiting for the flood: the lowest first; in a filled hollow by the ground under it, so that its water gathers along its lowest line; then by
/// when it came (across a true flat, the nearest to its way out first).
struct Waits {
    z: f64,
    under: f64,
    came: u32,
    cell: usize,
}
impl Ord for Waits {
    fn cmp(&self, o: &Waits) -> Ordering {
        o.z.total_cmp(&self.z).then(o.under.total_cmp(&self.under)).then(o.came.cmp(&self.came))
    }
}
impl PartialOrd for Waits {
    fn partial_cmp(&self, o: &Waits) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl PartialEq for Waits {
    fn eq(&self, o: &Waits) -> bool {
        self.came == o.came
    }
}
impl Eq for Waits {}

struct Run<'a> {
    f: &'a WaterFacts<'a>,
    n: usize,
    /// Each cell's height once its hollow is filled.
    filled: Vec<f64>,
    /// The rock its rivers carry, in 64 bits until it is told.
    silt: Vec<f64>,
    /// Where its water ends on a world without a sea.
    low: Option<usize>,
    w: Water,
}

pub fn water_of(f: &WaterFacts<'_>) -> Water {
    let n = f.over.len();
    // (A zero is a zero, whichever its sign: the flood's order hangs on it.)
    let filled = f.over.iter().map(|v| sums::round(f64::from(*v)) + 0.0).collect();
    let w = Water { down: vec![-1; n], into: vec![-1; n], lake: vec![-1; n], order: Vec::with_capacity(n), ocean: oceans_of(f.over, f.grid), ..Water::default() };
    let mut r = Run { f, n, filled, silt: Vec::new(), low: None, w };
    r.runoff();
    r.flood();
    r.gather();
    r.flows();
    r.hollows();
    r.settle();
    r.drains();
    r.close();
    r.channels();
    r.w.silt = r.silt.iter().map(|v| *v as f32).collect();
    r.w
}

impl Run<'_> {
    fn km(&self, c: usize) -> f64 {
        (self.f.grid.area(c) / self.f.grid.total) * 4.0 * core::f64::consts::PI * self.f.km * self.f.km
    }
    fn over(&self, c: usize) -> f64 {
        f64::from(self.f.over[c])
    }
    fn length(&self, a: usize, b: usize) -> f64 {
        self.f.grid.angle(a, b) * self.f.km
    }
    /// Only where its summer thaws what falls (else it stays, ice).
    fn runoff(&mut self) {
        let f = self.f;
        let of = |c: usize| {
            if !f.liquid || self.w.ocean[c] != 0 || f.summer[c] <= 0.0 {
                return 0.0;
            }
            let rain = f64::from(f.rain[c]);
            (rain - evaporated(rain, f64::from(f.pet[c]))).max(0.0) as f32
        };
        self.w.runoff = (0..self.n).map(of).collect();
    }
    /// In from its oceans (none: from its lowest place), each cell reached from the lowest one round it (Barnes et al. 2014).
    fn flood(&mut self) {
        let uneven = |c: usize| UNEVEN * (f64::from((c as u32 + 1).wrapping_mul(0x9e37_79b1)) / 4_294_967_296.0 - 0.5);
        let mut done = vec![false; self.n];
        let (mut heap, mut came) = (BinaryHeap::with_capacity(self.n), 0);
        let mut push = |heap: &mut BinaryHeap<Waits>, z: f64, over: f64, cell: usize| {
            heap.push(Waits { z, under: over + uneven(cell), came, cell });
            came += 1;
        };
        for c in (0..self.n).filter(|c| self.w.ocean[*c] != 0) {
            done[c] = true;
            push(&mut heap, self.filled[c], self.over(c), c);
        }
        if heap.is_empty() {
            let low = (1..self.n).fold(0, |low, c| if self.filled[c] < self.filled[low] { c } else { low });
            done[low] = true;
            push(&mut heap, self.filled[low], self.over(low), low);
            self.low = Some(low);
        }
        while let Some(Waits { cell: c, .. }) = heap.pop() {
            self.w.order.push(c as i32);
            let sea = self.w.ocean[c] != 0;
            for b in beside(&self.f.grid.neighbours, c) {
                if done[b] {
                    continue;
                }
                done[b] = true;
                self.filled[b] = self.filled[b].max(self.filled[c]);
                if sea {
                    self.w.into[b] = c as i32
                } else {
                    self.w.down[b] = c as i32
                }
                push(&mut heap, self.filled[b], self.over(b), b);
            }
        }
    }
    /// Its rivers gather: off its hollows each place's water goes to one of the places lower round it, the steepest way most often, by the place's hash now
    /// and then a little aside (Scheidegger's model): always to a lower place, so that the flood's order still runs downstream first.
    fn gather(&mut self) {
        for c in 0..self.n {
            if self.w.ocean[c] != 0 || self.filled[c] > self.over(c) + 0.5 || self.w.down[c] < 0 {
                continue;
            }
            let (mut best, mut most) = (self.w.down[c], -1.0);
            for b in beside(&self.f.grid.neighbours, c) {
                if self.w.ocean[b] != 0 || self.filled[b] >= self.filled[c] {
                    continue;
                }
                let slope = (self.filled[c] - self.filled[b]) / self.length(c, b).max(1e-6);
                let (p, q) = ((c as u32 + 1).wrapping_mul(0x85eb_ca6b), (b as u32 + 1).wrapping_mul(0xc2b2_ae35));
                let pull = slope * (ASIDE + f64::from((p ^ q ^ 2050).wrapping_mul(0x27d4_eb2f)) / 4_294_967_296.0);
                if pull > most {
                    (best, most) = (b as i32, pull);
                }
            }
            self.w.down[c] = best;
        }
    }
    /// The flows and the rock they carry, from the farthest up.
    fn flows(&mut self) {
        let runoff = |c: usize| f64::from(self.w.runoff[c]);
        self.w.flow = (0..self.n).map(|c| ((runoff(c) * self.km(c) * 1e6) / YEAR) as f32).collect();
        let silt = |c: usize| if runoff(c) > 0.0 { (f64::from(self.f.wear[c]) / 1e6) * carrying(f64::from(self.f.rain[c])) * self.km(c) } else { 0.0 };
        self.silt = (0..self.n).map(silt).collect();
        for k in (0..self.n).rev() {
            let c = self.w.order[k] as usize;
            let Some(d) = self.w.next(c).filter(|_| self.w.ocean[c] == 0) else { continue };
            self.w.flow[d] = (f64::from(self.w.flow[d]) + f64::from(self.w.flow[c])) as f32;
            self.silt[d] += self.silt[c];
        }
    }
    fn hollow(&self, cells: Vec<u32>, outlet: i32, rim: f64) -> Lake {
        let most = |k: Hollow| 2 * cells.iter().filter(|a| self.f.kind[**a as usize] == k).count() >= cells.len();
        let full = cells.iter().fold(0.0, |s, a| s + self.km(*a as usize));
        let kind = match () {
            () if most(Hollow::Rift) => LakeKind::Rift,
            () if most(Hollow::Ice) && full <= DUG => LakeKind::Ice,
            () => LakeKind::Basin,
        };
        let (area, inflow, outflow, silted) = (0.0, 0.0, 0.0, 0.0);
        Lake { cells, outlet, kind, rim, level: rim, full, area, inflow, outflow, silted, frozen: false, closed: false, flat: false, plain: false }
    }
    /// The cells the flood filled over their ground, each group of them one, spilling over the cell its water leaves by.
    fn hollows(&mut self) {
        if !self.f.liquid {
            return;
        }
        // (Without a sea, where all its water ends: a lake with no way out.)
        if let Some(low) = self.low {
            self.w.lake[low] = 0;
            let l = self.hollow(vec![low as u32], -1, self.filled[low]);
            self.w.lakes.push(Lake { closed: true, ..l });
        }
        let under = |r: &Self, c: usize| r.w.lake[c] < 0 && r.w.ocean[c] == 0 && r.filled[c] > r.over(c) + 0.5;
        for c in 0..self.n {
            if !under(self, c) {
                continue;
            }
            let id = self.w.lakes.len() as i32;
            let (mut cells, mut k) = (vec![c as u32], 0);
            self.w.lake[c] = id;
            while k < cells.len() {
                for b in beside(&self.f.grid.neighbours, cells[k] as usize) {
                    if under(self, b) && self.filled[b] == self.filled[c] {
                        self.w.lake[b] = id;
                        cells.push(b as u32);
                    }
                }
                k += 1;
            }
            let mut outlet = c as i32;
            while outlet >= 0 && self.w.lake[outlet as usize] == id {
                outlet = self.w.down[outlet as usize];
            }
            let l = self.hollow(cells, outlet, self.filled[c]);
            self.w.lakes.push(l);
        }
    }
    /// Each hollow, the farthest up first: a lake while its basin keeps it full, else shrunk to where what evaporates off it is what comes in.
    fn settle(&mut self) {
        self.w.ground = self.f.over.to_vec();
        let mut at = vec![0; self.n];
        for (k, c) in self.w.order.iter().enumerate() {
            at[*c as usize] = k as i32;
        }
        let mut lakes = core::mem::take(&mut self.w.lakes);
        let far = |l: &Lake| if l.outlet >= 0 { at[l.outlet as usize] } else { -1 };
        let mut first: Vec<usize> = (0..lakes.len()).collect();
        first.sort_by_key(|l| -far(&lakes[*l]));
        for id in first {
            let l = &mut lakes[id];
            let (lost, kept) = self.settle_one(l);
            // (What it loses never reaches the land below it, nor what settles in it.)
            let mut c = l.outlet;
            while c >= 0 && (lost > 0.0 || kept > 0.0) {
                let d = c as usize;
                self.w.flow[d] = (f64::from(self.w.flow[d]) - lost).max(0.0) as f32;
                self.silt[d] = (self.silt[d] - kept).max(0.0);
                c = self.w.down[d];
            }
        }
        if lakes.iter().any(|l| l.closed) {
            self.reorder();
        }
        self.w.lakes = lakes;
    }
    /// The flood's order again, downstream first, once some hollows' ways were turned: as it was but where a place now comes before the one its water goes to.
    fn reorder(&mut self) {
        let (was, mut put) = (core::mem::take(&mut self.w.order), vec![false; self.n]);
        let mut way = Vec::new();
        for c in was {
            let mut at = Some(c as usize);
            while let Some(a) = at.filter(|a| !put[*a]) {
                put[a] = true;
                way.push(a as i32);
                at = self.w.next(a);
            }
            self.w.order.extend(way.drain(..).rev());
        }
    }
    /// What of its inflow a hollow loses to the air, what of its rivers' rock it keeps.
    fn settle_one(&mut self, l: &mut Lake) -> (f64, f64) {
        let exits = || l.cells.iter().map(|c| *c as usize).filter(|c| self.w.down[*c] == l.outlet || self.w.down[*c] < 0);
        let inflow = exits().fold(0.0, |s, c| s + f64::from(self.w.flow[c]));
        let brought = exits().fold(0.0, |s, c| s + self.silt[c]);
        let mean = |v: &[f32]| l.cells.iter().fold(0.0, |s, c| s + f64::from(v[*c as usize])) / l.cells.len() as f64;
        let (summer, pet, rain) = (mean(self.f.summer), mean(self.f.pet), mean(self.f.rain));
        l.inflow = inflow;
        if summer <= 0.0 {
            // Under its ice today: no lake; its water goes on as ice.
            l.frozen = true;
            l.outflow = l.inflow;
            return (0.0, 0.0);
        }
        let net = (OPEN * pet - rain).max(0.0);
        let mut low_first: Vec<usize> = l.cells.iter().map(|c| *c as usize).collect();
        low_first.sort_by(|a, b| (self.over(*a) + 0.0).total_cmp(&(self.over(*b) + 0.0)).then(a.cmp(b)));
        if l.inflow >= SPILLED * ((net * l.full * 1e6) / YEAR) && !l.closed {
            self.spills(l, &low_first, net, brought)
        } else {
            self.closes(l, &low_first, net);
            self.turns(l, &low_first);
            (l.inflow, brought)
        }
    }
    /// Kept full, spilling over, fresh; what its rivers brought, more than a rift's sinking makes room for, built out from its shallows to its rim.
    fn spills(&mut self, l: &mut Lake, low_first: &[usize], net: f64, brought: f64) -> (f64, f64) {
        let years = if l.kind == LakeKind::Ice { ICE_LEFT } else { BASIN_AGE };
        let sinks = if l.kind == LakeKind::Rift { (SINKING / 1e6) * l.full } else { 0.0 };
        let mut left = (brought - sinks).max(0.0) * years * 1000.0;
        let room = l.cells.iter().fold(0.0, |s, c| s + (l.rim - self.over(*c as usize)) * self.km(*c as usize));
        l.silted = (left / room.max(1e-9)).min(1.0);
        for c in low_first.iter().rev() {
            if left <= 0.0 {
                break;
            }
            let fills = left.min((l.rim - self.over(*c)) * self.km(*c));
            self.w.ground[*c] = (self.over(*c) + fills / self.km(*c)) as f32;
            left -= fills;
        }
        let holds = |s: f64, c: &u32| if f64::from(self.w.ground[*c as usize]) < l.rim - 0.5 { s + self.km(*c as usize) } else { s };
        l.area = l.cells.iter().fold(0.0, holds);
        l.plain = l.area == 0.0;
        // (One that spilled over in a wetter age, and has not filled since: all it gets today goes to the air.)
        let lost = l.inflow.min((net * l.area * 1e6) / YEAR);
        l.outflow = l.inflow - lost;
        (lost, if l.plain { 0.0 } else { brought })
    }
    /// Closed: as big as its inflow can keep, filling its hollow from its lowest cells; salt; hardly any, a salt flat.
    fn closes(&self, l: &mut Lake, low_first: &[usize], net: f64) {
        l.closed = true;
        let want = if net > 0.0 { (l.inflow * YEAR) / (net * 1e6) } else { l.full };
        let lowest = low_first[0];
        let mut area = 0.0;
        l.level = self.over(lowest);
        for c in low_first {
            if area >= want {
                break;
            }
            area += self.km(*c);
            l.level = self.over(*c);
        }
        l.area = l.full.min(want);
        l.flat = want < FLAT * self.km(lowest);
        if l.flat {
            l.level = self.over(lowest);
        }
    }
    /// Its hollow's dry land drained to it, none of it over its rim any more: from its water in, each place's to the lowest one round it nearer the lake (as `flood`); a lesser
    /// hollow on the way filled with what its rivers brought, level with its way out. What flows and what is carried there is told anew, down to the lake, where it ends.
    fn turns(&mut self, l: &Lake, low_first: &[usize]) {
        let own = |c: usize| self.w.lake[c] == self.w.lake[low_first[0]];
        // (What came in from outside the hollow, and each place's own: all it had, less what the hollow's places above it gave it.)
        let gives = |v: &dyn Fn(usize) -> f64| -> Vec<f64> {
            let mut came: Vec<(usize, f64)> = low_first.iter().map(|c| (*c, v(*c))).collect();
            came.sort_by_key(|c| c.0);
            for c in low_first {
                let below = self.w.next(*c).and_then(|d| came.binary_search_by_key(&d, |c| c.0).ok());
                below.into_iter().for_each(|k| came[k].1 -= v(*c));
            }
            low_first.iter().map(|c| came.binary_search_by_key(c, |c| c.0).map_or(0.0, |k| came[k].1.max(0.0))).collect()
        };
        let (flow, silt) = (gives(&|c| f64::from(self.w.flow[c])), gives(&|c| self.silt[c]));
        let mut heap = BinaryHeap::with_capacity(low_first.len());
        let mut done = BTreeSet::new();
        let (mut down, mut order, mut came) = (Vec::new(), Vec::new(), 0);
        for c in low_first.iter().filter(|c| self.over(**c) <= l.level) {
            done.insert(*c);
            down.push((*c, -1));
            heap.push(Waits { z: l.level, under: self.over(*c), came, cell: *c });
            came += 1;
        }
        while let Some(Waits { cell: c, z, .. }) = heap.pop() {
            order.push((c, z));
            for b in beside(&self.f.grid.neighbours, c).filter(|b| own(*b)) {
                if done.insert(b) {
                    down.push((b, c as i32));
                    heap.push(Waits { z: z.max(self.over(b)), under: self.over(b), came, cell: b });
                    came += 1;
                }
            }
        }
        down.into_iter().for_each(|(c, d)| (self.w.down[c], self.w.into[c]) = (d, -1));
        for (k, c) in low_first.iter().enumerate() {
            (self.w.flow[*c], self.silt[*c]) = (flow[k] as f32, silt[k]);
        }
        for (c, z) in order.into_iter().rev() {
            if z > l.level {
                self.w.ground[c] = self.w.ground[c].max(z as f32);
            }
            if let Some(d) = self.w.next(c) {
                self.w.flow[d] = (f64::from(self.w.flow[d]) + f64::from(self.w.flow[c])) as f32;
                self.silt[d] += self.silt[c];
            }
        }
    }
    /// What each place drains and how far its water has come, never on past a closed lake, where it ends.
    fn drains(&mut self) {
        self.w.drains = (0..self.n).map(|c| if self.w.ocean[c] != 0 { 0.0 } else { self.km(c) as f32 }).collect();
        self.w.longest = vec![0.0; self.n];
        for k in (0..self.n).rev() {
            let c = self.w.order[k] as usize;
            let Some(d) = self.w.next(c).filter(|_| self.w.ocean[c] == 0) else { continue };
            if self.w.lake_of(c).is_some_and(|l| l.closed) && self.w.lake[d] != self.w.lake[c] {
                continue;
            }
            self.w.drains[d] = (f64::from(self.w.drains[d]) + f64::from(self.w.drains[c])) as f32;
            self.w.longest[d] = f64::from(self.w.longest[d]).max(f64::from(self.w.longest[c]) + self.length(c, d)) as f32;
        }
    }
    /// The land that drains to no sea: whatever's way down ends in a closed lake.
    fn close(&mut self) {
        self.w.closed = vec![0; self.n];
        for k in 0..self.n {
            let c = self.w.order[k] as usize;
            if self.w.ocean[c] != 0 || !self.f.liquid {
                continue;
            }
            if self.w.lake_of(c).is_some_and(|l| l.closed) {
                self.w.closed[c] = 1;
            } else if let Some(d) = self.w.next(c) {
                self.w.closed[c] = self.w.closed[d];
            }
        }
    }
    fn channels(&mut self) {
        let of = |c: usize| {
            let l = self.w.lake_of(c);
            let open = l.filter(|l| !l.flat && !l.plain && !l.frozen);
            [
                open.map_or(0.0, |l| sums::round(l.level - f64::from(self.w.ground[c])).max(0.0)) as f32,
                if l.is_some_and(|l| l.closed && self.over(c) <= l.level) { 1.0 } else { 0.0 },
                (sums::round(sums::log10(1.0 + f64::from(self.w.flow[c])) * 1000.0) / 1000.0) as f32,
                f32::from(self.w.closed[c]),
            ]
        };
        self.w.channels = (0..self.n).flat_map(of).collect();
    }
}
