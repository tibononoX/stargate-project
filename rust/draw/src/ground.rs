//! A world's land on the card: its map, its finer squares, its pieces, made there by their rule as they are wanted and drawn from where they were made.
use base::bytemuck::{self, Zeroable};
use world::given::{Frame, Lattices};
use world::pieces::round::give;
use world::pieces::{Land, Making, Pages as Which, ROOM};
use world::tiles::{LEVELS, RIVERS_KEPT, SIDE, TILE, TileKey, TileNumbers, level_size};
use world::worlds::{Placed, Squares};

use crate::data::Data;
use crate::groups::Source;
use crate::pages::{Pages, WHICH};
use crate::programs::{Made, Programs};
use crate::scene::{Scene, grouped};

/// How many pieces may be made in a frame.
pub const MOST: usize = 16;
/// Squares the card holds of a world; layers of each: its land, its water, its rivers.
pub const SQUARES: usize = 128;
const KINDS: usize = 2 + RIVERS_KEPT;
/// A piece's points: its heights, its fine heights (and its rivers as many), its slopes; four numbers each (bound.wgsl `MAKING_`).
const HEIGHTS: u64 = 35 * 35 * 16;
const FINE: u64 = 67 * 67 * 16;
const SLOPES: u64 = 65 * 65 * 16;
const EACH: u64 = HEIGHTS + 2 * FINE + SLOPES;
/// Squares along a face's side at the finest level: a row of `u_where`.
const ACROSS: usize = level_size(LEVELS) as usize / TILE as usize;
const STEPS: [(&str, u32); 3] = [("heights", 35), ("fine", 67), ("slopes", 65)];

pub struct Ground {
    shown: Vec<Option<TileKey>>,
    places: Vec<u32>,
    tiles: wgpu::Texture,
    places_there: wgpu::Buffer,
    making: wgpu::Buffer,
    atlas: wgpu::Buffer,
    slopes: wgpu::Buffer,
    /// What each piece being made is told, and the group that binds it.
    told: Vec<(wgpu::Buffer, wgpu::Buffer, wgpu::BindGroup)>,
    frame: Box<Frame>,
    lattices: Lattices,
    pub pages: Pages,
    /// Whether its pages are all there (`Pages::all`), else one alone, in a scene drawn beside another's (`Scene::new_beside`); whether its
    /// world keeps its craters' freshness in them.
    whole: bool,
    fresh: bool,
    /// How many pieces its lists have room for (`Land::room`).
    room: usize,
    /// Its land baked for afar, made the first time a page of it is (`Scene::afar`).
    pub(crate) afar: Option<crate::afar::Afar>,
}

