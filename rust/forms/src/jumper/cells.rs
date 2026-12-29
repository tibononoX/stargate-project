//! Convex polygons cut into the squares of one grid (today's `ships/relief.ts` `cells`): what a room's lamps' light is worked out at. In the order each
//! square was first met, as a JavaScript map gives them back.
use super::P2;
use super::relief::{area2, keep_side, least, most, triangles};
use base::sums::round;
use std::collections::HashMap;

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
