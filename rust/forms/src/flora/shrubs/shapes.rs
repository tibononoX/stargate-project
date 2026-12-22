//! A bush's shape (`super`): stems from its foot, each to its place on the bush's outline, arched as its form has them; side shoots off them; sprays of
//! its own leaf on what lies in the light, lit as one mass; bare twigs under them, its dead stems bare; its thorns, its flowers' buds. Its middle
//! level from the same draws, a third of its sprays, each bigger.
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, length, sin, sqrt};

use super::super::parts::{card, limb};
use super::{Blade, FULL_MOST, MID_MOST, MODEL, Shrub};
use crate::flora::{Level, Mesh, V3, add, cross, mat, mix, mul, sub, unit};
use crate::place::lerp;

/// The golden angle.
const GOLDEN: f64 = 2.399_963_229_728_653;
/// A stem's joints, in full and at the middle level.
const JOINTS: [usize; 2] = [4, 2];
/// How much bigger the middle level's sprays are, one in three of the full one's; the last of a hundred of them.
const MID_GROW: f64 = 1.62;
/// What a model is laid out to, under its most.
const AIMS: [usize; 2] = [FULL_MOST - 100, MID_MOST - 40];

/// One stem: its way from its foot, whether it is dead, a leader.
struct Stem {
    pts: Vec<V3>,
    dead: bool,
    leads: bool,
}
impl Stem {
    fn at(&self, t: f64) -> V3 {
        let x = t.clamp(0.0, 1.0) * (self.pts.len() - 1) as f64;
        let i = (x as usize).min(self.pts.len() - 2);
        mix(self.pts[i], self.pts[i + 1], x - i as f64)
    }
    fn way(&self, t: f64) -> V3 {
        unit(sub(self.at((t + 0.1).min(1.0)), self.at((t - 0.1).max(0.0))))
    }
}
/// How much of a kind's outline its flowers cover when all are open: their heads' faces over its own.
pub(super) fn flowered(k: &Shrub) -> f64 {
    let (f, half) = (&k.ranges.flowers, 0.5 * k.wide * k.high);
    let over = std::f64::consts::PI * half * (half + (1.0 - k.drop) * k.high);
    (0.45 * f64::from(f.many) * f.long * f.long / over.max(1e-4)).min(1.0)
}

/// A stem's place on the outline: `u` how far out, 0 its middle to 1 its rim, `az` which way.
fn tip_of(k: &Shrub, u: f64, az: f64) -> V3 {
    let half = 0.5 * k.wide * k.high;
    [cos(az) * u * half, k.high * (1.0 - k.drop * u * u), sin(az) * u * half]
}
/// The way its whole mass is lit from at a place: out of a dome over its foot.
fn mass(k: &Shrub, p: V3) -> V3 {
    let half = 0.5 * k.wide * k.high;
    let y = p[1] / k.high - 0.25 * (1.0 - k.ranges.foot);
    unit([p[0] / half, (0.35 + k.ranges.foot + 0.9 * y).max(0.12), p[2] / half])
}

