//! A cut's garments on another body than the one they were cut on: each corner goes as far as the three corners of the body that hold it went, so it stays as far off the skin and no fold is lost (as
//! much farther as he is larger); a stiff piece (a pouch, the pack) goes whole, as far as its corners on the mean; none goes further under the skin than it was.
use std::collections::HashMap;

use super::super::math::{V3, add, add_k, arc, cross, dot, length, scale, sub, turn, unit};
use super::super::model::corners::Corner;
use super::super::model::{Extra, ModelNode};
use super::super::skeleton::bone_name;
use super::cloth::{Cut, Stitch};
use super::stood::{Stood, place, way};

/// So many times how far each place of the body went is evened with its neighbours': two corners of a garment side by side may be held by places of the body that are not.
const EVENED: usize = 8;
/// How far off the skin a garment is let come where it was farther, m.
const CLEAR: f64 = 0.002;

/// How far each corner of the body went, evened.
fn went(was: &Stood, now: &Stood) -> Vec<V3> {
    let mut by: Vec<V3> = was.corners.iter().zip(&now.corners).map(|(a, b)| sub(place(b), place(a))).collect();
    let mut sum = vec![[0.0; 3]; by.len()];
    let mut many = vec![0.0; by.len()];
    for t in was.triangles.as_chunks::<3>().0 {
        t.iter().for_each(|i| many[usize::from(*i)] += 2.0);
    }
    for _ in 0..EVENED {
        sum.fill([0.0; 3]);
        for t in was.triangles.as_chunks::<3>().0 {
            let t = t.map(usize::from);
            for k in 0..3 {
                sum[t[k]] = add(sum[t[k]], add(by[t[(k + 1) % 3]], by[t[(k + 2) % 3]]));
            }
        }
        for ((b, s), n) in by.iter_mut().zip(&sum).zip(&many).filter(|(_, n)| **n > 0.0) {
            *b = scale(add(*b, scale(*s, 1.0 / n)), 0.5);
        }
    }
    by
}
/// Something of the body's at the place a stitch is held.
fn held(s: &Stitch, of: &dyn Fn(usize) -> V3) -> V3 {
    (0..3).fold([0.0; 3], |v, k| add_k(v, of(s.on[k]), s.by[k]))
}
/// The skin where a stitch is held, and the way out of it.
pub(super) fn skin(s: &Stitch, on: &Stood) -> (V3, V3) {
    (held(s, &|i| place(&on.corners[i])), unit(held(s, &|i| way(&on.corners[i]))))
}
/// How far off the skin a place is, m: under 0, in it.
pub(super) fn off(p: V3, (at, out): (V3, V3)) -> f64 {
    dot(sub(p, at), out)
}
/// Where each stitch of a cut goes.
fn places(cut: &Cut, was: &Stood, now: &Stood) -> Vec<V3> {
    let by = went(was, now);
    let moved: Vec<V3> = cut.corners.iter().map(|s| held(s, &|i| by[i])).collect();
    let pieces = cut.corners.iter().map(|s| s.piece).max().unwrap_or(0) + 1;
    let mean = |each: &dyn Fn(usize) -> V3| {
        let mut sums = vec![([0.0; 3], 0.0); pieces];
        for (i, s) in cut.corners.iter().enumerate() {
            let to = &mut sums[s.piece];
            *to = (add(to.0, each(i)), to.1 + 1.0);
        }
        sums.into_iter().map(|(v, n): (V3, f64)| scale(v, 1.0 / n.max(1.0))).collect::<Vec<_>>()
    };
    // (How far off the skin each is grows as he does; a stiff piece round its own middle.)
    let grown = now.size / was.size - 1.0;
    let off_skin = |i: usize| sub(place(&cut.corners[i].corner), skin(&cut.corners[i], was).0);
    let whole = mean(&|i| add_k(moved[i], off_skin(i), grown));
    let middle = mean(&|i| place(&cut.corners[i].corner));
    let goes = |(i, s): (usize, &Stitch)| {
        let p = place(&s.corner);
        if s.piece == 0 { add_k(add(p, moved[i]), off_skin(i), grown) } else { add_k(add(p, whole[s.piece]), sub(p, middle[s.piece]), grown) }
    };
    let mut out: Vec<V3> = cut.corners.iter().enumerate().map(goes).collect();
    // How much further under the skin each is than it was, and out it comes: cloth where it is, a stiff piece whole.
    let under: Vec<f64> = cut.corners.iter().zip(&out).map(|(s, p)| (off(place(&s.corner), skin(s, was)).min(CLEAR) - off(*p, skin(s, now))).max(0.0)).collect();
    let ways = mean(&|i| skin(&cut.corners[i], now).1);
    let mut most = vec![0.0f64; pieces];
    cut.corners.iter().zip(&under).for_each(|(s, u)| most[s.piece] = most[s.piece].max(*u));
    for ((s, p), u) in cut.corners.iter().zip(&mut out).zip(under) {
        *p = if s.piece == 0 { add_k(*p, skin(s, now).1, u) } else { add_k(*p, unit(ways[s.piece]), most[s.piece]) };
    }
    out
}
/// Which way out each corner of a mesh looks by its triangles, those at one place taken together.
fn outs(at: &dyn Fn(usize) -> V3, one: &[usize], triangles: &[u16]) -> Vec<V3> {
    let mut sums = vec![[0.0; 3]; one.len()];
    for t in triangles.as_chunks::<3>().0 {
        let t = t.map(usize::from);
        let [a, b, c] = t.map(at);
        let out = cross(sub(b, a), sub(c, a));
        t.iter().for_each(|i| sums[one[*i]] = add(sums[one[*i]], out));
    }
    one.iter().map(|i| sums[*i]).collect()
}
/// For each corner the first one at its place.
pub(super) fn welded(at: &dyn Fn(usize) -> V3, many: usize) -> Vec<usize> {
    let mut first = HashMap::with_capacity(many);
    (0..many).map(|i| *first.entry(at(i).map(|v| (v * 1e4).round() as i32)).or_insert(i)).collect()
}

