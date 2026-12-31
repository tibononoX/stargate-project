//! What lies among the trees past where its models are drawn, by its pictures: each kind's, a layer a kind, seen flat from eight by eight ways,
//! painted once on the card (a stone, a plant and the tuft each by a program of its own), drawn four times as fine as kept and made smaller;
//! then the things themselves, by the tile, each a square turned to the eye.
use std::collections::HashMap;

use base::bytemuck::{self, Zeroable};
use base::num::V3;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::moves::Moves;
use crate::pictured::{FINE, FORMAT, frame_of, onto, smaller};
use crate::programs::{Made, Programs};
use crate::strewn::Things;

/// A kind's pictures: seen from so many ways a side, so many pixels each, kept in so many sizes; drawn so many times as fine.
pub const FRAMES: u32 = 8;
pub const PX: u32 = 32;
pub const SIZES: u32 = 5;
const FINER: u32 = 4;
/// The sides' own numbers as a kind's pictures are made, a list; the pictures, as the shaders name them; what the specks are told of their own.
pub const LIST: &str = "paintsOf";
pub const NAMES: [&str; 2] = ["u_pictures", "u_pictureWays"];
pub const OWN: &str = "sp";
/// A thing far off, as the card is told it: as one near, then a chance of its own and how thick its wood is round it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Far {
    pub lain: crate::strewn::Lain,
    pub more: [f32; 4],
}
/// So many tiles' things at the most, at the first: none asked for as they come and go.
const TILES: usize = 2048;

/// What paints a kind's pictures: a plant's program, a stone's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paints {
    Plant = 0,
    Stone = 1,
}
impl Paints {
    const fn program(self) -> &'static str {
        match self {
            Paints::Plant => "sprigged",
            Paints::Stone => "stonePainter",
        }
    }
}

pub struct Specks {
    /// Colour and cover; what their light far off is worked out from.
    pub pictures: [wgpu::Texture; 2],
    fine: [wgpu::Texture; 2],
    deep: wgpu::TextureView,
    /// The painting's own groups, by `Paints` (its list; the grain or its kinds' numbers), and the first mean's (the fine pictures).
    lists: [wgpu::BindGroup; 2],
    first: wgpu::BindGroup,
}
/// The things far off, by the tile: each tile's, kept; the tiles shown this frame.
#[derive(Default)]
pub struct Tiles {
    tiles: HashMap<u64, (wgpu::Buffer, u32, u32)>,
    /// Where each tile stands on the chart now: its place among these is the last of its three.
    moves: Moves,
    shown: Vec<u64>,
}
impl Tiles {
    /// A tile's things, kept under its number, after its move onto the chart now (moves.rs); moved again; let go; those shown.
    pub fn put(&mut self, device: &wgpu::Device, key: u64, all: &[Far], moved: [f32; 4]) {
        if all.is_empty() {
            return;
        }
        if self.tiles.capacity() == 0 {
            self.tiles.reserve(TILES);
            self.shown.reserve(TILES);
            self.moves.room(TILES);
        }
        // (Written where it is mapped: nothing asked for on the way.)
        let (count, all) = (all.len() as u32, bytemuck::cast_slice::<_, u8>(all));
        let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some("a tile's things"), size: all.len() as u64, usage, mapped_at_creation: true });
        if let Ok(mut into) = b.slice(..).get_mapped_range_mut() {
            into.copy_from_slice(all);
        }
        b.unmap();
        self.gone(key);
        let at = self.moves.put(moved);
        self.tiles.insert(key, (b, count, at));
    }
    pub fn moved(&mut self, key: u64, moved: [f32; 4]) {
        if let Some((_, _, at)) = self.tiles.get(&key) {
            self.moves.set(*at, moved);
        }
    }
    pub fn gone(&mut self, key: u64) {
        if let Some((_, _, at)) = self.tiles.remove(&key) {
            self.moves.gone(at);
        }
    }
    pub fn show(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, keys: &[u64]) {
        self.moves.tell(device, queue);
        self.shown.clear();
        self.shown.extend(keys.iter().filter(|k| self.tiles.contains_key(k)));
    }
    /// How many things are told to the card as specks, in how many tiles.
    pub fn count(&self) -> (u32, usize) {
        (self.shown.iter().filter_map(|k| self.tiles.get(k)).map(|t| t.1).sum(), self.shown.len())
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        for (b, count, at) in self.shown.iter().filter_map(|k| self.tiles.get(k)) {
            let Some(moved) = self.moves.of(*at) else { continue };
            p.set_vertex_buffer(0, b.slice(..));
            p.set_vertex_buffer(1, moved);
            p.draw(0..4, 0..*count);
        }
    }
}

