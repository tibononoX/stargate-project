// A bamboo's culms meshed: each a tube of a few sides, its nodes told by the numbers its corners carry, not by rings (its paint draws them); its branches
// from its nodes, on one side and the other in turn, in full alone; its leaves in hanging sprays along them, each culm's lit as one plume; as many sprays
// as its triangles leave room for, each bigger for those missing, so that its middle level's few cover as much.
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, length, power, round, sin};

use super::lay::{Culm, Laid, Ring};
use super::{Culms, RATIO, SALTS, STRAW, most_triangles};
use crate::age::Age;
use crate::flora::{V3, add, cross, dot, mix, mul, sub, unit};
use crate::leaf::Spray;
use crate::mesh::tree::Tree;
use crate::mesh::{Level, Mesh, STRIDE, card, limb, mat};
use crate::place::lerp;
use crate::species::Matter;

/// In the last of its bark's numbers: that the others are a bamboo's (its nodes', its sheaths'), not a bark's; what is thin of it, painted plain by it
/// (draw/shaders/culms.wgsl `culmTwig`).
const OWN: f64 = -1.0;

const UP: V3 = [0.0, 1.0, 0.0];
/// How much of a level's triangles its culms and branches may take, the rest its leaves': grown, and young, when they are few in all.
const WOOD_SHARE: [f64; 2] = [0.62, 0.5];

/// A ring's corners round it, its first again at the end: each its place, the way it is lit from, how far up its culm it is. The last of a broken one
/// splintered, its corners up and down by turns.
fn round_of(culm: &Culm, ring: &Ring, sides: u32, torn: bool) -> Vec<(V3, V3, f64)> {
    (0..=sides)
        .map(|k| {
            let up = if torn { (ring.up + if k % 2 == 1 && k < sides { 2.5 } else { -1.0 } * ring.r / culm.long).clamp(0.0, 1.0) } else { ring.up };
            let (at, way) = if torn { culm.on(up) } else { (ring.at, ring.way) };
            let a = TAU * f64::from(k % sides) / f64::from(sides);
            let out = add(mul(ring.side, cos(a)), mul(cross(way, ring.side), sin(a)));
            (add(at, mul(out, ring.r)), unit(out), up)
        })
        .collect()
}
/// A culm's tube, its corners told its wax, how dry it is and how far up it is, and how many internodes lie below them.
fn tube(m: &mut Mesh, culm: &Culm, rings: &[Ring], sides: u32) {
    let less = culm.joints.less();
    let broken = culm.stands < 1.0;
    let told = |c: &(V3, V3, f64)| ([culm.wax, culm.dry, c.2], culm.joints.below(c.2) - less);
    let mut face = |c: [&(V3, V3, f64); 3], u: [f64; 3]| {
        if length(cross(sub(c[1].0, c[0].0), sub(c[2].0, c[0].0))) > 1e-12 {
            for (c, u) in c.into_iter().zip(u) {
                let (col, below) = told(c);
                m.corner(c.0, c.1, col, mat::CULM, [u, below]);
            }
        }
    };
    let mut last = round_of(culm, &rings[0], sides, false);
    for (i, ring) in rings.iter().enumerate().skip(1) {
        let next = round_of(culm, ring, sides, broken && i == rings.len() - 1);
        for k in 0..sides as usize {
            let (u0, u1) = (k as f64 / f64::from(sides), (k + 1) as f64 / f64::from(sides));
            face([&last[k], &last[k + 1], &next[k + 1]], [u0, u1, u1]);
            face([&last[k], &next[k + 1], &next[k]], [u0, u1, u0]);
        }
        last = next;
    }
    if broken {
        // (Its hollow end, dark inside: a cup a little down it.)
        let up = (culm.stands - 3.0 * culm.r / culm.long).max(0.0);
        let heart = (culm.on(up).0, UP, up);
        for k in 0..sides as usize {
            face([&last[k], &last[k + 1], &heart], [k as f64 / f64::from(sides), (k + 1) as f64 / f64::from(sides), (k as f64 + 0.5) / f64::from(sides)]);
        }
    }
}
/// Where a culm is as its rings draw it so far up, its first side there: what grows on it starts on what is seen.
fn drawn_at(rings: &[Ring], up: f64) -> (V3, V3, V3, f64) {
    let k = rings.partition_point(|r| r.up <= up).clamp(1, rings.len() - 1);
    let (a, b) = (&rings[k - 1], &rings[k]);
    let t = ((up - a.up) / (b.up - a.up).max(1e-9)).clamp(0.0, 1.0);
    (mix(a.at, b.at, t), unit(mix(a.way, b.way, t)), unit(mix(a.side, b.side, t)), lerp(a.r, b.r, t))
}

