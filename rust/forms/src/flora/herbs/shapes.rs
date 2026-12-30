//! A small plant's shape (`super`), by its form's group, all from its kind's genes, at its true size in metres: fronds round a crown or one by one;
//! jointed stems with their whorls; flowers over their leaves; mats of runners; domes; thick leaves in a spiral; big leaves; what stands in water. Its
//! middle level from the same draws, some half of it. A frond's or a leaf's card is cut by the kind's numbers (`Herb::painted`).
use std::f64::consts::{FRAC_PI_2, TAU};

use base::stream::Stream;
use base::sums::{cos, sin, sqrt};

use super::super::makers::{Lilies, Palm, Pencils, Tuft, lilies, palm, pencils, tuft};
use super::super::parts::{Rosette, card, limb, turned};
use super::{End, Form, Head, Herb, MODEL, blooms, bursts};
use crate::flora::{Level, Mesh, V3, add, mat, mix, mul, unit};
use crate::mesh::mat::{FROND, HEAD, STEM, WHORL};
use crate::place::lerp;

const UP: V3 = [0.0, 1.0, 0.0];
const GOLDEN: f64 = 2.399_963_229_728_653;
/// The colour of what stands dead among the living.
const DEAD: V3 = [0.56, 0.5, 0.34];

/// How much of the ground it stands on its flowers cover when all are open.
pub(super) fn flowered(k: &Herb) -> f64 {
    let f = &k.ranges.flowers;
    if f.head == Head::None {
        return 0.0;
    }
    if k.form == Form::Cushion {
        return 0.4;
    }
    let each = f64::from(k.stems.max(1)) * k.head[1] * f64::from(k.many.max(1));
    let slim = match f.head {
        Head::Spire | Head::Torch => 0.3,
        Head::Froth => 0.4,
        // (So many along its stem.)
        Head::Face => 0.7 * k.head[2],
        _ => 1.0,
    };
    let patch = (k.wide * k.high).max(k.leaf * k.high);
    (0.6 * each * slim * k.head[0] * k.head[0] / (0.8 * patch * patch).max(1e-6)).min(1.0)
}

pub(super) fn grown(k: &Herb, l: &mut Level) -> Mesh {
    match k.form {
        Form::Vase | Form::Shuttlecock | Form::Tongue => crown(k, l),
        Form::OakFern => single(k, l),
        Form::Bracken => bracken(k, l),
        Form::Horsetail => jointed(k, l),
        Form::Cup | Form::Daisy | Form::Globe | Form::Thistle | Form::Umbel | Form::Spire | Form::Bell | Form::TallHerb | Form::Swords => flowers(k, l),
        Form::Lily | Form::Tulip | Form::Coneflower | Form::Marigold | Form::Orchid | Form::Wand | Form::Froth | Form::Torch => flowers(k, l),
        Form::Creeper => creeper(k, l),
        Form::Rosette => spiral(k, l),
        Form::Lichen | Form::Cushion | Form::Moss => heaps(k, l),
        Form::Hummock => hummock(k, l),
        Form::Paddles | Form::Hearts => big_leaves(k, l),
        Form::Reed => bursts::reeds(k, l),
        Form::Clubs => bursts::cattails(k, l),
        Form::Rushes => bursts::rushes(k, l),
        Form::Plume => plumes(k, l),
        Form::Pads => lilies(seed(k), &Lilies { pads: f64::from(k.many), size: k.leaf, spread: 0.5 * k.wide, flowers: f64::from(k.stems), cols: k.cols }, l),
        Form::Candles => bursts::glassworts(k, l),
        Form::Mops => bursts::papyrus(k, l),
        Form::Pencils => pencils(seed(k), &Pencils { n: f64::from(k.many), high: k.high / 1.1, inner: 0.15 * k.wide, outer: 0.5 * k.wide, bark: k.skin }, l),
        Form::Knees => knees(k, l),
        Form::Tuft | Form::Tussock | Form::Cotton | Form::Feather => of_grass(k, l),
    }
}
fn seed(k: &Herb) -> f64 {
    f64::from(k.seed ^ MODEL)
}
pub(super) fn stream(k: &Herb) -> Stream {
    Stream::new(k.seed, MODEL)
}
/// A place in its patch: the first in its middle, each its own.
pub(super) fn foot(k: &Herb, r: &mut Stream, i: u32) -> V3 {
    let (a, d) = (r.share() * TAU, r.share());
    let d = if i == 0 { 0.0 } else { sqrt(d) * 0.5 * k.wide * k.high };
    [cos(a) * d, -0.005, sin(a) * d]
}
/// A leaf or a frond from a place: which way round, how it rises, how long; its card bent by its droop; lit from over it.
fn blade(k: &Herb, (m, l): (&mut Mesh, &mut Level), (from, az, lift, long): (V3, f64, f64, f64), (segs, half, col): (usize, f64, V3)) {
    let out = [cos(az), 0.0, sin(az)];
    let mut pts = vec![from];
    let mut e = lift;
    for j in 0..segs {
        pts.push(add(pts[j], mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), long / segs as f64)));
        // (Drooping the more towards its tip.)
        e -= k.ranges.droop * (0.5 + (j + 1) as f64 / segs as f64) / segs as f64;
    }
    for p in &mut pts {
        p[1] = p[1].max(0.004);
    }
    let face = unit(add(mul(out, -sin(lift)), [0.0, cos(lift).max(0.15), 0.0]));
    let own = l.own(FROND);
    card(m, &pts, |_| half * long, face, col, own, |_| unit(add(mul(out, 0.5), [0.0, 1.1, 0.0])));
}
/// A stem or a stalk between places, its colour its year's: it dies back or stands dead with its leaves.
pub(super) fn stem(m: &mut Mesh, l: &mut Level, pts: &[V3], thick: (f64, f64)) {
    let own = l.own(STEM);
    limb(m, pts, thick, 3, own);
}
pub(super) fn mesh(k: &Herb) -> Mesh {
    Mesh { out: Vec::new(), bark: k.skin }
}
pub(super) fn tone(k: &Herb, t: f64) -> V3 {
    mix(k.cols[1], k.cols[0], t)
}

