//! What one looks at (`what`; docs/ascended-editor-plan/13-driving-better.md, DG8): the ground there, its covers, its height, its slope, its water; the plant or the stone
//! by the name its world has for it; the ship's part; how far off each is.
use world::numbers::covers::COVERS;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::woods::{AGES, Woods};
use world::worlds::{Ground, Own, Placed};

use super::finds::{AGED, Kinds, kinds, told};
use super::meets::Meets;
use crate::flown::Flown;

type V3 = [f64; 3];

/// No ground is looked for farther than this, m; each step so much of how far it is already.
const FAR: f64 = 40_000.0;
const STEP: f64 = 0.02;
/// What grows is told of so near, m.
const GROWS: f64 = 60.0;

/// Told of the middle of the view, or of a place of the window (`at`, px; `seen`: the view's size, where it begins).
pub fn what(f: &mut Flown, at: Option<[f64; 2]>, ([w, h], from): ([u32; 2], [f32; 2])) -> String {
    let (eye, ahead) = f.looks();
    let way = at.map_or(ahead, |[x, y]| {
        // (The view's own right and up, level across: a leaning ship's lean left out.)
        let focal = f64::from(w) / (2.0 * f64::from(f.wide()));
        let [r, u] = [(x - f64::from(from[0]) - 0.5 * f64::from(w)) / focal, (0.5 * f64::from(h) - y + f64::from(from[1])) / focal];
        let flat = ahead[0].hypot(ahead[2]).max(1e-9);
        let right = [-ahead[2] / flat, 0.0, ahead[0] / flat];
        let up = [-ahead[0] / flat * ahead[1], flat, -ahead[2] / flat * ahead[1]];
        unit(core::array::from_fn(|k| ahead[k] + r * right[k] + u * up[k]))
    });
    let mut out = Vec::new();
    if let Some((part, off)) = super::round::looked(f).filter(|_| at.is_none()) {
        out.push(format!("{}, {off:.1} m off", super::round::named(f.craft(), part)));
    }
    let place = f.over.place().clone();
    let (chart, radius) = (f.over.under.chart, f.over.radius());
    let (mut ground, mut own) = (Ground::new(place.mapped.map.size), Own::default());
    // (Its top there, its water's where it is wet; the world's own roundness taken off, as it falls away from the eye's level.)
    let mut top = |t: f64| -> Option<(f64, V3)> {
        let d = chart.way([eye[0] + t * way[0], eye[2] + t * way[2]], radius);
        let (bed, water) = if ground.hold_own(&place, d, &mut own) { ground.wet(&place, d) } else { return None };
        let flat = t * way[0].hypot(way[2]);
        Some((bed + water.max(0.0) - flat * flat / (2.0 * radius), d))
    };
    let (mut t, mut before, mut met) = (0.0, 0.0, None);
    while t < FAR {
        let Some((high, _)) = top(t) else { break };
        if eye[1] + t * way[1] <= high {
            // (Between the last over it and this one.)
            let (mut a, mut b) = (before, t);
            for _ in 0..24 {
                let m = 0.5 * (a + b);
                *(if top(m).is_some_and(|(high, _)| eye[1] + m * way[1] <= high) { &mut b } else { &mut a }) = m;
            }
            met = top(b).map(|(_, d)| (b, d));
            break;
        }
        before = t;
        t += (STEP * t).max(0.2);
    }
    if let Some((name, off, tall)) = grows(&place, &chart, (eye, way), met.map_or(GROWS, |m| m.0 + 1.0).min(GROWS)) {
        out.push(format!("{name}, {tall:.1} m tall, {off:.1} m off"));
    }
    let flat = way[0].hypot(way[2]);
    let to = met.map_or(GROWS, |m| m.0).min(GROWS);
    if flat > 0.1
        && let Some(it) = Meets::of(f).between(f, [eye[0], eye[1] - 1.0, eye[2]], [eye[0] + to * way[0], eye[2] + to * way[2]])
    {
        out.push(format!("{it} stands that way"));
    }
    out.push(met.map_or_else(|| "no ground that way".into(), |(off, d)| lies(&place, (&mut ground, d), off)));
    out.join("\n")
}