/// A branch: its points out from its culm, its radius at its foot, m; whether it bears leaves or is a thorny low one.
struct Branch {
    pts: Vec<V3>,
    r: f64,
    leafy: bool,
}
/// How long a branch is by where it leaves the branched part of its culm (0 its foot, 1 the tip): longest a third of the way up it.
fn reaches(v: f64) -> f64 {
    if v < 0.3 { lerp(0.65, 1.0, v / 0.3) } else { lerp(1.0, 0.16, (v - 0.3) / 0.7) }
}
/// A branch from a node, bending down as it goes, its points in so many spans; a thorny one crooked, to one side and the other at each of its own nodes.
fn branch((at, way, out, thick): (V3, V3, V3, f64), long: f64, (off, droop): (f64, f64), spans: u32, leafy: bool) -> Branch {
    let mut run = unit(add(mul(way, cos(off)), mul(out, sin(off))));
    let mut p = add(at, mul(out, 0.6 * thick));
    let mut pts = vec![p];
    let one = long / f64::from(spans);
    let aside = mul(unit(cross(run, UP)), if leafy { 0.0 } else { 0.22 });
    for k in 0..spans {
        p = add(p, mul(add(run, mul(aside, if k % 2 == 0 { 1.0 } else { -1.0 })), one));
        pts.push(p);
        run = unit(sub(run, mul(UP, droop / f64::from(spans) * 2.0)));
    }
    Branch { pts, r: (0.3 * thick).max(0.003), leafy }
}
/// A culm's branches: each from a node's own side, one side and the other in turn, two unequal where its form bears two (F161), its longest leading; then its
/// thorny ones, on its lowest quarter (F162). `few`: so many of them only (a young one's triangles are few).
fn branches(g: &Culms, culm: &Culm, rings: &[Ring], r: &mut Stream, few: f64) -> Vec<Branch> {
    let nodes = &culm.joints.nodes;
    let from = |k: usize, aside: f64| {
        let (at, way, side, thick) = drawn_at(rings, nodes[k]);
        let a = aside + if k.is_multiple_of(2) { 0.0 } else { 0.5 * TAU };
        (at, way, add(mul(side, cos(a)), mul(cross(way, side), sin(a))), thick)
    };
    let mut out = Vec::new();
    let (first, top) = (nodes.partition_point(|n| *n < g.line), nodes.partition_point(|n| *n < 0.94));
    let many = (round(f64::from(g.own.branches) * few * culm.leafy.max(0.4)) as u32 / g.own.pair).max(2).min((top - first) as u32);
    for i in 0..many {
        // (So many of its nodes, evenly, one side and the other in turn.)
        let k = first + ((f64::from(i) + 0.3 * r.share()) * (top - first) as f64 / f64::from(many)) as usize;
        let k = if (k - first) % 2 == i as usize % 2 { k } else { k + 1 };
        let v = (nodes[k] - g.line) / (1.0 - g.line);
        for q in 0..g.own.pair {
            let [long, aside, off]: [f64; 3] = std::array::from_fn(|_| r.share());
            let of_pair = match (g.own.pair, q) {
                (1, _) => 0.7 * (aside - 0.5),
                (_, 0) => 0.45 + 0.2 * aside,
                _ => -0.45 - 0.2 * aside,
            };
            // (One leading: another node's lesser, or the second of two.)
            let led = if q == 1 { 0.62 } else { 1.0 };
            let long = g.own.reach * culm.long * reaches(v) * led * lerp(0.75, 1.15, long);
            out.push(branch(from(k, of_pair), long, (g.own.off * lerp(0.8, 1.2, off), g.own.droop), 2, true));
        }
    }
    let low = nodes.partition_point(|n| *n < 0.26);
    let start = culm.joints.short as usize;
    let thorny = round(f64::from(g.own.thorny) * few) as u32;
    for i in 0..thorny {
        let k = start + ((f64::from(i) + r.share()) * low.saturating_sub(start) as f64 / f64::from(thorny)) as usize;
        let [long, aside, off, droop]: [f64; 4] = std::array::from_fn(|_| r.share());
        let long = (g.own.thorns * lerp(0.45, 1.1, long)).min(0.22 * culm.long);
        out.push(branch(from(k, 0.9 * (aside - 0.5)), long, (lerp(1.05, 1.5, off), 0.35 * droop), 3, false));
    }
    out
}
/// A branch drawn; a thorny one's spines at each of its bends, a pair of hooks.
fn draw_branch(m: &mut Mesh, b: &Branch) {
    let n = b.pts.len() - 1;
    let radii: Vec<f64> = (0..=n).map(|k| b.r * lerp(1.0, 0.3, k as f64 / n as f64)).collect();
    limb(m, &b.pts, &radii, 3, mat::BARK);
    if b.leafy {
        return;
    }
    for k in 1..=n {
        let (run, long) = (unit(sub(b.pts[k], b.pts[k - 1])), 0.032 * length(sub(b.pts[n], b.pts[0])));
        let side = unit(cross(run, UP));
        for s in [-1.0, 1.0] {
            let tip = add(b.pts[k], add(mul(side, s * long), mul(run, -0.35 * long)));
            let wide = mul(run, 1.4 * b.r);
            m.tri([sub(b.pts[k], wide), add(b.pts[k], wide), tip], [[0.0; 2]; 3], unit(add(side, mul(UP, 0.2))), mat::BARK, [UP; 3]);
        }
    }
}

