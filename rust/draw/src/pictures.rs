use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::list::{FRAME, Pass, Res, life};

pub const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32FloatStencil8;
/// The water near the eye, from above (`waters.rs`).
pub const BEDS_AS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Uint;
pub const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Kinds of tiles, as the sorting numbers them: 1, far colours or sea in it; 2, a volcano's reach; 4, near land, with its ground's textures. Then open sea's;
/// 4 and 5 where none of it is at one's feet; 5 where a glacier's clear ice is near, seen into; 5 where a frozen lake may be.
pub const KINDS: u32 = 13;
/// How many numbers a tile of clear ice has for the cracks its pixels may see (`FOUND_`, ground/found.wgsl and pass/sort.wgsl).
const FOUND: u64 = 32;
/// Their lists: one a kind, then the tiles that may hold a wall of rock, whatever their kind (`pass/walls.wgsl`).
pub const LISTS: u32 = KINDS + 1;

/// How large a frame is: what its passes are drawn at, and the window its edges' smoothing brings that up to (`smoothing.wgsl`, `brought_`). As large, but
/// where the Graphics settings hold the first to so many points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub drawn: [u32; 2],
    pub window: [u32; 2],
}
impl Size {
    /// A window's, its frame drawn at so many points at the most: none, all of them.
    pub fn of(window: [u32; 2], most: Option<u32>) -> Size {
        let all = f64::from(window[0]) * f64::from(window[1]);
        let by = most.map_or(1.0, |m| (f64::from(m.max(1)) / all.max(1.0)).sqrt());
        // (Hardly fewer is not worth its while.)
        let drawn = if by < 0.94 { window.map(|v| ((f64::from(v) * by).round() as u32).max(1)) } else { window };
        Size { drawn, window }
    }
    /// One's drawn beside another: as large as that one is drawn, whose pictures it shares.
    pub fn beside(window: [u32; 2], by: Option<Size>) -> Size {
        by.filter(|s| s.window == window).unwrap_or(Size::of(window, None))
    }
    pub fn smaller(&self) -> bool {
        self.drawn != self.window
    }
    /// How many of the window's points one drawn is brought to.
    pub fn points(&self) -> f32 {
        let all = |s: [u32; 2]| s[0] as f32 * s[1] as f32;
        all(self.window) / all(self.drawn).max(1.0)
    }
    fn each(&self, r: Res) -> [u32; 2] {
        if wide(r) { self.window } else { self.drawn }
    }
}
/// Whether a picture is as large as the window, however small the frame is drawn: what is made of it smoothed.
fn wide(r: Res) -> bool {
    matches!(r, Res::Smoothed | Res::History | Res::Shafts | Res::View | Res::Near)
}

/// What a thing made in a frame is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub format: wgpu::TextureFormat,
    pub layers: u32,
    pub samples: u32,
    pub each: u32,
    pub usage: wgpu::TextureUsages,
    /// Its size, the frame's (or the window's: `wide`) halved so many times.
    pub halved: u32,
}

pub fn made(r: Res) -> Option<Made> {
    use wgpu::{TextureFormat as F, TextureUsages as U};
    let one = |format, each| Made { format, layers: 1, samples: 1, each, usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING, halved: 0 };
    Some(match r {
        Res::Packed => Made { layers: 4, ..one(F::Rgba32Uint, 16) },
        Res::Normal => one(F::Rg32Uint, 8),
        Res::Walls | Res::WallsWere => Made { layers: 3, ..one(COLOUR, 4) },
        Res::Depth | Res::Near => one(DEEP, 8),
        // (No marks in it: `frame.rs` `marks_ops`.)
        Res::Topped => one(F::Depth32Float, 4),
        // (Light, in floats. Read back by a test.)
        Res::Colour => Made { usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC, ..one(F::Rgba16Float, 8) },
        // (Alike, so that they share their memory: the one is done with before the other is begun.)
        Res::Smoothed | Res::Behind => Made { usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_DST, ..one(F::Rgba16Float, 8) },
        // (Handed from one scene to the next at a switch: `Scene::take_over`.)
        Res::History => Made { usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST, ..one(F::Rgba16Float, 8) },
        Res::Shafts => Made { halved: 2, ..one(F::R8Unorm, 1) },
        Res::Marched => Made { halved: 2, ..one(F::Rgba16Float, 8) },
        Res::MarchedFar => Made { halved: 2, ..one(F::Rg16Float, 4) },
        Res::CloudsNow => Made { halved: 1, usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC, ..one(F::Rgba16Float, 8) },
        Res::CloudsNowFar => Made { halved: 1, ..one(F::Rg16Float, 4) },
        Res::CloudsWere => Made { halved: 1, usage: U::TEXTURE_BINDING | U::COPY_DST, ..one(F::Rgba16Float, 8) },
        Res::Cast => Made { halved: 1, ..one(F::Rgba16Float, 8) },
        Res::View => Made { usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC, ..one(COLOUR, 4) },
        _ => return None,
    })
}

