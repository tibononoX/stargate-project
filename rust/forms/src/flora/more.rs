//! The makers, second part: a shrub of forking twigs, a mound of earth, a fallen trunk, glasswort's beads, bracken, lily pads, stalks, breathing
//! roots. Each from its seed and its numbers, as today's.
use core::f64::consts::PI;

use base::sums::{acos, cos, power, sin, sqrt};

use super::makers::{ROUND, UP};
use super::parts::{Clump, Rosette, buds, card, clump, limb, path, rosette, turned};
use super::{Level, Mesh, Rng, V3, add, cross, dot, mat, mix, mul, sub, unit};

/// A shrub of forking twigs: `stems` from one foot, or from the top of a short twisted trunk, leaning out `open`, each `long`, kinked once, forking
/// `depth` times in twos and threes, `spread` apart; at the last forks `twigs` cards of fine twigs, a clump of `leaves` small leaf cards, `tips` buds.
#[derive(Clone, Debug, Default)]
pub struct Twiggy {
    pub stems: f64,
    pub open: f64,
    pub long: f64,
    pub thick: f64,
    pub depth: f64,
    pub spread: f64,
    pub bark: V3,
    pub bark_mat: Option<f64>,
    pub twigs: f64,
    pub twig_long: f64,
    pub twig_col: V3,
    pub leaves: Option<f64>,
    pub leaf_long: Option<f64>,
    pub leaf_mat: Option<f64>,
    pub cols: [V3; 2],
    pub trunk: Option<f64>,
    pub trunk_r: Option<f64>,
    pub tips: Option<f64>,
    pub along: Option<f64>,
    pub straight: bool,
    pub droop: Option<f64>,
    pub ball: bool,
}
struct Forking<'a> {
    o: &'a Twiggy,
    bark_mat: f64,
    centre: V3,
}
/// A stem to be grown: from where, which way, how long, how thick, how many forks are left.
struct Stem {
    p: V3,
    way: V3,
    long: f64,
    rad: f64,
    d: f64,
}
impl Forking<'_> {
    fn leafy(&self, m: &mut Mesh, l: &mut Level, r: &mut Rng, at: V3, size: f64, n: f64) {
        let o = self.o;
        let (long, mat) = (o.leaf_long.unwrap_or(0.1), o.leaf_mat.unwrap_or(mat::BIRCH_LEAF));
        let its = Clump { at, size: [size, size * 0.75, size], crown: self.centre, cards: n, long, wide: 0.5, cols: o.cols, mat, down: o.droop.unwrap_or(0.15), twigs: 0.0, twig_col: None };
        clump(m, l, r, &its);
    }
    fn grow(&self, m: &mut Mesh, l: &mut Level, r: &mut Rng, s: Stem) {
        let (o, Stem { p, way, long, rad, d }) = (self.o, s);
        let side = unit(cross(way, unit([r.next() - 0.5, r.next() - 0.5, r.next() - 0.5])));
        let e = add(p, mul(way, long));
        let kink = add(add(p, mul(way, long * 0.5)), mul(side, if o.straight { 0.0 } else { long * 0.14 }));
        limb(m, &[p, kink, e], (rad, rad * 0.62), if d == o.depth && !l.mid { 4 } else { 3 }, self.bark_mat);
        let along = l.half(o.along.unwrap_or(0.0));
        let mut i = 1.0;
        while i <= along {
            self.leafy(m, l, r, mix(p, e, i / (along + 1.0)), 0.1, 4.0);
            i += 1.0;
        }
        if d > 0.0 {
            let n = 2 + u32::from(r.next() < 0.4);
            for _ in 0..n {
                let to = unit(add(way, [(r.next() - 0.5) * o.spread, (r.next() - 0.25) * o.spread * 0.6, (r.next() - 0.5) * o.spread]));
                let its = long * (0.62 + 0.25 * r.next());
                self.grow(m, l, r, Stem { p: e, way: to, long: its, rad: rad * 0.62, d: d - 1.0 });
            }
            return;
        }
        let mut i = 0.0;
        while i < l.half(o.twigs) {
            i += 1.0;
            let w = unit(add(way, [(r.next() - 0.5) * 1.3, (r.next() - 0.4) * 0.9, (r.next() - 0.5) * 1.3]));
            let up = unit(cross(w, unit([r.next() - 0.5, r.next() - 0.5, r.next() - 0.5])));
            let wide = o.twig_long * if l.mid { 0.42 } else { 0.34 };
            card(m, &[e, add(e, mul(w, o.twig_long))], |_| wide, up, o.twig_col, mat::TWIG, |_| unit(add(w, [0.0, 0.5, 0.0])));
        }
        if let Some(leaves) = o.leaves.filter(|n| *n != 0.0) {
            self.leafy(m, l, r, add(e, mul(way, o.twig_long * 0.35)), o.twig_long * 0.7, leaves);
        }
        if let Some(tips) = o.tips.filter(|n| *n != 0.0) {
            let n = l.half(tips);
            buds(m, l, r, (e, way), n, 0.08, (None, None));
        }
    }
}
pub fn twiggy(seed: f64, o: &Twiggy, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let bark_mat = o.bark_mat.unwrap_or(mat::SMOOTH_BARK);
    let mut foot = [0.0, -0.05, 0.0];
    if let Some(trunk) = o.trunk.filter(|t| *t != 0.0) {
        let pts = path([0.0, -0.2, 0.0], [0.0, trunk, 0.0], 0.0, 5, &mut r, 0.14);
        let thick = o.trunk_r.unwrap_or(0.1);
        limb(&mut m, &pts, (thick, thick * 0.7), if l.mid { 4 } else { 6 }, bark_mat);
        foot = pts[5];
    }
    let forking = Forking { o, bark_mat, centre: [0.0, foot[1] + o.long * 0.7, 0.0] };
    if o.ball {
        foot = [0.0, o.long * 1.6 + o.twig_long * 0.7, 0.0];
    }
    let mut i = 0.0;
    while i < o.stems {
        let a = i * 2.4 + r.next() * 0.5;
        let out = [cos(a), 0.0, sin(a)];
        let lean = if o.ball { acos(1.0 - (2.0 * (i + 0.5)) / o.stems) } else { o.open * (0.7 + 0.6 * r.next()) };
        i += 1.0;
        let way = unit(add(mul(out, sin(lean)), [0.0, cos(lean), 0.0]));
        let long = o.long * (0.8 + 0.4 * r.next());
        forking.grow(&mut m, l, &mut r, Stem { p: foot, way, long, rad: o.thick, d: o.depth });
    }
    m
}