/// How long a culm's sprays are, m, so many of them on it: by what its plume asks to be covered; never half again and more what they are usually, a young
/// one thin rather than of giant leaves.
fn spray_long(g: &Culms, culm: &Culm, many: f64, far: bool) -> f64 {
    let (few, most) = if far { (0.15, 3.8) } else { (0.45, 2.6) };
    let plume = culm.long * (1.0 - g.line) * 1.2 * g.own.reach * culm.long;
    (3.1 * g.own.big * (plume / many.max(few * f64::from(g.own.sprays))).sqrt()).clamp(0.25, most)
}
/// Its leaves: sprays in turn over its branches by their length, most on their outer halves, and up its whip's tip, hanging; darker under and inside its
/// plume, lit as the plume is.
fn sprays(m: &mut Mesh, g: &Culms, o: &Matter, (culm, on): (&Culm, &[Branch]), rings: &[Ring], many: u32, tools: (&Spray, &mut Level, &mut Stream)) {
    let (spray, level, r) = tools;
    let on: Vec<&Branch> = on.iter().filter(|b| b.leafy).collect();
    let long_of = |b: &Branch| length(sub(b.pts[b.pts.len() - 1], b.pts[0]));
    let whip = 0.16 * culm.long;
    let sum = whip + on.iter().map(|b| long_of(b)).sum::<f64>();
    let size = spray_long(g, culm, f64::from(many), level.far);
    // (The far level's are longer, being fewer: each begins that much farther back, its middle where the middle level's was.)
    let back = 0.08 + if level.far { (0.5 - 0.5 * spray_long(g, culm, 2.5 * f64::from(many), false) / size).max(0.0) } else { 0.0 };
    let tone = r.share();
    // (The middle of what it stands in: its clump, or itself in a grove.)
    let whole = if g.apart > 0.0 { [rings[0].at[0], 0.35 * culm.long, rings[0].at[2]] } else { [0.0, 0.35 * culm.long, 0.0] };
    let (mut pick, mut till) = (0, on.first().map_or(0.0, |b| long_of(b)));
    for n in 0..many {
        let want = (f64::from(n) + r.share()) / f64::from(many) * sum;
        while pick < on.len() && till < want {
            pick += 1;
            till += on.get(pick).map_or(whip, |b| long_of(b));
        }
        let [along, aside, hang, turn, tall, shade, lift]: [f64; 7] = std::array::from_fn(|_| r.share());
        // (Where it leaves: its branch's outer part, or its culm's last sixth; the way that runs there, and its plume's own middle by it.)
        let (p, run, heart) = if n % 5 < 2 {
            // (Two in five on its nodes' lesser branches, too slender to draw: they fill its plume between the drawn ones, all the way up.)
            let up = lerp(g.line, 0.97, (f64::from(n) + along) / f64::from(many));
            let (at, way, side, thick) = drawn_at(rings, up);
            let a = 1.6 * (turn - 0.5) + if n % 2 == 0 { 0.0 } else { 0.5 * TAU };
            let out = add(mul(side, cos(a)), mul(cross(way, side), sin(a)));
            let far = thick + 0.45 * lift * g.own.reach * culm.long * reaches((up - g.line) / (1.0 - g.line));
            (add(at, add(mul(out, far), mul(way, 0.5 * far))), unit(add(mul(out, 0.9), mul(way, 0.45))), at)
        } else if let Some(b) = on.get(pick) {
            let x = (0.12 + 0.88 * power(along, 0.8)) * (b.pts.len() - 1) as f64;
            let k = (x.floor() as usize).min(b.pts.len() - 2);
            (mix(b.pts[k], b.pts[k + 1], x - k as f64), unit(sub(b.pts[k + 1], b.pts[k])), b.pts[0])
        } else {
            let (p, way, ..) = drawn_at(rings, 1.0 - 0.17 * along);
            (p, way, p)
        };
        let flat = unit(add(cross(run, UP), [1e-6, 0.0, 0.0]));
        let to_side = if n % 2 == 0 { 1.0 } else { -1.0 } * (0.3 + 0.7 * aside);
        let down = g.own.hang * (0.45 + 1.1 * hang);
        let to = unit(add(add(mul(run, 0.6), mul(flat, 0.75 * to_side)), mul(UP, -down)));
        // (Its plane: a roof's over its shoot, turned a little its own way.)
        let face = unit(add(add(mul(UP, 0.75), mul(unit([to[0], 0.0, to[2]]), 0.6)), mul(flat, 1.3 * (turn - 0.5))));
        let normal = unit(sub(face, mul(to, dot(face, to))));
        let long = size * lerp(0.78, 1.22, tall);
        let a = add(add(p, mul(to, -back * long)), mul(UP, 0.12 * long * (lift - 0.3)));
        let tip = add(a, mul(to, long));
        let middle = mul(add(a, tip), 0.5);
        let from = sub(middle, sub(heart, mul(UP, 0.5 * size)));
        // (Dark under and within, light on the plume's back.)
        let light = (0.42 + 0.5 * unit(from)[1] + 0.12 * (length(from) / size).min(2.0)).clamp(0.0, 1.0);
        let t = 0.6 * tone + 0.4 * shade;
        // (And under and within its whole clump: from afar, where a plume is a point or two of its picture, all that rounds it.)
        let out = sub(middle, whole);
        let held = (out[0].hypot(out[2]) / (0.5 * culm.long)).hypot(out[1] / (0.6 * culm.long)).min(1.0) * lerp(0.6, 1.0, (middle[1] / (0.55 * culm.long)).clamp(0.0, 1.0));
        let col = mul(add(mul(o.cols[0], t), mul(o.cols[1], 1.0 - t)), (0.62 + 0.46 * light) * lerp(0.5, 1.06, held));
        let look = |q: V3| unit(add(add(mul(unit(sub(q, sub(heart, mul(UP, 0.7 * size)))), 0.5), mul(unit(sub(q, whole)), 0.55)), add(mul(UP, 0.1), mul(normal, 0.2))));
        card(m, [a, tip], spray.half * long, normal, col, level.own_leaf(mat::SPRAY), look);
    }
}

