// A column's rings meshed: each span between two rings a band of flanks, crest to valley and back, each lit by its own normal (three-quarters its own,
// a quarter outward); a dome's tip a fan; its spines a fin on each crest every second span (every span, a woolly one's hair, longer to its tips); at
// its middle level a smooth tube of 6 to 10 sides over half its rings, its ribs painted (uv.x counts them); a dead one a cage of its ribs' wood, broken.
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, length, round, sin, smooth};

use super::lay::{Laid, Ring, laid_at};
use super::{ColumnForm, Ribbed, SALTS, most_triangles};
use crate::age::Age;
use crate::flora::{V3, add, cross, mul, sub, unit};
use crate::mesh::tree::Tree;
use crate::mesh::{Mesh, STRIDE, card, limb, mat};
use crate::place::lerp;
use crate::species::{Matter, seed_in};

type Uv = [f64; 2];

/// A triangle of its skin, unless it has no area (a rib folded flat).
fn face(m: &mut Mesh, p: [V3; 3], uv: [Uv; 3], way: V3, n: [V3; 3]) {
    if length(cross(sub(p[1], p[0]), sub(p[2], p[0]))) > 1e-10 {
        m.tri(p, uv, way, mat::CACTUS, n);
    }
}
/// A ring's corners round it, crest, valley, crest..., its first again at the end, as drawn with `n` ribs: its own, or one more, its last folded flat into
/// its last valley, to rise from it as the next ring has it (`lay::rings` turns that ring so that it does).
fn corners(ring: &Ring, n: u32, deep: f64) -> Vec<V3> {
    let q = f64::from(ring.ribs);
    let other = cross(ring.way, ring.side);
    (0..=2 * n)
        .map(|j| {
            let half = f64::from(j) / 2.0;
            let (a, share) = match () {
                () if j == 2 * n => (TAU, 1.0),
                () if half > q - 0.5 => (TAU * (q - 0.5) / q, 1.0 - deep),
                () => (TAU * half / q, if j % 2 == 0 { 1.0 } else { 1.0 - deep }),
            };
            add(ring.at, mul(add(mul(ring.side, cos(a)), mul(other, sin(a))), ring.r * share))
        })
        .collect()
}
/// Each flank's normal at a ring: three-quarters the flank's own, a quarter outward, tilted up as the stem narrows.
fn flanks(ring: &Ring, at: &[V3]) -> Vec<V3> {
    at.windows(2)
        .map(|w| {
            let t = sub(w[1], w[0]);
            let out = unit(sub(mul(add(w[0], w[1]), 0.5), ring.at));
            let own = if length(t) < 1e-9 { out } else { unit(cross(t, ring.way)) };
            unit(add(add(mul(own, 0.75), mul(out, 0.25)), mul(ring.way, ring.narrows)))
        })
        .collect()
}
/// The span between two rings, its fins so long if it has them.
fn band(m: &mut Mesh, (a, b): (&Ring, &Ring), deep: f64, fins: Option<(f64, f64)>) {
    let n = a.ribs.max(b.ribs);
    let (pa, pb) = (corners(a, n, deep), corners(b, n, deep));
    let (na, nb) = (flanks(a, &pa), flanks(b, &pb));
    for j in 0..2 * n as usize {
        let (u0, u1) = (j as f64 / 2.0, (j + 1) as f64 / 2.0);
        if b.r == 0.0 {
            face(m, [pa[j], pa[j + 1], b.at], [[u0, a.along], [u1, a.along], [0.5 * (u0 + u1), b.along]], a.way, [na[j], na[j], b.way]);
            continue;
        }
        face(m, [pa[j], pa[j + 1], pb[j + 1]], [[u0, a.along], [u1, a.along], [u1, b.along]], a.way, [na[j], na[j], nb[j]]);
        face(m, [pa[j], pb[j + 1], pb[j]], [[u0, a.along], [u1, b.along], [u0, b.along]], a.way, [na[j], nb[j], nb[j]]);
    }
    let Some((long, lift)) = fins else { return };
    // (A fin on each crest that is not folded: its spines, as one pale fringe; lit as the crest.)
    for i in 0..a.ribs.min(b.ribs) {
        let k = 2 * i as usize;
        let (ba, bb) = (pa[k], if b.r == 0.0 { b.at } else { pb[k] });
        let oa = unit(add(unit(sub(ba, a.at)), mul(a.way, lift)));
        let ob = if b.r == 0.0 { b.way } else { unit(add(unit(sub(bb, b.at)), mul(b.way, lift))) };
        let p = [ba, bb, add(bb, mul(ob, long)), add(ba, mul(oa, long))];
        let (u, n) = (f64::from(i), [oa, ob, ob, oa]);
        face(m, [p[0], p[1], p[2]], [[u, a.along], [u, b.along], [u, b.along]], a.way, [n[0], n[1], n[2]]);
        face(m, [p[0], p[2], p[3]], [[u, a.along], [u, b.along], [u, a.along]], a.way, [n[0], n[2], n[3]]);
    }
}
/// A span of its middle level: a smooth tube of so many sides, its ribs painted on it.
fn smooth_band(m: &mut Mesh, (a, b): (&Ring, &Ring), sides: u32, deep: f64) {
    let round_of = |ring: &Ring| -> Vec<(V3, V3, f64)> {
        let other = cross(ring.way, ring.side);
        (0..=sides)
            .map(|k| {
                let t = TAU * f64::from(k) / f64::from(sides);
                let out = add(mul(ring.side, cos(t)), mul(other, sin(t)));
                (add(ring.at, mul(out, ring.r * (1.0 - 0.5 * deep))), unit(add(out, mul(ring.way, ring.narrows))), f64::from(k * ring.ribs) / f64::from(sides))
            })
            .collect()
    };
    let (ra, rb) = (round_of(a), round_of(b));
    for k in 0..sides as usize {
        let ([p0, p1], [q0, q1]) = ([ra[k], ra[k + 1]], [rb[k], rb[k + 1]]);
        if b.r == 0.0 {
            face(m, [p0.0, p1.0, b.at], [[p0.2, a.along], [p1.2, a.along], [0.5 * (p0.2 + p1.2), b.along]], a.way, [p0.1, p1.1, b.way]);
            continue;
        }
        face(m, [p0.0, p1.0, q1.0], [[p0.2, a.along], [p1.2, a.along], [q1.2, b.along]], a.way, [p0.1, p1.1, q1.1]);
        face(m, [p0.0, q1.0, q0.0], [[p0.2, a.along], [q1.2, b.along], [q0.2, b.along]], a.way, [p0.1, q1.1, q0.1]);
    }
}

