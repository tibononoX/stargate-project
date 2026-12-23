//! What the DHD's triangles are gathered in (today's `dhd/mesh.ts` `Shell`): corners of eight numbers, flat faces, sheets through rows of corners,
//! profiles turned all the way round.
use std::f64::consts::PI;

use base::sums::length;

use super::layout::around;
use super::{V3, cross, or_one, sub, unit};

/// Numbers a corner: its place, its way out, its part, its key's number (a leg's, for a leg).
pub const DHD_CORNER: usize = 8;

/// A corner of a sheet: its place, its way out.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub at: V3,
    pub out: V3,
}

#[derive(Default)]
pub struct Shell {
    pub corners: Vec<f64>,
    pub triangles: Vec<usize>,
}

impl Shell {
    pub fn corner(&mut self, at: V3, out: V3, part: f64, key: f64) -> usize {
        self.corners.extend_from_slice(&at);
        self.corners.extend_from_slice(&out);
        self.corners.extend_from_slice(&[part, key]);
        self.corners.len() / DHD_CORNER - 1
    }

    /// A flat face, its corners in order round it, looking up (or out of the middle when upright).
    pub fn flat(&mut self, points: &[V3], part: f64, key: f64) {
        let mut out = unit(cross(sub(points[1], points[0]), sub(points[2], points[0])));
        let p = points[0];
        if out[1] < -1e-6 || (out[1].abs() < 0.02 && out[0] * p[0] + out[2] * p[2] < 0.0) {
            out = [-out[0], -out[1], -out[2]];
        }
        let at: Vec<usize> = points.iter().map(|q| self.corner(*q, out, part, key)).collect();
        for i in 2..at.len() {
            self.triangles.extend_from_slice(&[at[0], at[i - 1], at[i]]);
        }
    }

    /// A surface through rows of corners, each row as long as the next, smooth across them.
    pub fn sheet(&mut self, rows: &[Vec<At>], part: f64, key: f64) {
        let at: Vec<Vec<usize>> = rows.iter().map(|row| row.iter().map(|c| self.corner(c.at, c.out, part, key)).collect()).collect();
        for i in 1..at.len() {
            for j in 1..at[i].len() {
                let [a, b, c, d] = [at[i - 1][j - 1], at[i - 1][j], at[i][j - 1], at[i][j]];
                self.triangles.extend_from_slice(&[a, b, d, a, d, c]);
            }
        }
    }

    /// A profile (r, y) turned all the way round; `smoothed`: one rounded surface, else a band for each piece of it.
    pub fn turned(&mut self, profile: &[[f64; 2]], part: f64, smoothed: bool, segments: usize) {
        let way = |a: [f64; 2], b: [f64; 2]| {
            let n = or_one(length([b[0] - a[0], b[1] - a[1]]));
            [(a[1] - b[1]) / n, (b[0] - a[0]) / n]
        };
        let pieces: Vec<Vec<[f64; 2]>> = if smoothed { vec![profile.to_vec()] } else { profile.windows(2).map(<[[f64; 2]]>::to_vec).collect() };
        for piece in pieces {
            let outs: Vec<[f64; 2]> = (0..piece.len())
                .map(|i| {
                    let p = piece[i];
                    let before = if i > 0 { way(piece[i - 1], p) } else { way(p, piece[1]) };
                    let after = if i < piece.len() - 1 { way(p, piece[i + 1]) } else { before };
                    [before[0] + after[0], before[1] + after[1]]
                })
                .collect();
            let rows: Vec<Vec<At>> = (0..=segments)
                .map(|s| {
                    let [x, z] = around(1.0, (s as f64 / segments as f64) * 2.0 * PI);
                    piece.iter().zip(&outs).map(|(&[r, y], o)| At { at: [x * r, y, z * r], out: unit([x * o[0], o[1], z * o[0]]) }).collect()
                })
                .collect();
            self.sheet(&rows, part, -1.0);
        }
    }
}
