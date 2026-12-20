//! The makers, first part: a leafy bush, a palm's kin (ferns, big leaves), flowers, domes, mushrooms, a stump, a tuft of grass. Each from its seed
//! and its numbers, as today's.
use core::f64::consts::PI;

use base::sums::{cos, power, sin, sqrt};

use super::parts::{Clump, Rosette, buds, card, clump, limb, path, rosette, turned};
use super::{Level, Mesh, Rng, V3, add, mat, mix, mul, unit};

pub(crate) const UP: V3 = [0.0, 1.0, 0.0];
/// A whole turn, as today's writes it in these: not the round number, and its plants hang on it.
#[allow(clippy::approx_constant)]
pub(crate) const ROUND: f64 = 6.28;

/// A leafy bush: `stems` from one foot, arching out `open` (radians), `long`, `thick` at the foot; its leaves cards in `heaps` clumps `heap` wide at
/// different heights near their ends, gaps between, twigs under them for winter.
#[derive(Clone, Debug, Default)]
pub struct Bush {
    pub stems: f64,
    pub open: f64,
    pub long: f64,
    pub thick: f64,
    pub heaps: f64,
    pub heap: f64,
    pub cards: f64,
    pub leaf_long: f64,
    pub leaf_mat: f64,
    pub cols: [V3; 2],
    pub bark: V3,
}
pub fn bush(seed: f64, o: &Bush, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let mut ends: Vec<V3> = Vec::new();
    let mut i = 0.0;
    while i < o.stems {
        let a = i * 2.4 + r.next() * 0.5;
        let out = [cos(a), 0.0, sin(a)];
        let lean = o.open * (0.4 + 0.8 * r.next());
        let long = o.long * (0.75 + 0.4 * r.next());
        let mid = add(mul(out, sin(lean) * long * 0.4), [0.0, cos(lean * 0.6) * long * 0.55, 0.0]);
        let end = add(mul(out, sin(lean) * long * 1.05), [0.0, cos(lean) * long * 0.85, 0.0]);
        limb(&mut m, &[[0.0, -0.05, 0.0], mid, end], (o.thick, o.thick * 0.45), if l.mid { 3 } else { 4 }, mat::SMOOTH_BARK);
        ends.push(end);
        i += 1.0;
    }
    let centre = [0.0, o.long * 0.5, 0.0];
    let mut i = 0usize;
    while (i as f64) < o.heaps {
        let e = ends[(i * 3) % ends.len()];
        let at = mix([0.0; 3], e, 0.55 + 0.45 * r.next());
        let s = o.heap * (0.75 + 0.5 * r.next());
        let its = Clump { at, size: [s, s * 0.75, s], crown: centre, cards: o.cards, long: o.leaf_long, wide: 0.42, cols: o.cols, mat: o.leaf_mat, down: 0.2, twigs: 4.0, twig_col: Some(o.bark) };
        clump(&mut m, l, &mut r, &its);
        i += 1;
    }
    m
}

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

