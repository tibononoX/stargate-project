//! The solids of the jumper's displays, drawn as light in small (rust/docs/systems/the-jumpers-hud.md; docs/rust-plan/16-flying-better/06-the-displays.md:
//! the owner, 2026-12-23, of the mockup's third round: "Build them in the game, and respect closely the mockups"): the jumper itself and the gate by their
//! corners, a piece of land by its heights, a world by its ball. All go in one picture, each in its own corner of it, by a pass of its own first in the
//! frame (`frame.rs`); the HUD's pass then lays each corner on the glass as a mark of its own (`hud.rs`, its kind 6). What there is of them is given once
//! (`solids_put`), where each stands and how it is seen each frame (`solids_told`): nothing here asks the computer for memory in one.
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::programs::Made;
use crate::writes::Writes;

/// Their lists and their picture, as the shaders name them.
pub const SOLIDS: &str = "solidOf";
pub const PARTS: &str = "solidParts";
pub const HIGHS: &str = "solidHigh";
pub const PICTURE: &str = "u_solids";
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const SAMPLES: u32 = 4;
/// So many solids, parts of them and heights of lands at the most, in a frame.
pub const MOST: usize = 64;
pub const PARTS_MOST: usize = 256;
pub const HIGHS_MOST: usize = 1 << 17;

/// A solid as it is told (`solids.wgsl` `Solid`): from the frame it stands in to its corner of the picture, from its own to that one; the eye there and how
/// formed it is; how strong, its first part, its cover or its world's kind; how far along it a place is as it is formed; its colours; its own numbers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Solid {
    pub seen: [f32; 16],
    pub stood: [f32; 16],
    pub eye: [f32; 4],
    pub how: [f32; 4],
    pub grows: [f32; 4],
    pub low: [f32; 4],
    pub high: [f32; 4],
    pub own: [[f32; 4]; 6],
}
/// A part of a solid by its corners: where it is on it, its colour (its fourth number: how much of it is there), how lit it is by the lamp and at its
/// edges, how much of what is behind it hides, how strong as a line (0: a face).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Part {
    pub at: [f32; 16],
    pub colour: [f32; 4],
    pub light: [f32; 4],
}
/// A solid's corner: its place, its way out, which of its parts it is of; a piece of land's: across and back on it, then 0 its top, 1 its cut side's
/// top, 2 its foot.
pub type Corner = [f32; 7];
pub type Spot = [f32; 3];
/// What a solid is given as: a form (its corners, its faces and its edges by them), or a piece of land's mesh.
pub struct Form<'a> {
    pub corners: &'a [Corner],
    pub faces: &'a [u32],
    pub edges: &'a [u32],
}
pub struct Mesh<'a> {
    pub spots: &'a [Spot],
    pub faces: &'a [u32],
}

/// What is drawn: a form's faces, its edges, a piece of land by one of the meshes given, a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Faces(usize),
    Edges(usize),
    Land(usize),
    World,
}
/// One draw: what, by which of the solids told, in which corner of the picture (its left, its top, how wide, how high; px).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub of: Of,
    pub which: u32,
    pub corner: [u32; 4],
}

#[derive(Clone)]
struct Laid {
    corners: wgpu::Buffer,
    by: [Option<(wgpu::Buffer, u32)>; 2],
}
/// Their picture and what they are drawn with before it is made one, so large; what was given; what is to be drawn this frame, none once it is.
#[derive(Default)]
pub struct Solids {
    size: [u32; 2],
    picture: Option<wgpu::TextureView>,
    many: Option<[wgpu::TextureView; 2]>,
    forms: Vec<Laid>,
    lands: Vec<Laid>,
    which: Option<wgpu::Buffer>,
    told: Vec<Drawn>,
}

impl Solids {
    /// As another scene has them on the card (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Solids) {
        if from.which.is_some() {
            *self = Solids { size: from.size, picture: from.picture.clone(), many: from.many.clone(), forms: from.forms.clone(), lands: from.lands.clone(), which: from.which.clone(), told: Vec::with_capacity(from.told.capacity()) };
        }
    }
}

