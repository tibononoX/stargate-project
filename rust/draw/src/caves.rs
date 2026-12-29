//! The caves near, on the card (rust/docs/systems/caves-made.md; docs/rust-plan/27-caves.md, C3): each its walls' mesh, given once as it is made, and what it is told each
//! frame, where it lies and what it is painted as. Drawn with what stands on the land, before the land's colour.
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

/// Their list, as the shaders name it (`cave.wgsl`); so many at once at the most.
pub const BLOCK: &str = "cavesOf";
pub const MOST: usize = 4;

/// A wall's corner: where it is in the cave, m; its way out, into the cave; how much of the sky it sees, 0 to 1; how much land lies over it, m.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Corner {
    pub at: [f32; 3],
    pub out: [f32; 3],
    pub sky: f32,
    pub over: f32,
}
/// What one is told (`cave.wgsl` `CaveOf`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Told {
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub back: [f32; 4],
    pub at: [f32; 4],
    pub rock: [f32; 4],
    pub dust: [f32; 4],
    pub how: [f32; 4],
    pub mouth: [f32; 4],
    pub wide: [f32; 4],
    pub tall: [f32; 4],
}
/// A cave's walls on the card, made on any thread that has it.
#[derive(Clone)]
pub struct Walls {
    corners: wgpu::Buffer,
    faces: wgpu::Buffer,
    count: u32,
}
impl Walls {
    pub fn of(device: &wgpu::Device, corners: &[Corner], faces: &[[u32; 3]]) -> Walls {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        Walls {
            corners: buffer("a cave's corners", bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX),
            faces: buffer("a cave's triangles", bytemuck::cast_slice(faces), wgpu::BufferUsages::INDEX),
            count: 3 * faces.len() as u32,
        }
    }
}

/// Those there are, each at its number; which are drawn this frame, a bit each.
#[derive(Default)]
pub struct Caves {
    walls: [Option<Walls>; MOST],
    drawn: u32,
    which: Option<wgpu::Buffer>,
}
impl Caves {
    pub(crate) fn drawn(&self) -> bool {
        self.drawn != 0
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        let Some(which) = &self.which else { return };
        for (k, w) in self.walls.iter().enumerate().filter(|(k, _)| self.drawn >> k & 1 == 1) {
            let Some(w) = w else { continue };
            p.set_vertex_buffer(0, w.corners.slice(..));
            p.set_vertex_buffer(1, which.slice(..));
            p.set_index_buffer(w.faces.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..w.count, 0, k as u32..k as u32 + 1);
        }
    }
}

impl crate::scene::Scene {
    /// Their list made, on this card: once, before the first cave's frame.
    pub fn caves_put(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: (MOST * size_of::<Told>()) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        let count: [u32; MOST] = core::array::from_fn(|k| k as u32);
        self.caves.which = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("which cave"), contents: bytemuck::cast_slice(&count), usage: wgpu::BufferUsages::VERTEX }));
        self.regroup(device)
    }
    pub fn caves_has(&self) -> bool {
        self.caves.which.is_some()
    }
    /// One's walls given, at its number, or taken away.
    pub fn cave_walls(&mut self, at: usize, walls: Option<Walls>) {
        self.caves.walls[at] = walls;
    }
    /// This frame's: what each is told, at its number (none: not drawn).
    pub fn caves_told(&mut self, queue: &wgpu::Queue, told: &[Option<Told>; MOST]) {
        self.caves.drawn = 0;
        let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.caves.which.is_some()) else { return };
        for (k, t) in told.iter().enumerate() {
            if let Some(t) = t {
                queue.write_buffer(b, (k * size_of::<Told>()) as u64, bytemuck::bytes_of(t));
                self.caves.drawn |= 1 << k;
            }
        }
    }
}
