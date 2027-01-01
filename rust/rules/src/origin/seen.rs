//! How a symbol looks at 20 by 20, fitted to its square, softened: what two symbols are compared by; how like the 40 glyphs one is, and a cross with
//! bent arms.
use std::f64::consts::PI;

use super::glyphs::ORIGIN_GLYPHS;
use super::stroke::{box_of, most, on, stroke_of};
use super::{OriginShape, P, turned_origin};

const SIDE: usize = 20;
/// Samples across a picture, two a cell.
const FINE: usize = 2 * SIDE;
/// A picture about its mean, its size 1.
pub(super) type Look = [f64; SIDE * SIDE];

/// Where the samples are, across and down.
struct Samples {
    across: [f64; FINE],
    down: [f64; FINE],
}
/// Which sample a number of the page's is, of so many: none where it is no number (today's then does nothing).
fn sample(v: f64) -> Option<usize> {
    let at = most(0.0, v.floor());
    if at.is_nan() { None } else { Some(if at >= FINE as f64 { FINE } else { at as usize }) }
}
/// Which samples a line goes round (`into`, 1 there): edge by edge, only the rows each crosses, rather than sample by sample.
fn fill(line: &[P], s: &Samples, into: &mut [u8; FINE * FINE]) {
    let mut turns = [0u8; FINE * (FINE + 1)];
    let (x0, y0, step) = (s.across[0], s.down[0], s.across[1] - s.across[0]);
    for (i, a) in line.iter().enumerate() {
        let b = line[(i + line.len() - 1) % line.len()];
        let (top, foot) = if a[1] < b[1] { (a[1], b[1]) } else { (b[1], a[1]) };
        let Some(mut row) = sample((top - y0) / step) else { continue };
        while row < FINE && s.down[row] < top {
            row += 1;
        }
        while row < FINE && s.down[row] < foot {
            let x = ((b[0] - a[0]) * (s.down[row] - a[1])) / (b[1] - a[1]) + a[0];
            // (So many samples of the row are left of it.)
            if let Some(mut n) = sample((x - x0) / step) {
                while n < FINE && s.across[n] < x {
                    n += 1;
                }
                while n > 0 && s.across[n - 1] >= x {
                    n -= 1;
                }
                turns[row * (FINE + 1) + n] ^= 1;
            }
            row += 1;
        }
    }
    for row in 0..FINE {
        let mut inside = 0;
        for k in (0..FINE).rev() {
            inside ^= turns[row * (FINE + 1) + k + 1];
            into[row * FINE + k] = inside;
        }
    }
}
/// A picture softened one way, each cell with its two neighbours: along its rows (`step` 1) or its columns.
fn soften(from: &[f32; SIDE * SIDE], to: &mut [f32; SIDE * SIDE], step: usize) {
    let next = SIDE + 1 - step;
    for l in 0..SIDE {
        for k in 0..SIDE {
            let i = l * next + k * step;
            let before = if k > 0 { f64::from(from[i - step]) } else { 0.0 };
            let after = if k < SIDE - 1 { f64::from(from[i + step]) } else { 0.0 };
            to[i] = (0.5 * f64::from(from[i]) + 0.25 * before + 0.25 * after) as f32;
        }
    }
}
/// A picture about its mean, its size 1: how alike two are, 1 the same, is then the sum of their products (their correlation).
fn evened(look: impl Iterator<Item = f64> + Clone) -> Look {
    let mut out = [0.0; SIDE * SIDE];
    let sum = look.clone().fold(0.0, |sum, v| sum + v);
    let (mean, mut size) = (sum / out.len() as f64, 0.0);
    for (o, v) in out.iter_mut().zip(look) {
        *o = v - mean;
        size += *o * *o;
    }
    let by = 1.0 / f64::sqrt(if size == 0.0 || size.is_nan() { 1.0 } else { size });
    out.iter_mut().for_each(|o| *o *= by);
    out
}
pub(super) fn seen(shapes: &[OriginShape]) -> Look {
    let [x0, y0, x1, y1] = box_of(shapes.iter().map(|p| p.0.as_slice()));
    let (s, cx, cy) = (most(x1 - x0, y1 - y0) / (SIDE as f64 - 4.0), (x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let mut samples = Samples { across: [0.0; FINE], down: [0.0; FINE] };
    for i in 0..FINE {
        let at = (i as f64 / 2.0 + 0.25 - SIDE as f64 / 2.0) * s;
        (samples.across[i], samples.down[i]) = (cx + at, cy + at);
    }
    let (mut cover, mut hidden) = ([0u8; FINE * FINE], [0u8; FINE * FINE]);
    for (at, hole) in shapes {
        fill(at, &samples, &mut hidden);
        if let Some(hole) = hole {
            let whole = hidden;
            fill(hole, &samples, &mut hidden);
            (0..cover.len()).for_each(|i| cover[i] |= whole[i] & (hidden[i] ^ 1));
        } else {
            (0..cover.len()).for_each(|i| cover[i] |= hidden[i]);
        }
    }
    let (mut one, mut two) = ([0f32; SIDE * SIDE], [0f32; SIDE * SIDE]);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let k = 2 * j * FINE + 2 * i;
            one[j * SIDE + i] = f32::from(cover[k] + cover[k + 1] + cover[k + FINE] + cover[k + FINE + 1]) / 4.0;
        }
    }
    soften(&one, &mut two, 1);
    soften(&two, &mut one, SIDE);
    soften(&one, &mut two, 1);
    soften(&two, &mut one, SIDE);
    evened(one.iter().map(|v| f64::from(*v)))
}
/// How alike two pictures are, 1 the same.
fn alike(a: &Look, b: &Look) -> f64 {
    // (Four sums side by side, as today's.)
    let mut sums = [0.0; 4];
    for i in (0..SIDE * SIDE).step_by(4) {
        for (k, sum) in sums.iter_mut().enumerate() {
            *sum += a[i + k] * b[i + k];
        }
    }
    sums[0] + sums[1] + sums[2] + sums[3]
}