/// The programs that draw them; what each draws into; how each meets the depth.
pub fn is(base: &str) -> bool {
    matches!(base, "solid" | "solidEdges" | "solidLand" | "solidWorld")
}
pub fn target(base: &str) -> wgpu::ColorTargetState {
    let blend = (base == "solidEdges").then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    wgpu::ColorTargetState { format: FORMAT, blend, write_mask: wgpu::ColorWrites::ALL }
}
pub fn depth(base: &str) -> wgpu::DepthStencilState {
    let flat = base == "solidWorld";
    let compare = if flat { wgpu::CompareFunction::Always } else { wgpu::CompareFunction::Less };
    wgpu::DepthStencilState { format: DEEP, depth_write_enabled: Some(!flat), depth_compare: Some(compare), stencil: Default::default(), bias: Default::default() }
}

impl crate::scene::Scene {
    /// What there is of them given, and the lists they are told in made: once a card, before the HUD's first frame (its programs' groups are then
    /// made with the HUD's: `hud_put`).
    pub fn solids_put(&mut self, device: &wgpu::Device, forms: &[Form<'_>], lands: &[Mesh<'_>]) {
        use wgpu::BufferUsages as U;
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let by = |list: &[u32]| (!list.is_empty()).then(|| (buffer("a solid's triangles", bytemuck::cast_slice(list), U::INDEX), list.len() as u32));
        self.solids.forms = forms.iter().map(|f| Laid { corners: buffer("a solid's corners", bytemuck::cast_slice(f.corners), U::VERTEX), by: [by(f.faces), by(f.edges)] }).collect();
        self.solids.lands = lands.iter().map(|m| Laid { corners: buffer("a small land's corners", bytemuck::cast_slice(m.spots), U::VERTEX), by: [by(m.faces), None] }).collect();
        let count: Vec<u32> = (0..MOST as u32).collect();
        self.solids.which = Some(buffer("which solid", bytemuck::cast_slice(&count), U::VERTEX));
        for (name, bytes) in [(SOLIDS, MOST * size_of::<Solid>()), (PARTS, PARTS_MOST * size_of::<Part>()), (HIGHS, HIGHS_MOST * 8)] {
            if !self.data.buffers.contains_key(name) {
                let d = wgpu::BufferDescriptor { label: Some(name), size: bytes as u64, usage: U::STORAGE | U::COPY_DST, mapped_at_creation: false };
                self.data.buffers.insert(name.into(), device.create_buffer(&d));
            }
        }
    }
    /// Whether they were given, on this card.
    pub fn solids_has(&self) -> bool {
        self.solids.which.is_some() && self.data.buffers.contains_key(SOLIDS)
    }
    /// Their picture so large (px), made where it is not, or another size; the programs' groups made again then.
    pub fn solids_sized(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Result<(), String> {
        if self.solids_made(device, size) { self.regroup(device) } else { Ok(()) }
    }
    /// The same, its groups not made again: whether anything was made.
    pub(crate) fn solids_made(&mut self, device: &wgpu::Device, size: [u32; 2]) -> bool {
        use wgpu::TextureUsages as T;
        let size = size.map(|s| s.max(1));
        if size == self.solids.size && self.data.pictures.contains_key(PICTURE) {
            return false;
        }
        let picture = |format, sample_count, usage| {
            let extent = wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 };
            let d = wgpu::TextureDescriptor { label: Some("the displays' solids"), size: extent, mip_level_count: 1, sample_count, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None };
            device.create_texture(&d).create_view(&Default::default())
        };
        let one = picture(FORMAT, 1, T::RENDER_ATTACHMENT | T::TEXTURE_BINDING);
        self.data.pictures.insert(PICTURE.into(), one.clone());
        self.solids.many = Some([picture(FORMAT, SAMPLES, T::RENDER_ATTACHMENT), picture(DEEP, SAMPLES, T::RENDER_ATTACHMENT)]);
        (self.solids.picture, self.solids.size) = (Some(one), size);
        true
    }
    /// How large their picture is (px).
    pub fn solids_size(&self) -> [u32; 2] {
        self.solids.size
    }
    /// Heights of a piece of land, m, each with what is told of it, from so many on in the list.
    pub fn solids_high(&self, queue: &wgpu::Queue, from: usize, heights: &[[f32; 2]]) {
        if let Some(b) = self.data.buffers.get(HIGHS).filter(|_| from + heights.len() <= HIGHS_MOST && !heights.is_empty()) {
            queue.put(b, 8 * from as u64, bytemuck::cast_slice(heights));
        }
    }
    /// This frame's: each solid as it stands and is seen, the parts of those by their corners, what is drawn, in its order; drawn first in the frame,
    /// then let go. False: they were not given yet, or their picture was not made, and nothing will be drawn.
    pub fn solids_told(&mut self, queue: &wgpu::Queue, solids: &[Solid], parts: &[Part], drawn: &[Drawn]) -> bool {
        self.solids.told.clear();
        if !self.solids_has() || self.solids.many.is_none() {
            return false;
        }
        let (solids, parts) = (&solids[..solids.len().min(MOST)], &parts[..parts.len().min(PARTS_MOST)]);
        for (name, bytes) in [(SOLIDS, bytemuck::cast_slice::<Solid, u8>(solids)), (PARTS, bytemuck::cast_slice::<Part, u8>(parts))] {
            if let Some(b) = self.data.buffers.get(name).filter(|_| !bytes.is_empty()) {
                queue.put(b, 0, bytes);
            }
        }
        self.solids.told.extend(drawn.iter().filter(|d| (d.which as usize) < solids.len()));
        true
    }

