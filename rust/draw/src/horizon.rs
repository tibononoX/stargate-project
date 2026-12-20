//! The event horizon, on the card: its picture (a square one of the surface, drawn each frame by what it is told, off a map of each place's own
//! moment in its shimmer, drawn once a size) and its sheet, that picture laid on a bent, waved disc in the gate (`horizon.wgsl`).
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::groups::Source;
use crate::programs::Made;

/// The picture's block and the sheet's, the map and the picture, as the shaders name them.
pub const BLOCK: &str = "hzn";
pub const SHEET: &str = "sht";
pub const PHASE: &str = "u_phaseMap";
pub const DISC: &str = "u_disc_";
/// What the picture and its map are kept in: a byte a colour, as today's.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// A uniform's numbers written where a block has them, by today's name.
pub fn put(block: &mut made::Horizon, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Horizon::PARTS, name, v, false);
}
pub fn put_sheet(block: &mut made::Sheet, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Sheet::PARTS, name, v, false);
}

/// The picture at a size: what is drawn into, and what the surface's program reads.
struct Picture {
    size: u32,
    disc: wgpu::TextureView,
    group: wgpu::BindGroup,
}
#[derive(Default)]
pub struct Horizon {
    /// The sheet's corners and triangles.
    sheet: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    picture: Option<Picture>,
    /// Whether the sheet is drawn this frame, and whether as calm water: what lies behind hidden by it.
    shown: bool,
    solid: bool,
}
impl Horizon {
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, deep: bool) {
        let Some((corners, triangles, count)) = self.sheet.as_ref().filter(|_| self.shown && (self.solid || !deep)) else { return };
        p.set_vertex_buffer(0, corners.slice(..));
        p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..*count, 0, 0..1);
    }
}

impl crate::scene::Scene {
    /// The sheet laid (`sim::horizon::told::sheet`: two numbers a corner) and the blocks' room made, with its picture at a first size.
    pub fn horizon_put(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), corners: &[f32], triangles: &[u16], size: u32) -> Result<(), String> {
        let buffer = |label, contents, usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let laid = (buffer("the horizon's sheet", bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX), buffer("the sheet's triangles", bytemuck::cast_slice(triangles), wgpu::BufferUsages::INDEX));
        self.horizon.sheet = Some((laid.0, laid.1, triangles.len() as u32));
        for (name, size) in [(BLOCK, size_of::<made::Horizon>()), (SHEET, size_of::<made::Sheet>())] {
            let d = wgpu::BufferDescriptor { label: Some(name), size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            self.data.buffers.insert(name.into(), device.create_buffer(&d));
            self.data.bytes += size as u64;
        }
        self.horizon.picture = None;
        self.horizon_sized((device, queue), size)
    }
    /// Whether it is, in the numbers the scene has now.
    pub fn horizon_has(&self) -> bool {
        self.horizon.sheet.is_some() && self.horizon.picture.is_some() && self.data.buffers.contains_key(BLOCK) && self.data.pictures.contains_key(DISC)
    }
    /// Its picture at this size, px a side: made anew where it was another, its map of moments drawn again.
    pub fn horizon_sized(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), size: u32) -> Result<(), String> {
        if self.horizon.picture.as_ref().is_some_and(|p| p.size == size) {
            return Ok(());
        }
        let made = |label| {
            let d = wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            };
            device.create_texture(&d).create_view(&Default::default())
        };
        let (phase, disc) = (made(PHASE), made(DISC));
        self.data.pictures.insert(PHASE.to_string(), phase.clone());
        self.data.pictures.insert(DISC.to_string(), disc.clone());
        let source = Source { data: &self.data, pictures: None, draws: None, own: None, but: &[] };
        let group = |name: &str| -> Result<wgpu::BindGroup, String> {
            let (Some(layout), Some(binds)) = (self.programs.own.get(name), self.programs.binds.get(name)) else { return Err(format!("{name}: no such program")) };
            source.group(device, name, layout, binds)
        };
        let (of_phase, group) = (group("horizonPhase")?, group("horizon")?);
        self.horizon.picture = Some(Picture { size, disc, group });
        self.squared((device, queue), "horizonPhase", &phase, &of_phase);
        self.regroup(device)
    }
    /// A whole square drawn into `to` by a program of no corners of its own.
    fn squared(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), name: &str, to: &wgpu::TextureView, group: &wgpu::BindGroup) {
        let Some(Made::Draws(program)) = self.programs.get(name, None) else { return };
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let colour = wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some(name), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, group, &[]);
            p.draw(0..4, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
    /// This frame's picture drawn, as its surface's program is told (today's `HorizonRenderer`'s surface draw).
    pub fn horizon_pictured(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), told: &made::Horizon) {
        let (Some(picture), Some(block)) = (&self.horizon.picture, self.data.buffers.get(BLOCK)) else { return };
        queue.write_buffer(block, 0, bytemuck::bytes_of(told));
        self.squared((device, queue), "horizon", &picture.disc, &picture.group);
    }
    /// This frame's sheet: what it is told (none: no wormhole, or out of the view); `solid`: calm water, what lies behind it hidden.
    pub fn horizon_told(&mut self, queue: &wgpu::Queue, now: Option<&made::Sheet>, solid: bool) {
        (self.horizon.shown, self.horizon.solid) = (now.is_some(), solid);
        if let (Some(told), Some(b)) = (now, self.data.buffers.get(SHEET)) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(told));
        }
    }
}
