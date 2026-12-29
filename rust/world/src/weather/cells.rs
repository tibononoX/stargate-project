//! Its showers and its storms, one by one: born in a fixed grid on its map's cube, slot by slot, by their place's towers then; each decided once, at its birth, and
//! carried by the wind aloft. The same whoever asks, from wherever (docs/rust-weather-plan/04, "Cells").
use base::sums;

use super::Grounds;
use super::systems::{Systems, over_and_aloft};
use crate::given::{Systems_, World_};
use crate::map::ways::{V3, cell_of, cross, dot, face_way, unit};

/// A grid cell's side at a face's middle, km; how many of them, across and down, share one look at the weather.
const GRID: f64 = 8.0;
const SHARED: usize = 4;
/// Those born within so long are drawn together, h.
pub const SLOT: f64 = 0.5;
/// How long one lives, h, its least and its most; how far it reaches, km: its least, how much more the widest does.
const LIVES: [f64; 2] = [0.5, 1.0];
const WIDE: [f64; 2] = [5.0, 9.0];
/// No place is told more covered by towers than that.
const COVERED: f64 = 0.7;
/// Its cover over its place and its life, km² h, in the mean of all: so many born that together they cover what the climate asks (Poisson: `1 − e^(−ρA)`). Its
/// reach's square in the mean, by how much of its disc and of its life its cover fills (`Shower::cover`, `shown`).
const FILLS: [f64; 2] = [0.575, 0.725];
/// It rains so far through its life, from and to.
const RAINS: [f64; 2] = [0.2, 0.9];
fn covers() -> f64 {
    let (least, more) = (WIDE[0], WIDE[1]);
    let wide = least * least + 2.0 * least * more / 3.0 + more * more / 5.0;
    std::f64::consts::PI * wide * FILLS[0] * FILLS[1] * (LIVES[0] + LIVES[1]) / 2.0
}
/// How much of what its showers cover they rain on, so that it rains `often` in a climate with so much of `towers`. Their cover comes all at once or not at all (`weather.wgsl`
/// `covered_`: evenly from none to whole within its ramp), and under many over each other it rains more than by its mean: a sky covered by `s` has rain over `1 - (1 - s)^k` of it.
fn raining(towers: f64, often: f64) -> f64 {
    let towers = towers.clamp(1e-6, 1.0);
    let wide = 0.3f64.min(2.0 * towers.min(1.0 - towers)).max(0.001);
    let open = sums::log(1.0 - COVERED);
    let rained = |k: f64| {
        let most = 1.0 - sums::exp(k * open);
        let ramp = COVERED - (1.0 - sums::exp((k + 1.0) * open)) / (k + 1.0) + (1.0 - COVERED) * most;
        wide * ramp + (towers - 0.5 * wide).max(0.0) * most
    };
    let (mut least, mut more) = (0.0, 2.0);
    for _ in 0..24 {
        let k = 0.5 * (least + more);
        if rained(k) < often { least = k } else { more = k }
    }
    0.5 * (least + more)
}
fn ease(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn hashed(key: u32, salt: i32) -> f64 {
    f64::from(base::stream::cell(key.cast_signed(), 0, 0, salt)) / 4_294_967_296.0
}

/// One, as it was decided at its birth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shower {
    /// Where and when (h since the epoch), and which way it goes from there, of the world's radii an hour.
    pub from: V3,
    pub born: f64,
    pub goes: V3,
    /// h; km.
    pub life: f64,
    pub wide: f64,
    /// How far from its middle it rains, of its reach; how hard, mm/h; how strong it is beside its place's others (1 in the mean).
    pub rains: f64,
    pub hard: f64,
    pub strong: f64,
    /// °C at its ground, where it was born; how much of that was land.
    pub warmth: f64,
    pub land: f64,
    /// Its own number: what else is drawn of it goes by it.
    pub key: u32,
}
impl Shower {
    /// How far through its life at a moment: alive from 0 to 1.
    pub fn age(&self, hours: f64) -> f64 {
        (hours - self.born) / self.life
    }
    pub fn at(&self, hours: f64) -> V3 {
        let by = hours - self.born;
        unit(core::array::from_fn(|k| self.from[k] + self.goes[k] * by))
    }
    /// How much of it stands at an age.
    pub fn shown(age: f64) -> f64 {
        ease(0.0, 0.25, age) * (1.0 - ease(0.7, 1.0, age))
    }
    /// How much of the sky it covers so far (km) from its middle.
    pub fn cover(&self, age: f64, km: f64) -> f64 {
        Shower::shown(age) * (1.0 - ease(0.5, 1.0, km / self.wide))
    }
    /// How hard it rains there, mm/h.
    pub fn rain(&self, age: f64, km: f64) -> f64 {
        if (RAINS[0]..RAINS[1]).contains(&age) && km < self.rains * self.wide { self.hard } else { 0.0 }
    }
}