/// The ground at a place, in words.
fn lies(p: &Placed, (ground, d): (&mut Ground, V3), off: f64) -> String {
    let mut own = Own::default();
    if !ground.hold_own(p, d, &mut own) {
        return "its ground could not be read".into();
    }
    let (h, covers) = (ground.here(p, d), ground.covers(p, d, 2.0));
    let mut shares: Vec<(f32, usize)> = covers.shares.iter().copied().enumerate().map(|(k, s)| (s, k)).filter(|s| s.0 > 0.05).collect();
    shares.sort_by(|a, b| b.0.total_cmp(&a.0));
    let whole: f32 = shares.iter().map(|s| s.0).sum::<f32>().max(1e-6);
    let covers = shares.iter().map(|(s, k)| format!("{} {:.0} %", world::tried::ground(COVERS[*k]), 100.0 * s / whole)).collect::<Vec<_>>().join(", ");
    let mut out = format!("the ground, {off:.1} m off, at {}: {covers}", told(p, d));
    if shares.is_empty() {
        out += &world::tried::ground(h.cover);
    }
    out += &format!(
        "; {:.0} m over the {}, slope {:.0}\u{b0}",
        h.bed - p.globe.land[0],
        if p.mapped.map.kit.no_water > 0.5 { "map's level" } else { "sea" },
        f64::from(h.slope).atan().to_degrees()
    );
    out += &match (h.water > 0.0, h.sea, h.river.filter(|r| r.away() <= 0.0)) {
        (false, ..) => format!("; dry, its water {:.1} m under", -h.water),
        (_, true, _) => format!("; under the sea, {:.1} m deep", h.water),
        (_, _, Some(r)) => format!("; under a river {:.0} m wide, {:.1} m deep", 2.0 * r.half, h.water),
        _ => format!("; under standing water, {:.1} m deep", h.water),
    };
    if let Some(r) = h.river.filter(|r| r.away() > 0.0) {
        out += &format!("; a river {:.0} m wide, {:.0} m off", 2.0 * r.half, r.away());
    }
    out += &format!("; {:.0} \u{b0}C in summer, {:.0} in winter, {:.2} m of rain a year", h.summer, h.summer - 2.0 * h.half, h.rain);
    out
}

/// The nearest plant or stone the way one looks passes through: its name, how far, how tall, m.
fn grows(p: &Placed, chart: &world::moment::Chart, (eye, way): (V3, V3), to: f64) -> Option<(String, f64, f64)> {
    let all = kinds(p);
    if all.is_empty() {
        return None;
    }
    let (flat, radius) = (way[0].hypot(way[2]).max(1e-3), p.globe.radius);
    let mut best: Option<(String, f64, f64)> = None;
    // (Its axis against the way, seen from above: then how high the way passes there. A tree's crown is wider than its trunk.)
    let mut puts = |kind: Kinds, [x, z]: [f64; 2], foot: f64, tall: f64| {
        let (dx, dz) = (x - eye[0], z - eye[2]);
        let t = (dx * way[0] + dz * way[2]) / (flat * flat);
        let aside = (dx * way[2] - dz * way[0]).abs() / flat;
        let up = eye[1] + t * way[1] - foot;
        let wide = if !matches!(kind, Kinds::Tree(..)) {
            0.5 * tall
        } else if up > 0.35 * tall {
            0.2 * tall
        } else {
            0.03 * tall
        };
        if t > 0.0 && t < to && aside < wide && (0.0..tall).contains(&up) && best.as_ref().is_none_or(|b| t < b.1) {
            let of = |k: &&(String, Kinds)| match (k.1, kind) {
                (Kinds::Tree(a, _), Kinds::Tree(b, _)) => a == b,
                (a, b) => a == b,
            };
            best = all.iter().find(of).map(|(name, _)| (name.clone(), t, tall));
        }
    };
    let (size, near) = (p.mapped.map.size, |t: f64| chart.way([eye[0] + t * way[0], eye[2] + t * way[2]], radius));
    let mut woods = Woods::new(size);
    woods.hold(p, near(0.5 * to), 0.5 * to + 10.0, 9);
    for t in woods.standing() {
        let (kind, age) = (t.tree / AGES, t.tree % AGES);
        if let Some(Kinds::Tree(_, tall)) = all.iter().map(|k| k.1).find(|k| matches!(k, Kinds::Tree(n, _) if *n == kind)) {
            puts(Kinds::Tree(kind, tall), t.on(p, chart).0, t.foot, AGED[age] * t.size * tall);
        }
    }
    for what in [What::Big, What::Small] {
        let mut strewn = Strewn::new(size, what);
        strewn.hold(p, near(0.5 * to), 0.5 * to + 3.0, 16);
        strewn.lying().for_each(|t| puts(Kinds::Thing(t.kind), t.on(p, chart).0, t.foot, t.size));
    }
    best
}
fn unit(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / l)
}
