//! The trees drawn by their corners, near and in the middle distance: each tree of a world's pool at three levels on the card, the trees standing in view as
//! a list of places, a draw a tree and level.
use base::bytemuck::{self, Pod, Zeroable};

use crate::bound::made;
use crate::data::Data;

/// The list of the pool's trees' own numbers, as the shaders name it; how many it has room for (a tree's number is told in 9 bits).
pub const LIST: &str = "treesOf";
pub const MOST: usize = 512;
/// Its levels: in full, its middle one, its far one, the last before its pictures.
pub const LEVELS: usize = 3;
/// One of them as it is given: its corners, which makes each corner of each triangle, where its twigs begin among those.
pub type Given<'a> = (&'a [u8], &'a [u32], usize);
/// So many runs at the most, one of the pool's at each of its levels: a list of them is made this large once, then kept (a frame asks for no
/// memory).
pub const RUNS: usize = LEVELS * MOST;
/// Where the plants among the things have their own numbers in it, a kind after another: after the trees' (`shaders/plants.wgsl`).
pub const PLANTS_AT: usize = 448;
/// A corner's bytes, as it is kept (`forms::mesh::packed`).
pub const CORNER: u64 = 20;
/// So many tiles of far trees kept at the most.
const TILES: usize = 4096;
/// A tile's move from the chart its trees were laid on to the chart now, (cos, sin) of its turn and (x, z), m: kept first in its buffer, before its
/// trees, and read by each of them (`laid.rs` `TILED`; the chart laid anew, the tile is moved, not made again: desk/src/afield.rs).
pub const MOVE: u64 = 16;

/// A tree standing: its foot (m, from the eye's frame's middle) and its size; its turn, how light it is, its share of the dither (from, to); whether it
/// lies, its half of the planet, its ground's slope along x and z; which of the pool it is; how it grew bent (`BEND`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Stood {
    pub place: [f32; 4],
    pub how: [f32; 4],
    pub how2: [f32; 4],
    pub which: u32,
    pub bend: [f32; 4],
}
/// How a tree grew bent, toward the light and by the wind (docs/seeded-trees-plan/10; `world::bend`): its tip's offset along x and z over its height
/// (its lean's way times its tangent); the way its wind blows to, whole degrees, and how much its windward side is shorn, under 1, as one number; its
/// height, m (desk `bent.rs`). None: upright, as today's.
pub const BEND: [f32; 4] = [0.0; 4];
/// One level of a tree on the card: its corners, which makes each corner of each triangle, how many of those.
struct Level {
    corners: wgpu::Buffer,
    index: wgpu::Buffer,
    count: u32,
    wide: bool,
    /// Where its twigs begin among those: they are laid last.
    twigs: u32,
}
/// The trees of one of the pool at one level, among those standing: where they begin and how many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub tree: usize,
    pub level: u8,
    pub first: u32,
    pub count: u32,
}
/// A tile's trees, then its move, as a draw reads them.
fn tiled(p: &mut wgpu::RenderPass<'_>, b: &wgpu::Buffer) {
    p.set_vertex_buffer(0, b.slice(MOVE..));
    p.set_vertex_buffer(1, b.slice(..MOVE));
}
#[derive(Default)]
pub struct Trees {
    made: Vec<Option<[Level; LEVELS]>>,
    places: Option<wgpu::Buffer>,
    runs: Vec<Run>,
    /// Those farther, by the tile: each tile's trees, kept; the tiles shown this frame (their trees seen as dots).
    tiles: std::collections::HashMap<u64, (wgpu::Buffer, u32)>,
    /// (Each with how many of its first trees may be drawn as dots: its trees listed by their chance, those past their reach left out.)
    shown: Vec<(u64, u32)>,
    /// Those near enough to be drawn by their pictures that the eye sees this frame, by the patch (`desk/src/afield.rs`), and how many.
    afar: (Option<wgpu::Buffer>, u32),
}

fn level(device: &wgpu::Device, (corners, index, twigs): Given<'_>) -> Level {
    use wgpu::util::DeviceExt;
    let wide = corners.len() as u64 / CORNER > 65535;
    let narrow: Vec<u16> = if wide { Vec::new() } else { index.iter().map(|i| *i as u16).collect() };
    // (Never empty: the card takes no buffer of nothing.)
    let some = |bytes: &[u8]| if bytes.is_empty() { vec![0; 4] } else { bytes.to_vec() };
    let made = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: &some(contents), usage });
    Level {
        corners: made("a tree's corners", corners, wgpu::BufferUsages::VERTEX),
        index: made("a tree's triangles", if wide { bytemuck::cast_slice(index) } else { bytemuck::cast_slice(&narrow) }, wgpu::BufferUsages::INDEX),
        count: index.len() as u32,
        wide,
        twigs: twigs.min(index.len()) as u32,
    }
}

