//! The DHD, on the card: its model's corners and triangles laid once, with the picture of its keys' symbols; what it is told each frame, one block
//! (`dhd.wgsl`); its shadow in the sun's near map.
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::Made;

/// The block and the picture, as the shaders name them.
pub const BLOCK: &str = "dh";
pub const SYMBOLS: &str = "u_symbols";

/// A uniform's numbers written where the block has them, by today's name (where it is put, four columns of three, a whole matrix here).
pub fn put(block: &mut made::Dhd, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Dhd::PARTS, name, v, name == "u_put");
}

/// A DHD as it is kept on the card: its corners and triangles (so many of the triangles' corners are its solid parts), the picture of its keys' symbols,
/// its block. Made on any thread, then given to whichever scene draws its world (`Scene::dhd_given`).
#[derive(Clone)]
pub struct Kept {
    laid: (wgpu::Buffer, wgpu::Buffer, u32),
    symbols: wgpu::TextureView,
    block: wgpu::Buffer,
    bytes: u64,
}
impl Kept {
    /// Of its corners (eight numbers each), its triangles, how many of their corners are its solid parts; the picture of its keys' symbols, a byte a
    /// pixel, with its smaller sizes (the first `wide` by `high`).
    pub fn of((device, queue): (&wgpu::Device, &wgpu::Queue), (corners, triangles, solid): (&[f32], &[u16], u32), (wide, high): (u32, u32), sizes: &[&[u8]]) -> Kept {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let mut even: Vec<u16> = triangles.to_vec();
        even.resize(even.len().next_multiple_of(2), 0);
        let laid = (buffer("the DHD's corners", bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX), buffer("the DHD's triangles", bytemuck::cast_slice(&even), wgpu::BufferUsages::INDEX), solid.min(triangles.len() as u32));
        let bytes: Vec<u8> = sizes.iter().flat_map(|s| s.iter().copied()).collect();
        let d = wgpu::TextureDescriptor {
            label: Some(SYMBOLS),
            size: wgpu::Extent3d { width: wide, height: high, depth_or_array_layers: 1 },
            mip_level_count: sizes.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let t = device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::MipMajor, &bytes);
        let block = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<made::Dhd>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        Kept { laid, symbols: t.create_view(&Default::default()), block: device.create_buffer(&block), bytes: bytes.len() as u64 }
    }
}

#[derive(Default)]
pub struct Dhd {
    /// Its corners and triangles; so many of the triangles' corners are its solid parts.
    laid: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    /// Whether it stands here this frame, and whether it is drawn.
    here: bool,
    shown: bool,
    /// How the sun's near map sees it, and what its shadow's program reads: made when it is first cast.
    cast: Option<(wgpu::Buffer, wgpu::BindGroup)>,
}
impl Dhd {
    /// This frame: what it is told (none: there is none here); `seen`: whether it is in the view (out of it, it still casts its shadow).
    pub fn tell(&mut self, queue: &wgpu::Queue, data: &Data, now: Option<&made::Dhd>, seen: bool) {
        (self.here, self.shown) = (now.is_some(), now.is_some() && seen);
        if let (Some(told), Some(b)) = (now, data.buffers.get(BLOCK)) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(told));
        }
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.shown {
            self.solid(p);
        }
    }
    fn solid(&self, p: &mut wgpu::RenderPass<'_>) {
        let Some((corners, triangles, solid)) = &self.laid else { return };
        p.set_vertex_buffer(0, corners.slice(..));
        p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..*solid, 0, 0..1);
    }
}

impl crate::scene::Scene {
    /// The DHD given, as it is kept on the card: from then on its programs have their block and their picture.
    pub fn dhd_given(&mut self, device: &wgpu::Device, dhd: &Kept) -> Result<(), String> {
        self.dhd_kept(dhd);
        self.regroup(device)
    }
    /// The same, its groups not made again.
    pub(crate) fn dhd_kept(&mut self, dhd: &Kept) {
        (self.dhd.laid, self.dhd.cast) = (Some(dhd.laid.clone()), None);
        self.data.pictures.insert(SYMBOLS.to_string(), dhd.symbols.clone());
        self.data.buffers.insert(BLOCK.into(), dhd.block.clone());
        self.data.bytes += dhd.block.size() + dhd.bytes;
    }
    /// Whether it is, in the numbers the scene has now.
    pub fn dhd_has(&self) -> bool {
        self.dhd.laid.is_some() && self.data.buffers.contains_key(BLOCK) && self.data.pictures.contains_key(SYMBOLS)
    }
    /// This frame's DHD: `Dhd::tell`.
    pub fn dhd_told(&mut self, queue: &wgpu::Queue, now: Option<&made::Dhd>, seen: bool) {
        self.dhd.tell(queue, &self.data, now, seen);
    }
    /// Its shadow added to the sun's near map, just drawn again as the light sees by `see`, as the gate's is (`gate_cast`).
    pub fn dhd_cast(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), onto: usize, see: &[f32; 16]) {
        const NAME: &str = "dhdshade";
        let (Some(suns), Some(Made::Draws(program)), true) = (&self.suns, self.programs.get(NAME, None), self.dhd.here && self.dhd_has()) else { return };
        if self.dhd.cast.is_none() {
            let d = wgpu::BufferDescriptor { label: Some("how the light sees the DHD"), size: size_of::<made::Draw>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            let sees = device.create_buffer(&d);
            let (Some(layout), Some(binds)) = (self.programs.own.get(NAME), self.programs.binds.get(NAME)) else { return };
            let Ok(group) = Source { data: &self.data, pictures: None, draws: Some(&sees), own: None, numbers: &[], but: &[] }.group(device, NAME, layout, binds) else { return };
            self.dhd.cast = Some((sees, group));
        }
        let Some((sees, group)) = &self.dhd.cast else { return };
        queue.write_buffer(sees, 0, bytemuck::bytes_of(see));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let depth = wgpu::RenderPassDepthStencilAttachment { view: &suns.maps[onto], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the DHD in the sun's map"), depth_stencil_attachment: Some(depth), ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, group, &[0]);
            self.dhd.solid(&mut p);
        }
        queue.submit([encoder.finish()]);
    }
}
