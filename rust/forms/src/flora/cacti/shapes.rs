//! The low cacti's shapes (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): a barrel's ribbed tube and its crown, a mound of
//! globes and their tubercles on Vogel's angle, a cholla's joints in whorls, a prickly pear's chain of pads; each laid into a level's mesh.

use super::*;

/// `v` turned `a` radians round the axis `k`.
pub(super) fn turn(v: V3, k: V3, a: f64) -> V3 {
    add(add(mul(v, cos(a)), mul(cross(k, v), sin(a))), mul(k, dot(k, v) * (1.0 - cos(a))))
}
/// A way across `way`, the same for a tube along it.
pub(super) fn side_of(way: V3) -> V3 {
    unit(cross(way, if way[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }))
}
/// A triangle of its skin, unless it has no area.
pub(super) fn face(m: &mut Mesh, p: [V3; 3], uv: [Uv; 3], col: V3, mat: f64, n: [V3; 3]) {
    if length(cross(sub(p[1], p[0]), sub(p[2], p[0]))) > 1e-12 {
        m.tri(p, uv, col, mat, Some(n), None);
    }
}

/// A ring round a stem: its middle, the way the stem runs, a way across it, its radius (0: the stem's tip, a point), metres along it, how far
/// its skin's light is tilted up the stem (as it narrows).
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    at: V3,
    way: V3,
    side: V3,
    r: f64,
    along: f64,
    narrows: f64,
}
impl Ring {
    fn out(&self, a: f64) -> V3 {
        add(mul(self.side, cos(a)), mul(cross(self.way, self.side), sin(a)))
    }
    fn round(&self, a: f64, r: f64) -> V3 {
        add(self.at, mul(self.out(a), r))
    }
}
/// Each ring's tilt, by how fast the stem narrows there.
pub(super) fn narrowing(rings: &mut [Ring]) {
    let n = rings.len();
    for i in 0..n {
        let (a, b) = (rings[i.saturating_sub(1)], rings[(i + 1).min(n - 1)]);
        let ds = b.along - a.along;
        rings[i].narrows = if ds > 0.0 { ((a.r - b.r) / ds).clamp(-1.0, 3.0) } else { 0.0 };
    }
}

/// How its skin is painted: a ribbed cactus's, so many ribs round it (uv.x counts them); dotted in metres (a pad's, a cholla's joints, a head's
/// tubercles painted); plain (under tubercles that are made).
#[derive(Clone, Copy)]
pub(super) enum Skin {
    Ribs(f64),
    Dotted,
    Plain,
}