/// What a program binds of its own.
fn own_of(name: &str) -> Result<&'static [crate::bound::Bind], String> {
    made::PROGRAMS.iter().find(|p| p.name == name).map(|p| p.own).ok_or(format!("no {name}"))
}
/// The things' pictures themselves, nothing in them yet, made on any thread that has the card.
pub struct Room {
    pictures: [wgpu::Texture; 2],
    fine: [wgpu::Texture; 2],
    deep: wgpu::TextureView,
}
impl Room {
    /// For so many kinds' pictures.
    pub fn of(device: &wgpu::Device, layers: u32) -> Room {
        use wgpu::TextureUsages as U;
        let picture = |label, side: u32, layers: u32, sizes: u32, format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
                mip_level_count: sizes,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let (side, drawn) = (FRAMES * PX, FRAMES * PX * FINER);
        let pictures = ["the things' colours", "the things' ways"].map(|n| picture(n, side, layers.max(2), SIZES, FORMAT, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST));
        let fine = ["a thing drawn fine", "its ways drawn fine"].map(|n| picture(n, drawn, 1, 1, FORMAT, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING));
        let deep = picture("a thing's depth", drawn, 1, 1, wgpu::TextureFormat::Depth32Float, U::RENDER_ATTACHMENT).create_view(&Default::default());
        Room { pictures, fine, deep }
    }
    /// What the shaders read of it blanked, on the thread that made it (`blank.rs`).
    pub fn blank(self, device: &wgpu::Device, queue: &crate::writes::Queue, between: fn()) -> Room {
        crate::blank::blank(device, queue, &self.pictures.each_ref(), || { between(); true });
        self
    }
}
impl Specks {
    /// The things' pictures, made in that room.
    fn new(device: &wgpu::Device, data: &Data, programs: &Programs, Room { pictures, fine, deep }: Room) -> Result<Specks, String> {
        let lists = Specks::lists(device, data, programs)?;
        let views = [fine[0].create_view(&Default::default()), fine[1].create_view(&Default::default())];
        let but = [(FINE[0], &views[0]), (FINE[1], &views[1])];
        let first = Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &but }.group(device, "a thing drawn fine", &programs.own["mean4"], own_of("mean4")?)?;
        Ok(Specks { pictures, fine, deep, lists, first })
    }

    fn lists(device: &wgpu::Device, data: &Data, programs: &Programs) -> Result<[wgpu::BindGroup; 2], String> {
        let of = |by: Paints| {
            let name = by.program();
            Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &[] }.group(device, "a thing's sides", &programs.own[name], own_of(name)?)
        };
        Ok([of(Paints::Plant)?, of(Paints::Stone)?])
    }
    /// What they are painted with is another now: the pictures its stones wear (`looks.rs`).
    pub(crate) fn painted_with(&mut self, device: &wgpu::Device, data: &Data, programs: &Programs) -> Result<(), String> {
        self.lists = Specks::lists(device, data, programs)?;
        Ok(())
    }

    /// Each side's own numbers for a kind: how its ball (its middle, how far round) is seen flat from there, with its kind's own (`of`).
    fn sides(of: &made::Painted, centre: [f64; 3], radius: f64) -> [made::Painted; (FRAMES * FRAMES) as usize] {
        let dot = |a: [f64; 3]| a[0] * centre[0] + a[1] * centre[1] + a[2] * centre[2];
        core::array::from_fn(|n| {
            let n = n as u32;
            let [way, right, up] = frame_of(n % FRAMES, n / FRAMES, FRAMES);
            let mut m = [0f32; 16];
            for k in 0..3 {
                (m[k * 4], m[k * 4 + 1], m[k * 4 + 2]) = ((right[k] / radius) as f32, (up[k] / radius) as f32, (-way[k] / (2.0 * radius)) as f32);
            }
            (m[12], m[13], m[14], m[15]) = ((-dot(right) / radius) as f32, (-dot(up) / radius) as f32, (dot(way) / (2.0 * radius)) as f32, 1.0);
            let three = |v: [f64; 3]| V3::from(v.map(|c| c as f32));
            made::Painted { u_view: bytemuck::cast(m), u_right: three(right), u_up: three(up), ..*of }
        })
    }

    /// One kind's pictures made, into its layer: seen from each way, then brought to their size and to their half sizes.
    pub fn paint(&self, card: (&wgpu::Device, &crate::writes::Queue), encoder: &mut wgpu::CommandEncoder, by: (&Programs, &[wgpu::BindGroup; 3], &Data, &Things), (kind, slot, by_what): (usize, usize, Paints), of: &made::Painted, ball: ([f64; 3], f64)) {
        let ((device, queue), (programs, shared, data, things)) = (card, by);
        let Some(Made::Draws(painter)) = programs.get(by_what.program(), None) else { return };
        let Some(list) = data.buffers.get(LIST) else { return };
        queue.put(list, 0, bytemuck::cast_slice(&Specks::sides(of, ball.0, ball.1)));
        let fine = [self.fine[0].create_view(&Default::default()), self.fine[1].create_view(&Default::default())];
        {
            let depth_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard });
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("a thing's pictures"),
                color_attachments: &[onto(&fine[0]), onto(&fine[1])],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.deep, depth_ops, stencil_ops: None }),
                ..Default::default()
            });
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.set_bind_group(3, &self.lists[by_what as usize], &[]);
            p.set_pipeline(painter);
            let each = (PX * FINER) as f32;
            for n in 0..FRAMES * FRAMES {
                p.set_viewport((n % FRAMES) as f32 * each, (n / FRAMES) as f32 * each, each, each, 0.0, 1.0);
                things.draw_side(&mut p, slot, n);
            }
        }
        smaller(device, encoder, (programs, shared, data), &self.first, (&self.pictures, kind as u32), 0..SIZES);
    }
}

