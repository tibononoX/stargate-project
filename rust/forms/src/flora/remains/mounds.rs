//! How termites build (`super`; docs/plant-maker-plan/25-termite-mounds.md): seven ways, each after a real one's: a leaning spire, a cathedral of thin
//! walls, columns grown together, a blade, a low swell with open shafts; in the grass, a lumpy dome, mushrooms. Each a few skins of rings, its foot spread
//! out in what the rain washed off it; what is small on them, their lobes of mud and their gullies, is their paint's (draw/shaders/remains.wgsl). Told in a
//! corner's colour: how shut in it is, dark and damp; its own share; how freshly it was built. Its uv: how far round; metres up.
use core::f64::consts::{PI, TAU};

use base::stream::Stream;
use base::sums::{atan, cos, exp, power, round, sin, smooth, sqrt};

use super::shapes::skin;
use super::super::{Level, Mesh, V3};
use super::{Nest, Remains, at_level};
use crate::mesh::mat::LEFT_EARTH;
use crate::place::{clamp, lerp};

/// How deep a foot goes under its ground, m of its model; how much wider it is there.
const UNDER: f64 = 0.3;
const SPREADS: f64 = 1.12;

/// Of a kind's four: two grown, a young one, an old one its builders have left, broken and worn round. How high each stands, of a grown one.
const YOUNG: usize = 2;
const OLD: usize = 3;
const STANDS: [f64; 4] = [1.0, 0.86, 0.45, 0.82];

/// The greater of two, one going into the other over `k`.
fn grown_into(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + 0.25 * k * h * h
}
/// A blunt round tip over what is past `from` of the way up.
fn tip(t: f64, from: f64) -> f64 {
    if t < from { 1.0 } else { sqrt((1.0 - power((t - from) / (1.0 - from), 2.0)).max(0.0)) }
}
/// Bulb on bulb up a column, so many, by so much of its width.
fn bulbs(t: f64, many: f64, from: f64, by: f64) -> f64 {
    1.0 + by * (sqrt(sin(PI * (many * t + from)).abs()) - 0.64)
}
/// How far up each ring is: even to where its tip begins, then closing round it.
fn rises(many: u32, tip: f64) -> Vec<f64> {
    (0..=many).map(|i| tip * f64::from(i) / f64::from(many)).chain([0.55, 0.88, 1.0].map(|t| lerp(tip, 1.0, t))).collect()
}
/// Angles round, evenly; the last the first.
fn round_by(sides: u32) -> Vec<f64> {
    (0..=sides).map(|k| TAU * f64::from(k % sides) / f64::from(sides)).collect()
}

/// One body: where it stands; how high; the way it leans at its top, of its height; its rings and its sides; its own share.
struct Body {
    foot: [f64; 2],
    high: f64,
    lean: [f64; 2],
    rises: Vec<f64>,
    sides: u32,
    own: f64,
}
impl Body {
    /// Laid by its radius at a way round, a way up (both of the whole), m.
    fn laid(&self, m: &mut Mesh, wide: impl Fn(f64, f64) -> f64) {
        let round = round_by(self.sides);
        let ring = |t: f64, y: f64, k: f64| -> Vec<V3> {
            let at = [0, 1].map(|i| self.foot[i] + self.lean[i] * self.high * t * t);
            round.iter().map(|a| (a, k * wide(*a, t))).map(|(a, r)| [at[0] + r * cos(*a), y, at[1] + r * sin(*a)]).collect()
        };
        let rows: Vec<Vec<V3>> = core::iter::once(ring(0.0, -UNDER, SPREADS)).chain(self.rises.iter().map(|t| ring(*t, self.high * t, 1.0))).collect();
        let sides = f64::from(self.sides);
        skin(m, &rows, LEFT_EARTH, |i, k| ([0.3 * exp(-rows[i][k][1].max(0.0) / 0.2), self.own, 0.0], [k as f64 / sides, rows[i][k][1]]));
    }
}

