//! The tunnel of a trip through the gate, on the card: today's seven programs (`lib/wormhole/glWormhole.ts`, translated), drawn as today's are,
//! the wall's light into a picture of its own with its smaller sizes, then the whole over the view's picture, in the place of the world's frame.
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::groups::Source;
use crate::list::Res;
use crate::pictures::COLOUR;
use crate::programs::Made;

/// Its block and its pictures, as the shaders name them: the way's rings, its wall's clouds, the wall as drawn, the last view of the world left,
/// and what a smaller size is made from.
pub const BLOCK: &str = "trp";
pub const WAYS: &str = "u_ways";
pub const CLOUDS: &str = "u_clouds";
pub const WALL: &str = "u_wall";
pub const WAS: &str = "u_was";
pub const FROM: &str = "u_halved";
pub const WHITE: &str = "whitened";
/// The wall's light: more than a byte a colour, for what is far brighter than white.
pub const LIT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const OVER: wgpu::BlendComponent = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
const ADDED: wgpu::BlendComponent = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
/// What its programs draw into, by their names (none: another's): the wall's light or the view's picture; over what is there, added to it, or
/// in its place.
pub(crate) fn targets(base: &str) -> Option<Vec<Option<wgpu::ColorTargetState>>> {
    let (format, blend) = match base {
        "tripTube" => (LIT, Some(OVER)),
        "tripSlit" | "tripLight" | "tripStreak" => (LIT, Some(ADDED)),
        "tripHalf" => (LIT, None),
        "tripShown" | "tripHalfSeen" => (COLOUR, None),
        "tripStar" | "tripSlitOver" | "tripStreakOver" => (COLOUR, Some(ADDED)),
        "tripLines" | "tripWhite" => (COLOUR, Some(OVER)),
        _ => return None,
    };
    Some(vec![Some(wgpu::ColorTargetState { format, blend: blend.map(|c| wgpu::BlendState { color: c, alpha: c }), write_mask: wgpu::ColorWrites::ALL })])
}
/// Which of them are drawn as strips of four corners.
pub(crate) fn strip(base: &str) -> bool {
    matches!(base, "tripSlit" | "tripSlitOver" | "tripStreak" | "tripStreakOver" | "tripStar")
}

/// A uniform's numbers written where the block has them, by today's name (two of them under names of their own here).
pub fn put(block: &mut made::Trip, name: &str, v: &[f32]) {
    let name = match name {
        "u_drawn" => "u_drawnFor",
        "u_picture" => "u_pictured",
        n => n,
    };
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Trip::PARTS, name, v, false);
}

/// Where a draw goes: the wall's light, or the view's picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Onto {
    Wall,
    View,
}
/// What is drawn: the tube's mesh, a strip of four corners so many times, or one triangle over the whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Tube,
    Strips(u32),
    Whole,
}

/// A picture with its smaller sizes: it, each size's own view, all of them as one.
struct Sized {
    picture: wgpu::Texture,
    sizes: Vec<wgpu::TextureView>,
}
fn sized(device: &wgpu::Device, label: &str, format: wgpu::TextureFormat, [w, h]: [u32; 2]) -> Sized {
    let levels = 32 - w.max(h).max(1).leading_zeros();
    let picture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let sizes = (0..levels).map(|k| picture.create_view(&wgpu::TextureViewDescriptor { base_mip_level: k, mip_level_count: Some(1), ..Default::default() })).collect();
    Sized { picture, sizes }
}

/// A block of four bytes a point, `side` each way, followed by its smaller sizes down to one point: each point the mean of the eight over it.
pub(crate) fn with_smaller(block: &[u8], side: usize) -> Vec<u8> {
    let (mut all, mut from, mut side) = (block.to_vec(), 0, side);
    while side > 1 {
        let half = side / 2;
        let at = |x: usize, y: usize, z: usize, c: usize| from + 4 * ((z * side + y) * side + x) + c;
        for k in 0..half * half * half * 4 {
            let (c, p) = (k % 4, k / 4);
            let (x, y, z) = (2 * (p % half), 2 * (p / half % half), 2 * (p / (half * half)));
            let sum: u32 = (0..8).map(|i| u32::from(all[at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2), c)])).sum();
            all.push(((sum + 4) / 8) as u8);
        }
        from += 4 * side * side * side;
        side = half;
    }
    all
}