/// One level: its culms and its branches, coarser and coarser till they are within their share, then its leaves in the rest (`c`: how coarse it begins).
fn level_of(g: &Culms, laid: &Laid, own: u32, o: &Matter, (age, at): (Age, usize), spray: &Spray) -> Mesh {
    let (most, mid) = (most_triangles(g, age, at), at > 0);
    let leafy: f64 = laid.culms.iter().map(|c| c.leafy).sum();
    let few = RATIO[age as usize].min(1.0);
    let share = if leafy > 0.0 { WOOD_SHARE[usize::from(few < 1.0)] } else { 1.0 };
    let mut c = [1.0, 2.0, 3.5][at];
    loop {
        let mut m = Mesh { out: Vec::new() };
        let sides = if mid { round(0.55 * f64::from(g.own.sides) + 0.7) } else { f64::from(g.own.sides) } / if c > if mid { 3.0 } else { 1.6 } { 1.3 } else { 1.0 };
        let sides = (round(sides) as u32).max(3);
        let mut r = Stream::new(own, SALTS[7]);
        let mut held: Vec<(Vec<Ring>, Vec<Branch>)> = Vec::with_capacity(laid.culms.len());
        for culm in &laid.culms {
            let step = if culm.shoot() { 0.35 * culm.long } else { g.own.step.clamp(culm.long / 12.0, culm.long / 8.0) };
            let rings = culm.rings(step, c);
            tube(&mut m, culm, &rings, sides);
            // (A dead one has let its branches go but a few; a broken one, all: it is bare as a pole.)
            let on = if culm.shoot() || culm.stands < 1.0 { Vec::new() } else { branches(g, culm, &rings, &mut r, few) };
            if !mid {
                for b in &on {
                    draw_branch(&mut m, b);
                }
            }
            held.push((rings, on));
        }
        if m.triangles() > share * most && c < 30.0 {
            c *= (m.triangles() / (share * most)).max(1.12);
            continue;
        }
        let asked = f64::from(g.own.sprays) * [1.0, 0.75, 0.3][at] * leafy;
        let cards = ((most - m.triangles()) / 2.0).min(asked);
        let (mut level, mut r) = (Level::new(at), Stream::new(own, SALTS[8]));
        for (culm, (rings, on)) in laid.culms.iter().zip(&held) {
            let many = (cards * culm.leafy / leafy.max(1e-9)).floor() as u32;
            sprays(&mut m, g, o, (culm, on), rings, many, (spray, &mut level, &mut r));
        }
        return m;
    }
}