/// A living one: every stem's bands, in full or at its middle level (`c`: how much coarser it is laid; past 3, no fins).
fn body(laid: &Laid, g: &Ribbed, c: f64, mid: bool) -> Mesh {
    let mut m = Mesh { out: Vec::new() };
    let woolly = g.form == ColumnForm::Woolly;
    for stem in &laid.stems {
        let rings = &stem.rings;
        if mid {
            let most = rings.iter().fold(0, |most, r| most.max(r.ribs));
            let sides = if c > 2.0 { 6 } else { (round(f64::from(most) / 2.0) as u32).clamp(6, 10) };
            let kept: Vec<&Ring> = rings.iter().enumerate().filter(|(k, r)| k % 2 == 0 || r.r == 0.0).map(|(_, r)| r).collect();
            for w in kept.windows(2) {
                smooth_band(&mut m, (w[0], w[1]), sides, laid.deep);
            }
            continue;
        }
        let top = rings.last().map_or(1.0, |r| r.along);
        for (k, w) in rings.windows(2).enumerate() {
            // (A woolly one's hair on every span, longer near its tips, up to half again; another's spines on every second.)
            let fins = match () {
                () if c >= 3.0 => None,
                () if woolly => Some((g.spines * (1.0 + 0.6 * smooth(0.6 * top, top, w[0].along)), 0.6)),
                () if k % 2 == 1 => Some((g.spines, 0.25)),
                () => None,
            };
            band(&mut m, (&w[0], &w[1]), laid.deep, fins);
        }
    }
    m
}

