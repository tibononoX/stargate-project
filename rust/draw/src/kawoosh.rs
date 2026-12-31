//! The kawoosh, on the card: drawn apart as today's is, into a picture of its own of four samples a pixel (how much of each pixel it covers, and
//! its colour; its own depth), in two passes over three meshes (its puffs, its body, its spray's tufts); that picture brought to one sample a
//! pixel, smeared as it grows, and laid over the view.
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::groups::Source;
use crate::horizon::FORMAT;
use crate::programs::Made;

/// Its block, the gain it is laid with, and its picture, as the shaders name them.
pub const BLOCK: &str = "pff";
pub const GAIN: &str = "lyd";
pub const PICTURE: &str = "u_picture";
pub const NEAR: &str = "u_plumeDeep";
pub use crate::horizon::{PLUME_DEEP as DEEP, PLUME_SAMPLES as SAMPLES};

/// A uniform's numbers written where its block has them, by today's name.
pub fn put(block: &mut made::Puffs, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Puffs::PARTS, name, v, false);
}

/// Its picture at a size: the samples drawn into (cover, colour, depth), the picture of one sample they are brought to, and the one laid.
struct Picture {
    size: [u32; 2],
    samples: [wgpu::TextureView; 3],
    aside: (wgpu::Texture, wgpu::TextureView),
    plume: wgpu::Texture,
    /// What its program reads, and what smears it.
    groups: [wgpu::BindGroup; 2],
}
#[derive(Default)]
pub struct Kawoosh {
    /// Its meshes' corners and triangles: puffs, body, tufts.
    meshes: Vec<(wgpu::Buffer, wgpu::Buffer)>,
    /// Each puff's place, and for how many there is room.
    places: Option<(wgpu::Buffer, usize)>,
    picture: Option<Picture>,
    /// Whether its samples are still to be cleared this frame, and whether it is laid over the view.
    fresh: bool,
    shown: bool,
}
impl Kawoosh {
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.shown {
            p.draw(0..4, 0..1);
        }
    }
}

