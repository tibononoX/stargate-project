//! A tree's pictures from all sides: the full tree drawn flat from twelve by twelve ways over the ground, its ball filling each picture, its colour and
//! cover in one, its surface in another; drawn four times finer each way and brought to their size, each point the mean of sixteen; then their half sizes.
//! One layer a tree of two pictures of several layers: every tree of the pool's small ones (for those seen as dots, and the woods' colour from afar); and
//! larger ones, each tree stretched to fill them, for so many of the pool at a time: those standing nearest among the trees drawn by their pictures.
use base::bytemuck::{self, Zeroable};
use base::num::{V2, V3, V4};

use crate::bound::made;
use crate::data::Data;
use crate::dotted::Dotted;
use crate::groups::Source;
use crate::programs::{Made, Programs};
use crate::trees::Trees;

/// So many ways a side; each picture so many points square, in so many sizes; drawn so many times finer.
pub const FRAMES: u32 = 12;
pub const PX: u32 = 32;
pub const SIZES: u32 = 6;
/// The larger ones: so many points square, for so many trees at a time, in so many sizes.
pub const NEAR_PX: u32 = 64;
pub const NEAR_LAYERS: u32 = 32;
const NEAR_SIZES: u32 = 7;
const FINER: u32 = 4;
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEEP: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The sides' own numbers, as the shaders name them; the fine pictures a mean is taken of.
pub const LIST: &str = "bakesOf";
pub const FINE: [&str; 2] = ["u_finer", "u_finerToo"];
/// The pictures as the trees drawn by them name them; what those are told.
pub const NAMES: [&str; 2] = ["u_colours", "u_surfaces"];
pub const AFAR: &str = "fa";
/// The small pictures as the dots name them; what the dots are told of their own.
pub const FAR_NAMES: [&str; 2] = ["u_farColours", "u_farSurfaces"];
pub const DOTS: &str = "dts";
/// The same pictures as what makes the groups' reads them.
pub const SMALL: [&str; 2] = ["u_smallColours", "u_smallSurfaces"];
/// The sun the bark is painted under as its pictures are made (its moss on the shaded side).
const SUN: [f64; 3] = [-0.45, 0.72, 0.53];

pub struct Pictured {
    /// Colour and cover; the surface's way, its depth and its shade.
    pub far: [wgpu::Texture; 2],
    /// The same of the larger ones.
    pub near: [wgpu::Texture; 2],
    fine: [wgpu::Texture; 2],
    deep: wgpu::TextureView,
    dotted: Dotted,
    /// The baking's own group (its lists), and the first mean's (the fine pictures).
    lists: wgpu::BindGroup,
    first: wgpu::BindGroup,
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / l)
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// The way a picture of the grid is seen from, and its frame: its right and its up.
pub fn frame_at(i: u32, j: u32) -> [[f64; 3]; 3] {
    frame_of(i, j, FRAMES)
}
/// The same among so many ways a side.
pub fn frame_of(i: u32, j: u32, frames: u32) -> [[f64; 3]; 3] {
    let at = |k: u32| -1.0 + 2.0 * f64::from(k) / f64::from(frames - 1);
    let (u, v) = (at(i), at(j));
    let (x, z) = (0.5 * (u + v), 0.5 * (u - v));
    let way = unit([x, 1.0 - x.abs() - z.abs(), z]);
    let r = cross([0.0, 1.0, 0.0], way);
    let right = if dot(r, r).sqrt() < 1e-4 { [1.0, 0.0, 0.0] } else { unit(r) };
    [way, right, cross(way, right)]
}
/// A picture drawn into, begun anew.
pub(crate) fn onto(view: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
    Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })
}
fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| c as f32))
}