/// What one look at the weather tells those born round it.
#[derive(Clone, Copy, Debug)]
struct Look {
    born: f64,
    goes: V3,
    rains: f64,
    hard: f64,
    warmth: f64,
    land: f64,
}
/// A world's grid of them.
#[derive(Clone, Copy, Debug)]
pub struct Cells {
    radius: f64,
    /// Grid cells a face's side.
    side: usize,
    salt: i32,
}
impl Cells {
    pub fn new(seed: u32, radius: f64) -> Cells {
        let side = ((radius * std::f64::consts::FRAC_PI_2 / GRID / SHARED as f64).round() as usize).max(4) * SHARED;
        Cells { radius, side, salt: (seed % 1_000_003).cast_signed() }
    }
    /// The slot a moment is in.
    pub fn slot(hours: f64) -> i64 {
        (hours / SLOT).floor() as i64
    }
    /// The slots in which those alive over an hour from `hours` on were born.
    pub fn slots(hours: f64) -> std::ops::RangeInclusive<i64> {
        Cells::slot(hours - LIVES[1])..=Cells::slot(hours)
    }
    /// All those born in a slot within so far (km) of a way, into `out`: some ms, on a thread. `systems` are the slot's own (`Made::at`), told in `told`.
    pub fn born(&self, world: &World_, (systems, told): (&Systems, &Systems_), grounds: &Grounds, slot: i64, (middle, reach): (V3, f64), out: &mut Vec<Shower>) {
        debug_assert!((systems.hours - slot as f64 * SLOT).abs() < 1e-6, "the systems of its own slot");
        let shared = self.side / SHARED;
        // (Those of the grid within reach: found by steps under half a look's side at its narrowest, some 0.58 of its middle's.)
        let step = 0.25 * GRID * SHARED as f64;
        let n = (reach / step).ceil() as i32;
        let east = unit(if middle[1].abs() > 0.999_999 { [1.0, 0.0, 0.0] } else { [middle[2], 0.0, -middle[0]] });
        let north = cross(middle, east);
        let mut looks: Vec<usize> = (-n..=n)
            .flat_map(|j| (-n..=n).map(move |i| [i, j].map(|v| f64::from(v) * step / self.radius)))
            .map(|[x, y]| cell_of(core::array::from_fn(|k| middle[k] + east[k] * x + north[k] * y), shared))
            .collect();
        looks.sort_unstable();
        looks.dedup();
        for look in looks {
            let (face, j, i) = (look / shared / shared, look / shared % shared, look % shared);
            let at = |v: usize| (v as f64 + 0.5) / shared as f64;
            let Some(l) = self.look(world, told, grounds, face_way(face, at(i), at(j))) else { continue };
            for k in 0..SHARED * SHARED {
                self.of_one(&l, slot, (face, i * SHARED + k % SHARED, j * SHARED + k / SHARED), out);
            }
        }
    }
    fn look(&self, world: &World_, told: &Systems_, grounds: &Grounds, d: V3) -> Option<Look> {
        let ground = grounds.at(d);
        let (sky, aloft) = over_and_aloft(world, told, d, &ground);
        // (Rounded, so that no last bit of the sums decides a birth.)
        let share = (f64::from(sky.tower).min(COVERED) * 4096.0).round() / 4096.0;
        if share <= 0.0 {
            return None;
        }
        let l = sums::far(d[0], d[2]).max(1e-9);
        let east = [d[2] / l, 0.0, -d[0] / l];
        let north = cross(d, east);
        let rains = sums::sqrt(raining(f64::from(ground.skies[3]), f64::from(ground.falls[1])) * FILLS[0] * FILLS[1] / (RAINS[1] - RAINS[0])).min(0.95);
        // (Where many stand over each other their rain adds up: each the less for it, or a stormy hour would have more than its climate's.)
        let laid = -sums::log(1.0 - share) * rains * rains * (RAINS[1] - RAINS[0]) / (FILLS[0] * FILLS[1]);
        Some(Look {
            born: -sums::log(1.0 - share) / covers(),
            goes: core::array::from_fn(|k| (east[k] * aloft[0] + north[k] * aloft[1]) / self.radius),
            rains,
            hard: f64::from(ground.falls[3]) * (1.0 - sums::exp(-laid)) / laid.max(1e-9),
            warmth: f64::from(ground.warmth),
            land: f64::from(ground.land),
        })
    }
    /// Those of one grid cell: a Poisson count by its hash, each its own.
    fn of_one(&self, l: &Look, slot: i64, (face, i, j): (usize, usize, usize), out: &mut Vec<Shower>) {
        let own = |salt: i32| base::stream::cell((face * self.side + i) as i32, j as i32, (slot.rem_euclid(1 << 30)) as i32, self.salt.wrapping_mul(16) + salt);
        let [a, b] = [i, j].map(|v| 2.0 * (v as f64 + 0.5) / self.side as f64 - 1.0);
        let round = 1.0 + a * a + b * b;
        let area = (2.0 * self.radius / self.side as f64).powi(2) / (round * sums::sqrt(round));
        let many = l.born * area * SLOT;
        let (mut left, mut part) = (f64::from(own(0)) / 4_294_967_296.0, sums::exp(-many));
        for k in 0..8 {
            if left < part {
                return;
            }
            left -= part;
            part *= many / f64::from(k + 1);
            let key = own(1 + k);
            let u = |salt: i32| hashed(key, salt);
            let at = |v: usize, u: f64| (v as f64 + u) / self.side as f64;
            let strong = (-sums::log(1.0 - u(2))).min(6.0);
            out.push(Shower {
                from: face_way(face, at(i, u(0)), at(j, u(1))),
                born: (slot as f64 + u(3)) * SLOT,
                goes: l.goes,
                life: LIVES[0] + (LIVES[1] - LIVES[0]) * u(4),
                wide: WIDE[0] + WIDE[1] * u(5) * u(5),
                rains: l.rains,
                hard: l.hard * strong,
                strong,
                warmth: l.warmth,
                land: l.land,
                key,
            });
        }
    }
}
/// What those alive at a moment bring to the way `d`: how much of its sky they cover, how hard they rain, mm/h.
pub fn under(showers: &[Shower], radius: f64, hours: f64, d: V3) -> [f64; 2] {
    let (mut open, mut rain) = (1.0, 0.0);
    for s in showers {
        let age = s.age(hours);
        if !(0.0..1.0).contains(&age) || dot(s.from, d) < 0.99 {
            continue;
        }
        let km = super::systems::apart(s.at(hours), d, radius);
        open *= 1.0 - s.cover(age, km);
        rain += s.rain(age, km);
    }
    [1.0 - open, rain]
}