/// A mound of earth: `high` and `wide` at its foot, `lobes` buttresses jutting from its foot and fading up, its top rounded; `spires` smaller ones
/// leaning off its shoulders.
#[derive(Clone, Debug, Default)]
pub struct Mound {
    pub high: f64,
    pub wide: f64,
    pub lobes: f64,
    pub spires: f64,
    pub earth: V3,
}
/// One cone of it: its foot, how high and how wide, its buttresses, how it leans; where its buttresses begin round it.
struct Cone {
    base: V3,
    high: f64,
    wide: f64,
    lobes: f64,
    lean: V3,
    phase: f64,
    rings: i32,
    sides: i32,
}
impl Cone {
    fn pos(&self, i: i32, k: i32) -> V3 {
        let (t, a) = (f64::from(i) / f64::from(self.rings), (f64::from(k) / f64::from(self.sides)) * 2.0 * PI);
        let lobe = 1.0 + 0.38 * power(cos(self.lobes * a + self.phase).max(0.0), 3.0) * power(1.0 - t, 1.5);
        let radius = (self.wide / 2.0) * (power(1.0 - t, 0.85) * (1.0 - 0.15 * t) + 0.05) * lobe * (0.94 + 0.12 * sin(a * 3.0 + f64::from(i)));
        let up = self.high * if t < 1.0 { t } else { 1.0 } - 0.15 * power(1.0 - t, 8.0);
        add(add(self.base, mul(self.lean, self.high * t * t)), [cos(a) * radius, up, sin(a) * radius])
    }
    /// (Smooth: each corner's light from its neighbours round and up, not each face's own.)
    fn nrm(&self, i: i32, k: i32) -> V3 {
        if i >= self.rings {
            return UP;
        }
        let n = unit(cross(sub(self.pos(i + 1, k), self.pos((i - 1).max(0), k)), sub(self.pos(i, k + 1), self.pos(i, k - 1))));
        if dot(n, sub(self.pos(i, k), add(self.base, [0.0, (self.high * f64::from(i)) / f64::from(self.rings), 0.0]))) < 0.0 { mul(n, -1.0) } else { n }
    }
    fn laid(&self, m: &mut Mesh) {
        let top = add(add(self.base, mul(self.lean, self.high)), [0.0, self.high + self.wide * 0.04, 0.0]);
        for i in 0..self.rings {
            for k in 0..self.sides {
                let (a, b, c, d) = (self.pos(i, k), self.pos(i, k + 1), self.pos(i + 1, k + 1), self.pos(i + 1, k));
                let last = i == self.rings - 1;
                let (u0, u1) = (f64::from(k) / f64::from(self.sides), f64::from(k + 1) / f64::from(self.sides));
                m.tri([a, b, if last { top } else { c }], [[u0, a[1]], [u1, b[1]], [u1, c[1]]], UP, mat::EARTH, Some([self.nrm(i, k), self.nrm(i, k + 1), self.nrm(i + 1, k + 1)]), None);
                if !last {
                    m.tri([a, c, d], [[u0, a[1]], [u1, c[1]], [u0, d[1]]], UP, mat::EARTH, Some([self.nrm(i, k), self.nrm(i + 1, k + 1), self.nrm(i + 1, k)]), None);
                }
            }
        }
    }
}
pub fn mound(seed: f64, o: &Mound, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.earth, ..Mesh::default() }, Rng::new(seed));
    let (rings, sides) = if l.mid { (5, 10) } else { (9, 18) };
    Cone { base: [0.0; 3], high: o.high, wide: o.wide, lobes: o.lobes, lean: [0.04, 0.0, 0.02], phase: r.next() * ROUND, rings, sides }.laid(&mut m);
    let mut i = 0.0;
    while i < o.spires {
        let a = i * 2.6 + r.next();
        let out = [cos(a), 0.0, sin(a)];
        let base = [out[0] * o.wide * 0.18, o.high * (0.3 + 0.15 * i), out[2] * o.wide * 0.18];
        Cone { base, high: o.high * (0.45 - 0.1 * i), wide: o.wide * 0.3, lobes: 0.0, lean: mul(out, 0.18), phase: r.next() * ROUND, rings, sides }.laid(&mut m);
        i += 1.0;
    }
    m
}

