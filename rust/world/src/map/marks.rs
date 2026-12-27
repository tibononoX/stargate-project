use base::sums;
use rules::history::{History, IceAges};
use serde::Serialize;

use super::climate::{Winds, desert, dry, rotting};
use super::water::Water;
use super::ways::{Grid, beside, cell_of, unit};

/// Terraces: a step for so much of its sea's fall, between `least` and `most` m; by rivers of `flow` m³/s and more.
pub struct Terraces {
    pub of_fall: f64,
    pub of_long_sea: f64,
    pub least: f64,
    pub most: f64,
    pub steps: i32,
    pub flow: f64,
}
pub const TERRACES: Terraces = Terraces { of_fall: 0.25, of_long_sea: 0.15, least: 10.0, most: 40.0, steps: 4, flow: 50.0 };
/// Raised beaches, up to so high over its sea and a bench every so many m, by its ice ages; so many cells from its sea.
const BEACHES_MILD: (f64, f64) = (100.0, 20.0);
const BEACHES_STRONG: (f64, f64) = (300.0, 30.0);
const BEACHES_COAST: usize = 2;
/// Old shorelines: its dry closed basins' lakes stood `least` to `least + more` m higher, so many levels on the way down.
const SHORES_LEAST: f64 = 30.0;
const SHORES_MORE: f64 = 270.0;
const SHORES_BENCHES: f64 = 3.0;
/// Loess: so many m from each cell of its old ice's edge, of a desert (its deserts `big` km² in all), laid downwind over `reach` cells, `kept` left at each.
struct Loess {
    ice: f64,
    desert: f64,
    big: f64,
    reach: i32,
    kept: f64,
    most: f64,
    least: f64,
    rain: f64,
    mountains: f64,
}
const LOESS: Loess = Loess { ice: 90.0, desert: 25.0, big: 1_000_000.0, reach: 8, kept: 0.75, most: 300.0, least: 8.0, rain: 0.25, mountains: 0.45 };
/// Inselbergs: so far from its plates' edges (km), its land no more mountainous nor higher than these.
const INSELBERGS: (f64, f64, f64) = (1500.0, 0.15, 1200.0);
/// Canyons: a river of `flow` m³/s fed from wetter land across dry land over `over` m high, `run` cells in a row, where it can cut `least` m; its walls'
/// slope, its beds' thickness.
pub struct Canyons {
    pub flow: f64,
    pub rain: f64,
    pub over: f64,
    pub mountains: f64,
    pub run: usize,
    pub least: f64,
    pub deep: f64,
    pub side: f64,
    pub step: f64,
    pub step_more: f64,
}
pub const CANYONS: Canyons = Canyons { flow: 500.0, rain: 0.4, over: 600.0, mountains: 0.25, run: 2, least: 250.0, deep: 1800.0, side: 1.2, step: 100.0, step_more: 50.0 };
/// A dried sea: so small and so large of its seas, the land round it drier than `rain` m a year; its rivers cut `deep` to `deep + more` m under it.
struct Dried {
    least: f64,
    most: f64,
    rain: f64,
    deep: f64,
    more: f64,
}
const DRIED: Dried = Dried { least: 0.002, most: 0.15, rain: 0.5, deep: 600.0, more: 1400.0 };
/// Megafloods: `rare` of the rivers of `flow` m³/s its old ice's edge crossed; scoured so many cells down.
const FLOODS_RARE: f64 = 0.3;
const FLOODS_FLOW: f64 = 150.0;
const FLOODS_REACH: i32 = 5;

/// A cell's mark: none, terraces, raised beaches, old shorelines, loess, inselbergs, a canyon, a dried sea's gorge, a megaflood's scabland.
pub const MARKS: usize = 9;

