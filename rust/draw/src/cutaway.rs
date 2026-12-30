//! A ship's inside seen straight from above, cut open under its ceilings, drawn as light (rust/docs/systems/the-ships-own-screen.md; the owner, 2026-12-28: "Can we use the actual model of
//! the interior of the ships, simplifief or made to loo "holographic" ... And maybe keep it to a top-down view"): the ship's own meshes, as they are on the card already (`ship.rs`), in three steps
//! into pictures of its own, first in the frame (`frame.rs`): its hull's shade; its rooms, where each spot of them is and how it is turned; then both as light, its edges as lines, its faces as
//! bright as its lamps light them (`pass/cut_show.wgsl`). The HUD's pass lays the last on the glass (`hud.rs`, its kind 15). Each step is drawn again only as what it is told is another; the first two
//! at twice the last one's size. Which ship it is, what of it is a door, which lamps it has: told, whatever ship it is. Nothing here asks the computer for memory in a frame but as its size is another.
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::programs::Made;
use crate::writes::Writes;

/// Its block, its parts, its pictures, as the shaders name them: the one shown, where its rooms are, its hull's shade.
pub const BLOCK: &str = "cut";
pub const PARTS: &str = "cutParts";
pub const PICTURE: &str = "u_cut";
pub const ROOMS: &str = "u_cutRooms";
pub const HULL: &str = "u_cutHull";
/// How high over its floor the eye is, m (`cutaway.wgsl`, `CUT_HIGH_`).
pub const HIGH: f64 = 17.0;
/// So many lamps, so many parts at the most.
pub const LAMPS: usize = 16;
pub const PARTS_MOST: usize = 32;
/// Its size while nothing is shown, px.
pub(crate) const NONE: [u32; 2] = [8, 8];
const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const PROGRAMS: [&str; 3] = ["cutHull", "cutRoom", "cutShow"];

/// What it is told (`cutaway.wgsl` `Cut`): how it is seen, how it is cut, its colours, its headlight, its doors, its lamps.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub see: [f32; 4],
    pub how: [f32; 4],
    pub line: [f32; 4],
    pub pick: [f32; 4],
    pub open: [f32; 4],
    pub wrong: [f32; 4],
    pub beam: [f32; 4],
    pub wall: [f32; 4],
    pub head: [f32; 4],
    pub airs: [f32; 4],
    pub doors: [[f32; 4]; 2],
    pub lamps: [[f32; 4]; LAMPS],
    pub tints: [[f32; 4]; LAMPS],
}
/// What a part of the ship is: its hull, of which the shade alone is drawn; its rooms; the door between them; its hatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Hull,
    Rooms,
    Door,
    Hatch,
}
/// A part drawn: which of the ship's meshes, what it is, where it is on the ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub mesh: usize,
    pub what: What,
    pub at: [f32; 16],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Part {
    at: [f32; 16],
    own: [f32; 4],
}

/// Its pictures, so large; what they were drawn of; which of its steps are to be drawn this frame.
#[derive(Default)]
pub struct Cutaway {
    size: [u32; 2],
    views: Option<[wgpu::TextureView; 4]>,
    which: Option<wgpu::Buffer>,
    ship: usize,
    block: Option<Block>,
    kept: Vec<Drawn>,
    due: [bool; 3],
}
impl Cutaway {
    /// As another scene has it on the card (`carried.rs`): drawn anew there.
    pub(crate) fn hands(&mut self, from: &Cutaway) {
        if from.views.is_some() {
            *self = Cutaway { size: from.size, views: from.views.clone(), which: from.which.clone(), kept: Vec::with_capacity(PARTS_MOST), ..Cutaway::default() };
        }
    }
}

/// What each of its programs draws into, and how the one that draws its rooms meets the depth.
pub fn target(base: &str) -> Option<wgpu::TextureFormat> {
    match base {
        "cutHull" => Some(wgpu::TextureFormat::R8Unorm),
        "cutRoom" => Some(wgpu::TextureFormat::Rgba16Float),
        "cutShow" => Some(wgpu::TextureFormat::Rgba8Unorm),
        _ => None,
    }
}
pub fn depth(base: &str) -> Option<wgpu::DepthStencilState> {
    let on = wgpu::DepthStencilState { format: DEEP, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Less), stencil: Default::default(), bias: Default::default() };
    (base == "cutRoom").then_some(on)
}