impl crate::scene::Scene {
    /// Its three meshes laid (`sim::vortex::told`: puffs, body, tufts; two numbers a corner) and its blocks' room made.
    pub fn kawoosh_put(&mut self, device: &wgpu::Device, meshes: [(&[f32], &[u16]); 3]) {
        let buffer = |label, contents, usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        self.kawoosh.meshes = meshes.iter().map(|(c, t)| (buffer("the kawoosh's corners", bytemuck::cast_slice(c), wgpu::BufferUsages::VERTEX), buffer("its triangles", bytemuck::cast_slice(t), wgpu::BufferUsages::INDEX))).collect();
        for (name, size) in [(BLOCK, size_of::<made::Puffs>()), (GAIN, 16)] {
            let d = wgpu::BufferDescriptor { label: Some(name), size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            self.data.buffers.insert(name.into(), device.create_buffer(&d));
        }
        self.kawoosh.picture = None;
    }
    pub fn kawoosh_has(&self) -> bool {
        self.kawoosh.meshes.len() == 3 && self.data.buffers.contains_key(BLOCK)
    }
    /// Whether the programs it is drawn with are there.
    pub fn kawoosh_can(&self) -> bool {
        ["puffs0", "puffs1", "lay"].iter().all(|n| self.programs.get(n, None).is_some())
    }
    /// A frame's picture begun, at this size: made anew where it was another; its samples cleared at its first draw.
    pub fn kawoosh_begun(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Result<(), String> {
        self.kawoosh.fresh = true;
        if self.kawoosh.picture.as_ref().is_some_and(|p| p.size == size) {
            return Ok(());
        }
        let made = |label, format, samples, usage| {
            let d = wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            };
            device.create_texture(&d)
        };
        use wgpu::TextureUsages as U;
        let view = |t: &wgpu::Texture| t.create_view(&Default::default());
        let samples = [made("the kawoosh's cover", FORMAT, SAMPLES, U::RENDER_ATTACHMENT), made("its colour", FORMAT, SAMPLES, U::RENDER_ATTACHMENT), made("its depth", DEEP, SAMPLES, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING)];
        let both = U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST;
        let (aside, plume) = (made("its picture, as drawn", FORMAT, 1, both), made(PICTURE, FORMAT, 1, both));
        self.data.pictures.insert(PICTURE.to_string(), view(&plume));
        self.data.pictures.insert(NEAR.to_string(), view(&samples[2]));
        let (aside_view, source) = (view(&aside), Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] });
        let group = |name: &str, from: &Source| -> Result<wgpu::BindGroup, String> {
            let (Some(layout), Some(binds)) = (self.programs.own.get(name), self.programs.binds.get(name)) else { return Err(format!("{name}: no such program")) };
            from.group(device, name, layout, binds)
        };
        let but = [(crate::horizon::ASIDE, &aside_view)];
        let groups = [group("puffs0", &source)?, group("smear", &Source { but: &but, ..source })?];
        self.kawoosh.picture = Some(Picture { size, samples: samples.each_ref().map(view), aside: (aside, aside_view), plume, groups });
        self.regroup(device)
    }
    /// Each puff's place this frame, nearest first (eight numbers each).
    pub fn kawoosh_places(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), places: &[f32]) {
        let bytes: &[u8] = bytemuck::cast_slice(places);
        match &self.kawoosh.places {
            Some((buffer, room)) if *room >= bytes.len() => queue.put(buffer, 0, bytes),
            _ => {
                let mut whole = bytes.to_vec();
                whole.resize(bytes.len().max(32), 0);
                let d = wgpu::util::BufferInitDescriptor { label: Some("the kawoosh's puffs"), contents: &whole, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST };
                self.kawoosh.places = Some((device.create_buffer_init(&d), whole.len()));
            }
        }
    }
    /// A draw of it into its samples, as its program is told: which mesh (puffs, body, tufts), so many of its triangles' corners, so many times;
    /// `lit`: its second pass, its colour where its first left its depth.
    pub fn kawoosh_drawn(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), told: &made::Puffs, (mesh, count, times): (usize, u32, u32), lit: bool) {
        if self.kawoosh.places.is_none() {
            self.kawoosh_places((device, queue), &[0.0; 8]);
        }
        let k = &self.kawoosh;
        let (Some(picture), Some((corners, triangles)), Some((places, _)), Some(block)) = (&k.picture, k.meshes.get(mesh), &k.places, self.data.buffers.get(BLOCK)) else { return };
        let Some(Made::Draws(program)) = self.programs.get(if lit { "puffs1" } else { "puffs0" }, None) else { return };
        queue.put(block, 0, bytemuck::bytes_of(told));
        let load = |clear| if self.kawoosh.fresh { wgpu::LoadOp::Clear(clear) } else { wgpu::LoadOp::Load };
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let colour = |view, resolve_target| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: wgpu::Operations { load: load(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } });
            let depth = wgpu::RenderPassDepthStencilAttachment { view: &picture.samples[2], depth_ops: Some(wgpu::Operations { load: if self.kawoosh.fresh { wgpu::LoadOp::Clear(0.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }), stencil_ops: None };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("the kawoosh"),
                color_attachments: &[colour(&picture.samples[0], None), colour(&picture.samples[1], Some(&picture.aside.1))],
                depth_stencil_attachment: Some(depth),
                ..Default::default()
            });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &picture.groups[0], &[0]);
            p.set_vertex_buffer(0, corners.slice(..));
            p.set_vertex_buffer(1, places.slice(..));
            p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
            p.draw_indexed(0..count, 0, 0..times.max(1));
        }
        queue.later(encoder.finish());
        self.kawoosh.fresh = false;
    }
    /// Its picture as it is laid: smeared as its program is told, or as it was drawn.
    pub fn kawoosh_resolved(&self, (device, queue): (&wgpu::Device, &crate::writes::Queue), smear: Option<&made::Smear>) {
        let Some(picture) = &self.kawoosh.picture else { return };
        let mut encoder = device.create_command_encoder(&Default::default());
        let (Some(told), Some(block), Some(Made::Draws(program))) = (smear, self.data.buffers.get(crate::horizon::SMEAR), self.programs.get("smear", None)) else {
            let size = wgpu::Extent3d { width: picture.size[0].max(1), height: picture.size[1].max(1), depth_or_array_layers: 1 };
            encoder.copy_texture_to_texture(picture.aside.0.as_image_copy(), picture.plume.as_image_copy(), size);
            queue.later(encoder.finish());
            return;
        };
        queue.put(block, 0, bytemuck::bytes_of(told));
        let to = picture.plume.create_view(&Default::default());
        {
            let colour = wgpu::RenderPassColorAttachment { view: &to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the kawoosh smeared"), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &picture.groups[1], &[]);
            p.draw(0..3, 0..1);
        }
        queue.later(encoder.finish());
    }
    /// Nothing in its picture, whatever was drawn.
    pub fn kawoosh_emptied(&self, (device, queue): (&wgpu::Device, &crate::writes::Queue)) {
        let Some(picture) = &self.kawoosh.picture else { return };
        let mut encoder = device.create_command_encoder(&Default::default());
        let to = picture.plume.create_view(&Default::default());
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let colour = wgpu::RenderPassColorAttachment { view: &to, depth_slice: None, resolve_target: None, ops };
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the kawoosh emptied"), color_attachments: &[Some(colour)], ..Default::default() }));
        queue.later(encoder.finish());
    }
    /// Whether its picture is laid over the view this frame, and with what gain.
    pub fn kawoosh_laid(&mut self, queue: &crate::writes::Queue, gain: Option<f32>) {
        self.kawoosh.shown = gain.is_some() && self.kawoosh.picture.is_some();
        if let (Some(gain), Some(b)) = (gain, self.data.buffers.get(GAIN)) {
            queue.put(b, 0, bytemuck::cast_slice(&[gain, 0.0, 0.0, 0.0]));
        }
    }
}