fn stems_of(k: &Shrub, r: &mut Stream) -> Vec<Stem> {
    let f = &k.ranges;
    let (half, n) = (0.5 * k.wide * k.high, k.stems.max(1));
    let turn = r.share() * TAU;
    let mut all = Vec::with_capacity((n + f.leaders) as usize);
    for i in 0..n + f.leaders {
        let leads = i >= n;
        let draws: [f64; 7] = core::array::from_fn(|_| r.share());
        let (az, u) = if leads { (draws[0] * TAU, 0.5 * draws[1]) } else { (turn + GOLDEN * f64::from(i) + 0.5 * (draws[0] - 0.5), if n == 1 { 0.0 } else { sqrt((f64::from(i) + 0.3 + 0.6 * draws[1]) / f64::from(n)).min(1.0) }) };
        // (Its dead ones among the living, shorter: they died in its shade.)
        let dead = !leads && n > 3 && draws[2] < k.dead;
        let mut tip = tip_of(k, u, az);
        tip[1] *= if leads { 1.7 + 0.5 * draws[3] } else { (0.84 + 0.16 * draws[3]) * if dead { 0.72 } else { 1.0 } };
        tip[1] = tip[1].max(0.02 * k.high);
        let foot = [cos(az) * u * half * f.foot, -0.02 * k.high, sin(az) * u * half * f.foot];
        // (Arched over its straight way, the more the farther out it goes; a little wander of its own.)
        let arch = f.arch * k.high * (0.4 + 0.6 * u) * (0.75 + 0.5 * draws[4]);
        let wander = 0.05 * k.high;
        let side = [-sin(az), 0.0, cos(az)];
        const N: usize = 8;
        let pts = (0..=N)
            .map(|j| {
                let t = j as f64 / N as f64;
                // (Up first, then out: a stem leaves its foot steeper than its tip lies.)
                let out = lerp(t, t * t, 0.45 * (1.0 - f.foot));
                let p = [lerp(foot[0], tip[0], out), lerp(foot[1], tip[1], t), lerp(foot[2], tip[2], out)];
                let hump = sin(0.5 * TAU * t);
                add(p, add([0.0, arch * hump, 0.0], mul(side, wander * (draws[5] - 0.5) * 2.0 * hump + wander * (draws[6] - 0.5) * sin(TAU * t))))
            })
            .collect();
        all.push(Stem { pts, dead, leads });
    }
    all
}

/// Where a spray may grow: the end of a shoot or of a stem, which way it goes.
struct Tip {
    from: V3,
    to: V3,
    leads: bool,
}