#[derive(Default)]
pub struct Trip {
    /// The tube's corners and triangles, and how many of these.
    mesh: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    ways: Option<(wgpu::Texture, [u32; 2])>,
    wall: Option<Sized>,
    was: Option<Sized>,
    /// Each program's own group, made once all it reads is there.
    groups: std::collections::HashMap<&'static str, wgpu::BindGroup>,
    /// What each of the wall's smaller sizes is made by, kept: they are made each frame, and a group takes the card's memory.
    halves: Vec<wgpu::BindGroup>,
    /// Whether each of the two was drawn into yet this frame.
    begun: [bool; 2],
    /// All white over the world's frame, while it is: what draws it.
    white: Option<wgpu::BindGroup>,
    whitens: bool,
}
const PROGRAMS: [&str; 9] = ["tripTube", "tripSlit", "tripSlitOver", "tripLight", "tripStreak", "tripStreakOver", "tripShown", "tripStar", "tripLines"];

impl crate::scene::Scene {
    /// What it is drawn with, once: the tube's mesh (two numbers a corner), its wall's clouds (a block of `side` each way, four bytes a
    /// point; its smaller sizes are made here), and how many rings of how many points a way has.
    pub fn trip_put(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), mesh: (&[f32], &[u16]), clouds: (&[u8], u32), ways: [u32; 2]) {
        let buffer = |label, contents, usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        self.trip.mesh = Some((buffer("the tunnel's corners", bytemuck::cast_slice(mesh.0), wgpu::BufferUsages::VERTEX), buffer("its triangles", bytemuck::cast_slice(mesh.1), wgpu::BufferUsages::INDEX), mesh.1.len() as u32));
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<made::Trip>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        let (bytes, side) = clouds;
        let d = wgpu::TextureDescriptor {
            label: Some(CLOUDS),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
            mip_level_count: side.trailing_zeros() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let block = device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::MipMajor, &with_smaller(bytes, side as usize));
        self.data.pictures.insert(CLOUDS.to_string(), block.create_view(&Default::default()));
        let d = wgpu::TextureDescriptor {
            label: Some(WAYS),
            size: wgpu::Extent3d { width: ways[0], height: ways[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Uint,
            ..d
        };
        let rings = device.create_texture(&d);
        self.data.pictures.insert(WAYS.to_string(), rings.create_view(&Default::default()));
        self.trip.ways = Some((rings, ways));
        self.trip.groups.clear();
    }
    /// The tunnel taken from the scene of the world left, to go on over this one's from its next frame with no seam: its mesh, its wall's light, the last
    /// view; whether it is what the frame shows.
    pub(crate) fn trip_from(&mut self, left: &mut crate::scene::Scene) {
        self.trip = std::mem::take(&mut left.trip);
        // (What it is drawn by goes with the shaders' own scene: put together again at its next frame.)
        self.trip.groups.clear();
        self.trip.halves.clear();
        self.trip.white = None;
        self.covered = left.covered;
        self.data.buffers.extend([BLOCK, WHITE].into_iter().filter_map(|b| left.data.buffers.remove_entry(b)));
        self.data.pictures.extend([CLOUDS, WAYS, WALL, WAS].into_iter().filter_map(|p| left.data.pictures.remove_entry(p)));
    }
    pub fn trip_has(&self) -> bool {
        self.trip.mesh.is_some()
    }
    /// A frame of it begun, the wall's light at this size: made anew where it was another, the last view kept with it (a plain picture until
    /// one is given).
    pub fn trip_begun(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Result<(), String> {
        self.trip.begun = [false; 2];
        if self.trip.wall.as_ref().is_none_or(|w| [w.picture.width(), w.picture.height()] != size) {
            let wall = sized(device, WALL, LIT, size);
            self.data.pictures.insert(WALL.to_string(), wall.picture.create_view(&Default::default()));
            self.trip.wall = Some(wall);
            self.trip.groups.clear();
            self.trip.halves.clear();
        }
        if let (true, Some(wall)) = (self.trip.halves.is_empty(), &self.trip.wall) {
            self.trip.halves = self.halves(device, wall, "tripHalf")?;
        }
        if self.trip.was.is_none() {
            let was = sized(device, WAS, COLOUR, [4, 4]);
            self.data.pictures.insert(WAS.to_string(), was.picture.create_view(&Default::default()));
            self.trip.was = Some(was);
            self.trip.groups.clear();
        }
        if self.trip.groups.is_empty() {
            let source = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] };
            for name in PROGRAMS {
                let (Some(layout), Some(binds)) = (self.programs.own.get(name), self.programs.binds.get(name)) else { return Err(format!("{name}: no such program")) };
                self.trip.groups.insert(name, source.group(device, name, layout, binds)?);
            }
        }
        Ok(())
    }
    /// The way's rings this frame: four numbers a point.
    pub fn trip_ways(&self, queue: &crate::writes::Queue, rings: &[f32]) {
        let Some((picture, [w, h])) = &self.trip.ways else { return };
        queue.lay(picture.as_image_copy(), bytemuck::cast_slice(rings), wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 });
    }
    /// A size's half, down to the smallest: each point the mean of the four over it.
    fn trip_halved(&self, encoder: &mut wgpu::CommandEncoder, (of, halves): (&Sized, &[wgpu::BindGroup]), by: &str) -> Result<(), String> {
        let Some(Made::Draws(program)) = self.programs.get(by, None) else { return Err(format!("{by}: no such program")) };
        for (k, group) in (1..of.sizes.len()).zip(halves) {
            let colour = wgpu::RenderPassColorAttachment { view: &of.sizes[k], depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a smaller size"), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, group, &[]);
            p.draw(0..3, 0..1);
        }
        Ok(())
    }
    /// What each of a picture's smaller sizes is made by: the size over it.
    fn halves(&self, device: &wgpu::Device, of: &Sized, by: &str) -> Result<Vec<wgpu::BindGroup>, String> {
        let (Some(layout), Some(binds)) = (self.programs.own.get(by), self.programs.binds.get(by)) else { return Err(format!("{by}: no such program")) };
        let over = &of.sizes[..of.sizes.len() - 1];
        over.iter().map(|v| Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[(FROM, v)] }.group(device, by, layout, binds)).collect()
    }
    /// The wall's smaller sizes, once all its light is drawn.
    pub fn trip_walled(&self, (device, queue): (&wgpu::Device, &crate::writes::Queue)) -> Result<(), String> {
        let Some(wall) = &self.trip.wall else { return Ok(()) };
        queue.within(device, |encoder| self.trip_halved(encoder, (wall, &self.trip.halves), "tripHalf"))
    }
    /// The view as it is now kept as the last view of the world left, no wider than `most` pixels, with its smaller sizes.
    pub fn trip_left(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), most: u32) -> Result<(), String> {
        let [w, h] = self.pictures.window;
        let k = f64::from(most.min(w)) / f64::from(w.max(1));
        let was = sized(device, WAS, COLOUR, [(f64::from(w) * k).round() as u32, (f64::from(h) * k).round() as u32]);
        let (by, Some(seen)) = ("tripHalfSeen", self.pictures.view(Res::View)) else { return Err("no view".into()) };
        let (Some(Made::Draws(program)), Some(layout), Some(binds)) = (self.programs.get(by, None), self.programs.own.get(by), self.programs.binds.get(by)) else { return Err(format!("{by}: no such program")) };
        let but = [(FROM, seen)];
        let group = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &but }.group(device, by, layout, binds)?;
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let colour = wgpu::RenderPassColorAttachment { view: &was.sizes[0], depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the last view"), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &group, &[]);
            p.draw(0..3, 0..1);
        }
        self.trip_halved(&mut encoder, (&was, &self.halves(device, &was, by)?), by)?;
        queue.later(encoder.finish());
        self.data.pictures.insert(WAS.to_string(), was.picture.create_view(&Default::default()));
        self.trip.was = Some(was);
        self.trip.groups.clear();
        Ok(())
    }
    /// A draw of it, as its program is told: by which program, onto what, which shape. What it is drawn onto is cleared at its first draw
    /// of the frame (`trip_begun`).
    pub fn trip_drawn(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), by: &'static str, told: &made::Trip, onto: Onto, shape: Shape) {
        let t = &self.trip;
        let (Some(wall), Some(group), Some(block), Some(seen)) = (&t.wall, t.groups.get(by), self.data.buffers.get(BLOCK), self.pictures.view(Res::View)) else { return };
        let Some(Made::Draws(program)) = self.programs.get(by, None) else { return };
        queue.put(block, 0, bytemuck::bytes_of(told));
        let (view, k) = if onto == Onto::Wall { (&wall.sizes[0], 0) } else { (seen, 1) };
        let load = if t.begun[k] { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) };
        queue.within(device, |encoder| {
            let colour = wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some(by), color_attachments: &[Some(colour)], ..Default::default() });
            p.set_pipeline(program);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, group, &[]);
            match (shape, &t.mesh) {
                (Shape::Tube, Some((corners, triangles, count))) => {
                    p.set_vertex_buffer(0, corners.slice(..));
                    p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
                    p.draw_indexed(0..*count, 0, 0..1);
                }
                (Shape::Strips(times), _) => p.draw(0..4, 0..times),
                (Shape::Whole, _) => p.draw(0..3, 0..1),
                _ => {}
            }
        });
        self.trip.begun[k] = true;
    }
    /// All white over the world's frame, so much of it (none: no more): the end of a trip, which the world there comes out of.
    pub fn trip_white(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), white: Option<f32>) -> Result<(), String> {
        self.trip.whitens = white.is_some();
        let Some(white) = white else { return Ok(()) };
        if self.trip.white.is_none() {
            let d = wgpu::BufferDescriptor { label: Some(WHITE), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            self.data.buffers.insert(WHITE.into(), device.create_buffer(&d));
            let (Some(layout), Some(binds)) = (self.programs.own.get("tripWhite"), self.programs.binds.get("tripWhite")) else { return Err("tripWhite: no such program".into()) };
            self.trip.white = Some(Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] }.group(device, "tripWhite", layout, binds)?);
        }
        if let Some(b) = self.data.buffers.get(WHITE) {
            queue.put(b, 0, bytemuck::cast_slice(&[white; 4]));
        }
        Ok(())
    }
    /// That white over the view's picture, before it is put on the screen.
    pub(crate) fn trip_whitened(&self, encoder: &mut wgpu::CommandEncoder) {
        let (true, Some(group), Some(Made::Draws(program)), Some(seen)) = (self.trip.whitens, &self.trip.white, self.programs.get("tripWhite", None), self.pictures.view(Res::View)) else { return };
        let colour = wgpu::RenderPassColorAttachment { view: seen, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("all white"), color_attachments: &[Some(colour)], ..Default::default() });
        p.set_pipeline(program);
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        p.set_bind_group(3, group, &[]);
        p.draw(0..3, 0..1);
    }
    /// Whether the tunnel is what the frame shows: nothing of the world is drawn then, only the view's picture put on the screen.
    pub fn trip_covers(&mut self, covers: bool) {
        self.covered = covers;
    }
}
