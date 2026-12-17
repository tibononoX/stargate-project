use core::f64::consts::PI;

use base::sums::{self, smooth};

use super::crew::Crew;
use super::ways::{Turns, V3, hash3, long};

/// Where in its relief's pattern every gate stands, m: where its parts are gentlest at once within 20 m (found by today's web/scripts/ownSearch.ts).
pub const OWN_AT: V3 = [38_962.22, -9259.59, -13_103.65];
/// The steepest the gate's own ground may be, degrees; how far round it that is judged, m; and its region.
pub const FLAT: f64 = 1.0;
const OWN: [f64; 3] = [5.0, 10.0, 20.0];
const REGION: [f64; 2] = [100.0, 300.0];
/// How much a lattice's noise is spread, its ridges' mean, how the steep is held smooth.
const SPREAD: f64 = 1.16;
const RIDGED: f64 = 0.648;
const DAMP: f64 = 10.0;
/// The lattices' sizes, m, and the turn the first takes.
pub const SIZES: [f64; 16] = [130.0, 47.0, 13.0, 3.0, 1900.0, 620.0, 210.0, 3900.0, 9000.0, 3700.0, 5200.0, 2100.0, 860.0, 340.0, 18.0, 32.0];
const TURN: usize = 3;
/// How far the wide forms' ridges are led aside, m.
const ASIDE: f64 = 2600.0;

/// The land's relief (`world/rules/relief.wgsl`) in 64 bits, as today's game judges the ground round its gates: on a hair of it hangs where a gate stands.
pub struct Own {
    /// From a point to each lattice's.
    scaled: [[f64; 9]; 16],
}
impl Default for Own {
    fn default() -> Own {
        let turns = Turns::default();
        Own { scaled: core::array::from_fn(|i| turns.of(TURN + i).map(|v| v / SIZES[i])) }
    }
}
fn times(m: &[f64; 9], q: V3) -> V3 {
    [m[0] * q[0] + m[1] * q[1] + m[2] * q[2], m[3] * q[0] + m[4] * q[1] + m[5] * q[2], m[6] * q[0] + m[7] * q[1] + m[8] * q[2]]
}
fn back(m: &[f64; 9], g: V3) -> V3 {
    [m[0] * g[0] + m[3] * g[1] + m[6] * g[2], m[1] * g[0] + m[4] * g[1] + m[7] * g[2], m[2] * g[0] + m[5] * g[1] + m[8] * g[2]]
}
/// Soft noise and its slope.
fn noise(p: V3, n: i32) -> (f64, V3) {
    let cell = p.map(f64::floor);
    let f: V3 = core::array::from_fn(|k| p[k] - cell[k]);
    let [u, v, w] = f.map(|f| f * f * (3.0 - 2.0 * f));
    let [du, dv, dw] = f.map(|f| 6.0 * f * (1.0 - f));
    let [x, y, z] = cell.map(|c| c as i32);
    let at = |i, j, k| hash3(x + i, y + j, z + k, n);
    let (a, b, c, d) = (at(0, 0, 0), at(1, 0, 0), at(0, 1, 0), at(1, 1, 0));
    let (e, f, g, h) = (at(0, 0, 1), at(1, 0, 1), at(0, 1, 1), at(1, 1, 1));
    let (k1, k2, k3, k4, k5, k6) = (b - a, c - a, e - a, a - b - c + d, a - c - e + g, a - b - e + f);
    let k7 = -a + b + c - d + e - f - g + h;
    (
        a + u * k1 + v * k2 + w * k3 + u * v * k4 + v * w * k5 + w * u * k6 + u * v * w * k7,
        [du * (k1 + v * k4 + w * k6 + v * w * k7), dv * (k2 + w * k5 + u * k4 + w * u * k7), dw * (k3 + u * k6 + v * k5 + u * v * k7)],
    )
}
/// How its ground is led aside: the slopes of the three noises that do it.
type Led = [V3; 3];
fn unled(led: &Led, g: V3) -> V3 {
    core::array::from_fn(|k| g[k] + ASIDE * (led[0][k] * g[0] + led[1][k] * g[1] + led[2][k] * g[2]))
}
/// A relief while its sizes are added, each held by the slope of the larger ones.
#[derive(Default)]
struct Held {
    h: f64,
    steep: f64,
}
impl Held {
    fn slopes(&mut self, k: f64, v: V3) {
        self.steep += k * k * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    }
    fn hold(&self) -> f64 {
        1.0 / (1.0 + DAMP * self.steep)
    }
}

