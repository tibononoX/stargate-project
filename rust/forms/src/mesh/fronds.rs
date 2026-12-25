// The leaves of trees that bear them in tufts: fronds, each a curve of its own with its leaflets hanging in two rows (a palm's feather, a tree fern's lace),
// fans on stalks, swords (a dragon tree's). Real surfaces, not pictures of a tuft: few of them, big, seen one by one.
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, power, sin};

use super::{Level, Mesh, mat};
use crate::builds::{Frond, FrondMake};
use crate::grow::aged::whole;
use crate::grow::{ROUND, Skeleton, V3, add, aside, cross, mul, sub, unit};
use crate::place::lerp;

const GOLDEN: f64 = 2.39996;
const DEAD: V3 = [0.37, 0.27, 0.16];
/// How far out its leaflets reach along a frond (its stalk bare first), a share of the longest.
fn reach_at(u: f64, lace: bool) -> f64 {
    if u < 0.1 {
        return 0.0;
    }
    let (rise, full) = if lace { (0.8, 0.75) } else { (0.62, 0.55) };
    power(sin(PI * 1f64.min(power((u - 0.1) / 0.9, rise))), full) * if lace { 1.0 - 0.25 * u } else { 1.0 }
}
type Way<'a> = &'a dyn Fn(f64) -> V3;
/// One leaf of a tuft: where it leaves, its line, how long and how wide, m; its colour and its material; whether for the middle level.
struct Blade<'a> {
    foot: V3,
    way: Way<'a>,
    long: f64,
    wide: f64,
    col: V3,
    mat: f64,
    mid: bool,
}

/// A stalk: three sides, the frond's own green, paler.
fn stalk(m: &mut Mesh, pts: &[V3], thick: f64, col: V3, mat: f64) {
    let pale = add(mul(col, 0.9), [0.05, 0.045, 0.015]);
    let last = pts.len() - 1;
    let rings: Vec<[(V3, V3); 3]> = (0..pts.len())
        .map(|i| {
            let w = unit(sub(pts[(i + 1).min(last)], pts[i.saturating_sub(1)]));
            let u = aside(w, 0.95);
            let v = cross(w, u);
            let rr = thick * (1.0 - (0.85 * i as f64) / last as f64);
            std::array::from_fn(|k| {
                let n = add(mul(u, cos(k as f64 * 2.094)), mul(v, sin(k as f64 * 2.094)));
                (add(pts[i], mul(n, rr)), n)
            })
        })
        .collect();
    for i in 1..rings.len() {
        for k in 0..3 {
            let [a, b, c, d] = [rings[i - 1][k], rings[i - 1][(k + 1) % 3], rings[i][(k + 1) % 3], rings[i][k]];
            m.quad([a.0, b.0, c.0, d.0], [[0.5, 0.0]; 4], pale, mat, [a.1, b.1, c.1, d.1]);
        }
    }
}

