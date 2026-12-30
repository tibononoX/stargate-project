//! What its place lays on the gate and its DHD (green, moss, dust, rime, snow), in a block of its own that both their programs read (`worn.wgsl`): none of it
//! till it is told, told again as it changes with the season.
use base::bytemuck::{self, Pod, Zeroable};
use crate::writes::Writes;

/// What lies on them, as `worn.wgsl` `Worn` has it, line for line.
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
#[repr(C)]
pub struct Worn {
    pub film: [f32; 4],
    pub moss: [f32; 4],
    pub dust: [f32; 4],
    pub cold: [f32; 4],
    pub round: [[f32; 4]; 8],
    pub kept: [f32; 4],
}

/// The block, as the shaders name it.
pub(crate) const BLOCK: &str = "wrn";

impl crate::scene::Scene {
    /// Its block there, as they are given: nothing on them yet.
    pub(crate) fn worn_held(&mut self, device: &wgpu::Device) {
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Worn>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.data.buffers.entry(BLOCK.into()).or_insert_with(|| device.create_buffer(&d));
    }
    /// What lies on them now.
    pub fn worn_told(&self, queue: &wgpu::Queue, now: &Worn) {
        if let Some(buffer) = self.data.buffers.get(BLOCK) {
            queue.put(buffer, 0, bytemuck::bytes_of(now));
        }
    }
}
