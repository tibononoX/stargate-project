use core::f64::consts::PI;

use base::sums;
use rules::geology::Regime;
use serde::Serialize;

use super::craters::crater_seen;
use super::ways::{V3, cross, long, unit};

/// (The last two no volcanoes: a world's big impact craters, laid on its map as these are.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Shield,
    Giant,
    Swell,
    Strato,
    Caldera,
    Patera,
    Seamount,
    Impact,
    Basin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Active,
    Dormant,
    Extinct,
}
/// Where, how wide at its foot (radians), how high over the land round it (m), its crater (radians; 0 none) and how deep (m), how old (Myr), its state,
/// the hot spot it came from (-1 none).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Volcano {
    pub at: V3,
    pub kind: Kind,
    pub wide: f64,
    pub high: f64,
    pub crater: f64,
    pub deep: f64,
    pub age: f64,
    pub state: State,
    pub chain: i32,
}

/// A run of numbers 0 to 1 from a few whole ones: each lattice place its own.
pub struct Draws(u32);
impl Draws {
    pub fn of<const N: usize>(n: [u32; N]) -> Draws {
        Draws(n.iter().fold(0x9e37_79b9, |h: u32, v| (h ^ v).wrapping_mul(0x85eb_ca6b) ^ (h >> 13)))
    }
    pub fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    fn sphere(&mut self) -> V3 {
        let z = self.share();
        on_sphere(z, self.share())
    }
}
/// A way from two draws, as likely anywhere.
pub fn on_sphere(a: f64, b: f64) -> V3 {
    let z = 2.0 * a - 1.0;
    let a = 2.0 * PI * b;
    [sums::sqrt(1.0 - z * z) * sums::cos(a), z, sums::sqrt(1.0 - z * z) * sums::sin(a)]
}
/// A way off `at` towards `way` by an angle (radians).
fn along(at: V3, way: V3, angle: f64) -> V3 {
    let w = unit(cross(cross(at, way), at));
    let (s, c) = sums::sin_cos(angle);
    unit([at[0] * c + w[0] * s, at[1] * c + w[1] * s, at[2] * c + w[2] * s])
}

impl Volcano {
    pub fn is_crater(&self) -> bool {
        matches!(self.kind, Kind::Impact | Kind::Basin)
    }
    /// How high it stands over the land round it at an angle `off` from its middle, on a level whose cells are `cell` radians: narrower than some of them,
    /// spread over them, its volume kept.
    pub fn rise(&self, off: f64, cell: f64) -> f64 {
        let wide = self.wide.max(1.2 * cell);
        if off >= wide {
            return 0.0;
        }
        if self.is_crater() {
            let r = wide / 2.0;
            let k = sums::pow(self.crater / r, 2.0);
            let gone = if r > self.crater { 1.0 } else { ((cell / self.crater - 0.3) / 0.3).max(0.0).min(1.0) };
            return crater_seen(off / r, self.deep * k, self.high * k, self.kind == Kind::Basin, gone);
        }
        let s = off / wide;
        let k = sums::pow(self.wide / wide, 2.0);
        let mut h = match self.kind {
            Kind::Strato => sums::pow(1.0 - s, if self.state == State::Extinct { 1.4 } else { 1.8 }),
            Kind::Seamount => sums::pow(1.0 - s, 1.3),
            Kind::Swell | Kind::Caldera | Kind::Patera => sums::pow(1.0 - s * s, 2.0),
            _ => sums::pow(1.0 - s * s, 1.5),
        };
        h *= self.high * k;
        // Its crater or caldera: a flat floor, steep walls.
        if self.crater > 1.5 * cell && off < self.crater {
            h -= self.deep * (1.0 - sums::pow(off / self.crater, 6.0));
        }
        h
    }
    /// How much of it is steep slopes and rock, 0 to 1.
    pub fn rough(&self, off: f64, cell: f64) -> f64 {
        let wide = self.wide.max(1.2 * cell);
        if off >= wide || self.is_crater() {
            return 0.0;
        }
        let s = off / wide;
        let steep = match self.kind {
            Kind::Strato | Kind::Seamount => 0.6,
            Kind::Giant => 0.35,
            _ => 0.2,
        };
        steep * (1.0 - s * s) * (self.wide / wide).min(1.0)
    }
}