const PICTURES: [Res; 16] = [Res::Marched, Res::MarchedFar, Res::CloudsNow, Res::CloudsNowFar, Res::CloudsWere, Res::Packed, Res::Normal, Res::Depth, Res::Topped, Res::Colour, Res::View, Res::Smoothed, Res::Behind, Res::History, Res::Shafts, Res::Cast];
/// What a scene drawn only to be laid into another's has none of (`Scene::beside_only`): its smoothing over frames and what it keeps of them, its
/// sun's rays, its water near the eye.
pub const NOT_BESIDE: [Res; 5] = [Res::Topped, Res::Smoothed, Res::Behind, Res::History, Res::Shafts];

/// And what it has a point of, only there to be bound: the clouds near, never marched there.
const POINT_BESIDE: [Res; 5] = [Res::Marched, Res::MarchedFar, Res::CloudsNow, Res::CloudsNowFar, Res::CloudsWere];
/// What is kept from frame to frame, and shares its memory with nothing.
const KEPT: [Res; 2] = [Res::History, Res::CloudsWere];

/// What scenes drawn one after the other in a frame have one of between them: each begins it anew in its own frame, and nobody reads it after that (what a
/// scene drawn beside is laid in by is its colour and its depth, `Scene::as_drawn`). Some 280 MB of the card's a world beside at 2560 x 1440, 120 at 1600 x 900.
/// (The view, a scene beside draws nothing in: it is only there to be bound.)
pub const SHARED: [Res; 3] = [Res::Packed, Res::Normal, Res::View];

/// Those of one scene's, and its lists of tiles, begun anew each frame too: for another's to be made with, on any thread.
#[derive(Clone)]
pub struct Common {
    pub(crate) size: Size,
    pictures: Vec<(Res, wgpu::Texture)>,
    fresh: wgpu::Buffer,
    lists: HashMap<Res, wgpu::Buffer>,
}

/// Which memory each thing lies in: two that are never in use at once, and alike, share one; `smaller`: the frame is drawn at fewer points than the window has.
pub fn places(list: &[Pass], smaller: bool) -> Vec<(Res, usize)> {
    let mut out: Vec<(Res, usize)> = Vec::new();
    let mut taken: Vec<Vec<Res>> = Vec::new();
    for r in PICTURES {
        let Some((from, to)) = life(list, r) else { continue };
        let apart = |o: &Res| !KEPT.contains(&r) && !KEPT.contains(o) && life(list, *o).is_none_or(|(a, b)| b < from || to < a);
        let free = taken.iter().position(|all| all.iter().all(|o| made(*o) == made(r) && (!smaller || wide(*o) == wide(r)) && apart(o)));
        let k = free.unwrap_or(taken.len());
        if k == taken.len() {
            taken.push(Vec::new());
        }
        taken[k].push(r);
        out.push((r, k));
    }
    out
}

/// The frame's own pictures and lists, for a window so large.
pub struct Pictures {
    /// What the frame is drawn at; and the window.
    pub size: [u32; 2],
    pub window: [u32; 2],
    views: HashMap<Res, wgpu::TextureView>,
    pub layers: [wgpu::TextureView; 4],
    /// The paint of the walls of rock, twice, which take turns (`Groups::turned`): each whole and by its layers. A point of nothing for one drawn beside, whose walls are painted as they are lit.
    pub walls: [(wgpu::TextureView, [wgpu::TextureView; 3]); 2],
    pub deep: wgpu::TextureView,
    pub marks: wgpu::TextureView,
    pub view: wgpu::Texture,
    pub lists: HashMap<Res, wgpu::Buffer>,
    /// How each kind's squares are drawn, before they are counted.
    pub fresh: wgpu::Buffer,
    pub bytes: u64,
}

