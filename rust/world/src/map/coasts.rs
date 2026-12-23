use base::sums::{self, smooth};

use super::ways::{bell, beside};

/// How far an ocean's floor goes from the ridge that makes it, km a Myr for each unit its plates part by.
pub const SPREADING: f64 = 30.0;
/// No ocean floor is older, Myr.
pub const OLDEST: f64 = 180.0;
/// How near a ridge must be for its plate's floor to be its, km on Earth: wholly, not at all.
pub const RIDGE_REACH: [f64; 2] = [2500.0, 5000.0];
/// When its floor stops sinking as the square root of its age, Myr.
const COOLED: f64 = 26.0;
/// How deep an ocean's floor lies under a sea that just fills its basins, m, so many Myr after its ridge made it (Parsons and Sclater 1977).
pub fn floor_depth(age: f64) -> f64 {
    if age < COOLED { 2500.0 + 350.0 * sums::sqrt(age.max(0.0)) } else { 6400.0 - 3200.0 * sums::exp(-age / 62.8) }
}

pub struct Edges {
    pub parts: f64,
    pub slides: f64,
    pub dives: f64,
    pub ridge: f64,
    pub trench: f64,
}
pub const EDGES: Edges = Edges { parts: 70.0, slides: 25.0, dives: 60.0, ridge: 110.0, trench: 70.0 };
/// How much two plates part, slide by and dive there, 1 in all, by how they push.
pub fn doing(push: f64) -> (f64, f64, f64) {
    let (parts, dives) = (smooth(0.05, 0.35, -push), smooth(0.05, 0.35, push));
    (parts, 1.0 - parts - dives, dives)
}
/// Where a continent's crust is half gone, km into its plate, and how far either side it thins out, km.
pub fn edge_at(push: f64) -> (f64, f64) {
    let (parts, slides, dives) = doing(push);
    (EDGES.ridge * parts + EDGES.trench * dives, EDGES.parts * parts + EDGES.slides * slides + EDGES.dives * dives)
}
/// How far that strays along their edge, km for each 1 its crust there is thicker than most.
pub const STRAYS: f64 = 250.0;
/// How much of its continent's crust is there, 0 to 1, `into` km into the continent's plate.
pub fn thinned(into: f64, push: f64, grain: f64) -> f64 {
    let (middle, wide) = edge_at(push);
    smooth(middle - wide, middle + wide, into + STRAYS * grain * (1.0 - doing(push).2))
}
/// A trench, 0 to 1, so many km over the plate that stays up.
pub fn trench(over: f64) -> f64 {
    bell(over, if over > 0.0 { 60.0 } else { 45.0 })
}

/// What builds a shelf: how fast quiet land wears, mm a year, and ranges; how much of it stays; how its edge sinks; how long its coast builds, Myr.
pub struct Shelves {
    pub flat: f64,
    pub ranges: f64,
    pub kept: f64,
    pub sinks: f64,
    pub oldest: f64,
    pub trenched: f64,
    pub slid: f64,
    pub near: [f64; 2],
    pub front: f64,
}
pub const SHELVES: Shelves = Shelves { flat: 0.03, ranges: 0.5, kept: 0.08, sinks: 2.5, oldest: 150.0, trenched: 7.0, slid: 25.0, near: [150.0, 400.0], front: 0.06 };
/// How long a coast has been building its shelf, Myr.
pub fn building(age: f64, into: f64, push: f64) -> f64 {
    let (_, slides, dives) = doing(push);
    let near = 1.0 - smooth(SHELVES.near[0], SHELVES.near[1], into.abs());
    let all = SHELVES.oldest.min(age);
    all + near * (dives * (all.min(SHELVES.trenched) - all) + slides * (all.min(SHELVES.slid) - all))
}
/// How far down its own edge a coast is filled, m, by a wedge of `mud` km² on an edge that goes down `steep` m a metre.
pub fn filled(steep: f64, mud: f64) -> f64 {
    sums::sqrt((2.0 * steep * mud.max(0.0) * 1e6) / SHELVES.sinks)
}
/// How fast a world's land wears against the Earth's, by its mean warmth, °C, and its mean rain against the Earth's (Syvitski and Milliman 2007).
pub fn wearing(warmth: f64, rain: f64) -> f64 {
    (warmth.max(2.0).min(30.0) / 15.0) * sums::pow(rain.max(0.01), 0.31)
}

pub struct Reefs {
    pub from: f64,
    pub whole: f64,
    pub mud: f64,
    pub km: f64,
    pub top: f64,
    pub front: f64,
}
pub const REEFS: Reefs = Reefs { from: 21.0, whole: 25.0, mud: 3.0, km: 1500.0, top: 28.0, front: 3.0 };
/// A shelf's brink, m under its sea: what its storms' waves still stir, over its gravity; how much deeper its ice sheets dug.
pub struct Brink {
    pub waves: f64,
    pub ice: f64,
}
pub const BRINK: Brink = Brink { waves: 70.0, ice: 240.0 };

