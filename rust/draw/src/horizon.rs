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
/// The foam's block and the smear's, and the picture drawn aside that the smear reads.
pub const FOAM: &str = "fom";
pub const SMEAR: &str = "blr";
pub const ASIDE: &str = "u_drawn";
/// What the picture and its map are kept in: a byte a colour, as today's.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// A uniform's numbers written where a block has them, by today's name.
pub fn put(block: &mut made::Horizon, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Horizon::PARTS, name, v, false);
}
pub fn put_foam(block: &mut made::Foam, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Foam::PARTS, name, v, false);
}
pub fn put_smear(block: &mut made::Smear, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Smear::PARTS, name, v, false);
}
pub fn put_sheet(block: &mut made::Sheet, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Sheet::PARTS, name, v, false);
}

/// Its radius, m: the unit of what its sheet is told (`pass_sheet_corners`).
const RADIUS: f32 = 2.6005;
/// The kawoosh's own depth; so many samples a pixel of its picture.
pub const PLUME_DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const PLUME_SAMPLES: u32 = 4;
/// Which of the programs drawn apart from the frame's list are strips of four corners: the tunnel's.
pub(crate) fn strip(base: &str) -> bool {
    crate::trip::strip(base)
}
/// What the gate's water's programs and the tunnel's draw into, by their names (none: another's): the horizon's picture and what smears it, a byte a colour; its
/// foam, its sheet and the kawoosh's picture laid over what is there; the kawoosh's own two pictures. `view`: the view's own.
pub(crate) fn targets(base: &str, view: &[Option<wgpu::ColorTargetState>]) -> Option<Vec<Option<wgpu::ColorTargetState>>> {
    if let Some(tunnel) = crate::trip::targets(base) {
        return Some(tunnel);
    }
    Some(match base {
        // (The event horizon's picture and its map of moments: a byte a colour.)
        "horizon" | "horizonPhase" | "smear" => vec![Some(FORMAT.into())],
        // (The foam of the opening over the surface, in the picture: its colour told times how much of it there is.)
        "foam" => {
            let c = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            vec![Some(wgpu::ColorTargetState { format: FORMAT, blend: Some(wgpu::BlendState { color: c, alpha: c }), write_mask: wgpu::ColorWrites::ALL })]
        }
        // (Its sheet over what is drawn, its colour told times how much of it there is; before it, where it is calm water, its depth alone.)
        "sheet" => {
            let c = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            view.iter().cloned().map(|t| t.map(|t| wgpu::ColorTargetState { blend: Some(wgpu::BlendState { color: c, alpha: c }), ..t })).collect()
        }
        // (The kawoosh's own picture: how much of a pixel it covers and its colour; nothing written at its first pass but its depth.)
        "puffs0" | "puffs1" => {
            let write_mask = if base == "puffs1" { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() };
            vec![Some(wgpu::ColorTargetState { format: FORMAT, blend: None, write_mask }); 2]
        }
        "lay" => {
            let c = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            view.iter().cloned().map(|t| t.map(|t| wgpu::ColorTargetState { blend: Some(wgpu::BlendState { color: c, alpha: c }), ..t })).collect()
        }
        "sheetdeep" => view.iter().cloned().map(|t| t.map(|t| wgpu::ColorTargetState { write_mask: wgpu::ColorWrites::empty(), ..t })).collect(),
        _ => return None,
    })
}

/// The picture at a size: what is drawn into (itself, and one aside while it is smeared), and what its three programs read.
struct Picture {
    size: u32,
    disc: wgpu::TextureView,
    aside: wgpu::TextureView,
    groups: [wgpu::BindGroup; 3],
}
/// A step of the picture's drawing, with what its program is told: the surface, the foam of the opening over it, the picture aside smeared into it.
pub enum Step<'a> {
    Surface(&'a made::Horizon),
    Foam(&'a made::Foam),
    Smear(&'a made::Smear),
}
#[derive(Default)]
pub struct Horizon {
    /// The sheet's corners and triangles.
    sheet: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    picture: Option<Picture>,
    /// Whether the sheet is drawn this frame, and whether as calm water: what lies behind hidden by it.
    shown: bool,
    solid: bool,
    /// How high its middle stands, m, while it is drawn; else 0.
    pub(crate) middle: f32,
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
        for (name, size) in [(BLOCK, size_of::<made::Horizon>()), (SHEET, size_of::<made::Sheet>()), (FOAM, size_of::<made::Foam>()), (SMEAR, size_of::<made::Smear>())] {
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
        let (phase, disc, aside) = (made(PHASE), made(DISC), made(ASIDE));
        self.data.pictures.insert(ASIDE.to_string(), aside.clone());
        self.data.pictures.insert(PHASE.to_string(), phase.clone());
        self.data.pictures.insert(DISC.to_string(), disc.clone());
        let source = Source { data: &self.data, pictures: None, draws: None, own: None, numbers: &[], but: &[] };
        let group = |name: &str| -> Result<wgpu::BindGroup, String> {
            let (Some(layout), Some(binds)) = (self.programs.own.get(name), self.programs.binds.get(name)) else { return Err(format!("{name}: no such program")) };
            source.group(device, name, layout, binds)
        };
        let (of_phase, groups) = (group("horizonPhase")?, [group("horizon")?, group("foam")?, group("smear")?]);
        self.horizon.picture = Some(Picture { size, disc, aside, groups });
        self.squared((device, queue), "horizonPhase", &phase, &of_phase, (true, 4));
        self.regroup(device)
    }
    /// A whole picture drawn into `to` by a program of no corners of its own: over nothing or over what is there, by so many corners.
    fn squared(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), name: &str, to: &wgpu::TextureView, group: &wgpu::BindGroup, (clear, corners): (bool, u32)) {
        let Some(Made::Draws(program)) = self.programs.get(name, None) else { return };
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let colour = wgpu::RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some(name), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, group, &[]);
            p.draw(0..corners, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
    /// A step of this frame's picture drawn, as its program is told (today's `HorizonRenderer`'s draws, in its order): the surface over nothing,
    /// the foam over it, both into the picture or `aside`, over nothing where `clear`; the smear from aside into the picture.
    pub fn horizon_pictured(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), step: &Step, (aside, clear): (bool, bool)) {
        let Some(picture) = &self.horizon.picture else { return };
        let (name, block, bytes, group, how): (_, _, &[u8], _, _) = match step {
            Step::Surface(told) => ("horizon", BLOCK, bytemuck::bytes_of(*told), 0, (clear, 4)),
            Step::Foam(told) => ("foam", FOAM, bytemuck::bytes_of(*told), 1, (clear, 4)),
            Step::Smear(told) => ("smear", SMEAR, bytemuck::bytes_of(*told), 2, (true, 3)),
        };
        let Some(block) = self.data.buffers.get(block) else { return };
        queue.write_buffer(block, 0, bytes);
        let to = if aside && !matches!(step, Step::Smear(_)) { &picture.aside } else { &picture.disc };
        self.squared((device, queue), name, to, &picture.groups[group], how);
    }
    /// This frame's sheet: what it is told (none: no wormhole, or out of the view); `solid`: calm water, what lies behind it hidden.
    pub fn horizon_told(&mut self, queue: &wgpu::Queue, now: Option<&made::Sheet>, solid: bool) {
        (self.horizon.shown, self.horizon.solid) = (now.is_some(), solid);
        self.horizon.middle = now.map_or(0.0, |s| s.u_centre * RADIUS);
        if let (Some(told), Some(b)) = (now, self.data.buffers.get(SHEET)) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(told));
        }
    }
}