/// A cross with its arms bent, either way round, at every lean: no gate's symbol may look like one, however it comes about. Told by its picture, and
/// stricter than the glyphs.
fn never() -> [Vec<Look>; 2] {
    [1.0, -1.0].map(|way: f64| {
        let cross = |i: u32| {
            let arm = |q: u32| {
                let a = (f64::from(i) / 18.0 + f64::from(q) / 2.0) * PI;
                let elbow = on([50.0, 50.0], a, 34.0);
                stroke_of(&[[50.0, 50.0], elbow, on(elbow, a + (way * PI) / 2.0, 34.0)], &[10.0, 10.0, 10.0], false, None, None)
            };
            seen(&(0..4).map(arm).collect::<Vec<_>>())
        };
        (0..9).map(cross).collect()
    })
}
/// Like one way round of it past this, and more so than the other by that: a star or a lattice is as like both, and is none.
const NEVER_LIKE_ONE: f64 = 0.56;
const NEVER_LIKE_MORE: f64 = 0.1;
/// A picture a quarter turn round.
fn quarter(look: &Look) -> Look {
    std::array::from_fn(|i| look[(SIDE - 1 - (i % SIDE)) * SIDE + i / SIDE])
}
/// The glyphs' pictures, those turned by one, two and three quarters, and the crosses': made once.
pub(super) struct Known {
    pub glyphs: Vec<Look>,
    quarters: Vec<Look>,
    never: [Vec<Look>; 2],
}
impl Known {
    pub(super) fn new() -> Known {
        let inked = |c: u8| f64::from((f64::from((c as char).to_digit(16).unwrap_or(0)) / 15.0) as f32);
        let glyphs: Vec<Look> = ORIGIN_GLYPHS.iter().map(|g| evened(g.bytes().map(inked))).collect();
        let (a, b): (Vec<Look>, Vec<Look>) = (glyphs.iter().map(quarter).collect(), glyphs.iter().map(|g| quarter(&quarter(g))).collect());
        let c: Vec<Look> = b.iter().map(quarter).collect();
        Known { glyphs, quarters: [a, b, c].concat(), never: never() }
    }
}

/// How like the likest of these it is; no further than `enough`, if it is past it.
pub(super) fn most_like(look: &Look, others: &[Look], enough: f64) -> f64 {
    let mut like = -1.0;
    for o in others {
        like = most(like, alike(look, o));
        if like > enough {
            break;
        }
    }
    like
}
/// The ways round it is compared with the glyphs, as on the ring it is seen at any: 24, but it is drawn at six alone, twelfths of a half turn, the
/// glyphs turned by quarters for the others. (The furthest apart first: one that is too like a glyph is found sooner.)
const LEANS: [f64; 6] = [0.0, 3.0, 1.0, 5.0, 2.0, 4.0];
/// How like one of the 40 glyphs it is, as it stands and whichever way round; `look`: its picture.
pub(super) fn like_as(known: &Known, shapes: &[OriginShape], enough: f64, look: &Look) -> (f64, f64) {
    let (glyphs, quarters) = (&known.glyphs, &known.quarters);
    let upright = most_like(look, glyphs, f64::INFINITY);
    let mut any = upright;
    for lean in LEANS.map(|i| (i * PI) / 12.0) {
        if any > enough {
            break;
        }
        let turned = if lean == 0.0 { *look } else { seen(&turned_origin(shapes, lean)) };
        if lean != 0.0 {
            any = most(any, most_like(&turned, glyphs, enough));
        }
        if any <= enough {
            any = most(any, most_like(&turned, quarters, enough));
        }
    }
    (upright, any)
}
/// How like one of the 40 glyphs it is, as it stands and whichever way round (1 the same); no further than `enough`, if it is past it.
pub fn like_glyphs(shapes: &[OriginShape], enough: f64) -> (f64, f64) {
    like_as(&Known::new(), shapes, enough, &seen(shapes))
}
/// How like one another two symbols are as they stand, 1 the same.
pub fn how_alike(a: &[OriginShape], b: &[OriginShape]) -> f64 {
    alike(&seen(a), &seen(b))
}
/// Whether a picture looks like a cross with bent arms.
pub(super) fn bent_cross(known: &Known, look: &Look) -> bool {
    let [left, right] = [0, 1].map(|way| most_like(look, &known.never[way], f64::INFINITY));
    most(left, right) > NEVER_LIKE_ONE && (left - right).abs() > NEVER_LIKE_MORE
}
/// Whether it looks like a cross with bent arms.
pub fn is_bent_cross(shapes: &[OriginShape]) -> bool {
    bent_cross(&Known::new(), &seen(shapes))
}