pub(super) fn grown(k: &Shrub, l: &mut Level) -> Mesh {
    let f = &k.ranges;
    let mut m = Mesh { out: Vec::new(), bark: k.bark.col };
    let mut r = Stream::new(k.seed, MODEL);
    let half = 0.5 * k.wide * k.high;
    let stems = stems_of(k, &mut r);
    let thick = f.thick * k.high;
    let one = k.stems <= 1;
    let mut tips: Vec<Tip> = Vec::new();
    for s in &stems {
        let joints = JOINTS[usize::from(l.mid)];
        let pts: Vec<V3> = (0..=joints).map(|j| s.at(j as f64 / joints as f64)).collect();
        // (Three sides: a stem is a finger thick; a lone trunk five.)
        let trunk = one && !s.leads;
        limb(&mut m, &pts, (thick, 0.3 * thick), if trunk { 5 } else { 3 }, crate::mesh::mat::BARK);
        let shoots = f.shoots + if trunk { 14 } else { 0 };
        for j in 0..shoots {
            let draws: [f64; 5] = core::array::from_fn(|_| r.share());
            let t = lerp(k.bare, 0.96, (f64::from(j) + draws[0]) / f64::from(shoots));
            let from = s.at(t);
            let way = s.way(t);
            let az = GOLDEN * f64::from(j) + 1.4 * draws[1];
            let across = unit(cross(way, if way[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
            let round = add(mul(across, cos(az)), mul(cross(way, across), sin(az)));
            // (Turned out of the bush, where the light is; a lone trunk's as far as its round head reaches there.)
            let out = unit(add([from[0] / half, 0.5, from[2] / half], [0.0, 1e-3, 0.0]));
            let dir = unit(add(add(mul(way, 0.55), mul(round, 0.75)), mul(out, 0.4)));
            let head = sqrt((1.0 - ((t - 0.5 - 0.5 * k.bare) / (0.62 * (1.0 - k.bare))).powi(2)).max(0.08));
            let long = if trunk { half * head } else { f.shoot * k.high * lerp(1.1, 0.6, t) } * (0.75 + 0.5 * draws[2]);
            let mut to = add(from, mul(if trunk { unit(add(mul(round, 1.0), mul(way, 0.35))) } else { dir }, long));
            to[1] = to[1].max(0.02 * k.high);
            if !l.mid && !(s.dead && draws[3] < 0.5) {
                limb(&mut m, &[from, to], (0.4 * thick, 0.12 * thick), 3, crate::mesh::mat::BARK);
            }
            if !s.dead {
                tips.push(Tip { from, to, leads: s.leads });
            }
        }
        if !s.dead && !trunk {
            tips.push(Tip { from: s.at(if k.low() { k.bare } else { k.bare.max(0.35) }), to: s.at(1.0), leads: s.leads });
        }
    }
    dressed(k, (l, &mut m, &mut r), &tips);
    m
}

/// Its sprays, its bare twigs, its thorns and its buds, on the ends of its shoots.
fn dressed(k: &Shrub, (l, m, r): (&mut Level, &mut Mesh, &mut Stream), tips: &[Tip]) {
    let f = &k.ranges;
    if tips.is_empty() {
        return;
    }
    let left = |m: &Mesh| AIMS[usize::from(l.mid)].saturating_sub(m.out.len() / 36);
    let budget = left(m);
    let mut twigs = Stream::new(k.seed, MODEL ^ 0x5000);
    let bare = if f.blade == Blade::Whips { 0 } else { (tips.len() / 2).clamp(6, 60) };
    for i in 0..bare {
        // (Its twigs, seen bare in winter, through its gaps the rest of the year.)
        let t = &tips[(i * tips.len()) / bare];
        let turn = [twigs.share() - 0.5, twigs.share() - 0.5, twigs.share() - 0.5];
        if l.mid && i % 3 != 0 {
            continue;
        }
        let way = sub(t.to, t.from);
        let long = length(way);
        let (half, face) = (long * if l.mid { 0.5 } else { 0.36 }, unit(cross(way, unit(turn))));
        card(m, &over_ground(k, [t.from, t.to], half, face), |_| half, face, k.twig, mat::TWIG, |p| mass(k, p));
    }
    thorns(k, (l, m, r), tips);
    let buds = f.flowers.many;
    let sprays = f.sprays as usize;
    let used = budget - left(m).min(budget) + 2 * if l.mid { buds.div_ceil(3) } else { buds } as usize;
    let most = budget.saturating_sub(used) / 2;
    let (leaf, long) = (k.leaves_mat(), f.spray * k.high);
    let mut laid = 0;
    for i in 0..sprays {
        let d: [f64; 8] = core::array::from_fn(|_| r.share());
        let t = &tips[i % tips.len()];
        let kept = !l.mid || i % 3 == 0;
        // (Along the outer part of its shoot; the inner ones few, darker.)
        let along = lerp(if one_layer(k) { 0.55 } else { 0.25 }, 1.0, sqrt(d[0]));
        // (A low one is closed over its whole ground: three in four of its sprays anywhere under its outline, upright, the most near its top.)
        let (at, shoot) = if k.low() && i % 4 != 0 {
            let u = sqrt((i as f64 + 0.5) / sprays as f64);
            let top = tip_of(k, u, GOLDEN * i as f64);
            // (Its rim down to the ground.)
            let up = lerp(along, d[0], u * u);
            ([top[0], top[1] * lerp(0.05, 0.95, up), top[2]], unit([0.5 * top[0] / k.high, 1.0, 0.5 * top[2] / k.high]))
        } else {
            (mix(t.from, t.to, along), unit(sub(t.to, t.from)))
        };
        let out = mass(k, at);
        let spin = unit([d[1] - 0.5, (d[2] - 0.5) * (1.0 - f.level), d[3] - 0.5]);
        // (A leader's on one side alone, away from the wind that bares the other.)
        let mut way = unit(add(add(mul(shoot, 0.6), mul(spin, 0.75)), mul(out, 0.35)));
        if t.leads {
            way = unit([0.6 + way[0].abs(), 0.5 * way[1], 0.7 * way[2]]);
        }
        way[1] *= 1.0 - 0.7 * f.level;
        let way = unit(way);
        let size = long * (0.78 + 0.44 * d[4]) * if l.mid { MID_GROW } else { 1.0 };
        let face = unit(add(mul(out, 1.0 - f.level), [0.25 * (d[5] - 0.5), 0.3 + f.level, 0.25 * (d[6] - 0.5)]));
        let half = if f.blade == Blade::Whips { 0.3 } else { k.spray.half };
        let foot = add(at, mul(way, -0.3 * size));
        let ends = over_ground(k, [foot, add(foot, mul(way, size))], half * size, face);
        let depth = 0.72 + 0.28 * along;
        let col = mul(mix(k.colours.cols[1], k.colours.cols[0], d[7]), depth);
        let own = l.own(leaf);
        if !kept || laid >= most {
            continue;
        }
        laid += 1;
        // (Lit as the one mass, a fifth as its own.)
        card(m, &ends, |_| half * size, face, col, own, |p| unit(add(mass(k, p), mul(face, 0.2))));
    }
    for i in 0..buds {
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        let t = &tips[(i as usize * 7 + 3) % tips.len()];
        let at = mix(t.from, t.to, 0.75 + 0.25 * d[0]);
        let out = mass(k, at);
        let way = unit(add(add(out, mul(unit([d[1] - 0.5, d[2] - 0.5, d[3] - 0.5]), 0.5)), mul(unit(sub(t.to, t.from)), 0.6)));
        let own = l.own(f.flowers.head);
        if l.mid && i % 3 != 0 {
            continue;
        }
        let size = f.flowers.long * (0.8 + 0.4 * d[4]) * if l.mid { MID_GROW } else { 1.0 };
        let foot = add(at, mul(way, 0.25 * k.ranges.spray * k.high));
        let wide = if f.flowers.head == mat::SPIKE { 0.2 } else { 0.45 };
        let side = unit(cross(way, if way[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let face = unit(cross(way, side));
        card(m, &over_ground(k, [foot, add(foot, mul(way, size))], wide * size, face), |_| wide * size, face, [1.0; 3], own, |_| out);
    }
}
/// A card's two ends, so high that nothing of it is under the ground: its lower side neither, which a mat's, longer than it is high, would lay there.
fn over_ground(k: &Shrub, ends: [V3; 2], half: f64, face: V3) -> [V3; 2] {
    let low = half * unit(cross(sub(ends[1], ends[0]), face))[1].abs() - 0.03 * k.high;
    ends.map(|e| [e[0], e[1].max(low), e[2]])
}
/// Whether its leaves lie in one layer: in deep shade (plan 09, "Shell").
fn one_layer(k: &Shrub) -> bool {
    k.ranges.level > 0.5
}

/// Its thorns: slim points off its shoots, one triangle each, seen near alone.
fn thorns(k: &Shrub, (l, m, r): (&Level, &mut Mesh, &mut Stream), tips: &[Tip]) {
    let long = k.ranges.thorn;
    if long <= 0.0 {
        return;
    }
    for i in 0..90 {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        if l.mid {
            continue;
        }
        let t = &tips[(i * 5 + 1) % tips.len()];
        let at = mix(t.from, t.to, 0.1 + 0.9 * d[0]);
        let shoot = unit(sub(t.to, t.from));
        let way = unit(add(unit([d[1] - 0.5, d[2] - 0.3, d[3] - 0.5]), mul(shoot, 0.5)));
        let n = unit(cross(way, shoot));
        let wide = mul(shoot, 0.07 * long);
        m.tri([sub(at, wide), add(at, wide), add(at, mul(way, long))], [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]], way, crate::mesh::mat::BARK, Some([n; 3]), None);
    }
}