/// A fallen trunk: `long`, `r` thick at its foot, sunk by a third, a few stubs of boughs, its root plate standing up at its foot (`plate`, its
/// radius; 0: none), its bark mossy on what faces the sky; driftwood: its bark `bark_mat`, its roots `antlers` splayed at its foot.
#[derive(Clone, Debug, Default)]
pub struct Log {
    pub long: f64,
    pub r: f64,
    pub bark: V3,
    pub stubs: f64,
    pub plate: f64,
    pub mossy: bool,
    pub bark_mat: Option<f64>,
    pub antlers: Option<f64>,
}
pub fn log(seed: f64, o: &Log, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.bark, ..Mesh::default() }, Rng::new(seed));
    let its = o.bark_mat.unwrap_or(if o.mossy { mat::LOG } else { mat::OAK_BARK });
    let a = r.next() * ROUND;
    let way = [cos(a), 0.0, sin(a)];
    let side = [-way[2], 0.0, way[0]];
    let pts: Vec<V3> = (0..=6)
        .map(f64::from)
        .map(|i| add(mul(way, (i / 6.0 - 0.5) * o.long), add(mul(side, sin(i * 0.9) * o.long * 0.015), [0.0, o.r * 0.55 * (1.0 - 0.3 * (i / 6.0)), 0.0])))
        .collect();
    limb(&mut m, &pts, (o.r, o.r * 0.6), if l.mid { 6 } else { 9 }, its);
    let mut i = 0.0;
    while i < o.stubs {
        i += 1.0;
        let at = mix(pts[1], pts[6], r.next());
        let b = r.next() * ROUND;
        let out = unit(add(mul(side, cos(b)), [0.0, sin(b).abs() + 0.2, 0.0]));
        let end = add(at, mul(out, o.r * (1.5 + 2.0 * r.next())));
        limb(&mut m, &[at, end], (o.r * 0.32, o.r * 0.2), 4, its);
    }
    let mut i = 0.0;
    while i < o.antlers.unwrap_or(0.0) {
        let b = (i / o.antlers.unwrap_or(1.0)) * ROUND + r.next() * 0.5;
        i += 1.0;
        let out = unit(add(add(mul(side, cos(b)), [0.0, sin(b) * 0.8, 0.0]), mul(way, -0.6)));
        let tip = add(pts[0], mul(out, o.r * (3.0 + 3.0 * r.next())));
        limb(&mut m, &[pts[0], add(mix(pts[0], tip, 0.5), [0.0, o.r * 0.4, 0.0]), [tip[0], tip[1].max(0.02), tip[2]]], (o.r * 0.4, o.r * 0.1), 4, its);
    }
    if o.plate != 0.0 {
        let c = add(pts[0], [0.0, o.plate * 0.55 - o.r * 0.5, 0.0]);
        let rim: Vec<V3> = (0..12)
            .map(|k| {
                let th = (f64::from(k) / 12.0) * 2.0 * PI;
                let radius = o.plate * (0.75 + 0.35 * r.next());
                add(c, add(mul(side, cos(th) * radius), [0.0, sin(th) * radius * 0.8, 0.0]))
            })
            .collect();
        for s in [1.0, -1.0] {
            let mid = add(c, mul(way, s * o.plate * 0.12));
            for k in 0..12 {
                let p = if s > 0.0 { [mid, rim[k], rim[(k + 1) % 12]] } else { [mid, rim[(k + 1) % 12], rim[k]] };
                m.tri(p, [[0.5, 0.0], [0.0, 1.0], [1.0, 1.0]], UP, mat::EARTH, None, Some(add(c, mul(way, -s))));
            }
        }
    }
    m
}