impl Ground {
    /// Its map put on the card, room made for the rest (for `room` pieces), in the place of what `data` has by those names: its pages all
    /// (`whole`), or one alone till they are wanted (`Scene::whole_land`).
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, p: &Placed, programs: &Programs, data: &mut Data, (whole, room): (bool, usize)) -> Result<Ground, String> {
        use wgpu::BufferUsages as U;
        for (name, view) in MAPS.into_iter().zip(map_cubes(device, queue, p)) {
            data.pictures.insert(name.into(), view);
        }
        let tiles = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("squares"),
            size: wgpu::Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: (KINDS * SQUARES) as u32 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        data.pictures.insert("u_tiles".into(), tiles.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }));
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | U::COPY_DST, mapped_at_creation: false });
        let places = vec![0u32; (6 * LEVELS as usize * ACROSS * ACROSS).div_ceil(4)];
        let places_there = buffer("u_where", 4 * places.len() as u64, U::STORAGE);
        let atlas = buffer("u_atlas", room as u64 * HEIGHTS, U::STORAGE | U::COPY_SRC);
        let slopes = buffer("u_slopes", room as u64 * SLOPES, U::STORAGE | U::COPY_SRC);
        let making = buffer("making", MOST as u64 * EACH, U::STORAGE | U::COPY_SRC);
        for (name, b) in [("u_where", &places_there), ("u_atlas", &atlas), ("u_slopes", &slopes), ("making", &making)] {
            data.buffers.insert(name.into(), b.clone());
        }
        data.pieces = buffer("the pieces", 4 * ROOM as u64 * 64, U::VERTEX);
        data.buffers.insert(WHICH.into(), buffer(WHICH, 4 * (ROOM * size_of::<Which>()) as u64, U::STORAGE));
        let fresh = p.numbers.craterRule_.x > 0.0 && p.numbers.craterRule_.y < 1e-3;
        let pages = if whole { Pages::all(device, data, fresh) } else { Pages::new(device, data, 1, false) };
        // (None of another world's land baked for afar: its own made as it is baked, `Scene::afar`.)
        crate::afar::stand_ins(device, data);
        let (frame, lattices) = (Box::new(Frame::zeroed()), Lattices::zeroed());
        let told = (0..MOST)
            .map(|_| {
                let (f, l) = (buffer("a piece", size_of::<Frame>() as u64, U::UNIFORM), buffer("a piece's lattices", size_of::<Lattices>() as u64, U::UNIFORM));
                let group = Source::of_a_piece(data, &f, &l).group(device, "a piece", &programs.shared[0], crate::bound::made::SHARED[0])?;
                Ok((f, l, group))
            })
            .collect::<Result<_, String>>()?;
        Ok(Ground { shown: vec![None; SQUARES], places, tiles, places_there, making, atlas, slopes, told, frame, lattices, pages, whole, fresh, room, afar: None })
    }
    /// Its lists for the pieces made longer, for `room` of them, what they held copied in: the pieces' heights and their slopes.
    fn grow(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, data: &mut Data, room: usize) {
        self.atlas = longer(device, encoder, data, (&self.atlas, "u_atlas"), room as u64 * HEIGHTS);
        self.slopes = longer(device, encoder, data, (&self.slopes, "u_slopes"), room as u64 * SLOPES);
        self.room = room;
    }

    /// Its squares as they are now held: those that came put on the card, those that went forgotten.
    pub fn squares(&mut self, queue: &wgpu::Queue, now: &Squares) {
        let mut come: [Option<(TileKey, &TileNumbers)>; SQUARES] = [None; SQUARES];
        for (slot, key, tile) in now.held() {
            come[slot] = Some((key, tile));
        }
        for (slot, new) in come.into_iter().enumerate() {
            let was = self.shown[slot];
            if was == new.map(|n| n.0) {
                continue;
            }
            if let Some(k) = was {
                self.tell(queue, k, 0);
            }
            if let Some((k, t)) = new {
                let kinds = t.land.chunks_exact(4 * SIDE * SIDE).chain(t.water.chunks_exact(4 * SIDE * SIDE));
                for (kind, numbers) in kinds.take(KINDS).enumerate() {
                    self.layer(queue, (kind * SQUARES + slot) as u32, numbers);
                }
                self.tell(queue, k, slot as u32 + 1);
            }
            self.shown[slot] = new.map(|n| n.0);
        }
    }
    fn layer(&self, queue: &wgpu::Queue, z: u32, numbers: &[f32]) {
        let side = SIDE as u32;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &self.tiles, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z }, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(numbers),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(16 * side), rows_per_image: Some(side) },
            wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        );
    }
    /// Which slot the square of a place has, counted from 1: a byte a place.
    fn tell(&mut self, queue: &wgpu::Queue, k: TileKey, slot: u32) {
        let at = (((k.level as usize - 1) * 6 + k.face as usize) * ACROSS + k.j as usize) * ACROSS + k.i as usize;
        let (word, by) = (&mut self.places[at / 4], 8 * (at % 4));
        // (Another may have come to that place already, in another slot.)
        *word = (*word & !(255 << by)) | (slot << by);
        queue.write_buffer(&self.places_there, at as u64 / 4 * 4, bytemuck::bytes_of(word));
    }

    /// Pieces made, each into its slot. False: their programs are not there yet, and nothing was.
    pub fn make(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, by: &Makes<'_>, p: &Placed, these: &[Making]) -> bool {
        let steps = STEPS.map(|(n, side)| Some((by.programs.get(n, None)?, by.own.get(n)?, side)));
        let [Some(a), Some(b), Some(c)] = steps else { return false };
        for (k, m) in these.iter().enumerate().take(MOST) {
            give(p, m.node, &mut self.frame, &mut self.lattices);
            self.frame.u_making.x = 1000 * k as i32;
            queue.write_buffer(&self.told[k].0, 0, bytemuck::bytes_of(&*self.frame));
            queue.write_buffer(&self.told[k].1, 0, bytemuck::bytes_of(&self.lattices));
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("make"), timestamp_writes: None });
            pass.set_bind_group(1, &by.shared[1], &[]);
            pass.set_bind_group(2, &by.shared[2], &[]);
            for (made, own, side) in [a, b, c] {
                let Made::Runs(pipeline) = made else { return false };
                pass.set_pipeline(pipeline);
                pass.set_bind_group(3, &own.0, if own.1 { &[0] } else { &[] });
                for told in self.told.iter().take(these.len()) {
                    pass.set_bind_group(0, &told.2, &[]);
                    pass.dispatch_workgroups(side.div_ceil(8), side.div_ceil(8), 1);
                }
            }
        }
        for (k, m) in these.iter().enumerate().take(MOST) {
            let from = k as u64 * EACH;
            encoder.copy_buffer_to_buffer(&self.making, from, &self.atlas, u64::from(m.slot) * HEIGHTS, HEIGHTS);
            encoder.copy_buffer_to_buffer(&self.making, from + HEIGHTS + 2 * FINE, &self.slopes, u64::from(m.slot) * SLOPES, SLOPES);
        }
        true
    }
}
/// What pieces are made by.
pub struct Makes<'a> {
    pub programs: &'a Programs,
    pub shared: &'a [wgpu::BindGroup; 3],
    pub own: &'a std::collections::HashMap<&'static str, (wgpu::BindGroup, bool)>,
}

