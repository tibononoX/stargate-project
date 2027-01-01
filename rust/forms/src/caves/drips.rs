//! Stone that dripped, as a mesh: a cone from the roof, a blunt one under it from the floor, or a pillar where they have met.
use base::sums::{exp, length, mix, sin_cos, smooth, sqrt};
use core::f64::consts::TAU;

use super::mesh::{Corner, met_over};
use super::sheets::{Drip, Sheets, along};

/// Round it so many corners, by how wide it is, m; so many rings along it.
const ROUND: [usize; 4] = [5, 8, 12, 24];
const THIN: [f64; 3] = [0.15, 0.4, 0.6];
/// So many at the least; on a large one so far apart, m, and so many at the most.
const RINGS: [usize; 2] = [9, 30];
const APART: f64 = 0.22;
/// A large one is fluted by what ran down it, in folds round it, so many and so deep, of its width; and swells where it grew faster, each so high, m.
const FOLDS: [(f64, f64); 3] = [(2.0, 0.07), (5.0, 0.06), (9.0, 0.035)];
const SWELLS: f64 = 0.7;
/// It begins so far in the rock, of its width; at the least so far, m: the roof it hangs from wanders a little (draw/shaders/cave_skin.wgsl).
const IN: f64 = 0.4;
const IN_LEAST: f64 = 0.3;
/// In the rock it widens by so much of how deep it is there: wherever the roof is by now, its root spreads into it.
const SPREADS: f64 = 0.3;
/// Under the roof it flares as the water ran to it: so much wider at the rock, of its width, gone over so much of its width under it.
const FLARES: [f64; 2] = [0.9, 0.45];
/// Those that met are so wide in their middle, of their ends.
const WAIST: f64 = 0.55;

