//! Convex polygons cut into the squares of one grid, and a square's pieces joined again into fewer triangles (today's `ships/relief.ts` `cells`,
//! `joined`): what the day's light on a face is worked out at. Today's keeps both in maps by a text; here by the numbers that text is made of, in the
//! order each was first met, as a JavaScript map gives them back.
use super::P2;
use super::relief::{area2, keep_side, least, most, triangles};
use base::sums::round;
use std::collections::HashMap;

/// How far the light at a corner left out (`joined`) may be from what is drawn there without it (of its 0 to 1).
pub const EVEN: f64 = 0.001;

/// A whole number as JavaScript writes it in a key: -0 is 0.
fn whole(v: f64) -> i64 {
    v as i64
}

struct Cell {
    i: i64,
    j: i64,
    area: f64,
    pieces: Vec<Vec<P2>>,
}
/// Convex polygons side by side cut into squares so big, all on one grid: each square they fill, whole; what they hold of the others, in pieces.
pub fn cells(polys: &[Vec<P2>], size: f64) -> Vec<Vec<P2>> {
    let mut found: Vec<Cell> = Vec::new();
    let mut place: HashMap<(i64, i64), usize> = HashMap::new();
    let span = |k: usize, of: &[P2]| (whole((least(of.iter().map(|p| p[k])) / size).floor()), whole((most(of.iter().map(|p| p[k])) / size).ceil()));
    let cut = |k: usize, of: &[P2], i: i64| keep_side(&keep_side(of, |p| p[k] - i as f64 * size), |p| (i + 1) as f64 * size - p[k]);
    for poly in polys {
        let (a0, a1) = span(0, poly);
        for i in a0..a1 {
            let strip = cut(0, poly, i);
            if strip.len() < 3 {
                continue;
            }
            let (b0, b1) = span(1, &strip);
            for j in b0..b1 {
                let piece = cut(1, &strip, j);
                let area = area2(&piece).abs() / 2.0;
                if piece.len() < 3 || area < 1e-11 {
                    continue;
                }
                let at = *place.entry((i, j)).or_insert_with(|| {
                    found.push(Cell { i, j, area: 0.0, pieces: Vec::new() });
                    found.len() - 1
                });
                found[at].area += area;
                found[at].pieces.push(piece);
            }
        }
    }
    let mut out = Vec::new();
    for Cell { i, j, area, pieces } in found {
        if area > size * size * (1.0 - 1e-6) {
            out.push([[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].iter().map(|[a, b]| [*a as f64 * size, *b as f64 * size]).collect());
        } else {
            out.extend(pieces);
        }
    }
    out
}

type Key = (i64, i64);
struct Edge {
    from: P2,
    to: Key,
}
/// The edges left of a cell's pieces, by where each starts, in the order each start was first met; none where two pieces share one, gone both ways.
fn outline(pieces: &[Vec<P2>]) -> (Vec<(Key, Vec<Edge>)>, f64) {
    let key = |p: P2| (whole(round(p[0] * 1e9)), whole(round(p[1] * 1e9)));
    let mut edges: Vec<(Key, Vec<Edge>)> = Vec::new();
    let mut place: HashMap<Key, usize> = HashMap::new();
    let mut back: HashMap<(Key, Key), i32> = HashMap::new();
    let mut area = 0.0;
    for raw in pieces {
        let a = area2(raw);
        let mut piece = raw.clone();
        if a < 0.0 {
            piece.reverse();
        }
        area += a.abs() / 2.0;
        for i in 0..piece.len() {
            let (p, q) = (piece[i], piece[(i + 1) % piece.len()]);
            let (kp, kq) = (key(p), key(q));
            if kp == kq {
                continue;
            }
            // (An edge two pieces share, gone both ways: within the shape.)
            if let Some(twin) = back.get_mut(&(kq, kp)).filter(|n| **n > 0) {
                *twin -= 1;
                if let Some(list) = place.get(&kq).map(|&at| &mut edges[at].1) {
                    // (As JavaScript's `splice` at -1, where none is found: the last goes.)
                    match list.iter().position(|e| e.to == kp) {
                        Some(at) => drop(list.remove(at)),
                        None => drop(list.pop()),
                    }
                }
                continue;
            }
            *back.entry((kp, kq)).or_insert(0) += 1;
            let at = *place.entry(kp).or_insert_with(|| {
                edges.push((kp, Vec::new()));
                edges.len() - 1
            });
            edges[at].1.push(Edge { from: p, to: kq });
        }
    }
    (edges, area)
}

/// The pieces `cells` cut in one cell (so wide) as fewer triangles: the shape they make together, through the corners they had, but those along a
/// cell's edge where the light is what the two either side of it on that edge give, to within `EVEN`; the same place covered. None where that is
/// not one or more plain shapes side by side: then the pieces as they are.
pub fn joined(pieces: &[Vec<P2>], size: f64, lit: &dyn Fn(P2) -> f64) -> Option<Vec<Vec<P2>>> {
    if pieces.len() < 2 {
        return None;
    }
    let (edges, area) = outline(pieces);
    if edges.iter().any(|(_, l)| l.len() > 1) {
        return None;
    }
    // (Its edges round, each shape's.)
    let on = |p: P2, k: usize| (p[k] - round(p[k] / size) * size).abs() < 1e-12;
    let mut out: Vec<Vec<P2>> = Vec::new();
    let mut left: Vec<Option<(Key, &Edge)>> = edges.iter().filter(|(_, l)| l.len() == 1).map(|(k, l)| Some((*k, &l[0]))).collect();
    let place: HashMap<Key, usize> = left.iter().flatten().enumerate().map(|(at, (k, _))| (*k, at)).collect();
    let mut first = 0;
    while let Some(start) = left[first..].iter().flatten().next().map(|(k, _)| *k) {
        first = place[&start];
        let mut ring: Vec<P2> = Vec::new();
        let mut at = start;
        for _ in 0..10000 {
            let e = place.get(&at).and_then(|&i| left[i].take())?.1;
            ring.push(e.from);
            at = e.to;
            if at == start {
                break;
            }
        }
        let n = ring.len();
        let kept: Vec<P2> = (0..n)
            .filter(|&i| {
                let (p, u, w) = (ring[i], ring[(i + n - 1) % n], ring[(i + 1) % n]);
                !(0..2).any(|k| {
                    if !on(p, k) || (u[k] - p[k]).abs() > 1e-12 || (w[k] - p[k]).abs() > 1e-12 {
                        return false;
                    }
                    let j = 1 - k;
                    let t = (p[j] - u[j]) / (w[j] - u[j]);
                    t > 0.0 && t < 1.0 && (lit(p) - (lit(u) * (1.0 - t) + lit(w) * t)).abs() < EVEN
                })
            })
            .map(|i| ring[i])
            .collect();
        if at != start || area2(&kept) <= 0.0 {
            return None;
        }
        out.push(kept);
    }
    let tris: Vec<Vec<P2>> = out.iter().flat_map(|ring| triangles(ring).into_iter().map(|t| t.iter().map(|&i| ring[i]).collect())).collect();
    let covered = tris.iter().fold(0.0, |m, t| m + area2(t).abs() / 2.0);
    let before = pieces.iter().fold(0, |m, p| m + p.len() - 2);
    (((covered - area).abs() < 1e-9 * most([1.0, size * size])) && tris.len() < before).then_some(tris)
}
