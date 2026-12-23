//! The shapes of what is left (`super`), each laid as skins of rings: a stump's trunk, its torn or hollow top, its roots; a drifted trunk, its boughs'
//! stubs, its butt's roots; a mound of torn earth and its pit; six ways of building with mud. Told in a corner's colour: how much of its bark is left
//! there (wood), how dark and damp it is (earth); its own share; how much moss or litter lies on it. Its uv: how far round; metres along.
use core::f64::consts::{PI, TAU};

use base::stream::Stream;
use base::sums::{cos, exp, length, power, sin, smooth, sqrt};

use super::super::cacti::side_of;
use super::super::{Level, Mesh, Uv, V3, add, cross, dot, mul, sub, unit};
use super::{Nest, Remains, at_level, round_};
use crate::mesh::mat::{LEFT_EARTH, LEFT_WOOD};
use crate::place::{clamp, lerp};

/// A skin over rings of as many corners each, their last their first: lit by the way it lies, out from a ring that goes round as x to z does.
fn skin(m: &mut Mesh, rows: &[Vec<V3>], mat: f64, told: impl Fn(usize, usize) -> (V3, Uv)) {
    let (many, round) = (rows.len(), rows[0].len() - 1);
    let normal = |i: usize, k: usize| -> V3 {
        let du = sub(rows[i][(k + 1) % round], rows[i][(k + round - 1) % round]);
        // (A ring drawn to a point has no way round: the next one's.)
        let du = if length(du) > 1e-6 { du } else { sub(rows[if i > 0 { i - 1 } else { 1 }][(k + 1) % round], rows[if i > 0 { i - 1 } else { 1 }][(k + round - 1) % round]) };
        let dv = sub(rows[(i + 1).min(many - 1)][k], rows[i.saturating_sub(1)][k]);
        unit(cross(dv, du))
    };
    for i in 0..many - 1 {
        for k in 0..round {
            let at = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
            let p = at.map(|(i, k)| rows[i][k]);
            let n = at.map(|(i, k)| normal(i, k));
            let t = at.map(|(i, k)| told(i, k));
            for c in [[0, 2, 1], [0, 3, 2]] {
                if length(cross(sub(p[c[1]], p[c[0]]), sub(p[c[2]], p[c[0]]))) < 1e-10 {
                    continue;
                }
                for j in c {
                    m.out.extend(p[j]);
                    m.out.extend(n[j]);
                    m.out.extend(t[j].0);
                    m.out.push(mat);
                    m.out.extend(t[j].1);
                }
            }
        }
    }
}
/// Rings round a line of points, each its radius, closed at its last by a point; lumps on them by `lump` (which ring, the angle).
fn along(pts: &[V3], r: impl Fn(f64) -> f64, sides: u32, lump: impl Fn(usize, f64) -> f64) -> Vec<Vec<V3>> {
    let last = pts.len() - 1;
    let mut side = side_of(unit(sub(pts[1], pts[0])));
    let mut rows: Vec<Vec<V3>> = (0..=last)
        .map(|i| {
            let way = unit(sub(pts[(i + 1).min(last)], pts[i.saturating_sub(1)]));
            // (Carried on from the ring before, so that it never twists.)
            side = unit(sub(side, mul(way, dot(side, way))));
            let other = cross(way, side);
            let radius = r(i as f64 / last as f64);
            (0..=sides)
                .map(|k| {
                    let a = TAU * f64::from(k % sides) / f64::from(sides);
                    add(pts[i], mul(add(mul(side, cos(a)), mul(other, -sin(a))), radius * lump(i, a)))
                })
                .collect()
        })
        .collect();
    rows.push(vec![add(pts[last], mul(unit(sub(pts[last], pts[last - 1])), 0.5 * r(1.0))); sides as usize + 1]);
    rows
}
/// A bough or a root of so much bark: its line, its two radii, its share, its moss.
fn limb(m: &mut Mesh, pts: &[V3], (r0, r1): (f64, f64), sides: u32, (bark, own, moss): (f64, f64, f64)) {
    let rows = along(pts, |t| lerp(r0, r1, t), sides, |i, a| 1.0 + 0.1 * sin(2.0 * a + 1.3 * i as f64 + 7.0 * own));
    let long = length(sub(pts[pts.len() - 1], pts[0]));
    skin(m, &rows, LEFT_WOOD, |i, k| ([bark, own, moss], [k as f64 / f64::from(sides), long * i as f64 / rows.len() as f64]));
}
/// A line from `from`, `long` that way, bending down by `sag` and aside by its draws.
fn bent(r: &mut Stream, from: V3, way: V3, long: f64, (sag, stray): (f64, f64), many: u32) -> Vec<V3> {
    let side = side_of(way);
    let aside = long * stray * (r.share() - 0.5);
    (0..=many)
        .map(|i| {
            let t = f64::from(i) / f64::from(many);
            add(add(from, mul(way, long * t)), add(mul(side, aside * sin(PI * t)), [0.0, -sag * long * t * t, 0.0]))
        })
        .collect()
}