/// Each cell's mark; its valleys' sides' steps, m (under 0: a canyon's walls); whether a canyon runs there; how far a dried sea's mouths were cut, m; its
/// benches: how much, from which level up, to which, one every so many m; its loess, m; its inselbergs and scablands, how much; how many cells of each.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Marks {
    pub kind: Vec<u8>,
    pub step: Vec<f32>,
    pub canyon: Vec<u8>,
    pub dried: Vec<f32>,
    pub bench: Vec<f32>,
    pub bench_base: Vec<f32>,
    pub bench_top: Vec<f32>,
    pub bench_step: Vec<f32>,
    pub loess: Vec<f32>,
    pub domes: Vec<f32>,
    pub scab: Vec<f32>,
    pub cells: Vec<u32>,
    pub basins: u32,
    pub canyons: u32,
    pub floods: u32,
}

/// What its marks are made from: its ground, m over its sea, its climate, its crust, how far its plates' nearest edge is (km), its water, where its
/// glaciers carved and its ice lay, its history, its wind; its rivers' beds had each that might run in a canyon (none: every river that might).
pub struct MarkFacts<'a> {
    pub grid: &'a Grid,
    /// km² for each of the grid's units.
    pub per_area: f64,
    pub ground: &'a [f32],
    pub mountains: &'a [f32],
    pub rain: &'a [f32],
    pub summer: &'a [f32],
    pub koppen: &'a [u8],
    pub crust: &'a [f32],
    pub edge: Option<&'a [f32]>,
    pub water: &'a Water,
    pub glacial: &'a [u8],
    pub ice_lay: &'a [u8],
    pub history: &'a History,
    pub winds: Winds,
    pub canyon_bed: Option<&'a [f32]>,
    /// Its canyons, where they are chosen already.
    pub canyons: Option<&'a CanyonRuns>,
}
/// Where its canyons run (1 a cell), their beds' steps there, how many they are.
#[derive(Clone, Debug, Default)]
pub struct CanyonRuns {
    pub canyon: Vec<u8>,
    pub step: Vec<f32>,
    pub many: u32,
}

/// A cell's own number 0 to 1.
pub fn mark_hash(c: usize, n: u32) -> f64 {
    let h = ((c as u32 + 1).wrapping_mul(0x9e37_79b1) ^ (2051 + n).wrapping_mul(0x632b_e5ab)).wrapping_mul(0x85eb_ca6b);
    f64::from(h) / 4_294_967_296.0
}

/// What a world's past climates left on its land, each where its conditions meet.
pub fn marks_of(f: &MarkFacts<'_>) -> Marks {
    let n = f.grid.len();
    let zero = || vec![0.0f32; n];
    let runs = f.canyons.cloned().unwrap_or_else(|| f.canyon_runs());
    let mut m = Marks {
        kind: vec![0; n],
        step: runs.step,
        canyon: runs.canyon,
        canyons: runs.many,
        dried: zero(),
        bench: zero(),
        bench_base: zero(),
        bench_top: zero(),
        bench_step: zero(),
        loess: zero(),
        domes: zero(),
        scab: zero(),
        ..Marks::default()
    };
    f.terraces(&mut m);
    if f.iced() {
        f.beaches(&mut m);
        f.shorelines(&mut m);
    }
    f.loess(&mut m);
    // Inselbergs: an old quiet continent's inside, warm and wet or wet for a season: its rock rotted deep, stripped to a plain with domes of sound rock.
    for c in (0..n).filter(|c| f.land(*c) && !f.wet(*c) && f.ice_lay[*c] == 0 && f.crust[*c] > 0.5 && rotting(f.koppen[*c])) {
        let far = f.edge.is_none_or(|e| f64::from(e[c]) >= INSELBERGS.0);
        if far && f64::from(f.mountains[c]) <= INSELBERGS.1 && f64::from(f.ground[c]) <= INSELBERGS.2 {
            m.domes[c] = 1.0;
        }
    }
    if f.history.may_have_dried {
        f.dried_seas(&mut m);
    }
    if f.history.ice_ages == IceAges::Strong {
        f.floods(&mut m);
    }
    // Each cell's mark, the rarer over the commoner.
    m.kind = (0..n)
        .map(|c| match () {
            () if m.scab[c] >= 0.5 => 8,
            () if m.dried[c] > 0.0 => 7,
            () if m.canyon[c] != 0 => 6,
            () if m.domes[c] > 0.0 => 5,
            () if m.bench[c] > 0.0 => {
                if m.bench_base[c] == 0.0 && f.ice_lay[c] != 0 {
                    2
                } else {
                    3
                }
            }
            () if m.loess[c] > 0.0 => 4,
            () if m.step[c] > 0.0 => 1,
            () => 0,
        })
        .collect();
    m.cells = vec![0; MARKS];
    for k in &m.kind {
        m.cells[usize::from(*k)] += 1;
    }
    m
}

