//! The HUD's hologram of the ground under a hover, its own picture (rust/docs/systems/the-jumpers-hud.md; docs/rust-plan/16-flying-better/12-the-ground-under-a-hover.md): the ground as
//! one smooth sheet, made on the card of the heights desk tells; the ship by its own meshes, as they are on the card already (`ship.rs`), whatever ship it is; what stands as flat
//! solids laid by desk; then the trees by their pictures, as those past their middle level are. All of it gone gently toward its rim, or seen flat from above, with the ship from its side
//! beside it. Drawn by a pass of its own first in the frame (`frame.rs`), then laid by the HUD's pass as marks of its own (`hud.rs`, their kind 3).
use base::bytemuck::{self, Pod, Zeroable};

use crate::programs::Made;
use crate::trees::Stood;
use crate::writes::Writes;

/// Its block and its picture, as the shaders name them.
pub const BLOCK: &str = "holo";
pub const PICTURE: &str = "u_holo";
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// A flat face's corner: its place in the block's frame (points; its fourth number 1), its colour as lit, premultiplied.
pub type Flat = [[f32; 4]; 2];
/// So many flat corners at the most a frame.
pub const FLATS: usize = 1 << 15;

/// Its ground, as the shaders name it: so many places a side; each how high over the spot's ground, m, how far a ship set down there is clear of what stands, m, 1 for the sea, 1 where read.
pub const LAND: &str = "holoLand";
pub const PLACES: usize = 32;
/// So many corners its ground has (`pass/holo_ground_corners.wgsl`), so many parts of the ship at the most.
const GROUND: u32 = 64 * 64 * 6;
pub const PARTS: usize = 96;

/// What its pass is told each frame (`holo.wgsl` `Holo`): how it is seen, and the ship from its side; the chart's x and z in the block's frame, how many points a metre, half its
/// side; its light; what stands, what stands in the ship's room; the eye; its ground, how far it goes, how it is seen, its lines, its colours; the ship's outline (told by `holo_told`: its
/// layer alone is asked) and that one's colour.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub see: [f32; 16],
    pub aside: [f32; 16],
    pub ways: [f32; 4],
    pub light: [f32; 4],
    pub thing: [f32; 4],
    pub room: [f32; 4],
    pub eye: [f32; 4],
    pub land: [f32; 4],
    pub reach: [f32; 4],
    pub how: [f32; 4],
    pub lines: [f32; 4],
    pub clear: [f32; 4],
    pub held: [f32; 4],
    pub steep: [f32; 4],
    pub sea: [f32; 4],
    pub line: [f32; 4],
    pub rim: [f32; 4],
    pub hull: [f32; 4],
    pub sole: [f32; 4],
    pub print: [f32; 4],
}
/// A part of a ship drawn: from its own frame to the block's; of `how`, 1 seen from its side; then 0 the ship flown, 1 another, 2 another in the way of it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Hull {
    pub at: [f32; 16],
    pub how: [f32; 4],
}
/// What is drawn this frame: how much of its picture, px, and how much of that from the left is the ground's, the rest the ship's from its side; its flat faces; its trees; its ground;
/// which of the ships (`ship_in_turn`), and which of that one's meshes, each part of them is.
pub struct Told<'a> {
    pub used: [u32; 2],
    pub split: u32,
    pub flat: &'a [Flat],
    pub stood: &'a [Stood],
    pub land: &'a [[f32; 4]],
    pub hulls: (&'a [(usize, usize)], &'a [Hull]),
}

/// Its picture and its depth, so large; its flat corners, the trees standing on it and the ships' parts, kept on the card; which ship's and which of its meshes those are; what it is to draw this
/// frame, none once drawn.
#[derive(Default)]
pub struct Holo {
    size: [u32; 2],
    colour: Option<wgpu::TextureView>,
    deep: Option<wgpu::TextureView>,
    flat: Option<wgpu::Buffer>,
    places: Option<wgpu::Buffer>,
    hulls: Option<wgpu::Buffer>,
    parts: Vec<((usize, usize), bool)>,
    told: Option<Draws>,
}
#[derive(Clone, Copy)]
struct Draws {
    used: [u32; 2],
    split: u32,
    flat: u32,
    trees: u32,
}

impl Holo {
    /// As another scene has it on the card (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Holo) {
        if from.colour.is_some() {
            *self = Holo { size: from.size, colour: from.colour.clone(), deep: from.deep.clone(), flat: from.flat.clone(), places: from.places.clone(), hulls: from.hulls.clone(), parts: Vec::with_capacity(PARTS), told: None };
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
        use wgpu::BufferUsages as U;
        for (name, size, usage) in [(BLOCK, size_of::<Block>(), U::UNIFORM), (LAND, PLACES * PLACES * size_of::<[f32; 4]>(), U::STORAGE)] {
            if !self.data.buffers.contains_key(name) {
                let d = wgpu::BufferDescriptor { label: Some(name), size: size as u64, usage: usage | U::COPY_DST, mapped_at_creation: false };
                self.data.buffers.insert(name.into(), device.create_buffer(&d));
            }
        }
        true
    }
    /// How large its picture is (px).
    pub fn holo_size(&self) -> [u32; 2] {
        self.holo.size
    }

