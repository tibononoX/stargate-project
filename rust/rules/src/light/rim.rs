//! The rim of a world's air seen from outside it, its sun low behind it or under it: what the card sums it by (`draw/shaders/rim.wgsl`). By four wavelengths where all
//! other air is by three: three miss how ozone takes orange light, and a dawn's deep blue came out violet (docs/rust-plan/15-the-new-light, part 11). With the star's way
//! bent by the air: its red light reaches the air under the straight horizon.
use base::num::V4;
use base::sums::{acos, asin, cos, exp, log, pow, sin};

use super::{V3, lum};
use super::air::{AirLayers, SUN_WIDE, densities, high_of};

/// The wavelengths, nm, and how red, green and blue are made of the light at each: fitted to twelve wavelengths' sums over six worlds' airs, their suns from 9 degrees
/// under the rim to just under it, within 1 % on the whole; what is white stays white.
pub const WAVES: [f64; 4] = [448.0, 518.0, 600.0, 646.0];
pub const COLOURS: [[f64; 4]; 3] = [[-0.0158, -0.4419, 1.1173, 0.3408], [-0.0818, 0.7012, 0.4395, -0.0592], [1.0323, 0.067, -0.1004, 0.0012]];
/// How much ozone takes of each, 550 nm's 1 (its Chappuis band); `REAL`, for how much the Earth truly has: 300 Dobson units take 0.027 of 550 nm straight down, where the
/// airs' three numbers have 0.035 (`atmosphere.rs`): a sun seen past the edge goes through some fifty times as much, and was cyan before it was white.
const REAL: f64 = 0.77;
const OZONE: [f64; 4] = [0.05 * REAL, 0.55 * REAL, 1.545 * REAL, 0.83 * REAL];
/// What the airs' three numbers are told at, nm (`atmosphere.rs`).
const THREE: V3 = [680.0, 550.0, 440.0];

/// The table's width; its rows: the star's light left, by height and by its own height's sine; the light scattered many times, so too; the lowest a star is seen from
/// each height, its way bent; then what the air scatters and takes, a point each (`Numbers`); how far
/// what is seen from each height is turned on its way there, by how high it looks (`Turns`).
pub const WIDE: usize = 64;
pub const SUN_ROWS: usize = 48;
pub const MANY_ROWS: usize = 16;
pub const HIGH: usize = 2 * SUN_ROWS + MANY_ROWS + 2;

type W4 = [f64; 4];
fn all(f: impl FnMut(usize) -> f64) -> W4 {
    core::array::from_fn(f)
}
/// Of three numbers told at `THREE`, what each of the four has: by a power of the wavelength between them.
fn at_waves(three: V3) -> W4 {
    all(|k| {
        let (a, b) = if WAVES[k] > THREE[1] { (1, 0) } else { (1, 2) };
        if three[a] <= 0.0 || three[b] <= 0.0 {
            return (three[a] + (three[b] - three[a]) * (WAVES[k] - THREE[a]) / (THREE[b] - THREE[a])).max(0.0);
        }
        three[a] * pow(WAVES[k] / THREE[a], log(three[b] / three[a]) / log(THREE[b] / THREE[a]))
    })
}