/// A tree's levels on the card, made on any thread that has it.
pub struct Levels([Level; LEVELS]);
impl Levels {
    pub fn of(device: &wgpu::Device, levels: [Given<'_>; LEVELS]) -> Levels {
        Levels(levels.map(|l| level(device, l)))
    }
}

impl Trees {
    /// One of the pool put on the card: its levels, its own numbers.
    pub(crate) fn put(&mut self, queue: &wgpu::Queue, data: &Data, which: usize, levels: Levels, numbers: &made::Tree) {
        if which >= MOST {
            return;
        }
        if self.made.len() <= which {
            self.made.resize_with(which + 1, || None);
        }
        self.made[which] = Some(levels.0);
        if let Some(list) = data.buffers.get(LIST) {
            queue.write_buffer(list, (which * size_of::<made::Tree>()) as u64, bytemuck::bytes_of(numbers));
        }
    }
    /// A tree's own numbers told anew: its year's.
    pub(crate) fn tell(&self, queue: &wgpu::Queue, data: &Data, which: usize, numbers: &made::Tree) {
        if let Some(list) = data.buffers.get(LIST).filter(|_| which < MOST) {
            queue.write_buffer(list, (which * size_of::<made::Tree>()) as u64, bytemuck::bytes_of(numbers));
        }
    }
    pub fn has(&self, which: usize) -> bool {
        self.made.get(which).is_some_and(Option::is_some)
    }
    /// Those standing this frame, sorted by tree and level: `runs` says where each such lot begins among `all`.
    pub fn stand(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, all: &[Stood], runs: &[Run]) {
        let bytes: &[u8] = bytemuck::cast_slice(all);
        if self.places.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.places = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the trees standing"),
                size: (bytes.len() as u64).next_power_of_two().max(1 << 12),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = self.places.as_ref().filter(|_| !bytes.is_empty()) {
            queue.write_buffer(b, 0, bytes);
        }
        let made = &self.made;
        if self.runs.capacity() < RUNS {
            self.runs.reserve(RUNS);
        }
        self.runs.clear();
        self.runs.extend(runs.iter().filter(|r| r.count > 0 && made.get(r.tree).is_some_and(Option::is_some)));
    }
    /// A tile's trees, kept on the card under its number, and its move onto the chart now (`MOVE`); moved again; let go; those shown this frame.
    pub fn tile_put(&mut self, device: &wgpu::Device, key: u64, all: &[Stood], moved: [f32; 4]) {
        if all.is_empty() {
            return;
        }
        // (Room for them all at the first: none asked for as they come and go.)
        if self.tiles.capacity() == 0 {
            self.tiles.reserve(TILES);
            self.shown.reserve(TILES);
        }
        // (Written where it is mapped: its move, then its own; nothing asked for on the way.)
        let (count, all) = (all.len() as u32, bytemuck::cast_slice::<_, u8>(all));
        let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some("a tile's trees"), size: MOVE + all.len() as u64, usage, mapped_at_creation: true });
        if let Ok(mut into) = b.slice(..MOVE).get_mapped_range_mut() {
            into.copy_from_slice(bytemuck::bytes_of(&moved));
        }
        if let Ok(mut into) = b.slice(MOVE..).get_mapped_range_mut() {
            into.copy_from_slice(all);
        }
        b.unmap();
        self.tiles.insert(key, (b, count));
    }
    pub fn tile_moved(&self, queue: &wgpu::Queue, key: u64, moved: [f32; 4]) {
        if let Some((b, _)) = self.tiles.get(&key) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&moved));
        }
    }
    pub fn tile_gone(&mut self, key: u64) {
        self.tiles.remove(&key);
    }
    pub fn tiles_show(&mut self, keys: &[(u64, u32)]) {
        self.shown.clear();
        self.shown.extend(keys.iter().filter_map(|(k, upto)| self.tiles.get(k).map(|t| (*k, t.1.min(*upto)))));
    }
    /// The trees drawn by their pictures this frame: those of the patches near that the eye sees.
    pub fn afar_stand(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, all: &[Stood]) {
        let bytes: &[u8] = bytemuck::cast_slice(all);
        if self.afar.0.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.afar.0 = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the trees seen by their pictures"),
                size: (bytes.len() as u64).next_power_of_two().max(1 << 16),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = self.afar.0.as_ref().filter(|_| !bytes.is_empty()) {
            queue.write_buffer(b, 0, bytes);
        }
        self.afar.1 = all.len() as u32;
    }
    /// How many trees are told to the card as dots, in how many tiles.
    pub fn dots(&self) -> (u32, usize) {
        (self.shown.iter().filter_map(|(k, _)| self.tiles.get(k)).map(|t| t.1).sum(), self.shown.len())
    }
    pub(crate) fn draw_tiles(&self, p: &mut wgpu::RenderPass<'_>) {
        for (b, upto) in self.shown.iter().filter_map(|(k, upto)| self.tiles.get(k).map(|t| (&t.0, *upto))) {
            tiled(p, b);
            p.draw(0..4, 0..upto);
        }
        // (Then the upper level of those on their way from one level of groups to the next, by corners of their own: shaders/pass/dots_corners.wgsl.)
        for (b, upto) in self.shown.iter().filter_map(|(k, upto)| self.tiles.get(k).map(|t| (&t.0, *upto))) {
            tiled(p, b);
            p.draw(4..8, 0..upto);
        }
    }
    /// Those tiles' trees, each a square of six corners.
    pub(crate) fn draw_tiles_of(&self, p: &mut wgpu::RenderPass<'_>, tiles: &[u64]) {
        for (b, count) in tiles.iter().filter_map(|k| self.tiles.get(k)) {
            tiled(p, b);
            p.draw(0..6, 0..*count);
        }
    }
    pub(crate) fn draw_far(&self, p: &mut wgpu::RenderPass<'_>) {
        if let (Some(b), 1..) = &self.afar {
            p.set_vertex_buffer(0, b.slice(..));
            p.draw(0..6, 0..self.afar.1);
        }
    }
    /// How many corners those runs draw.
    pub(crate) fn corners(&self, runs: &[Run]) -> u64 {
        let of = |r: &Run| self.made.get(r.tree).and_then(Option::as_ref).map_or(0, |l| u64::from(l[usize::from(r.level)].count) * u64::from(r.count));
        runs.iter().map(of).sum()
    }
    /// How many stand drawn, and in how many draws.
    pub fn count(&self) -> (u32, usize) {
        (self.runs.iter().map(|r| r.count).sum(), self.runs.len())
    }
    /// One of the pool in full, alone, for its pictures: its wood and its leaves (`solid`), or its twigs; `side`, the draw's own number.
    pub(crate) fn draw_full(&self, p: &mut wgpu::RenderPass<'_>, which: usize, solid: bool, side: u32) {
        let Some(Some([l, ..])) = self.made.get(which) else { return };
        let some = if solid { 0..l.twigs } else { l.twigs..l.count };
        if some.is_empty() {
            return;
        }
        p.set_vertex_buffer(0, l.corners.slice(..));
        p.set_index_buffer(l.index.slice(..), if l.wide { wgpu::IndexFormat::Uint32 } else { wgpu::IndexFormat::Uint16 });
        p.draw_indexed(some, 0, side..side + 1);
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        let Some(places) = &self.places else { return };
        self.draw_with(p, places, &self.runs);
    }
    /// Those of `places`, by `runs`: each run a draw of its tree at its level.
    pub(crate) fn draw_with(&self, p: &mut wgpu::RenderPass<'_>, places: &wgpu::Buffer, runs: &[Run]) {
        let each = size_of::<Stood>() as u64;
        for r in runs {
            let Some(Some(levels)) = self.made.get(r.tree) else { continue };
            let l = &levels[usize::from(r.level)];
            p.set_vertex_buffer(0, l.corners.slice(..));
            p.set_vertex_buffer(1, places.slice(u64::from(r.first) * each..u64::from(r.first + r.count) * each));
            p.set_index_buffer(l.index.slice(..), if l.wide { wgpu::IndexFormat::Uint32 } else { wgpu::IndexFormat::Uint16 });
            p.draw_indexed(0..l.count, 0, 0..r.count);
        }
    }
}

impl crate::scene::Scene {
    /// One of the pool put on the card: its levels, its own numbers.
    pub fn tree(&mut self, card: (&wgpu::Device, &wgpu::Queue), which: usize, levels: [Given<'_>; LEVELS], numbers: &made::Tree) {
        self.tree_given(card.1, which, Levels::of(card.0, levels), numbers);
    }
    /// The same, its levels on the card already.
    pub fn tree_given(&mut self, queue: &wgpu::Queue, which: usize, levels: Levels, numbers: &made::Tree) {
        self.trees.put(queue, &self.data, which, levels, numbers);
    }
    /// How many corners those runs of trees draw.
    pub fn trees_corners(&self, runs: &[Run]) -> u64 {
        self.trees.corners(runs)
    }
    /// A tree's own numbers told anew: its year's.
    pub fn tree_told(&self, queue: &wgpu::Queue, which: usize, numbers: &made::Tree) {
        self.trees.tell(queue, &self.data, which, numbers);
    }
}