/// A crown of fronds, the youngest upright in its middle, the oldest at its rim.
fn crown(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let n = k.leaves;
    for i in 0..n {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let t = f64::from(i) / f64::from((n - 1).max(1));
        let long = k.leaf * k.high * lerp(0.72, 1.0, sqrt(t)) * (0.88 + 0.24 * d[0]);
        let lift = lerp(k.lift[0], k.lift[1], t) + 0.16 * (d[1] - 0.5);
        let col = mul(tone(k, d[2]), 1.08 - 0.16 * t);
        blade(k, (&mut m, l), ([0.0, 0.01, 0.0], GOLDEN * f64::from(i) + 0.3 * d[3], lift, long), (if mid { 3 } else { 5 }, k.slim, col));
    }
    m
}
/// Fronds one by one from the ground: a thin stalk, its blade bent level at its top.
fn single(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 2 {
            continue;
        }
        let (az, high) = (d[0] * TAU, k.high * (0.7 + 0.3 * d[1]));
        let top = add(at, [cos(az) * 0.15 * high, high, sin(az) * 0.15 * high]);
        stem(&mut m, l, &[at, top], (0.0022, 0.0014));
        blade(k, (&mut m, l), (top, az, k.lift[1] + 0.3 * (d[2] - 0.5), k.leaf * k.high * (0.75 + 0.25 * d[1])), (2, k.slim, tone(k, d[3])));
    }
    m
}
/// Tall single fronds: a stalk, then its rib bent level, its pairs of wings each a frond of its own, the lowest the longest.
fn bracken(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let pairs = if mid { k.leaves.div_ceil(2) } else { k.leaves };
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 2 {
            continue;
        }
        let (az, high) = (d[0] * TAU, k.high * (0.74 + 0.26 * d[1]));
        let way = [cos(az), 0.0, sin(az)];
        let long = k.leaf * high * (0.85 + 0.3 * d[2]);
        let top = add(at, add(mul(way, 0.1 * high), [0.0, 0.9 * high, 0.0]));
        let tip = add(top, add(mul(way, 0.9 * long), [0.0, 0.1 * high, 0.0]));
        stem(&mut m, l, &[at, mix(at, top, 0.6), top, tip], (0.006, 0.002));
        let col = tone(k, d[3]);
        for j in 0..pairs {
            let f = f64::from(j) / f64::from(pairs);
            let from = mix(top, tip, f);
            for s in [-1.0, 1.0] {
                let out = az + s * lerp(1.35, 0.7, f);
                blade(k, (&mut m, l), (from, out, 0.12 + 0.1 * (d[4] - 0.5), 0.62 * long * (1.0 - 0.8 * f)), (1, k.slim * if mid { 1.5 } else { 1.0 }, mul(col, 0.95 + 0.1 * f)));
            }
        }
    }
    m
}
/// Horsetails: jointed stems, a whorl of thin branches at each joint, rising a little, shorter towards the top; a dark band where each joint is.
fn jointed(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let joints = if mid { 4 } else { 8 };
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 2 == 1 {
            continue;
        }
        let high = k.high * (0.62 + 0.38 * d[0]);
        let lean = [0.1 * (d[1] - 0.5) * high, high, 0.1 * (d[2] - 0.5) * high];
        let top = add(at, lean);
        stem(&mut m, l, &[at, top], (0.0022 + 0.004 * k.high, 0.0014));
        for j in 0..joints {
            let t = 0.24 + 0.72 * f64::from(j) / f64::from(joints);
            let c = mix(at, top, t);
            let half = k.leaf * high * (1.05 - t) * (0.85 + 0.3 * d[3]);
            let a = d[4] * TAU + f64::from(j) * 1.1;
            let side = [cos(a), 0.0, sin(a)];
            let own = l.own(WHORL);
            // (A shallow cup: its middle at the joint, its rim over it, so that it is seen from the side too.)
            let rise = [0.0, 0.42 * half, 0.0];
            let pts = [add(add(c, mul(side, -half)), rise), c, add(add(c, mul(side, half)), rise)];
            card(&mut m, &pts, |_| half, UP, tone(k, d[3]), own, |_| unit([0.2 * side[0], 1.0, 0.2 * side[2]]));
        }
    }
    m
}