impl MarkFacts<'_> {
    fn around(&self, c: usize) -> impl Iterator<Item = usize> + '_ {
        beside(&self.grid.neighbours, c)
    }
    fn land(&self, c: usize) -> bool {
        !self.water.is_ocean(c) && self.ground[c] > 0.0
    }
    fn wet(&self, c: usize) -> bool {
        self.water.lake[c] >= 0 && self.water.stands(c)
    }
    fn iced(&self) -> bool {
        self.history.ice_ages != IceAges::None
    }
    fn all(&self) -> core::ops::Range<usize> {
        0..self.grid.len()
    }

    /// A river fed from wetter land across a dry raised plateau.
    pub fn canyon_runs(&self) -> CanyonRuns {
        let w = self.water;
        let mut m = CanyonRuns { canyon: vec![0; self.grid.len()], step: vec![0.0; self.grid.len()], many: 0 };
        for c in self.all() {
            let (ground, flow) = (f64::from(self.ground[c]), f64::from(w.flow[c]));
            if !self.land(c) || self.wet(c) || self.glacial[c] != 0 || w.down[c] < 0 || flow < CANYONS.flow || ground < CANYONS.over {
                continue;
            }
            if f64::from(self.rain[c]) >= CANYONS.rain || f64::from(self.mountains[c]) > CANYONS.mountains {
                continue;
            }
            // (A canyon is as deep as its river's fall lets it be: none where it has none.)
            if self.canyon_bed.is_some_and(|bed| ground - f64::from(bed[c]) < CANYONS.least) {
                continue;
            }
            m.canyon[c] = 1;
            m.step[c] = -(CANYONS.step + CANYONS.step_more * mark_hash(c, 6)) as f32;
        }
        // (A canyon runs on: a lone cell of one is none. One river's counted once: where it begins.)
        let mut lone = Vec::new();
        for c in self.all() {
            if m.canyon[c] == 0 || self.around(c).any(|b| w.next(b) == Some(c) && m.canyon[b] == 1) {
                continue;
            }
            let on = |c: usize| w.next(c).filter(|d| m.canyon[*d] != 0);
            let run = 1 + core::iter::successors(on(c), |d| on(*d)).count();
            if run < CANYONS.run { lone.push(c) } else { m.many += 1 }
        }
        for c in lone {
            (m.canyon[c], m.step[c]) = (0, 0.0);
        }
        m
    }
    /// Every fall of its sea left a step on its valleys' sides; none in a glacier's U nor in a canyon.
    fn terraces(&self, m: &mut Marks) {
        let (h, w) = (self.history, self.water);
        let fall = if self.iced() { TERRACES.of_fall * h.sea_fall } else { TERRACES.of_long_sea * h.long_sea.abs() };
        if fall <= 0.0 {
            return;
        }
        let step = fall.max(TERRACES.least).min(TERRACES.most) as f32;
        for c in self.all() {
            let runs = f64::from(w.flow[c]) >= TERRACES.flow && (w.down[c] >= 0 || w.into[c] >= 0);
            if runs && self.land(c) && !self.wet(c) && self.glacial[c] == 0 && m.canyon[c] == 0 {
                m.step[c] = step;
            }
        }
    }
    /// The coasts its last ice sheets pressed down, risen since.
    fn beaches(&self, m: &mut Marks) {
        let (top, step) = if self.history.ice_ages == IceAges::Strong { BEACHES_STRONG } else { BEACHES_MILD };
        let mut ring: Vec<usize> = self.all().filter(|c| self.water.is_ocean(*c)).collect();
        let mut near = vec![false; self.grid.len()];
        for _ in 0..BEACHES_COAST {
            let mut next = Vec::new();
            for c in ring {
                for b in self.around(c).filter(|b| !self.water.is_ocean(*b)) {
                    if !near[b] {
                        near[b] = true;
                        next.push(b);
                    }
                }
            }
            ring = next;
        }
        for c in self.all().filter(|c| near[*c] && self.ice_lay[*c] != 0 && self.land(*c)) {
            m.set_bench(c, 0.0, top, step);
        }
    }
    /// Its dry closed basins' lakes stood higher in its cold wet phases, never over their rim.
    fn shorelines(&self, m: &mut Marks) {
        let w = self.water;
        for l in w.lakes.iter().filter(|l| l.closed && !l.frozen && l.cells.iter().any(|c| dry(self.koppen[*c as usize]))) {
            let top = l.rim.min(l.level + SHORES_LEAST + SHORES_MORE * mark_hash(l.cells[0] as usize, 3));
            if top - l.level < 2.0 * TERRACES.least {
                continue;
            }
            // (All its basin's land its old lake covered: from its cells out, under its old level.)
            let mut seen: Vec<usize> = l.cells.iter().map(|c| *c as usize).collect();
            let mut is_seen = vec![false; self.grid.len()];
            seen.iter().for_each(|c| is_seen[*c] = true);
            let mut k = 0;
            while k < seen.len() {
                for b in self.around(seen[k]) {
                    if !is_seen[b] && !w.is_ocean(b) && w.lake[b] < 0 && f64::from(self.ground[b]) < top {
                        is_seen[b] = true;
                        seen.push(b);
                    }
                }
                k += 1;
            }
            for c in seen {
                m.set_bench(c, l.level, top, (top - l.level) / SHORES_BENCHES);
            }
            m.basins += 1;
        }
    }
    /// Whether a cell's land keeps the dust that falls on it: plants on it, out of its lakes, beyond its old ice, not too steep.
    fn holds(&self, c: usize) -> bool {
        let bare = self.wet(c) || self.ice_lay[c] != 0 || desert(self.koppen[c]);
        self.land(c) && !bare && f64::from(self.rain[c]) >= LOESS.rain && self.summer[c] > 0.0 && f64::from(self.mountains[c]) <= LOESS.mountains
    }
    /// Dust off its old ice's outwash and its deserts, laid downwind where plants hold it.
    fn loess(&self, m: &mut Marks) {
        let deserted = |c: &usize| self.land(*c) && desert(self.koppen[*c]);
        let deserts = self.all().filter(deserted).fold(0.0, |s, c| s + self.grid.area(c) * self.per_area / 1e6);
        let cell_rad = core::f64::consts::PI / 2.0 / self.grid.size as f64;
        let mut dust = vec![0.0f32; self.grid.len()];
        for c in self.all().filter(|c| self.land(*c)) {
            let edge = self.iced() && self.ice_lay[c] != 0 && self.around(c).any(|b| self.ice_lay[b] == 0 && self.land(b));
            let from = match () {
                () if edge => LOESS.ice,
                () if deserts >= LOESS.big && desert(self.koppen[c]) => LOESS.desert,
                () => continue,
            };
            let mut d = self.grid.ways[c];
            for k in 1..=LOESS.reach {
                // (Downwind: away from where it comes.)
                let wind = self.winds.at(d);
                d = unit([d[0] - wind[0] * cell_rad, d[1] - wind[1] * cell_rad, d[2] - wind[2] * cell_rad]);
                let to = cell_of(d, self.grid.size);
                if self.holds(to) {
                    dust[to] = (f64::from(dust[to]) + from * sums::pow(LOESS.kept, f64::from(k))) as f32;
                }
            }
        }
        for c in self.all() {
            // (Evened over the cells round each: its wind is not one line.)
            let (mut sum, mut all) = (2.0 * f64::from(dust[c]), 2.0);
            for b in self.around(c) {
                sum += if self.land(b) { f64::from(dust[b]) } else { 0.0 };
                all += 1.0;
            }
            let thick = if self.holds(c) { LOESS.most.min(sum / all) } else { 0.0 };
            m.loess[c] = if thick >= LOESS.least { sums::round(thick) as f32 } else { 0.0 };
        }
    }
    /// A sea cut off from its ocean in a dry land once dried; the rivers falling into it cut far under its level, drowned since.
    fn dried_seas(&self, m: &mut Marks) {
        let w = self.water;
        let mut sea = vec![-1i32; self.grid.len()];
        let mut seas: Vec<Vec<usize>> = Vec::new();
        for c in self.all() {
            if !w.is_ocean(c) || sea[c] >= 0 {
                continue;
            }
            let id = seas.len() as i32;
            let (mut cells, mut i) = (vec![c], 0);
            sea[c] = id;
            while i < cells.len() {
                for b in self.around(cells[i]).filter(|b| w.is_ocean(*b)) {
                    if sea[b] < 0 {
                        sea[b] = id;
                        cells.push(b);
                    }
                }
                i += 1;
            }
            seas.push(cells);
        }
        let all = seas.iter().map(Vec::len).sum::<usize>() as f64;
        let widest = seas.iter().map(Vec::len).max().unwrap_or(0);
        for (k, cells) in seas.iter().enumerate() {
            let many = cells.len() as f64;
            if many < DRIED.least * all || many > DRIED.most * all || cells.len() == widest {
                continue;
            }
            let (mut rain, mut shore) = (0.0, 0.0);
            for b in cells.iter().flat_map(|c| self.around(*c)).filter(|b| !w.is_ocean(*b)) {
                rain += f64::from(self.rain[b]);
                shore += 1.0;
            }
            if shore == 0.0 || rain / shore >= DRIED.rain {
                continue;
            }
            let deep = (DRIED.deep + DRIED.more * mark_hash(cells[0], 7)) as f32;
            for c in self.all().filter(|c| w.into[*c] >= 0 && sea[w.into[*c] as usize] == k as i32) {
                m.dried[c] = deep;
            }
        }
    }
    /// A lake dammed by its ice broke out down a river its edge crossed: its land scoured to bare rock, cut in dry channels.
    fn floods(&self, m: &mut Marks) {
        let w = self.water;
        for c in self.all() {
            let Some(d) = w.next(c) else { continue };
            let crossed = self.ice_lay[c] != self.ice_lay[d] && self.land(c) && self.land(d);
            if !crossed || f64::from(w.flow[c]) < FLOODS_FLOW || mark_hash(c, 8) >= FLOODS_RARE {
                continue;
            }
            m.floods += 1;
            let mut at = Some(d);
            for k in 0..FLOODS_REACH {
                let Some(a) = at.filter(|a| self.land(*a) && !self.wet(*a)) else { break };
                let much = 1.0 - 0.12 * f64::from(k);
                m.scab[a] = m.scab[a].max(much as f32);
                for b in self.around(a).filter(|b| self.land(*b) && !self.wet(*b)) {
                    m.scab[b] = m.scab[b].max((0.35 * much) as f32);
                }
                at = w.next(a);
            }
        }
    }
}
impl Marks {
    fn set_bench(&mut self, c: usize, base: f64, top: f64, step: f64) {
        (self.bench[c], self.bench_base[c], self.bench_top[c], self.bench_step[c]) = (1.0, base as f32, top as f32, step as f32);
    }
}