/// Mud built up by one of seven habits, the `nth` of its kind's four.
pub(super) fn nest(w: &Remains, by: Nest, nth: usize, l: &Level, r: &mut Stream) -> Mesh {
    let mut m = Mesh::default();
    let mound = Mound { high: w.high, own: w.high * STANDS[nth] * r.between(0.94, 1.06), nth, mid: l.mid, turned: TAU * r.share() };
    match by {
        Nest::Spire => mound.spire(&mut m, r),
        Nest::Cathedral => mound.cathedral(&mut m, r),
        Nest::Columns => mound.columns(&mut m, r),
        Nest::Blade => mound.blade(&mut m, r),
        Nest::Shafts => mound.shafts(&mut m, r),
        Nest::Dome => mound.dome(&mut m, r),
        Nest::Capped => mound.capped(&mut m, r),
    }
    if nth == OLD && !by.small() {
        mound.fallen(&mut m, r);
    }
    m
}

/// One being built: its kind's height and its own, m; which of the four; whether at its middle level; a first way round.
struct Mound {
    high: f64,
    own: f64,
    nth: usize,
    mid: bool,
    turned: f64,
}
/// A cathedral's wall: which way it goes out, how high it ends, how far out it stands and how thick it is, of the whole; a draw of its own.
struct Wall {
    a: f64,
    top: f64,
    out: f64,
    thick: f64,
    own: f64,
}
impl Wall {
    /// How far round it has wandered so high.
    fn way(&self, y: f64) -> f64 {
        self.a + 0.12 * sin(4.0 * y + self.own)
    }
    /// How far out its edge stands so high: nearly upright under its shoulder, spread at its foot.
    fn edge(&self, y: f64) -> f64 {
        let u = y / self.top;
        if u >= 1.0 { 0.0 } else { self.out * (1.0 - 0.5 * u) * power(1.0 - power(u, 3.2), 0.55) * (1.0 + 0.1 * sin(8.0 * u + self.own)) }
    }
    /// How far out it reaches along a way `a`, so high: to its edge, or to its flank.
    fn reach(&self, a: f64, y: f64) -> f64 {
        let off = a - self.way(y);
        let off = off - TAU * round(off / TAU);
        let edge = self.edge(y);
        if cos(off) < 0.05 || edge <= 0.0 {
            return 0.0;
        }
        let thick = self.thick * (1.0 + 0.9 * exp(-y / 0.1)) * sqrt((1.0 - power(y / self.top, 5.0)).max(0.0));
        (edge / cos(off).max(0.3)).min(thick / sin(off).abs().max(1e-4))
    }
}