/// What an air scatters and takes of each: its gas, its dust, its haze; what its ozone takes; how far forward its dust sends light.
#[derive(Clone, Copy, Debug)]
pub struct Numbers {
    pub gas: [W4; 2],
    pub dust: [W4; 2],
    pub haze: [W4; 2],
    pub ozone: W4,
    pub dust_g: W4,
}
impl Numbers {
    pub fn of(a: &AirLayers) -> Numbers {
        let gas = all(|k| a.gas_scatters[1] * pow(THREE[1] / WAVES[k], 4.08));
        let taken = at_waves(core::array::from_fn(|c| (a.gas_takes[c] - a.gas_scatters[c]).max(0.0)));
        Numbers {
            gas: [gas, all(|k| gas[k] + taken[k])],
            dust: [at_waves(a.dust_scatters), at_waves(a.dust_takes)],
            haze: [at_waves(a.haze_scatters), at_waves(a.haze_takes)],
            ozone: OZONE.map(|o| o * a.ozone_takes[1]),
            dust_g: at_waves(a.dust_g),
        }
    }
    fn takes(&self, d: [f64; 4]) -> W4 {
        all(|k| self.gas[1][k] * d[0] + self.dust[1][k] * d[1] + self.haze[1][k] * d[2] + self.ozone[k] * d[3])
    }
    fn scatters(&self, d: [f64; 4]) -> W4 {
        all(|k| self.gas[0][k] * d[0] + self.dust[0][k] * d[1] + self.haze[0][k] * d[2])
    }
}

/// How much its air slows light at the ground: the Earth's, `bends` times. Never so much that a way would go round the world in it.
/// (2.5e-4 where the Earth's is 2.8e-4: its low air thins out more slowly than ours, which has one scale all the way up; so a setting sun is turned as much as it is.)
fn slows(a: &AirLayers, bends: f64) -> f64 {
    (2.5e-4 * bends).min(0.5 * a.gas)
}
/// From so high towards what looks so high there (its sine): how high it truly is, and what the air takes of it on its bent way. None: the ground is there.
fn way_bent(a: &AirLayers, n: &Numbers, slows: f64, high: f64, sine: f64) -> Option<(f64, W4)> {
    let (mut x, mut y, mut dx, mut dy) = (0.0, 1.0 + high, (1.0 - sine * sine).max(0.0).sqrt(), sine);
    let mut depth = [0.0; 4];
    for _ in 0..2000 {
        let r = (x * x + y * y).sqrt();
        let (h, up) = (r - 1.0, (x * dx + y * dy) / r);
        if h < -2e-5 * a.gas {
            return None;
        }
        if h > a.top && up >= 0.0 {
            break;
        }
        let step = ((h.max(0.0) + 0.4 * a.gas) * 0.15 / up.abs().max(0.15)).clamp(0.05 * a.gas, 2.0 * a.gas);
        // (As thick as it is halfway through the step: by where it begins, the lowest dust was counted a fifth too thick.)
        let d = densities(a, (h + 0.5 * step * up).max(0.0));
        let takes = n.takes(d);
        (0..4).for_each(|k| depth[k] += takes[k] * step);
        let turn = -slows * d[0] / a.gas;
        let along = turn * up;
        (dx, dy) = (dx + (turn * x / r - along * dx) * step, dy + (turn * y / r - along * dy) * step);
        let long = (dx * dx + dy * dy).sqrt();
        (dx, dy) = (dx / long, dy / long);
        (x, y) = (x + dx * step, y + dy * step);
    }
    Some((dy, depth))
}

/// The columns of the light scattered many times: closer together round the level.
fn sine_of(column: usize) -> f64 {
    let v = 2.0 * column as f64 / (WIDE - 1) as f64 - 1.0;
    0.9 * v * v.abs() + 0.1 * v
}
#[cfg(test)]
fn column_of(sine: f64) -> f64 {
    let v = (-0.1 + (0.01 + 3.6 * sine.abs()).sqrt()) / 1.8;
    (sine.signum() * v + 1.0) / 2.0 * (WIDE - 1) as f64
}
/// Under this sine of its height a star lights none of what an air scatters many times.
const NIGHT: f64 = -0.4;

/// The table, a row after another (`HIGH` of `WIDE`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rim(pub Vec<V4<f32>>);

