//! What the makers share: a limb along points, a curved path, a card along a curve, a clump of leaf cards, buds, a rosette of leaves, a shape turned
//! round an upright axis.
use core::f64::consts::PI;

use base::sums::{cos, length, round, sin};

use super::{BARK, Level, Mesh, Rng, Uv, V3, add, cross, dot, mat, mix, mul, sub, unit};

/// The way wood runs, as a corner's colour carries it: any two pointing the same way round (ways, not directions).
fn way_of(d: V3) -> V3 {
    let w = unit(d);
    if dot(w, [0.2, 1.0, 0.1]) < 0.0 { mul(w, -1.0) } else { w }
}
/// A trunk or limb along points, tapering from `r0` to `r1`; u round it, v metres along; its colour the way it runs.
pub fn limb(m: &mut Mesh, pts: &[V3], (r0, r1): (f64, f64), sides: u32, mat: f64) {
    let (mut along, last) = (0.0, pts.len() - 1);
    let mut prev: Option<(Vec<V3>, f64)> = None;
    for i in 0..pts.len() {
        let t = i as f64 / last as f64;
        let way = unit(sub(pts[(i + 1).min(last)], pts[i.saturating_sub(1)]));
        let u = unit(cross(way, if way[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let w = cross(way, u);
        let r = r0 + (r1 - r0) * t;
        if i > 0 {
            along += length(sub(pts[i], pts[i - 1]));
        }
        let ring: Vec<V3> = (0..=sides)
            .map(|k| {
                let a = (f64::from(k) / f64::from(sides)) * 2.0 * PI;
                // (No wobble asked of any of them: its radius as it is.)
                let rr = r * (1.0 + 0.0 * (sin(a * 3.0 + i as f64 * 1.7) * 0.5));
                add(pts[i], add(mul(u, cos(a) * rr), mul(w, sin(a) * rr)))
            })
            .collect();
        if let Some((before, v)) = &prev {
            for k in 0..sides as usize {
                let n = |p: V3, c: V3| unit(sub(p, c));
                let (a, b, c, d) = (before[k], before[k + 1], ring[k + 1], ring[k]);
                let (cp, cc) = (pts[i - 1], pts[i]);
                let (u0, u1) = (k as f64 / f64::from(sides), (k + 1) as f64 / f64::from(sides));
                m.quad([a, b, c, d], [[u0, *v], [u1, *v], [u1, along], [u0, along]], way_of(sub(cc, cp)), mat, Some([n(a, cp), n(b, cp), n(c, cc), n(d, cc)]));
            }
        }
        prev = Some((ring, along));
    }
}

/// A curved path from a to b, sagging or rising by `bend`, with a little wander.
pub fn path(a: V3, b: V3, bend: f64, n: u32, r: &mut Rng, wander: f64) -> Vec<V3> {
    (0..=n)
        .map(|i| {
            let t = f64::from(i) / f64::from(n);
            let p = mix(a, b, t);
            let x = (r.next() - 0.5) * wander * sin(PI * t);
            let y = bend * sin(PI * t) + (r.next() - 0.5) * wander * sin(PI * t);
            let z = (r.next() - 0.5) * wander * sin(PI * t);
            add(p, [x, y, z])
        })
        .collect()
}

/// A card along a curve: u 0..1 along it, v -1..1 across; facing `up` round the curve. `look` the normals it is lit by.
pub fn card(m: &mut Mesh, pts: &[V3], width: impl Fn(f64) -> f64, up: V3, col: V3, mat: f64, look: impl Fn(V3) -> V3) {
    let n = pts.len() - 1;
    let edges: Vec<[V3; 2]> = (0..=n)
        .map(|i| {
            let way = unit(sub(pts[(i + 1).min(n)], pts[i.saturating_sub(1)]));
            let side = unit(cross(way, up));
            let w = width(i as f64 / n as f64);
            [add(pts[i], mul(side, -w)), add(pts[i], mul(side, w))]
        })
        .collect();
    for i in 0..n {
        let ([a, b], [c, d]) = (edges[i], edges[i + 1]);
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        m.quad([a, b, d, c], [[t0, -1.0], [t0, 1.0], [t1, 1.0], [t1, -1.0]], col, mat, Some([look(a), look(b), look(d), look(c)]));
    }
}

/// How much bigger a leaf is than it was first made, and bigger still at the middle level.
const LEAF_GROW: f64 = 1.18;
const MID_GROW: f64 = 1.5;
/// A clump's numbers: its middle, its three half-axes' lengths (along x, y, z), its crown's middle; how many cards, how long, how wide; their two
/// colours and their material; how they hang; bare twigs under them, and their colour.
pub struct Clump {
    pub at: V3,
    pub size: V3,
    pub crown: V3,
    pub cards: f64,
    pub long: f64,
    pub wide: f64,
    pub cols: [V3; 2],
    pub mat: f64,
    pub down: f64,
    pub twigs: f64,
    pub twig_col: Option<V3>,
}
/// A clump: an ellipsoid covered in cards; lit as a volume of its own, a little as the whole crown is.
pub fn clump(m: &mut Mesh, l: &mut Level, r: &mut Rng, o: &Clump) {
    let (at, size) = (o.at, o.size);
    let place = |d: V3| add(at, [d[0] * size[0], d[1] * size[1], d[2] * size[2]]);
    let look = |p: V3| unit(add(add(mul(unit(sub(p, at)), 0.8), mul(unit(sub(p, o.crown)), 0.3)), [0.0, 0.12, 0.0]));
    let mut i = 0u32;
    while f64::from(i) < o.cards {
        let inner = f64::from(i) < o.cards * 0.3;
        // (More on top and outside than underneath.)
        let d = unit([r.next() * 2.0 - 1.0, r.next() * 2.0 - 1.0 + 0.35, r.next() * 2.0 - 1.0]);
        let p = place(mul(d, if inner { 0.55 } else { 0.78 + 0.25 * r.next() }));
        let out = unit(sub(p, at));
        let tangent = unit(cross(out, unit([r.next() - 0.5, r.next() - 0.5, r.next() - 0.5])));
        let way = unit(add(add(mul(tangent, 0.8), mul(out, 0.55)), add([0.0, -o.down, 0.0], [0.0; 3])));
        let long = o.long * (0.8 + 0.4 * r.next()) * if inner { 1.2 } else { 1.0 };
        let a = add(p, mul(way, -long * 0.35));
        let col = mul(mix(o.cols[1], o.cols[0], r.next()), if inner { 0.7 } else { 0.95 + 0.12 * r.next() });
        let face = unit(add(out, [0.0, 0.6, 0.0]));
        // (One flat quad a leaf; the random draws of the bent one kept, so the crown is the same.)
        for _ in 0..9 {
            r.next();
        }
        let nth = i % 10;
        i += 1;
        // (Three in ten left out, the rest a little bigger. The middle level: three in ten of them, bigger still.)
        if nth == 2 || nth == 5 || nth == 8 || (l.mid && nth != 0 && nth != 4 && nth != 7) {
            continue;
        }
        let grow = LEAF_GROW * if l.mid { MID_GROW } else { 1.0 };
        let big = path(a, add(a, mul(way, long * grow)), 0.0, 1, &mut Rng::new(0.0), 0.0);
        let mat = l.own(o.mat);
        card(m, &big, |_| o.wide * long * grow, face, col, mat, look);
    }
    if o.twigs == 0.0 {
        return;
    }
    // Its twigs: bare in winter, seen through its gaps the rest of the year. A stream of their own: its leaves stay where they were.
    let mut t = Rng::new(((at[0] * 73.1 + at[1] * 31.7 + at[2] * 57.3) * 1000.0).floor());
    let mut i = 0u32;
    while f64::from(i) < l.half(o.twigs) {
        i += 1;
        let d = unit([t.next() * 2.0 - 1.0, t.next() * 2.0 - 1.0 + 0.45, t.next() * 2.0 - 1.0]);
        let a0 = place(mul(d, 0.1));
        let a1 = place(mul(d, 0.8 + 0.25 * t.next()));
        let long = length(sub(a1, a0));
        let up = unit(cross(sub(a1, a0), unit([t.next() - 0.5, t.next() - 0.5, t.next() - 0.5])));
        card(m, &[a0, a1], |_| long * if l.mid { 0.42 } else { 0.34 }, up, o.twig_col.unwrap_or(BARK), mat::TWIG, |_| d);
    }
}

/// Buds: `n` small cards round a point, leaning out from `up`, `long` each: flowers or fruit when the year says, else nothing.
/// (`head`: their material and how wide they are for their length, where they are not plain buds.)
pub fn buds(m: &mut Mesh, l: &mut Level, r: &mut Rng, (at, up): (V3, V3), n: f64, long: f64, head: (Option<f64>, Option<f64>)) {
    let (mat, wide) = (head.0.unwrap_or(mat::BUD), head.1.unwrap_or(0.45));
    let mut i = 0u32;
    while f64::from(i) < n {
        let a = f64::from(i) * 2.4 + r.next() * 0.5;
        i += 1;
        let side = unit(cross(up, if up[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
        let way = unit(add(up, mul(add(mul(side, cos(a)), mul(cross(up, side), sin(a))), 0.7)));
        let face = unit(cross(way, side));
        let its = l.own(mat);
        card(m, &[at, add(at, mul(way, long))], |_| long * wide, face, [1.0; 3], its, |_| way);
    }
}

/// Leaves or fronds round a point: `n` of them, along an arc from `up` (radians over the level: the youngest) to `low` (the oldest), each bending
/// down by `bend` along its length; `stalk`, a share of each a bare stalk, `thick` its width; `hang`: the blade drooping from the stalk's end.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rosette {
    pub n: f64,
    pub up: f64,
    pub low: f64,
    pub bend: f64,
    pub long: f64,
    pub wide: f64,
    pub segs: f64,
    pub mat: f64,
    pub cols: [V3; 2],
    pub stalk: Option<f64>,
    pub thick: Option<f64>,
    pub stiff: bool,
    pub hang: Option<f64>,
}
pub fn rosette(m: &mut Mesh, l: &mut Level, r: &mut Rng, at: V3, o: &Rosette) {
    let segs = if l.mid { (o.segs / 2.0).ceil().max(2.0) } else { o.segs } as usize;
    let mut i = 0u32;
    while f64::from(i) < o.n {
        let t = f64::from(i) / (o.n - 1.0).max(1.0);
        let az = f64::from(i) * 2.4 + r.next() * 0.3;
        let long = o.long * (0.85 + 0.3 * r.next());
        i += 1;
        let mut e = o.up + (o.low - o.up) * t + (r.next() - 0.5) * 0.12;
        let e0 = e;
        let out = [cos(az), 0.0, sin(az)];
        let mut pts: Vec<V3> = Vec::new();
        let mut p = at;
        for _ in 0..=segs {
            pts.push(p);
            e -= o.bend / segs as f64;
            p = add(p, mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), long / segs as f64));
        }
        let col = mix(o.cols[1], o.cols[0], r.next());
        let tilt = (r.next() - 0.5) * 0.5;
        let face = if o.stiff { unit(add(mul(out, -sin(e0)), [0.0, cos(e0), 0.0])) } else { unit(add([0.0, 1.0, 0.0], mul([-out[2], 0.0, out[0]], tilt))) };
        let look = |_: V3| unit(add(mul(out, 0.5), [0.0, 1.2, 0.0]));
        let mat = l.own(o.mat);
        match o.stalk {
            Some(stalk) if stalk != 0.0 => {
                let s = (round(segs as f64 * stalk).max(1.0)) as usize;
                let thick = o.thick.unwrap_or(0.03);
                limb(m, &pts[..=s], (thick, thick * 0.6), 3, mat::SMOOTH_BARK);
                let blade: Vec<V3> = match o.hang {
                    Some(hang) if hang != 0.0 => vec![pts[s], add(pts[s], mul(unit(add(mul(out, 1.0 - hang), [0.0, -hang, 0.0])), length(sub(pts[segs], pts[s]))))],
                    _ => pts[s..].to_vec(),
                };
                card(m, &blade, |_| o.wide, unit(add(out, [0.0, 0.9, 0.0])), col, mat, look);
            }
            _ => card(m, &pts, |u| o.wide * (0.35 + 2.5 * u).min(1.0), face, col, mat, look),
        }
    }
}

/// A shape turned round an upright axis through `at`: `profile` [radius, height] from its foot to its top, `sides` round; lumpy by `lump` (0:
/// smooth); its normals from the profile; uv: u round it, v metres up.
pub fn turned(m: &mut Mesh, at: V3, profile: &[[f64; 2]], sides: u32, col: V3, mat: f64, (lump, seed): (f64, f64)) {
    let bump = |i: usize, k: u32| 1.0 + lump * (sin(f64::from(k) * 2.39 + seed * 1.7 + i as f64 * 1.31) * 0.6 + sin(f64::from(k) * 5.1 + seed * 3.1 - i as f64 * 2.2) * 0.4);
    let ring = |i: usize| -> Vec<(V3, V3, Uv)> {
        let [radius, y] = profile[i];
        let ([pr, py], [nr, ny]) = (profile[i.saturating_sub(1)], profile[(i + 1).min(profile.len() - 1)]);
        let (tr, ty) = (nr - pr, ny - py);
        let len = match length([tr, ty]) {
            0.0 => 1.0,
            l => l,
        };
        (0..=sides)
            .map(|k| {
                let a = (f64::from(k) / f64::from(sides)) * 2.0 * PI;
                let rr = radius * bump(i, k % sides);
                let p = add(at, [cos(a) * rr, y, sin(a) * rr]);
                let n = unit([(cos(a) * ty) / len, -tr / len, (sin(a) * ty) / len]);
                (p, n, [f64::from(k) / f64::from(sides), y])
            })
            .collect()
    };
    let mut prev = ring(0);
    for i in 1..profile.len() {
        let next = ring(i);
        for k in 0..sides as usize {
            let (a, b, c, d) = (prev[k], prev[k + 1], next[k + 1], next[k]);
            m.quad([a.0, d.0, c.0, b.0], [a.2, d.2, c.2, b.2], col, mat, Some([a.1, d.1, c.1, b.1]));
        }
        prev = next;
    }
}