/// How deep the sea is where its floor as its plates made it lies `deep` m under it: its shelf, its brink, its front, its floor.
pub fn drowned(deep: f64, fill: f64, brink: f64, steeper: f64, scale: f64) -> f64 {
    let sunk = scale * deep;
    if deep <= 0.0 || fill < 1.0 {
        return sunk;
    }
    let edge = ((brink * fill) / (fill + 2.0 * brink)).min(scale * fill);
    if deep <= fill {
        return sunk.min(edge * sums::cbrt(sums::pow(deep / fill, 2.0)));
    }
    sunk.max(edge).min(edge + (1.5 * scale).max(steeper) * (deep - fill))
}

pub struct Plains {
    pub high: f64,
    pub fill: f64,
    pub kept: f64,
}
pub const PLAINS: Plains = Plains { high: 100.0, fill: 1200.0, kept: 0.15 };
/// How high its land stands over its sea there, m, where it would stand h over it with no coast's plain.
pub fn plain_at(h: f64, fill: f64) -> f64 {
    let p = PLAINS.high * (fill / PLAINS.fill).min(1.0);
    if p > 0.0 && h > 0.0 { (h * (h + PLAINS.kept * p)) / (h + p) } else { h }
}

/// What each coast's land sends down to it: the cells' share of the sphere, km², how far apart they are (km), which are land, how mountainous.
pub struct MudFacts<'a> {
    pub areas: &'a [f32],
    pub km: f64,
    pub land: &'a [bool],
    pub mountains: &'a [f32],
    pub neighbours: &'a [i32],
}
/// How many times it is spread over the cells round each.
const SPREAD: usize = 4;
impl MudFacts<'_> {
    fn spread(&self, from: Vec<f64>) -> Vec<f64> {
        let mut was = from;
        for _ in 0..SPREAD {
            let now = |c: usize| {
                let (mut sum, mut all) = (was[c], 1.0);
                for b in beside(self.neighbours, c) {
                    sum += was[b];
                    all += 1.0;
                }
                sum / all
            };
            was = (0..was.len()).map(now).collect();
        }
        was
    }
    fn only(&self, coasts: &[usize], v: &dyn Fn(usize) -> f64) -> Vec<f64> {
        let mut out = vec![0.0; self.areas.len()];
        for c in coasts {
            out[*c] = v(*c);
        }
        self.spread(out)
    }
    /// The rock its coasts get off their land, km² across them a Myr, each cell's; and any number of the coasts' own, spread the same way.
    pub fn mud<const N: usize>(&self, along: [&[f32]; N]) -> (Vec<f32>, [Vec<f32>; N]) {
        let n = self.areas.len();
        let mut mouth: Vec<Option<usize>> = vec![None; n];
        // Its coasts: its land beside its sea. Then its land behind them, the nearest first.
        let mut queue: Vec<usize> = (0..n).filter(|c| self.land[*c] && beside(self.neighbours, *c).any(|b| !self.land[b])).collect();
        for c in &queue {
            mouth[*c] = Some(*c);
        }
        let coasts = queue.len();
        let mut load = vec![0.0f64; n];
        let mut k = 0;
        while k < queue.len() {
            let c = queue[k];
            k += 1;
            let m = mouth[c].unwrap_or(c);
            load[m] += f64::from(self.areas[c]) * (SHELVES.flat + SHELVES.ranges * f64::from(self.mountains[c]));
            for b in beside(self.neighbours, c) {
                if self.land[b] && mouth[b].is_none() {
                    mouth[b] = Some(m);
                    queue.push(b);
                }
            }
        }
        let coasts = &queue[..coasts];
        let here = self.only(coasts, &|_| 1.0);
        let mean = |v: &dyn Fn(usize) -> f64| -> Vec<f32> {
            let sums = self.only(coasts, v);
            sums.iter().zip(&here).map(|(sum, here)| if *here > 1e-9 { (sum / here) as f32 } else { 0.0 }).collect()
        };
        let mut mud = mean(&|c| (SHELVES.kept * load[c]) / (1.2 * self.km));
        // (Fading well off a coast, so that no island far out has a continent's shelf.)
        for (m, here) in mud.iter_mut().zip(&here) {
            *m = (f64::from(*m) * smooth(0.004, 0.06, *here)) as f32;
        }
        (mud, along.map(|v| mean(&|c| f64::from(v[c]))))
    }
}