impl Pictures {
    /// `lean`: none of `NOT_BESIDE`; `rock_kept`: with those of the walls of rock (`Trust::rock_anew`); `by`: what another scene drawn in the same frames has in common with it (`common`), if it is as large.
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, size: Size, (lean, rock_kept): (bool, bool), by: Option<&Common>) -> Option<Pictures> {
        let by = by.filter(|b| b.size == size);
        let [width, height] = size.drawn;
        let mut all: Vec<(usize, wgpu::Texture)> = Vec::new();
        let mut bytes = 0;
        let mut placed = places(FRAME, size.smaller());
        if lean {
            placed.retain(|(r, _)| !NOT_BESIDE.contains(r));
        }
        for (r, k) in &placed {
            if all.iter().any(|(j, _)| j == k) {
                continue;
            }
            if let Some((_, theirs)) = by.and_then(|b| b.pictures.iter().find(|p| p.0 == *r)) {
                all.push((*k, theirs.clone()));
                continue;
            }
            let m = made(*r)?;
            let [width, height] = if lean && POINT_BESIDE.contains(r) { [1, 1] } else { size.each(*r).map(|s| s.div_ceil(1 << m.halved)) };
            bytes += u64::from(width) * u64::from(height) * u64::from(m.layers * m.samples * m.each);
            all.push((*k, device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&format!("{r:?}")),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: m.layers },
                mip_level_count: 1,
                sample_count: m.samples,
                dimension: wgpu::TextureDimension::D2,
                format: m.format,
                usage: m.usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })));
        }
        let walls = Pictures::walls(device, if lean || !rock_kept { [1, 1] } else { size.drawn })?;
        bytes += walls.iter().map(|(w, _)| w.texture().size()).map(|s| 4 * u64::from(s.width) * u64::from(s.height) * u64::from(s.depth_or_array_layers)).sum::<u64>();
        let of = |r: Res| placed.iter().find(|(o, _)| *o == r).and_then(|(_, k)| all.iter().find(|(j, _)| j == k)).map(|(_, t)| t);
        let layer = |g: &wgpu::Texture, k: u32| {
            g.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: k, array_layer_count: Some(1), ..Default::default() })
        };
        let part = |t: &wgpu::Texture, aspect| t.create_view(&wgpu::TextureViewDescriptor { aspect, ..Default::default() });
        let (packed, depth) = (of(Res::Packed)?, of(Res::Depth)?);
        // (The depth at the window's size: that itself where it is as large.)
        let near = if size.smaller() && !lean {
            let ([width, height], m) = (size.window, made(Res::Near)?);
            bytes += u64::from(m.each) * u64::from(width) * u64::from(height);
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Near"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: m.format,
                usage: m.usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            t.create_view(&Default::default())
        } else {
            depth.create_view(&Default::default())
        };
        let tiles = u64::from(width.div_ceil(8)) * u64::from(height.div_ceil(8));
        let list = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        use wgpu::BufferUsages as U;
        // (The lists the tiles are sorted into: begun anew each frame too.)
        let (fresh, lists) = by.map(|b| (b.fresh.clone(), b.lists.clone())).unwrap_or_else(|| {
            let fresh = list("the squares, none yet", 16 * u64::from(LISTS), U::COPY_SRC | U::COPY_DST);
            queue.put(&fresh, 0, base::bytemuck::bytes_of(&[[4u32, 0, 0, 0]; LISTS as usize]));
            bytes += (36 + 4 * FOUND) * tiles;
            (fresh, HashMap::from([
                (Res::Tiles, list("the tiles", 8 * tiles * u64::from(LISTS), U::STORAGE)),
                (Res::Burning, list("each tile's volcanoes, its ice's cracks", 4 * (1 + FOUND) * tiles, U::STORAGE)),
                (Res::Drawn, list("how the squares are drawn", 16 * u64::from(LISTS), U::STORAGE | U::INDIRECT | U::COPY_DST)),
            ]))
        });
        Some(Pictures {
            size: size.drawn,
            window: size.window,
            layers: core::array::from_fn(|k| layer(packed, k as u32)),
            deep: part(depth, wgpu::TextureAspect::DepthOnly),
            marks: part(depth, wgpu::TextureAspect::StencilOnly),
            views: PICTURES
                .into_iter()
                .filter_map(|r| Some((r, of(r)?.create_view(&Default::default()))))
                .chain([(Res::Walls, walls[0].0.clone()), (Res::WallsWere, walls[1].0.clone()), (Res::Near, near)])
                .collect(),
            walls,
            view: of(Res::View)?.clone(),
            lists,
            fresh,
            bytes,
        })
    }

    fn walls(device: &wgpu::Device, [width, height]: [u32; 2]) -> Option<[(wgpu::TextureView, [wgpu::TextureView; 3]); 2]> {
        let m = made(Res::Walls)?;
        let one = |label| {
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: m.layers },
                mip_level_count: 1,
                sample_count: m.samples,
                dimension: wgpu::TextureDimension::D2,
                format: m.format,
                usage: m.usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let layer = |k| t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: k, array_layer_count: Some(1), ..Default::default() });
            (t.create_view(&Default::default()), [0, 1, 2].map(layer))
        };
        Some([one("the walls' paint"), one("the walls' paint, the other")])
    }

    pub fn sizes(&self) -> Size {
        Size { drawn: self.size, window: self.window }
    }
    /// What another scene drawn in the same frames has in common with it.
    pub fn common(&self) -> Common {
        let pictures = SHARED.into_iter().filter_map(|r| Some((r, self.view(r)?.texture().clone()))).collect();
        Common { size: self.sizes(), pictures, fresh: self.fresh.clone(), lists: self.lists.clone() }
    }
    pub fn view(&self, r: Res) -> Option<&wgpu::TextureView> {
        self.views.get(&r)
    }
}