/// A flower's head: a cup or an umbel turned to the sky, a spike along its stem's top, a globe all round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Head {
    #[default]
    Cup,
    Spike,
    Umbel,
    Globe,
}
/// Flowers: `clumps` clumps over a drift `drift` m wide, each `stems` thin stems `high` from a low rosette of `leaves` leaves `leaf_long`; on each a
/// head `head` m across of its form.
#[derive(Clone, Debug, Default)]
pub struct Flower {
    pub form: Head,
    pub clumps: f64,
    pub drift: f64,
    pub stems: f64,
    pub high: f64,
    pub head: f64,
    pub leaves: f64,
    pub leaf_long: f64,
    pub cols: [V3; 2],
    pub upright: Option<f64>,
}
pub fn flower(seed: f64, o: &Flower, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: mix(o.cols[0], o.cols[1], 0.5), ..Mesh::default() }, Rng::new(seed));
    let its = match o.form {
        Head::Cup => mat::CUP,
        Head::Spike => mat::SPIKE,
        Head::Umbel => mat::UMBEL,
        Head::Globe => mat::GLOBE,
    };
    let flat = |m: &mut Mesh, r: &mut Rng, at: V3, size: f64, k: f64| {
        let a = r.next() * ROUND;
        let side = [cos(a), 0.0, sin(a)];
        let tilt = unit([(r.next() - 0.5) * 0.5, 1.0, (r.next() - 0.5) * 0.5]);
        card(m, &[add(at, mul(side, -size / 2.0)), add(at, mul(side, size / 2.0))], |_| size / 2.0, tilt, [1.0; 3], its + k, |_| tilt);
    };
    let upright = |m: &mut Mesh, r: &mut Rng, from: V3, to: V3, half: f64, k: f64| {
        for j in 0..2 {
            let a = (f64::from(j) * PI) / 2.0 + r.next();
            let face = [cos(a), 0.0, sin(a)];
            card(m, &[from, to], |_| half, face, [1.0; 3], its + k, |_| unit(add(face, [0.0, 0.6, 0.0])));
        }
    };
    let mut c = 0.0;
    while c < o.clumps {
        let a = r.next() * ROUND;
        let d = if c == 0.0 { 0.0 } else { (sqrt(r.next()) * o.drift) / 2.0 };
        c += 1.0;
        let foot = [cos(a) * d, -0.01, sin(a) * d];
        let mut i = 0.0;
        while i < l.half(o.leaves) {
            let b = i * 2.4 + r.next();
            i += 1.0;
            let out = [cos(b), 0.0, sin(b)];
            // (`upright`: its leaves rising as swords, an iris's.)
            let up = o.upright.unwrap_or(0.0);
            let tip = add(foot, add(mul(out, o.leaf_long * (0.9 - 0.7 * up)), [0.0, o.leaf_long * (0.3 + 0.65 * up), 0.0]));
            let face = unit(add([0.0, 1.0 - 0.8 * up, 0.0], mul(out, -0.4 - 0.6 * up)));
            let col = mix(o.cols[1], o.cols[0], r.next());
            let own = l.own(mat::STRAP);
            let pts = [foot, add(mix(foot, tip, 0.5), [0.0, o.leaf_long * 0.1, 0.0]), tip];
            card(&mut m, &pts, |t| o.leaf_long * 0.14 * (0.4 + 2.0 * t).min(1.0), face, col, own, |_| unit(add(out, [0.0, 1.5, 0.0])));
        }
        let mut i = 0.0;
        while i < l.half(o.stems) {
            i += 1.0;
            let b = r.next() * ROUND;
            let lean = 0.14 * r.next();
            let high = o.high * (0.75 + 0.3 * r.next());
            let top = add(foot, [cos(b) * sin(lean) * high, high, sin(b) * sin(lean) * high]);
            limb(&mut m, &[foot, mix(foot, top, 0.5), top], (0.003 + o.high * 0.004, 0.0025), 3, mat::SMOOTH_BARK);
            let size = o.head * (0.8 + 0.4 * r.next());
            let k = l.loose();
            match o.form {
                Head::Cup | Head::Umbel => flat(&mut m, &mut r, top, size, k),
                Head::Spike => upright(&mut m, &mut r, add(top, [0.0, -size, 0.0]), add(top, [0.0, size * 0.05, 0.0]), size * 0.16, k),
                Head::Globe => {
                    upright(&mut m, &mut r, add(top, [0.0, -size / 2.0, 0.0]), add(top, [0.0, size / 2.0, 0.0]), size / 2.0, k);
                    flat(&mut m, &mut r, top, size, k);
                }
            }
        }
    }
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

