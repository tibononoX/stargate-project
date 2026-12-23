//! What a mesh of the gate is built with (today's `Build`): faces, flat or round the middle, and engraved lines; stored in 32 bits as they are made.
use base::sums::{cos, length, sin};

use super::layout::{DEG, polar};
use super::{CORNER, LINE, LIT, Mesh, V2, V3, moves, part, sign};

pub struct Build {
    corners: Vec<f32>,
    triangles: Vec<u16>,
    lines: Vec<f32>,
    /// What is made next moves with this (`moves`).
    pub moves: f64,
}
impl Default for Build {
    fn default() -> Self {
        Self { corners: Vec::new(), triangles: Vec::new(), lines: Vec::new(), moves: moves::NONE }
    }
}

impl Build {
    fn corner(&mut self, at: V3, out: V3, stone: f64, part: f64, seed: f64) -> usize {
        for v in [at[0], at[1], at[2], out[0], out[1], out[2], stone, part + 10.0 * self.moves, seed] {
            self.corners.push(v as f32);
        }
        self.corners.len() / CORNER - 1
    }
    fn fan(&mut self, ids: &[usize]) {
        for i in 2..ids.len() {
            self.triangles.extend([ids[0] as u16, ids[i - 1] as u16, ids[i] as u16]);
        }
    }

    /// A flat face of plain stone without hollows, looking towards the viewer.
    pub fn face(&mut self, points: &[V3], stone: f64) {
        self.face_as(points, stone, part::STONE, 0.0, [0.0, 0.0, 1.0]);
    }
    /// A flat face without hollows, looking the way of `to`.
    pub fn face_as(&mut self, points: &[V3], stone: f64, part: f64, seed: f64, to: V3) {
        // Its way out, from all its corners; none made with no area.
        let mut n = [0f64; 3];
        for (i, p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            for k in 0..3 {
                n[k] += (p[(k + 1) % 3] - q[(k + 1) % 3]) * (p[(k + 2) % 3] + q[(k + 2) % 3]);
            }
        }
        let long = length(n);
        if long < 1e-9 {
            return;
        }
        let size = long * if n[0] * to[0] + n[1] * to[1] + n[2] * to[2] < 0.0 { -1.0 } else { 1.0 };
        let out = [n[0] / size, n[1] / size, n[2] / size];
        let ids: Vec<usize> = points.iter().map(|p| self.corner(*p, out, stone, part, seed)).collect();
        self.fan(&ids);
    }

    /// A flat piece whose way out is given for all of it.
    pub fn plate(&mut self, points: &[V3], out: V3, stone: f64, part: f64, seed: f64) {
        let ids: Vec<usize> = points.iter().map(|p| self.corner(*p, out, stone, part, seed)).collect();
        self.fan(&ids);
    }
    /// A flat piece whose way out is given for each corner.
    pub fn plate_each(&mut self, points: &[V3], out: &[V3], stone: f64, part: f64, seed: f64) {
        let ids: Vec<usize> = points.iter().zip(out).map(|(p, o)| self.corner(*p, *o, stone, part, seed)).collect();
        self.fan(&ids);
    }

    /// A band of plain stone round the middle, from (r0, z0) to (r1, z1), between two angles.
    pub fn band(&mut self, from: V2, to: V2, round: V2, stone: f64) {
        self.band_as(from, to, round, stone, part::STONE, 0.0);
    }
    /// A band round the middle: outwards it looks at the viewer; straight forward, at the middle.
    pub fn band_as(&mut self, [r0, z0]: V2, [r1, z1]: V2, [a0, a1]: V2, stone: f64, part: f64, seed: f64) {
        let steps = ((a1 - a0) / (2.0 * DEG)).ceil().max(1.0);
        let size = length([r1 - r0, z1 - z0]);
        let (inward, forward) = ((z1 - z0) / size, (r1 - r0) / size);
        let mut last: Option<[usize; 2]> = None;
        for i in 0..=steps as usize {
            let a = a0 + ((a1 - a0) * i as f64) / steps;
            let out = [-inward * sin(a), -inward * cos(a), forward];
            let ([x0, y0], [x1, y1]) = (polar(r0, a), polar(r1, a));
            let ids = [self.corner([x0, y0, z0], out, stone, part, seed), self.corner([x1, y1, z1], out, stone, part, seed)];
            if let Some(last) = last {
                self.triangles.extend([last[0], last[1], ids[0], ids[0], last[1], ids[1]].map(|v| v as u16));
            }
            last = Some(ids);
        }
    }

    /// A line through some places, each at its own height (along a curve, half its width is made negative: its pieces then don't overlap).
    pub fn line(&mut self, points: &[V3], half: f64, light: f64, fine: f64) {
        for i in 1..points.len() {
            let ([x0, y0, z0], [x1, y1, z1]) = (points[i - 1], points[i]);
            for v in [x0, y0, x1, y1, z0, half, light, fine + 2.0 * self.moves, z1] {
                self.lines.push(v as f32);
            }
        }
    }
    /// A groove, dark, its far side catching the light.
    pub fn groove(&mut self, points: &[V3], half: f64, light: f64, fine: f64, lit: f64) {
        self.line(points, half, light, fine);
        self.line(points, sign(half) * 0.00045, LIT + lit, (fine + 0.4).min(1.0));
    }
    /// A line along an arc, at a height.
    pub fn arc(&mut self, r: f64, [a0, a1]: V2, z: f64, half: f64, light: f64, fine: f64) {
        let steps = ((a1 - a0) / (2.5 * DEG)).ceil().max(1.0);
        let points: Vec<V3> = (0..=steps as usize)
            .map(|i| {
                let [x, y] = polar(r, a0 + ((a1 - a0) * i as f64) / steps);
                [x, y, z]
            })
            .collect();
        self.line(&points, -half, light, fine);
    }

    pub fn done(self) -> Mesh {
        let count = self.lines.len() / LINE;
        Mesh { corners: self.corners, triangles: self.triangles, lines: self.lines, count }
    }
}