/// What stands of a tree: snapped high or low, one side torn higher than the other; rotted down and hollow; all but gone, under its moss.
pub(super) fn stump(w: &Remains, nth: usize, l: &Level, r: &mut Stream) -> Mesh {
    let mut m = Mesh::default();
    let (sides, thick) = (at_level(l.mid, 18, 10), w.thick);
    let rotted = nth >= 2;
    let high = match nth {
        0 => r.between(1.2, 2.1),
        1 => r.between(0.5, 0.95),
        2 => r.between(0.4, 0.65),
        _ => r.between(0.2, 0.34),
    };
    let (lobes, turned, torn, own) = (3.0 + (3.0 * r.share()).floor(), TAU * r.share(), TAU * r.share(), r.share());
    let jag: Vec<f64> = (0..sides).map(|_| r.share()).collect();
    let flare = if rotted { r.between(0.5, 0.75) } else { r.between(0.4, 0.6) };
    let angle = |k: usize| TAU * (k % sides as usize) as f64 / f64::from(sides);
    // (A break runs up the side the tree fell from and leaves its splinters there; rot eats a rim down in bays.)
    let rim = |k: usize| {
        let (a, j) = (angle(k), jag[k % sides as usize]);
        let up = 0.5 + 0.5 * cos(a - torn);
        if rotted { high * (0.62 + 0.26 * sin(2.0 * a + turned) + 0.18 * j) } else { high * (0.74 + 0.2 * power(up, 1.5)) + thick * (1.3 * j * (0.35 + 0.65 * up)) }
    };
    let wide = |a: f64, h: f64| {
        let lobe = 0.5 + 0.5 * cos(lobes * a + turned);
        let foot = exp(-h.max(0.0) / (0.75 * thick + 0.05));
        thick * (0.96 - 0.05 * h) * (1.0 + flare * foot * (0.35 + 1.1 * power(lobe, 1.6))) * (1.0 + 0.04 * sin(3.0 * a + turned))
    };
    let ups: &[f64] = if l.mid { &[-0.14, 0.12, 0.5, 1.0] } else { &[-0.14, 0.02, 0.09, 0.2, 0.42, 0.7, 1.0] };
    let out: Vec<Vec<V3>> = ups
        .iter()
        .map(|t| {
            (0..=sides as usize)
                .map(|k| {
                    let h = if *t < 0.0 { *t } else { *t * rim(k) };
                    add(mul(round_(angle(k)), wide(angle(k), h)), [0.0, h, 0.0])
                })
                .collect()
        })
        .collect();
    let (bark, moss) = ([0.95, 0.88, 0.5, 0.3][nth], [0.12, 0.25, 0.6, 1.0][nth]);
    // (Its bark goes from its torn edge first.)
    skin(&mut m, &out, LEFT_WOOD, |i, k| ([bark * (1.0 - 0.55 * power(clamp(ups[i]), 6.0)), own, moss * (1.0 - 0.5 * clamp(ups[i]))], [angle(k) / TAU + if k == sides as usize { 1.0 } else { 0.0 }, out[i][k][1]]));
    // Its top: torn wood standing in splinters; or a hollow, its floor its own rot.
    let deep = if rotted { r.between(0.55, 0.85) } else { 0.0 };
    let ins: &[f64] = if l.mid { &[1.0, 0.6, 0.0] } else { &[1.0, 0.84, 0.55, 0.0] };
    let top: Vec<Vec<V3>> = ins
        .iter()
        .enumerate()
        .map(|(i, t)| {
            (0..=sides as usize)
                .map(|k| {
                    let (a, edge) = (angle(k), rim(k));
                    let j = jag[(k + 5 * i) % sides as usize];
                    let mid = high * 0.74;
                    let h = match i {
                        0 => edge,
                        _ if rotted => lerp(edge, (1.0 - deep) * high, power(1.0 - t, 0.45)),
                        _ if *t == 0.0 => mid,
                        _ => lerp(mid, edge, *t) + thick * (0.9 * j - 0.45),
                    };
                    add(mul(round_(a), t * wide(a, edge)), [0.0, h, 0.0])
                })
                .collect()
        })
        .collect();
    skin(&mut m, &top, LEFT_WOOD, |i, k| ([0.0, own, if rotted { 0.35 + 0.4 * (1.0 - ins[i]) } else { 0.0 }], [angle(k) / TAU, 0.6 * ins[i] * thick + top[i][k][1]]));
    // (Its roots, where they leave it, into the ground.)
    let many = if l.mid { lobes as u32 } else { lobes as u32 + 1 };
    for i in 0..many {
        let a = (TAU * f64::from(i) - turned) / lobes + 0.3 * (r.share() - 0.5);
        let way = unit(add(round_(a), [0.0, -0.1, 0.0]));
        let long = thick * r.between(1.6, 2.6);
        let line = bent(r, add(mul(round_(a), 0.9 * thick), [0.0, 0.14 * thick + 0.02, 0.0]), way, long, (0.16, 0.5), if l.mid { 2 } else { 4 });
        limb(&mut m, &line, (0.3 * thick, 0.1 * thick), if l.mid { 4 } else { 6 }, (bark, r.share(), moss));
    }
    m
}

