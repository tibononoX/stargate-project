//! What is left standing of a wall of rock (docs/rust-plan/27-caves.md, C10): an arch, its legs going on down into the bedrock; and a wall that no way has come
//! through yet, hollow under its brow, where one shelters. Neither is what flat sides hold: each is a row of outlines, one after the other, joined and worn.
use core::f64::consts::{FRAC_PI_2, PI};
use std::collections::HashMap;

use base::stream::Stream;
use base::sums::{cos, exp, length, pow, sin};

use super::breaks::{Cut, Piece, between, block, moved, whole};
use super::kinds::Stone;
use super::skin::{Skin, noise, ways_of};
use super::solid::Side;
use super::{SUNK, V3, add, cross, dot, mul, smooth, sub, unit};

/// How deep under its ground it goes on, of its length: under what is drawn of it.
const DEEP: f64 = SUNK + 0.06;
/// A rock drawn as it is told, whatever its sides; and in few faces, for what light it hides.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub skin: Skin,
    pub hides: Vec<[V3; 3]>,
}
/// An arch's pieces: itself, and what fell from it.
pub(super) fn arched(k: &Stone, nth: usize, r: &mut Stream) -> Vec<Piece> {
    let rings = arch(r);
    standing(k, nth, &rings, r)
}
/// A hollow wall's.
pub(super) fn hollowed(k: &Stone, nth: usize, r: &mut Stream) -> Vec<Piece> {
    let rings = wall(r);
    standing(k, nth, &rings, r)
}
fn standing(k: &Stone, nth: usize, rings: &[Vec<V3>], r: &mut Stream) -> Vec<Piece> {
    let own = (k.seed % 4096) as i32 + 31 * nth as i32;
    // (Nothing any side of it holds: what it hides is told by its own few faces.)
    let nowhere = vec![Side { n: [0.0, 1.0, 0.0], d: -9.0 }];
    let drawn = Some(Drawn { hides: few(rings), skin: worn(joined(rings), k, own, r) });
    let mut out = vec![Piece { sides: nowhere, up: [0.0, 1.0, 0.0], wear: k.wear.max(1), rough: 0.0, rim: k.rim, tone: 1.0, drawn }];
    let cut: Cut = (k.askew * 0.4, k.corners, k.chips);
    for _ in 0..3 + (r.share() * 3.0).floor() as usize {
        let long = between(r, 0.035, 0.1);
        let own = block(r, [long, 0.6 * long, 0.8 * long], cut, 0.8);
        let side = if r.share() < 0.5 { -1.0 } else { 1.0 };
        let at = [between(r, -0.4, 0.4), between(r, 0.0, 0.3) * long, side * between(r, 0.2, 0.36)];
        let tone = between(r, 0.95, 1.05);
        // (As small as they are, no wider rims and no rougher.)
        let fell = whole(moved(own, at), k, k.wear.clamp(1, 2), tone);
        out.push(Piece { rim: fell.rim.min(0.15 * long), rough: fell.rough.min(0.1 * long), ..fell });
    }
    out
}