/// The pictures themselves, nothing in them yet, made on any thread that has the card: some 400 MB.
pub struct Room {
    far: [wgpu::Texture; 2],
    near: [wgpu::Texture; 2],
    fine: [wgpu::Texture; 2],
    deep: wgpu::TextureView,
    dotted: Dotted,
}
impl Room {
    /// Whether so many trees' pictures have room in it.
    pub fn holds(&self, layers: u32) -> bool {
        self.far[0].depth_or_array_layers() >= layers
    }
    /// For so many trees' pictures; `between`: done after each of its parts.
    pub fn of(device: &wgpu::Device, layers: u32, between: impl Fn()) -> Room {
        use wgpu::TextureUsages as U;
        let picture = |label, side: u32, layers: u32, sizes: u32, format, usage| {
            between();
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
        let (side, drawn) = (FRAMES * PX, FRAMES * NEAR_PX * FINER);
        let far = ["the trees' colours", "the trees' surfaces"].map(|n| picture(n, side, layers.max(1), SIZES, FORMAT, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC | U::COPY_DST));
        let near = ["the near trees' colours", "the near trees' surfaces"].map(|n| picture(n, FRAMES * NEAR_PX, NEAR_LAYERS, NEAR_SIZES, FORMAT, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_DST));
        let fine = ["a tree drawn fine", "its surface drawn fine"].map(|n| picture(n, drawn, 1, 1, FORMAT, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC));
        let deep = picture("a tree's depth", drawn, 1, 1, DEEP, U::RENDER_ATTACHMENT).create_view(&Default::default());
        between();
        Room { far, near, fine, deep, dotted: Dotted::new(device, true) }
    }
    /// What the shaders read of it blanked, on the thread that made it (`blank.rs`).
    pub fn blank(self, device: &wgpu::Device, queue: &crate::writes::Queue, between: fn()) -> Room {
        let ([a, b], [c, d]) = (&self.far, &self.near);
        crate::blank::blank(device, queue, &[a, b, c, d], || { between(); true });
        self
    }
}
impl Pictured {
    /// The trees' pictures, made in that room.
    fn new(device: &wgpu::Device, data: &Data, programs: &Programs, Room { far, near, fine, deep, dotted }: Room) -> Result<Pictured, String> {
        let own = |name: &str| made::PROGRAMS.iter().find(|p| p.name == name).map(|p| p.own).ok_or(format!("no {name}"));
        let lists = Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &[] }.group(device, "a tree's sides", &programs.own["bake"], own("bake")?)?;
        let views = [fine[0].create_view(&Default::default()), fine[1].create_view(&Default::default())];
        let but = [(FINE[0], &views[0]), (FINE[1], &views[1])];
        let first = Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &but }.group(device, "a tree drawn fine", &programs.own["mean4"], own("mean4")?)?;
        Ok(Pictured { far, near, fine, deep, dotted, lists, first })
    }

    /// Each side's own numbers for a tree of the pool: its ball (its middle, how far round), how it is stretched to fill its pictures, how many of its leaves
    /// it bears (1: in full leaf; the boughs of a bare one are then seen).
    fn sides(which: usize, centre: [f64; 3], radius: f64, (squash, leaves): ([f64; 3], f32)) -> [made::Bake; (FRAMES * FRAMES) as usize] {
        let cs: [f64; 3] = core::array::from_fn(|k| centre[k] * squash[k]);
        core::array::from_fn(|n| {
            let n = n as u32;
            let [way, right, up] = frame_at(n % FRAMES, n / FRAMES);
            // (Flat along `way`, the tree's ball filling the picture; nearer the eye, smaller in depth.)
            let mut m = [0f32; 16];
            for k in 0..3 {
                m[k * 4] = (right[k] * squash[k] / radius) as f32;
                m[k * 4 + 1] = (up[k] * squash[k] / radius) as f32;
                m[k * 4 + 2] = (-way[k] * squash[k] / radius) as f32;
            }
            (m[12], m[13], m[14], m[15]) = ((-dot(cs, right) / radius) as f32, (-dot(cs, up) / radius) as f32, (dot(cs, way) / radius) as f32, 1.0);
            let mut b = made::Bake::zeroed();
            b.u_view = bytemuck::cast(m);
            (b.u_frameRight, b.u_frameUp, b.u_frameBack) = (three(right), three(up), three(way));
            (b.u_pass, b.u_size, b.u_shown, b.which) = (2, 1.0, V2::new(0.0, 1.0), which as u32);
            (b.u_sun, b.u_centre, b.u_radius, b.u_squash) = (three(unit(SUN)), three(centre), radius as f32, three(squash));
            // (As it is painted: its season's tones are the shader's.)
            (b.u_toneA, b.u_toneB, b.u_leaves) = (V3::from([1.0; 3]), V3::from([1.0; 3]), leaves);
            (b.u_bloom, b.u_fruit) = (V4::new(1.0, 1.0, 1.0, 0.0), V4::new(1.0, 1.0, 1.0, 0.0));
            b
        })
    }

    /// One tree's pictures made, into its layer (`larger`: of the larger ones): its wood and its leaves first, then its twigs only where nothing stands; then
    /// brought to their size, and to their half sizes.
    pub fn bake(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, by: (&Programs, &[wgpu::BindGroup; 3], &Data, &Trees), of: (usize, u32, bool), ball: ([f64; 3], f64), worn: ([f64; 3], f32)) {
        let ((programs, shared, data, trees), (which, layer, larger)) = (by, of);
        let (into, px, sizes) = if larger { (&self.near, NEAR_PX, NEAR_SIZES) } else { (&self.far, PX, SIZES) };
        let get = |name| match programs.get(name, None) {
            Some(Made::Draws(p)) => Some(p),
            _ => None,
        };
        let (Some(bake), Some(twigs), Some(list)) = (get("bake"), get("bake_twigs"), data.buffers.get(LIST)) else { return };
        told_in(device, encoder, list, bytemuck::cast_slice(&Pictured::sides(which, ball.0, ball.1, worn)));
        let fine = [self.fine[0].create_view(&Default::default()), self.fine[1].create_view(&Default::default())];
        {
            let depth_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard });
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("a tree's pictures"),
                color_attachments: &[onto(&fine[0]), onto(&fine[1])],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.deep, depth_ops, stencil_ops: None }),
                ..Default::default()
            });
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.set_bind_group(3, &self.lists, &[]);
            let each = (px * FINER) as f32;
            for (by, solid) in [(bake, true), (twigs, false)] {
                p.set_pipeline(by);
                for n in 0..FRAMES * FRAMES {
                    p.set_viewport((n % FRAMES) as f32 * each, (n / FRAMES) as f32 * each, each, each, 0.0, 1.0);
                    trees.draw_full(&mut p, which, solid, n);
                }
            }
        }
        smaller(device, encoder, (programs, shared, data), &self.first, (into, layer), 0..sizes);
    }
}