/// Flowers: clumps of low leaves (an iris's swords standing), stems over them with a few leaves up them, their heads.
fn flowers(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let (tall, segs) = (k.form == Form::TallHerb, if mid { 2 } else { 3 });
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let turn = r.share() * TAU;
        for j in 0..k.leaves {
            let d: [f64; 4] = core::array::from_fn(|_| r.share());
            if mid && j % 2 == 1 {
                continue;
            }
            let t = f64::from(j) / f64::from(k.leaves.max(2) - 1);
            let (az, lift, long) = (turn + GOLDEN * f64::from(j), lerp(k.lift[0], k.lift[1], t) + 0.2 * (d[0] - 0.5), k.leaf * k.high * (0.7 + 0.3 * d[1]));
            let mut from = at;
            if tall {
                // (Its great leaves on stalks of their own.)
                let out = [cos(az), 0.0, sin(az)];
                let end = add(at, add(mul(out, 0.45 * long * cos(lift + 0.4)), [0.0, 0.5 * long * sin(lift + 0.4), 0.0]));
                stem(&mut m, l, &[at, end], (0.012 * k.high, 0.007 * k.high));
                from = end;
            }
            blade(k, (&mut m, l), (from, az, if tall { 0.35 * lift } else { lift }, long), (segs - 1, k.slim * if mid { 1.4 } else { 1.0 }, tone(k, d[2])));
        }
        // (Every stem and head at both levels: with half of them a field turned thin a few paces off.)
        for _ in 0..k.stems {
            let d: [f64; 6] = core::array::from_fn(|_| r.share());
            let heads: [[f64; 4]; 8] = core::array::from_fn(|_| core::array::from_fn(|_| r.share()));
            let (az, high) = (d[0] * TAU, k.high * (0.72 + 0.28 * d[1]));
            let lean = if k.form == Form::Orchid { 0.25 + 0.3 * d[2] } else { 0.16 * d[2] } * high;
            let top = add(at, [cos(az) * lean, high, sin(az) * lean]);
            let thick = 0.0014 + 0.0045 * k.high;
            let middle = add(mix(at, top, 0.5), [0.0, if k.form == Form::Orchid { 0.14 } else { 0.03 } * high, 0.0]);
            let bent = [at, middle, top];
            let straight = [at, top];
            stem(&mut m, l, if mid && k.form != Form::Orchid { &straight[..] } else { &bent[..] }, (thick, 0.6 * thick));
            // (A few smaller leaves up its stem.)
            if !mid && !matches!(k.form, Form::Daisy | Form::Swords | Form::Tulip | Form::Orchid | Form::Torch) {
                for (n, t) in [0.28, 0.5].into_iter().enumerate() {
                    blade(k, (&mut m, l), (mix(at, top, t), az + 2.4 * n as f64 + 6.0 * d[3], 0.6, 0.45 * k.leaf * k.high * (1.0 - 0.6 * t)), (1, k.slim, tone(k, d[4])));
                }
            }
            if blooms::along(k) {
                blooms::faces(k, (&mut m, l), [at, middle, top], (az, heads[0]));
                continue;
            }
            let many = (k.head[1].floor() + f64::from(u8::from(d[5] < k.head[1].fract()))).clamp(1.0, 8.0) as usize;
            for (n, h) in heads.iter().take(many).enumerate() {
                // (The first at its top, the others on short branches down its upper half.)
                let end = if n == 0 {
                    top
                } else {
                    let t = 1.0 - 0.42 * n as f64 / many as f64;
                    let from = mix(at, top, t);
                    let a = az + GOLDEN * n as f64;
                    let reach = 0.16 * high * (0.7 + 0.6 * h[0]);
                    let up = if k.ranges.flowers.head == Head::Bell { 0.3 } else { 1.1 };
                    let end = add(from, mul(unit([cos(a), up, sin(a)]), reach));
                    // (Its branch a fifth of a pixel wide at the middle level.)
                    if !mid {
                        stem(&mut m, l, &[from, end], (0.5 * thick, 0.35 * thick));
                    }
                    end
                };
                head(k, (&mut m, l), end, (az + 1.3 * n as f64, *h));
            }
        }
    }
    m
}
/// One head, on its stem's end: a dish to the sky, a ball, a brush in its cup, a bell hung, a plate on its rays, a spike down its stem.
fn head(k: &Herb, (m, l): (&mut Mesh, &mut Level), at: V3, (az, h): (f64, [f64; 4])) {
    let mid = l.mid;
    let own = l.own(HEAD);
    let size = k.head[0] * (0.8 + 0.4 * h[1]);
    let tilt = unit([0.7 * (h[2] - 0.5), 1.0, 0.7 * (h[3] - 0.5)]);
    let side = |a: f64| [cos(a), 0.0, sin(a)];
    let upright = |m: &mut Mesh, from: V3, to: V3, half: f64, two: bool| {
        for j in 0..if two { 2 } else { 1 } {
            let face = side(az + f64::from(j) * FRAC_PI_2);
            card(m, &[from, to], |_| half, face, [1.0; 3], own, |_| unit(add(face, [0.0, 0.7, 0.0])));
        }
    };
    let dish = |m: &mut Mesh, half: f64, deep: f64| {
        let s = side(az);
        let rim = add(at, [0.0, deep * half, 0.0]);
        let ends = [add(rim, mul(s, -half)), at, add(rim, mul(s, half))];
        let flat = [ends[0], ends[2]];
        card(m, if deep > 0.0 { &ends[..] } else { &flat[..] }, |_| half, tilt, [1.0; 3], own, |_| tilt);
    };
    match k.ranges.flowers.head {
        Head::None | Head::Face => {}
        Head::Petals => blooms::petals(k, (m, l), at, (az, size, h)),
        // (A dome: each dish smaller than the one under it, its rim hung, turned another way.)
        Head::Double => {
            for (half, up, hung, turn) in [(0.5, 0.0, 0.34, 0.0), (0.38, 0.09, 0.3, 1.0), (0.23, 0.17, 0.2, 2.1)] {
                let (half, middle) = (half * size, add(at, mul(tilt, up * size)));
                let (s, down) = (mul(side(az + turn), half), mul(tilt, -hung * half));
                card(m, &[add(add(middle, mul(s, -1.0)), down), middle, add(add(middle, s), down)], |_| half, tilt, [1.0; 3], own, |_| tilt);
            }
        }
        Head::Froth => upright(m, add(at, [0.0, -0.8 * size, 0.0]), add(at, [0.0, 0.2 * size, 0.0]), 0.3 * size, true),
        Head::Torch => upright(m, add(at, [0.0, -0.8 * size, 0.0]), add(at, [0.0, 0.2 * size, 0.0]), 0.21 * size, true),
        Head::Cup => dish(m, 0.5 * size, 0.35),
        Head::Daisy => dish(m, 0.5 * size, 0.0),
        Head::Globe => {
            upright(m, add(at, [0.0, -0.5 * size, 0.0]), add(at, [0.0, 0.5 * size, 0.0]), 0.5 * size, !mid);
            dish(m, 0.5 * size, 0.0);
        }
        Head::Thistle => upright(m, add(at, [0.0, -0.3 * size, 0.0]), add(at, [0.0, 0.9 * size, 0.0]), 0.55 * size, true),
        Head::Bell => {
            // (Hung from its stalk's end, its mouth down.)
            let down = unit([0.35 * (h[2] - 0.5), -1.0, 0.35 * (h[3] - 0.5)]);
            upright(m, at, add(at, mul(down, size)), 0.42 * size, !mid);
        }
        Head::Umbel => {
            if !mid {
                // (Its rays, a few of them seen: the plate's own shade hides the rest.)
                for j in 0..4 {
                    let a = az + f64::from(j) * FRAC_PI_2;
                    let foot = add(at, [0.0, -0.32 * size, 0.0]);
                    let end = add(at, mul(side(a), 0.36 * size));
                    let w = mul(side(a + FRAC_PI_2), 0.012 * size);
                    m.tri([add(foot, w), add(foot, mul(w, -1.0)), end], [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]], UP, mat::SMOOTH_BARK, Some([side(a); 3]), None);
                }
            }
            dish(m, 0.5 * size, 0.0);
        }
        Head::Spire => upright(m, add(at, [0.0, -0.9 * size, 0.0]), add(at, [0.0, 0.1 * size, 0.0]), 0.14 * size, true),
    }
}

