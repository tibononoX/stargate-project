use core::f64::consts::PI;

use base::stream::Stream;
use base::sums;
use rules::geology::Regime;
use serde::Serialize;

/// Craters over 1 km per km² on a surface so many Gyr old (the Moon's chronology, Neukum et al.).
pub fn craters_1km(age: f64) -> f64 {
    5.44e-14 * (sums::exp(6.93 * age) - 1.0) + 8.38e-4 * age
}
/// A surface's craters: how old it is, Gyr; its system's bombardment, times what a giant draws onto its moons.
#[derive(Clone, Copy, Debug)]
pub struct CraterSurface {
    pub age: f64,
    pub rate: f64,
}
/// Craters wider than `d` km per km² on a surface, never past the equilibrium.
pub fn craters_over(d: f64, s: CraterSurface) -> f64 {
    let n = craters_1km(s.age) * s.rate;
    (0.08 / (d * d)).min(if d >= 1.0 { n / (d * d) } else { n / (d * d * d) })
}
/// A fresh crater stays bright, its rays too, so long, Gyr.
pub const RAYS_LAST: f64 = 1.0;
/// The share of the craters so wide (km) still bright with rays.
pub fn young_share(d: f64, s: CraterSurface) -> f64 {
    let young = 8.38e-4 * RAYS_LAST.min(s.age) * s.rate * (if d >= 1.0 { 1.0 / (d * d) } else { 1.0 / (d * d * d) });
    (young / craters_over(d, s).max(1e-30)).min(1.0)
}
/// Craters wider than so much (km) are complex, a flat floor and a central peak.
pub fn complex_from(gravity: f64, ice: bool) -> f64 {
    ((if ice { 1.5 } else { 3.0 }) * 9.80665) / gravity.max(1e-6)
}

pub struct CraterShape {
    pub deep: f64,
    pub rim: f64,
    pub slower: f64,
    pub soft_on_ice: f64,
}
pub const CRATER_SHAPE: CraterShape = CraterShape { deep: 0.2, rim: 0.036, slower: 0.7, soft_on_ice: 0.7 };
/// How much shallower than a fifth a crater so wide is.
pub fn shallower(d: f64, complex: f64) -> f64 {
    if d > complex { sums::pow(complex / d, CRATER_SHAPE.slower) } else { 1.0 }
}

/// A crater's height over its ground so far from its middle (over its bowl's radius); nothing past twice that.
pub fn crater(s: f64, deep: f64, rim: f64, complex: bool) -> f64 {
    if s >= 2.0 {
        return 0.0;
    }
    if s >= 1.0 {
        return rim * sums::exp(-9.0 * sums::pow(s - 1.0, 2.0));
    }
    if !complex {
        return deep * (s * s - 1.0) + rim * sums::pow(s, 6.0);
    }
    let t = ((s - 0.55) / 0.45).max(0.0).min(1.0);
    -deep + (deep + rim) * t * t * (3.0 - 2.0 * t) + 0.3 * deep * sums::exp(-sums::pow(s / 0.12, 2.0))
}
/// How much a crater holds over its radius², of its bowl and of its rim (`deep` and `rim` 1): `crater` summed over its ground.
pub struct Volumes {
    pub simple: [f64; 2],
    pub complex: [f64; 2],
}
pub const VOLUMES: Volumes = Volumes { simple: [-1.5707965231444372, 2.990488873131452], complex: [-1.9051560787314061, 3.4279560428427014] };
/// The smooth dip a crater too small for the land's pieces leaves in their place.
pub fn hollow(s: f64) -> f64 {
    if s >= 2.0 { 0.0 } else { sums::pow(1.0 - sums::pow(s / 2.0, 2.0), 2.0) }
}
pub const HOLLOW: f64 = (2.0 * PI * 4.0) / 6.0;
/// A crater as a piece so coarse sees it (`gone`, 0 whole to 1 too small for it).
pub fn crater_seen(s: f64, deep: f64, rim: f64, complex: bool, gone: f64) -> f64 {
    if gone <= 0.0 {
        return crater(s, deep, rim, complex);
    }
    let [vd, vr] = if complex { VOLUMES.complex } else { VOLUMES.simple };
    let held = ((deep * vd + rim * vr) / HOLLOW) * hollow(s);
    if gone >= 1.0 { held } else { crater(s, deep, rim, complex) * (1.0 - gone) + held * gone }
}

/// A world's craters as its land reads them: its ground's ages, Gyr (its old crust over `parts` m over its sea, its plains under, its sea floors), its
/// bombardment, the air's cut (km), how fast its ground wears (km a Gyr), whether its crust is ice, its complex size (km), its salt, how filled they are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CraterWorld {
    pub old: f64,
    pub plains: f64,
    pub parts: f64,
    pub sea_floor: f64,
    pub rate: f64,
    pub cut: f64,
    pub wear: f64,
    pub ice: f64,
    pub complex: f64,
    pub salt: i32,
    pub fill: f64,
}

