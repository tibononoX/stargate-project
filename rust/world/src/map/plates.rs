use base::stream::Stream;
use base::sums::{self, smooth};
use rules::geology::GlobeLand;
use serde::Serialize;

use super::coasts::{OLDEST, RIDGE_REACH, SPREADING, floor_depth, thinned, trench};
use super::rock::RockShape;
use super::volcanoes::on_sphere;
use super::ways::{Soft, Turns, V3, angle, bell, fbm, unit};

/// A plate: its middle, how far it reaches (radians, taken off its places' distance), how it turns (an axis, its speed), whether it carries a continent.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plate {
    pub at: V3,
    pub weight: f64,
    pub spin: V3,
    pub continent: bool,
}
/// As many big ones as its size makes (Earth's 7), as many small ones, each turning its own way: their middles and weights on one stream, their poles on
/// another, so that a draw added to one never moves the other.
pub fn plates_of(seed: u32, radius: f64) -> Vec<Plate> {
    let (mut random, mut poles) = (Stream::new(seed, 2002), Stream::new(seed, 2003));
    random.share();
    let majors = sums::round(7.0 * sums::pow(radius, 2.0) * (0.7 + 0.7 * random.share())).max(3.0).min(16.0) as usize;
    let sphere = |r: &mut Stream| {
        let a = r.share();
        on_sphere(a, r.share())
    };
    (0..majors * 2)
        .map(|i| {
            let at = sphere(&mut random);
            let weight = if i < majors { 0.18 + 0.12 * random.share() } else { 0.0 };
            let pole = sphere(&mut poles);
            let speed = 0.5 + poles.share();
            Plate { at, weight, spin: pole.map(|c| c * speed), continent: false }
        })
        .collect()
}

/// What two plates make where they meet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Meet {
    #[default]
    None,
    /// Two continents pushed together.
    Range,
    /// An ocean going under a continent.
    Coast,
    /// An arc of volcanic islands.
    Arc,
    Trench,
    /// An ocean's ridge.
    Ridge,
    /// A rift valley.
    Rift,
}

/// How many sizes finer each of a place's noises goes at a level whose cells are so many km: none at the first level.
#[derive(Clone, Copy, Debug, Default)]
pub struct Finer {
    pub warp: usize,
    pub crust: usize,
    pub interior: usize,
    pub floor: usize,
    pub worn: usize,
    pub swell: usize,
    pub rough: usize,
    pub rift: usize,
}
/// Down to some two and a half of its cells, each noise of a radius over k, its first `octaves` sizes the first level's.
pub fn finer_for(cell_km: f64, radius_km: f64) -> Finer {
    let more = |k: f64, octaves: f64| ((sums::log(radius_km / (k * 2.5 * cell_km)) / sums::log(2.03)).floor() + 1.0 - octaves).max(0.0) as usize;
    Finer {
        warp: more(2.2, 3.0),
        crust: more(2.4, 5.0),
        interior: more(4.0, 3.0),
        floor: more(6.0, 2.0),
        worn: more(5.5, 2.0),
        swell: more(1.6, 5.0),
        rough: more(5.0, 3.0),
        rift: more(12.0, 2.0),
    }
}

/// Round a place: the plate it is on, the next two, the nearest of the other kind (none: no such); how far off each is, radians, their reach taken off.
#[derive(Clone, Copy, Debug, Default)]
pub struct Round {
    pub first: usize,
    pub second: usize,
    pub third: usize,
    pub facing: Option<usize>,
    pub near: f64,
    pub next: f64,
    pub after: f64,
    pub faced: f64,
}

/// What a world's land is made from, as its plates have it: how much wider than its continents grew they have spread.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ground {
    pub land: GlobeLand,
    pub plates: Vec<Plate>,
    pub radius_km: f64,
    pub spread: f64,
    #[serde(skip)]
    pub turns: Turns,
    /// A small moon's shape: its land, where a world's has its swells.
    #[serde(skip)]
    pub rock: Option<RockShape>,
}
/// How much continental crust a plate's own places have, before its noise.
pub const CRUST_LAND: f64 = 0.64;
pub const CRUST_SEA: f64 = 0.1;
/// Near where three plates meet, its two nearest edges each make so much of its land, so many km before one is wholly the nearer.
pub const JUNCTION: f64 = 150.0;