/// A ribbed stem along its rings: each span a band of flanks, crest to valley and back, each lit by its own normal (three-quarters its own, a
/// quarter outward, tilted up as it narrows); its tip a fan; uv.x counts ribs (a crest at each whole one), uv.y metres along.
pub(super) fn ribbed(m: &mut Mesh, rings: &[Ring], ribs: u32, deep: f64, col: V3) {
    let star = |ring: &Ring| -> Vec<V3> { (0..=2 * ribs).map(|j| ring.round(PI * f64::from(j) / f64::from(ribs), ring.r * if j % 2 == 0 { 1.0 } else { 1.0 - deep })).collect() };
    let flanks = |ring: &Ring, at: &[V3]| -> Vec<V3> {
        at.windows(2)
            .map(|w| {
                let out = unit(sub(mul(add(w[0], w[1]), 0.5), ring.at));
                let own = unit(cross(sub(w[1], w[0]), ring.way));
                let own = if dot(own, out) < 0.0 { mul(own, -1.0) } else { own };
                unit(add(add(mul(own, 0.75), mul(out, 0.25)), mul(ring.way, ring.narrows)))
            })
            .collect()
    };
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let pa = star(a);
        let na = flanks(a, &pa);
        if b.r == 0.0 {
            for j in 0..2 * ribs as usize {
                let (u0, u1) = (j as f64 / 2.0, (j + 1) as f64 / 2.0);
                face(m, [pa[j], pa[j + 1], b.at], [[u0, a.along], [u1, a.along], [0.5 * (u0 + u1), b.along]], col, mat::CACTUS, [na[j], na[j], b.way]);
            }
            continue;
        }
        let pb = star(b);
        let nb = flanks(b, &pb);
        for j in 0..2 * ribs as usize {
            let (u0, u1) = (j as f64 / 2.0, (j + 1) as f64 / 2.0);
            face(m, [pa[j], pa[j + 1], pb[j + 1]], [[u0, a.along], [u1, a.along], [u1, b.along]], col, mat::CACTUS, [na[j], na[j], nb[j]]);
            face(m, [pa[j], pb[j + 1], pb[j]], [[u0, a.along], [u1, b.along], [u0, b.along]], col, mat::CACTUS, [na[j], nb[j], nb[j]]);
        }
    }
}
/// A smooth stem of so many sides along its rings, its tip a fan; lit round it, tilted up as it narrows.
pub(super) fn smooth(m: &mut Mesh, rings: &[Ring], sides: u32, skin: Skin, col: V3) {
    let mat = if matches!(skin, Skin::Ribs(_)) { mat::CACTUS } else { mat::PADS };
    let corner = |ring: &Ring, k: u32| -> (V3, V3, Uv) {
        let share = f64::from(k) / f64::from(sides);
        let out = ring.out(TAU * share);
        let u = match skin {
            Skin::Ribs(ribs) => ribs * share,
            Skin::Dotted => TAU * ring.r * share,
            Skin::Plain => 0.0,
        };
        let v = if matches!(skin, Skin::Plain) { 0.0 } else { ring.along };
        (add(ring.at, mul(out, ring.r)), unit(add(out, mul(ring.way, ring.narrows))), [u, v])
    };
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for k in 0..sides {
            let (p0, p1) = (corner(a, k), corner(a, k + 1));
            if b.r == 0.0 {
                let tip = [0.5 * (p0.2[0] + p1.2[0]), if matches!(skin, Skin::Plain) { 0.0 } else { b.along }];
                face(m, [p0.0, p1.0, b.at], [p0.2, p1.2, tip], col, mat, [p0.1, p1.1, b.way]);
                continue;
            }
            let (q0, q1) = (corner(b, k), corner(b, k + 1));
            face(m, [p0.0, p1.0, q1.0], [p0.2, p1.2, q1.2], col, mat, [p0.1, p1.1, q1.1]);
            face(m, [p0.0, q1.0, q0.0], [p0.2, q1.2, q0.2], col, mat, [p0.1, q1.1, q0.1]);
        }
    }
}
/// The spines on a span's crests: a fringe card on each (a twig's, fine and cut out, in its spines' colour), half in the flesh, `wide` out of it.
pub(super) fn fins(m: &mut Mesh, (a, b): (&Ring, &Ring), ribs: u32, wide: f64, col: V3) {
    for i in 0..ribs {
        let t = TAU * f64::from(i) / f64::from(ribs);
        let (ca, cb, oa, ob) = (a.round(t, a.r), b.round(t, b.r), a.out(t), b.out(t));
        let p = [sub(ca, mul(oa, wide)), sub(cb, mul(ob, wide)), add(cb, mul(ob, wide)), add(ca, mul(oa, wide))];
        m.quad(p, [[0.0, -1.0], [1.0, -1.0], [1.0, 1.0], [0.0, 1.0]], col, mat::TWIG, Some([oa, ob, ob, oa]));
    }
}
/// How far a fringe card reaches, for spines so long (its fine lines reach some 0.7 of its half-width).
pub(super) fn fringe(spines: f64) -> f64 {
    (0.012 + 0.07 * spines) / 0.7
}
/// A bud card from a to b, so wide either side, facing `up`: flowers or fruit as its year says, three along it, else nothing.
pub(super) fn bud(m: &mut Mesh, l: &mut Level, (a, b): (V3, V3), wide: f64, up: V3) {
    let own = l.own(mat::BUD);
    card(m, &[a, b], |_| wide, up, [1.0; 3], own, |_| up);
}
/// A ring of bud cards round a ring, so many chords: a crown of flowers.
pub(super) fn crown(m: &mut Mesh, l: &mut Level, ring: &Ring, cards: u32, wide: f64, turned: f64) {
    for k in 0..cards {
        let (a0, a1) = (turned + TAU * f64::from(k) / f64::from(cards), turned + TAU * f64::from(k + 1) / f64::from(cards));
        let up = unit(add(ring.way, mul(ring.out(0.5 * (a0 + a1)), 0.7)));
        bud(m, l, (ring.round(a0, ring.r), ring.round(a1, ring.r)), wide, up);
    }
}