/// Glasswort: `candles` jointed candles of `joints` fat beads each, `high`, from a patch `patch` wide, some branching from a lower joint.
#[derive(Clone, Debug, Default)]
pub struct Beads {
    pub candles: f64,
    pub joints: f64,
    pub high: f64,
    pub r: f64,
    pub patch: f64,
    pub cols: [V3; 2],
}
pub fn beads(seed: f64, o: &Beads, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.cols[1], ..Mesh::default() }, Rng::new(seed));
    let sides = if l.mid { 3 } else { 4 };
    let candle = |m: &mut Mesh, l: &mut Level, r: &mut Rng, foot: V3, high: f64, joints: f64, radius: f64| {
        let mut profile: Vec<[f64; 2]> = Vec::new();
        let mut j = 0.0;
        while j < joints {
            let (y0, y1) = ((j / joints) * high, ((j + 1.0) / joints) * high);
            profile.push([radius * 0.7, y0]);
            profile.push([radius * 1.15, y0 + (y1 - y0) * 0.5]);
            j += 1.0;
        }
        profile.push([radius * 0.55, high]);
        profile.push([0.001, high + radius * 0.5]);
        let its = l.own(mat::BEAD);
        let col = mix(o.cols[1], o.cols[0], r.next());
        turned(m, foot, &profile, sides, col, its, (0.0, 1.0));
    };
    let mut i = 0.0;
    while i < o.candles {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * (o.patch / 2.0);
        let foot = [cos(a) * d, -0.01, sin(a) * d];
        let high = o.high * (0.6 + 0.4 * r.next());
        let radius = o.r * (0.85 + 0.3 * r.next());
        candle(&mut m, l, &mut r, foot, high, o.joints, radius);
        // (A shorter one close beside it, from the same foot: a candlestick. Asked of a draw before it, and of one more after, as today's loop has it.)
        let mut b = 0.0;
        loop {
            let may = if r.next() < 0.6 { 1.0 } else { 0.0 };
            if !(b < may && !l.mid) {
                break;
            }
            let c = r.next() * ROUND;
            let its = high * (0.55 + 0.25 * r.next());
            candle(&mut m, l, &mut r, add(foot, [cos(c) * radius * 2.2, 0.0, sin(c) * radius * 2.2]), its, (o.joints - 1.0).max(2.0), radius * 0.85);
            b += 1.0;
        }
    }
    m
}