impl Own {
    /// Its lattices' sizes, m.
    pub const SIZES: [f64; 16] = SIZES;
    /// A lattice's noise at a point, 0 to 1 about.
    pub fn lattice(&self, q: V3, i: usize, n: i32) -> f64 {
        self.soft(q, i, n).0
    }
    /// The same and its slope, per m.
    fn soft(&self, q: V3, i: usize, n: i32) -> (f64, V3) {
        let m = &self.scaled[i];
        let (v, g) = noise(times(m, q), n);
        (0.5 + SPREAD * (v - 0.5), back(m, g).map(|g| SPREAD * g))
    }
    /// Its ridges, their crests rounded so many m either side, and their slope.
    fn crest(&self, q: V3, i: usize, n: i32, round: f64, led: Option<&Led>) -> (f64, V3) {
        let m = &self.scaled[i];
        let (v, g) = noise(times(m, q), n);
        let (v, g) = (0.5 + SPREAD * (v - 0.5), back(m, g));
        let (a, e) = ((2.0 * v - 1.0).abs(), round * 2.0 * SPREAD * long(led.map_or(g, |led| unled(led, g))));
        let a = if a >= e { a } else { (a * a + e * e) / (2.0 * e) };
        let s = -2.0 * (if 2.0 * v - 1.0 < 0.0 { -1.0 } else { 1.0 }) * SPREAD;
        (1.0 - a, g.map(|g| s * g))
    }
    /// A point in each of its lattices.
    pub fn lattices(&self, q: V3) -> [V3; 16] {
        self.scaled.map(|m| times(&m, q))
    }
    /// How high its finest bumps stand at a point, m.
    pub fn fine(&self, q: V3) -> f64 {
        let soft = |i, n| self.soft(q, i, n).0;
        26.0 * (soft(0, 1) - 0.42) + 9.0 * (soft(1, 2) - 0.5) + 1.3 * (soft(2, 3) - 0.5) + 0.12 * (soft(3, 4) - 0.5)
    }
    /// Its hills, uplands and massifs at a point, m, as mountainous (`up`) and as cut as that, its crests rounded so many m; and what they rise about.
    pub fn relief(&self, q: V3, up: f64, cut: f64, round: f64) -> (f64, f64) {
        let hk = 0.45 + 0.55 * smooth(0.0, 1.0, up / 0.6);
        let (mut r, mut uplands) = (Held::default(), 0.0);
        let soft = |r: &mut Held, high: f64, (v, g): (f64, V3)| {
            let k = r.hold();
            r.h += high * k * (v - 0.5);
            r.slopes(high * k, g);
        };
        let hills = self.soft(q, 4, 11);
        r.h = hk * 400.0 * (hills.0 - 0.34);
        r.slopes(hk * 400.0, hills.1);
        if up > 0.0 || cut > 0.0 {
            let led = [18, 19, 20].map(|n| self.soft(q, 7, n));
            let w: V3 = core::array::from_fn(|k| q[k] + ASIDE * (led[k].0 - 0.5));
            let led = led.map(|l| l.1);
            let crest = |i, n| {
                let (v, g) = self.crest(w, i, n, round, Some(&led));
                (v, unled(&led, g))
            };
            if cut > 0.0 {
                let (a, b) = (crest(8, 23), crest(9, 24));
                uplands = cut * 420.0 * (0.6 * a.0 + 0.4 * b.0 - RIDGED);
                r.h += uplands;
                r.slopes(cut * 420.0 * 0.6, a.1);
                r.slopes(cut * 420.0 * 0.4, b.1);
            }
            if up > 0.0 {
                massifs(&mut r, up, crest);
            }
        }
        soft(&mut r, hk * 120.0, self.soft(q, 5, 12));
        if up > 0.0 {
            let b = self.crest(q, 13, 17, round, None);
            let k = r.hold();
            r.h += up * 2500.0 * 0.06 * (RIDGED + k * (b.0 - RIDGED));
            r.slopes(up * 2500.0 * 0.06 * k, b.1);
        }
        soft(&mut r, hk * 34.0, self.soft(q, 6, 13));
        (r.h, hk * 64.0 + up.max(0.0) * 1444.0 + uplands)
    }
    /// Its steepest rise over run round the gate, on its own ground and over its region.
    fn steepest(&self, belts: f64, rugged: f64) -> [f64; 2] {
        let at = |x: f64, z: f64| self.relief([OWN_AT[0] + x, OWN_AT[1], OWN_AT[2] + z], belts, rugged, 0.0).0;
        let middle = at(0.0, 0.0);
        let round = |radii: &[f64]| {
            let mut most = 0.0f64;
            for (r, k) in radii.iter().flat_map(|r| (0..16).map(move |k| (*r, f64::from(k)))) {
                let (z, x) = sums::sin_cos((k / 16.0) * 2.0 * PI);
                most = most.max((at(r * x, r * z) - middle).abs() / r);
            }
            most
        };
        [round(&OWN), round(&REGION)]
    }
}
/// Its ranges' crests, the widest first, the next down their sides.
fn massifs(r: &mut Held, up: f64, crest: impl Fn(usize, i32) -> (f64, V3)) {
    let c = crest(10, 14);
    r.h += up * 2500.0 * (0.17 + 0.38 * c.0 * c.0);
    r.slopes(up * 2500.0 * 0.76 * c.0, c.1);
    let a = crest(11, 15);
    let k = r.hold();
    let ridge = RIDGED + k * (a.0 - RIDGED);
    r.h += up * 2500.0 * 0.25 * (0.3 + 0.7 * c.0) * ridge;
    r.slopes(up * 2500.0 * 0.25 * 0.7 * ridge, c.1);
    r.slopes(up * 2500.0 * 0.25 * (0.3 + 0.7 * c.0) * k, a.1);
    let b = crest(12, 16);
    let k = r.hold();
    let ridge = RIDGED + k * (b.0 - RIDGED);
    r.h += up * 2500.0 * 0.14 * (0.2 + 0.8 * a.0) * ridge;
    r.slopes(up * 2500.0 * 0.14 * 0.8 * ridge, a.1);
    r.slopes(up * 2500.0 * 0.14 * (0.2 + 0.8 * a.0) * k, b.1);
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