/// How deep to the star, a row a height, by how high it truly is; how far its light is turned on the way there, by how high it looks. The lowest it is seen from there: how
/// high it truly is, and how high it looks (sines).
#[derive(Clone, Debug)]
pub(super) struct Suns {
    pub(super) top: f64,
    rows: Vec<Vec<W4>>,
    lowest: Vec<f64>,
    turns: Vec<Vec<f64>>,
    looks: Vec<f64>,
}
impl Suns {
    fn of(a: &AirLayers, n: &Numbers, bends: f64) -> Suns {
        let slows = slows(a, bends);
        let (mut rows, mut lowest, mut turns, mut looks) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for row in 0..SUN_ROWS {
            let high = high_of(row as f64 / (SUN_ROWS - 1) as f64, a.top);
            // (The lowest it looks, just over the ground's edge.)
            let (mut under, mut over) = (-(1.0 - pow(1.0 + high, -2.0)).max(0.0).sqrt() - 0.01, 0.05);
            for _ in 0..22 {
                let mid = 0.5 * (under + over);
                if way_bent(a, n, slows, high, mid).is_some() { over = mid } else { under = mid }
            }
            let mut ways: Vec<(f64, W4)> = (0..WIDE).filter_map(|i| way_bent(a, n, slows, high, over + (1.0 - over) * pow(i as f64 / (WIDE - 1) as f64, 3.0))).collect();
            let mut turn = 0.0;
            turns.push((0..WIDE).map(|i| {
                let sine = over + (1.0 - over) * pow(i as f64 / (WIDE - 1) as f64, 3.0);
                turn = way_bent(a, n, slows, high, sine).map_or(turn, |w| asin(sine) - asin(w.0.clamp(-1.0, 1.0)));
                turn
            }).collect());
            looks.push(over);
            ways.sort_by(|p, q| p.0.total_cmp(&q.0));
            let low = ways[0].0;
            let mut at = 0;
            rows.push(
                (0..WIDE)
                    .map(|i| {
                        let sine = low + (1.0 - low) * pow(i as f64 / (WIDE - 1) as f64, 3.0);
                        while at + 2 < ways.len() && ways[at + 1].0 < sine {
                            at += 1;
                        }
                        let (p, q) = (&ways[at], &ways[(at + 1).min(ways.len() - 1)]);
                        let t = ((sine - p.0) / (q.0 - p.0).max(1e-12)).clamp(0.0, 1.0);
                        all(|k| p.1[k] + (q.1[k] - p.1[k]) * t)
                    })
                    .collect(),
            );
            lowest.push(low);
        }
        Suns { top: a.top, rows, lowest, turns, looks }
    }
    /// What the air takes of its light on its bent way so high up, its height's sine `sine`, as its optical depth, and how much of its disc shows: as the card reads it.
    pub(super) fn deep(&self, high: f64, sine: f64) -> (W4, f64) {
        let f = (high / self.top).clamp(0.0, 1.0).sqrt() * (SUN_ROWS - 1) as f64;
        let (row, t) = ((f as usize).min(SUN_ROWS - 2), f - ((f as usize).min(SUN_ROWS - 2)) as f64);
        let low = self.lowest[row] + (self.lowest[row + 1] - self.lowest[row]) * t;
        let shows = ((sine - low) / (2.0 * SUN_WIDE) + 0.5).clamp(0.0, 1.0);
        let (c, s) = Turns::columns(sine, low);
        let at = |r: usize, k: usize| self.rows[r][c][k] + (self.rows[r][c + 1][k] - self.rows[r][c][k]) * s;
        (all(|k| at(row, k) + (at(row + 1, k) - at(row, k)) * t), shows)
    }
    /// What is left of it there.
    fn left(&self, high: f64, sine: f64) -> W4 {
        let (depth, shows) = self.deep(high, sine);
        if shows <= 0.0 { [0.0; 4] } else { depth.map(|d| shows * exp(-d)) }
    }
}
/// Light by the four, as the screen's three: what no screen can give held softly at its purest (`lowSun.wgsl` `rimColour_`).
pub(super) fn colour(x: W4) -> V3 {
    let c: V3 = COLOURS.map(|c| (0..4).map(|k| c[k] * x[k]).sum());
    let y = lum(c);
    if y <= 0.0 {
        return [0.0; 3];
    }
    let pure = (y - c[0].min(c[1]).min(c[2])) / y / 0.92;
    if pure < 0.05 {
        return c;
    }
    let held = (1.0 - exp(-pure * pure * pure)).cbrt() / pure;
    c.map(|v| (y + (v - y) * held).max(0.0))
}
/// The light scattered twice and more, there: every way alike, a quarter given back by the ground (`many.wgsl`'s sum, by the four).
fn many(a: &AirLayers, n: &Numbers, suns: &Suns, high: f64, sine: f64) -> W4 {
    const ROUND: usize = 4;
    const UP: usize = 8;
    const STEPS: usize = 12;
    if sine < NIGHT {
        return [0.0; 4];
    }
    let (flat, r0, share) = ((1.0 - sine * sine).max(0.0).sqrt(), 1.0 + high, 1.0 / (ROUND * UP) as f64);
    let (mut second, mut back) = ([0.0; 4], [0.0; 4]);
    for i in 0..ROUND * UP {
        // (Half the ways round: the other half are the same.)
        let round = std::f64::consts::PI * ((i % ROUND) as f64 + 0.5) / ROUND as f64;
        let up = 1.0 - 2.0 * ((i / ROUND) as f64 + 0.5) / UP as f64;
        let across = (1.0 - up * up).sqrt() * round.cos();
        let (b, c) = (r0 * up, r0 * r0 - 1.0);
        let ground = b < 0.0 && b * b >= c;
        let end = if ground { -b - (b * b - c).sqrt() } else { -b + (b * b - r0 * r0 + (1.0 + a.top) * (1.0 + a.top)).max(0.0).sqrt() }.max(0.0);
        let (mut left, mut was) = ([1.0; 4], 0.0);
        for k in 0..STEPS {
            let to = end * pow((k + 1) as f64 / STEPS as f64, 1.6);
            let (t, step) = (0.5 * (was + to), to - was);
            was = to;
            let r = (r0 * r0 + 2.0 * b * t + t * t).sqrt();
            let h = (r - 1.0).max(0.0);
            let d = densities(a, h);
            let (takes, scatters, sun) = (n.takes(d), n.scatters(d), suns.left(h, (across * t * flat + (r0 + up * t) * sine) / r));
            for w in 0..4 {
                let gone = takes[w] * step;
                let through = exp(-gone);
                let seen = if gone > 1e-6 { (1.0 - through) / takes[w] } else { step };
                second[w] += left[w] * sun[w] * scatters[w] * seen * share / (4.0 * std::f64::consts::PI);
                back[w] += left[w] * scatters[w] * seen * share;
                left[w] *= through;
            }
        }
        let lit = across * end * flat + (r0 + up * end) * sine;
        if ground && lit > 0.0 {
            let sun = suns.left(0.0, lit);
            (0..4).for_each(|w| second[w] += left[w] * sun[w] * lit * 0.25 / std::f64::consts::PI * share);
        }
    }
    all(|w| second[w] / (1.0 - back[w].min(0.95)))
}