    /// This frame's, for its picture, all within `used` px of its top left; drawn first in the frame, then let go. False: its picture or its programs are not there yet, and nothing will be
    /// drawn. Its trees wait for their pictures, a part of the ship for its mesh.
    pub fn holo_told(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), block: &Block, t: &Told<'_>) -> bool {
        self.holo.told = None;
        let (Some(b), Some(land)) = (self.data.buffers.get(BLOCK).filter(|_| self.holo.colour.is_some()), self.data.buffers.get(LAND)) else { return false };
        let there = |name: &str| self.programs.get(name, None).is_some() && self.groups.own.contains_key(name);
        if !there("holoflat") || !there("hologround") {
            return false;
        }
        let (cards, ship) = (there("holocards"), there("holoship"));
        let block = Block { sole: self.soles.outline(block.sole[3]), ..*block };
        queue.put(b, 0, bytemuck::bytes_of(&block));
        queue.put(land, 0, bytemuck::cast_slice(&t.land[..t.land.len().min(PLACES * PLACES)]));
        let flat = &t.flat[..t.flat.len().min(FLATS) / 3 * 3];
        let stood = if cards { t.stood } else { &[] };
        let hulls = &t.hulls.1[..if ship { t.hulls.1.len().min(PARTS) } else { 0 }];
        let h = &mut self.holo;
        for (to, label, bytes) in [
            (&mut h.flat, "the hologram's faces", bytemuck::cast_slice::<_, u8>(flat)),
            (&mut h.places, "the hologram's trees", bytemuck::cast_slice(stood)),
            (&mut h.hulls, "the hologram's ship", bytemuck::cast_slice(hulls)),
        ] {
            let on = room(device, to, label, bytes.len() as u64);
            if !bytes.is_empty() {
                queue.put(&on, 0, bytes);
            }
        }
        h.parts.clear();
        h.parts.reserve(PARTS);
        h.parts.extend(t.hulls.0.iter().zip(hulls).map(|(of, p)| (*of, p.how[0] > 0.5)));
        let used = [t.used[0].clamp(1, h.size[0]), t.used[1].clamp(1, h.size[1])];
        h.told = Some(Draws { used, split: t.split.clamp(1, used[0]), flat: flat.len() as u32, trees: stood.len() as u32 });
        true
    }

    /// Its picture drawn, if it was told this frame: its ground, the ship, its flat faces, then its trees' cards, as deep as each is; then the ship from its side; timed as `hologram`.
    pub(crate) fn holo_drawn(&mut self, encoder: &mut wgpu::CommandEncoder, times: Option<&mut crate::times::Times>) {
        let Some(d) = self.holo.told.take() else { return };
        let h = &self.holo;
        let (Some(colour), Some(deep), Some(on), Some(places), Some(hulls)) = (&h.colour, &h.deep, &h.flat, &h.places, &h.hulls) else { return };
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
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        let ([w, high], split) = (d.used.map(|v| v as f32), d.split as f32);
        for (name, n, aside) in [("hologround", GROUND, false), ("holoship", 1, false), ("holoflat", d.flat, false), ("holocards", d.trees, false), ("holoship", 1, true)] {
            let (Some(Made::Draws(program)), Some((own, draw))) = (self.programs.get(name, None), self.groups.own.get(name)) else { continue };
            if n == 0 || (aside && split >= w) {
                continue;
            }
            let (x, wide) = if aside { (split, w - split) } else { (0.0, split) };
            p.set_viewport(x, 0.0, wide, high, 0.0, 1.0);
            p.set_pipeline(program);
            p.set_bind_group(3, own, if *draw { &[0] } else { &[] });
            match name {
                "hologround" => p.draw(0..n, 0..1),
                "holoflat" => {
                    p.set_vertex_buffer(0, on.slice(..));
                    p.draw(0..n, 0..1);
                }
                "holocards" => {
                    p.set_vertex_buffer(0, places.slice(..));
                    p.draw(0..6, 0..n);
                }
                _ => {
                    for (k, ((ship, mesh), _)) in h.parts.iter().enumerate().filter(|(_, part)| part.1 == aside) {
                        let ship = if *ship == 0 { Some(&self.ship) } else { self.moored.get(ship - 1) };
                        let Some((corners, triangles, count)) = ship.and_then(|s| s.mesh(*mesh)) else { continue };
                        let each = size_of::<Hull>() as u64;
                        p.set_vertex_buffer(0, corners.slice(..));
                        p.set_vertex_buffer(1, hulls.slice(each * k as u64..each * (k as u64 + 1)));
                        p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint32);
                        p.draw_indexed(0..count, 0, 0..1);
                    }
                }
            }
        }
    }
}