/// These numbers put into that list by the orders themselves, for what they draw next: whenever they are sent, whatever else is put there meanwhile.
pub(crate) fn told_in(device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, list: &wgpu::Buffer, numbers: &[u8]) {
    use wgpu::util::DeviceExt;
    let from = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("a picture's numbers"), contents: numbers, usage: wgpu::BufferUsages::COPY_SRC });
    encoder.copy_buffer_to_buffer(&from, 0, list, 0, numbers.len() as u64);
}

/// A layer's sizes made: the first (0) from what was drawn fine (`first`: the group that reads it), each point the mean of sixteen; each of the others
/// from the one before.
pub(crate) fn smaller(device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, (programs, shared, data): (&Programs, &[wgpu::BindGroup; 3], &Data), first: &wgpu::BindGroup, (into, layer): (&[wgpu::Texture; 2], u32), sizes: core::ops::Range<u32>) {
    let get = |name| match programs.get(name, None) {
        Some(Made::Draws(p)) => Some(p),
        _ => None,
    };
    let (Some(mean4), Some(mean2)) = (get("mean4"), get("mean2")) else { return };
    let layer_at = |t: &wgpu::Texture, size: u32| {
        t.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_mip_level: size,
            mip_level_count: Some(1),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        })
    };
    let Some(own) = made::PROGRAMS.iter().find(|p| p.name == "mean2").map(|p| p.own) else { return };
    for size in sizes {
        let onto_these = [layer_at(&into[0], size), layer_at(&into[1], size)];
        let from = (size > 0).then(|| {
            let views = [layer_at(&into[0], size - 1), layer_at(&into[1], size - 1)];
            let but = [(FINE[0], &views[0]), (FINE[1], &views[1])];
            Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &but }.group(device, "a size of a tree's pictures", &programs.own["mean2"], own)
        });
        let group = match &from {
            None => first,
            Some(Ok(g)) => g,
            Some(Err(_)) => return,
        };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a tree's pictures, smaller"), color_attachments: &[onto(&onto_these[0]), onto(&onto_these[1])], ..Default::default() });
        p.set_pipeline(if size == 0 { mean4 } else { mean2 });
        for (g, shared) in shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        p.set_bind_group(3, group, &[]);
        p.draw(0..3, 0..1);
    }
}