/// A cut's corners and its joints on `now`, who is no longer `was`, whom it was cut on.
pub(super) fn followed(cut: &Cut, was: &Stood, now: &Stood) -> (Vec<Corner>, Vec<ModelNode>) {
    let to = places(cut, was, now);
    let from = |i: usize| place(&cut.corners[i].corner);
    let one = welded(&from, cut.corners.len());
    let (before, after) = (outs(&from, &one, &cut.triangles), outs(&|i| to[i], &one, &cut.triangles));
    let corners = cut.corners.iter().enumerate().map(|(i, s)| {
        let mut c = s.corner;
        c[..3].copy_from_slice(&to[i]);
        if length(before[i]) > 0.0 && length(after[i]) > 0.0 {
            c[3..6].copy_from_slice(&turn(arc(unit(before[i]), unit(after[i])), way(&s.corner)));
        }
        c
    });
    // A joint half way round a bone's goes with that bone's; any other with what it holds.
    let joint = |j: usize, n: &ModelNode| {
        let of = |s: &Stood, name: &str| s.node(name).map(|k| s.nodes[k].at);
        let bone = match n.extra {
            Some(Extra::Half(b)) => Some(bone_name(b)),
            Some(Extra::Twist { .. }) => n.parent.map(|p| cut.joints[p].name.clone()),
            _ => None,
        };
        if let Some((a, b)) = bone.and_then(|b| of(was, &b).zip(of(now, &b))) {
            return sub(b, a);
        }
        let (sum, all) = cut.corners.iter().zip(&to).fold(([0.0; 3], 0.0), |(sum, all), (s, to)| {
            let share: f64 = (0..4).filter(|k| s.corner[15 + k] as usize == j).map(|k| s.corner[19 + k]).sum();
            (add_k(sum, sub(*to, place(&s.corner)), share), all + share)
        });
        scale(sum, 1.0 / f64::max(all, 1e-9))
    };
    (corners.collect(), cut.joints.iter().enumerate().map(|(j, n)| ModelNode { at: add(n.at, joint(j, n)), ..n.clone() }).collect())
}
