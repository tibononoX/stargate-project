//! What is seen of the jumper's speed (rust/docs/systems/the-feel-of-speed.md), on the card: the lines that come under it in space, each a fine one in the
//! eye's own frame, its light added to the view before the HUD's marks and hidden by whatever is nearer (`pass/sped.wgsl`).
use base::bytemuck::{self, Pod, Zeroable};
use crate::writes::Writes;

/// Its block and its marks, as the shaders name them; so many marks at the most.
pub const BLOCK: &str = "sped";
pub const MARKS: &str = "spedMarks";
pub const MOST: usize = 512;

/// What its pass is told each frame: the window, px; a pixel's way from the eye a pixel off the middle (one over the focal length); their
/// light, a whole one's (premultiplied).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub window: [f32; 2],
    pub per_px: f32,
    pub pad: f32,
    pub light: [f32; 4],
}
/// A grain, twice four numbers: its tail in the eye's frame (right, up, ahead; m) and half its width (m); its head, and how strong it is.
pub type Mark = [[f32; 4]; 2];

#[derive(Default)]
pub struct Sped {
    count: u32,
}
impl Sped {
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        p.draw(0..4, 0..self.count);
    }
    pub(crate) fn drawn(&self) -> bool {
        self.count > 0
    }
}

impl crate::scene::Scene {
    /// Its lists made, on this card and in this view: once, before the first frame that may show any.
    pub fn sped_put(&mut self, device: &wgpu::Device) -> Result<(), String> {
        for (name, bytes, usage) in [(BLOCK, size_of::<Block>(), wgpu::BufferUsages::UNIFORM), (MARKS, MOST * size_of::<Mark>(), wgpu::BufferUsages::STORAGE)] {
            let d = wgpu::BufferDescriptor { label: Some(name), size: bytes as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            self.data.buffers.insert(name.into(), device.create_buffer(&d));
        }
        self.regroup(device)
    }
    pub fn sped_has(&self) -> bool {
        self.data.buffers.contains_key(MARKS)
    }
    /// This frame's (none: nothing of it is drawn).
    pub fn sped_told(&mut self, queue: &wgpu::Queue, block: &Block, marks: &[Mark]) {
        let n = if self.sped_has() { marks.len().min(MOST) } else { 0 };
        self.sped.count = n as u32;
        if n == 0 {
            return;
        }
        for (name, bytes) in [(BLOCK, bytemuck::bytes_of(block)), (MARKS, bytemuck::cast_slice(&marks[..n]))] {
            if let Some(b) = self.data.buffers.get(name) {
                queue.put(b, 0, bytes);
            }
        }
    }
}
