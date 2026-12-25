//! The sun in the eye, laid over the view once all is drawn (`pass/shafts.wgsl`, screen).
//! Its glare (the owner, 2026-12-21: "Some weird glare still happens, make its light behave realistically"): the light scattered in the eye itself, so over
//! all that is before it alike, at each point by its own way. The frame's `glareAt` was worked out by every pass made from today's, the trees' and things' at
//! their corners, and spread over each triangle: near the sun it climbs as 10/θ³, so a leaf's card was lit whole where a corner was near it (pale patches in
//! the shapes of crowns, with the sun hidden). Those passes are told it as none (`made_blind`); it is laid here alone, held to how much of the sun is seen.
//! Its light through what stands before it (today's sunShafts.ts; the owner, 2026-12-13, the woods with the sun low behind the trees: "the sun's disc and its
//! glare broken by the crowns, the light through their gaps and round their edges, the sky between them"): the bright sky round the sun in the view spread
//! toward the sun at a quarter of the size (`pass/rays.wgsl`). Only while the sun is up (`Moment.shafts`, world::sky::given) and in the view or near it.
use base::bytemuck::{Pod, Zeroable};

use crate::bound::made;

/// How far out of the window the sun may be, a share of the window.
const OUT: f64 = 0.6;

/// How it is laid: as light, a screen (today's ONE, ONE_MINUS_SRC_COLOR), what the view holds besides kept.
pub const SCREEN: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrc, operation: wgpu::BlendOperation::Add },
    alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
};

/// What a program draws: the points over the sun's disc (sunseen.rs) as points; triangles, in a strip or not.
pub fn topology(base: &str, strip: bool) -> wgpu::PrimitiveTopology {
    match (base, strip) {
        ("sunseen", _) => wgpu::PrimitiveTopology::PointList,
        ("solidEdges", _) => wgpu::PrimitiveTopology::LineList,
        (_, true) => wgpu::PrimitiveTopology::TriangleStrip,
        _ => wgpu::PrimitiveTopology::TriangleList,
    }
}

/// What its passes are told (`shafts.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    sun: [f32; 2],
    aspect: f32,
    per_rad: f32,
    colour: [f32; 3],
    on: f32,
    window: [f32; 2],
    /// How much of the glow's picture is laid (`glow.rs`).
    pub glows: f32,
    /// How high the middle of the open gate's water stands, m (0: none is drawn): no light comes through it.
    pub pool: f32,
    glare: [f32; 4],
    suns: [[f32; 4]; 2],
}

/// The glare the passes made from today's are told, none: zero where a frame's block `into` holds it, once the frame `f` is written there. Answers it as `f`
/// has it: the sun's (its colour by how much is left of it), the other suns'.
pub fn made_blind(queue: &wgpu::Queue, into: &wgpu::Buffer, f: &world::given::Frame) -> ([f32; 4], [[f32; 4]; 2]) {
    let at = |o: usize| o as u64;
    queue.write_buffer(into, at(core::mem::offset_of!(made::Frame, u_glare) + 12), &[0; 4]);
    for k in 0..2 {
        queue.write_buffer(into, at(core::mem::offset_of!(made::Frame, u_sunsGlare) + 16 * k), &[0; 12]);
    }
    let (g, suns) = (f.u_glare, f.u_sunsGlare);
    ([g.x * g.w, g.y * g.w, g.z * g.w, 0.0], suns.map(|s| [s.x, s.y, s.z, s.w]))
}

/// None of it laid this frame, whatever was told: where the sun is not what the eye sees (`through.rs`).
pub fn none_laid(queue: &wgpu::Queue, into: &wgpu::Buffer) {
    for at in [core::mem::offset_of!(Block, on), core::mem::offset_of!(Block, glows), core::mem::offset_of!(Block, glare) + 12] {
        queue.write_buffer(into, at as u64, &[0; 4]);
    }
}

/// What they are told for a view `see` (column after column) of a window so large: the sun's way `sun` in the land's frame (its fourth: its radius, 0 none),
/// the colour of its light through what stands as strong as it is laid (`Moment.shafts`), the suns' glare (`made_blind`). Whether the light through what
/// stands is drawn, and whether anything is laid.
pub fn told(see: &[f32; 16], sun: [f32; 4], colour: [f32; 3], (glare, suns): ([f32; 4], [[f32; 4]; 2]), [w, h]: [u32; 2]) -> (Block, [bool; 2]) {
    let mut b = Block { glare, suns, window: [w as f32, h as f32], aspect: w as f32 / h.max(1) as f32, ..Block::default() };
    b.glare[3] = if glare[..3].iter().chain(suns.iter().flat_map(|s| &s[..3])).any(|c| *c > 0.0) { 1.0 } else { 0.0 };
    let rays = through(see, sun, colour, [w, h]);
    if let Some((at, per_rad)) = rays {
        (b.sun, b.per_rad, b.colour, b.on) = (at, per_rad, colour, 1.0);
    }
    (b, [rays.is_some(), rays.is_some() || b.glare[3] > 0.0])
}

/// Where the sun falls on the window and how many window heights a radian is, where its light through what stands is drawn.
fn through(see: &[f32; 16], sun: [f32; 4], colour: [f32; 3], [w, h]: [u32; 2]) -> Option<([f32; 2], f32)> {
    if sun[3] <= 0.0 || colour.iter().all(|c| *c <= 0.0) || w < 8 || h < 8 {
        return None;
    }
    let c = [0, 1, 3].map(|r| (0..3).map(|k| f64::from(see[4 * k + r]) * f64::from(sun[k])).sum::<f64>());
    if c[2] <= 1e-6 {
        return None;
    }
    let [x, y] = [c[0] / c[2], c[1] / c[2]];
    if x.abs() > 1.0 + 2.0 * OUT || y.abs() > 1.0 + 2.0 * OUT {
        return None;
    }
    // (The projection's own scale up the window: its second row.)
    let per_rad = 0.5 * [1, 5, 9].map(|k| f64::from(see[k]).powi(2)).iter().sum::<f64>().sqrt();
    Some(([(0.5 + 0.5 * x) as f32, (0.5 + 0.5 * y) as f32], per_rad as f32))
}

#[cfg(test)]
mod tests {
    use super::told;

    #[test]
    fn drawn_while_the_sun_is_near_the_view() {
        let see = packet::eye::see(&packet::Eye { yaw: 0.0, pitch: 0.0, roll: 0.0, at: [0.0; 3], wide: 1.0 }, 1.0);
        let none = ([0.0; 4], [[0.0; 4]; 2]);
        let (b, on) = told(&see, [0.0, 0.0, -1.0, 0.005], [1.0; 3], none, [800, 800]);
        assert_eq!((b.sun, b.aspect, on), ([0.5, 0.5], 1.0, [true; 2]));
        assert_eq!(told(&see, [0.0, 0.0, 1.0, 0.005], [1.0; 3], none, [800, 800]).1, [false; 2], "behind");
        assert_eq!(told(&see, [0.0, 0.0, -1.0, 0.005], [0.0; 3], none, [800, 800]).1, [false; 2], "no light");
        assert_eq!(told(&see, [0.0, 0.0, 1.0, 0.005], [1.0; 3], ([0.0, 0.0, 2.0, 0.0], [[0.0; 4]; 2]), [800, 800]).1, [false, true], "its glare alone");
    }
}