/// A place's land before its sea and its volcanoes: its height (m), how mountainous; how its plates move there, what they make, by how much (m), its crust.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
    pub raw: f64,
    pub mount: f64,
    pub push: f64,
    pub meet: Meet,
    pub shift: f64,
    pub crust: f64,
}
/// A range across its belt, a wedge: highest `crest` km from the plates' edge, falling steeper on the side the rock is pushed up from.
pub fn wedge(edge: f64, crest: f64, steep: f64, gentle: f64) -> f64 {
    bell(edge - crest, if edge < crest { steep } else { gentle })
}
/// How two plates move against each other at a place of the first: over 0 they push together, under it they part, in their own speeds (1 some 6 cm a year).
pub fn push_of(mine: &Plate, other: &Plate, [x, y, z]: V3) -> f64 {
    let [mut tx, mut ty, mut tz] = [other.at[0] - mine.at[0], other.at[1] - mine.at[1], other.at[2] - mine.at[2]];
    let up = x * tx + y * ty + z * tz;
    tx -= x * up;
    ty -= y * up;
    tz -= z * up;
    let l = match sums::sqrt(tx * tx + ty * ty + tz * tz) {
        0.0 => 1.0,
        l => l,
    };
    let [sx, sy, sz] = [other.spin[0] - mine.spin[0], other.spin[1] - mine.spin[1], other.spin[2] - mine.spin[2]];
    let v = -((sy * z - sz * y) * tx + (sz * x - sx * z) * ty + (sx * y - sy * x) * tz) / l;
    v.max(-1.5).min(1.5)
}
fn off_of(p: &Plate, w: V3) -> f64 {
    angle(w, p.at) - p.weight
}

impl Ground {
    /// What its land's noises add to their salts: each world's continents its own.
    pub fn own_salt(&self) -> i32 {
        100 * (self.land.salt % 99_991) as i32
    }
    fn noise(&self, d: V3, k: f64, octaves: usize, salt: i32, finer: usize) -> f64 {
        fbm(&self.turns, d, Soft { k, octaves, salt, finer })
    }
    /// A place's way as its plates see it: a little aside, so that their edges are never straight.
    pub fn swerved(&self, d: V3, finer: usize) -> V3 {
        let n = self.own_salt();
        unit(core::array::from_fn(|i| d[i] + 0.3 * (self.noise(d, 2.2, 3, n + 41 + i as i32, finer) - 0.5)))
    }
    /// Which plates are round a place (`w`: its way, swerved).
    pub fn round(&self, w: V3) -> Round {
        let far = f64::INFINITY;
        let mut r = Round { near: far, next: far, after: far, faced: far, ..Round::default() };
        let (mut land, mut sea) = ((None, far), (None, far));
        for (k, p) in self.plates.iter().enumerate() {
            let off = off_of(p, w);
            if off < r.near {
                (r.third, r.after, r.second, r.next, r.first, r.near) = (r.second, r.next, r.first, r.near, k, off);
            } else if off < r.next {
                (r.third, r.after, r.second, r.next) = (r.second, r.next, k, off);
            } else if off < r.after {
                (r.third, r.after) = (k, off);
            }
            let other = if p.continent { &mut land } else { &mut sea };
            if off < other.1 {
                *other = (Some(k), off);
            }
        }
        (r.facing, r.faced) = if self.plates.get(r.first).is_some_and(|p| p.continent) { sea } else { land };
        r
    }
    /// How far the nearest edge between its plates is, km.
    pub fn edge(&self, r: &Round) -> f64 {
        ((r.next - r.near) / 2.0) * self.radius_km
    }
    /// The noise over all its plates' crust: their coasts their own, bays and peninsulas.
    pub fn grain(&self, d: V3, finer: usize) -> f64 {
        1.9 * (self.noise(d, 2.4, 5, self.own_salt() + 51, finer) - 0.5) + self.spread
    }
    /// A place's crust, under 0.3 an ocean's floor, over 0.7 a continent's: its plate's, its grain, thinned out towards a plate of the other kind.
    pub fn crust(&self, d: V3, r: &Round, grain: f64) -> f64 {
        let mine = &self.plates[r.first];
        let Some(facing) = r.facing else { return (if mine.continent { CRUST_LAND } else { CRUST_SEA }) + grain };
        let off = ((r.faced - r.near) / 2.0) * self.radius_km;
        let thin = thinned(if mine.continent { off } else { -off }, push_of(mine, &self.plates[facing], d), grain - self.spread);
        CRUST_SEA + (CRUST_LAND - CRUST_SEA) * thin + grain
    }
    /// How old its ocean's floor is there, Myr: since the nearest of its plate's ridges made it, as fast as its plates part there.
    pub fn floor_age(&self, d: V3, w: V3, r: &Round) -> f64 {
        let mine = &self.plates[r.first];
        let mut age = OLDEST;
        for (_, other) in self.plates.iter().enumerate().filter(|(k, _)| *k != r.first) {
            let edge = ((off_of(other, w) - r.near) / 2.0) * self.radius_km;
            // (Too far for its floor to be its, or for it to be any younger than it is already.)
            let near = 1.0 - smooth(RIDGE_REACH[0], RIDGE_REACH[1], (edge * 6371.0) / self.radius_km);
            if near <= 0.0 || edge >= age * SPREADING * 1.5 {
                continue;
            }
            let push = push_of(mine, other, d);
            if push < 0.0 {
                age = age.min(edge / (SPREADING * -push * near));
            }
        }
        age
    }

