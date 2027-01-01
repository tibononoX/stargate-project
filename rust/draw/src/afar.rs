//! The land baked for afar on the card (world/src/pieces/afar.rs says which): its pages, each with its half sizes; baked as told, a page at a time
//! (pass/baked.wgsl), the coarsest laid in with the finer's where they are; read by the far land at its size (farPages.wgsl `bakedGround`).
use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use base::bytemuck::{self, Zeroable};
use world::given::{Frame, Lattices};
use world::pieces::afar::{ACROSS, Afar as Told, LEVELS as PAGED, PAGES, READS, SIDE, fades};
use world::pieces::round::give;
use world::worlds::{Placed, Squares};

use crate::bound::made;
use crate::data::Data;
use crate::groups::{Groups, Source};
use crate::pictures::Pictures;
use crate::programs::{BAKED, Made, Programs};
use crate::squares::OnCard;

/// Its pictures: what lies there and how much of it is water; what stands there and how much of it is seen; its woods' numbers (farPages.wgsl `Page_`).
pub const NAMES: [&str; KEPT] = ["u_baked", "u_bakedMore", "u_bakedWoods"];
const KEPT: usize = BAKED.len();
pub const TABLE: &str = "u_bakedOf";
/// Its sizes: `SIDE` points a side down to one.
const SIZES: u32 = SIDE.ilog2() + 1;
/// The most pages baked in a beat (the world's `A_BEAT`, in pages of its finest level), each told where it is in a block of its own, as far apart as
/// blocks bound by where they begin must be.
const MOST: usize = world::pieces::afar::BAKES;
const BLOCK: u64 = 256;
/// A beat whose bakes take longer on the card, ms, is told.
const LONG: f64 = 8.0;

/// What its pages are drawn into, halved as baked.
fn targets() -> [Option<wgpu::ColorTargetState>; KEPT] {
    BAKED.map(|f| Some(f.into()))
}

/// Each point the mean of the four under it, in a page given as the draw's first, of its pictures.
const HALVE: &str = "
@group(0) @binding(0) var lies: texture_2d_array<f32>;
@group(0) @binding(1) var stands: texture_2d_array<f32>;
@group(0) @binding(2) var woods: texture_2d_array<f32>;
struct Corner { @builtin(position) at: vec4f, @location(0) @interpolate(flat) page: u32 }
struct All { @location(0) lies: vec4f, @location(1) stands: vec4f, @location(2) woods: vec4f }
@vertex
fn corners(@builtin(vertex_index) k: u32, @builtin(instance_index) page: u32) -> Corner {
  return Corner(vec4f(f32(k / 2u) * 4.0 - 1.0, f32(k % 2u) * 4.0 - 1.0, 0.0, 1.0), page);
}
fn mean(t: texture_2d_array<f32>, p: vec2i, l: i32) -> vec4f {
  return 0.25 * (textureLoad(t, p, l, 0) + textureLoad(t, p + vec2i(1, 0), l, 0) + textureLoad(t, p + vec2i(0, 1), l, 0) + textureLoad(t, p + vec2i(1, 1), l, 0));
}
@fragment
fn pixels(c: Corner) -> All {
  let p: vec2i = 2 * vec2i(floor(c.at.xy));
  let l: i32 = i32(c.page);
  return All(mean(lies, p, l), mean(stands, p, l), mean(woods, p, l));
}
";

/// How long its bakes took on the card, ms: the last beat's that was timed, the most a beat, all of them; in how many beats timed. And the land's own
/// work before them in those beats (`Scene::land`, from `Scene::afar_before`): the most, all of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Took {
    pub last: f64,
    pub most: f64,
    pub all: f64,
    pub beats: usize,
    pub land_most: f64,
    pub land_all: f64,
}

/// Its bakes timed on the card, a beat's at a time: a mark before the land's own work of the beat, one before them and one after, read once they are
/// done (its answer asked for once they are sent, the beat after: 1 sent, 2 asked, 3 come).
struct Timer {
    set: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    read: wgpu::Buffer,
    period: f64,
    state: Arc<AtomicU8>,
    took: Took,
    /// What the beat timed baked: its rows by level, the pages halved, those laid in.
    what: ([u32; PAGED], usize, usize),
    /// Whether this beat's first mark is written.
    armed: bool,
}