/// An arch's outlines from one foot to the other: from its way through to its back, as thick as it is there. Its two sides are not alike: one leg the slighter,
/// the other what is left of the wall.
fn arch(r: &mut Stream) -> Vec<Vec<V3>> {
    const ALONG: usize = 48;
    const ROUND: usize = 18;
    let inner = [between(r, 0.22, 0.33), between(r, 0.22, 0.33)];
    let high = between(r, 0.32, 0.52);
    let mut foot = [between(r, 0.1, 0.17), between(r, 0.17, 0.34)];
    if r.share() < 0.5 {
        foot.reverse();
    }
    let crown = between(r, 0.08, 0.15);
    let (deep, thin) = (between(r, 0.12, 0.19), between(r, 0.5, 0.8));
    let (within, back) = (2.0 / between(r, 1.7, 2.5), 2.0 / between(r, 2.5, 4.0));
    let (bends, bent) = (between(r, -0.05, 0.05), between(r, 0.0, 6.0));
    let outline = |a: f64, down: f64| -> Vec<V3> {
        let (s, c, side) = (sin(a).abs(), cos(a).max(0.0), usize::from(a > 0.0));
        let way = if a > 0.0 { 1.0 } else { -1.0 };
        let near = [inner[side] * pow(s, within), high * pow(c, within)];
        let far = [(inner[side] + foot[side]) * pow(s, back), (high + crown) * pow(c, back)];
        // (Its foot spreads as it goes down.)
        let spread = 1.0 + 0.25 * down / DEEP;
        let thick = deep * (thin + (1.0 - thin) * s * s) * spread;
        (0..ROUND)
            .map(|k| {
                let turn = 2.0 * PI * k as f64 / ROUND as f64;
                let square = |v: f64| if v < 0.0 { -pow(-v, 0.55) } else { pow(v, 0.55) };
                let u = 0.5 + 0.5 * square(cos(turn)) * spread;
                [way * (near[0] + (far[0] - near[0]) * u), near[1] + (far[1] - near[1]) * u - down, thick * square(sin(turn)) + bends * sin(3.0 * a + bent)]
            })
            .collect()
    };
    let feet = [DEEP, 0.5 * DEEP];
    let mut rings: Vec<Vec<V3>> = feet.iter().map(|d| outline(-FRAC_PI_2, *d)).collect();
    rings.extend((0..=ALONG).map(|i| outline(FRAC_PI_2 * (2.0 * i as f64 / ALONG as f64 - 1.0), 0.0)));
    rings.extend(feet.iter().rev().map(|d| outline(FRAC_PI_2, *d)));
    rings
}
/// A wall's outlines from one end to the other, hollow on one side: up its back, over its top to its brow, in under that and down to where it shelters one.
fn wall(r: &mut Stream) -> Vec<Vec<V3>> {
    const ALONG: usize = 42;
    let (high, back, front) = (between(r, 0.34, 0.48), between(r, 0.12, 0.18), between(r, 0.16, 0.22));
    let (brow, deep) = (high * between(r, 0.5, 0.66), front + back * between(r, 0.1, 0.4));
    let (half, middle) = (between(r, 0.3, 0.42), between(r, -0.08, 0.08));
    let corner = 2.0 / between(r, 4.0, 8.0);
    let (own, falls) = (between(r, 0.0, 90.0), between(r, -0.35, 0.35));
    (0..=ALONG)
        .map(|i| {
            let x = 1.0 * i as f64 / ALONG as f64 - 0.5;
            // (Its skyline: lower to one end, stepped where a block of its top bed is gone.)
            let step = noise([(9.0 * x + own).floor() * 3.1 + 0.5, 0.5, 0.5], 5);
            let over = high * (1.0 + falls * x + 0.16 * step);
            let top = -DEEP + (over + DEEP) * pow((1.0 - pow(2.0 * x.abs(), 8.0)).max(0.0), 0.4) + 0.01;
            // (How much of its hollow there is there: none at its ends, but a hair, so that no face of it is nothing.)
            let open = smooth(0.0, 0.75, 1.0 - pow((x - middle).abs() / half, 2.4)).max(0.02);
            let (lip, mid, wide) = ((brow * open).min(0.75 * top.max(0.01)), 0.5 * (front - back), 0.5 * (front + back));
            let mut round: Vec<V3> = [-DEEP, -0.5 * DEEP, 0.0].iter().map(|y| [x, y.min(top), -back]).collect();
            round.extend((1..11).map(|k| {
                let a = PI * (1.0 - f64::from(k) / 11.0);
                let (c, s) = (cos(a), sin(a));
                [x, (top * pow(s, corner)).max(lip.min(top)), mid + wide * if c < 0.0 { -pow(-c, corner) } else { pow(c, corner) }]
            }));
            round.extend((0..8).map(|k| {
                let a = FRAC_PI_2 * f64::from(k) / 7.0;
                [x, (lip * cos(a)).min(top), front - deep * open * sin(a)]
            }));
            round.push([x, (-DEEP).min(top), front - deep * open]);
            round
        })
        .collect()
}

/// Outlines joined, each to the next, its faces outwards.
fn joined(rings: &[Vec<V3>]) -> Skin {
    let round = rings[0].len();
    let mut skin = Skin::default();
    for p in rings.iter().flatten() {
        skin.corner(*p, [0.0; 3], 0.0, None);
    }
    skin.triangles = faces(rings.len(), round, 1, 1).collect();
    // (Each four cut the shorter way.)
    let far = |skin: &Skin, a: usize, b: usize| length(sub(skin.at[a], skin.at[b]));
    for k in (0..skin.triangles.len()).step_by(2) {
        let ([a, b, c], d) = (skin.triangles[k], skin.triangles[k + 1][2]);
        if far(&skin, b, d) < far(&skin, a, c) {
            (skin.triangles[k], skin.triangles[k + 1]) = ([a, b, d], [b, c, d]);
        }
    }
    // (Whichever way they go round: what they hold is more than nothing seen from outside.)
    let holds: f64 = skin.triangles.iter().map(|t| dot(skin.at[t[0]], cross(skin.at[t[1]], skin.at[t[2]]))).sum();
    if holds < 0.0 {
        skin.triangles.iter_mut().for_each(|t| t.swap(1, 2));
    }
    skin
}
/// The triangles between outlines, one in so many of them and of their corners taken.
fn faces(rings: usize, round: usize, along: usize, about: usize) -> impl Iterator<Item = [usize; 3]> {
    let row = move |i: usize| (i * along).min(rings - 1) * round;
    let at = move |k: usize| (k * about) % round;
    (0..(rings - 1).div_ceil(along)).flat_map(move |i| (0..round / about).flat_map(move |k| {
        let next = if k + 1 == round / about { 0 } else { at(k + 1) };
        let [a, b, c, d] = [row(i) + at(k), row(i + 1) + at(k), row(i + 1) + next, row(i) + next];
        [[a, b, c], [a, c, d]]
    }))
}
/// The few faces it hides light with.
fn few(rings: &[Vec<V3>]) -> Vec<[V3; 3]> {
    let all: Vec<V3> = rings.iter().flatten().copied().collect();
    faces(rings.len(), rings[0].len(), 5, 4).map(|t| t.map(|i| all[i])).collect()
}