/// A mushroom's cap: a dome, a plate, a funnel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cap {
    #[default]
    Dome,
    Plate,
    Funnel,
}
/// Mushrooms: `n` of them within `spread`, `size` high, their caps `cap`, their feet `foot`, of their form.
#[derive(Clone, Debug, Default)]
pub struct Mushrooms {
    pub n: f64,
    pub size: f64,
    pub spread: f64,
    pub cap: V3,
    pub foot: V3,
    pub form: Cap,
}
pub fn mushrooms(seed: f64, o: &Mushrooms, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.foot, ..Mesh::default() }, Rng::new(seed));
    let sides = if l.mid { 6 } else { 10 };
    let mut i = 0.0;
    while i < o.n {
        let a = r.next() * ROUND;
        let d = if i != 0.0 { sqrt(r.next()) * o.spread } else { 0.0 };
        i += 1.0;
        let at = [cos(a) * d, -0.01, sin(a) * d];
        let h = o.size * (0.6 + 0.6 * r.next());
        let radius = h * if o.form == Cap::Plate { 0.55 } else { 0.45 };
        let its = l.own(mat::FUNGUS);
        turned(&mut m, at, &[[radius * 0.24, 0.0], [radius * 0.2, h * 0.6], [radius * 0.17, h]], if l.mid { 4 } else { 6 }, o.foot, its, (0.0, 1.0));
        let cap: Vec<[f64; 2]> = match o.form {
            Cap::Dome => vec![[radius * 0.2, h], [radius, h + radius * 0.05], [radius * 0.85, h + radius * 0.45], [radius * 0.45, h + radius * 0.75], [0.002, h + radius * 0.82]],
            Cap::Plate => vec![[radius * 0.2, h], [radius, h + radius * 0.08], [radius * 0.75, h + radius * 0.22], [0.002, h + radius * 0.28]],
            Cap::Funnel => vec![[radius * 0.2, h - radius * 0.4], [radius, h + radius * 0.1], [radius * 0.9, h + radius * 0.14], [0.002, h - radius * 0.15]],
        };
        turned(&mut m, at, &cap, sides, o.cap, its, (0.0, 1.0));
    }
    m
}

/// A stump: `high`, `r` thick, flaring into `roots` roots, its top broken in splinters.
#[derive(Clone, Debug, Default)]
pub struct Stump {
    pub high: f64,
    pub r: f64,
    pub roots: f64,
    pub bark: V3,
}
pub fn stump(seed: f64, o: &Stump, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let sides: u32 = if l.mid { 6 } else { 10 };
    limb(&mut m, &[[0.0, -0.15, 0.0], [0.0, o.high * 0.5, 0.0], [0.0, o.high, 0.0]], (o.r, o.r * 0.92), sides, mat::LOG);
    let mut i = 0.0;
    while i < o.roots {
        let a = (i / o.roots) * ROUND + r.next() * 0.5;
        i += 1.0;
        let out = [cos(a), 0.0, sin(a)];
        let pts = [add(mul(out, o.r * 0.5), [0.0, o.high * 0.35, 0.0]), add(mul(out, o.r * 1.5), [0.0, o.high * 0.05, 0.0]), add(mul(out, o.r * 2.4), [0.0, -0.08, 0.0])];
        limb(&mut m, &pts, (o.r * 0.45, o.r * 0.12), 5, mat::LOG);
    }
    // (Its broken top: splinters of different heights round it, closed over.)
    let top = [0.0, o.high + o.r * 0.1, 0.0];
    let rim: Vec<V3> = (0..sides)
        .map(|k| {
            let a = (f64::from(k) / f64::from(sides)) * 2.0 * PI;
            let high = o.high + o.r * if r.next() < 0.3 { 0.9 * r.next() } else { 0.15 * r.next() };
            [cos(a) * o.r * 0.92, high, sin(a) * o.r * 0.92]
        })
        .collect();
    for k in 0..sides as usize {
        m.tri([top, rim[(k + 1) % sides as usize], rim[k]], [[0.5, 0.0], [1.0, 1.0], [0.0, 1.0]], UP, mat::LOG, None, Some([0.0; 3]));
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