/// A barrel's axis at so far along it: its lean from 0.55 of it at its foot to all of it at its tip, to +z (it bends to the sun as it grows).
pub(super) fn axis(lean: f64, long: f64, s: f64) -> (V3, V3) {
    let (t0, k) = (0.55 * lean, 0.45 * lean / long);
    let t = t0 + k * s;
    let at = if k.abs() < 1e-9 { [0.0, s * cos(t0), s * sin(t0)] } else { [0.0, (sin(t) - sin(t0)) / k, (cos(t0) - cos(t)) / k] };
    (at, [0.0, cos(t), sin(t)])
}
/// A barrel: a short ribbed tube of 3 to 5 spans, fuller at its middle, a low dome; fins on every second span's crests (every one, thick-spined);
/// a ring of flowers round its crown. Its middle level a smooth tube of 8 sides over half the spans, its ribs painted.
pub(super) fn barrel(g: &LowCactus, l: &mut Level) -> Mesh {
    let mut m = Mesh { out: Vec::new(), bark: g.skin };
    let (r, long) = (0.5 * g.part, g.long);
    let dome = 0.3 * r;
    let body = long - dome;
    let spans = (3.0 + round((g.shape - 2.0) / 2.0)).clamp(3.0, 5.0) as usize;
    let fat = |t: f64| r * (0.84 + 0.16 * sin(PI * (0.15 + 0.85 * t)));
    let ring = |s: f64, rr: f64| {
        let (at, way) = axis(g.lean, long, s);
        Ring { at, way, side: [1.0, 0.0, 0.0], r: rr, along: s, narrows: 0.0 }
    };
    let mut rings: Vec<Ring> = (0..=spans).map(|i| ring(body * i as f64 / spans as f64, fat(i as f64 / spans as f64))).collect();
    for phi in [0.55f64, 1.1] {
        rings.push(ring(body + dome * sin(phi), fat(1.0) * cos(phi)));
    }
    rings.push(ring(long, 0.0));
    narrowing(&mut rings);
    let flowers = rings[spans + 2];
    if l.mid {
        let kept: Vec<Ring> = rings.iter().enumerate().filter(|(i, _)| (*i <= spans && (i % 2 == 0 || *i == spans)) || *i > spans + 1).map(|(_, r)| *r).collect();
        smooth(&mut m, &kept, 8, Skin::Ribs(f64::from(g.ribs)), g.skin);
        crown(&mut m, l, &flowers, 4, 0.035, 0.3);
        return m;
    }
    ribbed(&mut m, &rings, g.ribs, g.deep, g.skin);
    let every = if g.spines > 0.45 { 1 } else { 2 };
    for i in (0..spans).step_by(every) {
        fins(&mut m, (&rings[i], &rings[i + 1]), g.ribs, fringe(g.spines), g.spine);
    }
    crown(&mut m, l, &flowers, 6, 0.03, 0.3);
    m
}

