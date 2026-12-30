//! What the jumper's HUD lays on the land itself (rust/docs/systems/marks-on-the-land.md), on the card: where it may set down, the land's edges in the dark, the
//! sweep; one pass over the view by the depth it was drawn with, before the HUD's own marks (`pass/onland.wgsl`): on the very ground, hidden by what stands
//! before it.
use base::bytemuck::{self, Pod, Zeroable};
use crate::writes::Writes;

/// Its block, as the shaders name it.
pub const BLOCK: &str = "onland";

/// An outline on the ground, in the eye's frame (right, up, ahead; m): its middle and how strong it is (0: none); its level way right and how much the
/// ground rises along it a metre; the same ahead; its colour, and 1 where the ground refuses it.
pub type Print = [[f32; 4]; 4];

/// What its pass is told each frame, all in the eye's frame (m): the window, px; a pixel's way from the eye a pixel off the middle (one over the focal
/// length); how bright it all is; the way up and how much the eye lacks light (0 to 1); the jumper, the middle of its room (then 1 where the eye is in it)
/// and its three ways, port, roof and nose, each with half of how far it reaches there; two outlines; the sweep, the ground it goes out from and for how
/// long it has gone, s (none: under 0); the gate's middle and how far round it reaches (0: none); the colour of the edges in the dark; which ship's outline (its last, `sim::craft::Craft::number`: the
/// rest as `sole_given` had it, put in here); how the first outline is, what stands in its way, where its ground refuses it (`onland.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub window: [f32; 2],
    pub per_px: f32,
    pub bright: f32,
    pub up: [f32; 4],
    pub middle: [f32; 4],
    pub port: [f32; 4],
    pub top: [f32; 4],
    pub nose: [f32; 4],
    pub prints: [Print; 2],
    pub sweep: [f32; 4],
    pub gate: [f32; 4],
    pub edge: [f32; 4],
    pub sole: [f32; 4],
    pub how: [f32; 4],
    pub against: [[f32; 4]; 4],
    pub ill: [[f32; 4]; 3],
}
impl Block {
    /// Whether there is anything to lay: else no pixel of it is drawn.
    pub fn any(&self) -> bool {
        self.bright > 0.0 && (self.up[3] > 0.0 || self.sweep[3] >= 0.0 || self.prints.iter().any(|p| p[0][3] > 0.0))
    }
}

#[derive(Default)]
pub struct OnLand {
    shown: bool,
}
impl OnLand {
    pub(crate) fn drawn(&self) -> bool {
        self.shown
    }
}

impl crate::scene::Scene {
    /// Its block made, on this card and in this view: once, before the first frame that may show any.
    pub fn onland_put(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Block>() as u64, usage, mapped_at_creation: false };
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        self.regroup(device)
    }
    pub fn onland_has(&self) -> bool {
        self.data.buffers.contains_key(BLOCK)
    }
    /// This frame's (nothing in it: nothing of it is drawn).
    pub fn onland_told(&mut self, queue: &wgpu::Queue, block: &Block) {
        self.onland.shown = block.any() && self.onland_has();
        if let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.onland.shown) {
            queue.put(b, 0, bytemuck::bytes_of(&Block { sole: self.soles.outline(block.sole[3]), ..*block }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing is drawn where there is nothing to lay, nor with the HUD's power down; anything of the three is enough.
    #[test]
    fn nothing_is_drawn_where_there_is_nothing_to_lay() {
        let none = Block { bright: 1.0, sweep: [0.0, 0.0, 0.0, -1.0], ..Block::default() };
        assert!(!none.any());
        let mut print = none;
        print.prints[1][0][3] = 0.5;
        let dark = Block { up: [0.0, 1.0, 0.0, 0.2], ..none };
        let swept = Block { sweep: [0.0; 4], ..none };
        for b in [print, dark, swept] {
            assert!(b.any() && !Block { bright: 0.0, ..b }.any());
        }
        assert_eq!(size_of::<Block>() % 16, 0);
    }
}