    /// What a place's land is, by the plates round it (none: one crust); `deep`: how deep its ocean's floor lies for its age there, m.
    pub fn shape(&self, d: V3, r: Option<&Round>, deep: f64, finer: &Finer) -> Shape {
        let own = self.own_salt();
        if let Some(rock) = &self.rock {
            return Shape { raw: rock.height(d), ..Shape::default() };
        }
        let Some(r) = r.filter(|_| !self.plates.is_empty()) else {
            // One crust, one-peaked land: broad swells and basins, its lows filled by what water it has.
            let raw = self.land.peak * 0.7 * (self.noise(d, 1.6, 5, (self.land.salt % 997) as i32, finer.swell) - 0.5);
            return Shape { raw, mount: smooth(0.55, 0.75, self.noise(d, 5.0, 3, own + 31, finer.rough)), ..Shape::default() };
        };
        let grain = self.grain(d, finer.crust);
        let continent = smooth(0.3, 0.7, self.crust(d, r, grain));
        let interior = 300.0 + 800.0 * (self.noise(d, 4.0, 3, own + 52, finer.interior) - 0.5);
        let floor = -deep - 600.0 * (self.noise(d, 6.0, 2, own + 53, finer.floor) - 0.5);
        let before = floor + (interior - floor) * continent;
        let mut here = Here { ground: self, d, r, deep, grain, continent, rift: finer.rift, h: before, up: 0.0, parted: 0.0, push: 0.0, meet: Meet::None };
        // What its two nearest edges make there, each as much as it is the nearer: never a step where one takes over from the other.
        let (e2, e3) = (self.edge(r), ((r.after - r.near) / 2.0) * self.radius_km);
        let nearer = 0.5 + 0.5 * smooth(0.0, JUNCTION, e3 - e2);
        (here.push, here.meet) = here.makes(r.second, e2, nearer, true);
        here.makes(r.third, e3, 1.0 - nearer, false);
        // Old ranges worn low across the continents' insides (the Appalachians, the Urals).
        let worn = continent * smooth(0.82, 0.95, 1.0 - (2.0 * self.noise(d, 5.5, 2, own + 54, finer.worn) - 1.0).abs()) * 0.35;
        Shape {
            raw: here.h + self.land.peak * 0.18 * worn,
            mount: (here.up + worn).min(1.0),
            push: here.push,
            meet: here.meet,
            shift: here.h - before + here.parted,
            crust: continent,
        }
    }
}