    /// Their picture drawn, if anything of it was told this frame; timed as `solids`.
    pub(crate) fn solids_drawn(&mut self, encoder: &mut wgpu::CommandEncoder, times: Option<&mut crate::times::Times>) {
        if self.solids.told.is_empty() {
            return;
        }
        let told = core::mem::take(&mut self.solids.told);
        if let (Some([many, deep]), Some(one), Some(which)) = (&self.solids.many, &self.solids.picture, &self.solids.which) {
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("the displays' solids"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: many, depth_slice: None, resolve_target: Some(one), ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: deep, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: None }),
                timestamp_writes: times.map(|t| t.drawing("solids")),
                ..Default::default()
            });
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            for d in &told {
                self.solid(&mut p, d, which);
            }
        }
        // (Its room kept for the next frame's.)
        self.solids.told = told;
        self.solids.told.clear();
    }
    fn solid(&self, p: &mut wgpu::RenderPass<'_>, d: &Drawn, which: &wgpu::Buffer) {
        let (name, laid, by) = match d.of {
            Of::Faces(k) => ("solid", self.solids.forms.get(k), 0),
            Of::Edges(k) => ("solidEdges", self.solids.forms.get(k), 1),
            Of::Land(k) => ("solidLand", self.solids.lands.get(k), 0),
            Of::World => ("solidWorld", None, 0),
        };
        let (Some(Made::Draws(program)), Some((own, draw))) = (self.programs.get(name, None), self.groups.own.get(name)) else { return };
        let [x, y, w, h] = d.corner;
        if w == 0 || h == 0 || x + w > self.solids.size[0] || y + h > self.solids.size[1] {
            return;
        }
        p.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
        p.set_scissor_rect(x, y, w, h);
        p.set_pipeline(program);
        p.set_bind_group(3, own, if *draw { &[0] } else { &[] });
        let one = which.slice(4 * u64::from(d.which)..4 * u64::from(d.which) + 4);
        if d.of == Of::World {
            p.set_vertex_buffer(0, one);
            p.draw(0..4, 0..1);
        } else if let Some((l, (list, count))) = laid.and_then(|l| Some((l, l.by[by].as_ref()?))) {
            p.set_vertex_buffer(0, l.corners.slice(..));
            p.set_vertex_buffer(1, one);
            p.set_index_buffer(list.slice(..), wgpu::IndexFormat::Uint32);
            p.draw_indexed(0..*count, 0, 0..1);
        }
    }
}