/// A head of a mound: its foot's middle, its axis, a way across, its radius and height.
pub(super) struct Head {
    at: V3,
    way: V3,
    side: V3,
    pub(super) r: f64,
    pub(super) h: f64,
}
/// A *Mammillaria*'s tubercle's radius at the head's foot, of the head's radius (smaller up to its apex).
pub(super) const TUBERCLE: f64 = 0.19;
/// A head's outline from its foot (0) to its apex (a quarter turn): a rounded column, radius and height.
pub(super) fn outline(r: f64, h: f64, phi: f64) -> (f64, f64) {
    (r * pow(cos(phi).max(0.0), 0.667), h * pow(sin(phi).max(0.0), 0.667))
}
/// Its normal there, out and up.
pub(super) fn outline_normal(r: f64, h: f64, phi: f64) -> (f64, f64) {
    let e = 1e-3;
    let (a, b) = (outline(r, h, (phi - e).max(0.0)), outline(r, h, (phi + e).min(FRAC_PI_2)));
    let (dr, dy) = (b.0 - a.0, b.1 - a.1);
    let l = length([dr, dy]).max(1e-12);
    (dy / l, -dr / l)
}
/// A head's rings at so many places of its outline, its apex the last.
pub(super) fn head_rings(h: &Head, phis: &[f64]) -> Vec<Ring> {
    phis.iter()
        .map(|phi| {
            let (rho, y) = outline(h.r, h.h, *phi);
            let (nr, ny) = outline_normal(h.r, h.h, *phi);
            let rho = if *phi >= FRAC_PI_2 { 0.0 } else { rho };
            Ring { at: add(h.at, mul(h.way, y)), way: h.way, side: h.side, r: rho, along: y, narrows: (ny / nr.max(0.05)).min(20.0) }
        })
        .collect()
}
/// The tubercles of a head of radius `r` and height `h`, by Vogel's angle from its foot up: each turned 137.5° from the last and pushed up its
/// head to the first place where it touches none before it (Fowler's collision model), till there is no room left under the apex or `most` are
/// placed. Their middles (its foot's middle 0, its axis y) and radii.
pub fn tubercles_on(r: f64, h: f64, size: f64, most: usize) -> Vec<(V3, f64)> {
    placed_on(r, h, size, most).into_iter().map(|p| (p.0, p.1)).collect()
}
/// The same, with where on its outline each lies (0 its foot, a quarter turn its apex).
pub(super) fn placed_on(r: f64, h: f64, size: f64, most: usize) -> Vec<(V3, f64, f64)> {
    let mut placed: Vec<(V3, f64, f64)> = Vec::new();
    let top = FRAC_PI_2 - 0.06;
    for i in 0..most {
        let t = GOLDEN * i as f64;
        let mut phi = placed.last().map_or(0.04, |p| (p.2 - 0.35).max(0.04));
        loop {
            if phi > top {
                return placed;
            }
            let (rho, y) = outline(r, h, phi);
            let (at, own) = ([rho * cos(t), y, rho * sin(t)], size * (0.55 + 0.45 * cos(phi)));
            if placed.iter().all(|(p, q, _)| length(sub(*p, at)) >= q + own) {
                placed.push((at, own, phi));
                break;
            }
            phi += 0.01;
        }
    }
    placed
}
/// The mound's heads: on Vogel's spiral round its middle, packed, the middle ones raised and tallest, the outer ones leaning out.
pub(super) fn heads_of(g: &LowCactus) -> Vec<Head> {
    let mut s = Stream::new(g.seed, MODEL);
    let (n, r) = (g.parts as usize, 0.5 * g.part);
    let c = 0.97 * r;
    let disc = c * sqrt(n as f64);
    let rise = 0.22 * disc;
    (0..n)
        .map(|i| {
            let rho = c * sqrt(i as f64 + 0.5);
            let a = GOLDEN * i as f64 + 0.25 * (s.share() - 0.5);
            let t = rho / disc;
            let out = [cos(a), 0.0, sin(a)];
            let way = unit(add([0.0, 1.0, 0.0], mul(out, 0.55 * t)));
            let (wide, high) = (0.9 + 0.2 * s.share(), 0.85 + 0.3 * s.share());
            Head { at: [rho * cos(a), rise * (1.0 - t * t) - 0.12 * r, rho * sin(a)], way, side: side_of(way), r: r * wide, h: g.part * g.shape * (1.0 - 0.3 * t) * high }
        })
        .collect()
}
/// Triangles a head may have: what is left of the aim, after so many flowers' triangles each for the first 12 heads, shared.
pub(super) fn budget(heads: usize, aim: f64, flower: usize) -> f64 {
    (aim - (flower * heads.min(12)) as f64 * 2.0) / heads as f64
}
/// A painted head's sides and rings, the finest within so many triangles: S × (2P − 3).
pub(super) const LADDER: [(u32, usize); 9] = [(10, 5), (8, 4), (6, 4), (6, 3), (5, 3), (4, 3), (5, 2), (4, 2), (3, 2)];
pub(super) fn painted(per: f64) -> (u32, usize) {
    LADDER.iter().copied().find(|(s, p)| f64::from(*s) * (2 * *p - 3) as f64 <= per).unwrap_or((3, 2))
}
/// A tubercled head's body (8 sides, 4 rings: 40), and how many tubercles of 3 triangles it may have; none under 12.
pub(super) fn tubercled(per: f64) -> Option<usize> {
    let most = ((per - 40.0) / 3.0).floor().min(89.0);
    (most >= 12.0).then_some(most as usize)
}
/// Globes: a mound of heads. A *Mammillaria*'s each a body with its tubercles made, where its triangles allow (else painted dotted), a ring of
/// small flowers round its apex; a hedgehog's each a short ribbed column (else painted ribbed), big flowers near its top. Its middle level the heads
/// painted, the fewest sides.
pub(super) fn globes(g: &LowCactus, l: &mut Level) -> Mesh {
    let mut m = Mesh { out: Vec::new(), bark: g.skin };
    let heads = heads_of(g);
    let (aim, cards) = if l.mid { (MID_AIM, 2) } else { (FULL_AIM, 3) };
    let per = budget(heads.len(), aim, cards);
    let ribs = f64::from(g.ribs);
    let flower: f64 = if g.ribs == 0 { 0.012 } else { 0.03 };
    for (i, h) in heads.iter().enumerate() {
        let ribbed_cost = 10.0 * ribs;
        match (g.ribs, l.mid) {
            (0, false) if tubercled(per).is_some() => {
                smooth(&mut m, &head_rings(h, &[0.0, 0.5, 1.0, FRAC_PI_2]), 8, Skin::Plain, g.skin);
                let other = cross(h.way, h.side);
                let world = |p: V3| add(h.at, add(add(mul(h.side, p[0]), mul(h.way, p[1])), mul(other, p[2])));
                for (at, rad, phi) in placed_on(h.r, h.h, TUBERCLE * h.r, tubercled(per).unwrap_or(0)) {
                    let rho = length([at[0], at[2]]).max(1e-9);
                    let (nr, ny) = outline_normal(h.r, h.h, phi);
                    let n = unit(add(mul(add(mul(h.side, at[0] / rho), mul(other, at[2] / rho)), nr), mul(h.way, ny)));
                    let p = world(at);
                    let t1 = side_of(n);
                    let t2 = cross(n, t1);
                    let base: Vec<V3> = (0..3)
                        .map(|k| add(sub(p, mul(n, 0.2 * rad)), mul(add(mul(t1, cos(TAU * f64::from(k) / 3.0)), mul(t2, sin(TAU * f64::from(k) / 3.0))), 0.95 * rad)))
                        .collect();
                    let tip = add(p, mul(n, 1.05 * rad));
                    for k in 0..3 {
                        let (a, b) = (base[k], base[(k + 1) % 3]);
                        let (na, nb) = (unit(add(mul(unit(sub(a, p)), 0.7), mul(n, 0.5))), unit(add(mul(unit(sub(b, p)), 0.7), mul(n, 0.5))));
                        face(&mut m, [a, b, tip], [[0.0, 0.0], [0.035, 0.0], [0.0175, 0.0175]], g.skin, mat::PADS, [na, nb, n]);
                    }
                }
            }
            (r, false) if r > 0 && per >= ribbed_cost => ribbed(&mut m, &head_rings(h, &[0.0, 0.7, 1.2, FRAC_PI_2]), g.ribs, g.deep, g.skin),
            _ => {
                let (sides, rings) = painted(per);
                let phis: Vec<f64> = (0..rings).map(|k| FRAC_PI_2 * k as f64 / (rings - 1) as f64).collect();
                smooth(&mut m, &head_rings(h, &phis), sides, if g.ribs == 0 { Skin::Dotted } else { Skin::Ribs(ribs) }, g.skin);
            }
        }
        if i < 12 {
            let ring = head_rings(h, &[1.15])[0];
            crown(&mut m, l, &ring, cards as u32, f64::min(flower, 0.25 * h.r), 0.7 * i as f64);
        }
    }
    m
}