/// A bent trunk laid down: neither end higher than the other, its lowest place `up` over the ground.
fn lies(line: &mut [V3], up: f64) {
    let last = line.len() - 1;
    let rise = (line[last][1] - line[0][1]) / last as f64;
    line.iter_mut().enumerate().for_each(|(i, p)| p[1] -= rise * i as f64);
    let low = line.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
    line.iter_mut().for_each(|p| p[1] += up - low);
}
/// A drifted trunk: whole with its butt's roots; bare from end to end; a forked bough; a short butt.
pub(super) fn drift(w: &Remains, nth: usize, l: &Level, r: &mut Stream) -> Mesh {
    let mut m = Mesh::default();
    let (long, thick) = match nth {
        0 => (r.between(2.9, 4.4), w.thick),
        1 => (r.between(2.2, 3.8), 0.86 * w.thick),
        2 => (r.between(1.5, 2.4), 0.5 * w.thick),
        _ => (r.between(0.8, 1.4), 1.1 * w.thick),
    };
    let own = r.share();
    let sides = at_level(l.mid, 12, 7);
    let mut line = bent(r, [-0.5 * long, 0.0, 0.0], [1.0, 0.0, 0.0], long, (0.0, 0.09), at_level(l.mid, 9, 4));
    lies(&mut line, 0.52 * thick);
    // (Its butt swells to its roots; its thin end is worn round.)
    let swells = if nth == 1 { 0.0 } else { 0.4 };
    let turned = TAU * r.share();
    let rows = along(&line, |t| thick * (1.0 - 0.38 * t + swells * exp(-t * long / (1.6 * thick))) * sqrt(clamp((1.02 - t) * long / (0.8 * thick)).max(0.12)), sides, |i, a| {
        1.0 + 0.07 * sin(2.0 * a + 0.8 * i as f64 + turned) + 0.05 * sin(5.0 * a + 2.1 * i as f64)
    });
    skin(&mut m, &rows, LEFT_WOOD, |i, k| ([0.06, own, 0.0], [k as f64 / f64::from(sides), long * i as f64 / rows.len() as f64]));
    let butt = [rows[0].clone(), vec![add(line[0], [-0.12 * thick, 0.0, 0.0]); sides as usize + 1]];
    skin(&mut m, &butt, LEFT_WOOD, |i, k| ([0.0, own, 0.0], [k as f64 / f64::from(sides), 0.4 * thick * i as f64]));
    // Its roots, broken blunt, all round its butt but under it; a bough's stubs, or its forks.
    if nth != 1 && nth != 2 {
        let many = if l.mid { 5 } else { 8 };
        for i in 0..many {
            let a = PI * (f64::from(i) + r.share()) / f64::from(many) * 1.24 - 0.12 * PI;
            let way = unit([-0.55 - 0.5 * r.share(), 0.9 * sin(a), cos(a)]);
            let from = add(line[0], [0.25 * thick, 0.55 * thick * sin(a), 0.6 * thick * cos(a)]);
            let far = thick * r.between(1.8, 4.2);
            let root = bent(r, from, way, far, (0.12, 0.5), if l.mid { 2 } else { 4 });
            limb(&mut m, &root.iter().map(|p| [p[0], p[1].max(0.03), p[2]]).collect::<Vec<_>>(), (0.36 * thick, 0.13 * thick), if l.mid { 4 } else { 6 }, (0.0, r.share(), 0.0));
        }
    }
    for i in 0..if nth == 2 { 3 } else { 4 } {
        let t = if nth == 2 { 0.4 + 0.2 * f64::from(i) } else { r.between(0.3, 0.9) };
        let from = line[((t * line.len() as f64) as usize).min(line.len() - 2)];
        let a = PI * r.between(0.08, 0.92);
        let way = unit([r.between(0.5, 1.1), sin(a), cos(a)]);
        let far = if nth == 2 { long * r.between(0.3, 0.5) } else { thick * r.between(1.5, 3.2) };
        let stub = bent(r, from, way, far, (0.1, 0.4), if l.mid || nth != 2 { 2 } else { 4 });
        limb(&mut m, &stub, (if nth == 2 { 0.6 } else { 0.3 } * thick, 0.16 * thick), if l.mid { 4 } else { 6 }, (0.0, r.share(), 0.0));
    }
    m
}

