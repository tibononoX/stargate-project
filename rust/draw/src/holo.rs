//! The jumper's HUD's hologram in hover, its own picture (rust/docs/systems/the-jumpers-hud.md, phase 3; the owner, 2026-12-22: "Build the pass, but
//! only for near trees anyway, not far ones"): its ground's depth and what stands as flat solids laid by desk, then the trees by their pictures, as
//! those past their middle level are ("draw the impostor cards instead of the middle lod"), lit in the HUD's blues, cut where the block's sides are;
//! drawn by a pass of its own first in the frame (`frame.rs`), then laid on the glass by the HUD's pass as a mark of its own (`hud.rs`, its kind 3).
use base::bytemuck::{self, Pod, Zeroable};

use crate::programs::Made;
use crate::trees::Stood;

/// Its block and its picture, as the shaders name them.
pub const BLOCK: &str = "holo";
pub const PICTURE: &str = "u_holo";
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// A flat face's corner: its place in the block's frame (points; its fourth number 1), its colour as lit, premultiplied (none: its depth alone).
pub type Flat = [[f32; 4]; 2];
/// So many flat corners at the most a frame.
pub const FLATS: usize = 1 << 15;

/// What its pass is told each frame (`holo.wgsl`): from the block's frame to its picture; the chart's x and z in the block's frame, how many points a
/// metre, half its side; its light's way and how lit what faces away is; what stands and what stands in the jumper's room, and how much of each;
/// where the eye is.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub see: [f32; 16],
    pub ways: [f32; 4],
    pub light: [f32; 4],
    pub thing: [f32; 4],
    pub room: [f32; 4],
    pub eye: [f32; 4],
}

/// Its picture and its depth, so large; its flat corners and the trees standing on it, kept on the card; what it is to draw this frame (how much of its
/// picture, how many flat corners, how many trees), none once drawn.
#[derive(Default)]
pub struct Holo {
    size: [u32; 2],
    colour: Option<wgpu::TextureView>,
    deep: Option<wgpu::TextureView>,
    flat: Option<wgpu::Buffer>,
    places: Option<wgpu::Buffer>,
    told: Option<([u32; 2], u32, u32)>,
}

impl Holo {
    /// As another scene has it on the card (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Holo) {
        if from.colour.is_some() {
            *self = Holo { size: from.size, colour: from.colour.clone(), deep: from.deep.clone(), flat: from.flat.clone(), places: from.places.clone(), told: None };
        }
    }
}

/// How its programs meet its depth: the nearest drawn, and kept.
pub fn depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEEP,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: Default::default(),
        bias: Default::default(),
    }
}

/// A buffer at least so large, made anew larger where it is not.
fn room(device: &wgpu::Device, b: &mut Option<wgpu::Buffer>, label: &str, bytes: u64) -> wgpu::Buffer {
    if b.as_ref().is_none_or(|b| b.size() < bytes) {
        *b = Some(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes.next_power_of_two().max(1 << 12),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    b.clone().expect("made")
}

impl crate::scene::Scene {
    /// Its picture so large (px), and its block: made where they are not on this card, or another size; the programs' groups made again then. The HUD's
    /// pass reads it (`hud_put` makes a small one first).
    pub fn holo_sized(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Result<(), String> {
        if self.holo_made(device, size) { self.regroup(device) } else { Ok(()) }
    }
    /// The same, its groups not made again: whether anything was made.
    pub(crate) fn holo_made(&mut self, device: &wgpu::Device, size: [u32; 2]) -> bool {
        let size = size.map(|s| s.max(1));
        if size == self.holo.size && self.data.pictures.contains_key(PICTURE) && self.data.buffers.contains_key(BLOCK) {
            return false;
        }
        if size != self.holo.size || self.holo.colour.is_none() {
            let picture = |format, usage| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("the hologram"),
                        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                        texture_binding_view_dimension: None,
                    })
                    .create_view(&Default::default())
            };
            use wgpu::TextureUsages as T;
            self.holo.colour = Some(picture(FORMAT, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING));
            self.holo.deep = Some(picture(DEEP, T::RENDER_ATTACHMENT));
            self.holo.size = size;
        }
        if let Some(c) = &self.holo.colour {
            self.data.pictures.insert(PICTURE.into(), c.clone());
        }
        if !self.data.buffers.contains_key(BLOCK) {
            let d = wgpu::BufferDescriptor {
                label: Some(BLOCK),
                size: size_of::<Block>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            };
            self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        }
        true
    }
    /// How large its picture is (px).
    pub fn holo_size(&self) -> [u32; 2] {
        self.holo.size
    }

    /// This frame's, for its picture: its block, its flat faces (corners in threes: its ground's first, its depth alone), and the trees standing on it
    /// (`stood`: each drawn by its pictures, its foot in the block's frame), all within `used` px of its picture's top left; drawn first in the frame,
    /// then let go. False: its picture or its programs are not there yet, and nothing will be drawn. Its trees wait for their pictures.
    pub fn holo_told(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), block: &Block, used: [u32; 2], flat: &[Flat], stood: &[Stood]) -> bool {
        self.holo.told = None;
        let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.holo.colour.is_some()) else { return false };
        if self.programs.get("holoflat", None).is_none() || !self.groups.own.contains_key("holoflat") {
            return false;
        }
        let cards = self.programs.get("holocards", None).is_some() && self.groups.own.contains_key("holocards");
        queue.write_buffer(b, 0, bytemuck::bytes_of(block));
        let flat = &flat[..flat.len().min(FLATS) / 3 * 3];
        let on = room(device, &mut self.holo.flat, "the hologram's faces", size_of_val(flat) as u64);
        if !flat.is_empty() {
            queue.write_buffer(&on, 0, bytemuck::cast_slice(flat));
        }
        let stood = if cards { stood } else { &[] };
        let places = room(device, &mut self.holo.places, "the hologram's trees", size_of_val(stood) as u64);
        if !stood.is_empty() {
            queue.write_buffer(&places, 0, bytemuck::cast_slice(stood));
        }
        let h = &mut self.holo;
        h.told = Some(([used[0].clamp(1, h.size[0]), used[1].clamp(1, h.size[1])], flat.len() as u32, stood.len() as u32));
        true
    }

    /// Its picture drawn, if it was told this frame: first its flat faces, then its trees' cards, as deep as each is; timed as `hologram`.
    pub(crate) fn holo_drawn(&mut self, encoder: &mut wgpu::CommandEncoder, times: Option<&mut crate::times::Times>) {
        let Some(([w, h], flats, cards)) = self.holo.told.take() else { return };
        let (Some(colour), Some(deep), Some(on), Some(places)) = (&self.holo.colour, &self.holo.deep, &self.holo.flat, &self.holo.places) else { return };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("the hologram"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: colour,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: deep,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: times.map(|t| t.drawing("hologram")),
            ..Default::default()
        });
        p.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        for (name, n) in [("holoflat", flats), ("holocards", cards)] {
            let (Some(Made::Draws(program)), Some((own, draw))) = (self.programs.get(name, None), self.groups.own.get(name)) else { continue };
            if n == 0 {
                continue;
            }
            p.set_pipeline(program);
            p.set_bind_group(3, own, if *draw { &[0] } else { &[] });
            if name == "holoflat" {
                p.set_vertex_buffer(0, on.slice(..));
                p.draw(0..n, 0..1);
            } else {
                p.set_vertex_buffer(0, places.slice(..));
                p.draw(0..6, 0..n);
            }
        }
    }
}