/// How far a cholla's coat of spines stands out over its young stems, where it hides them whole, m: its spines are 2 to 3 cm long and all but hide them
/// (F176), so that a joint is seen as thick as its coat, not as its stem.
const COAT: f64 = 0.02;
/// How a cholla's stem thickens with the joints it carries: as their number to this (~: a trunk of some 10 cm under a plant of 2.5 m, 25 on the
/// largest canes, F176).
const CARRIES: f64 = 0.28;
/// The thickest a young stem is under its coat, and a trunk, m (their radii): 3 to 6 cm across, however tall the plant (but no thinner than a twelfth
/// of a joint's length, where a weak pull stretches it); 25 on the largest canes (F176).
const YOUNG: f64 = 0.03;
const TRUNK: f64 = 0.12;
/// A joint of a cholla: from a to b, its radius, its coat of spines in it; whether it is a tip (its flowers, its end closed) or lies dropped on the ground.
pub(super) struct Joint {
    pub(super) a: V3,
    pub(super) b: V3,
    pub(super) r: f64,
    tip: bool,
    lying: bool,
}
/// How high a cholla's trunk is before it forks, of its height; how much of its joints its stems may take, the rest at their sides.
const TRUNK_TO: f64 = 0.2;
const STEMS_TAKE: f64 = 0.62;
/// A cholla's joints: a short trunk that forks low into two to four stems (a tall one's fewer: F176, a jumping cholla's branches low), each climbing
/// joint on joint to its height, bent out, then up; then joints at their sides, from the fork to the top, some with one of their own; a few dropped
/// round its foot; laid out to its height. (Grown by whorls at its tips, a tall one had spent its joints low: its crown was short, and its trunk
/// bare to two thirds of it once laid out, a small tree.) Its joints as long as its stems ask, where they are too few for so high; each as thick as
/// what it carries asks, and its coat of spines, worn off the old ones.
pub(super) fn joints_of(g: &LowCactus) -> Vec<Joint> {
    let mut s = Stream::new(g.seed, MODEL);
    let dropped = 2 + (s.share() * 5.0) as usize;
    let most = (g.parts as usize).saturating_sub(dropped).max(8);
    // (How long its joints are so that so many stems reach its height with their share of them; the fewer stems the higher it is.)
    let asked = |stems: f64| g.long * (TRUNK_TO + stems * (1.0 - TRUNK_TO) / 0.86) / (STEMS_TAKE * most as f64);
    let stems = [4.0, 3.0].into_iter().find(|n| asked(*n) <= 1.15 * g.part).unwrap_or(2.0);
    let long = g.part.max(asked(stems));
    let rad = 0.5 * long * g.shape;
    let mut out: Vec<Joint> = Vec::new();
    // (Which each grows from; how many each carries, itself with them.)
    let mut from_: Vec<Option<usize>> = Vec::new();
    let mut put = |out: &mut Vec<Joint>, from: Option<usize>, dir: V3, far: f64, r: f64| {
        let a = from.map_or([0.0; 3], |f: usize| out[f].b);
        if let Some(f) = from {
            out[f].tip = false;
        }
        from_.push(from);
        out.push(Joint { a, b: add(a, mul(dir, far)), r, tip: true, lying: false });
        out.len() - 1
    };
    let mut foot = None;
    for _ in 0..((TRUNK_TO * g.long / long).round() as usize).max(1) {
        let dir = unit([0.16 * (s.share() - 0.5), 1.0, 0.16 * (s.share() - 0.5)]);
        foot = Some(put(&mut out, foot, dir, long * s.between(0.9, 1.1), rad));
    }
    // (Its stems, a joint each in turn, so that none goes without.)
    let turned = s.share() * TAU;
    let mut heads: Vec<(Option<usize>, f64, f64)> =
        (0..stems as usize).map(|i| (foot, turned + TAU * i as f64 / stems + 0.5 * (s.share() - 0.5), g.long * if i == 0 { 1.0 } else { s.between(0.72, 0.97) })).collect();
    let mut nodes: Vec<(usize, f64)> = Vec::new();
    let mut step = 0;
    while !heads.is_empty() && out.len() < most {
        heads.retain_mut(|(from, az, to)| {
            let at = from.map_or(0.0, |f| out[f].b[1]);
            if at + 0.45 * long >= *to || out.len() >= most {
                return false;
            }
            // (Out at the fork, up from there, never quite straight.)
            let lean = if step == 0 { s.between(0.75, 1.0) } else { s.between(0.12, 0.5) };
            *az += 0.9 * (s.share() - 0.5);
            let k = put(&mut out, *from, [sin(lean) * cos(*az), cos(lean), sin(lean) * sin(*az)], long * s.between(0.88, 1.12), rad);
            nodes.push((k, *az));
            *from = Some(k);
            true
        });
        step += 1;
    }
    // (At their sides, spread over all their joints from the fork up, then on those.)
    let mut k = 0;
    while out.len() < most && !nodes.is_empty() {
        let (from, az) = nodes[(k * 5 + 1) % nodes.len()];
        let (side, lean) = (az + if s.share() < 0.5 { 1.0 } else { -1.0 } * s.between(0.7, 2.3), s.between(0.65, 1.15));
        let new = put(&mut out, Some(from), [sin(lean) * cos(side), cos(lean), sin(lean) * sin(side)], long * s.between(0.6, 0.95), 0.92 * rad);
        if s.share() < 0.4 {
            nodes.push((new, side));
        }
        k += 1;
    }
    // (Laid out to its height: what tops it, its highest joint's end.)
    let top = out.iter().map(|j| j.b[1] + j.r).fold(0.0, f64::max).max(1e-6);
    let k = g.long / top;
    let mut carried = vec![1.0f64; out.len()];
    for i in (0..out.len()).rev() {
        if let Some(f) = from_[i] {
            carried[f] += carried[i];
        }
    }
    let coat = |n: f64| COAT * clamp(g.spines / 0.7) / (1.0 + 0.05 * (n - 1.0));
    let young = YOUNG.max(long * k / 12.0);
    for (j, n) in out.iter_mut().zip(&carried) {
        (j.a, j.b, j.r) = (mul(j.a, k), mul(j.b, k), ((j.r * k).min(young) * pow(*n, CARRIES) + coat(*n)).min(TRUNK));
    }
    // (The joints it has dropped, lying round its foot: they root, as a teddy-bear cholla's do.)
    let spread = out.iter().map(|j| length([j.b[0], j.b[2]])).fold(0.0, f64::max).max(2.0 * long);
    for _ in 0..dropped {
        let (a, d, far, len) = (s.share() * TAU, s.share() * TAU, s.between(0.3, 0.9) * spread, long * k * s.between(0.7, 1.0));
        let r = (rad * k).min(young) + coat(1.0);
        let mid = [far * cos(a), r, far * sin(a)];
        let half = mul([cos(d), 0.0, sin(d)], 0.5 * len);
        out.push(Joint { a: sub(mid, half), b: add(mid, half), r, tip: false, lying: true });
    }
    out
}
/// A cholla: its joints, each a club, narrow where it grows from the last, painted dotted; a halo of spines, two crossed fringe cards a joint (one, thinly
/// spined); flowers at its tips. Its middle level each joint a three-sided tube, a flower card every second tip.
pub(super) fn cholla(g: &LowCactus, l: &mut Level) -> Mesh {
    let mut m = Mesh { out: Vec::new(), bark: g.skin };
    let joints = joints_of(g);
    let sides = if l.mid { 3 } else { 6 };
    let mut tips = 0;
    for j in &joints {
        let way = unit(sub(j.b, j.a));
        let side = side_of(way);
        let long = length(sub(j.b, j.a));
        let ring = |at: V3, r: f64, along: f64| Ring { at, way, side, r, along, narrows: 0.0 };
        let mut rings = if l.mid {
            vec![ring(j.a, 0.9 * j.r, 0.0), ring(j.b, 0.9 * j.r, long)]
        } else {
            vec![ring(j.a, 0.72 * j.r, 0.0), ring(add(j.a, mul(sub(j.b, j.a), 0.4)), j.r, 0.4 * long), ring(j.b, if j.tip || j.lying { 0.78 } else { 0.9 } * j.r, long)]
        };
        if !l.mid && (j.tip || j.lying) {
            rings.push(ring(add(j.b, mul(way, 0.55 * j.r)), 0.0, long + 0.55 * j.r));
        }
        narrowing(&mut rings);
        smooth(&mut m, &rings, sides, Skin::Dotted, g.skin);
        let other = cross(way, side);
        if !l.mid {
            let wide = (j.r + 0.006 + 0.03 * g.spines) / 0.7;
            card(&mut m, &[j.a, j.b], |_| wide, other, g.spine, mat::TWIG, |_| other);
            if g.spines >= 0.3 {
                card(&mut m, &[j.a, j.b], |_| wide, side, g.spine, mat::TWIG, |_| side);
            }
        }
        if j.tip {
            tips += 1;
            if !l.mid || tips % 2 == 1 {
                let f = 0.03f64.min(1.5 * j.r);
                bud(&mut m, l, (sub(j.b, mul(side, 1.5 * f)), add(j.b, mul(side, 1.5 * f))), f, other);
            }
        }
    }
    m
}