/// A mound a tree's roots tore up, across the way it fell (its fall along +x), and the pit they left behind it: raw, its roots still out of it (the first,
/// which the fallen trees have at their feet); then under litter and moss, lower and lower, its trunk long gone.
pub(super) fn uprooted(w: &Remains, nth: usize, l: &Level, r: &mut Stream) -> Mesh {
    let mut m = Mesh::default();
    let raw = nth == 0;
    let big = (w.thick / 0.3).clamp(0.6, 1.25);
    let high = big * [r.between(0.6, 0.85), r.between(0.5, 0.72), r.between(0.34, 0.5), r.between(0.24, 0.36)][nth];
    let (across, deep) = (big * r.between(0.95, 1.2), big * r.between(0.5, 0.68));
    let (sides, own, turned) = (at_level(l.mid, 20, 12), r.share(), TAU * r.share());
    let lumps = |a: f64, t: f64| 1.0 + 0.1 * sin(2.0 * a + turned) + 0.08 * sin(5.0 * a + 1.7 * turned + 3.0 * t);
    let ups: &[f64] = if l.mid { &[0.0, 0.2, 0.45, 0.72, 1.0] } else { &[0.0, 0.12, 0.27, 0.42, 0.57, 0.72, 0.87, 1.0] };
    // (A hummock: round over its top, running out into the ground at its foot, steeper to the pit than to where the trunk lay; the fresh one a wall of
    // earth still. Stood as a drum with a flat top until `merging` saw it in the game, 2026-12-23.)
    let (steep, foot) = if raw { (0.3, 1.1) } else { (0.0, 1.25) };
    let heap: Vec<Vec<V3>> = ups
        .iter()
        .map(|t| {
            // (Its first ring in the ground and farther out, for where that falls away.)
            let out = foot * if *t == 0.0 { 1.35 } else { 1.0 - t };
            (0..=sides)
                .map(|k| {
                    let a = TAU * f64::from(k % sides) / f64::from(sides);
                    let x = out * lumps(a, *t) * deep * cos(a) * if cos(a) < 0.0 { 0.8 } else { 1.25 };
                    // (Its lumps gone at its top, which is one point.)
                    let lump = 0.3 * (lumps(a, 1.0) - 1.0) * (1.0 - t);
                    [x, if *t == 0.0 { -0.28 } else { high * (1.0 - smooth(steep, foot, out)) * (1.0 + lump) }, out * lumps(a, *t) * across * sin(a)]
                })
                .collect()
        })
        .collect();
    let moss = [0.0, 0.6, 0.85, 1.0][nth];
    skin(&mut m, &heap, LEFT_EARTH, |i, k| ([if raw { 0.55 } else { 0.35 }, own, moss * (0.4 + 0.6 * ups[i])], [k as f64 / f64::from(sides), heap[i][k][1]]));
    // Its pit: a ring of thrown earth, its floor dark, wet, full of leaves. (The ring runs far out into the ground: with its edge cut off short, one on a
    // slope showed it as a drum's wall, 2026-12-23.)
    let (far, half) = (-(0.8 * deep + 0.72 * big), 0.78 * across);
    let rings: &[(f64, f64)] = if l.mid {
        &[(2.1, -0.35), (1.3, 0.02), (1.0, 0.1), (0.62, 0.035), (0.0, 0.03)]
    } else {
        &[(2.1, -0.35), (1.55, -0.06), (1.2, 0.07), (1.0, 0.11), (0.8, 0.06), (0.55, 0.035), (0.0, 0.03)]
    };
    let pit: Vec<Vec<V3>> = rings
        .iter()
        .map(|(o, h)| {
            (0..=sides)
                .map(|k| {
                    let a = TAU * f64::from(k % sides) / f64::from(sides);
                    let o = o * (0.94 + 0.12 * (lumps(a + 2.0, 0.3) - 1.0) * 4.0);
                    [far + 0.62 * big * o * cos(a), h * if raw { 1.25 } else { 1.0 }, half * o * sin(a)]
                })
                .collect()
        })
        .collect();
    skin(&mut m, &pit, LEFT_EARTH, |i, k| ([1.0 - 0.6 * clamp((rings[i].0 - 0.5) / 0.5), own, 0.7 * moss], [k as f64 / f64::from(sides), rings[i].0]));
    // (The roots torn out with it; an old mound's have rotted.)
    for _ in 0..if raw { if l.mid { 5 } else { 9 } } else { 0 } {
        let a = PI * r.between(0.1, 0.9);
        let from = [-0.1 * deep, high * r.between(0.25, 0.8), 0.6 * across * cos(a)];
        let way = unit([-r.between(0.3, 1.0), r.between(-0.1, 0.8), 1.2 * cos(a)]);
        let long = big * r.between(0.3, 0.7);
        let line = bent(r, from, way, long, (0.25, 0.6), if l.mid { 2 } else { 3 });
        limb(&mut m, &line, (0.035 * big, 0.012 * big), 4, (0.7, r.share(), 0.0));
    }
    m
}