/// How far a bamboo reaches from its middle, as its full level draws it, m.
pub(super) fn reach_of(g: &Culms, laid: &Laid, own: u32, o: &Matter) -> f64 {
    let full = level_of(g, laid, own, o, (Age::Grown, 0), &spray_of(g, laid, o).0);
    full.out.chunks_exact(STRIDE).fold(0f64, |most, c| most.max(length([c[0], c[2]])))
}
/// Its spray, and how long its card usually is, m: near its tallest culm's own size.
fn spray_of(g: &Culms, laid: &Laid, o: &Matter) -> (Spray, f64) {
    let nominal = spray_long(g, &laid.culms[0], f64::from(g.own.sprays), false);
    // (Never under a third of its card, or a mountain's small ones would be a dust; few to a spray, each its own: many in even pairs were a fern's frond.)
    let spray = o.leaf.spray((2.0 * o.leaf.long).clamp(0.34 * nominal, 0.44 * nominal), nominal);
    (Spray { pairs: spray.pairs.min(4.0), ..spray }, nominal)
}

/// A box round corners: its least, its most.
fn boxed<'a>(corners: impl Iterator<Item = &'a [f64]>) -> (V3, V3) {
    corners.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), c| (std::array::from_fn(|k| lo[k].min(c[k])), std::array::from_fn(|k| hi[k].max(c[k]))))
}
/// A bamboo at an age as `mesh::tree` keeps a tree: its levels, its leaves' box (a dead one's: all of it), its leaf's and its culms' numbers; how
/// high it stands.
pub(super) fn tree_of(g: &Culms, laid: &Laid, own: u32, age: Age, o: &Matter) -> (Tree, f64) {
    let (spray, nominal) = spray_of(g, laid, o);
    let [full, mid, far] = [0, 1, 2].map(|at| level_of(g, laid, own, o, (age, at), &spray));
    let (mut lo, hi) = boxed(full.out.chunks_exact(STRIDE));
    let tall = hi[1];
    // (Its foot at the ground: nothing under it is seen.)
    lo[1] = lo[1].max(0.0);
    let (leaves_lo, leaves_hi) = boxed(full.out.chunks_exact(STRIDE).filter(|c| round(c[9]) == mat::SPRAY));
    let (in_lo, in_hi) = if leaves_lo[0] < leaves_hi[0] { (leaves_lo, leaves_hi) } else { (lo, hi) };
    let centre = mul(add(lo, hi), 0.5);
    let radius = full.out.chunks_exact(STRIDE).filter(|c| c[1] >= 0.0).fold(0f64, |r, c| r.max(length([c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]])));
    let narrow = |m: Mesh| m.out.iter().map(|v| *v as f32).collect();
    let n = &g.node;
    let tree = Tree {
        full: narrow(full),
        mid: narrow(mid),
        far: narrow(far),
        ends: [0; 3],
        // (A dead one's branches, which its culms' colour paints, straw with it.)
        bark: if age.dead() { mix(o.bark.col, STRAW, 0.85) } else { o.bark.col },
        // (A fountain's leaves hang round its box's sides: shaded from low in its middle up and out, or none of them would be inside.)
        crown: [0.5 * (in_lo[0] + in_hi[0]), in_lo[1] + 0.2 * (in_hi[1] - in_lo[1]), 0.5 * (in_lo[2] + in_hi[2])],
        crown_size: [0.6 * (in_hi[0] - in_lo[0]), 0.85 * (in_hi[1] - in_lo[1]), 0.6 * (in_hi[2] - in_lo[2])],
        centre,
        radius,
        leaf: o.leaf.numbers(&spray, nominal),
        barks: [n.ridge, n.groove, n.ring, n.hairs, n.second[0], n.second[1], n.second[2], n.stripes, n.kept, 0.0, 0.0, OWN],
    };
    (tree, tall)
}