/// A place while its plates' edges shape it.
struct Here<'a> {
    ground: &'a Ground,
    d: V3,
    r: &'a Round,
    deep: f64,
    grain: f64,
    continent: f64,
    rift: usize,
    h: f64,
    up: f64,
    parted: f64,
    push: f64,
    meet: Meet,
}
impl Here<'_> {
    /// How much of a continent a plate brings to their edge there: its own crust, before it thins out.
    fn brings(&self, p: &Plate) -> f64 {
        smooth(0.3, 0.7, (if p.continent { CRUST_LAND } else { CRUST_SEA }) + self.grain)
    }
    /// What an edge `edge` km off makes there with another plate, so much of it (`part`); the nearest's alone parts its floor.
    fn makes(&mut self, with: usize, edge: f64, part: f64, nearest: bool) -> (f64, Meet) {
        if part <= 0.0 || !edge.is_finite() {
            return (0.0, Meet::None);
        }
        let mine = &self.ground.plates[self.r.first];
        let other = &self.ground.plates[with];
        let push = push_of(mine, other, self.d);
        let (here, there) = (self.brings(mine), self.brings(other));
        let mut meet = Meet::None;
        if push > 0.05 {
            // (How far over the plate that stays up, km, under 0 out on the one that dives: of two of a kind, the one listed first stays up.)
            let over = if self.r.first < with { edge } else { -edge };
            self.together(push.min(1.0), edge, over, part, (here, there));
            meet = match (here > 0.5, there > 0.5) {
                (true, true) => Meet::Range,
                (true, false) => Meet::Coast,
                (false, true) => Meet::Trench,
                (false, false) => {
                    if over < 0.0 {
                        Meet::Trench
                    } else {
                        Meet::Arc
                    }
                }
            };
        } else if push < -0.05 {
            let m = (-push).min(1.0);
            // Parting: a rift valley and its shoulders in a continent, its floor broken along it into basins some hundreds of km long.
            let basins = 0.25 + 0.75 * smooth(0.35, 0.65, self.ground.noise(self.d, 12.0, 2, self.ground.own_salt() + 55, self.rift));
            let shoulder = bell(edge - 170.0, 110.0);
            self.h += part * self.continent * (-1300.0 * basins * bell(edge, 90.0) + 600.0 * shoulder) * m;
            self.up += part * self.continent * 0.3 * m * shoulder;
            if nearest {
                self.parted = (1.0 - self.continent) * (floor_depth(OLDEST) - self.deep);
            }
            meet = if self.continent > 0.5 { Meet::Rift } else { Meet::Ridge };
        }
        (push, meet)
    }
    /// Two continents: the highest range, its steep front over the plate that dives, a long slope and a plateau behind it (the Himalaya and Tibet). An ocean
    /// going under a continent: a cordillera on its coast (the Andes). Two oceans: an arc of volcanic islands (Japan) behind its trench.
    fn together(&mut self, m: f64, edge: f64, over: f64, part: f64, (here, there): (f64, f64)) {
        let (both, landward, seaward, seas) = (here * there, here * (1.0 - there), (1.0 - here) * there, (1.0 - here) * (1.0 - there));
        let range = m * (0.62 * bell(over, if over < 0.0 { 150.0 } else { 320.0 }) + 0.25 * bell(over - 360.0, 520.0));
        let coast = m * (landward * wedge(edge, 170.0, 110.0, 300.0) + seaward * wedge(-edge, 170.0, 110.0, 300.0));
        let arc = 0.7 * m * bell(over - 140.0, 80.0);
        self.up += part * (both * range + coast + seas * arc);
        let sunk = 3500.0 * m * (landward * trench(edge) + seaward * trench(-edge) + seas * trench(over));
        self.h += part * (self.ground.land.peak * (0.62 * both * range + 0.55 * coast) + (self.deep + 900.0) * 1.3 * seas * arc - sunk);
    }
}