/// A wall's triangle lies within so far of its first corner, m.
const WITHIN: f64 = 2.0;
fn deep(d: &Drip) -> f64 {
    (IN * d.wide).max(IN_LEAST)
}
/// One as its cave's walls are in the end, by them: hung from the highest roof over its root, its tip where it was; none where nothing is over it, or a ledge's edge. (Told by how its
/// rock is said to be, some stopped short of the roof that was made.)
pub fn rooted(d: &Drip, h: Sheets, walls: (&[Corner], &[[u32; 3]])) -> Option<(Drip, Sheets)> {
    if d.hangs <= 0.0 {
        return Some((*d, h));
    }
    let from = f64::midpoint(h.floor, h.roof);
    // (As wide as its root ends, in the rock.)
    let root = 1.2 * (d.wide / 2.0 * (1.0 + FLARES[0]) + SPREADS * deep(d));
    let near: Vec<[u32; 3]> = walls.1.iter().filter(|f| {
        let [x, y, z] = walls.0[f[0] as usize].at.map(f64::from);
        (x - d.at[0]).abs() < WITHIN + root && (z - d.at[1]).abs() < WITHIN + root && y > h.floor
    }).copied().collect();
    let walls = (walls.0, &near[..]);
    let over = |k: usize| {
        let (sin, cos) = sin_cos(TAU * k as f64 / 6.0);
        met_over(walls, [d.at[0] + root * cos, d.at[1] + root * sin], from)
    };
    let mid = met_over(walls, d.at, from)?;
    let roof = (0..6).filter_map(over).fold(mid, f64::max);
    // (By a ledge's edge, more than its root is deep: half of it would hang beside the ledge, or a pillar go through it.)
    if roof - mid > deep(d) {
        return None;
    }
    let hangs = d.hangs + roof - h.roof;
    (hangs > 0.0).then_some((Drip { hangs, ..*d }, Sheets { roof, ..h }))
}
/// How near its root or its foot a height of it is, 1 at the rock to 0 a hand or two from it: there it takes the rock's colour.
pub fn by_its_rock(d: &Drip, h: Sheets, y: f64) -> f64 {
    let far = 0.15 + 0.8 * d.wide;
    1.0 - smooth(0.0, far, (h.roof - y).min(y - h.floor))
}
/// One's corners and triangles added to those there are, its roof and its floor there: turned as a cave's walls are.
pub fn laid(d: &Drip, h: Sheets, own: u32, corners: &mut Vec<Corner>, faces: &mut Vec<[u32; 3]>) {
    let met = d.hangs + d.rises > h.room() - 0.02;
    // (How wide it is, 0 at the rock's face to 1 at its end: its root spreads over the roof, its foot over the floor; what rises goes up nearly straight, its top blunt.)
    // (Those that met: wide at their ends, lean in their middle, no pipe.)
    let ends = |t: f64| 0.45 * (1.0 - t) + 0.55 * exp(-7.0 * t) * (1.0 - t);
    let hangs = |t: f64| if met { mix(WAIST, 1.0, ends(t)) } else { 0.72 * (1.0 - t) * (1.0 - 0.3 * t) + 0.28 * exp(-14.0 * t) * (1.0 - t) + 0.02 };
    let rises = |t: f64| if met { mix(WAIST * d.wide / d.foot, 1.0, ends(t)) } else { sqrt(1.0 - t * t * t * t) * (0.68 - 0.16 * t + 0.32 * exp(-8.0 * t)) };
    if d.hangs > 0.0 {
        let deep = deep(d);
        let out = |t: f64| ((t * (d.hangs + deep) - deep) / d.hangs).clamp(0.0, 1.0);
        let root = |t: f64| SPREADS * (deep - t * (d.hangs + deep)).max(0.0);
        let flares = |t: f64| FLARES[0] * exp(-out(t) * d.hangs / (FLARES[1] * d.wide)) * (1.0 - out(t));
        round(d.at, (h.roof + deep, h.roof - d.hangs), &|t| (hangs(out(t)) + flares(t)) * d.wide / 2.0 + root(t), own, (corners, faces));
    }
    if d.rises > 0.0 {
        let deep = IN * d.foot;
        // (Its end is 1 and no hair more: past it there is no width.)
        let out = |t: f64| ((t * (d.rises + deep) - deep) / d.rises).clamp(0.0, 1.0);
        round(d.at, (h.floor - deep, h.floor + d.rises), &|t| rises(out(t)) * d.foot / 2.0, own ^ 1, (corners, faces));
    }
}
/// A stone round an upright line from one height to another, as wide each way as said along it.
fn round([x, z]: [f64; 2], (from, to): (f64, f64), wide: &dyn Fn(f64) -> f64, own: u32, (corners, faces): (&mut Vec<Corner>, &mut Vec<[u32; 3]>)) {
    let n = ROUND[THIN.iter().filter(|t| 1.6 * wide(0.25) > **t / 2.0).count()];
    let large = smooth(0.25, 0.6, 2.0 * wide(0.5).max(wide(0.25)));
    let rings = if large > 0.0 { (((to - from).abs() / APART) as usize).clamp(RINGS[0], RINGS[1]) } else { RINGS[0] };
    let first = corners.len() as u32;
    // (What rises ends blunt, what hangs flares at its root: its rings lie nearer to each other there.)
    let at = |k: usize| { let t = k as f64 / rings as f64; if to > from { 1.0 - (1.0 - t) * (1.0 - t) } else { t * t } };
    for k in 0..=rings {
        let t = at(k);
        // (Swollen here and there, as it grew; as said at its end, where it may meet another.)
        let up = t * (to - from).abs();
        let r = wide(t) * (1.0 + 0.2 * (1.0 - t * t) * along(t * 7.0, own) + 0.12 * large * (1.0 - t * t) * along(up / SWELLS, own ^ 5));
        // (How it narrows tells how far its sides look up or down.)
        let leans = (wide((t - 0.05).max(0.0)) - wide((t + 0.05).min(1.0))) / (0.1 * (to - from).abs()).max(1e-6) * (to - from).signum();
        for j in 0..n {
            let round = TAU * j as f64 / n as f64;
            let (sin, cos) = sin_cos(round);
            // (Its folds go down it, turning a little as they go; how they climb round it tells how far its sides look aside.)
            let [fold, aside] = FOLDS.iter().enumerate().fold([0.0; 2], |[fold, aside], (i, (many, deep))| {
                let (s, c) = sin_cos(many * round + TAU * along(up / 2.5 + 9.0 * i as f64, own ^ 7));
                [fold + large * deep * s, aside + large * deep * many * c]
            });
            let r = r * (1.0 + fold);
            let l = length([1.0, leans, aside]);
            let out = [(cos + aside * sin) / l, leans / l, (sin - aside * cos) / l];
            corners.push(Corner { at: [x + r * cos, from + (to - from) * t, z + r * sin].map(|c| c as f32), out: out.map(|c| c as f32) });
        }
    }
    let (n, up) = (n as u32, to > from);
    let mut face = |[a, b, c]: [u32; 3]| faces.push(if up { [a, b, c] } else { [a, c, b] }.map(|k| first + k));
    for k in 0..rings as u32 {
        for j in 0..n {
            let ([a, b], [c, d]) = ([j, (j + 1) % n].map(|j| k * n + j), [j, (j + 1) % n].map(|j| (k + 1) * n + j));
            face([a, d, b]);
            face([a, c, d]);
        }
    }
    let last = rings as u32 * n;
    (1..n - 1).for_each(|j| face([last, last + j + 1, last + j]));
}