impl Scene {
    /// A world's land in the place of the view's own: its map at once, its squares and its pieces as they come (`land`).
    pub fn live(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, p: &Placed) -> Result<(), String> {
        self.live_for(device, queue, p, ROOM)
    }
    /// The same, room on the card for so many of its pieces (`Land::room`).
    pub(crate) fn live_for(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, p: &Placed, room: usize) -> Result<(), String> {
        self.given.world = p.numbers;
        self.ground = Some(Ground::new(device, queue, p, &self.programs, &mut self.data, (!self.beside_only, room))?);
        if let Some(b) = self.data.buffers.get("world_") {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&p.numbers));
        }
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] })?;
        Ok(())
    }
    /// Its land made whole, if it was drawn only beside another's (`new_beside`): all its pages (some 361 MB on a world with air, 453 without:
    /// 1,024 layers of 256 x 256 points and their half sizes), its grass's lists (some 43 MB), room for all its pieces (`ROOM`, its land's
    /// grown with it: `Land::whole_room`). Before its relief's pages are wanted (`Land::pages_soon`) or its frame takes the jumper, so that none
    /// of it is made later than in a scene that had it all from the start.
    pub fn whole_land(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
        if self.made_whole(device, queue) { self.regroup(device) } else { Ok(()) }
    }
    /// The same, its groups not made again: whether anything was made.
    pub(crate) fn made_whole(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let grass = !self.data.has_grass();
        self.data.grass(device);
        let Some(g) = self.ground.as_mut().filter(|g| !g.whole || g.room < ROOM) else { return grass };
        if g.room < ROOM {
            let mut encoder = device.create_command_encoder(&Default::default());
            g.grow(device, &mut encoder, &mut self.data, ROOM);
            queue.submit([encoder.finish()]);
        }
        if !g.whole {
            g.pages = Pages::all(device, &mut self.data, g.fresh);
            g.whole = true;
        }
        true
    }
    /// What it lacks to be made whole (`whole_land`), if anything: to be made on another thread (`WholeAsked::make`, the card's device is shared)
    /// and put in its place in a frame (`whole_given`), none of its some 400 MB made in one of the game's (54 ms for its pages, 12 for its grass's
    /// lists, on an RTX 4060 Ti).
    pub fn whole_asked(&self) -> Option<WholeAsked> {
        let g = self.ground.as_ref()?;
        let grass: Vec<_> = crate::data::grass_lists().filter(|(name, ..)| !self.data.buffers.contains_key(*name)).collect();
        (!g.whole || !grass.is_empty()).then(|| WholeAsked { pages: (!g.whole).then_some(g.fresh), grass })
    }
    /// That, made, put in its place, its room for pieces grown too: its land whole from this frame.
    pub fn whole_given(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, made: WholeMade) -> Result<(), String> {
        for (name, b, size) in made.grass {
            if !self.data.buffers.contains_key(name) {
                self.data.buffers.insert(name.into(), b);
                self.data.bytes += size;
            }
        }
        if let (Some(g), Some((pages, whole))) = (self.ground.as_mut(), made.pages)
            && !g.whole
        {
            Pages::put(&mut self.data, whole);
            g.pages = pages;
            g.whole = true;
        }
        self.made_whole(device, queue);
        self.regroup(device)
    }
    /// Room on the card for as many pieces as its land has room for (`Land::room`, which grows in a beat when one more is wanted than it held:
    /// `Cache::growing`): its lists for them made longer in that beat, before its pieces are made (`encoder`), what they held kept. Asks the
    /// computer for memory once, in a scene drawn beside another's.
    pub fn room_for(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, room: usize) -> Result<(), String> {
        let Some(g) = self.ground.as_mut().filter(|g| g.room < room) else { return Ok(()) };
        g.grow(device, encoder, &mut self.data, room);
        self.regroup(device)
    }
    /// Its pieces' lists as another scene's of the same world hold them (`from`): the world left at a switch, its scene opened anew (desk's
    /// `Making::keep`) while its land still tells its pieces made there; its room grown to that one's first. What it draws from its first frame is
    /// what that one drew, none of it made again.
    pub fn pieces_from(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, from: &Scene) -> Result<(), String> {
        let (Some(was), Some(g)) = (from.ground.as_ref(), self.ground.as_mut()) else { return Ok(()) };
        let mut encoder = device.create_command_encoder(&Default::default());
        let grew = g.room < was.room;
        if grew {
            g.grow(device, &mut encoder, &mut self.data, was.room);
        }
        for (there, here) in [(&was.atlas, &g.atlas), (&was.slopes, &g.slopes)] {
            encoder.copy_buffer_to_buffer(there, 0, here, 0, there.size().min(here.size()));
        }
        queue.submit([encoder.finish()]);
        if grew { self.regroup(device) } else { Ok(()) }
    }
    /// Its squares as they are, the pieces it lacked made, those seen this beat in their place. False: its programs are not there yet.
    pub fn land(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, p: &Placed, squares: &Squares, land: &Land) -> bool {
        let Some(g) = &mut self.ground else { return true };
        // (Its pieces have no room on the card yet: `room_for` first.)
        if land.room() > g.room {
            return false;
        }
        g.squares(queue, squares);
        let by = Makes { programs: &self.programs, shared: &self.groups.shared, own: &self.groups.own };
        if !land.making.is_empty() && !g.make(queue, encoder, &by, p, &land.making) {
            return false;
        }
        let index = (self.given.index.len() / 2) as u32;
        if !land.paging.is_empty() && !g.pages.make(queue, encoder, (&self.programs, &self.groups, &self.data), index, &land.paging) {
            return false;
        }
        quarters(queue, &self.data, land);
        (self.given.near, self.given.fine, self.given.all) = (land.near as u32, land.fine as u32, land.quarters.len() as u32);
        self.land_whole = land.waiting() == 0;
        true
    }
}