/// What the big ones need of the map: the plate a place is on (-1 none), how it moves there, its speed (cm a year), whether on a continent, how far a
/// parting edge is (km; infinity none).
#[derive(Clone, Copy, Debug)]
pub struct PlateFacts {
    pub plate: i32,
    pub motion: V3,
    pub speed: f64,
    pub continent: bool,
    pub parting: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct BigFacts {
    pub seed: u32,
    pub radius_km: f64,
    pub regime: Regime,
    /// The Earth's 1.
    pub heat: f64,
    pub shield: f64,
}

struct Big<F> {
    f: BigFacts,
    plate_at: F,
    random: Draws,
    out: Vec<Volcano>,
}

/// A world's big volcanoes, those its first level shows: by its regime, its size, its heat and its shields' height.
pub fn big_volcanoes(f: BigFacts, plate_at: impl Fn(V3) -> PlateFacts) -> Vec<Volcano> {
    let mut b = Big { f, plate_at, random: Draws::of([f.seed, 2007]), out: Vec::new() };
    let area = sums::pow(f.radius_km / 6371.0, 2.0);
    let spots = sums::round((45.0 * area * f.heat).min(80.0)) as i32;
    match f.regime {
        Regime::Ice => {}
        Regime::Heatpipe => b.paterae(),
        Regime::Plates => (0..spots).for_each(|i| b.hot_spot(i)),
        Regime::Stagnant => b.giants(spots),
        Regime::Episodic => {
            let count = sums::round((60.0 * area * f.heat).max(3.0).min(150.0)) as i32;
            for _ in 0..count {
                let at = b.random.sphere();
                let high = f.shield * (0.06 + 0.4 * sums::pow(b.random.share(), 2.0));
                let age = 100.0 * sums::pow(b.random.share(), 3.0);
                let slope = 25.0 + 20.0 * b.random.share();
                b.shield(at, high, age, -1, Some(slope));
            }
        }
        Regime::Dead => {
            for _ in 0..spots.max(1) {
                let at = b.random.sphere();
                let high = f.shield * (0.2 + 0.5 * sums::pow(b.random.share(), 2.0));
                b.shield(at, high, 1000.0, -1, None);
                if let Some(v) = b.out.last_mut() {
                    (v.state, v.crater) = (State::Extinct, 0.0);
                }
            }
        }
    }
    b.out
}

impl<F: Fn(V3) -> PlateFacts> Big<F> {
    fn rad(&self, km: f64) -> f64 {
        km / self.f.radius_km
    }
    fn state_by(&mut self, age: f64) -> State {
        match age {
            a if a < 0.3 && self.random.share() < (0.4 + self.f.heat).min(1.0) => State::Active,
            a if a < 1.5 => State::Dormant,
            _ => State::Extinct,
        }
    }
    fn shield(&mut self, at: V3, high: f64, age: f64, chain: i32, slope: Option<f64>) {
        let slope = slope.unwrap_or_else(|| 9.0 + 7.0 * self.random.share());
        let state = self.state_by(age);
        let wide = self.rad((high * slope) / 1000.0);
        let crater = if state == State::Extinct { 0.0 } else { 0.04 * wide };
        self.out.push(Volcano { at, kind: Kind::Shield, wide, high, crater, deep: 150.0, age, state, chain });
    }
    /// Io's: flat calderas, more and bigger towards the poles, half of them active.
    fn paterae(&mut self) {
        let r = self.f.radius_km;
        let count = sums::round((4.0 * PI * r * r) / 100_000.0).max(1.0).min(8000.0) as i32;
        for _ in 0..count {
            let mut at = self.random.sphere();
            while self.random.share() > 0.6 + 0.4 * at[1] * at[1] {
                at = self.random.sphere();
            }
            let normal = sums::sqrt(-2.0 * sums::log(self.random.share().max(1e-9))) * sums::cos(2.0 * PI * self.random.share());
            let across = (22.0 * sums::exp(0.75 * normal) * (1.0 + 0.4 * at[1] * at[1])).max(2.5).min(203.0);
            let deep = 200.0 * sums::pow(7.5, self.random.share());
            let state = if self.random.share() < 0.5 { State::Active } else { State::Dormant };
            let (wide, crater) = (self.rad(across * 0.75), self.rad(across / 2.0));
            self.out.push(Volcano { at, kind: Kind::Patera, wide, high: 0.1 * deep, crater, deep, age: 0.0, state, chain: -1 });
        }
    }
    /// One hot spot under its moving plate: an island on a ridge, else a chain carried off along its plate's motion, the youngest over the plume.
    fn hot_spot(&mut self, i: i32) {
        const ISLAND: f64 = 1.3;
        let start = self.random.sphere();
        let built = self.f.shield * (0.2 + 0.75 * sums::pow(self.random.share(), 2.5));
        let under = (self.plate_at)(start);
        if under.parting < 300.0 {
            self.shield(start, built * ISLAND, 0.0, i, Some((9.0 + 7.0) * ISLAND));
            return;
        }
        let (most, oldest) = if under.continent { (99, 16.0) } else { (40, 80.0) };
        let (mut at, mut age) = (start, 0.0);
        for k in 0..most {
            let here = if k > 0 { (self.plate_at)(at) } else { under };
            if here.plate != under.plate {
                break;
            }
            if under.continent {
                self.caldera(at, age, i);
            } else {
                let high = built * (0.75 + 0.25 * self.random.share()) * (0.35 + (1.0 - 0.35) * sums::pow(0.5, age / 6.0));
                if high < 200.0 {
                    break;
                }
                self.shield(at, high, age, i, None);
            }
            let gap = if under.continent { 80.0 } else { 40.0 } + 40.0 * self.random.share();
            age += gap / (10.0 * here.speed.max(0.5));
            if age > oldest || long(here.motion) < 1e-6 {
                break;
            }
            at = along(at, here.motion, self.rad(gap));
        }
    }
    /// A continent's: a swell and its caldera, the old ones filled and flattened (the Snake River Plain).
    fn caldera(&mut self, at: V3, age: f64, chain: i32) {
        let wide = 70.0 + 40.0 * self.random.share();
        let high = (600.0 + 600.0 * self.random.share()) * sums::exp(-age / 3.0);
        let crater = (50.0 + 30.0 * self.random.share()) / 2.0;
        let (wide, crater, deep) = (self.rad(wide), self.rad(crater), 500.0 * sums::exp(-age / 1.5));
        let state = self.state_by(age);
        self.out.push(Volcano { at, kind: Kind::Caldera, wide, high, crater, deep, age, state, chain });
    }
    /// A still lid's: its giants in a row over their bulge, the last off its edge (Tharsis and Olympus); its other plumes' shields in two provinces.
    fn giants(&mut self, spots: i32) {
        let f = self.f;
        let giants = (1.0 + (5.0 * self.random.share() * (0.4 + f.heat).min(1.0)).floor()).min(5.0).max(1.0) as i32;
        let middle = self.random.sphere();
        let bulge = self.rad((0.6 * f.radius_km).min(2500.0));
        let state = if f.heat > 0.5 { State::Dormant } else { State::Extinct };
        self.out.push(Volcano { at: middle, kind: Kind::Swell, wide: bulge, high: 0.3 * f.shield, crater: 0.0, deep: 0.0, age: 1000.0, state, chain: -1 });
        let way = unit(cross(middle, self.random.sphere()));
        let row = if giants > 1 { giants - 1 } else { 1 };
        for g in 0..giants {
            let at = if g < row {
                along(middle, way, (f64::from(g) - (f64::from(row) - 1.0) / 2.0) * 0.3 * bulge)
            } else {
                along(middle, cross(middle, way), 1.15 * bulge)
            };
            let high = f.shield * (0.55 + 0.45 * self.random.share());
            let wide = (high * (12.0 + 4.0 * self.random.share())) / 1000.0;
            let wide = self.rad(wide);
            let state = match f.heat {
                h if h > 0.6 && self.random.share() < 0.5 => State::Active,
                h if h > 0.2 => State::Dormant,
                _ => State::Extinct,
            };
            self.out.push(Volcano { at, kind: Kind::Giant, wide, high, crater: 0.13 * wide, deep: 0.12 * high, age: 1000.0, state, chain: -1 });
        }
        let second = self.random.sphere();
        for _ in giants..spots {
            let (centre, within) = if self.random.share() < 0.6 { (middle, 1.3 * bulge) } else { (second, 0.5 * bulge) };
            let way = self.random.sphere();
            let at = along(centre, way, within * sums::sqrt(self.random.share()));
            let high = f.shield * (0.15 + 0.3 * sums::pow(self.random.share(), 2.0));
            let age = 100.0 * self.random.share();
            self.shield(at, high, age, -1, None);
        }
    }
}