/// So many squares put on the card a beat while no page waits for them (some 430 kB each): a moon's, held since it was first seen, all 128 at once as
/// its pages came, were a frame of 126 ms.
const FED: usize = 4;

pub struct Afar {
    kept: [wgpu::Texture; KEPT],
    /// A page as it is baked, before it is put in its place: the pictures the land is read from are bound while it is, its pages with them.
    baking: [wgpu::Texture; KEPT],
    /// The frames the beat's pages are baked by, each its own piece's (`Leaf::node`), its lattices with it.
    frames: Vec<(wgpu::Buffer, wgpu::Buffer)>,
    lattices: Lattices,
    /// The map's squares its pages are baked from (`Squares::baked`), in the place of the land's own.
    squares: OnCard,
    /// Where each page baked this beat is (`dr.u_see`).
    places: wgpu::Buffer,
    bound: Option<Bound>,
    halve: wgpu::RenderPipeline,
    /// By size, from the second: the size before it, of all its pages.
    halving: Vec<wgpu::BindGroup>,
    /// The pages a beat laid finer ones in, whose half sizes it makes again: kept from beat to beat.
    again: Vec<u16>,
    /// Whether all the squares its world holds for it are on the card: no page is baked till then (`Scene::afar_able`).
    fed: bool,
    timer: Option<RefCell<Timer>>,
}

/// What its bakes read of the scene that draws its land: the beat's frames, its land's pictures and lists (its pages' own squares with them), the bake's
/// own. Made again whenever the scene's are (`Scene::regroup`), or what it had let go of would be kept by them.
struct Bound {
    frames: Vec<wgpu::BindGroup>,
    land: wgpu::BindGroup,
    own: (wgpu::BindGroup, bool),
}

/// What a page is baked with.
pub struct By<'a> {
    pub queue: &'a crate::writes::Queue,
    pub programs: &'a Programs,
    pub groups: &'a Groups,
    pub data: &'a Data,
}