impl crate::scene::Scene {
    /// A kind's pictures made into its layer (of so many, as the first is made), of the model it is kept as (`slot`: its kind, or a stone's form),
    /// by that program: its kind's own numbers, its ball. False: what makes them is not
    /// there yet (its programs, its model, the rocks' grain).
    pub fn thing_pictured(&mut self, card: (&wgpu::Device, &crate::writes::Queue), (kind, slot, by_what): (usize, usize, Paints), layers: u32, of: &made::Painted, ball: ([f64; 3], f64)) -> bool {
        if [by_what.program(), "mean4", "mean2"].iter().any(|n| self.programs.get(n, None).is_none()) || !self.things.has(slot) {
            return false;
        }
        if self.specks.is_none() {
            self.things_room(card.0, Room::of(card.0, layers));
        }
        let Some(s) = &self.specks else { return false };
        let mut encoder = card.0.create_command_encoder(&Default::default());
        s.paint(card, &mut encoder, (&self.programs, &self.groups.shared, &self.data, &self.things), (kind, slot, by_what), of, ball);
        card.1.later(encoder.finish());
        true
    }
    /// Whether there is room for the things' pictures; the room for them given, made aside: from then on they are what the things seen by them read.
    pub fn has_things_room(&self) -> bool {
        self.specks.is_some()
    }
    pub fn things_room(&mut self, device: &wgpu::Device, room: Room) {
        self.specks = Specks::new(device, &self.data, &self.programs, room).ok();
        let Some(s) = &self.specks else { return };
        for (name, t) in NAMES.iter().zip(&s.pictures) {
            self.data.pictures.insert((*name).to_string(), t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }));
        }
        if self.regroup(device).is_err() {
            self.specks = None;
        }
    }
    /// What the things seen by their pictures are told of the window: its size, px.
    pub fn things_specks(&self, queue: &crate::writes::Queue, window: [f32; 2]) {
        if let Some(b) = self.data.buffers.get(OWN) {
            let mut n = made::Specks::zeroed();
            n.u_window = base::num::V2::new(window[0], window[1]);
            queue.put(b, 0, bytemuck::bytes_of(&n));
        }
    }
    /// The things' pictures, once some are made: their colours, their ways.
    pub fn things_pictures(&self) -> Option<&[wgpu::Texture; 2]> {
        self.specks.as_ref().map(|s| &s.pictures)
    }
}
/// A kind's own numbers as its pictures are made, none said.
pub fn painted() -> made::Painted {
    made::Painted::zeroed()
}
