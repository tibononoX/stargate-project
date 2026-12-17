use core::f64::consts::PI;

use base::sums;
use rules::geology::Regime;

use super::volcanoes::{Draws, Kind, State, Volcano};
use super::ways::{V3, dot, face_way};

/// What the small ones need of a place: what its plates make there (`plates::Meet`), how far their edge is (km), how they push, its continental crust
/// (0 to 1), how far under its sea its floor is (m).
#[derive(Clone, Copy, Debug)]
pub struct PlaceFacts {
    pub meet: u8,
    pub edge: f64,
    pub push: f64,
    pub crust: f64,
    pub below: f64,
}
/// A map as its small volcanoes ask it.
pub trait Places {
    /// Where its first level says a place may hold them, cheaply: 1 an arc's or a rift's, 2 a seamount.
    fn maybe(&self, d: V3) -> u8;
    /// A smooth noise the way d, 0 to 1, its swells some km across.
    fn noise(&self, d: V3, km: f64, salt: i32) -> f64;
    fn place_at(&self, d: V3) -> PlaceFacts;
}
pub struct SmallFacts<'a, P> {
    pub seed: u32,
    pub radius_km: f64,
    pub regime: Regime,
    pub heat: f64,
    pub gravity: f64,
    pub places: &'a P,
}

/// Its arcs' and its rifts' volcanoes; its sea floors' seamounts; the small shields of a lid that floods over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lattice {
    Vents,
    Seamounts,
    Shields,
}
/// A lattice's place, all its volcano hangs on but its world: what to keep it by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spot {
    pub lattice: Lattice,
    pub face: usize,
    pub i: i32,
    pub j: i32,
}
impl Lattice {
    fn salt(self) -> u32 {
        match self {
            Lattice::Vents => 2054,
            Lattice::Seamounts => 2057,
            Lattice::Shields => 2058,
        }
    }
    /// How far apart its places are, and the widest cells that show them, km.
    pub fn spacing(self) -> (f64, f64) {
        match self {
            Lattice::Vents => (40.0, 10.0),
            Lattice::Seamounts => (120.0, 40.0),
            Lattice::Shields => (30.0, 3.0),
        }
    }
    pub fn of(regime: Regime) -> &'static [Lattice] {
        match regime {
            Regime::Plates => &[Lattice::Vents, Lattice::Seamounts],
            Regime::Stagnant | Regime::Dead => &[Lattice::Seamounts],
            Regime::Episodic => &[Lattice::Shields, Lattice::Seamounts],
            Regime::Heatpipe | Regime::Ice => &[],
        }
    }
    pub fn across(self, radius_km: f64) -> i32 {
        sums::round((PI / 2.0) * (radius_km / self.spacing().0)).max(1.0) as i32
    }
}

