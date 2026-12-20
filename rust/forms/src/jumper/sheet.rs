//! The cut sheet the puddle jumper's lit panels have before their light (today's `ships/sheet.ts`), the same in all of them: pairs of six-sided
//! holes, bent bars round them, broad channels in steps between; one tile of it, half of that the other half turned round. In metres, along and up.
//! Sums in today's order, to the bit.
use super::mesh::{Mesh, mat};
use super::relief::{Surface, area2, inset, keep_side, least, most, sign};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::f64::consts::PI;

/// So long is one unit of what follows, m: along, down from the tile's middle, where it is turned about.
const UNIT: f64 = 0.000207;
const MIDDLE: P2 = [1277.0, 408.0];
/// From one tile to the next, two ways.
const STEPS: [P2; 2] = [[815.0, 203.0], [172.0, -589.0]];
fn six(x: f64, y: f64) -> Vec<P2> {
    (0..6).map(|k| [x + 65.0 * cos((f64::from(k) * PI) / 3.0), y + 65.0 * sin((f64::from(k) * PI) / 3.0)]).collect()
}
/// Half a tile's holes: a pair, a bent bar behind it, one over and one under where the two meet, two outside those, a channel.
fn half() -> Vec<Vec<P2>> {
    vec![
        six(742.0, 434.0),
        six(990.0, 434.0),
        vec![[606.0, 370.0], [646.0, 370.0], [606.0, 434.0], [646.0, 498.0], [606.0, 498.0], [560.0, 434.0]],
        vec![[757.0, 328.0], [888.0, 328.0], [912.0, 356.0], [880.0, 392.0], [852.0, 352.0], [743.0, 352.0]],
        vec![[872.0, 476.0], [898.0, 512.0], [880.0, 538.0], [742.0, 538.0], [728.0, 514.0], [842.0, 514.0]],
        vec![[482.0, 304.0], [647.0, 304.0], [667.0, 336.0], [542.0, 340.0], [472.0, 409.0], [394.0, 409.0]],
        vec![[385.0, 442.0], [460.0, 445.0], [515.0, 519.0], [595.0, 532.0], [570.0, 559.0], [455.0, 557.0]],
        vec![
            [1155.0, 428.0],
            [1395.0, 430.0],
            [1425.0, 472.0],
            [1240.0, 478.0],
            [1112.0, 622.0],
            [900.0, 622.0],
            [862.0, 645.0],
            [610.0, 640.0],
            [625.0, 590.0],
            [670.0, 588.0],
            [710.0, 558.0],
            [920.0, 558.0],
            [970.0, 515.0],
            [1070.0, 512.0],
        ],
    ]
}
/// A whole tile's, about its middle, up.
fn tile() -> Vec<Vec<P2>> {
    half().iter().flat_map(|p| [1.0, -1.0].map(|way: f64| p.iter().map(|&[x, y]| [way * (x - MIDDLE[0]) * UNIT, -way * (y - MIDDLE[1]) * UNIT]).collect::<Vec<P2>>())).collect()
}

/// A shape's part in a field without hollows.
pub fn within(shape: &[P2], field: &[P2]) -> Vec<P2> {
    let n = field.len() as f64;
    let mid = field.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let mut left = shape.to_vec();
    for (i, &a) in field.iter().enumerate() {
        let b = field[(i + 1) % field.len()];
        let off = |p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let way = sign(off(mid));
        left = if left.len() < 3 { Vec::new() } else { keep_side(&left, |p| way * off(p)) };
    }
    left
}
/// Its holes where a field of it lies, the tile's middle at `at`: each in the field, no slivers.
pub fn holes(field: &[P2], at: P2) -> Vec<Vec<P2>> {
    let lo = [least(field.iter().map(|p| p[0])), least(field.iter().map(|p| p[1]))];
    let hi = [most(field.iter().map(|p| p[0])), most(field.iter().map(|p| p[1]))];
    let tile = tile();
    let by = STEPS.map(|[x, y]| [x * UNIT, -y * UNIT]);
    // (How far any hole goes from its tile's middle.)
    let far = most(tile.iter().flatten().map(|p| length(*p)));
    let mut out = Vec::new();
    for i in -6..=6 {
        for j in -6..=6 {
            let (i, j) = (f64::from(i), f64::from(j));
            let o = [at[0] + i * by[0][0] + j * by[1][0], at[1] + i * by[0][1] + j * by[1][1]];
            if o[0] < lo[0] - far || o[0] > hi[0] + far || o[1] < lo[1] - far || o[1] > hi[1] + far {
                continue;
            }
            for p in &tile {
                let moved: Vec<P2> = p.iter().map(|&[x, y]| [x + o[0], y + o[1]]).collect();
                let piece = within(&moved, field);
                let n = piece.len();
                let area = (0..n).fold(0.0, |m, k| m + piece[k][0] * piece[(k + 1) % n][1] - piece[k][1] * piece[(k + 1) % n][0]).abs() / 2.0;
                if n > 2 && area > 1.2e-5 {
                    out.push(piece);
                }
            }
        }
    }
    out
}
/// The sheet in a panel's opening, its light behind it, some of it on the sheet's own cut edges.
pub fn sheet(mesh: &Mesh, surf: &Surface, field: &[P2], at: P2, o: f64, light: V3) {
    mesh.laid(surf, field, o, [light[0] * 0.3, light[1] * 0.24, light[2] * 0.2], mat::LAMP, false, None);
    let inner = inset(field, 0.003);
    // (An opening with a hollow corner: what is over that and what is under it.)
    let turn = sign(area2(&inner));
    let n = inner.len();
    let hollow =
        (0..n).map(|i| (inner[i], inner[(i + n - 1) % n], inner[(i + 1) % n])).find(|(p, a, b)| turn * ((p[0] - a[0]) * (b[1] - p[1]) - (p[1] - a[1]) * (b[0] - p[0])) < -1e-7);
    let parts = match hollow {
        Some((h, ..)) => [1.0, -1.0].iter().map(|&way: &f64| keep_side(&inner, |p| way * (p[1] - h[1]))).collect(),
        None => vec![inner],
    };
    for part in parts {
        for hole in holes(&part, at) {
            mesh.laid(surf, &hole, o + 0.0015, light, mat::LAMP, false, None);
        }
    }
}