/// A mat of runners from one foot, their small leaves level over it, thicker in its middle; its flowers on short stalks.
fn creeper(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let half = 0.5 * k.wide * k.high;
    for i in 0..k.many {
        let d: [f64; 6] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 0 {
            continue;
        }
        let u = sqrt((f64::from(i) + d[0]) / f64::from(k.many));
        let a = GOLDEN * f64::from(i);
        let long = k.leaf * k.high * (0.75 + 0.5 * d[1]);
        let up = k.high * (1.0 - 0.6 * u * u) * (0.35 + 0.65 * d[2]);
        let from = [cos(a) * u * (half - 0.4 * long), 0.4 * up, sin(a) * u * (half - 0.4 * long)];
        let lift = lerp(k.lift[0], k.lift[1], u) * (0.5 + d[3]);
        blade(k, (&mut m, l), (from, a + 1.6 * (d[4] - 0.5), lift, long), (1, k.slim * if mid { 1.35 } else { 1.0 }, mul(tone(k, d[5]), lerp(0.86, 1.04, d[2]))));
    }
    for i in 0..k.stems {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        if mid && i % 2 == 1 {
            continue;
        }
        let (a, u) = (GOLDEN * f64::from(i) + d[0], sqrt(d[1]) * 0.9);
        let foot = [cos(a) * u * half, 0.3 * k.high, sin(a) * u * half];
        let top = add(foot, [0.0, k.high * (0.75 + 0.35 * d[2]), 0.0]);
        stem(&mut m, l, &[foot, top], (0.0012, 0.0009));
        head(k, (&mut m, l), top, (a, d));
    }
    m
}
/// Thick leaves in a golden spiral, the youngest upright in its middle; some with a flowering stem over them.
fn spiral(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let n = k.leaves;
    // (Seen near its leaves are many: a third of its oldest left out at the middle level, the rest wider.)
    for i in 0..n {
        let d: [f64; 3] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 1 {
            continue;
        }
        let t = f64::from(i) / f64::from((n - 1).max(1));
        let (az, e) = (GOLDEN * f64::from(i), lerp(k.lift[0], k.lift[1], t) + 0.08 * (d[0] - 0.5));
        let out = [cos(az), 0.0, sin(az)];
        let long = k.leaf * k.high * lerp(0.6, 1.0, sqrt(t)) * (0.92 + 0.16 * d[1]);
        let foot = add(mul(out, 0.06 * long), [0.0, 0.02 * long, 0.0]);
        // (Curved up along its length: a trough that holds the rain.)
        let bend = add(foot, mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), 0.55 * long));
        let tip = add(bend, mul(add(mul(out, cos(e + 0.35)), [0.0, sin(e + 0.35), 0.0]), 0.45 * long));
        let half = k.slim * long * if mid { 1.35 } else { 1.0 };
        let face = unit(add(mul(out, -sin(e)), [0.0, cos(e).max(0.1), 0.0]));
        let own = l.own(mat::STRAP);
        card(&mut m, &[foot, bend, tip], |_| half, face, mul(tone(k, d[2]), 1.1 - 0.2 * t), own, |_| unit(add(mul(out, 0.6), UP)));
    }
    if k.stems > 0 {
        let h: [f64; 4] = core::array::from_fn(|_| r.share());
        let top = [0.05 * k.high * (h[0] - 0.5), k.high, 0.0];
        stem(&mut m, l, &[[0.0; 3], top], (0.012 * k.high, 0.006 * k.high));
        head(k, (&mut m, l), top, (0.0, h));
    }
    m
}