impl<P: Places> SmallFacts<'_, P> {
    /// What stands at a lattice's place, if anything.
    pub fn at(&self, s: Spot) -> Option<Volcano> {
        let l = f64::from(s.lattice.across(self.radius_km));
        let mut random = Draws::of([self.seed, s.lattice.salt(), s.face as u32, s.i.cast_unsigned(), s.j.cast_unsigned()]);
        let (i, j) = (f64::from(s.i), f64::from(s.j));
        // (Never at a lattice place's very edge; and as many a km² all over: its places smaller towards its faces' edges, fewer of them kept.)
        let (x, y) = ((i + 0.15 + 0.7 * random.share()) / l, (j + 0.15 + 0.7 * random.share()) / l);
        let (a, b) = ((2.0 * (i + 0.5)) / l - 1.0, (2.0 * (j + 0.5)) / l - 1.0);
        if random.share() >= 1.0 / sums::pow(1.0 + a * a + b * b, 1.5) {
            return None;
        }
        let d = face_way(s.face, x, y);
        match s.lattice {
            Lattice::Vents => self.vent(d, &mut random),
            Lattice::Seamounts => self.seamount(d, &mut random),
            Lattice::Shields => self.shield(d, &mut random),
        }
    }
    /// Whether an arc or a rift has a volcano there.
    fn vents(&self, d: V3, random: &mut Draws) -> bool {
        if self.places.maybe(d) & 1 == 0 {
            return false;
        }
        let p = self.places.place_at(d);
        if (p.meet == 2 || p.meet == 3) && p.push > 0.15 {
            // Over where the sinking plate reaches some 100 km down: a set distance from the trench along each segment.
            let from = 120.0 + 25.0 * sums::round(4.0 * self.places.noise(d, 400.0, 2056));
            (p.edge - from).abs() <= 20.0
        } else {
            p.meet == 6 && p.push < -0.15 && (p.edge < 40.0 || (p.edge - 170.0).abs() < 20.0) && random.share() <= 0.3
        }
    }
    fn vent(&self, d: V3, random: &mut Draws) -> Option<Volcano> {
        if !self.vents(d, random) {
            return None;
        }
        let rad = |km: f64| km / self.radius_km;
        let state = match random.share() {
            r if r < 0.6 * self.heat.min(1.5) => State::Active,
            r if r < (0.6 + 0.25) * self.heat.min(1.5) => State::Dormant,
            _ => State::Extinct,
        };
        let out = state == State::Extinct;
        let worn = if out { 0.6 } else { 1.0 };
        if random.share() < 0.1 {
            // A caldera: the bowl left by a great eruption.
            let across = 4.0 + 14.0 * sums::pow(random.share(), 2.0);
            let deep = (300.0 + 800.0 * random.share()) * worn;
            let age = if out { 2.0 } else { 0.05 };
            return Some(Volcano { at: d, kind: Kind::Caldera, wide: rad(across * 1.4), high: 400.0 * worn, crater: rad(across / 2.0), deep, age, state, chain: -1 });
        }
        let high = ((1500.0 + 2000.0 * sums::pow(random.share(), 1.5)) / self.gravity.max(0.1)) * worn;
        let wide = rad(((high / worn) * (2.5 + 2.5 * random.share())) / 1000.0);
        let (crater, age) = if out { (0.0, 2.0) } else { (0.06 * wide, 0.1) };
        Some(Volcano { at: d, kind: Kind::Strato, wide, high, crater, deep: 150.0, age, state, chain: -1 })
    }
    fn seamount(&self, d: V3, random: &mut Draws) -> Option<Volcano> {
        if random.share() > 0.9 || self.places.maybe(d) & 2 == 0 {
            return None;
        }
        let p = self.places.place_at(d);
        if p.below < 2000.0 || p.crust > 0.3 {
            return None;
        }
        let high = (1000.0 / sums::sqrt((1.0 - random.share()).max(0.0625))).min(4000.0);
        let wide = (high * (5.0 + 5.0 * random.share())) / 1000.0 / self.radius_km;
        let age = 10.0 + 70.0 * random.share();
        Some(Volcano { at: d, kind: Kind::Seamount, wide, high, crater: 0.0, deep: 0.0, age, state: State::Extinct, chain: -1 })
    }
    fn shield(&self, d: V3, random: &mut Draws) -> Option<Volcano> {
        if random.share() > 0.6 {
            return None;
        }
        let across = 1.6 + 3.4 * sums::pow(random.share(), 2.0);
        let high = (30.0 + 170.0 * random.share()) / self.gravity.max(0.1);
        let age = 100.0 * random.share();
        Some(Volcano { at: d, kind: Kind::Shield, wide: across / 2.0 / self.radius_km, high, crater: 0.0, deep: 0.0, age, state: State::Extinct, chain: -1 })
    }

    /// The lattices' places within `reach` radians of `middle`, on a level whose cells are `cell_km` across; its arcs' and its rifts' alone (`vents`).
    pub fn spots(&self, middle: V3, reach: f64, cell_km: f64, vents: bool) -> Vec<Spot> {
        let mut out = Vec::new();
        for lattice in Lattice::of(self.regime) {
            if cell_km > lattice.spacing().1 || (vents && *lattice != Lattice::Vents) {
                continue;
            }
            let n = lattice.across(self.radius_km);
            for face in 0..6 {
                let Some([i0, i1, j0, j1]) = span(face, middle, reach + 60.0 / self.radius_km, n) else { continue };
                out.extend((i0..=i1).flat_map(|i| (j0..=j1).map(move |j| Spot { lattice: *lattice, face, i, j })));
            }
        }
        out
    }
    /// What stands within `reach` radians of `middle`; `at`: what stands at a place, asked or remembered by who calls.
    pub fn small_volcanoes(&self, middle: V3, reach: f64, cell_km: f64, vents: bool, at: impl FnMut(Spot) -> Option<Volcano>) -> Vec<Volcano> {
        let near = sums::cos((reach + 60.0 / self.radius_km).min(PI));
        self.spots(middle, reach, cell_km, vents).into_iter().filter_map(at).filter(|v| dot(v.at, middle) > near).collect()
    }
}

/// Which of a face's `n` by `n` places may lie within `reach` radians of a way.
pub fn span(face: usize, middle: V3, reach: f64, n: i32) -> Option<[i32; 4]> {
    let on = on_face(face, middle);
    if on.is_none() && reach < 0.3 {
        return None;
    }
    let l = f64::from(n);
    let (s, t) = on.unwrap_or((0.5, 0.5));
    // (An angle is as much as (1 + a²) / 2 of a face's s or t at its coordinate a: never more inside it.)
    let wide = |s: f64| sums::pow(2.0 * s - 1.0, 2.0);
    let w = if on.is_some() { (reach * (1.0 + wide(s).max(wide(t)))) / 2.0 + 1.0 / l } else { 1.0 };
    let (lo, hi) = (|v: f64| (((v - w) * l).floor() as i32).max(0), |v: f64| (((v + w) * l).floor() as i32).min(n - 1));
    Some([lo(s), hi(s), lo(t), hi(t)])
}
/// Where a way lies on a face of the cube seen from its middle, or none where it faces away.
fn on_face(face: usize, [x, y, z]: V3) -> Option<(f64, f64)> {
    let (ma, sc, tc) = match face {
        0 => (x, -z, -y),
        1 => (-x, z, -y),
        2 => (y, x, z),
        3 => (-y, x, -z),
        4 => (z, x, -y),
        _ => (-z, -x, -y),
    };
    if ma < 0.3 { None } else { Some(((sc / ma + 1.0) / 2.0, (tc / ma + 1.0) / 2.0)) }
}