impl Afar {
    /// Its pages (some 134 MB) and the squares they are baked from (some 54), of no scene yet: made on any thread (22 ms and more in a frame), then put
    /// in a scene's place (`Scene::afar_given`).
    pub fn made(device: &wgpu::Device, queue: &crate::writes::Queue) -> Afar {
        Afar::made_so(device, queue, |_| {})
    }
    /// The same, `blanks` done to each picture of its pages as it is made.
    fn made_so(device: &wgpu::Device, queue: &crate::writes::Queue, blanks: impl Fn(&wgpu::Texture)) -> Afar {
        use wgpu::TextureUsages as U;
        let made = |label: &str, layers: usize, sizes: u32, format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: layers as u32 },
                mip_level_count: sizes,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let kept = std::array::from_fn(|k| {
            let t = made(NAMES[k], PAGES, SIZES, BAKED[k], U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC | U::COPY_DST);
            blanks(&t);
            t
        });
        let baking = std::array::from_fn(|k| made("a page baked", 1, 1, BAKED[k], U::RENDER_ATTACHMENT | U::COPY_SRC));
        let buffer =
            |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let places = buffer("where pages are baked", MOST as u64 * BLOCK, wgpu::BufferUsages::UNIFORM);
        let frames = (0..MOST)
            .map(|_| {
                let f = buffer("a page's frame", size_of::<Frame>() as u64, wgpu::BufferUsages::UNIFORM);
                let l = buffer("a page's lattices", size_of::<Lattices>() as u64, wgpu::BufferUsages::UNIFORM);
                (f, l)
            })
            .collect();
        let squares = OnCard::new(device);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("a page halved"), source: wgpu::ShaderSource::Wgsl(HALVE.into()) });
        let halve = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("a page halved"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("pixels"), compilation_options: Default::default(), targets: &targets() }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let halving = (1..SIZES)
            .map(|size| {
                let before = |t: &wgpu::Texture| {
                    t.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(wgpu::TextureViewDimension::D2Array),
                        base_mip_level: size - 1,
                        mip_level_count: Some(1),
                        ..Default::default()
                    })
                };
                let before: [_; KEPT] = kept.each_ref().map(before);
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("a page halved"),
                    layout: &halve.get_bind_group_layout(0),
                    entries: &std::array::from_fn::<_, KEPT, _>(|k| wgpu::BindGroupEntry { binding: k as u32, resource: wgpu::BindingResource::TextureView(&before[k]) }),
                })
            })
            .collect();
        let timer = device.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| {
            let buffer = |label, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: 24, usage, mapped_at_creation: false });
            RefCell::new(Timer {
                set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("pages baked, timed"), ty: wgpu::QueryType::Timestamp, count: 3 }),
                resolved: buffer("pages baked, timed", wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
                read: buffer("pages baked, timed: read", wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
                period: f64::from(queue.get_timestamp_period()),
                state: Arc::default(),
                took: Took::default(),
                what: ([0; PAGED], 0, 0),
                armed: false,
            })
        });
        Afar { kept, baking, frames, lattices: Lattices::zeroed(), squares, places, bound: None, halve, halving, again: Vec::with_capacity(64), fed: false, timer }
    }
    /// The same, its pages blanked too, on a job's thread; `between`: the frame's turn at the card (`blank.rs`).
    pub fn made_blank(device: &wgpu::Device, queue: &crate::writes::Queue, between: fn()) -> Afar {
        Afar::made_so(device, queue, |t| crate::blank::blank(device, queue, &[t], || { between(); true }))
    }
    /// Its pages put where a scene's shaders read them.
    fn put(&self, data: &mut Data) {
        let all = wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() };
        for (name, t) in NAMES.iter().zip(&self.kept) {
            data.pictures.insert((*name).into(), t.create_view(&all));
        }
    }
    /// What its bakes read, of this scene from now on.
    pub(crate) fn bind(&mut self, device: &wgpu::Device, programs: &Programs, data: &Data, (pictures, draws): (&Pictures, &wgpu::Buffer)) -> Result<(), String> {
        let of = Source { data, pictures: Some(pictures), draws: Some(draws), own: None, numbers: &[], but: &[] };
        let frame = |(f, l): &(wgpu::Buffer, wgpu::Buffer)| Source { own: Some([f, l]), ..of }.group(device, "a page's frame", &programs.shared[0], made::SHARED[0]);
        let tiles = self.squares.view();
        let (layout, binds) = (programs.own.get("baked").ok_or("no baked")?, programs.binds.get("baked").ok_or("no baked")?);
        self.bound = Some(Bound {
            frames: self.frames.iter().map(frame).collect::<Result<_, _>>()?,
            land: Source { numbers: &[("u_where", &self.squares.places_there)], but: &[("u_tiles", &tiles)], ..of }.group(
                device,
                "a page's land",
                &programs.shared[1],
                made::SHARED[1],
            )?,
            own: (Source { draws: Some(&self.places), ..of }.group(device, "a page baked", layout, binds)?, binds.iter().any(|b| b.what == crate::bound::What::Draw)),
        });
        Ok(())
    }

    /// How long its bakes took on the card, if it tells.
    pub fn took(&self) -> Option<Took> {
        Some(self.timer.as_ref()?.borrow().took)
    }

    /// The beat's first mark, before the land's own work, if its bakes may be timed.
    pub fn before(&self, encoder: &mut wgpu::CommandEncoder) {
        let Some(t) = &self.timer else { return };
        let free = t.borrow().state.load(Ordering::Acquire) == 0;
        t.borrow_mut().armed = free;
        if free {
            self.mark(encoder, 2);
        }
    }

    /// A mark of the card's time, before its bakes (0), after (1) or before the land's own work (2): an empty pass that writes it as it begins.
    fn mark(&self, encoder: &mut wgpu::CommandEncoder, k: u32) {
        let Some(t) = &self.timer else { return };
        let t = t.borrow();
        let writes = wgpu::ComputePassTimestampWrites { query_set: &t.set, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: None };
        drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("pages baked, timed"), timestamp_writes: Some(writes) }));
    }

    /// The beat's timing: the last one's answer asked for or read; whether this one's bakes may be timed.
    fn timing(&self) -> bool {
        let Some(t) = &self.timer else { return false };
        let mut t = t.borrow_mut();
        match t.state.load(Ordering::Acquire) {
            0 => true,
            1 => {
                t.state.store(2, Ordering::Release);
                let state = t.state.clone();
                t.read.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { 3 } else { 4 }, Ordering::Release));
                false
            }
            3 => {
                let marks: [u64; 3] = match t.read.slice(..).get_mapped_range() {
                    Ok(data) => bytemuck::pod_read_unaligned(&data[..24]),
                    Err(_) => [0; 3],
                };
                t.read.unmap();
                let ms = marks[1].saturating_sub(marks[0]) as f64 * t.period / 1e6;
                let land = marks[0].saturating_sub(marks[2]) as f64 * t.period / 1e6;
                let took = &mut t.took;
                (took.last, took.most, took.all, took.beats) = (ms, took.most.max(ms), took.all + ms, took.beats + 1);
                (took.land_most, took.land_all) = (took.land_most.max(land), took.land_all + land);
                // (A beat that took long told, with what it baked: rows of each level, from the coarsest; pages halved; laid in.)
                if ms > LONG {
                    let (rows, halved, laid) = t.what;
                    eprintln!(
                        "the land baked for afar: a beat's bakes took {ms:.1} ms on the card (the land's own work before them {land:.1}): rows {rows:?} by level, {halved} pages halved, {laid} laid in"
                    );
                }
                t.state.store(0, Ordering::Release);
                true
            }
            4 => {
                t.state.store(0, Ordering::Release);
                true
            }
            _ => false,
        }
    }

    /// A beat's: its pages baked, then halved; the finer laid into the coarser, those halved again; its table told. False: its program is not there yet.
    pub fn beat(&mut self, by: &By<'_>, encoder: &mut wgpu::CommandEncoder, frame: &Frame, (told, place, squares): (&Told, &Placed, &Squares)) -> bool {
        tell(by.queue, by.data, told);
        self.fed = self.squares.hold(by.queue, squares.baked_held(), if told.bakes.is_empty() { FED } else { usize::MAX });
        // (Nor left at the finer to lay in with none to bake: those that had come in after the last bake never were, and their coarser page was in squares, some of the
        // finest map's land, some of its own; ticket 304.)
        if told.bakes.is_empty() && told.laid.is_empty() {
            return true;
        }
        let (Some(Made::Draws(baked)), Some(bound)) = (by.programs.get("baked", None), &self.bound) else { return false };
        let timed = self.timing() && self.timer.as_ref().is_some_and(|t| t.borrow().armed);
        if timed {
            self.mark(encoder, 0);
        }
        // (Each one's frame the moment's, but where its land is read from: its own piece's middle, its noises' and its look's lattices there; the map read as
        // its own level has it and those coarser, none finer: the whole of their squares there, each come in, however far the eye is (`mapAt` reads them
        // within some 0.55 of their reach of it, in radii).)
        for ((frame_there, lattices_there), b) in self.frames.iter().zip(&told.bakes) {
            let mut f = *frame;
            give(place, b.leaf.node(), &mut f, &mut self.lattices);
            let middle: [f64; 3] = [f.u_middle.x, f.u_middle.y, f.u_middle.z].map(f64::from);
            place.globe.look_from(&mut f, middle);
            let long = middle.iter().map(|v| v * v).sum::<f64>().sqrt();
            f.u_up = base::num::V3::from(middle.map(|v| (v / long) as f32));
            f.u_exact = base::num::V2::new(0, 0);
            let upto = |l: u32, v: f32| if l <= b.from { v } else { 0.0 };
            f.u_levelReach = base::num::V4::new(1000.0, upto(2, 1000.0), upto(3, 1000.0), upto(4, 1000.0));
            f.u_levelSeen = base::num::V4::new(1.0, upto(2, 1.0), upto(3, 1.0), upto(4, 1.0));
            f.u_fade = bytemuck::cast([1.0f32; 128]);
            by.queue.put(frame_there, 0, bytemuck::bytes_of(&f));
            by.queue.put(lattices_there, 0, bytemuck::bytes_of(&self.lattices));
        }
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let views = self.baking.each_ref().map(|t| t.create_view(&Default::default()));
        for (k, b) in told.bakes.iter().take(MOST).enumerate() {
            let l = b.leaf;
            let at = [f32::from(l.face), ACROSS[l.level as usize] as f32, f32::from(l.i), f32::from(l.j), READS[l.level as usize] as f32, b.from as f32];
            let mut block = [0f32; 16];
            block[..6].copy_from_slice(&at);
            by.queue.put(&self.places, k as u64 * BLOCK, bytemuck::bytes_of(&block));
            {
                let colours = views.each_ref().map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops }));
                let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a page baked"), color_attachments: &colours, ..Default::default() });
                p.set_pipeline(baked);
                // (Its rows this beat alone.)
                p.set_scissor_rect(0, b.rows[0], SIDE, b.rows[1] - b.rows[0]);
                p.set_bind_group(0, &bound.frames[k], &[]);
                p.set_bind_group(1, &bound.land, &[]);
                p.set_bind_group(2, &by.groups.shared[2], &[]);
                let at = [k as u32 * BLOCK as u32];
                p.set_bind_group(3, &bound.own.0, if bound.own.1 { &at[..] } else { &[] });
                p.draw(0..3, 0..1);
            }
            for t in 0..KEPT {
                let from = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: b.rows[0], z: 0 }, ..self.baking[t].as_image_copy() };
                let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: b.rows[0], z: u32::from(b.page) }, ..self.kept[t].as_image_copy() };
                encoder.copy_texture_to_texture(from, to, wgpu::Extent3d { width: SIDE, height: b.rows[1] - b.rows[0], depth_or_array_layers: 1 });
            }
        }
        for b in told.bakes.iter().take(MOST).filter(|b| b.whole) {
            self.halved(encoder, b.page);
        }
        // (The finer's half size as wide as its part of the coarser, in its place there.)
        for l in &told.laid {
            let side = SIDE / l.by;
            for t in 0..KEPT {
                let from = wgpu::TexelCopyTextureInfo { mip_level: l.by.ilog2(), origin: wgpu::Origin3d { x: 0, y: 0, z: u32::from(l.from) }, ..self.kept[t].as_image_copy() };
                let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: l.at[0] * side, y: l.at[1] * side, z: u32::from(l.to) }, ..self.kept[t].as_image_copy() };
                encoder.copy_texture_to_texture(from, to, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 });
            }
        }
        // (Each once; the list kept, no beat asks for memory.)
        let mut again = std::mem::take(&mut self.again);
        again.clear();
        again.extend(told.laid.iter().map(|l| l.to));
        again.sort_unstable();
        again.dedup();
        for page in &again {
            self.halved(encoder, *page);
        }
        self.again = again;
        if timed && let Some(t) = &self.timer {
            self.mark(encoder, 1);
            let mut rows = [0u32; PAGED];
            for b in told.bakes.iter().take(MOST) {
                rows[b.leaf.level as usize] += b.rows[1] - b.rows[0];
            }
            t.borrow_mut().what = (rows, told.bakes.iter().take(MOST).filter(|b| b.whole).count() + told.laid.len(), told.laid.len());
            let t = t.borrow();
            encoder.resolve_query_set(&t.set, 0..3, &t.resolved, 0);
            encoder.copy_buffer_to_buffer(&t.resolved, 0, &t.read, 0, 24);
            t.state.store(1, Ordering::Release);
        }
        true
    }
    /// A page's half sizes made again from its own.
    fn halved(&self, encoder: &mut wgpu::CommandEncoder, page: u16) {
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        for size in 1..SIZES {
            let into = |t: &wgpu::Texture| {
                t.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_mip_level: size,
                    mip_level_count: Some(1),
                    base_array_layer: u32::from(page),
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            };
            let views = self.kept.each_ref().map(into);
            let colours = views.each_ref().map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops }));
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a page halved"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(&self.halve);
            p.set_bind_group(0, &self.halving[size as usize - 1], &[]);
            p.draw(0..3, u32::from(page)..u32::from(page) + 1);
        }
    }
}