impl crate::scene::Scene {
    /// Its picture so large (px), made where it is another size (`None`: as small as can be, nothing of it is shown); the programs' groups made again then.
    pub fn cutaway_sized(&mut self, device: &wgpu::Device, size: Option<[u32; 2]>) -> Result<(), String> {
        if self.cutaway_made(device, size.unwrap_or(NONE)) { self.regroup(device) } else { Ok(()) }
    }
    /// The same, its groups not made again: whether anything was made.
    pub(crate) fn cutaway_made(&mut self, device: &wgpu::Device, size: [u32; 2]) -> bool {
        use wgpu::{BufferUsages as U, TextureFormat as F, TextureUsages as T};
        let size = size.map(|s| s.max(1));
        if size == self.cutaway.size && self.data.pictures.contains_key(PICTURE) {
            return false;
        }
        let picture = |format, by: u32, usage| {
            let extent = wgpu::Extent3d { width: by * size[0], height: by * size[1], depth_or_array_layers: 1 };
            let d = wgpu::TextureDescriptor { label: Some("a ship from above"), size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None };
            device.create_texture(&d).create_view(&Default::default())
        };
        let read = T::RENDER_ATTACHMENT | T::TEXTURE_BINDING;
        let views = [picture(F::Rgba8Unorm, 1, read), picture(F::Rgba16Float, 2, read), picture(F::R8Unorm, 2, read), picture(DEEP, 2, T::RENDER_ATTACHMENT)];
        for (name, v) in [PICTURE, ROOMS, HULL].into_iter().zip(&views) {
            self.data.pictures.insert(name.into(), v.clone());
        }
        for (name, bytes, usage) in [(BLOCK, size_of::<Block>(), U::UNIFORM), (PARTS, PARTS_MOST * size_of::<Part>(), U::STORAGE)] {
            if !self.data.buffers.contains_key(name) {
                let d = wgpu::BufferDescriptor { label: Some(name), size: bytes as u64, usage: usage | U::COPY_DST, mapped_at_creation: false };
                self.data.buffers.insert(name.into(), device.create_buffer(&d));
            }
        }
        let which = self.cutaway.which.take().unwrap_or_else(|| {
            let count: Vec<u32> = (0..PARTS_MOST as u32).collect();
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("which part"), contents: bytemuck::cast_slice(&count), usage: U::VERTEX })
        });
        self.cutaway = Cutaway { size, views: Some(views), which: Some(which), kept: Vec::with_capacity(PARTS_MOST), ..Cutaway::default() };
        true
    }
    /// How large its picture is, px; none: nothing of it is shown.
    pub fn cutaway_size(&self) -> Option<[u32; 2]> {
        Some(self.cutaway.size).filter(|s| *s != NONE && *s != [0; 2])
    }
    /// This frame's: which of the ships (`ship_in_turn`), what it is told, its parts. What of it is another than it was drawn with is drawn first in the frame. False: its programs, its picture or
    /// one of those meshes are not there, and nothing of it is.
    pub fn cutaway_told(&mut self, queue: &wgpu::Queue, ship: usize, block: &Block, drawn: &[Drawn]) -> bool {
        let there = PROGRAMS.iter().all(|n| self.programs.get(n, None).is_some() && self.groups.own.contains_key(n));
        let of = if ship == 0 { Some(&self.ship) } else { self.moored.get(ship - 1) };
        let has = of.is_some_and(|s| drawn.iter().all(|d| s.mesh(d.mesh).is_some()));
        let (Some(told), Some(parts)) = (self.data.buffers.get(BLOCK), self.data.buffers.get(PARTS)) else { return false };
        if !there || !has || drawn.is_empty() || drawn.len() > PARTS_MOST || self.cutaway.size == NONE {
            return false;
        }
        let c = &mut self.cutaway;
        let same_eye = c.ship == ship && c.block.is_some_and(|b| b.see == block.see && b.how[..3] == block.how[..3]);
        let other = |hull: bool| {
            let of = |list: &[Drawn], k: usize| list.iter().filter(|d| (d.what == What::Hull) == hull).nth(k).copied();
            (0..PARTS_MOST).any(|k| of(&c.kept, k) != of(drawn, k))
        };
        let (hull, rooms) = (!same_eye || other(true), !same_eye || other(false));
        c.due = [c.due[0] || hull, c.due[1] || rooms, c.due[2] || hull || rooms || c.block != Some(*block)];
        if hull || rooms {
            let mut all: [Part; PARTS_MOST] = Zeroable::zeroed();
            for (to, d) in all.iter_mut().zip(drawn) {
                // (Its hull as it is flat on the floor: its outline is as wide as it is there.)
                *to = Part { at: d.at, own: [d.what as u32 as f32, if d.what == What::Hull { 0.0 } else { 1.0 }, 0.0, 0.0] };
            }
            queue.put(parts, 0, bytemuck::cast_slice(&all[..drawn.len()]));
            c.kept.clear();
            c.kept.extend_from_slice(drawn);
        }
        if c.due[2] {
            queue.put(told, 0, bytemuck::bytes_of(block));
        }
        (c.ship, c.block) = (ship, Some(*block));
        true
    }

    /// The steps of it that are due drawn; timed as `the ship's rooms` and `the ship from above`.
    pub(crate) fn cutaway_drawn(&mut self, encoder: &mut wgpu::CommandEncoder, mut times: Option<&mut crate::times::Times>) {
        let due = core::mem::take(&mut self.cutaway.due);
        let Some([shown, rooms, hull, deep]) = &self.cutaway.views else { return };
        for (k, view) in [hull, rooms, shown].into_iter().enumerate().filter(|(k, _)| due[*k]) {
            let depth = wgpu::RenderPassDepthStencilAttachment { view: deep, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None };
            let label = ["the ship's shade", "the ship's rooms", "the ship from above"][k];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: (k == 1).then_some(depth),
                timestamp_writes: times.as_deref_mut().filter(|_| k > 0).map(|t| t.drawing(label)),
                ..Default::default()
            });
            let (Some(Made::Draws(program)), Some((own, draw))) = (self.programs.get(PROGRAMS[k], None), self.groups.own.get(PROGRAMS[k])) else { continue };
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_pipeline(program);
            p.set_bind_group(3, own, if *draw { &[0] } else { &[] });
            if k == 2 {
                p.draw(0..3, 0..1);
            } else {
                self.cutaway_parts(&mut p, k == 0);
            }
        }
    }
    fn cutaway_parts(&self, p: &mut wgpu::RenderPass<'_>, hull: bool) {
        let c = &self.cutaway;
        let (Some(ship), Some(which)) = (if c.ship == 0 { Some(&self.ship) } else { self.moored.get(c.ship - 1) }, &c.which) else { return };
        for (k, d) in c.kept.iter().enumerate().filter(|(_, d)| (d.what == What::Hull) == hull) {
            let Some((corners, triangles, count)) = ship.mesh(d.mesh) else { continue };
            p.set_vertex_buffer(0, corners.slice(..));
            p.set_vertex_buffer(1, which.slice(4 * k as u64..4 * k as u64 + 4));
            p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..count, 0, 0..1);
        }
    }
}