/// Bracken: `fronds` fronds over a patch `patch` wide, each by itself from the ground: a stalk `high`, then its blade bent level at the top, `wings`
/// pairs of feathered wings held level, each smaller than the last.
#[derive(Clone, Debug, Default)]
pub struct Bracken {
    pub fronds: f64,
    pub high: f64,
    pub wide: f64,
    pub wings: f64,
    pub patch: f64,
    pub cols: [V3; 2],
}
pub fn bracken(seed: f64, o: &Bracken, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.cols[1], ..Mesh::default() }, Rng::new(seed));
    let mut i = 0.0;
    while i < l.half(o.fronds) {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * (o.patch / 2.0);
        let foot = [cos(a) * d, -0.01, sin(a) * d];
        let b = r.next() * ROUND;
        let way = [cos(b), 0.0, sin(b)];
        let side = [-way[2], 0.0, way[0]];
        let high = o.high * (0.75 + 0.35 * r.next());
        let wide = o.wide * (0.75 + 0.35 * r.next());
        let top = add(foot, add(mul(way, high * 0.12), [0.0, high, 0.0]));
        limb(&mut m, &[foot, add(foot, [0.0, high * 0.6, 0.0]), top], (0.006, 0.004), 3, mat::SMOOTH_BARK);
        let col = mix(o.cols[1], o.cols[0], r.next());
        let k = l.loose();
        let wings = l.half(o.wings);
        let mut j = 0.0;
        while j < wings {
            let f = j / wings;
            j += 1.0;
            let at = add(top, add(mul(way, wide * 0.55 * f), [0.0, -0.04 * f, 0.0]));
            for s in [-1.0, 1.0] {
                let tip = add(at, add(mul(side, s * wide * 0.5 * (1.0 - 0.8 * f)), mul(way, wide * 0.12)));
                card(&mut m, &[at, tip], |_| wide * 0.09 * (1.0 - 0.6 * f), UP, col, mat::FERN + k, |_| UP);
            }
        }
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

/// Stalks: `stalks` upright stems `high` over a patch `patch` wide, `leaves` blades up each on alternate sides (`leaf_long`), or `blades` long ones
/// from the foot; on each `every`-th a head; `club`, a cattail's; `mop`, a papyrus's burst of threads on each.
#[derive(Clone, Debug, Default)]
pub struct Stalks {
    pub stalks: f64,
    pub high: f64,
    pub patch: f64,
    pub leaves: f64,
    pub leaf_long: f64,
    pub blades: Option<f64>,
    pub every: Option<f64>,
    pub head: Option<f64>,
    pub head_long: Option<f64>,
    pub head_wide: Option<f64>,
    pub club: Option<V3>,
    pub mop: Option<f64>,
    pub cols: [V3; 2],
    pub straw: Option<V3>,
}
pub fn stalks(seed: f64, o: &Stalks, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (Mesh { bark: o.straw.unwrap_or(o.cols[1]), ..Mesh::default() }, Rng::new(seed));
    let n = l.half(o.stalks);
    let mut i = 0.0;
    while i < n {
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * (o.patch / 2.0);
        let foot = [cos(a) * d, -0.02, sin(a) * d];
        let high = o.high * (0.75 + 0.3 * r.next());
        let lean = 0.08 * r.next();
        let b = r.next() * ROUND;
        let top = add(foot, [cos(b) * lean * high, high, sin(b) * lean * high]);
        limb(&mut m, &[foot, mix(foot, top, 0.5), top], (0.006 + o.high * 0.0015, 0.004), 3, mat::SMOOTH_BARK);
        let mut k = 0.0;
        while k < l.half(o.leaves) {
            let at = mix(foot, top, 0.12 + (0.7 * k) / o.leaves.max(1.0));
            let c = b + k * PI + (r.next() - 0.5) * 0.5;
            k += 1.0;
            let way = unit([cos(c), 0.5, sin(c)]);
            let tip = add(add(at, mul(way, o.leaf_long * 0.6)), [0.0, -o.leaf_long * 0.25, 0.0]);
            let col = mix(o.cols[1], o.cols[0], r.next());
            let its = l.own(mat::BLADE);
            let pts = [at, add(mix(at, tip, 0.5), [0.0, o.leaf_long * 0.08, 0.0]), tip];
            card(&mut m, &pts, |u| 0.025 * (1.0 - 0.5 * u), unit(add(UP, mul(way, -0.5))), col, its, |_| unit(add(way, UP)));
        }
        let bears = i % o.every.unwrap_or(1.0) == 0.0;
        if o.head.is_some_and(|h| h != 0.0) && bears {
            let heads = if l.mid { 1.0 } else { 2.0 };
            buds(&mut m, l, &mut r, (top, UP), heads, o.head_long.unwrap_or(0.25), (o.head, o.head_wide));
        }
        // (A cattail's club, turned round, a bare point over it.)
        if let Some(club) = o.club.filter(|_| bears) {
            let long = o.head_long.unwrap_or(0.2);
            let profile = [[0.004, 0.0], [0.015, long * 0.05], [0.016, long * 0.5], [0.015, long * 0.95], [0.003, long], [0.002, long * 1.4]];
            turned(&mut m, top, &profile, if l.mid { 4 } else { 6 }, club, mat::SMOOTH_BARK, (0.0, 1.0));
        }
        if let Some(mop) = o.mop.filter(|n| *n != 0.0) {
            let threads = Rosette { n: l.half(mop), up: 0.9, low: -0.4, bend: 0.5, long: 0.28, wide: 0.02, segs: 2.0, mat: mat::BLADE, cols: o.cols, ..Rosette::default() };
            rosette(&mut m, l, &mut r, top, &threads);
        }
        i += 1.0;
    }
    let mut i = 0.0;
    while i < l.half(o.blades.unwrap_or(0.0)) {
        i += 1.0;
        let a = r.next() * ROUND;
        let d = sqrt(r.next()) * (o.patch / 2.0);
        let foot = [cos(a) * d, -0.02, sin(a) * d];
        let c = r.next() * ROUND;
        let out = [cos(c), 0.0, sin(c)];
        let long = o.high * (0.7 + 0.35 * r.next());
        let pts = [foot, add(foot, add(mul(out, long * 0.08), [0.0, long * 0.5, 0.0])), add(foot, add(mul(out, long * 0.3), [0.0, long * 0.85, 0.0]))];
        let col = mix(o.cols[1], o.cols[0], r.next());
        let its = l.own(mat::BLADE);
        card(&mut m, &pts, |u| 0.03 * (1.0 - 0.5 * u), unit(add(out, [0.0, 0.3, 0.0])), col, its, |_| unit(add(out, UP)));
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
