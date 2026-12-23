//! The makers the small plants are grown by (`herbs`): a palm's kin (ferns, big leaves), domes, a tuft of grass, lily pads, breathing roots. Each
//! from its seed and its numbers.
use core::f64::consts::PI;

use base::sums::{cos, power, sin, sqrt};

use super::parts::{Rosette, buds, card, limb, path, rosette, turned};
use super::{Level, Mesh, Rng, V3, add, mat, mix, mul, unit};

pub(crate) const UP: V3 = [0.0, 1.0, 0.0];
/// A whole turn, as today's writes it in these: not the round number, and its plants hang on it.
#[allow(clippy::approx_constant)]
pub(crate) const ROUND: f64 = 6.28;

/// A palm, or a fern: one trunk, `tall`, from `r0` at its foot to `r1` at its top, ringed; its crown a rosette, a skirt of dead fronds under it on some.
#[derive(Clone, Debug, Default)]
pub struct Palm {
    pub tall: f64,
    pub r0: f64,
    pub r1: f64,
    pub bark: V3,
    pub bark_mat: Option<f64>,
    pub lean: Option<f64>,
    pub crown: Rosette,
    /// (The crown's own numbers, but where it says otherwise: whole here.)
    pub skirt: Option<Rosette>,
}
pub fn palm(seed: f64, o: &Palm, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let mut pts = path([0.0, -0.2, 0.0], [0.0, o.tall, 0.0], 0.0, 10, &mut r, 0.04);
    if let Some(lean) = o.lean.filter(|lean| *lean != 0.0) {
        for (i, p) in pts.iter_mut().enumerate() {
            p[0] += lean * power(i as f64 / 10.0, 1.6);
        }
    }
    limb(&mut m, &pts, (o.r0, o.r1), if l.mid { 6 } else { 8 }, o.bark_mat.unwrap_or(mat::RINGS));
    let top = pts[10];
    if let Some(skirt) = &o.skirt {
        rosette(&mut m, l, &mut r, [top[0], top[1] - 0.15, top[2]], skirt);
    }
    rosette(&mut m, l, &mut r, top, &o.crown);
    m
}

/// Domes: `domes` lumpy domes `wide` and `high`, the first in the middle, the rest within `spread`.
#[derive(Clone, Debug, Default)]
pub struct Domes {
    pub domes: f64,
    pub wide: f64,
    pub high: f64,
    pub spread: f64,
    pub lump: f64,
    pub skin: V3,
    pub mat: f64,
}
pub fn domes(seed: f64, o: &Domes, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.skin, ..Mesh::default() }, Rng::new(seed));
    let (steps, sides) = if l.mid { (3, 8) } else { (5, 14) };
    let mut i = 0.0;
    while i < o.domes {
        let a = r.next() * ROUND;
        let d = if i != 0.0 { sqrt(r.next()) * o.spread } else { 0.0 };
        let wide = (o.wide / 2.0) * (0.7 + 0.5 * r.next());
        let high = o.high * (0.7 + 0.5 * r.next());
        let profile: Vec<[f64; 2]> = (0..=steps)
            .map(|s| {
                let th = (f64::from(s) / f64::from(steps)) * (PI / 2.0);
                [(wide * cos(th)).max(0.002), -0.005 + high * sin(th)]
            })
            .collect();
        turned(&mut m, [cos(a) * d, 0.0, sin(a) * d], &profile, sides, o.skin, o.mat, (o.lump, i + seed));
        i += 1.0;
    }
    m
}