/// A point each for its pages and room for its table (nought), in the place of any there, till a world's are made (`Scene::afar`): what the
/// shaders bind is there from the first.
pub(crate) fn stand_ins(device: &wgpu::Device, data: &mut Data) {
    let bytes = 4 * world::pieces::afar::TABLE as u64;
    let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
    let table = device.create_buffer(&wgpu::BufferDescriptor { label: Some(TABLE), size: bytes, usage, mapped_at_creation: false });
    if data.buffers.insert(TABLE.into(), table).is_none() {
        data.bytes += bytes;
    }
    for (name, format) in NAMES.into_iter().zip(BAKED) {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(name),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let whole = wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() };
        data.pictures.insert(name.to_string(), t.create_view(&whole));
    }
}

impl crate::scene::Scene {
    /// Whether its land may be baked for afar: its land is made, the squares held for it are on the card, its program is there
    /// (`world::pieces::afar::Afar::able`).
    pub fn afar_able(&self) -> bool {
        self.whole.is_some() && self.ground.as_ref().is_some_and(|g| g.afar.as_ref().is_none_or(|a| a.fed)) && matches!(self.programs.get("baked", None), Some(Made::Draws(_)))
    }
    /// Whether its pages are there to be baked into.
    pub fn afar_there(&self) -> bool {
        self.ground.as_ref().is_some_and(|g| g.afar.is_some())
    }
    /// Its pages (`Afar::made`, or another scene's of this very world), in their place.
    pub fn afar_given(&mut self, device: &wgpu::Device, pages: Afar) -> Result<(), String> {
        let Some(g) = &mut self.ground else { return Ok(()) };
        pages.put(&mut self.data);
        g.afar = Some(pages);
        self.regroup(device)
    }
    /// The land baked for afar as its world tells it (`world::pieces::afar`), the moment's frame told (`told`): its pages made the first time one is
    /// baked (some 188 MB of the card's with the squares they are baked from, kept with its land's `Ground`), unless they were given (`afar_given`); this
    /// beat's baked and the finer laid into the coarser, its table told.
    pub fn afar(
        &mut self,
        device: &wgpu::Device,
        queue: &crate::writes::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &Frame,
        (told, place, squares): (&Told, &Placed, &Squares),
    ) -> Result<(), String> {
        if self.ground.is_none() || self.whole.is_none() {
            return Ok(());
        }
        if !self.afar_there() && !told.bakes.is_empty() {
            self.afar_given(device, Afar::made(device, queue))?;
        }
        let by = By { queue, programs: &self.programs, groups: &self.groups, data: &self.data };
        match self.ground.as_mut().and_then(|g| g.afar.as_mut()) {
            Some(a) => {
                a.beat(&by, encoder, frame, (told, place, squares));
            }
            // (None baked yet: its table told all the same, another world's or this one's.)
            None => tell(queue, &self.data, told),
        }
        Ok(())
    }
    /// The first mark of a beat's bakes timed, before the land's own work (`Scene::land`).
    pub fn afar_before(&self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(a) = self.ground.as_ref().and_then(|g| g.afar.as_ref()) {
            a.before(encoder);
        }
    }
    /// Its pages as the card has them (`Afar::NAMES`), at one of their half sizes, one after the other, four bytes a point: waited for, for tools, never a
    /// frame. None before one is baked.
    pub fn afar_read(&self, device: &wgpu::Device, queue: &crate::writes::Queue, size: u32) -> Option<[Vec<u8>; KEPT]> {
        let a = self.ground.as_ref()?.afar.as_ref()?;
        let [x, y, z] = a.kept.each_ref().map(|t| crate::pictures::read_layers_at(device, queue, t, (0, PAGES as u32), size).ok());
        Some([x?, y?, z?])
    }
    /// How long the land baked for afar took on the card so far, if it is there and the card tells.
    pub fn afar_took(&self) -> Option<Took> {
        self.ground.as_ref()?.afar.as_ref()?.took()
    }
}

/// Its table as it changed this beat: all of it (another world's may be there), or its rows that changed, and how far each page has come in while any
/// is coming.
pub fn tell(queue: &crate::writes::Queue, data: &Data, told: &Told) {
    let Some(b) = data.buffers.get(TABLE) else { return };
    if told.told {
        queue.put(b, 0, bytemuck::cast_slice(&told.table));
        return;
    }
    for &row in &told.rows {
        queue.put(b, 4 * row as u64, bytemuck::bytes_of(&told.table[row]));
    }
    if told.coming_in {
        let rows = fades();
        queue.put(b, 4 * rows.start as u64, bytemuck::cast_slice(&told.table[rows]));
    }
}
