//! The water's own top near the eye (docs/rust-plan/28-water, WA3; pass/water.wgsl): the land's pieces drawn once more at their water's height, over what lies under it.
use core::ops::Range;

use crate::scene::Scene;
use world::pieces::Quarter;

/// Past so far off no water is drawn apart from its bed, m: `world/rules/apart.wgsl`'s `APART_NONE_`.
const NONE: f64 = 240.0;

/// Which pieces may have any that near, run by run: by how far off they lie along the ground, however high or low their water does.
pub(crate) fn near(quarters: &[Quarter], radius: f64, out: &mut Vec<Range<u32>>) {
    out.clear();
    let long = |v: [f64; 3]| v.iter().map(|v| v * v).sum::<f64>().sqrt();
    let three = |q: &Quarter, k: usize| [q[k], q[k + 1], q[k + 2]].map(f64::from);
    for (k, q) in (0u32..).zip(quarters) {
        let (middle, from) = (three(q, 0), three(q, 12));
        let l = long(middle);
        let up = middle.map(|v| v / l);
        let high: f64 = (0..3).map(|k| up[k] * from[k]).sum();
        // (A piece is 32 of its steps wide: from its middle to its corner 23.)
        if long([0, 1, 2].map(|k| from[k] - high * up[k])) > NONE + 23.0 * radius * long(three(q, 4)) / l {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.end == k => last.end = k + 1,
            _ => out.push(k..k + 1),
        }
    }
}

impl Scene {
    pub(crate) fn water_drawn(&self, p: &mut wgpu::RenderPass<'_>, base: &str) {
        if self.with(p, base, None).is_none() {
            return;
        }
        p.set_vertex_buffer(0, self.data.grid.slice(..));
        p.set_vertex_buffer(1, self.data.pieces.slice(..));
        p.set_index_buffer(self.data.index.slice(..), wgpu::IndexFormat::Uint16);
        let triangles = (self.given.index.len() / 2) as u32;
        self.watered.iter().for_each(|these| p.draw_indexed(0..triangles, 0, these.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces within reach are drawn, in as few runs as they lie in; those past it are not. The shader's own reach is the one they are chosen by.
    #[test]
    fn the_pieces_near_are_those_the_shader_may_draw() {
        let radius = 6.0e6;
        let one = |off: f32, step: f32| -> Quarter {
            let mut q = [0.0; 16];
            (q[1], q[4], q[12], q[13]) = (1.0, step / radius as f32, off, -2.0);
            q
        };
        let mut out = Vec::new();
        near(&[one(0.0, 1.0), one(255.0, 1.0), one(300.0, 1.0), one(3000.0, 200.0), one(5000.0, 200.0)], radius, &mut out);
        assert_eq!(out, [0..2, 3..4]);
        assert!(include_str!("../../world/rules/apart.wgsl").contains(&format!("const APART_NONE_: f32 = {NONE:.1};")));
    }
}