/// What an air does to what is seen through it, wherever the eye is, from the ground out to space: how far it turns it, what it leaves of its light. One rule, by the light's own way.
#[derive(Clone, Debug)]
pub struct Turns(pub(super) Suns);
impl Turns {
    /// `bends`: how much its air bends light, the Earth's 1.
    pub fn of(a: &AirLayers, bends: f64) -> Turns {
        Turns(Suns::of(a, &Numbers::of(a), bends))
    }
    /// The rows there, and how far from the one to the other.
    fn row(&self, high: f64) -> (usize, f64) {
        let f = (high.max(0.0) / self.0.top).min(1.0).sqrt() * (SUN_ROWS - 1) as f64;
        let row = (f as usize).min(SUN_ROWS - 2);
        (row, f - row as f64)
    }
    fn lowest(&self, high: f64) -> f64 {
        let (row, t) = self.row(high);
        self.0.looks[row] + (self.0.looks[row + 1] - self.0.looks[row]) * t
    }
    /// How high it looks (a sine) what looks so high from so high (radians, radii): from outside the air, as where its way leaves it; none where it meets none.
    fn looks(&self, high: f64, up: f64) -> Option<f64> {
        let top = self.0.top;
        if high <= top {
            return Some(sin(up));
        }
        let straight = (1.0 + high) * cos(up) - 1.0;
        (up < 0.0 && straight < top).then(|| -((top - straight) * (2.0 + top + straight)).sqrt() / (1.0 + top))
    }
    /// The columns of `sine`, over the lowest `low`.
    fn columns(sine: f64, low: f64) -> (usize, f64) {
        let g = ((sine - low) / (1.0 - low)).clamp(0.0, 1.0).cbrt() * (WIDE - 1) as f64;
        let c = (g as usize).min(WIDE - 2);
        (c, g - c as f64)
    }
    fn turned(&self, high: f64, sine: f64) -> f64 {
        let ((row, t), (c, s)) = (self.row(high), Self::columns(sine, self.lowest(high)));
        let at = |r: usize| self.0.turns[r][c] + (self.0.turns[r][c + 1] - self.0.turns[r][c]) * s;
        at(row) + (at(row + 1) - at(row)) * t
    }
    /// By how much what looks so high from so high (radians, radii) is turned down, radians.
    pub fn turn(&self, high: f64, up: f64) -> f64 {
        self.looks(high, up).map_or(0.0, |sine| self.turned(high, sine))
    }
    /// What the air leaves of its light, by colour (`rim.wgsl` `rimLeaves_`).
    pub fn leaves(&self, high: f64, up: f64) -> V3 {
        let Some(sine) = self.looks(high, up) else { return [1.0; 3] };
        let truly = sin(asin(sine.clamp(-1.0, 1.0)) - self.turned(high, sine));
        let (row, t) = self.row(high);
        let low = self.0.lowest[row] + (self.0.lowest[row + 1] - self.0.lowest[row]) * t;
        let (c, s) = Self::columns(truly, low);
        let at = |r: usize, k: usize| self.0.rows[r][c][k] + (self.0.rows[r][c + 1][k] - self.0.rows[r][c][k]) * s;
        let left: W4 = all(|k| exp(-(at(row, k) + (at(row + 1, k) - at(row, k)) * t)));
        COLOURS.map(|c| (0..4).map(|k| c[k] * left[k]).sum::<f64>().clamp(0.0, 1.0))
    }
    /// How high the world's edge looks from so high, radians.
    pub fn edge(&self, high: f64) -> f64 {
        let (low, top) = (asin(self.lowest(high)), self.0.top);
        if high > top { -acos(((1.0 + top) * cos(low) / (1.0 + high)).min(1.0)) } else { low }
    }
}