/// The craters' width (km) under which the air stops what would make them, by its column over the ground.
pub const AIR_CUT: [(f64, f64); 4] = [(0.016, 0.005), (1.0, 0.1), (10.0, 2.0), (100.0, 10.0)];
pub fn air_cut(pressure: f64, gravity: f64) -> f64 {
    let m = pressure / (gravity / 9.80665).max(1e-6);
    let (first, last) = (AIR_CUT[0], AIR_CUT[3]);
    if m <= first.0 {
        return (first.1 * m) / first.0;
    }
    for k in 1..AIR_CUT.len() {
        let ((a, x), (b, y)) = (AIR_CUT[k - 1], AIR_CUT[k]);
        if m <= b {
            return sums::exp(sums::log(x) + ((sums::log(y) - sums::log(x)) * (sums::log(m) - sums::log(a))) / (sums::log(b) - sums::log(a)));
        }
    }
    last.1 * (m / last.0)
}
/// Of the craters so wide (km), the share the air let through.
pub fn air_lets(d: f64, cut: f64) -> f64 {
    let t = ((d - 0.5 * cut) / (1.5 * cut)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
/// How fast its ground wears a crater away, km of its width a Gyr.
pub struct Wear {
    pub water: f64,
    pub methane: f64,
    pub thick: f64,
    pub thin: f64,
}
pub const WEAR: Wear = Wear { water: 50.0, methane: 5.0, thick: 0.5, thin: 0.05 };
/// Its seed in its craters' hashes.
pub fn salt_of(seed: u32) -> i32 {
    (seed.cast_signed().unsigned_abs() % 1_000_003) as i32 * 101
}
/// How much of its oldest craters' bowls what its ground carries has filled.
pub struct Fills {
    pub dusty: f64,
    pub wet: f64,
    pub titan: f64,
}
pub const FILLS: Fills = Fills { dusty: 0.6, wet: 0.4, titan: 0.5 };
/// An old crater on an icy crust sinks back as its ice creeps, from so wide to so wide, km.
pub struct Ghosts {
    pub from: f64,
    pub to: f64,
    pub flat: f64,
    pub rim: f64,
}
pub const GHOSTS: Ghosts = Ghosts { from: 10.0, to: 100.0, flat: 0.9, rim: 0.7 };

/// What a world's craters come from: its air, bar; its seed, its regime, its age (Gyr), its pull (m/s²); the height of its old high ground, m.
#[derive(Clone, Copy, Debug)]
pub struct CraterFacts {
    pub pressure: f64,
    pub seed: u32,
    pub regime: Regime,
    pub age: f64,
    pub gravity: f64,
    pub water: bool,
    pub high: f64,
    pub ice: bool,
    pub giant_moon: bool,
    pub titan: bool,
    pub dusty: bool,
}
pub fn crater_world(o: &CraterFacts) -> CraterWorld {
    let mut random = Stream::new(o.seed, 2010);
    let system = sums::exp(sums::log(0.3) + random.share() * sums::log(10.0));
    let episodic = 0.3 + 0.5 * random.share();
    let rate = system * (if o.giant_moon { 2.0 + 2.0 * Stream::new(o.seed, 78).share() } else { 1.0 });
    let (old, plains, sea_floor) = match o.regime {
        Regime::Plates => (1.0, 1.0, 0.1),
        Regime::Episodic => (episodic, episodic, episodic),
        Regime::Stagnant => (o.age.min(3.8), 0.5 * o.age.min(3.8), 0.5 * o.age.min(3.8)),
        Regime::Dead => (o.age, 0.8 * o.age, 0.8 * o.age),
        Regime::Ice => (0.5 * o.age, 0.5 * o.age, 0.5 * o.age),
        Regime::Heatpipe => (0.0, 0.0, 0.0),
    };
    let wear = match o.pressure {
        _ if o.water => WEAR.water,
        _ if o.titan => WEAR.methane,
        p if p >= 0.5 => WEAR.thick,
        p if p >= 0.003 => WEAR.thin,
        _ => 0.0,
    };
    let fill = match () {
        () if o.dusty => FILLS.dusty,
        () if o.water => FILLS.wet,
        () if o.titan => FILLS.titan,
        () => 0.0,
    };
    let (cut, complex) = (air_cut(o.pressure, o.gravity), complex_from(o.gravity, o.ice));
    CraterWorld { old, plains, parts: o.high, sea_floor, rate, cut, wear, ice: if o.ice { 1.0 } else { 0.0 }, complex, salt: salt_of(o.seed), fill }
}

/// The land's craters, a lattice each size, its cells of so many m; the map holds those wider than the widest of these.
pub const CRATER_CELLS: [f64; 7] = [102_400.0, 25_600.0, 6400.0, 1600.0, 400.0, 100.0, 25.0];
/// As wide as so much of a cell, at least and at most.
pub struct CraterSpan {
    pub smallest: f64,
    pub widest: f64,
}
pub const CRATER_SPAN: CraterSpan = CraterSpan { smallest: 0.2, widest: 0.8 };

impl CraterWorld {
    fn surface(&self, d: f64, age: f64) -> CraterSurface {
        CraterSurface { age: if self.wear > 0.0 { age.min(d / self.wear) } else { age }, rate: self.rate }
    }
    /// Its ground's age at a place so high over its sea (m), Gyr.
    pub fn ground_age(&self, over: f64) -> f64 {
        if over < 0.0 {
            return self.sea_floor;
        }
        let t = ((over - self.parts + 200.0) / 400.0).max(0.0).min(1.0);
        self.plains + (self.old - self.plains) * t * t * (3.0 - 2.0 * t)
    }
    /// Craters wider than `d` km per km² on ground so old (Gyr): those not yet worn away, those the air let through.
    pub fn seen_over(&self, d: f64, age: f64) -> f64 {
        if self.rate <= 0.0 || age <= 0.0 {
            return 0.0;
        }
        craters_over(d, self.surface(d, age)) * air_lets(d, self.cut)
    }
    /// Of those so wide (km), the share still bright with rays.
    pub fn seen_young(&self, d: f64, age: f64) -> f64 {
        if self.rate <= 0.0 || age <= 0.0 { 0.0 } else { young_share(d, self.surface(d, age)) }
    }
    /// In a lattice of cells so wide (km): the share of its cells holding a crater, and how the widths' counts fall (their power).
    pub fn cells_hold(&self, cell_km: f64, age: f64) -> (f64, f64) {
        let (lo, hi) = (self.seen_over(CRATER_SPAN.smallest * cell_km, age), self.seen_over(CRATER_SPAN.widest * cell_km, age));
        let fill = ((lo - hi).max(0.0) * cell_km * cell_km).min(1.0);
        let slope = if hi > 0.0 && lo > hi { sums::log(lo / hi) / sums::log(CRATER_SPAN.widest / CRATER_SPAN.smallest) } else { 2.0 };
        (fill, slope)
    }
    /// A crater's depth and rim, m, as worn (1 as made, 0.3 worn most), by its width (km); whether it is complex.
    pub fn depths_of(&self, width_km: f64, worn: f64) -> (f64, f64, bool) {
        let icy = self.ice > 0.5;
        let k = 1000.0 * width_km * worn * (if icy { CRATER_SHAPE.soft_on_ice } else { 1.0 }) * shallower(width_km, self.complex);
        let old = ((1.0 - worn) / 0.7).max(0.0).min(1.0);
        let t = ((width_km - GHOSTS.from) / (GHOSTS.to - GHOSTS.from)).max(0.0).min(1.0);
        let ghost = if icy { old * t * t * (3.0 - 2.0 * t) } else { 0.0 };
        let deep = CRATER_SHAPE.deep * k * (1.0 - self.fill * old) * (1.0 - GHOSTS.flat * ghost);
        (deep, CRATER_SHAPE.rim * k * (1.0 - GHOSTS.rim * ghost), width_km > self.complex)
    }
}
/// A crater's width in a cell, km, from a draw `u` (0 to 1): its counts falling as so much a power of its width.
pub fn width_of(cell_km: f64, slope: f64, u: f64) -> f64 {
    let k = slope.max(0.3);
    let span = CRATER_SPAN.widest / CRATER_SPAN.smallest;
    CRATER_SPAN.smallest * cell_km * sums::pow(1.0 - u * (1.0 - sums::pow(span, -k)), -1.0 / k)
}
/// How worn a crater is that is not young (its draw `u`).
pub fn worn_of(u: f64) -> f64 {
    0.3 + 0.7 * sums::pow(1.0 - u, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_craters_hold_what_is_written() {
        let sum = |deep, rim, complex| {
            (0..4000).fold(0.0, |v, i| {
                let s = (f64::from(i) + 0.5) / 2000.0;
                v + crater(s, deep, rim, complex) * 2.0 * PI * s * (1.0 / 2000.0)
            })
        };
        let of = |complex| [sum(1.0, 0.0, complex), sum(0.0, 1.0, complex)];
        assert_eq!((of(false), of(true)), (VOLUMES.simple, VOLUMES.complex));
    }
}
