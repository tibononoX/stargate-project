use core::f64::consts::PI;

use base::num::{F8, M8, V2, V3 as Three, V4, Wide};
use base::stream::Stream;
use base::sums;

use super::GlobeMap;
use super::craters::CRATER_CELLS;
use super::crew::Crew;
use super::ways::{Turns, V3};
use base::bytemuck::Zeroable;

use crate::gateLand::eight;
use crate::gateLand::one::State;
use crate::given::{Lattices, World_};
use crate::numbers::{CUT, RANGES, SPURS, gullies_of};

/// Where in its relief's pattern a gate stands, m: one of these by its world's seed, where its parts are gentlest at once within 20 m, the jumper's place in it. In the
/// game's own land, with its ranges, its spurs and its gullies (found by `examples/flat_spot.rs`); in today's, without them (found by today's web/scripts/ownSearch.ts).
const CARVED_AT: [V3; 12] = [
    // (An open flat, as every gate had till 2026-12-27; the rest as unlike it and one another as could be found.)
    [21_177.88, -23_939.99, 28_976.81],
    // A hill's top.
    [-34_829.68, 21_701.69, 31_345.94],
    // A slope's shoulder.
    [22_572.76, -32_795.22, 35_173.31],
    // A flat over lower land on two sides.
    [29_814.98, -23_440.30, -10_855.21],
    // A ridge's back.
    [-26_364.63, -39_770.74, -27_267.81],
    // A slope's foot.
    [-34_262.93, -18_050.81, -21_899.16],
    // A low rise.
    [32_287.73, -7678.35, -2603.53],
    // A shelf, the land falling before it.
    [11_291.40, -23_748.89, -28_938.15],
    // A hollow open on two sides.
    [-1471.53, 2353.95, -27_075.02],
    // A ledge.
    [27_334.79, 9368.88, -9730.99],
    // A spur's end.
    [-26_666.54, -31_285.18, -26_424.17],
    // A saddle.
    [5443.95, -28_180.93, -7514.70],
];
/// The draw a world's is by (`Stream`).
const SPOT: u32 = 2932;
const OWN_AT: V3 = [38_962.22, -9259.59, -13_103.65];
/// What the game's own land has over today's: how high its ranges stand, how deep its spurs' valleys are, m, how gullied its slopes are; none of it: today's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carved {
    pub ranges: f64,
    pub spurs: f64,
    pub gullies: f64,
    /// Which of the pattern's level spots its gate stands on (`CARVED_AT`).
    pub spot: usize,
}
impl Carved {
    /// A map's, as its numbers tell its rules (`numbers::of`), its gate's spot by its world's seed; none where it is held to today's (`Facts::ranges`).
    pub fn of(map: &GlobeMap, ours: bool, seed: u32) -> Carved {
        let spot = Stream::new(seed, SPOT).whole() as usize % CARVED_AT.len();
        if ours { Carved { ranges: RANGES, spurs: SPURS, gullies: gullies_of(map.kit.no_water, map.craters.cut), spot } } else { Carved::default() }
    }
    /// Where in its relief's pattern its gate stands, m.
    pub fn at(&self) -> V3 {
        if self.spurs > 0.0 { CARVED_AT[self.spot % CARVED_AT.len()] } else { OWN_AT }
    }
}
/// The steepest the gate's own ground may be, degrees; how far round it that is judged, m; and its region.
pub const FLAT: f64 = 1.0;
pub const OWN: [f64; 3] = [5.0, 10.0, 20.0];
const REGION: [f64; 2] = [100.0, 300.0];
/// The lattices' sizes, m, and the turn the first takes.
pub const SIZES: [f64; 16] = [130.0, 47.0, 13.0, 3.0, 1900.0, 620.0, 210.0, 3900.0, 9000.0, 3700.0, 5200.0, 2100.0, 860.0, 340.0, 18.0, 32.0];
const TURN: usize = 3;