struct Frame {
    up: V3,
    s: V3,
    sides: [Vec<V3>; 2],
}
fn feather(m: &mut Mesh, &Blade { foot, way, long, wide, col, mat, mid }: &Blade, droop: f64, lace: bool) {
    let n = if mid {
        4
    } else if lace {
        6
    } else {
        7
    };
    let (rows, parts) = (if mid { 1 } else { 2 }, n as f64);
    let mut line = vec![foot];
    for i in 1..=n {
        line.push(add(line[i - 1], mul(way((i as f64 - 0.5) / parts), long / parts)));
    }
    let frames: Vec<Frame> = (0..=n)
        .map(|i| {
            let w = way(i as f64 / parts);
            let s = aside(w, 0.98);
            let up = cross(s, w);
            let far = wide * 0.02f64.max(reach_at(i as f64 / parts, lace));
            // (Each row from its rib out, forwards and down, the outer one hanging more.)
            let edge = |side: f64| {
                let mut at = vec![line[i]];
                for k in 0..rows {
                    let d = droop
                        * if rows == 1 {
                            0.85
                        } else if k > 0 {
                            1.35
                        } else {
                            0.45
                        };
                    let o = add(add(mul(s, side * cos(d)), mul(up, -sin(d))), mul(w, if lace { 0.12 } else { 0.42 }));
                    at.push(add(at[k], mul(unit(o), far / rows as f64)));
                }
                at
            };
            Frame { up: if up[1] < 0.0 { mul(up, -1.0) } else { up }, s, sides: [edge(-1.0), edge(1.0)] }
        })
        .collect();
    for i in 0..n {
        for side in 0..2 {
            for k in 0..rows {
                let (f, g) = (&frames[i], &frames[i + 1]);
                let look = |x: &Frame, q: f64| unit(add(add(mul(x.up, 0.9), mul(x.s, if side == 1 { 0.5 } else { -0.5 } * q)), [0.0, 0.35, 0.0]));
                let [a, b, c, d] = [f.sides[side][k], f.sides[side][k + 1], g.sides[side][k + 1], g.sides[side][k]];
                let (u0, u1, v0, v1) = (i as f64 / parts, (i + 1) as f64 / parts, k as f64 / rows as f64, (k + 1) as f64 / rows as f64);
                m.quad(
                    [a, b, c, d],
                    [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
                    mul(col, if k > 0 { 0.96 } else { 1.04 }),
                    mat,
                    [look(f, v0), look(f, v1), look(g, v1), look(g, v0)],
                );
            }
        }
    }
    if !mid {
        let pts = [0, (0.3 * parts) as usize, (0.6 * parts) as usize, n - 1].map(|i| line[i]);
        stalk(m, &pts, 0.008f64.max(0.0065 * long), col, mat);
    }
}

fn fan(m: &mut Mesh, &Blade { foot, way, long, wide, col, mat, mid }: &Blade, droop: f64, r: &mut Stream) {
    let middle = add(foot, mul(way(0.2), 0.5 * long));
    let hand = add(middle, mul(way(0.7), 0.5 * long));
    let w = way(1.0);
    let s = aside(w, 0.98);
    let up0 = cross(s, w);
    let up = if up0[1] < 0.0 { mul(up0, -1.0) } else { up0 };
    stalk(m, &[foot, middle, hand], 0.007f64.max(0.011 * long), col, mat);
    // A disc open towards its stalk, a little folded, its points drooping.
    let (n, open, fold) = (if mid { 6.0 } else { 12.0 }, 2.35, 0.14 + 0.12 * r.share());
    let at = |i: f64, q: f64| {
        let a = lerp(-open, open, i / n);
        let flat = add(mul(w, cos(a)), mul(s, sin(a)));
        add(hand, add(mul(flat, wide * q * (1.0 - 0.12 * cos(a))), mul(up, wide * (fold * sin(a).abs() * q - droop * 0.55 * power(q, 3.0)))))
    };
    let look = |i: f64| unit(add(add(up, mul(s, 0.5 * sin(lerp(-open, open, i / n)))), [0.0, 0.3, 0.0]));
    let steps: &[f64] = if mid { &[0.0, 1.0] } else { &[0.0, 0.55, 1.0] };
    let mut i = 0.0;
    while i < n {
        for k in steps.windows(2) {
            let (p, q) = (k[0], k[1]);
            m.quad(
                [at(i, p), at(i, q), at(i + 1.0, q), at(i + 1.0, p)],
                [[i / n, p], [i / n, q], [(i + 1.0) / n, q], [(i + 1.0) / n, p]],
                col,
                mat,
                [look(i), look(i), look(i + 1.0), look(i + 1.0)],
            );
        }
        i += 1.0;
    }
}

fn sword(m: &mut Mesh, &Blade { foot, way, long, wide, col, mat, mid }: &Blade) {
    let n = if mid { 2 } else { 3 };
    let parts = n as f64;
    let mut line = vec![foot];
    for i in 1..=n {
        line.push(add(line[i - 1], mul(way((i as f64 - 0.5) / parts), long / parts)));
    }
    let s = aside(way(0.0), 0.98);
    let up = |i: usize| {
        let u = cross(s, way(i as f64 / parts));
        unit(add(if u[1] < 0.0 { mul(u, -1.0) } else { u }, [0.0, 0.3, 0.0]))
    };
    let w = |i: usize| if mid { [0.75, 0.95, 0.0][i] * 0.5 * wide } else { 0.5 * wide * [0.5, 0.95, 0.7, 0.0][i] };
    for i in 0..n - 1 {
        let [a, b, c, d] = [add(line[i], mul(s, -w(i))), add(line[i], mul(s, w(i))), add(line[i + 1], mul(s, w(i + 1))), add(line[i + 1], mul(s, -w(i + 1)))];
        let (u0, u1) = (i as f64 / parts, (i + 1) as f64 / parts);
        m.quad([a, b, c, d], [[u0, -1.0], [u0, 1.0], [u1, 1.0], [u1, -1.0]], col, mat, [up(i), up(i), up(i + 1), up(i + 1)]);
    }
    let l = n - 1;
    let u = l as f64 / parts;
    m.tri([add(line[l], mul(s, -w(l))), add(line[l], mul(s, w(l))), line[n]], [[u, -1.0], [u, 1.0], [1.0, 0.0]], col, mat, [up(l), up(l), up(n)]);
}

/// Every tuft's leaves, within the triangles left; `cols` its two tones.
pub(crate) fn fronds(m: &mut Mesh, t: &Skeleton, f: &Frond, cols: &[V3; 2], seed: f64, level: &mut Level, limit: f64) {
    let heads: Vec<usize> = (0..t.joints.len()).filter(|i| t.joints[*i].head != 0.0 && !t.joints[*i].bare).collect();
    let mut r = Stream::new(whole(seed), 45);
    if heads.is_empty() {
        return;
    }
    let mid = level.mid;
    let each = match (f.make, mid) {
        (FrondMake::Feather | FrondMake::Lace, true) => 16.0,
        (FrondMake::Feather, false) => 80.0,
        (FrondMake::Lace, false) => 72.0,
        (FrondMake::Fan, true) => 18.0,
        (FrondMake::Fan, false) => 60.0,
        (FrondMake::Sword, true) => 3.0,
        (FrondMake::Sword, false) => 5.0,
    };
    let room = ((limit - m.triangles()) / heads.len() as f64 / each).floor();
    let share = 1f64.min(room / (f.many + f.skirt));
    // (Fewer, each broader, where there is no room for all: far off, where a blade is no more told apart, as broad as its crown needs to stay as thick.)
    let (many, skirt, broad) = (3f64.max((f.many * share).floor()), (f.skirt * share).floor(), if level.far { 3.2f64.min(1.0 / share) } else { 1.8f64.min(1.0 / share.sqrt()) });
    for h in heads {
        let j = &t.joints[h];
        let up = if j.parent >= 0 { unit(sub(j.p, t.joints[j.parent as usize].p)) } else { [0.0, 1.0, 0.0] };
        let e1 = aside(up, 0.95);
        let e2 = cross(up, e1);
        let (a0, size) = (r.share() * ROUND, j.head);
        let mut k = 0.0;
        while k < many + skirt {
            let dead = k >= many;
            let q = if dead { 1.0 } else { (k + 0.5) / many };
            let a = a0 + k * GOLDEN + 0.3 * (r.share() - 0.5);
            let out = add(mul(e1, cos(a)), mul(e2, sin(a)));
            let lift = if dead { -1.05 - 0.4 * r.share() } else { lerp(f.up, f.low, power(q, 0.9)) + 0.14 * (r.share() - 0.5) };
            let long = f.long * size * if dead { 0.75 } else { 0.86 + 0.28 * r.share() } * if q < 0.12 { 0.7 } else { 1.0 };
            let tone = 0.35 * q + 0.65 * r.share();
            let col = if dead { mul(DEAD, 0.8 + 0.4 * r.share()) } else { add(mul(cols[0], 1.0 - tone), mul(cols[1], tone)) };
            let mat = level.own_leaf(mat::PLUME);
            let down = if dead { -0.12 * f.long * ((k - many) / 1f64.max(skirt)) * (1.0 + r.share()) } else { 0.04 * (1.0 - q) };
            let foot = add(j.p, add(mul(out, 0.7 * j.r), mul(up, down)));
            // Its line: from its lift, arching over by its own weight.
            let way = |u: f64| {
                let e = (-1.5f64).max(lift - if dead { 0.15 } else { f.arch } * power(u, 1.25) * (0.55 + 0.45 * cos(lift)));
                unit(add(mul(out, cos(e)), mul(up, sin(e))))
            };
            let blade = |wide: f64| Blade { foot, way: &way, long, wide, col, mat, mid };
            match f.make {
                FrondMake::Sword => sword(m, &blade(f.wide * long * broad)),
                FrondMake::Fan => fan(m, &blade(f.wide * f.long * size * broad), f.droop, &mut r),
                _ => feather(m, &blade(f.wide * long * if dead { 0.55 } else { broad }), if dead { 1.25 } else { f.droop }, f.make == FrondMake::Lace),
            }
            k += 1.0;
        }
    }
}
