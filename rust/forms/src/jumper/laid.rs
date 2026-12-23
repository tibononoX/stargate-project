//! A mesh's shapes on surfaces (today's `ships/mesh.ts` `Mesh`): a polygon laid on one, the same as the day's light falls on it, walls along an
//! outline, a plate's rubbed edge, slabs, boxes, rods, grooves. Sums in today's order, to the bit.
use super::cells::{cells, joined};
use super::mesh::{CELLS, Corner, How, Mesh, WALL, WORN, add, colour, cross, dot, mat, mul, sub, unit};
use super::relief::{Surface, along, area2, inset, least, most, pieces, ribbon, triangles};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::collections::HashMap;
use std::f64::consts::PI;

/// How much of the day's light reaches a place on a surface, 0 to 1.
pub type Light<'a> = &'a dyn Fn(f64, f64) -> f64;
/// Every edge of an outline.
pub fn every(_: usize) -> bool {
    true
}
/// How a plate's edge is rubbed: as the day's light falls on it; round a hole; only along the edges `keep` says (each by its first corner); only
/// what `cut` leaves of each piece of it.
#[derive(Clone, Copy, Default)]
pub struct Worn<'a> {
    pub light: Option<Light<'a>>,
    pub hole: bool,
    pub keep: Option<&'a dyn Fn(usize) -> bool>,
    pub cut: Option<&'a dyn Fn(Vec<P2>) -> Vec<P2>>,
}