impl Mound {
    fn lev(&self, full: u32, least: u32) -> u32 {
        at_level(self.mid, full, least)
    }
    fn old(&self) -> bool {
        self.nth == OLD
    }
    /// A wide hollow cone, a blunt spire out of it, leaning to the noon sun (its +z: `desk/src/sown.rs` turns it there); now and then a second beside it.
    fn spire(&self, m: &mut Mesh, r: &mut Stream) {
        let (h, ph, g) = (self.own, self.turned, TAU * r.share());
        let ribs = 5.0 + (4.0 * r.share()).floor();
        let tall = if self.old() { 0.62 * h } else { h };
        let (foot, neck) = (r.between(0.44, 0.58), r.between(0.23, 0.29));
        let (from, end) = if self.old() { (0.95, 0.13) } else { (0.93, r.between(0.055, 0.075)) };
        let lean = r.between(0.14, 0.3) * if self.nth == YOUNG { 0.5 } else { 1.0 };
        let body = Body { foot: [0.0; 2], high: tall, lean: [0.08 * (r.share() - 0.5), lean], rises: rises(self.lev(14, 7), from), sides: self.lev(26, 13), own: r.share() };
        body.laid(m, |a, t| {
            let y = t * tall / h;
            let wide = lerp(end, neck, exp(-power(y / 0.5, 1.35))) + (foot - neck) * exp(-power(y / 0.13, 1.05));
            // (Its ribs die out in its skirt, and up its spire.)
            let rib = 0.3 * smooth(0.0, 0.1, t) * exp(-2.6 * t) * (power(0.5 + 0.5 * cos(ribs * a + ph + 1.2 * sin(3.0 * t + g)), 1.3) - 0.42);
            let uneven = 0.07 * sin(2.0 * a + 4.0 * t + g) + 0.04 * sin(5.0 * a - 11.0 * t + ph);
            h * wide * tip(t, from) * bulbs(t, 5.0, ph, 0.13 * smooth(0.12, 0.35, t)) * (1.0 + rib + uneven)
        });
        for _ in 0..[2, 1, 0, 1][self.nth] {
            let (a, far, tall) = (TAU * r.share(), h * r.between(0.15, 0.22), h * r.between(0.34, 0.56));
            let (way, own) = ([cos(a), sin(a)], r.share());
            Body { foot: way.map(|v| far * v), high: tall, lean: way.map(|v| 0.12 * v), rises: rises(self.lev(7, 4), 0.86), sides: self.lev(12, 8), own }
                .laid(m, |b, t| tall * (0.12 + 0.2 * exp(-4.0 * t)) * tip(t, 0.86) * bulbs(t, 3.0, own, 0.14) * (1.0 + 0.1 * sin(3.0 * b + 7.0 * t)));
        }
    }
    /// Thin walls out from a core, each its own height and ending in a blunt turret, gullies between them.
    fn cathedral(&self, m: &mut Mesh, r: &mut Stream) {
        const TIP: f64 = 0.93;
        let (h, ph) = (self.own, self.turned);
        let many = 5 + (4.0 * r.share()) as usize;
        let worn = if self.old() { [0.8, 1.4, 0.09] } else { [1.0, 1.0, 0.05] };
        let walls: Vec<Wall> = (0..many)
            .map(|i| Wall {
                a: ph + TAU * (i as f64 + 0.6 * (r.share() - 0.5)) / many as f64,
                top: r.between(0.34, 0.9) * worn[0],
                out: r.between(0.2, 0.36),
                thick: r.between(0.045, 0.07) * worn[1],
                own: TAU * r.share(),
            })
            .collect();
        let core = |y: f64| lerp(worn[2], 0.16, exp(-power(y / 0.55, 1.8))) * tip(y, TIP) * bulbs(y, 6.0, ph, 0.12);
        let wide = |a: f64, y: f64| walls.iter().fold(core(y), |most, w| grown_into(most, w.reach(a, y), 0.035)) + 0.11 * exp(-y / 0.045);
        // (Its corners where its walls are: their edges, their flanks, one down each gully between two.)
        let mut round: Vec<f64> = Vec::new();
        for (i, w) in walls.iter().enumerate() {
            let next = if i + 1 < many { walls[i + 1].a } else { walls[0].a + TAU };
            let half = atan(w.thick / w.out);
            let at: &[f64] = if self.mid { &[-1.2, 1.2] } else { &[-2.6, -1.05, 0.0, 1.05, 2.6] };
            round.extend(at.iter().map(|k| w.a + k * half));
            round.push(0.5 * (w.a + next));
        }
        round.sort_by(f64::total_cmp);
        round.push(round[0]);
        let (rises, leans, own) = (rises(self.lev(15, 8), TIP), [r.share() - 0.5, r.share() - 0.5].map(|v| 0.18 * v), r.share());
        let ring = |y: f64, up: f64, k: f64| -> Vec<V3> { round.iter().map(|a| (a, k * wide(*a, y))).map(|(a, far)| [h * (leans[0] * y * y + far * cos(*a)), up, h * (leans[1] * y * y + far * sin(*a))]).collect() };
        let rows: Vec<Vec<V3>> = core::iter::once(ring(0.0, -UNDER, SPREADS)).chain(rises.iter().map(|y| ring(*y, h * y, 1.0))).collect();
        // (How far down between its walls: shut in, dark.)
        let deep: Vec<Vec<f64>> = core::iter::once(&0.0)
            .chain(&rises)
            .map(|y| {
                let far: Vec<f64> = round.iter().map(|a| wide(*a, *y)).collect();
                let most = far.iter().copied().fold(1e-6, f64::max);
                far.iter().map(|f| 0.75 * (1.0 - f / most) * exp(-0.6 * y)).collect()
            })
            .collect();
        let sides = (round.len() - 1) as f64;
        skin(m, &rows, LEFT_EARTH, |i, k| ([deep[i][k], own, 0.0], [k as f64 / sides, rows[i][k][1]]));
        for w in walls.iter().take(if self.old() { 2 } else if self.mid { 4 } else { 6 }) {
            let far = h * w.out * 0.58 * r.between(0.45, 0.85);
            let (tall, thick) = (h * (w.top + 0.12 * r.share()).min(0.93), h * w.thick * r.between(0.95, 1.25));
            let (a, own) = (w.way(w.top), r.share());
            let way = [cos(a), sin(a)];
            Body { foot: way.map(|v| far * v), high: tall, lean: way.map(|v| 0.04 * v), rises: rises_of(self, tall / h), sides: self.lev(9, 7), own }
                .laid(m, |b, t| thick * lerp(1.7, 0.85, sqrt(t)) * tip(t, 0.9) * bulbs(t, 6.0 * tall / h, w.own, 0.2) * (1.0 + 0.12 * sin(2.0 * b + w.own + 6.0 * t)));
        }
    }
    /// Blunt columns grown together, bulb on bulb, the highest in their midst.
    fn columns(&self, m: &mut Mesh, r: &mut Stream) {
        const GOLDEN: f64 = 2.399_96;
        let (h, ph) = (self.own, self.turned);
        let own = r.share();
        let core = |a: f64, t: f64| h * (0.2 * tip(t, 0.3) + 0.13 * exp(-9.0 * t)) * (1.0 + 0.09 * sin(5.0 * a + ph));
        Body { foot: [0.0; 2], high: 0.42 * h, lean: [0.0; 2], rises: rises(self.lev(6, 3), 0.75), sides: self.lev(20, 12), own }.laid(m, core);
        for i in 0..[10, 8, 5, 8][self.nth] {
            let far = if i == 0 { 0.0 } else { 1.35 * r.between(0.075, 0.082) * sqrt(f64::from(i)) };
            let (a, q, own) = (ph + GOLDEN * f64::from(i), TAU * r.share(), r.share());
            let at = [far * cos(a), 0.85 * far * sin(a)];
            let tall = if i == 0 { 1.0 } else { 0.75 * lerp(1.0, 0.42, clamp(far / 0.34)) + 0.35 * r.share() } * if self.old() { r.between(0.6, 0.95) } else { 1.0 };
            let wide = h * r.between(0.07, 0.1) * if self.nth == YOUNG { 1.4 } else { 1.0 };
            let (many, end) = (3.0 + (3.0 * r.share()).floor(), r.between(0.72, 0.9));
            let lean = at.map(|v| 0.09 * (r.share() - 0.5) + 0.12 * v);
            Body { foot: at.map(|v| h * v), high: h * tall, lean, rises: rises(self.lev(9, 4), 0.88), sides: self.lev(10, 6), own }.laid(m, |b, t| {
                let uneven = 1.0 + 0.1 * sin(2.0 * b + q + 5.0 * t) + 0.05 * sin(3.0 * b - 9.0 * t);
                wide * lerp(1.12, end, t) * tip(t, 0.88) * (1.0 + 0.3 * exp(-12.0 * t)) * bulbs(t, many * tall + 1.0, q, 0.24) * uneven
            });
        }
    }
    /// One thin wall, long north and south (its z), its faces east and west, its crest in teeth.
    fn blade(&self, m: &mut Mesh, r: &mut Stream) {
        let (h, q) = (self.own, self.turned);
        let (long, thick) = (h * r.between(0.42, 0.6), h * r.between(0.13, 0.19));
        let many = 4 + (4.0 * r.share()) as usize;
        let teeth: Vec<[f64; 3]> = (0..many)
            .map(|i| [lerp(-0.88, 0.88, (i as f64 + 0.5 + 0.4 * (r.share() - 0.5)) / many as f64), if i == many / 2 { 1.0 } else { r.between(0.72, 1.0) }, 1.9 * r.between(0.1, 0.2)])
            .collect();
        let worn = if self.old() { 0.76 } else { 1.0 };
        // (How high its crest is, so far along it: a low back, and each tooth over it.)
        let crest = |z: f64| {
            let back = 0.5 * sqrt((1.0 - power(z.abs(), 2.6)).max(0.0));
            let over = teeth.iter().map(|[at, tall, wide]| worn * tall * (1.0 - 0.26 * z * z) * sqrt((1.0 - power((z - at) / wide, 2.0)).max(0.0))).fold(back, f64::max);
            h * over.max(0.16)
        };
        let rises: &[f64] = if self.mid { &[0.0, 0.13, 0.4, 0.7, 1.0] } else { &[0.0, 0.05, 0.13, 0.25, 0.4, 0.55, 0.7, 0.82, 0.92, 1.0] };
        let round = round_by(self.lev(30, 18));
        let at = |a: f64, t: f64, k: f64| -> V3 {
            let (z, s) = (cos(a), sin(a));
            let thin = power((1.0 - power(t, 1.7)).max(0.0), 0.62);
            let wide = thick * (0.32 + 0.68 * power((1.0 - z * z).max(0.0), 0.35)) * thin * (1.0 + 0.5 * exp(-7.0 * t)) * (1.0 + 0.13 * sin(9.0 * z + q + 2.0 * t) * (1.0 - t));
            // (Out from a ring that goes round as x to z does.)
            [k * s.signum() * power(s.abs(), 0.6) * wide, t * crest(0.999 * z), k * -z * long * (1.0 - 0.12 * t) * (1.0 + 0.16 * exp(-9.0 * t)) + 0.03 * h * sin(5.0 * t + q)]
        };
        let foot: Vec<V3> = round.iter().map(|a| at(*a, 0.0, 1.08)).map(|p| [p[0], -UNDER, p[2]]).collect();
        let rows: Vec<Vec<V3>> = core::iter::once(foot).chain(rises.iter().map(|t| round.iter().map(|a| at(*a, *t, 1.0)).collect())).collect();
        let (own, sides) = (r.share(), (round.len() - 1) as f64);
        skin(m, &rows, LEFT_EARTH, |i, k| ([0.3 * exp(-rows[i][k][1].max(0.0) / 0.2), own, 0.0], [k as f64 / sides, rows[i][k][1]]));
    }
    /// A wide low swell, open shafts on it with raised rims, the first of them a chimney.
    fn shafts(&self, m: &mut Mesh, r: &mut Stream) {
        let (h, ph) = (self.own, self.turned);
        let wide = 1.35 * h;
        let swell = |x: f64, z: f64| {
            let d = sqrt(x * x + z * z) / wide;
            0.34 * h * power((1.0 - d * d).max(0.0), 1.3) * (1.0 + 0.12 * sin(3.0 * x / h + ph) * sin(3.4 * z / h))
        };
        let round = round_by(self.lev(26, 14));
        let rows: Vec<Vec<V3>> = [1.08, 0.97, 0.85, 0.7, 0.54, 0.38, 0.2, 0.0]
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let at = round.iter().map(|a| (a, wide * k * (1.0 + 0.09 * sin(2.0 * a + ph) + 0.05 * sin(5.0 * a)))).map(|(a, far)| [far * cos(*a), far * sin(*a)]);
                at.map(|[x, z]| [x, if i == 0 { -UNDER } else { swell(x, z) }, z]).collect()
            })
            .collect();
        let (own, sides) = (r.share(), (round.len() - 1) as f64);
        skin(m, &rows, LEFT_EARTH, |i, k| ([0.0, own, 0.0], [k as f64 / sides, rows[i][k][1]]));
        for i in 0..[7, 6, 4, 5][self.nth] {
            let chimney = i == 0;
            let far = wide * if chimney { 0.08 } else { lerp(0.25, 0.7, sqrt(r.share())) };
            let a = ph + 2.4 * f64::from(i);
            let foot = [far * cos(a), far * sin(a)];
            let tall = h * if chimney { 0.66 * if self.old() { 0.45 } else { 1.0 } } else { lerp(0.05, 0.22, power(r.share(), 2.0)) };
            let bore = h * if chimney { 0.085 } else { r.between(0.05, 0.08) };
            self.shaft(m, (foot, swell(foot[0], foot[1])), (tall, bore, chimney), r);
        }
    }
    /// One open shaft: its rim up out of the swell, its mouth, down into the dark.
    fn shaft(&self, m: &mut Mesh, (foot, on): ([f64; 2], f64), (tall, bore, chimney): (f64, f64, bool), r: &mut Stream) {
        let lean = [r.share() - 0.5, r.share() - 0.5].map(|v| 0.2 * tall * v);
        let (own, q) = (r.share(), TAU * r.share());
        let round = round_by(self.lev(12, 8));
        let ring = |k: f64, y: f64, t: f64| -> Vec<V3> { round.iter().map(|a| (a, bore * k * (1.0 + 0.08 * sin(2.0 * a + q)))).map(|(a, far)| [foot[0] + lean[0] * t + far * cos(*a), y, foot[1] + lean[1] * t + far * sin(*a)]).collect() };
        let ups: &[f64] = if !chimney { &[0.45] } else if self.mid { &[0.2, 0.6] } else { &[0.12, 0.3, 0.5, 0.7, 0.88] };
        let mut rows = vec![ring(if chimney { 2.6 } else { 2.3 }, on - 0.06, 0.0)];
        rows.extend(ups.iter().map(|t| ring(if chimney { lerp(1.5, 1.0, power(*t, 0.4)) } else { 1.25 } * (1.0 + 0.09 * sin(7.0 * t + q)), on + tall * t, t * t)));
        let rim = rows.len();
        rows.extend([(1.0, 0.0), (0.72, 0.1), (0.6, -0.6), (0.01, -1.4)].map(|(k, down)| ring(k, on + tall + down * bore, 1.0)));
        let sides = (round.len() - 1) as f64;
        skin(m, &rows, LEFT_EARTH, |i, k| ([if i > rim + 1 { 1.0 } else { 0.0 }, own, 0.0], [k as f64 / sides, rows[i][k][1]]));
    }
    /// Low, round, lumpy: a few swellings grown into one another.
    fn dome(&self, m: &mut Mesh, r: &mut Stream) {
        let (h, ph) = (self.own, self.turned);
        let bell = |t: f64| sqrt((1.0 - power(t, 2.3)).max(0.0)) * (1.0 + 0.3 * exp(-10.0 * t));
        let (whole, fewer) = ([0.0, 0.06, 0.16, 0.32, 0.48, 0.63, 0.76, 0.87, 0.95, 1.0], [0.0, 0.16, 0.48, 0.76, 0.95, 1.0]);
        let rises = if self.mid { fewer.to_vec() } else { whole.to_vec() };
        let lean = [r.share() - 0.5, r.share() - 0.5].map(|v| 0.16 * v);
        Body { foot: [0.0; 2], high: h, lean, rises, sides: self.lev(18, 10), own: r.share() }
            .laid(m, |a, t| 0.5 * h * bell(t) * (1.0 + 0.1 * cos(2.0 * a + ph) + 0.07 * sin(3.0 * a + 5.0 * t + ph) + 0.05 * sin(5.0 * a - 7.0 * t)));
        let many = 2 + (3.0 * r.share()) as u32;
        for i in 0..many {
            let a = ph + TAU * (f64::from(i) + 0.6 * r.share()) / f64::from(many);
            let (far, tall, wide) = (h * r.between(0.26, 0.46), h * r.between(0.45, 0.85), h * r.between(0.24, 0.34));
            let way = [cos(a), sin(a)];
            Body { foot: way.map(|v| far * v), high: tall, lean: way.map(|v| 0.12 * v), rises: fewer.to_vec(), sides: self.lev(12, 7), own: r.share() }
                .laid(m, |b, t| wide * bell(t) * (1.0 + 0.08 * sin(3.0 * b + 6.0 * t + f64::from(i))));
        }
    }
    /// A stout post under a cap that sheds the rain, or two or three, one over another as rain after rain had it built up; two or three of them together.
    fn capped(&self, m: &mut Mesh, r: &mut Stream) {
        for i in 0..[3, 2, 1, 2][self.nth] {
            let h = self.own * if i == 0 { 1.0 } else { r.between(0.55, 0.85) };
            let (a, far) = (self.turned + 2.2 * f64::from(i), if i == 0 { 0.0 } else { self.own * r.between(0.75, 1.0) });
            let (foot, q, own) = ([far * cos(a), far * sin(a)], TAU * r.share(), r.share());
            Body { foot, high: 0.75 * h, lean: [0.0; 2], rises: vec![0.0, 0.1, 0.3, 0.6, 1.0], sides: self.lev(14, 8), own }
                .laid(m, |b, t| h * (0.2 - 0.03 * t + 0.12 * exp(-9.0 * t)) * (1.0 + 0.07 * sin(3.0 * b + q)));
            let round = round_by(self.lev(18, 10));
            for c in 0..if self.nth == YOUNG { 1 } else { 1 + (2.3 * r.share()) as u32 } {
                let (on, wide) = (h * (0.55 + 0.24 * f64::from(c)), h * (0.44 - 0.07 * f64::from(c)));
                let leans = [r.share() - 0.5, r.share() - 0.5].map(|v| 0.16 * v);
                let shape = [(0.34, 0.02), (0.8, -0.05), (0.97, -0.07), (1.03, 0.0), (0.93, 0.11), (0.7, 0.2), (0.36, 0.255), (0.01, 0.27)];
                let rows: Vec<Vec<V3>> = shape
                    .iter()
                    .enumerate()
                    .map(|(j, (out, up))| {
                        // (Its edge hangs in drips.)
                        let drips = if j == 2 || j == 3 { 0.035 } else { 0.0 };
                        let at = round.iter().map(|b| (b, out * wide * (1.0 + 0.07 * sin(3.0 * b + q + f64::from(c)) + drips * sin(8.0 * b))));
                        at.map(|(b, far)| [far * cos(*b), far * sin(*b)]).map(|[x, z]| [foot[0] + x, on + 0.95 * h * up + leans[0] * x + leans[1] * z, foot[1] + z]).collect()
                    })
                    .collect();
                let sides = (round.len() - 1) as f64;
                skin(m, &rows, LEFT_EARTH, |i, k| ([if i < 3 { 0.7 } else { 0.0 }, own, 0.0], [k as f64 / sides, rows[i][k][1]]));
            }
        }
    }
    /// What has fallen off an old one, at its foot.
    fn fallen(&self, m: &mut Mesh, r: &mut Stream) {
        for _ in 0..if self.mid { 2 } else { 4 } {
            let (a, far, big) = (TAU * r.share(), self.high * r.between(0.34, 0.5), self.high * r.between(0.04, 0.08));
            let (own, q) = (r.share(), TAU * r.share());
            Body { foot: [far * cos(a), far * sin(a)], high: big, lean: [0.0; 2], rises: vec![0.0, 0.5, 0.85, 1.0], sides: 7, own }
                .laid(m, |b, t| big * sqrt((1.0 - power(t, 2.4)).max(0.0)) * (1.0 + 0.2 * sin(2.0 * b + q)));
        }
    }
}
/// A turret's rings: as many as it is long.
fn rises_of(of: &Mound, long: f64) -> Vec<f64> {
    rises(of.lev(if long > 0.5 { 8 } else { 6 }, 4), 0.9)
}