/// Heaps: a wood's moss, a lichen's sponges, a cushion.
///
/// Never an oval cut clean by its ground (ticket 177, 2026-12-26): each dome goes on under it, smaller ones grow out of its rim, no two alike, and
/// short sprigs lie out from under them.
fn heaps(k: &Herb, l: &mut Level) -> Mesh {
    let (its, lump, lobes, sprigs) = match k.form {
        Form::Lichen => (45.0, 0.28, 2, 0),
        Form::Moss => (44.0, 0.2, 2, 48),
        _ => (44.0, 0.14, 7, 40),
    };
    let (mut m, mut r) = (mesh(k), stream(k));
    let (across, high) = (k.leaf * k.high, k.high / 1.1);
    let spread = (0.5 * (k.wide * k.high - across)).max(0.0);
    let ([steps, sides], [lobe_steps, lobe_sides]) = if l.mid { ([3, 7], [2, 4]) } else { ([4, 11], [2, 7]) };
    let mut dome = |at: V3, half: f64, high: f64, (steps, sides): (u32, u32), lump: f64, own: f64| {
        let up = |s: u32| f64::from(s) / f64::from(steps) * FRAC_PI_2;
        let sunk = 0.2 * k.high + 0.03;
        let profile: Vec<[f64; 2]> = (0..=steps).map(|s| [(half * cos(up(s))).max(0.002), (high + sunk) * sin(up(s)) - sunk]).collect();
        turned(&mut m, at, &profile, sides, k.skin, its, (lump, own));
    };
    // (Some 240 smaller ones in all: a world's heaps have 1 to 8 domes, the editor's slider goes to 400.)
    let lobes = lobes.min(240 / k.many.max(1));
    let mut rims: Vec<(V3, f64)> = Vec::new();
    for i in 0..k.many.max(1) {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let (a, off) = (d[0] * TAU, if i == 0 { 0.0 } else { sqrt(d[1]) * spread });
        let (at, half, tall) = ([cos(a) * off, 0.0, sin(a) * off], 0.5 * across * (0.7 + 0.5 * d[2]), high * (0.7 + 0.5 * d[3]));
        dome(at, half, tall, (steps, sides), lump, seed(k) + f64::from(i));
        rims.push((at, half));
        for j in 0..lobes {
            let e: [f64; 4] = core::array::from_fn(|_| r.share());
            let b = a + (f64::from(j) + 0.8 * e[0]) / f64::from(lobes) * TAU;
            let from = half * (0.72 + 0.25 * e[1]);
            dome(add(at, [cos(b) * from, 0.0, sin(b) * from]), half * (0.24 + 0.26 * e[2]), tall * (0.3 + 0.35 * e[3]), (lobe_steps, lobe_sides), lump, seed(k) + f64::from(40 + 9 * i + j));
        }
    }
    for i in 0..if l.mid { sprigs / 3 } else { sprigs } {
        let (at, half) = rims[i as usize % rims.len()];
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let (a, from) = (d[0] * TAU, half * (0.8 + 0.2 * d[1]));
        let long = (0.22 * half).clamp(0.012, 0.05) * (0.7 + 0.7 * d[2]);
        blade(k, (&mut m, l), (add(at, [cos(a) * from, 0.004, sin(a) * from]), a + 0.8 * (d[3] - 0.5), 0.5, long), (2, 0.22, k.skin));
    }
    m
}
/// An earth hummock under its turf: a dome, short blades out of all of it, lying over the more the lower they stand.
fn hummock(k: &Herb, l: &mut Level) -> Mesh {
    let (mut m, mut r) = (mesh(k), stream(k));
    let (half, high) = (0.45 * k.leaf * k.high, 0.78 * k.high);
    let (steps, sides) = if l.mid { (3, 8) } else { (5, 14) };
    let up = |s: u32| f64::from(s) / f64::from(steps) * FRAC_PI_2;
    let profile: Vec<[f64; 2]> = (0..=steps).map(|s| [(half * cos(up(s))).max(0.002), -0.005 + high * sin(up(s))]).collect();
    // (Its turf in its own colour: 33, a mossy mound's, is painted the same green on every world.)
    turned(&mut m, [0.0; 3], &profile, sides, k.skin, 44.0, (0.07, seed(k)));
    for _ in 0..if l.mid { 50 } else { 130 } {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let (a, out) = (d[0] * TAU, sqrt(d[1]) * 0.98);
        let at = [cos(a) * out * half * 0.96, 0.95 * high * sqrt(1.0 - out * out), sin(a) * out * half * 0.96];
        blade(k, (&mut m, l), (at, a, 1.4 - 0.9 * out * out, k.high * (0.3 + 0.3 * d[2])), (2, 0.08, tone(k, d[3])));
    }
    m
}
/// A paddle: a long leaf in two halves along its rib, folded a little on it, bending down; narrow at its foot.
fn paddle(m: &mut Mesh, l: &mut Level, (from, az, lift, long): (V3, f64, f64, f64), (half, col): (f64, V3), bend: f64) {
    let (out, side, segs) = ([cos(az), 0.0, sin(az)], [-sin(az), 0.0, cos(az)], if l.mid { 4 } else { 7 });
    let (mut p, mut e) = (from, lift);
    let rows: Vec<[V3; 3]> = (0..=segs)
        .map(|j| {
            let up = add(mul(out, -sin(e)), [0.0, cos(e), 0.0]);
            let w = half * (0.2 + 3.0 * j as f64 / segs as f64).min(1.0);
            let edge = |s: f64| add(p, add(mul(side, s * w), mul(up, 0.22 * w)));
            let row = [edge(-1.0), p, edge(1.0)];
            e -= bend / segs as f64;
            p = add(p, mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), long / segs as f64));
            row
        })
        .collect();
    let (its, lit) = (l.own(49.0), unit(add(mul(out, 0.5), [0.0, 1.2, 0.0])));
    for (j, two) in rows.windows(2).enumerate() {
        let (t0, t1) = (j as f64 / segs as f64, (j + 1) as f64 / segs as f64);
        for h in 0..2 {
            let v = [h as f64 - 1.0, h as f64];
            m.quad([two[0][h], two[0][h + 1], two[1][h + 1], two[1][h]], [[t0, v[0]], [t0, v[1]], [t1, v[1]], [t1, v[0]]], col, its, Some([lit; 4]));
        }
    }
}
/// A false stem of paddles, the oldest hanging dead under the rest, or great hearts on stalks from the ground.
fn big_leaves(k: &Herb, l: &mut Level) -> Mesh {
    let long = k.leaf * k.high;
    if k.form == Form::Paddles {
        let (mut m, mut r) = (mesh(k), stream(k));
        let stem = 0.45 * k.high;
        m.bark = mul(k.skin, 0.9);
        limb(&mut m, &[[0.0, -0.02, 0.0], [0.0, 0.5 * stem, 0.0], [0.0, stem, 0.0]], (0.07 * stem, 0.055 * stem), if l.mid { 5 } else { 8 }, mat::SMOOTH_BARK);
        for i in 0..k.leaves + 3 {
            let d: [f64; 4] = core::array::from_fn(|_| r.share());
            let old = i >= k.leaves;
            let t = f64::from(i) / f64::from(k.leaves.max(2) - 1);
            let lift = if old { -0.5 - 0.5 * d[0] } else { lerp(k.lift[0], k.lift[1], t) + 0.12 * (d[0] - 0.5) };
            let size = long * (0.85 + 0.3 * d[1]) * if old { 0.7 } else { 1.0 };
            let col = if old { mul(DEAD, 0.6 + 0.2 * d[2]) } else { tone(k, d[2]) };
            paddle(&mut m, l, ([0.0, stem * 0.985, 0.0], f64::from(i) * GOLDEN + 0.3 * d[3], lift, size), (0.5 * k.slim * size, col), if old { 0.6 } else { k.ranges.droop });
        }
        return m;
    }
    let crown = Rosette { n: f64::from(k.leaves), up: k.lift[0], low: k.lift[1], bend: k.ranges.droop, long, wide: k.slim * long, segs: 3.0, mat: 50.0, cols: k.cols, stalk: Some(0.6), thick: Some(0.013 * k.high), hang: Some(0.65), stiff: false };
    palm(seed(k), &Palm { tall: 0.04 * k.high, r0: 0.05 * k.high, r1: 0.05 * k.high, bark: mul(k.skin, 0.8), crown, ..Palm::default() }, l)
}
/// A great plumed tuft: arching leaves, straw among them, its plumes high over them.
fn plumes(k: &Herb, l: &mut Level) -> Mesh {
    let (n, size) = (f64::from(k.many), k.head[0]);
    let straw = match k.ranges.end {
        End::Stands(c) => c,
        _ => mul(k.cols[1], 0.9),
    };
    let t = Tuft {
        blades: 6.0 * n,
        high: 0.55 * k.high,
        foot: 0.07 * k.high,
        spread: 1.0,
        arch: 1.3,
        wide: k.slim * k.high,
        cols: k.cols,
        dead: Some(0.15),
        dead_col: Some(straw),
        stems: Some(n),
        stem_high: Some(k.high - 0.5 * size),
        head: Some(mat::SPIKE),
        head_long: Some(size),
        head_wide: Some(0.2),
        stem_thick: Some(0.01),
        nod: Some(3.0),
        ..Tuft::default()
    };
    tuft(seed(k), &t, l)
}
/// A cypress's knees: blunt cones standing out of the mud.
fn knees(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let (a, u) = (d[0] * TAU, 0.5 * k.wide * (0.25 + 0.75 * sqrt(d[1])));
        let high = k.high * (0.45 + 0.55 * d[2]);
        let w = k.slim * high * (0.8 + 0.5 * d[3]);
        let profile = [[1.5 * w, -0.02], [w, 0.25 * high], [0.72 * w, 0.7 * high], [0.4 * w, 0.93 * high], [0.002, high]];
        turned(&mut m, [cos(a) * u, 0.0, sin(a) * u], &profile, if mid { 4 } else { 7 }, k.skin, mat::SMOOTH_BARK, (0.12, f64::from(i)));
    }
    m
}
/// What is like grass, in the green and the straw of its place's.
fn of_grass(k: &Herb, l: &mut Level) -> Mesh {
    let straw = match k.ranges.end {
        End::Stands(c) => c,
        _ => DEAD,
    };
    let high = k.leaf * k.high;
    let head = match k.form {
        Form::Feather => Some(mat::SPIKE),
        _ => None,
    };
    let foot = 0.5 * k.wide * k.high * 0.24;
    let grass = Tuft { blades: f64::from(k.leaves), high, foot, spread: k.lift[0], arch: k.ranges.droop, wide: k.slim * high, cols: k.cols, dead_col: Some(straw), ..Tuft::default() };
    let cotton = k.form == Form::Cotton;
    let mut m = tuft(seed(k), &Tuft { dead: cotton.then_some(0.14), ..grass }, l);
    // (What is dead lies over round its foot in arches, the most round a tussock.)
    let mut r = stream(k);
    let dead = match k.form {
        Form::Tussock => 16,
        Form::Cotton => 0,
        _ => 5,
    };
    for _ in 0..if l.mid { dead / 2 } else { dead } {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let a = d[0] * TAU;
        let w = k.slim * high * 0.7;
        arch(&mut m, l, ([cos(a) * foot, 0.0, sin(a) * foot], a + 0.6 * (d[1] - 0.5), 0.8 + 0.4 * d[2], high * (0.5 + 0.3 * d[3])), 2.3, |t| w * (1.0 - 0.55 * t), (mul(straw, 0.8 + 0.3 * d[2]), mat::BLADE));
    }
    // (Its culms, a feather grass's each ending in long silver awns, all combed to one side by the wind, a cotton grass's in white tufts.)
    let wind = r.share() * TAU;
    for _ in 0..if l.mid { k.stems / 2 } else { k.stems } {
        let d: [f64; 4] = core::array::from_fn(|_| r.share());
        let (a, tall) = (d[0] * TAU, k.high * (0.8 + 0.2 * d[1]));
        let from = [cos(a) * 0.6 * foot, -0.01, sin(a) * 0.6 * foot];
        let top = add(from, [cos(a) * tall * 0.22, tall, sin(a) * tall * 0.22]);
        let culm = [from, add(mix(from, top, 0.55), [0.0, 0.03 * tall, 0.0]), top];
        if cotton {
            stem(&mut m, l, &culm, (0.0028, 0.0014));
            bursts::cotton(k, (&mut m, l), top, (wind + 6.0 * d[3], d[2]));
            continue;
        }
        limb(&mut m, &culm, (0.0035, 0.002), 3, mat::SMOOTH_BARK);
        if let Some(head) = head {
            for j in 0..if l.mid { 1 } else { 2 } {
                let long = k.head[0] * (0.8 + 0.4 * d[2]);
                arch(&mut m, l, (top, wind + 0.9 * (d[3] - 0.5) + 0.35 * f64::from(j), 1.1 - 0.35 * f64::from(j), long), 1.5, |_| 0.055 * long, ([1.0; 3], head));
            }
        }
    }
    m
}
/// A strip arching from a place: which way round, how it rises, how long; how far it bends over; half its width along it; its colour and its material.
fn arch(m: &mut Mesh, l: &mut Level, (from, az, lift, long): (V3, f64, f64, f64), over: f64, half: impl Fn(f64) -> f64, (col, its): (V3, f64)) {
    let segs = if l.mid { 3 } else { 5 };
    let out = [cos(az), 0.0, sin(az)];
    let (mut pts, mut e) = (vec![from], lift);
    for j in 0..segs {
        let p = add(pts[j], mul(add(mul(out, cos(e)), [0.0, sin(e), 0.0]), long / segs as f64));
        pts.push([p[0], p[1].max(0.006), p[2]]);
        e = (e - over / segs as f64).max(-FRAC_PI_2);
    }
    let own = l.own(its);
    card(m, &pts, half, unit(add(out, [0.0, 0.6, 0.0])), col, own, |_| unit(add(mul(out, 0.5), UP)));
}
