//! Closed bodies: an outline standing on a surface with holes through it, both its faces and all its walls; a shape turned round a line. What the
//! pods' arm and the weapon bays' rack are made of (no maker of today's has them).
use super::laid::{Worn, every};
use super::mesh::{Corner, How, Mesh, add, cross, dot, mat, mul, unit, with_holes};
use super::relief::{Surface, least, most};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::f64::consts::PI;

/// A plane so high up, looked down on: across, and along the ship.
pub fn level(y: f64) -> Surface<'static> {
    Surface::new(move |x, z, h| [x, y + h, z], |_, _| [0.0, 1.0, 0.0], Vec::new())
}
/// A plane across the ship so far along it, facing fore: across, and up.
pub fn athwart(z: f64) -> Surface<'static> {
    Surface::new(move |x, y, h| [x, y, z + h], |_, _| [0.0, 0.0, 1.0], Vec::new())
}
/// A plane along the ship so far out, facing out: along, and up.
pub fn upright(x: f64) -> Surface<'static> {
    Surface::new(move |z, y, h| [x + h, y, z], |_, _| [1.0, 0.0, 0.0], Vec::new())
}

/// What a body is painted: its material, its colour, that of its holes' walls.
#[derive(Clone, Copy)]
pub struct Paint {
    pub mat: f64,
    pub col: V3,
    pub inside: V3,
}
impl Paint {
    pub fn of(mat: f64, col: V3) -> Paint {
        Paint { mat, col, inside: mul(col, 0.7) }
    }
}
impl Mesh {
    /// An outline, holes through it, from so far off a surface to so far off it, closed; the hull's paint rubbed along its upper edges.
    pub fn body(&self, surf: &Surface, poly: &[P2], holes: &[Vec<P2>], [lo, hi]: P2, paint: Paint) {
        let wide = |k: usize| most(poly.iter().map(|p| p[k])) - least(poly.iter().map(|p| p[k]));
        if self.tiny(most([wide(0), wide(1), hi - lo])) {
            return;
        }
        let Paint { mat: of, col, inside } = paint;
        let whole = with_holes(poly, holes);
        self.laid(surf, &whole, hi, col, of, false, None);
        self.laid(surf, &whole, lo, mul(col, 0.7), of, true, None);
        self.wall(surf, poly, [lo, hi], mul(col, 0.86), of, false, &every);
        if of == mat::HULL {
            self.worn(surf, poly, hi, col, Worn::default());
        }
        for hole in holes {
            self.wall(surf, hole, [lo, hi], inside, of, true, &every);
        }
    }
    /// A shape turned round a line from `from` along `way`: its outline (how far along, how far out of the line), so many faces round it. Its faces
    /// run into one another where the outline bends little, and keep an edge where it bends much.
    pub fn turned(&self, from: V3, way: V3, line: &[P2], sides: usize, (col, of): (V3, f64)) {
        if self.tiny(2.0 * most(line.iter().map(|p| p[1]))) {
            return;
        }
        let sides = if self.level == 0 { sides } else { sides.div_ceil(2).max(5) };
        let way = unit(way);
        let right = unit(cross(if way[1].abs() > 0.99 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, way));
        let up = cross(way, right);
        let ring = |k: usize| {
            let turn = (2.0 * PI * k as f64) / sides as f64;
            add(mul(right, cos(turn)), mul(up, sin(turn)))
        };
        // (Square to each stretch of the outline: along the line, out of it.)
        let square: Vec<P2> =
            line.windows(2).map(|w| (w[1][0] - w[0][0], w[1][1] - w[0][1])).map(|(a, r)| (a, r, length([a, r]).max(1e-12))).map(|(a, r, l)| [-r / l, a / l]).collect();
        let eased = |i: usize, next: Option<usize>| {
            let own = square[i];
            match next.map(|n| square[n]).filter(|n| own[0] * n[0] + own[1] * n[1] > 0.6) {
                Some(n) => [own[0] + n[0], own[1] + n[1]],
                None => own,
            }
        };
        for (i, w) in line.windows(2).enumerate() {
            let (first, last) = (eased(i, i.checked_sub(1)), eased(i, Some(i + 1).filter(|&n| n < square.len())));
            for k in 0..sides {
                let at = |[a, r]: P2, n: P2, k: usize| {
                    let out = ring(k);
                    Corner::at(add(from, add(mul(way, a), mul(out, r))), unit(add(mul(way, n[0]), mul(out, n[1]))))
                };
                let quad = [at(w[0], first, k), at(w[0], first, k + 1), at(w[1], last, k + 1), at(w[1], last, k)];
                let mut kept: Vec<Corner> = Vec::new();
                for c in quad {
                    if kept.iter().all(|q| length([q.p[0] - c.p[0], q.p[1] - c.p[1], q.p[2] - c.p[2]]) > 1e-9) {
                        kept.push(c);
                    }
                }
                let out = kept.iter().fold([0.0; 3], |m, c| add(m, c.n));
                if dot(out, out) > 0.0 {
                    self.poly(&kept, col, of, How::facing(out));
                }
            }
        }
    }
}
