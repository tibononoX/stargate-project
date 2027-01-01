//! What lies among the trees, on the card: the rocks' grain, two small blocks of noises every rock is painted with.
use wgpu::util::DeviceExt;

use crate::ship::SOFT;

/// The grain's two blocks, as the shaders name them: a soft noise and how it climbs; spots, flecks and two more noises.
pub const GRAIN: [&str; 2] = ["u_relief", "u_marks"];

/// A block of four bytes a place, with its smaller ones (`sizes`: the first `side` a side, each next half as wide).
pub(crate) fn block(device: &wgpu::Device, queue: &crate::writes::Queue, label: &str, side: u32, sizes: &[&[u8]]) -> wgpu::TextureView {
    let bytes = sizes.concat();
    let d = wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
        mip_level_count: sizes.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    crate::pictures::laid(device, queue, &d, &bytes).create_view(&Default::default())
}

/// The grain and the soft noise till they are given: one point of each, the soft noise's level.
pub(crate) fn no_grain(device: &wgpu::Device, queue: &crate::writes::Queue, pictures: &mut std::collections::HashMap<String, wgpu::TextureView>) {
    for (name, point) in [(GRAIN[0], [0; 4]), (GRAIN[1], [0; 4]), (SOFT, [128; 4])] {
        pictures.insert(name.to_string(), block(device, queue, name, 1, &[&point]));
    }
}

/// The rocks' grain on the card, made on any thread that has it: each block with its smaller ones, the first `side` a side; and the soft noise, as the same.
pub struct Grain([wgpu::TextureView; 2], wgpu::TextureView);
impl Grain {
    pub fn of(device: &wgpu::Device, queue: &crate::writes::Queue, side: u32, blocks: [&[&[u8]]; 2], soft: (u32, &[&[u8]])) -> Grain {
        Grain([0, 1].map(|k| block(device, queue, GRAIN[k], side, blocks[k])), block(device, queue, SOFT, soft.0, soft.1))
    }
}
impl crate::scene::Scene {
    /// The rocks' grain given: from then on it is what the things' shaders read; the soft noise with it, but where it came with a ship from another world (`carried`).
    pub fn grain(&mut self, device: &wgpu::Device, grain: Grain) -> Result<(), String> {
        for (name, block) in GRAIN.iter().zip(grain.0) {
            self.data.pictures.insert((*name).to_string(), block);
        }
        if self.data.pictures.get(SOFT).is_none_or(|v| v.texture().width() == 1) {
            self.data.pictures.insert(SOFT.to_string(), grain.1);
        }
        self.regroup(device)
    }
}