/// A dead one: the wood of its ribs, a rod in each, standing where its flesh has rotted off; broken, more of it gone on an ancient one (its arms first).
fn cage(laid: &Laid, own: u32, age: Age, c: f64, mid: bool) -> Mesh {
    let mut m = Mesh { out: Vec::new() };
    let mut r = Stream::new(own, SALTS[7]);
    let relic = age == Age::Relic;
    // (How far up each stem stands still, a share of its rings: none, fallen.)
    let mut broke: Vec<Option<f64>> = Vec::with_capacity(laid.stems.len());
    for (k, stem) in laid.stems.iter().enumerate() {
        let (keep, share) = (r.share(), r.share());
        let stands = match stem.from {
            None => k == 0 || keep < if relic { 0.5 } else { 0.9 },
            // (A saguaro's arms fall first; an organ pipe's stems, all it is, last.)
            Some((p, high)) => {
                let odds = match laid.form {
                    ColumnForm::Saguaro => 0.35,
                    ColumnForm::OrganPipe => 0.7,
                    _ => 0.5,
                };
                keep < if relic { 0.4 * odds } else { odds } && broke[p].is_some_and(|b| b * laid.stems[p].rings.last().map_or(0.0, |r| r.at[1]) > high - 0.3)
            }
        };
        broke.push(stands.then(|| if relic { lerp(0.3, 0.7, share) } else { lerp(0.65, 0.97, share) }));
    }
    let every = (round(c) as usize).max(1);
    for (stem, broke) in laid.stems.iter().zip(&broke) {
        let Some(broke) = *broke else { continue };
        let rings: Vec<&Ring> = stem.rings.iter().filter(|r| r.r > 0.0).collect();
        let last = broke * rings.last().map_or(0.0, |r| r.along);
        let (count, r0) = (rings[0].ribs.clamp(5, 24), rings[0].r);
        let thick = 0.008 + 0.06 * r0;
        for i in 0..count {
            let (gone, high) = (r.share(), r.share());
            if gone < if relic { 0.3 } else { 0.1 } || (mid && i % 2 == 1) {
                continue;
            }
            let a = TAU * f64::from(i) / f64::from(count);
            let rod = |ring: &Ring| {
                let out = add(mul(ring.side, cos(a)), mul(cross(ring.way, ring.side), sin(a)));
                (add(ring.at, mul(out, 0.72 * ring.r + if relic { 0.05 * ring.along } else { 0.0 })), out)
            };
            // (Its own top, so far along its stem, whatever its rings; its points, every so many rings, then its top between two.)
            let top = last * if relic { lerp(0.55, 1.0, high) } else { lerp(0.85, 1.0, high) };
            let under = rings.iter().take_while(|r| r.along <= top).count();
            let mut pts: Vec<(V3, V3)> = (0..under).filter(|j| j % every == 0).map(|j| rod(rings[j])).collect();
            if under > 0 && under < rings.len() {
                let (a, b) = (rings[under - 1], rings[under]);
                let (p, q, t) = (rod(a), rod(b), (top - a.along) / (b.along - a.along).max(1e-9));
                pts.push((add(p.0, mul(sub(q.0, p.0), t)), p.1));
            }
            if pts.len() < 2 {
                continue;
            }
            if mid {
                for w in pts.windows(2) {
                    let way = unit(sub(w[1].0, w[0].0));
                    card(&mut m, [w[0].0, w[1].0], thick, w[0].1, way, mat::BARK, |_| w[0].1);
                }
            } else {
                let at: Vec<V3> = pts.iter().map(|p| p.0).collect();
                limb(&mut m, &at, &vec![thick; at.len()], 3, mat::BARK);
            }
        }
    }
    m
}

/// One of a column species at an age, each level laid coarser and coarser till it is within its form's triangles (`most_triangles`), its middle level
/// no finer than its full one: its tree as `mesh::tree` keeps one (no leaf; its crown its whole), how high it stands, its foot's radius.
pub(super) fn tree_of(g: &Ribbed, seed: u32, tree: u32, age: Age, o: &Matter) -> (Tree, f64, f64) {
    let own = if tree == 0 { seed } else { seed_in(seed, tree) };
    let level = |mid: bool, mut c: f64| {
        let most = most_triangles(g.form, age, mid);
        loop {
            let laid = laid_at(g, seed, tree, age, c);
            let m = if age.dead() { cage(&laid, own, age, c, mid) } else { body(&laid, g, c, mid) };
            if m.triangles() <= most || c > 40.0 {
                return (m, laid, c);
            }
            c *= 1.25;
        }
    };
    let (full, laid, c) = level(false, 1.0);
    let (mid, ..) = level(true, c);
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in full.out.chunks_exact(STRIDE) {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(c[k]), hi[k].max(c[k]));
        }
    }
    let tall = hi[1];
    // (Its foot at the ground: nothing under it is seen.)
    lo[1] = lo[1].max(0.0);
    let centre = mul(add(lo, hi), 0.5);
    let radius = full.out.chunks_exact(STRIDE).filter(|c| c[1] >= 0.0).fold(0f64, |r, c| r.max(length([c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]])));
    let narrow = |m: Mesh| m.out.iter().map(|v| *v as f32).collect();
    let foot = laid.foot() * if age.dead() { 0.75 } else { 1.0 };
    // (Its middle level is its far one too: under a third of what a tree's may have already.)
    let mid: Vec<f32> = narrow(mid);
    let tree = Tree {
        full: narrow(full),
        far: mid.clone(),
        mid,
        ends: [0; 3],
        bark: o.bark.col,
        crown: centre,
        crown_size: mul(sub(hi, lo), 0.5),
        centre,
        radius,
        leaf: [0.0; 12],
        barks: o.bark.numbers(),
    };
    (tree, tall, foot)
}