/// What a scene drawn beside lacks to be made whole (`Scene::whole_asked`): its pages (whether its world keeps its craters' freshness), its grass's lists.
pub struct WholeAsked {
    pages: Option<bool>,
    grass: Vec<(&'static str, usize, wgpu::BufferUsages)>,
}
/// That, made (`Scene::whole_given`).
pub struct WholeMade {
    pages: Option<(Pages, [wgpu::TextureView; 2])>,
    grass: Vec<(&'static str, wgpu::Buffer, u64)>,
}
impl WholeAsked {
    /// Made, on any thread.
    pub fn make(self, device: &wgpu::Device) -> WholeMade {
        let pages = self.pages.map(|fresh| Pages::made(device, world::pieces::PAGES, fresh));
        let grass = self.grass.into_iter().map(|(name, bytes, usage)| {
            let (b, size) = crate::data::grass_list(device, name, bytes, usage);
            (name, b, size)
        });
        WholeMade { pages, grass: grass.collect() }
    }
}

/// A list made so long, what `was` held copied in, in its place among `data`'s by its name.
fn longer(device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, data: &mut Data, (was, name): (&wgpu::Buffer, &str), size: u64) -> wgpu::Buffer {
    use wgpu::BufferUsages as U;
    let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size, usage: U::STORAGE | U::COPY_SRC | U::COPY_DST, mapped_at_creation: false });
    encoder.copy_buffer_to_buffer(was, 0, &b, 0, was.size().min(size));
    data.buffers.insert(name.into(), b.clone());
    b
}

/// The quarters drawn this beat, in their order.
fn quarters(queue: &wgpu::Queue, data: &Data, land: &Land) {
    queue.write_buffer(&data.pieces, 0, bytemuck::cast_slice(&land.quarters));
    if let Some(b) = data.buffers.get(WHICH) {
        queue.write_buffer(b, 0, bytemuck::cast_slice(&land.pages_of));
    }
}

/// The pictures a world's map is read from (`u_map`, its water, its climate).
pub const MAPS: [&str; 3] = ["u_map", "u_water", "u_climate"];

/// A world's map on cubes of the card's, by `MAPS`.
pub fn map_cubes(device: &wgpu::Device, queue: &wgpu::Queue, p: &Placed) -> [wgpu::TextureView; 3] {
    let m = &p.mapped.map;
    // (Its water's fourth number, none on the map itself, its lake districts' share of lake, as less than nothing: what is seen of their lakes from
    // too high for them to be drawn, world/rules/fromHigh.wgsl pondsOnMap. Read as none but there.)
    let shares = &p.mapped.plan.shapes.lake_share;
    let wet: Vec<f32> = if 4 * shares.len() == m.wet.len() {
        m.wet.chunks_exact(4).zip(shares).flat_map(|(w, s)| [w[0], w[1], w[2], w[3] - s.max(0.0)]).collect()
    } else {
        m.wet.clone()
    };
    let cells: [&[f32]; 3] = [&m.cells, &wet, &m.climate];
    std::array::from_fn(|k| cube(device, queue, MAPS[k], m.size as u32, bytemuck::cast_slice(cells[k])))
}

fn cube(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, side: u32, data: &[u8]) -> wgpu::TextureView {
    let size = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 6 };
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(t.as_image_copy(), data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(16 * side), rows_per_image: Some(side) }, size);
    t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() })
}