/// A tuft of grass, or a patch of it (`patch`, its radius, m): `blades` cards from a foot `foot` wide, the middle's upright, the rim's leaning out
/// `spread` and arching over `arch`; `dead` of them a skirt hanging round it; `stems` seed stems `stem_high` high, a head of buds on each.
#[derive(Clone, Debug, Default)]
pub struct Tuft {
    pub blades: f64,
    pub high: f64,
    pub foot: f64,
    pub spread: f64,
    pub arch: f64,
    pub wide: f64,
    pub cols: [V3; 2],
    pub dead: Option<f64>,
    pub dead_col: Option<V3>,
    pub stems: Option<f64>,
    pub stem_high: Option<f64>,
    pub patch: Option<f64>,
    pub mat: Option<f64>,
    pub head: Option<f64>,
    pub head_long: Option<f64>,
    pub head_wide: Option<f64>,
    pub clumps: Option<f64>,
    pub stem_thick: Option<f64>,
    pub nod: Option<f64>,
}
pub fn tuft(seed: f64, o: &Tuft, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.dead_col.unwrap_or(o.cols[1]), ..Mesh::default() }, Rng::new(seed));
    let patch = o.patch.filter(|p| *p != 0.0);
    let mut bunches: Vec<V3> = Vec::new();
    let mut i = 0.0;
    while i < o.clumps.unwrap_or(0.0) {
        i += 1.0;
        let a = r.next() * 2.0 * PI;
        let d = sqrt(r.next()) * o.patch.unwrap_or(0.0);
        bunches.push([cos(a) * d, 0.0, sin(a) * d]);
    }
    let at = |r: &mut Rng| -> (V3, f64, V3) {
        if !bunches.is_empty() {
            let c = bunches[(r.next() * bunches.len() as f64).floor() as usize];
            let a = r.next() * 2.0 * PI;
            let d = sqrt(r.next());
            return ([c[0] + cos(a) * d * o.foot, -0.02, c[2] + sin(a) * d * o.foot], d, [cos(a), 0.0, sin(a)]);
        }
        let a = r.next() * 2.0 * PI;
        let d = sqrt(r.next());
        let radius = o.patch.unwrap_or(o.foot);
        let mut out = if patch.is_some() { [cos(r.next() * ROUND), 0.0, 0.0] } else { [cos(a), 0.0, sin(a)] };
        if patch.is_some() {
            out[2] = sqrt(1.0 - out[0] * out[0]) * if r.next() < 0.5 { -1.0 } else { 1.0 };
        }
        let rim = if patch.is_some() { 0.3 + 0.5 * r.next() } else { d };
        ([cos(a) * d * radius, -0.02, sin(a) * d * radius], rim, out)
    };
    let n = if l.mid { (o.blades * 0.45).ceil() } else { o.blades };
    let mut i = 0.0;
    while i < n {
        i += 1.0;
        let (foot, rim, out) = at(&mut r);
        let dead = r.next() < o.dead.unwrap_or(0.0);
        let lean = if dead { 1.2 + 0.3 * r.next() } else { o.spread * (0.15 + 0.85 * rim) * (0.8 + 0.4 * r.next()) };
        let long = (o.high * if dead { 0.55 } else { 0.8 + 0.35 * r.next() }) / cos(lean * 0.6).max(0.5);
        let mut pts = vec![foot];
        let mut e = PI / 2.0 - lean * 0.55;
        for k in 0..3 {
            pts.push(add(pts[k], mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), long / 3.0)));
            e -= ((o.arch * (0.4 + rim) * if dead { 1.5 } else { 1.0 }) / 3.0) * (0.7 + 0.6 * r.next());
        }
        let col = if dead { o.dead_col.unwrap_or(o.cols[1]) } else { mix(o.cols[1], o.cols[0], r.next()) };
        let face = unit(add(out, [0.0, 0.35, 0.0]));
        let its = l.own(o.mat.unwrap_or(mat::BLADE));
        card(&mut m, &pts, |t| o.wide * (1.0 - 0.55 * t), face, col, its, |_| unit(add(mul(out, 0.6), UP)));
    }
    let mut i = 0.0;
    while i < l.half(o.stems.unwrap_or(0.0)) {
        i += 1.0;
        let (foot, _, out) = at(&mut r);
        let high = o.stem_high.unwrap_or(o.high * 1.4) * (0.85 + 0.15 * r.next());
        let top = add(foot, [out[0] * high * 0.15, high, out[2] * high * 0.15]);
        let thick = o.stem_thick.unwrap_or(0.004);
        limb(&mut m, &[foot, mix(foot, top, 0.5), top], (thick, thick * 0.75), 3, mat::SMOOTH_BARK);
        let way = unit(add(out, [0.0, o.nod.unwrap_or(-0.3), 0.0]));
        let heads = if l.mid { 1.0 } else { 2.0 };
        buds(&mut m, l, &mut r, (top, way), heads, o.head_long.unwrap_or(0.13), (o.head, o.head_wide));
    }
    m
}

/// Lily pads: `pads` round pads `size` wide, each notched, lying on the water within `spread`, overlapping; `flowers` cups among them.
#[derive(Clone, Debug, Default)]
pub struct Lilies {
    pub pads: f64,
    pub size: f64,
    pub spread: f64,
    pub flowers: f64,
    pub cols: [V3; 2],
}
pub fn lilies(seed: f64, o: &Lilies, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.cols[1], ..Mesh::default() }, Rng::new(seed));
    let mut i = 0.0;
    while i < l.half(o.pads) {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * o.spread;
        let b = r.next() * ROUND;
        let at = [cos(a) * d, 0.01 + 0.004 * r.next(), sin(a) * d];
        let side = [cos(b), 0.0, sin(b)];
        let s = o.size * (0.6 + 0.6 * r.next());
        let col = mix(o.cols[1], o.cols[0], r.next());
        let its = l.own(mat::LILY);
        card(&mut m, &[add(at, mul(side, -s / 2.0)), add(at, mul(side, s / 2.0))], |_| s / 2.0, UP, col, its, |_| UP);
    }
    let mut i = 0.0;
    while i < o.flowers {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * o.spread * 0.8;
        let side = [cos(a), 0.0, sin(a)];
        let at = [cos(a + 1.0) * d, 0.03 + o.size * 0.15, sin(a + 1.0) * d];
        let its = l.own(mat::CUP);
        card(&mut m, &[add(at, mul(side, -0.07)), add(at, mul(side, 0.07))], |_| 0.07, UP, [1.0; 3], its, |_| UP);
    }
    m
}

/// Breathing roots: `n` grey pencils `high` standing out of the mud in a ring from `inner` to `outer` m round a tree's foot, 3 triangles each.
#[derive(Clone, Debug, Default)]
pub struct Pencils {
    pub n: f64,
    pub high: f64,
    pub inner: f64,
    pub outer: f64,
    pub bark: V3,
}
pub fn pencils(seed: f64, o: &Pencils, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let n = if l.mid { (o.n / 3.0).ceil() } else { o.n };
    let mut i = 0.0;
    while i < n {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = o.inner + (o.outer - o.inner) * sqrt(r.next());
        let w = 0.008 + 0.006 * r.next();
        let c = [cos(a) * d, -0.02, sin(a) * d];
        let tip = add(c, [(r.next() - 0.5) * 0.03, o.high * (0.6 + 0.6 * r.next()), (r.next() - 0.5) * 0.03]);
        let base: [V3; 3] = core::array::from_fn(|k| add(c, [cos(k as f64 * 2.09) * w, 0.0, sin(k as f64 * 2.09) * w]));
        for k in 0..3 {
            m.tri([base[k], base[(k + 1) % 3], tip], [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]], UP, mat::SMOOTH_BARK, None, Some(c));
        }
    }
    m
}