/// A picture read back, waited for: for tools and tests, never a frame.
pub fn read(device: &wgpu::Device, queue: &crate::writes::Queue, picture: &wgpu::Texture) -> Result<Vec<u8>, String> {
    read_layer(device, queue, picture, 0)
}
/// The same of one layer of several.
pub fn read_layer(device: &wgpu::Device, queue: &crate::writes::Queue, picture: &wgpu::Texture, layer: u32) -> Result<Vec<u8>, String> {
    read_layer_at(device, queue, picture, layer, 0)
}
/// The same of one of its smaller sizes.
pub fn read_layer_at(device: &wgpu::Device, queue: &crate::writes::Queue, picture: &wgpu::Texture, layer: u32, size: u32) -> Result<Vec<u8>, String> {
    read_layers_at(device, queue, picture, (layer, 1), size)
}
/// The same of several of its layers, one after the other: from the first, how many.
pub fn read_layers_at(device: &wgpu::Device, queue: &crate::writes::Queue, picture: &wgpu::Texture, layers: (u32, u32), size: u32) -> Result<Vec<u8>, String> {
    let asked = ask_layers_at(device, queue, picture, layers, size);
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    asked.read().unwrap_or(Err("not given back".into()))
}

/// Layers of a picture asked back of the card, not waited for: a page cannot wait, its browser gives them back between two frames.
pub struct Asked {
    buffer: wgpu::Buffer,
    /// A row's bytes, those of its pixels alone.
    row: [usize; 2],
    /// 0, still waited for; 1, there; 2, never to come.
    came: Arc<AtomicU8>,
}
impl Asked {
    /// Whether they are there, or never will be: to be read now, on any thread that has the card.
    pub fn there(&self) -> bool {
        self.came.load(Ordering::Acquire) != 0
    }
    /// Its pixels once there; none, still waited for.
    pub fn read(&self) -> Option<Result<Vec<u8>, String>> {
        match self.came.load(Ordering::Acquire) {
            0 => None,
            1 => Some(match self.buffer.slice(..).get_mapped_range() {
                Ok(data) => Ok(data.chunks_exact(self.row[0]).flat_map(|r| &r[..self.row[1]]).copied().collect()),
                Err(e) => Err(e.to_string()),
            }),
            _ => Some(Err("the card gave nothing back".into())),
        }
    }
}
/// A picture made and what it holds laid in, size after size, each layer after layer (or, of a block, slice after slice). By a buffer of its own, not the
/// queue's `write_texture`: that one keeps every other thread from the queue while it copies, and what a job laid so held the frame up for 14 ms
/// (2026-12-25).
pub fn laid(device: &wgpu::Device, queue: &crate::writes::Queue, d: &wgpu::TextureDescriptor<'_>, bytes: &[u8]) -> wgpu::Texture {
    use wgpu::util::DeviceExt;
    let t = device.create_texture(&wgpu::TextureDescriptor { usage: d.usage | wgpu::TextureUsages::COPY_DST, ..d.clone() });
    let each = d.format.block_copy_size(None).unwrap_or(4);
    let (mut held, mut rest, mut parts) = (Vec::with_capacity(bytes.len() * 2), bytes, Vec::new());
    for level in 0..d.mip_level_count {
        let size = d.size.mip_level_size(level, d.dimension);
        let (wide, row) = ((size.width * each) as usize, (size.width * each).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
        // (Each size where Direct3D takes it from: elsewhere wgpu makes a buffer of its own for the copy.)
        held.resize(held.len().next_multiple_of(512), 0);
        let from = held.len();
        parts.push((level, size, from as u64, row));
        for k in 1..=(size.height * size.depth_or_array_layers) as usize {
            let (own, after) = rest.split_at(wide.min(rest.len()));
            held.extend_from_slice(own);
            held.resize(from + k * row as usize, 0);
            rest = after;
        }
    }
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("a picture laid"), contents: &held, usage: wgpu::BufferUsages::COPY_SRC });
    let mut encoder = device.create_command_encoder(&Default::default());
    for (level, size, offset, row) in parts {
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset, bytes_per_row: Some(row), rows_per_image: Some(size.height) } },
            wgpu::TexelCopyTextureInfo { mip_level: level, ..t.as_image_copy() },
            size,
        );
    }
    queue.send(encoder.finish());
    t
}
/// Several of a picture's layers asked back at one of its sizes: from the first, how many.
pub fn ask_layers_at(device: &wgpu::Device, queue: &crate::writes::Queue, picture: &wgpu::Texture, layers: (u32, u32), size: u32) -> Asked {
    let mut encoder = device.create_command_encoder(&Default::default());
    let (asked, map) = asked_in(device, &mut encoder, picture, layers, size);
    queue.send(encoder.finish());
    map();
    asked
}
/// One layer of each of these pictures at one of its sizes, asked back with the frame's own orders (`Queue::later_then`): not to be waited for before it is sent.
pub fn ask_with_the_frame<'a>(device: &wgpu::Device, queue: &crate::writes::Queue, of: impl Iterator<Item = (&'a wgpu::Texture, u32)>, size: u32) -> Vec<Asked> {
    let mut encoder = device.create_command_encoder(&Default::default());
    let (asked, maps): (Vec<_>, Vec<_>) = of.map(|(picture, layer)| asked_in(device, &mut encoder, picture, (layer, 1), size)).unzip();
    queue.later_then(encoder.finish(), Some(Box::new(move || maps.into_iter().for_each(|m| m()))));
    asked
}
/// They copied, in these orders; and what asks to read them, once those are sent.
fn asked_in(device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, picture: &wgpu::Texture, (layer, many): (u32, u32), size: u32) -> (Asked, impl FnOnce() + use<>) {
    let (w, h) = ((picture.width() >> size).max(1), (picture.height() >> size).max(1));
    let each = picture.format().block_copy_size(None).unwrap_or(4);
    let row = (w * each).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
    let bytes = u64::from(row) * u64::from(h) * u64::from(many);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("picture"), size: bytes, usage, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { mip_level: size, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..picture.as_image_copy() },
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: many },
    );
    let came = Arc::new(AtomicU8::new(0));
    let (to, of) = (came.clone(), buffer.clone());
    let map = move || of.slice(..).map_async(wgpu::MapMode::Read, move |r| to.store(if r.is_ok() { 1 } else { 2 }, Ordering::Release));
    (Asked { buffer, row: [row as usize, (w * each) as usize], came }, map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_scenes_share_is_begun_anew_and_lies_apart_from_what_is_laid_in() {
        let placed = places(FRAME, false);
        let of = |r: Res| placed.iter().find(|p| p.0 == r).expect("placed").1;
        for r in SHARED {
            let new = FRAME.iter().find(|p| p.writes().any(|o| o == r)).expect("made");
            assert!(matches!(new.into, crate::list::Into::Colours { colours, .. } if colours.contains(&(r, true))), "{r:?} is gone on with");
            assert!([Res::Colour, Res::Depth, Res::Smoothed, Res::History].iter().all(|o| of(*o) != of(r)), "{r:?} lies with what is kept");
        }
    }
    #[test]
    fn what_is_never_in_use_at_once_shares_its_memory() {
        for smaller in [false, true] {
            let placed = places(FRAME, smaller);
            for (a, i) in &placed {
                for (b, j) in placed.iter().filter(|(b, _)| b != a) {
                    let (x, y) = (life(FRAME, *a).expect("used"), life(FRAME, *b).expect("used"));
                    assert!(i != j || x.1 < y.0 || y.1 < x.0, "{a:?} and {b:?} are in one place at once");
                    assert!(i != j || !smaller || wide(*a) == wide(*b), "{a:?} and {b:?} are not as large");
                }
            }
        }
    }
    /// A frame held to so many points has no more, of the window's shape; one in a window of no more is drawn at the window's own.
    #[test]
    fn a_frame_is_held_to_so_many_points() {
        let full_hd = Some(1920 * 1080);
        assert_eq!(Size::of([3840, 2160], full_hd), Size { drawn: [1920, 1080], window: [3840, 2160] });
        assert_eq!(Size::of([3840, 2160], full_hd).points(), 4.0);
        assert_eq!(Size::of([3440, 1440], full_hd).drawn, [2226, 932]);
        for (window, most) in [([1600, 900], full_hd), ([1920, 1080], full_hd), ([1920, 1200], full_hd), ([3840, 2160], None)] {
            assert!(!Size::of(window, most).smaller(), "{window:?}");
        }
    }
}