impl Rim {
    /// `bends`: how much its air bends light, the Earth's 1. Where there is no air, nothing taken, nothing scattered, nothing turned.
    pub fn of(a: &AirLayers, bends: f64) -> Rim {
        let airy = a.gas_scatters[1] + a.dust_scatters[1] + a.haze_scatters[1] > 0.0;
        let n = Numbers::of(a);
        let suns = Suns::of(a, &n, bends);
        let four = |v: W4| V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32);
        let mut out: Vec<V4<f32>> = suns.rows.iter().flatten().map(|v| four(v.map(|d| d.min(6e4)))).collect();
        for row in 0..MANY_ROWS {
            let high = high_of(row as f64 / (MANY_ROWS - 1) as f64, a.top);
            out.extend((0..WIDE).map(|c| four(if airy { many(a, &n, &suns, high, sine_of(c)) } else { [0.0; 4] })));
        }
        out.extend((0..WIDE).map(|i| { let of = |v: &[f64]| v.get(i).copied().unwrap_or(0.0); four([of(&suns.lowest), of(&suns.looks), 0.0, 0.0]) }));
        let numbers = [n.gas[0], n.gas[1], n.dust[0], n.dust[1], n.haze[0], n.haze[1], n.ozone, n.dust_g, COLOURS[0], COLOURS[1], COLOURS[2]];
        out.extend((0..WIDE).map(|i| four(numbers.get(i).copied().unwrap_or_default())));
        out.extend(suns.turns.iter().flatten().map(|turn| four([*turn, 0.0, 0.0, 0.0])));
        Rim(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::atmosphere::EARTH_DAY;

    /// The Earth's air, of 6,371 km: its layers by hand, as `air_layers` makes them.
    fn earth() -> AirLayers {
        let (r, o) = (6.371e6, crate::light::atmosphere::optics(&EARTH_DAY));
        let (gas, ozone) = (8000.0 / r, [25_000.0 / r, 15_000.0 / r]);
        AirLayers {
            gas,
            dust: 1500.0 / r,
            haze: 4000.0 / r,
            ozone,
            top: 115_000.0 / r,
            glow: [95_000.0 / r, 10_000.0 / r],
            gas_scatters: o.rayleigh.map(|c| c / gas),
            gas_takes: o.rayleigh.map(|c| c / gas),
            ozone_takes: [0.85, 1.0, 0.06].map(|c| o.ozone[1] * c / ozone[1]),
            dust_scatters: [0.0; 3],
            dust_takes: [0.0; 3],
            haze_scatters: [0.0; 3],
            haze_takes: [0.0; 3],
            dust_g: [0.62, 0.7, 0.8],
            haze_g: 0.75,
        }
    }
    #[test]
    fn white_stays_white_and_the_columns_come_back() {
        assert!(COLOURS.iter().all(|c| (c.iter().sum::<f64>() - 1.0).abs() < 1e-3));
        assert!((0..WIDE).all(|c| (column_of(sine_of(c)) - c as f64).abs() < 1e-6));
    }
    /// The Earth's air bends a setting sun's light by some 0.57 degrees at the ground, and by near twice that where it goes on past it, out to space.
    #[test]
    fn the_stars_way_is_bent_as_the_earth_bends_it() {
        let (a, n) = (earth(), Numbers::of(&earth()));
        let suns = Suns::of(&a, &n, 1.0);
        let low = suns.lowest[0].asin().to_degrees();
        assert!((-0.75..-0.45).contains(&low), "at the ground the sun is seen {low} degrees up");
        let row = 30;
        let high = high_of(row as f64 / (SUN_ROWS - 1) as f64, a.top);
        let past = suns.lowest[row].asin().to_degrees() + (1.0 / (1.0 + high)).acos().to_degrees();
        assert!((-1.4..-0.9).contains(&past), "from {} km {past} degrees past the straight edge", high * 6371.0);
        assert!(suns.left(high, suns.lowest[row] + 0.001)[3] > 20.0 * suns.left(high, suns.lowest[row] + 0.001)[0], "red alone comes so far");
    }
    /// The light scattered many times, an hour after dusk, is blue; every number is one, none under nothing.
    #[test]
    fn dusk_is_blue_and_every_number_is_one() {
        let a = earth();
        let rim = Rim::of(&a, 1.0);
        assert_eq!(rim.0.len(), WIDE * HIGH);
        assert!(rim.0.iter().take(WIDE * (SUN_ROWS + MANY_ROWS)).all(|v| [v.x, v.y, v.z, v.w].iter().all(|x| x.is_finite() && *x >= 0.0)));
        let column = column_of((-4.0f64).to_radians().sin()).round() as usize;
        let v = rim.0[WIDE * (SUN_ROWS + 6) + column];
        let c: V3 = core::array::from_fn(|k| [v.x, v.y, v.z, v.w].iter().zip(COLOURS[k]).map(|(x, m)| f64::from(*x) * m).sum());
        assert!(lum(c) > 0.0 && c[2] > 2.5 * c[0] && c[1] > c[0], "{c:?}");
    }
    /// One rule from the ground to space: a sun on the edge is turned by half a degree on the ground, near twice that from orbit; as one goes up, never by a step. From 400 km
    /// it comes as a lens some six times as wide as high; on the ground a sixth is off its height, as the Earth's is.
    #[test]
    fn one_sun_from_the_ground_to_space() {
        let turns = Turns::of(&earth(), 1.0);
        let km = |k: f64| k / 6371.0;
        let on_edge = |k: f64| turns.turn(km(k), turns.edge(km(k))).to_degrees();
        println!("on the edge, degrees: ground {}, 10 km {}, 40 km {}, 115 km {}, 400 km {}", on_edge(0.0), on_edge(10.0), on_edge(40.0), on_edge(115.0), on_edge(400.0));
        assert!((0.45..0.75).contains(&on_edge(0.0)) && (1.0..1.4).contains(&on_edge(400.0)));
        // (By the root of how high, as the edge itself sinks: from 100 m one sees 36 km further, through as much more of the thickest air.)
        let steps: Vec<f64> = (0..5000).map(|k| on_edge(500.0 * (f64::from(k) / 5000.0).powi(2))).collect();
        assert!(steps.windows(2).all(|w| (w[1] - w[0]).abs() < 0.02), "by degrees as one goes up");
        // (How many times as wide as high it is as the whole of it has just come.)
        let flat = |k: f64| {
            let (high, edge) = (km(k), turns.edge(km(k)));
            let there = |up: f64| up - turns.turn(high, up);
            let tall = (0..40_000).map(|i| f64::from(i) * 1e-6).find(|t| there(edge + t) - there(edge) > 2.0 * SUN_WIDE).unwrap();
            2.0 * SUN_WIDE / tall
        };
        println!("as many times as wide as high: ground {}, 10 km {}, 40 km {}, 400 km {}", flat(0.0), flat(10.0), flat(40.0), flat(400.0));
        assert!((1.1..1.5).contains(&flat(0.0)) && (4.0..9.0).contains(&flat(400.0)) && flat(0.0) < flat(10.0));
        // (Red alone at the edge, white high up; as one leaves the air, no step.)
        let edge = turns.leaves(km(400.0), turns.edge(km(400.0)) + 1e-5);
        println!("left on the edge from 400 km: {edge:?}; on the ground: {:?}", turns.leaves(0.0, 0.001));
        assert!(edge[0] > 5.0 * edge[2] && turns.leaves(0.0, 1.5).iter().all(|c| *c > 0.6) && turns.leaves(km(400.0), 0.1) == [1.0; 3]);
        assert!((0..3).all(|c| (turns.leaves(km(114.99), -0.15)[c] - turns.leaves(km(115.01), -0.15)[c]).abs() < 1e-3));
        assert!((turns.turn(km(114.99), -0.1) - turns.turn(km(115.01), -0.1)).abs() < 1e-5, "in and out of the air");
        // (Ten degrees up on the ground, some five minutes of arc; overhead none.)
        assert!((0.05..0.12).contains(&turns.turn(0.0, 10f64.to_radians()).to_degrees()) && turns.turn(0.0, 1.57) < 1e-5);
    }
    #[test]
    fn no_air_no_rim() {
        let none = AirLayers { gas_scatters: [0.0; 3], gas_takes: [0.0; 3], ozone_takes: [0.0; 3], ..earth() };
        let rim = Rim::of(&none, 0.0);
        assert!(rim.0[..WIDE * (SUN_ROWS + MANY_ROWS)].iter().chain(&rim.0[WIDE * (SUN_ROWS + MANY_ROWS + 2)..]).all(|v| [v.x, v.y, v.z, v.w].iter().all(|x| x.abs() < 1e-7)));
    }
}