impl crate::scene::Scene {
    /// One of the pool's pictures made into its layer (of so many, as the first is made; or, the last of `of` true, its larger ones into one of theirs); its
    /// ball; how it is stretched and how many of its leaves it bears (`worn`): the orders for it, to be closed and sent. None: what makes them is not there yet.
    pub fn tree_pictured(&mut self, device: &wgpu::Device, of: (usize, u32, bool), layers: u32, ball: ([f64; 3], f64), worn: ([f64; 3], f32)) -> Option<wgpu::CommandEncoder> {
        if ["bake", "bake_twigs", "mean4", "mean2"].iter().any(|n| self.programs.get(n, None).is_none()) {
            return None;
        }
        if self.pictured.is_none() {
            self.trees_room(device, Room::of(device, layers, || {}));
        }
        let p = self.pictured.as_ref()?;
        let mut encoder = device.create_command_encoder(&Default::default());
        p.bake(device, &mut encoder, (&self.programs, &self.groups.shared, &self.data, &self.trees), of, ball, worn);
        Some(encoder)
    }
    /// Whether there is room for the trees' pictures; the room for them given, made aside: from then on they are what the trees drawn by them read.
    pub fn has_trees_room(&self) -> bool {
        self.pictured.is_some()
    }
    /// Its room for them, for another world's trees once this scene draws no more (the jumper gone over to that one).
    pub fn trees_room_left(&self) -> Option<Room> {
        self.pictured.as_ref().map(|p| Room { far: p.far.clone(), near: p.near.clone(), fine: p.fine.clone(), deep: p.deep.clone(), dotted: p.dotted.clone() })
    }
    pub fn trees_room(&mut self, device: &wgpu::Device, room: Room) {
        self.pictured = Pictured::new(device, &self.data, &self.programs, room).ok();
        if self.pictured.is_some() && self.pictures_named(device).is_err() {
            self.pictured = None;
        }
    }
    /// The pictures under the names the shaders read them by, and the groups made again with them.
    pub(crate) fn pictures_named(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let Some(p) = &self.pictured else { return Ok(()) };
        for (name, t) in NAMES.iter().zip(&p.near).chain(FAR_NAMES.iter().zip(&p.far)).chain(SMALL.iter().zip(&p.far)) {
            self.data.pictures.insert((*name).to_string(), t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }));
        }
        self.data.pictures.insert(crate::dotted::NAME.to_string(), p.dotted.whole.clone());
        self.data.dotted = p.dotted.layers.clone();
        self.regroup(device)
    }
    /// What the trees drawn by their pictures are told: each of the pool's ball, layer and stretch, each kind's year.
    pub fn trees_afar(&self, queue: &crate::writes::Queue, numbers: &made::Afar) {
        if let Some(b) = self.data.buffers.get(AFAR) {
            queue.put(b, 0, bytemuck::bytes_of(numbers));
        }
    }
    /// The far trees' groups' pictures made, a page a layer of the small pictures from `first` on: each page's squares' trees (`place` and `frame`
    /// of each, as `pass/grouper_corners.wgsl` takes them). False: what makes them is not there yet.
    pub fn trees_grouped(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), first: u32, pages: &[Vec<Vec<[f32; 8]>>]) -> bool {
        use wgpu::util::DeviceExt;
        let (Some(p), Some(Made::Draws(grouper))) = (&self.pictured, self.programs.get("grouper", None)) else { return false };
        if ["mean2", "mean4"].iter().any(|n| self.programs.get(n, None).is_none()) {
            return false;
        }
        let Some(own) = made::PROGRAMS.iter().find(|p| p.name == "grouper").map(|p| p.own) else { return false };
        let Ok(group) = Source { data: &self.data, pictures: None, draws: None, own: None, numbers: &[], but: &[] }.group(device, "the trees' small pictures", &self.programs.own["grouper"], own) else { return false };
        let fine = [p.fine[0].create_view(&Default::default()), p.fine[1].create_view(&Default::default())];
        // (A square of a page: so many points a side, as a tree's larger picture.)
        let (each, side) = (NEAR_PX as f32, FRAMES * PX);
        for (k, page) in pages.iter().enumerate() {
            let all: Vec<[f32; 8]> = page.iter().flatten().copied().collect();
            let trees = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("a page of groups"), contents: if all.is_empty() { &[0; 32] } else { bytemuck::cast_slice(&all) }, usage: wgpu::BufferUsages::VERTEX });
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let depth_ops = Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard });
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("a page of groups"),
                    color_attachments: &[onto(&fine[0]), onto(&fine[1])],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &p.deep, depth_ops, stencil_ops: None }),
                    ..Default::default()
                });
                pass.set_pipeline(grouper);
                for (g, shared) in self.groups.shared.iter().enumerate() {
                    pass.set_bind_group(g as u32, shared, &[]);
                }
                pass.set_bind_group(3, &group, &[]);
                pass.set_vertex_buffer(0, trees.slice(..));
                let across = (side as f32 / each) as usize;
                let mut from = 0;
                for (t, square) in page.iter().enumerate() {
                    let to = from + square.len() as u32;
                    if to > from {
                        pass.set_viewport((t % across) as f32 * each, (t / across) as f32 * each, each, each, 0.0, 1.0);
                        pass.draw(0..6, from..to);
                    }
                    from = to;
                }
            }
            // (As they are drawn, into their layer; then its smaller sizes.)
            let layer = first + k as u32;
            for (from, into) in p.fine.iter().zip(&p.far) {
                let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..into.as_image_copy() };
                encoder.copy_texture_to_texture(from.as_image_copy(), to, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 });
            }
            smaller(device, &mut encoder, (&self.programs, &self.groups.shared, &self.data), &p.first, (&p.far, layer), 1..SIZES);
            queue.later(encoder.finish());
        }
        true
    }
    /// What the trees seen as dots are told of their own.
    pub fn trees_dots(&self, queue: &crate::writes::Queue, numbers: &made::Dots) {
        if let Some(b) = self.data.buffers.get(DOTS) {
            queue.put(b, 0, bytemuck::bytes_of(numbers));
        }
    }
    /// The trees' pictures, once some are made: their colours, their surfaces.
    pub fn trees_pictures(&self) -> Option<&[wgpu::Texture; 2]> {
        self.pictured.as_ref().map(|p| &p.far)
    }
}