/// A pad: its middle, the way it runs (from where it grew to its tip), the way it faces, its half-length and half-width; whether it is a tip.
pub(super) struct Pad {
    c: V3,
    d: V3,
    n: V3,
    a: f64,
    b: f64,
    tip: bool,
}
impl Pad {
    fn across(&self) -> V3 {
        unit(cross(self.d, self.n))
    }
    /// A point of its rim: 0 its tip, a half turn its foot; widest towards its tip, narrow at its foot (obovate).
    fn rim(&self, t: f64) -> V3 {
        add(self.c, add(mul(self.d, self.a * cos(t)), mul(self.across(), self.b * sin(t) * (0.82 + 0.18 * cos(t)))))
    }
}
/// A prickly pear's pads: one to three from the ground, each next from the last one's rim (near its tip, aside if two), facing east and west
/// with some twist, rising (the more the taller it grows), breadth first till its height or its pads are reached; laid out to its height.
pub(super) fn pads_of(g: &LowCactus) -> Vec<Pad> {
    let mut s = Stream::new(g.seed, MODEL);
    let up = [0.0, 1.0, 0.0];
    let lift = 0.1 + 0.4 * clamp(g.long / 2.0);
    let most = (g.parts as usize).min(42);
    let mut out: Vec<Pad> = Vec::new();
    let made = |at: V3, d: V3, n: V3, s: &mut Stream| -> Pad {
        let n = unit(n);
        let d = unit(sub(d, mul(n, dot(d, n))));
        let a = 0.5 * g.part * s.between(0.85, 1.15);
        Pad { c: add(at, mul(d, 0.92 * a)), d, n, a, b: a * g.shape, tip: true }
    };
    let bases = 1 + (s.share() * if g.long < 1.2 { 3.0 } else { 2.0 }) as usize;
    let mut grow = VecDeque::new();
    for i in 0..bases {
        let tw = 0.3 * (s.share() - 0.5) * 2.0;
        let n = [cos(tw), 0.0, sin(tw)];
        let lean = (s.between(0.2, 0.6) + 0.3 * (1.0 - lift)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let d = turn(up, n, lean);
        let at = [0.0, 0.0, 0.15 * g.part * (i as f64 - 0.5 * (bases - 1) as f64)];
        out.push(made(at, d, n, &mut s));
        grow.push_back(out.len() - 1);
    }
    while let Some(from) = grow.pop_front() {
        if out.len() >= most {
            break;
        }
        let k = 1 + usize::from(s.share() < 0.35);
        let (c, d, n) = (out[from].c, out[from].d, out[from].n);
        let top = c[1] + out[from].a * d[1].abs();
        if top >= g.long * 0.95 {
            continue;
        }
        for i in 0..k {
            if out.len() >= most {
                break;
            }
            let t = if k == 1 { s.between(-0.6, 0.6) } else { s.between(0.35, 1.05) * if i == 0 { 1.0 } else { -1.0 } };
            let at = add(mul(out[from].rim(t), 0.95), mul(c, 0.05));
            let d2 = unit(add(turn(d, n, 0.9 * t), mul(up, lift)));
            let n2 = turn(n, up, 0.35 * (s.share() - 0.5) * 2.0);
            out.push(made(at, d2, n2, &mut s));
            out[from].tip = false;
            grow.push_back(out.len() - 1);
        }
    }
    let top = out.iter().map(|p| (0..16).map(|k| p.rim(TAU * f64::from(k) / 16.0)[1]).fold(0.0, f64::max)).fold(0.0, f64::max).max(1e-6);
    let k = g.long / top;
    for p in &mut out {
        (p.c, p.a, p.b) = (mul(p.c, k), p.a * k, p.b * k);
    }
    out
}
/// A prickly pear: its pads each a lens, both faces a fan from its middle to its rim, painted dotted (uv metres on the pad); flowers then fruit on
/// the rims of its last pads, two crossed cards (one at its middle level, every second pad).
pub(super) fn pads(g: &LowCactus, l: &mut Level) -> Mesh {
    let mut m = Mesh { out: Vec::new(), bark: g.skin };
    let all = pads_of(g);
    let rim = if l.mid { 4 } else { 10 };
    let mut tips = 0;
    for p in &all {
        let across = p.across();
        let thick = 0.09 * p.b;
        let pts: Vec<V3> = (0..=rim).map(|k| p.rim(TAU * f64::from(k) / f64::from(rim))).collect();
        let uv = |q: V3| [dot(sub(q, p.c), across), dot(sub(q, p.c), p.d)];
        for side in [1.0, -1.0] {
            let n = mul(p.n, side);
            let mid = add(p.c, mul(n, thick));
            for k in 0..rim as usize {
                let (a, b) = (pts[k], pts[k + 1]);
                let (na, nb) = (unit(add(mul(n, 0.6), mul(unit(sub(a, p.c)), 0.8))), unit(add(mul(n, 0.6), mul(unit(sub(b, p.c)), 0.8))));
                let (q, r) = if side > 0.0 { (a, b) } else { (b, a) };
                let (nq, nr) = if side > 0.0 { (na, nb) } else { (nb, na) };
                face(&mut m, [mid, q, r], [uv(mid), uv(q), uv(r)], g.skin, mat::PADS, [n, nq, nr]);
            }
        }
        if p.tip {
            tips += 1;
            let top = p.rim(0.0);
            let w = 0.35 * p.b;
            if !l.mid {
                bud(&mut m, l, (sub(top, mul(across, 0.6 * p.b)), add(top, mul(across, 0.6 * p.b))), w, p.n);
                bud(&mut m, l, (sub(top, mul(p.n, 0.6 * p.b)), add(top, mul(p.n, 0.6 * p.b))), w, across);
            } else if tips % 2 == 1 {
                bud(&mut m, l, (sub(top, mul(across, 0.6 * p.b)), add(top, mul(across, 0.6 * p.b))), w, p.n);
            }
        }
    }
    m
}