impl Mesh {
    /// A polygon laid on a surface so far off it, facing out of it (or into it); `own`: where a place on the surface is in its own frame, if it says.
    #[allow(clippy::too_many_arguments)]
    pub fn laid(&self, surf: &Surface, poly: &[P2], h: f64, col: V3, mat: f64, inward: bool, own: Option<&dyn Fn(f64, f64) -> P2>) {
        for [i, j, k] in triangles(poly) {
            for piece in pieces(&[poly[i], poly[j], poly[k]], &surf.bends) {
                let corners: Vec<Corner> = piece
                    .iter()
                    .map(|&[a, b]| {
                        let n = surf.out(a, b);
                        Corner { p: surf.at(a, b, h), n: if inward { mul(n, -1.0) } else { n }, l: own.map(|f| f(a, b)), lit: None }
                    })
                    .collect();
                self.poly(&corners, col, mat, How::facing(corners.iter().fold([0.0; 3], |m, c| add(m, c.n))));
            }
        }
    }
    /// The same, facing out of the surface, as the day's light falls on it (worked out every so far, m; further apart at a coarser level).
    #[allow(clippy::too_many_arguments)]
    pub fn shaded(&self, surf: &Surface, poly: &[P2], h: f64, col: V3, mat: f64, light: Light, every: f64) {
        let size = every * CELLS[self.level];
        let put = |piece: &[P2]| {
            let corners: Vec<Corner> = piece.iter().map(|&[a, b]| Corner { p: surf.at(a, b, h), n: surf.out(a, b), l: None, lit: Some(light(a, b)) }).collect();
            self.poly(&corners, col, mat, How::facing(corners[0].n));
        };
        let whole: Vec<Vec<P2>> = triangles(poly).iter().map(|t| t.iter().map(|&i| poly[i]).collect()).collect();
        let all = cells(&whole, size);
        // (Where the surface bends, the cells follow it: as they are.)
        let points: Vec<P2> = all.iter().flatten().copied().collect();
        let (p0, n0) = (surf.at(points[0][0], points[0][1], h), surf.out(points[0][0], points[0][1]));
        let flat = points.iter().all(|&[a, b]| {
            let (p, n) = (surf.at(a, b, h), surf.out(a, b));
            dot(sub(p, p0), n0).abs() < 1e-7 && length(sub(n, n0)) < 1e-9
        });
        if !flat || self.own_light() {
            return all.iter().for_each(|piece| put(piece));
        }
        // (Flat, the light the same all over it: the face whole, as it is laid.)
        let lights = || points.iter().map(|&[a, b]| light(a, b));
        if most(lights()) - least(lights()) < 1e-9 {
            return whole.iter().for_each(|t| put(t));
        }
        // (Flat: the pieces cut in each cell as one shape, through the corners the light is worked out at on the cells' edges.)
        let mut by_cell: Vec<Vec<Vec<P2>>> = Vec::new();
        let mut place: HashMap<(i64, i64), usize> = HashMap::new();
        for piece in all {
            let n = piece.len() as f64;
            let [cx, cy] = piece.iter().fold([0.0, 0.0], |m, q| [m[0] + q[0] / n, m[1] + q[1] / n]);
            let at = *place.entry(((cx / size).floor() as i64, (cy / size).floor() as i64)).or_insert_with(|| {
                by_cell.push(Vec::new());
                by_cell.len() - 1
            });
            by_cell[at].push(piece);
        }
        for cell in by_cell {
            let one = joined(&cell, size, &|[a, b]| light(a, b));
            one.as_ref().unwrap_or(&cell).iter().for_each(|piece| put(piece));
        }
    }
    /// A wall along an outline on a surface, from one height off it to another, facing away from the outline's inside (or into it); only along the
    /// edges `keep` says (each by its first corner).
    #[allow(clippy::too_many_arguments)]
    pub fn wall(&self, surf: &Surface, poly: &[P2], [lo, hi]: [f64; 2], col: V3, mat: f64, inward: bool, keep: &dyn Fn(usize) -> bool) {
        let right = (area2(poly) > 0.0) != inward;
        for i in (0..poly.len()).filter(|&i| keep(i)) {
            let line = along(poly[i], poly[(i + 1) % poly.len()], &surf.bends);
            for l in line.windows(2) {
                self.rise(surf, [l[0], l[1]], [l[0], l[1]], (lo, hi), right, col, mat);
            }
        }
    }
    /// A plate's edge, rubbed: along an outline on a surface, just off what lies so far off that, a strip that says how far in from the edge each
    /// place of it is, the plate's own colour, for the program to rub pale.
    pub fn worn(&self, surf: &Surface, poly: &[P2], h: f64, col: V3, how: Worn) {
        // (Thinner than a pixel from as far as the coarser levels serve.)
        if self.level >= 2 {
            return;
        }
        let inner = inset(poly, if how.hole { -WORN } else { WORN });
        for (i, &a) in poly.iter().enumerate() {
            let j = (i + 1) % poly.len();
            let (b, c, d) = (poly[j], inner[j], inner[i]);
            let l = length([b[0] - a[0], b[1] - a[1]]);
            if l < 1e-6 || how.keep.is_some_and(|keep| !keep(i)) {
                continue;
            }
            let off = |p: P2| [((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])).abs() / l, 0.0];
            // (In pieces as short as the day's light changes along it.)
            let n = if how.light.is_some() { (l / 0.2).ceil() } else { 1.0 };
            let on = |p: P2, q: P2, t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            for k in 0..n as usize {
                let (k0, k1) = (k as f64 / n, (k + 1) as f64 / n);
                let quad = [on(a, b, k0), on(a, b, k1), on(d, c, k1), on(d, c, k0)];
                for half in [[0, 1, 2], [0, 2, 3]] {
                    for whole in pieces(&half.map(|q| quad[q]), &surf.bends) {
                        let piece = how.cut.map_or(whole.clone(), |cut| cut(whole));
                        let corners: Vec<Corner> = piece
                            .iter()
                            .map(|&p| Corner { p: surf.at(p[0], p[1], h + 0.002), n: surf.out(p[0], p[1]), l: Some(off(p)), lit: how.light.map(|f| f(p[0], p[1])) })
                            .collect();
                        self.poly(&corners, col, mat::RIM, How::facing(corners.iter().fold([0.0; 3], |m, q| add(m, q.n))));
                    }
                }
            }
        }
    }
    /// A slab: an outline standing on a surface from `lo` to `hi`, its top (as the day's light falls on it, if said), its edge worn if it is the
    /// hull's, its walls.
    #[allow(clippy::too_many_arguments)]
    pub fn slab(&self, surf: &Surface, poly: &[P2], lo: f64, hi: f64, col: V3, mat: f64, light: Option<Light>) {
        let wide = |k: usize| most(poly.iter().map(|p| p[k])) - least(poly.iter().map(|p| p[k]));
        if self.tiny(most([wide(0), wide(1)])) {
            return;
        }
        match light {
            Some(light) => self.shaded(surf, poly, hi, col, mat, light, 0.16),
            None => self.laid(surf, poly, hi, col, mat, false, None),
        }
        if mat == mat::HULL {
            self.worn(surf, poly, hi, col, Worn { light, ..Worn::default() });
        }
        self.wall(surf, poly, [lo, hi], mul(col, 0.86), mat, false, &every);
    }
    /// A wall along a line on a surface, from one height off it to another (`high`), facing the line's right (or its left): the line at its foot
    /// and at its top (the same, but where the hull's end cuts it at a slant).
    #[allow(clippy::too_many_arguments)]
    pub fn rise(&self, surf: &Surface, [a, b]: [P2; 2], [c, d]: [P2; 2], (lo, hi): (f64, f64), right: bool, col: V3, mat: f64) {
        let quad = [surf.at(a[0], a[1], lo), surf.at(b[0], b[1], lo), surf.at(d[0], d[1], hi), surf.at(c[0], c[1], hi)];
        let l = length([b[0] - a[0], b[1] - a[1]]);
        if l < 1e-9 {
            return;
        }
        // (The way it faces, in the surface's own two numbers, then in space.)
        let o = if right { [(b[1] - a[1]) / l, -(b[0] - a[0]) / l] } else { [-(b[1] - a[1]) / l, (b[0] - a[0]) / l] };
        let (u, r) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        let out = sub(surf.at(u + o[0] * 1e-3, r + o[1] * 1e-3, 0.0), surf.at(u - o[0] * 1e-3, r - o[1] * 1e-3, 0.0));
        let square = unit(cross(sub(quad[1], quad[0]), sub(quad[3], quad[0])));
        let n = if dot(square, out) >= 0.0 { square } else { mul(square, -1.0) };
        let tall = if (hi - lo).abs() == 0.0 { 1.0 } else { (hi - lo).abs() };
        let corners: Vec<Corner> = quad.iter().enumerate().map(|(k, p)| Corner { p: *p, n, l: Some([0.0, if k < 2 { 0.0 } else { tall }]), lit: None }).collect();
        self.poly(&corners, col, mat, How { facing: Some(n), size: Some([1.0, tall]), edges: Some(WALL) });
    }
    /// A box from one corner to the other.
    pub fn block(&self, a: V3, b: V3, col: V3, mat: f64) {
        if self.tiny(most([(b[0] - a[0]).abs(), (b[1] - a[1]).abs(), (b[2] - a[2]).abs()])) {
            return;
        }
        let lo = [least([a[0], b[0]]), least([a[1], b[1]]), least([a[2], b[2]])];
        let hi = [most([a[0], b[0]]), most([a[1], b[1]]), most([a[2], b[2]])];
        for axis in 0..3 {
            for way in [-1.0, 1.0] {
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let mut n = [0.0; 3];
                n[axis] = way;
                let at = |p: bool, q: bool| {
                    let mut c = [0.0; 3];
                    c[axis] = if way > 0.0 { hi[axis] } else { lo[axis] };
                    c[u] = if p { hi[u] } else { lo[u] };
                    c[v] = if q { hi[v] } else { lo[v] };
                    c
                };
                self.flat(&[at(false, false), at(true, false), at(true, true), at(false, true)], n, col, mat);
            }
        }
    }
    /// A rod from one end to the other, so thick: eight faces round it, its ends closed.
    pub fn rod(&self, a: V3, b: V3, r: f64, col: V3, mat: f64) {
        if self.tiny(2.0 * r) {
            return;
        }
        let n = 8;
        let way = unit(sub(b, a));
        let right = unit(cross(if way[1].abs() > 0.99 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, way));
        let up = cross(way, right);
        let ring = |k: usize| add(mul(right, cos((2.0 * PI * k as f64) / n as f64)), mul(up, sin((2.0 * PI * k as f64) / n as f64)));
        for k in 0..n {
            let (p, q) = (ring(k), ring(k + 1));
            let at = |c: V3, end: V3| Corner::at(add(end, mul(c, r)), c);
            self.poly(&[at(p, a), at(q, a), at(q, b), at(p, b)], col, mat, How::default());
        }
        for (end, dir) in [(a, -1.0), (b, 1.0)] {
            let round: Vec<V3> = (0..n).map(|k| add(end, mul(ring(k), r))).collect();
            self.flat(&round, mul(way, dir), mul(col, 0.85), mat);
        }
    }
    /// A groove: a dark line on a surface, lying on what is so far off it; along its lower side (its far side if it runs up and down) a pale lip,
    /// the groove's wall that faces up catching the light.
    pub fn groove(&self, surf: &Surface, line: &[P2], wide: f64, h: f64, light: Option<Light>) {
        for quad in ribbon(line, wide / 2.0) {
            self.laid(surf, &quad, h + 0.003, colour(mat::GAP), mat::GAP, false, None);
        }
        for l in line.windows(2) {
            let (a, b) = (l[0], l[1]);
            let (du, dv) = (b[0] - a[0], b[1] - a[1]);
            let long = length([du, dv]);
            let long = if long == 0.0 { 1.0 } else { long };
            // (Square to the line, towards its lower side: lower in b, or further along in a for a line running up and down.)
            let (mut nu, mut nv) = (-dv / long, du / long);
            if if dv.abs() < du.abs() { nv > 0.0 } else { nu < 0.0 } {
                (nu, nv) = (-nu, -nv);
            }
            let (o, w) = (wide / 2.0, least([0.012, wide * 0.25]));
            let lip = [[a[0] + nu * o, a[1] + nv * o], [b[0] + nu * o, b[1] + nv * o], [b[0] + nu * (o + w), b[1] + nv * (o + w)], [a[0] + nu * (o + w), a[1] + nv * (o + w)]];
            let lit = light.map_or(1.0, |f| f((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0));
            self.laid(surf, &lip, h + 0.003, mul(colour(mat::HULL), 1.45 * lit), mat::HULL, false, None);
        }
    }
}