/// A thing lying: its foot (m, from the eye's frame's middle) and its size; its turn, how light it is, its ground's slope along x and z; its kind,
/// its cover with its half of the planet and how snow lies there, its year's mean warmth and half its swing.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, base::bytemuck::Pod, base::bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Lain {
    pub place: [f32; 4],
    pub how: [f32; 4],
    pub own: [f32; 4],
}
/// The things of one kind among those lying (a stone's: of one model, `stones::slot`): where they begin and how many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lot {
    pub kind: usize,
    pub first: u32,
    pub count: u32,
}
/// A kind's model on the card: its corners (a stone's nine numbers each; the others', twelve), which makes each corner of each triangle, in numbers of 16
/// bits or of 32; which programs draw it.
pub struct Model {
    corners: wgpu::Buffer,
    index: (wgpu::Buffer, wgpu::IndexFormat),
    count: u32,
    by: Drawn,
}
/// Which programs draw a kind: those of a world's own kinds (`sown.rs`), or its stones' (`stones.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    Sown,
    Stones,
}
impl Drawn {
    /// By a program's name, near or in a sun's map: its stones' (`stones`, `stoneShade`), else its own kinds'.
    pub fn of(program: &str) -> Drawn {
        match program {
            "stones" | "stoneShade" => Drawn::Stones,
            _ => Drawn::Sown,
        }
    }
}
/// Which makes each corner of each triangle.
pub enum Triangles<'a> {
    Narrow(&'a [u16]),
    Wide(&'a [u32]),
}
/// So many lots there may be at the most, one a model: as many as there are places for models, a kind's own, then each form at each of its levels
/// (`stones::slot`). A list of them is made as large once: grown as more kinds came into view, it asked for memory in a frame.
pub const LOTS: usize = crate::stones::slot(crate::sown::MANY - 1, crate::stones::FORMS - 1, crate::stones::Level::Rough) + 1;
/// The kinds' models, and the things lying this frame, by lots of a kind.
pub struct Things {
    models: Vec<Option<Model>>,
    lying: Option<wgpu::Buffer>,
    lots: Vec<Lot>,
}
impl Default for Things {
    fn default() -> Things {
        Things { models: Vec::new(), lying: None, lots: Vec::with_capacity(LOTS) }
    }
}
impl Model {
    /// A model on the card, made on any thread that has it, drawn by those programs.
    pub fn of(device: &wgpu::Device, corners: &[f32], triangles: Triangles<'_>, by: Drawn) -> Model {
        use base::bytemuck::cast_slice;
        let made = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let (index, count) = match triangles {
            Triangles::Narrow(t) => {
                // (A list of whole 16 bits numbers is told in fours of bytes.)
                let padded: Vec<u16> = t.iter().copied().chain(core::iter::repeat_n(0, t.len() % 2)).collect();
                ((made("a thing's triangles", cast_slice(&padded), wgpu::BufferUsages::INDEX), wgpu::IndexFormat::Uint16), t.len())
            }
            Triangles::Wide(t) => ((made("a thing's triangles", cast_slice(t), wgpu::BufferUsages::INDEX), wgpu::IndexFormat::Uint32), t.len()),
        };
        Model { corners: made("a thing's corners", cast_slice(corners), wgpu::BufferUsages::VERTEX), index, count: count as u32, by }
    }
}
impl Things {
    /// A kind's model given.
    pub fn put(&mut self, kind: usize, model: Model) {
        if self.models.len() <= kind {
            self.models.resize_with(kind + 1, || None);
        }
        self.models[kind] = Some(model);
    }
    pub fn has(&self, kind: usize) -> bool {
        self.models.get(kind).is_some_and(Option::is_some)
    }
    /// Those lying this frame, sorted by kind: `lots` says where each kind's begin among `all`.
    pub fn lie(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, all: &[Lain], lots: &[Lot]) {
        let bytes: &[u8] = base::bytemuck::cast_slice(all);
        if self.lying.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.lying = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the things lying"),
                size: (bytes.len() as u64).next_power_of_two().max(1 << 18),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = self.lying.as_ref().filter(|_| !bytes.is_empty()) {
            queue.put(b, 0, bytes);
        }
        self.lots.clear();
        let models = &self.models;
        self.lots.extend(lots.iter().filter(|l| l.count > 0 && models.get(l.kind).is_some_and(Option::is_some)));
    }
    /// How many lie drawn, and in how many draws.
    pub fn count(&self) -> (u32, usize) {
        (self.lots.iter().map(|l| l.count).sum(), self.lots.len())
    }
    /// A kind's model once, as one of its pictures' sides.
    pub(crate) fn draw_side(&self, p: &mut wgpu::RenderPass<'_>, kind: usize, side: u32) {
        let Some(Some(m)) = self.models.get(kind) else { return };
        p.set_vertex_buffer(0, m.corners.slice(..));
        p.set_index_buffer(m.index.0.slice(..), m.index.1);
        p.draw_indexed(0..m.count, 0, side..side + 1);
    }
    /// Those drawn by those programs.
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, by: Drawn) {
        let Some(lying) = &self.lying else { return };
        self.draw_with(p, by, lying, &self.lots);
    }
    /// The ground under each of a world's own kinds near, a part of the window each (`under`).
    pub(crate) fn draw_under(&self, p: &mut wgpu::RenderPass<'_>) {
        let Some(lying) = &self.lying else { return };
        p.set_vertex_buffer(0, lying.slice(..));
        for l in self.lots.iter().filter(|l| self.models.get(l.kind).is_some_and(|m| m.as_ref().is_some_and(|m| m.by == Drawn::Sown))) {
            p.draw(0..4, l.first..l.first + l.count);
        }
    }
    /// Some of them, told in a list of their own (`lying`, by `lots`): those drawn by those programs. (The list told once, as the trees' places: `Trees::draw_with`.)
    pub(crate) fn draw_with(&self, p: &mut wgpu::RenderPass<'_>, by: Drawn, lying: &wgpu::Buffer, lots: &[Lot]) {
        if lots.is_empty() {
            return;
        }
        p.set_vertex_buffer(1, lying.slice(..));
        for l in lots.iter().filter(|l| l.count > 0) {
            let Some(Some(m)) = self.models.get(l.kind).filter(|m| m.as_ref().is_some_and(|m| m.by == by)) else { continue };
            p.set_vertex_buffer(0, m.corners.slice(..));
            p.set_index_buffer(m.index.0.slice(..), m.index.1);
            p.draw_indexed(0..m.count, 0, l.first..l.first + l.count);
        }
    }
}