/// The land round a gate, the same round every gate: its own rules (`rules/gateLand.wgsl`) asked where every gate stands.
pub struct Own {
    lattices: Lattices,
    world: World_,
}
impl Own {
    /// On a planet of that radius, its land so carved.
    pub fn new(radius_km: f64, carved: Carved) -> Own {
        Own::standing(radius_km, carved, carved.at())
    }
    /// The same with its gate elsewhere in its relief's pattern, m.
    pub fn standing(radius_km: f64, carved: Carved, gate: V3) -> Own {
        let (turns, mut lattices, mut world) = (Turns::default(), Lattices::zeroed(), World_::zeroed());
        (world.R_, world.cutK_) = ((radius_km * 1000.0) as f32, (radius_km * 1000.0 / CUT) as f32);
        (world.ranges_, world.spurs_, world.gullies_) = (carved.ranges as f32, carved.spurs as f32, carved.gullies as f32);
        for (i, size) in SIZES.iter().chain(&CRATER_CELLS).enumerate() {
            let m = turns.of(TURN + i).map(|v| v / size);
            let at: V3 = core::array::from_fn(|r| m[3 * r] * gate[0] + m[3 * r + 1] * gate[1] + m[3 * r + 2] * gate[2]);
            let (cell, within) = (at.map(|v| v.floor() as i32), at.map(|v| (v - v.floor()) as f32));
            (lattices.cell[i], lattices.within[i]) = (V4::new(cell[0], cell[1], cell[2], 0), V4::new(within[0], within[1], within[2], 0.0));
        }
        Own { lattices, world }
    }
}
fn off(x: f64, z: f64) -> Three<f32> {
    Three::new(x as f32, 0.0, z as f32)
}

impl Own {
    /// Its lattices' sizes, m.
    pub const SIZES: [f64; 16] = SIZES;
    /// A lattice's noise at the gate, 0 to 1 about.
    pub fn lattice(&self, i: usize, n: i32) -> f64 {
        f64::from(State::new(&self.world, &self.lattices).gateNoise(off(0.0, 0.0), i as i32, n))
    }
    /// How high its finest bumps stand at the gate, m.
    pub fn fine(&self) -> f64 {
        self.fine_at(0.0, 0.0)
    }
    /// The same at a place by it, m each way.
    pub fn fine_at(&self, x: f64, z: f64) -> f64 {
        f64::from(State::new(&self.world, &self.lattices).gateFine(off(x, z)))
    }
    /// Eight places at once, each by its map, so high over its sea, m (`over`): how cut its land is there; its hills, uplands and massifs at the gate, m, as
    /// mountainous as that (`belts`), formed by its climate (its year's warmth, °C, its rain, m a year, what its rain's season adds to its dry edge); what
    /// they rise about; then what is drawn over its map, its rolling land `mid` there: all it adds to it, its beaches with it, and how much of its rolling
    /// land it has and of its bumps.
    pub fn drawn(&self, belts: &[f64; 8], climate: &[[f64; 3]; 8], over: &[f64; 8], mid: f64) -> [Over; 8] {
        let (mut s, all) = (eight::State::new(&self.world, &self.lattices), M8::all(true));
        let lanes = |f: &dyn Fn(usize) -> f64| f32::lanes(|k| f(k) as f32);
        let cut = s.gateCut(all, lanes(&|k| over[k]));
        let by = V2::new(lanes(&|k| belts[k]), cut);
        let formed = Three::new(lanes(&|k| climate[k][0]), lanes(&|k| climate[k][1]), lanes(&|k| climate[k][2]));
        let zero = F8::all(0.0);
        let relief = s.gateRelief(all, Three::new(zero, zero, zero), by, formed);
        let about = s.mean_;
        let v = s.gateOver(all, lanes(&|k| over[k]), F8::all(mid as f32), relief, about);
        let (relief, about, adds, rolls, bumps, cut) = (relief.array(), about.array(), v.x.array(), v.y.array(), v.z.array(), cut.array());
        core::array::from_fn(|k| Over {
            rugged: cut[k].into(),
            relief: relief[k].into(),
            about: about[k].into(),
            adds: adds[k].into(),
            rolls: rolls[k].into(),
            bumps: bumps[k].into(),
        })
    }
    /// How high its bare relief stands at a place by the gate, m each way, on eight lands: how mountainous and how cut each is.
    pub fn bare(&self, x: f64, z: f64, belts: &[f64; 8], rugged: &[f64; 8]) -> [f64; 8] {
        let (mut land, lanes) = (eight::State::new(&self.world, &self.lattices), |v: &[f64; 8]| f32::lanes(|k| v[k] as f32));
        land.gateBare(M8::all(true), Three::new(F8::all(x as f32), F8::all(0.0), F8::all(z as f32)), V2::new(lanes(belts), lanes(rugged))).array().map(f64::from)
    }
    /// Its steepest rise over run round the gate, on its own ground and over its region.
    fn steepest(&self, belts: f64, rugged: f64) -> [f64; 2] {
        let (mut land, all) = (eight::State::new(&self.world, &self.lattices), M8::all(true));
        let by = V2::new(F8::all(belts as f32), F8::all(rugged as f32));
        let mut at = |x: [f64; 8], z: [f64; 8]| land.gateBare(all, Three::new(f32::lanes(|k| x[k] as f32), F8::all(0.0), f32::lanes(|k| z[k] as f32)), by).array().map(f64::from);
        let middle = at([0.0; 8], [0.0; 8])[0];
        let mut round = |radii: &[f64]| {
            let mut most = 0.0f64;
            for (r, half) in radii.iter().flat_map(|r| [(*r, 0.0), (*r, 8.0)]) {
                let ways: [(f64, f64); 8] = core::array::from_fn(|k| sums::sin_cos(((half + k as f64) / 16.0) * 2.0 * PI));
                let high = at(ways.map(|w| r * w.1), ways.map(|w| r * w.0));
                most = high.iter().fold(most, |most, h| most.max((h - middle).abs() / r));
            }
            most
        };
        [round(&OWN), round(&REGION)]
    }
}

