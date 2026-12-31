//! The grass far off, on the card: cards of painted tufts in rings each twice as far out. Each ring's cells keep their place in its lists (a cell
//! that comes takes the place of one left behind); a cell's cards are told once, their tufts' numbers worked out once by the card (the near tufts'
//! pass, told they are far ones), then those in view are drawn, a square each, with their grass's pictures.
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::data::Data;
use crate::grass::TUFT;
use crate::groups::Groups;
use crate::programs::{Made, Programs};

/// So many rings at the most; a ring's cells across, and in all; a cell's cards in the first ring and in the others.
pub const RINGS: usize = 5;
pub const ACROSS: usize = 17;
pub const CELLS: usize = ACROSS * ACROSS;
const EACH: [usize; 2] = [256, 168];
/// All the cards there is room for; a card's numbers in bytes; so many cells worked out a frame at the most.
pub const CARDS: usize = CELLS * (EACH[0] + (RINGS - 1) * EACH[1]);
pub const CARD: usize = 32;
pub const WORKED: usize = 1024;
/// The lists and blocks, as the shaders name them; the pictures.
pub const CARDS_OF: &str = "cardsOf";
pub const WORK: &str = "farWork";
pub const FARING: &str = "faring";
pub const FAR_TUFTS_OF: &str = "farTuftsOf";
pub const CARDINGS: &str = "cardings";
pub const PICTURES: &str = "u_cards";

/// How many cards a cell of a ring has, and where a ring's cards begin among all.
pub fn each(ring: usize) -> usize {
    EACH[usize::from(ring > 0)]
}
pub fn first(ring: usize, slot: usize) -> usize {
    (0..ring).map(|r| CELLS * each(r)).sum::<usize>() + slot * each(ring)
}

/// Its lists and its blocks on the card, each so many bytes: its cards as the processor tells them, those to work out, their tufts' numbers, each
/// ring's own.
pub(crate) fn lists() -> [(&'static str, usize, wgpu::BufferUsages); 5] {
    use wgpu::BufferUsages as U;
    [(CARDS_OF, CARDS * CARD, U::STORAGE), (WORK, WORKED * 8, U::STORAGE), (FARING, 16, U::UNIFORM), (FAR_TUFTS_OF, CARDS * TUFT, U::STORAGE | U::VERTEX), (CARDINGS, 256, U::UNIFORM)]
}

#[derive(Default)]
pub struct Meadow {
    /// A card's four corners: which side, how far up.
    corners: Option<wgpu::Buffer>,
    /// The cards drawn this frame, by runs: the first, how many.
    runs: Vec<[u32; 2]>,
    /// The cells whose cards' numbers are still to be worked out, till a frame is drawn that does; how many of them the card is told now.
    todo: Vec<[u32; 2]>,
    work: u32,
    /// The climate the cards' numbers were last worked out by (`Frame::u_here`: its summer, °C, its rain); whether it is another since: they are all to be worked out again.
    by: Option<[f32; 2]>,
    old: bool,
    /// How many layers its pictures have, once given (`Scene::meadow_pictured`); none before.
    layers: u32,
}
impl Meadow {
    /// A cell's cards told: those of the ring's cell kept at `slot`.
    pub fn cell(&self, queue: &crate::writes::Queue, data: &Data, (ring, slot): (usize, usize), cards: &[f32]) {
        if let Some(b) = data.buffers.get(CARDS_OF).filter(|_| ring < RINGS && slot < CELLS && cards.len() == each(ring) * 8) {
            queue.put(b, (first(ring, slot) * CARD) as u64, bytemuck::cast_slice(cards));
        }
    }
    /// This frame: more cells whose cards' numbers are to be worked out (each its first card and how many it has: they wait till a frame is
    /// drawn), the cards drawn (by runs), and
    /// what each ring's are told (where it comes and goes; its pictures, how deep its patches, under how much cover a pixel is left out).
    pub fn tell(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), data: &Data, work: &[[u32; 2]], runs: &[[u32; 2]], rings: &[[[f32; 4]; 8]; 2]) {
        if self.corners.is_none() {
            let corners: [f32; 8] = [-1.0, 0.0, 1.0, 0.0, -1.0, 1.0, 1.0, 1.0];
            self.corners = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("a card's corners"), contents: bytemuck::cast_slice(&corners), usage: wgpu::BufferUsages::VERTEX }));
            self.runs.reserve(RINGS * CELLS);
            self.todo.reserve(RINGS * CELLS);
        }
        self.todo.extend_from_slice(work);
        let work = &self.todo[..self.todo.len().min(WORKED)];
        self.work = work.len() as u32;
        self.runs.clear();
        self.runs.extend_from_slice(runs);
        let (Some(w), Some(f), Some(c)) = (data.buffers.get(WORK), data.buffers.get(FARING), data.buffers.get(CARDINGS)) else { return };
        if !work.is_empty() {
            queue.put(w, 0, bytemuck::cast_slice(work));
        }
        queue.put(f, 0, bytemuck::cast_slice(&[self.work, 0, 0, 0]));
        queue.put(c, 0, bytemuck::cast_slice(rings));
    }
    /// How many cards are drawn this frame, in how many runs; how many cells are worked out.
    pub fn count(&self) -> (u32, usize, u32) {
        (self.runs.iter().map(|r| r[1]).sum(), self.runs.len(), self.work)
    }
    /// Whether its cards' numbers are of another climate than the one now, told once: as one comes to a place some are worked out before its climate is
    /// read, and grass stood on a frozen plain's snow (2026-12-26).
    pub fn grown_old(&mut self) -> bool {
        std::mem::take(&mut self.old)
    }
    /// A frame's climate told (`Frame::u_here`), before what waits is worked out by it.
    pub(crate) fn lies(&mut self, here: [f32; 2]) {
        if self.by.is_none_or(|was| (was[0] - here[0]).abs() > 0.2 || (was[1] - here[1]).abs() > 0.02) {
            self.old |= self.by.is_some();
            self.by = Some(here);
        }
    }
    /// The cards' numbers that wait worked out, as a frame is drawn.
    pub(crate) fn work(&mut self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, groups: &Groups) {
        let (Some(Made::Runs(by)), Some((own, _))) = (programs.get("tufts_far", None), groups.own.get("tufts_far")) else { return };
        if self.work == 0 {
            return;
        }
        let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("far tufts"), timestamp_writes: None });
        for (g, group) in groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        p.set_pipeline(by);
        p.set_bind_group(3, own, &[]);
        p.dispatch_workgroups(self.work * 256 / 64, 1, 1);
        self.todo.drain(..self.work as usize);
        self.work = 0;
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, data: &Data) {
        let (Some(corners), Some(tufts)) = (&self.corners, data.buffers.get(FAR_TUFTS_OF)) else { return };
        p.set_vertex_buffer(0, corners.slice(..));
        for [first, count] in &self.runs {
            let from = u64::from(*first) * TUFT as u64;
            p.set_vertex_buffer(1, tufts.slice(from..from + u64::from(*count) * TUFT as u64));
            p.draw(0..4, 0..*count);
        }
    }
}