/// Worn: its harder beds stand out along its sides, a line between each and the next, each bed in blocks, one farther out than the next; its sides uneven.
fn worn(mut skin: Skin, k: &Stone, own: i32, r: &mut Stream) -> Skin {
    // (A rock without beds of its own shows some all the same, less deep: it was laid down too.)
    let (bed, how) = if k.bed > 0.0 { (0.5 * k.bed, 1.0) } else { (0.11, 0.75) };
    let (bed, long) = (bed.clamp(0.085, 0.14), between(r, 0.13, 0.22));
    let tilt = [between(r, -0.1, 0.1), between(r, -0.1, 0.1)];
    let ways = ways_of(&skin);
    for (p, way) in skin.at.iter_mut().zip(&ways) {
        let q = *p;
        let deep = (q[1] + tilt[0] * q[0] + tilt[1] * q[2] + 0.02 * noise(mul(q, 3.0), own + 5)) / bed;
        let hard = |i: f64| noise([i * 7.3 + 0.5, 0.5, 0.5], own + 3);
        let (nth, in_) = (deep.floor(), deep - deep.floor());
        let gap = exp(-(in_.min(1.0 - in_) / 0.2) * (in_.min(1.0 - in_) / 0.2));
        let block = noise([((q[0] + 0.4 * q[2]) / long + 6.0 * hard(nth)).floor() * 5.1 + 0.5, nth * 3.7 + 0.5, 2.5], own + 9);
        let beds = mul([way[0], 0.0, way[2]], how * (0.035 * hard(nth) - 0.024 * gap));
        let uneven = 0.03 * how * block + 0.03 * noise(mul(q, 3.7), own) + 0.012 * noise(mul(q, 9.0), own + 1);
        *p = add(add(q, beds), mul(*way, uneven));
    }
    skin.out = ways_of(&skin);
    skin
}
/// The same skin with an edge wherever it turns quickly: a corner there for each of its sides, each with its own way out; which of the skin's each is.
pub(super) fn creased(skin: &Skin) -> (Skin, Vec<usize>) {
    const TURNS: f64 = 0.8;
    let own: Vec<V3> = skin.triangles.iter().map(|t| cross(sub(skin.at[t[1]], skin.at[t[0]]), sub(skin.at[t[2]], skin.at[t[0]]))).collect();
    let mut round: Vec<Vec<usize>> = vec![Vec::new(); skin.at.len()];
    for (f, t) in skin.triangles.iter().enumerate() {
        t.iter().for_each(|i| round[*i].push(f));
    }
    let (mut out, mut of) = (Skin::default(), Vec::new());
    let mut had: HashMap<(usize, [i32; 3]), usize> = HashMap::new();
    for (f, t) in skin.triangles.iter().enumerate() {
        let n = unit(own[f]);
        let corner = t.map(|i| {
            let sum = round[i].iter().filter(|o| dot(unit(own[**o]), n) > TURNS).fold([0.0; 3], |sum, o| add(sum, own[*o]));
            let way = if sum == [0.0; 3] { skin.out[i] } else { unit(sum) };
            *had.entry((i, way.map(|v| (v * 24.0).round() as i32))).or_insert_with(|| {
                of.push(i);
                out.corner(skin.at[i], way, skin.edge[i], None)
            })
        });
        out.triangles.push(corner);
    }
    (out, of)
}

/// How far along a way from a place the first of these faces is; none in its way: infinity. What is right by it is its own.
pub(super) fn met(p: V3, way: V3, faces: &[[V3; 3]]) -> f64 {
    const OWN: f64 = 0.06;
    faces.iter().fold(f64::INFINITY, |far, [a, b, c]| {
        let (ab, ac) = (sub(*b, *a), sub(*c, *a));
        let n = cross(way, ac);
        let det = dot(ab, n);
        if det.abs() < 1e-9 {
            return far;
        }
        let from = sub(p, *a);
        let u = dot(from, n) / det;
        let q = cross(from, ab);
        let (v, t) = (dot(way, q) / det, dot(ac, q) / det);
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > OWN && t < far { t } else { far }
    })
}