/// What is drawn over a place of a map at its gate: how cut its land is, 0 to 1; its own relief, m, and what that rises about; all that adds to its map's height, its beaches with it; how
/// much of its rolling land it has there, and of its bumps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Over {
    pub rugged: f64,
    pub relief: f64,
    pub about: f64,
    pub adds: f64,
    pub rolls: f64,
    pub bumps: f64,
}

/// How far apart its rings are worked out, by how mountainous and how cut its land is.
const STEPS: f64 = 0.05;
/// How steep the gate's ground is for any land up to so mountainous, worked out once, read between its steps.
pub struct Rings {
    most: Vec<[f64; 2]>,
    across: usize,
}
impl Rings {
    pub fn new(own: &Own, belts: f64, crew: Crew<'_>) -> Rings {
        let (across, down) = ((belts.max(0.0) / STEPS) as usize + 2, (1.0 / STEPS) as usize + 2);
        Rings { most: crew.fill(across * down, |k| own.steepest((k % across) as f64 * STEPS, (k / across) as f64 * STEPS)), across }
    }
    /// How steep the gate's own ground is, and its region, degrees, its planet sloping so much there.
    pub fn steep(&self, belts: f64, rugged: f64, tilt: f64) -> [f64; 2] {
        let (x, y) = (belts.max(0.0) / STEPS, rugged.max(0.0) / STEPS);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let at = |i: f64, j: f64| self.most[j as usize * self.across + (i as usize).min(self.across - 1)];
        let four = [at(i, j), at(i + 1.0, j), at(i, j + 1.0), at(i + 1.0, j + 1.0)];
        core::array::from_fn(|k| {
            let most = (four[0][k] * (1.0 - u) + four[1][k] * u) * (1.0 - v) + (four[2][k] * (1.0 - u) + four[3][k] * u) * v;
            (sums::atan(most + tilt) * 180.0) / PI
        })
    }
}