/// The far grass's pictures on the card, with their smaller ones, made on any thread that has it; how many layers they have.
pub struct Pictures(wgpu::TextureView, u32);
impl Pictures {
    /// `sizes`: each size's layers one after another, the first `wide` by `high`.
    pub fn of(device: &wgpu::Device, queue: &crate::writes::Queue, (wide, high, layers): (u32, u32, u32), sizes: &[&[u8]]) -> Pictures {
        let bytes = sizes.concat();
        let d = wgpu::TextureDescriptor {
            label: Some(PICTURES),
            size: wgpu::Extent3d { width: wide, height: high, depth_or_array_layers: layers },
            mip_level_count: sizes.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let t = crate::pictures::laid(device, queue, &d, &bytes);
        Pictures(t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }), layers)
    }
}
impl crate::scene::Scene {
    /// The far grass's pictures given: from then on they are what its cards read.
    pub fn meadow_pictured(&mut self, device: &wgpu::Device, pictures: Pictures) -> Result<(), String> {
        self.data.pictures.insert(PICTURES.to_string(), pictures.0);
        self.meadow.layers = pictures.1;
        self.regroup(device)
    }
    /// Each of its world's kinds of grass's seen shares at three slants, measured on its pictures (forms::grass), written into its rows of the
    /// world's block (6 and 7: `forms::grass::genes::Grass::rows`), on the card and in the scene's own copy; past the block's kinds, none.
    pub fn grass_seen(&mut self, queue: &crate::writes::Queue, seen: &[[[f32; 2]; 3]]) {
        // (A kind's rows in the block: forms::grass::genes `ROWS`.)
        const ROWS: usize = 8;
        let w = &mut self.given.world;
        for (k, s) in seen.iter().enumerate().take(w.grassKinds_.len() / ROWS) {
            for (row, v) in [[s[0][0], s[0][1], s[1][0], s[1][1]], [s[2][0], s[2][1], w.grassKinds_[k * ROWS + 7].z, w.grassKinds_[k * ROWS + 7].w]].into_iter().enumerate() {
                let r = &mut w.grassKinds_[k * ROWS + 6 + row];
                (r.x, r.y, r.z, r.w) = (v[0], v[1], v[2], v[3]);
            }
        }
        if let Some(b) = self.data.buffers.get("world_") {
            let at = std::mem::offset_of!(world::given::World_, grassKinds_);
            let rows = &w.grassKinds_[..(seen.len() * ROWS).min(w.grassKinds_.len())];
            queue.put(b, at as u64, bytemuck::cast_slice(rows));
        }
    }
    /// The world's block as the scene has it: its grass rows, slots and shade as given (a viewer's, `world_anew`) or as they came.
    pub fn world_block(&self) -> &world::given::World_ {
        &self.given.world
    }
    /// The world's block given anew, on the card and in the scene's own copy: a viewer's (the Nature Viewer's grass page: a kind's numbers tried,
    /// one kind alone on every cover, or the world's own again). Nothing the game keeps.
    pub fn world_anew(&mut self, queue: &crate::writes::Queue, w: world::given::World_) {
        self.given.world = w;
        if let Some(b) = self.data.buffers.get("world_") {
            queue.put(b, 0, bytemuck::bytes_of(&self.given.world));
        }
    }
    /// How many layers the far grass's pictures given have (`meadow_pictured`): none before they are.
    pub fn meadow_layers(&self) -> u32 {
        self.meadow.layers
    }
    /// A cell's cards told.
    pub fn meadow_cell(&self, queue: &crate::writes::Queue, of: (usize, usize), cards: &[f32]) {
        self.meadow.cell(queue, &self.data, of, cards);
    }
    /// This frame's far grass: `Meadow::tell`.
    pub fn meadow_told(&mut self, card: (&wgpu::Device, &crate::writes::Queue), work: &[[u32; 2]], runs: &[[u32; 2]], rings: &[[[f32; 4]; 8]; 2]) {
        self.meadow.tell(card, &self.data, work, runs, rings);
    }
}