/// One body of a termites' mound: its foot, how high, how far round it is at its foot; how it narrows going up (its radius by its height, both of its
/// whole); its ribs, how deep; how flat it is front to back; the way it leans.
struct Body<'a> {
    foot: V3,
    high: f64,
    wide: f64,
    narrows: &'a dyn Fn(f64) -> f64,
    ribs: f64,
    deep: f64,
    flat: f64,
    lean: V3,
    turned: f64,
}
impl Body<'_> {
    fn laid(&self, m: &mut Mesh, (rings, sides): (u32, u32), own: f64) {
        let rows: Vec<Vec<V3>> = (0..=rings + 1)
            .map(|i| {
                // (Its first ring under the ground, its last its top.)
                let t = if i == 0 { 0.0 } else { f64::from(i - 1) / f64::from(rings) };
                (0..=sides)
                    .map(|k| {
                        let a = TAU * f64::from(k % sides) / f64::from(sides);
                        let rib = 1.0 + self.deep * (power(0.5 + 0.5 * cos(self.ribs * a + self.turned), 1.6) - 0.4) * (1.0 - t);
                        let rough = 1.0 + 0.05 * sin(3.0 * a + 9.0 * t + self.turned) + 0.035 * sin(7.0 * a - 13.0 * t);
                        let out = self.wide * (self.narrows)(t) * rib * rough * if i == 0 { 1.12 } else { 1.0 };
                        let up = if i == 0 { -0.3 } else { self.high * t };
                        add(add(self.foot, mul(self.lean, self.high * t * t)), [out * cos(a) * self.flat, up, out * sin(a)])
                    })
                    .collect()
            })
            .collect();
        skin(m, &rows, LEFT_EARTH, |i, k| ([0.5 * exp(-(rows[i][k][1].max(0.0)) / 0.25), own, 0.0], [k as f64 / f64::from(sides), rows[i][k][1]]));
    }
}
/// Mud built up by one of six habits; the four of a kind of four ages: the third young and low, the fourth old, worn round.
pub(super) fn nest(w: &Remains, by: Nest, nth: usize, l: &Level, r: &mut Stream) -> Mesh {
    let mut m = Mesh::default();
    let old = nth == 3;
    let high = w.high * [1.0, 0.85, 0.55, 0.72][nth] * r.between(0.95, 1.05);
    let grid = |rings: u32, sides: u32| (at_level(l.mid, rings, 4), at_level(l.mid, sides, 8));
    let turned = TAU * r.share();
    let lean = |r: &mut Stream, k: f64| mul(round_(TAU * r.share()), k * r.share());
    let plain = |t: f64, by: f64, end: f64| power((1.0 - t).max(0.0), by) * (1.0 - end) + end * sqrt((1.0 - t * t * t * t).max(0.0));
    match by {
        Nest::Cathedral => {
            let worn = if old { 0.3 } else { 0.16 };
            let main = |t: f64| plain(t, 1.1, worn);
            Body { foot: [0.0; 3], high, wide: 0.36 * high, narrows: &main, ribs: 5.0 + (4.0 * r.share()).floor(), deep: 0.55, flat: 1.0, lean: lean(r, 0.1), turned }.laid(&mut m, grid(12, 26), r.share());
            // (Its spires, each off the hall's shoulder, lower the farther out.)
            let many = [5, 4, 2, 3][nth];
            for i in 0..many {
                let a = turned + TAU * (f64::from(i) + 0.5 * r.share()) / f64::from(many);
                let far = r.between(0.1, 0.24) * high;
                let tall = high * lerp(0.92, 0.42, far / (0.24 * high)) * r.between(0.85, 1.05);
                let spire = |t: f64| plain(t, 0.95, worn + 0.08);
                Body { foot: mul(round_(a), far), high: tall, wide: 0.15 * high, narrows: &spire, ribs: 3.0, deep: 0.3, flat: 1.0, lean: mul(round_(a), 0.08), turned: 5.0 * r.share() }.laid(&mut m, grid(8, 12), r.share());
            }
        }
        Nest::Chimney => {
            // (A low apron of what the rain washed off it, then one wall straight up, open at its top.)
            let apron = |t: f64| plain(t, 0.8, 0.3);
            Body { foot: [0.0; 3], high: 0.2 * high, wide: 0.3 * high, narrows: &apron, ribs: 5.0, deep: 0.2, flat: 1.0, lean: [0.0; 3], turned }.laid(&mut m, grid(5, 18), r.share());
            let (tall, wide) = (if old { 0.7 * high } else { high }, 0.115 * high);
            let shaft = |t: f64| 1.0 - 0.34 * t + 0.1 * sin(7.0 * t);
            let (leans, own) = (lean(r, 0.12), r.share());
            Body { foot: [0.0; 3], high: tall, wide, narrows: &shaft, ribs: 3.0, deep: 0.16, flat: 1.0, lean: leans, turned }.laid(&mut m, grid(9, 14), own);
            let (top, sides) = (add(mul(leans, tall), [0.0, tall, 0.0]), at_level(l.mid, 14, 8));
            let hole: Vec<Vec<V3>> = [(0.7, 0.0), (0.46, 0.015), (0.4, -0.12), (0.0, -0.16)]
                .iter()
                .map(|(o, h)| (0..=sides).map(|k| add(top, add(mul(round_(TAU * f64::from(k % sides) / f64::from(sides)), o * wide), [0.0, h * high, 0.0]))).collect())
                .collect();
            skin(&mut m, &hole, LEFT_EARTH, |i, k| ([[0.0, 0.1, 0.9, 1.0][i], own, 0.0], [k as f64 / f64::from(sides), tall]));
        }
        Nest::Cone => {
            let cone = |t: f64| plain(t, if old { 0.8 } else { 1.05 }, if old { 0.34 } else { 0.2 });
            Body { foot: [0.0; 3], high, wide: 0.42 * high, narrows: &cone, ribs: 4.0 + (3.0 * r.share()).floor(), deep: 0.26, flat: 1.0, lean: lean(r, 0.14), turned }.laid(&mut m, grid(12, 22), r.share());
            if nth == 0 {
                let knob = |t: f64| plain(t, 0.7, 0.3);
                let a = TAU * r.share();
                Body { foot: mul(round_(a), 0.24 * high), high: 0.55 * high, wide: 0.17 * high, narrows: &knob, ribs: 3.0, deep: 0.2, flat: 1.0, lean: mul(round_(a), 0.06), turned }.laid(&mut m, grid(7, 12), r.share());
            }
        }
        Nest::Dome => {
            let dome = |t: f64| sqrt((1.0 - t * t).max(0.0)) * (1.0 + 0.12 * exp(-9.0 * t));
            let swell = [1.0, 1.1, 0.85, 1.25][nth];
            Body { foot: [0.0; 3], high, wide: 1.05 * w.high * swell, narrows: &dome, ribs: 4.0, deep: 0.1, flat: 0.9, lean: lean(r, 0.06), turned }.laid(&mut m, grid(9, 24), r.share());
        }
        Nest::Blade => {
            // (Long north and south, thin east and west, its crest notched into teeth.)
            let own = r.share();
            for i in 0..3 {
                let aside = (f64::from(i) - 1.0) * 0.26 * high + 0.05 * high * (r.share() - 0.5);
                let tall = high * [r.between(0.72, 0.88), 1.0, r.between(0.66, 0.84)][i as usize];
                let edge = |t: f64| sqrt((1.0 - power(t, 2.6)).max(0.0)) * (1.0 - 0.25 * t);
                Body { foot: [0.0, 0.0, aside], high: tall, wide: 0.27 * high, narrows: &edge, ribs: 4.0, deep: 0.12, flat: 0.36, lean: [0.0, 0.0, 0.14 * (f64::from(i) - 1.0)], turned: 0.0 }.laid(&mut m, grid(9, 18), own);
            }
        }
        Nest::Capped => {
            let own = r.share();
            let post = |t: f64| 1.0 - 0.22 * t + 0.35 * exp(-8.0 * t);
            Body { foot: [0.0; 3], high: 0.72 * high, wide: 0.19 * high, narrows: &post, ribs: 3.0, deep: 0.12, flat: 1.0, lean: [0.0; 3], turned }.laid(&mut m, grid(6, 14), own);
            // (Its caps, each wider than the post, one over another where rain after rain had it built up.)
            let sides = at_level(l.mid, 18, 10);
            for i in 0..[1, 2, 1, 2][nth] {
                let (at, out) = (high * (0.62 + 0.24 * f64::from(i)), high * (0.44 - 0.06 * f64::from(i)));
                let rows: Vec<Vec<V3>> = [(0.4, 0.02), (0.96, -0.05), (1.0, 0.03), (0.8, 0.17), (0.42, 0.27), (0.0, 0.3)]
                    .iter()
                    .map(|(o, h)| {
                        (0..=sides)
                            .map(|k| {
                                let a = TAU * f64::from(k % sides) / f64::from(sides);
                                add(mul(round_(a), o * out * (1.0 + 0.06 * sin(3.0 * a + turned))), [0.0, at + h * high, 0.0])
                            })
                            .collect()
                    })
                    .collect();
                skin(&mut m, &rows, LEFT_EARTH, |i, k| ([if i < 2 { 0.7 } else { 0.0 }, own, 0.0], [k as f64 / f64::from(sides), rows[i][k][1]]));
            }
        }
    }
    if old && by != Nest::Dome {
        // (What has fallen off it, at its foot.)
        for _ in 0..if l.mid { 2 } else { 4 } {
            let far = mul(round_(TAU * r.share()), high * r.between(0.34, 0.5));
            let clod = |t: f64| sqrt((1.0 - t * t).max(0.0));
            let big = high * r.between(0.05, 0.1);
            Body { foot: far, high: big, wide: big, narrows: &clod, ribs: 2.0, deep: 0.2, flat: 1.0, lean: [0.0; 3], turned: far[0] }.laid(&mut m, (3, 7), r.share());
        }
    }
    m
}
