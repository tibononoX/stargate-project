//! How a point of origin's pieces lie by one another: whether two nearly touch, which the stone between them would not bear; the line round them all,
//! those that meet as one.
use base::sums::length;

use super::{OriginShape, P};

/// The thinnest wall between two pieces that do not touch.
const SLIT: f64 = 4.5;

fn sides((line, hole): &OriginShape) -> Vec<[P; 2]> {
    let round = |l: &Vec<P>| (0..l.len()).map(|i| [l[i], l[(i + 1) % l.len()]]).collect::<Vec<_>>();
    let mut all = round(line);
    all.extend(hole.iter().flat_map(round));
    all
}
/// Whether a place is in a shape's stone, not in its hole.
fn within((line, hole): &OriginShape, p: P) -> bool {
    super::stars::holds(line, p[0], p[1]) && !hole.as_ref().is_some_and(|h| super::stars::holds(h, p[0], p[1]))
}
/// How far along a side another crosses it, 0 to 1.
fn crossing([a, b]: [P; 2], [c, d]: [P; 2]) -> Option<f64> {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let by = u[0] * v[1] - u[1] * v[0];
    let from = [c[0] - a[0], c[1] - a[1]];
    let (t, s) = ((from[0] * v[1] - from[1] * v[0]) / by, (from[0] * u[1] - from[1] * u[0]) / by);
    (t > 0.0 && t < 1.0 && s > 0.0 && s < 1.0).then_some(t)
}
fn to_side(p: P, [a, b]: [P; 2]) -> f64 {
    let (u, v) = (b[0] - a[0], b[1] - a[1]);
    let long = u * u + v * v;
    let t = if long > 0.0 { (((p[0] - a[0]) * u + (p[1] - a[1]) * v) / long).clamp(0.0, 1.0) } else { 0.0 };
    length([a[0] + u * t - p[0], a[1] + v * t - p[1]])
}
/// Whether two of these pieces nearly touch, or one that is to stand clear (`true` with it) touches the rest.
pub(super) fn crowded(pieces: &[(OriginShape, bool)]) -> bool {
    let all: Vec<_> = pieces.iter().map(|p| sides(&p.0)).collect();
    let near = |from: &[[P; 2]], to: &[[P; 2]]| from.iter().any(|a| to.iter().any(|b| to_side(a[0], *b) < SLIT));
    let bad = |i: usize, j: usize| {
        let ((one, clear), (other, other_clear)) = (&pieces[i], &pieces[j]);
        let touch = within(other, one.0[0]) || within(one, other.0[0]) || all[i].iter().any(|a| all[j].iter().any(|b| crossing(*a, *b).is_some()));
        if touch { clear != other_clear } else { near(&all[i], &all[j]) || near(&all[j], &all[i]) }
    };
    (0..pieces.len()).any(|i| (0..i).any(|j| bad(i, j)))
}

/// The lines round a symbol, its pieces that meet as one: each a path, the last place on the first where it is whole.
pub fn outline_of(shapes: &[OriginShape]) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    for (i, (line, hole)) in shapes.iter().enumerate() {
        let others: Vec<(&OriginShape, Vec<[P; 2]>)> = shapes.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, s)| (s, sides(s))).collect();
        for round in std::iter::once(line).chain(hole) {
            let first = out.len();
            let mut drawn = false;
            for k in 0..round.len() {
                let [a, b] = [round[k], round[(k + 1) % round.len()]];
                let mut cuts: Vec<f64> = others.iter().flat_map(|(_, s)| s.iter().filter_map(|o| crossing([a, b], *o))).chain([0.0, 1.0]).collect();
                cuts.sort_by(f64::total_cmp);
                for w in cuts.windows(2) {
                    let [p, m, q] = [w[0], (w[0] + w[1]) / 2.0, w[1]].map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                    if others.iter().any(|(o, _)| within(o, m)) {
                        drawn = false;
                        continue;
                    }
                    match out.last_mut() {
                        Some(path) if drawn => path.push(q),
                        _ => out.push(vec![p, q]),
                    }
                    drawn = true;
                }
            }
            // (One that was begun in the middle of a stretch: its end goes before its beginning.)
            if drawn && out.len() > first + 1 && out[first][0] == round[0] {
                let mut last = out.pop().unwrap_or_default();
                last.pop();
                last.append(&mut out[first]);
                out[first] = last;
            }
        }
    }
    out
}
