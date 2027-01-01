//! A world's land on the card: its map, its finer squares, its pieces, made there by their rule as they are wanted and drawn from where they were made.
use base::bytemuck::{self, Zeroable};
use world::given::{Frame, Lattices};
use world::pieces::round::give;
use world::pieces::{Land, Making, Pages as Which, ROOM};
use world::worlds::{Placed, Squares};

use crate::data::Data;
use crate::groups::Source;
use crate::pages::{Pages, WHICH};
use crate::programs::{Made, Programs};
use crate::scene::{Scene, grouped};
use crate::squares::OnCard;
pub use crate::squares::SQUARES;

/// How many pieces are made in a frame as one plays; at the most, in one that nobody sees (`world::pieces::Land::hurried`): what there is room for.
pub const MOST: usize = 16;
pub const MOST_HURRIED: usize = 48;
/// A piece's points: its heights, its fine heights (and its rivers as many), its slopes; four numbers each (bound.wgsl `MAKING_`).
const HEIGHTS: u64 = 35 * 35 * 16;
const FINE: u64 = 67 * 67 * 16;
const SLOPES: u64 = 65 * 65 * 16;
const EACH: u64 = HEIGHTS + 2 * FINE + SLOPES;
/// What a piece's steps are drawn on: nothing is kept of it, they write their list.
pub(crate) const DRAWN: wgpu::ColorTargetState = wgpu::ColorTargetState { format: wgpu::TextureFormat::R8Unorm, blend: None, write_mask: wgpu::ColorWrites::empty() };
const STEPS: [(&str, u32); 3] = [("heights", 35), ("fine", 67), ("slopes", 65)];
/// What a land is made with: its pieces, their pages, its shadow. Asked for before all others, which wait for it.
pub(crate) const MADE_WITH: [&str; 5] = ["heights", "fine", "slopes", "pages", "shade"];

pub struct Ground {
    pub(crate) squares: OnCard,
    making: wgpu::Buffer,
    drawn: wgpu::TextureView,
    atlas: wgpu::Buffer,
    slopes: wgpu::Buffer,
    /// What each piece being made is told, and the group that binds it.
    told: Vec<(wgpu::Buffer, wgpu::Buffer, wgpu::BindGroup)>,
    frame: Box<Frame>,
    lattices: Lattices,
    pub pages: Pages,
    /// Whether its pages are all there (as many as `layers`), else one alone, in a scene drawn beside another's (`Scene::new_beside`); whether its
    /// world keeps its craters' freshness in them.
    whole: bool,
    fresh: bool,
    /// How many pages its land holds at the most (`Land::pages_room`).
    layers: usize,
    /// How many pieces its lists have room for (`Land::room`).
    room: usize,
    /// Its land baked for afar, made the first time a page of it is (`Scene::afar`).
    pub(crate) afar: Option<crate::afar::Afar>,
}

impl Ground {
    /// Its map put on the card, room made for the rest (for `room` pieces), in the place of what `data` has by those names: its pages all
    /// (`whole`), or one alone till they are wanted (`Scene::whole_land`).
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, p: &Placed, programs: &Programs, data: &mut Data, (whole, room, layers): (bool, usize, usize)) -> Result<Ground, String> {
        use wgpu::BufferUsages as U;
        for (name, view) in MAPS.into_iter().zip(map_cubes(device, queue, p)) {
            data.pictures.insert(name.into(), view);
        }
        let squares = OnCard::new(device);
        data.pictures.insert("u_tiles".into(), squares.view());
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | U::COPY_DST, mapped_at_creation: false });
        let atlas = buffer("u_atlas", room as u64 * HEIGHTS, U::STORAGE | U::COPY_SRC);
        let slopes = buffer("u_slopes", room as u64 * SLOPES, U::STORAGE | U::COPY_SRC);
        let making = buffer("making", MOST_HURRIED as u64 * EACH, U::STORAGE | U::COPY_SRC);
        let drawn = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("a step of a piece"),
            size: wgpu::Extent3d { width: STEPS[1].1, height: STEPS[1].1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DRAWN.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let drawn = drawn.create_view(&Default::default());
        for (name, b) in [("u_where", &squares.places_there), ("u_atlas", &atlas), ("u_slopes", &slopes), ("making", &making)] {
            data.buffers.insert(name.into(), b.clone());
        }
        data.pieces = buffer("the pieces", 4 * ROOM as u64 * 64, U::VERTEX);
        data.buffers.insert(WHICH.into(), buffer(WHICH, 4 * (ROOM * size_of::<Which>()) as u64, U::STORAGE));
        let fresh = p.numbers.craterRule_.x > 0.0 && p.numbers.craterRule_.y < 1e-3;
        let pages = if whole { Pages::new(device, data, layers, fresh) } else { Pages::new(device, data, 1, false) };
        // (None of another world's land baked for afar: its own made as it is baked, `Scene::afar`.)
        crate::afar::stand_ins(device, data);
        let (frame, lattices) = (Box::new(Frame::zeroed()), Lattices::zeroed());
        let told = (0..MOST_HURRIED)
            .map(|_| {
                let (f, l) = (buffer("a piece", size_of::<Frame>() as u64, U::UNIFORM), buffer("a piece's lattices", size_of::<Lattices>() as u64, U::UNIFORM));
                let group = Source::of_a_piece(data, &f, &l).group(device, "a piece", &programs.shared[0], crate::bound::made::SHARED[0])?;
                Ok((f, l, group))
            })
            .collect::<Result<_, String>>()?;
        Ok(Ground { squares, making, drawn, atlas, slopes, told, frame, lattices, pages, whole, fresh, layers, room, afar: None })
    }
    /// Its lists for the pieces made longer, for `room` of them, what they held copied in: the pieces' heights and their slopes.
    fn grow(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, data: &mut Data, room: usize) {
        self.atlas = longer(device, encoder, data, (&self.atlas, "u_atlas"), room as u64 * HEIGHTS);
        self.slopes = longer(device, encoder, data, (&self.slopes, "u_slopes"), room as u64 * SLOPES);
        self.room = room;
    }

    /// Its squares as they are now held.
    pub fn squares(&mut self, queue: &crate::writes::Queue, now: &Squares) {
        self.squares.hold(queue, now.held(), usize::MAX);
    }

    /// Pieces made, each into its slot. False: their programs are not there yet, and nothing was.
    pub fn make(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, by: &Makes<'_>, p: &Placed, these: &[Making]) -> bool {
        let steps = STEPS.map(|(n, side)| Some((by.programs.get(n, None)?, by.own.get(n)?, side)));
        let [Some(a), Some(b), Some(c)] = steps else { return false };
        for (k, m) in these.iter().enumerate().take(MOST_HURRIED) {
            give(p, m.node, &mut self.frame, &mut self.lattices);
            self.frame.u_making.x = 1000 * k as i32;
            queue.put(&self.told[k].0, 0, bytemuck::bytes_of(&*self.frame));
            queue.put(&self.told[k].1, 0, bytemuck::bytes_of(&self.lattices));
        }
        // (A pass a step, all its pieces at once in it: the card waits between two passes that write a list, never between two of one's own.)
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard };
        for (made, own, side) in [a, b, c] {
            let Made::Draws(pipeline) = made else { return false };
            let into = [Some(wgpu::RenderPassColorAttachment { view: &self.drawn, depth_slice: None, resolve_target: None, ops })];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("make"), color_attachments: &into, ..Default::default() });
            pass.set_viewport(0.0, 0.0, side as f32, side as f32, 0.0, 1.0);
            pass.set_bind_group(1, &by.shared[1], &[]);
            pass.set_bind_group(2, &by.shared[2], &[]);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(3, &own.0, if own.1 { &[0] } else { &[] });
            for told in self.told.iter().take(these.len()) {
                pass.set_bind_group(0, &told.2, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        for (k, m) in these.iter().enumerate().take(MOST_HURRIED) {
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
    pub fn live(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, p: &Placed) -> Result<(), String> {
        self.live_for(device, queue, p, (ROOM, world::pieces::PAGES))
    }
    /// The same, room on the card for so many of its pieces and of their pages (`Land::room`, `Land::pages_room`).
    pub(crate) fn live_for(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, p: &Placed, (room, pages): (usize, usize)) -> Result<(), String> {
        self.given.world = p.numbers;
        self.ground = Some(Ground::new(device, queue, p, &self.programs, &mut self.data, (!self.beside_only, room, pages))?);
        if let Some(b) = self.data.buffers.get("world_") {
            queue.put(b, 0, bytemuck::bytes_of(&p.numbers));
        }
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] })?;
        Ok(())
    }
    /// Its land made whole, if it was drawn only beside another's (`new_beside`): all its pages (some 542 MB on a world with air, 634 without:
    /// 1,024 layers of 256 x 256 points and their half sizes), its grass's lists (some 43 MB), room for all its pieces (`ROOM`, its land's
    /// grown with it: `Land::whole_room`). Before its relief's pages are wanted (`Land::pages_soon`) or its frame takes the jumper, so that none
    /// of it is made later than in a scene that had it all from the start.
    pub fn whole_land(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue) -> Result<(), String> {
        if self.made_whole(device, queue) { self.regroup(device) } else { Ok(()) }
    }
    /// The same, its groups not made again: whether anything was made.
    pub(crate) fn made_whole(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue) -> bool {
        let grass = !self.data.has_grass();
        self.data.grass(device);
        let Some(g) = self.ground.as_mut().filter(|g| !g.whole || g.room < ROOM) else { return grass };
        if g.room < ROOM {
            let mut encoder = device.create_command_encoder(&Default::default());
            g.grow(device, &mut encoder, &mut self.data, ROOM);
            queue.send(encoder.finish());
        }
        if !g.whole {
            g.pages = Pages::new(device, &mut self.data, g.layers, g.fresh);
            g.whole = true;
        }
        true
    }
    /// Its land's pages taken out of it, one alone in their place as in a scene drawn beside another's, to be let go of once no frame draws from them: none of it is
    /// seen, on a card of little memory. Its land then holds none either (`Land::hold_pages`). Given back by `whole_land`.
    pub fn pages_out(&mut self, device: &wgpu::Device) -> Result<Option<Pages>, String> {
        let Some(g) = self.ground.as_mut().filter(|g| g.whole) else { return Ok(None) };
        let pages = std::mem::replace(&mut g.pages, Pages::new(device, &mut self.data, 1, false));
        g.whole = false;
        self.regroup(device)?;
        Ok(Some(pages))
    }
    /// Whether its land is there without its pages.
    pub fn lacks_pages(&self) -> bool {
        self.ground.as_ref().is_some_and(|g| !g.whole)
    }
    /// What it lacks to be made whole (`whole_land`), if anything: to be made on another thread (`WholeAsked::make`, the card's device is shared)
    /// and put in its place in a frame (`whole_given`), none of its some 400 MB made in one of the game's (54 ms for its pages, 12 for its grass's
    /// lists, on an RTX 4060 Ti).
    pub fn whole_asked(&self) -> Option<WholeAsked> {
        let g = self.ground.as_ref()?;
        let grass: Vec<_> = crate::data::grass_lists().filter(|(name, ..)| !self.data.buffers.contains_key(*name)).collect();
        (!g.whole || !grass.is_empty()).then(|| WholeAsked { pages: (!g.whole).then_some((g.fresh, g.layers)), grass })
    }
    /// That, made, put in its place, its room for pieces grown too: its land whole from this frame.
    pub fn whole_given(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, made: WholeMade) -> Result<(), String> {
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
    /// what that one drew, none of it made again. Its map's squares go over whole, that one left with this one's, empty (put on the card again they
    /// took a frame of 30 to 60 ms), and its land baked for afar, that one left without (its table told anew: `Afar::all`).
    pub fn pieces_from(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, from: &mut Scene) -> Result<(), String> {
        let (Some(was), Some(g)) = (from.ground.as_mut(), self.ground.as_mut()) else { return Ok(()) };
        let mut encoder = device.create_command_encoder(&Default::default());
        if g.room < was.room {
            g.grow(device, &mut encoder, &mut self.data, was.room);
        }
        std::mem::swap(&mut g.squares, &mut was.squares);
        self.data.pictures.insert("u_tiles".into(), g.squares.view());
        self.data.buffers.insert("u_where".into(), g.squares.places_there.clone());
        for (there, here) in [(&was.atlas, &g.atlas), (&was.slopes, &g.slopes)] {
            encoder.copy_buffer_to_buffer(there, 0, here, 0, there.size().min(here.size()));
        }
        queue.send(encoder.finish());
        match was.afar.take() {
            Some(pages) => self.afar_given(device, pages),
            None => self.regroup(device),
        }
    }
    /// Whether a program its land is made with is not there yet (`Land::lacks`).
    pub fn lacks_land(&self) -> bool {
        MADE_WITH.iter().any(|n| self.programs.get(n, None).is_none())
    }
    /// Its squares as they are, the pieces it lacked made, those seen this beat in their place. False: its programs are not there yet.
    pub fn land(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, p: &Placed, squares: &Squares, land: &Land) -> bool {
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
        queue.laps.pieces(encoder, land.making.len());
        let index = (self.given.index.len() / 2) as u32;
        if !land.paging.is_empty() && !g.pages.make(queue, encoder, (&self.programs, &self.groups, &self.data), index, &land.paging) {
            return false;
        }
        queue.laps.paged(encoder, land.paging.len());
        quarters(queue, &self.data, land);
        crate::waters::near(&land.quarters, p.globe.radius, land.apart.max(world::moment::waves::REACHES[0]) + 20.0, &mut self.watered);
        (self.given.near, self.given.fine, self.given.all) = (land.near as u32, land.fine as u32, land.quarters.len() as u32);
        self.given.hung = land.hung > 0.0;
        (self.land_whole, self.land_clear) = (land.waiting() == 0, land.clear);
        self.land_under.told(&land.quarters[..land.fine], p.globe.radius);
        true
    }
}

/// What a scene drawn beside lacks to be made whole (`Scene::whole_asked`): its pages (whether its world keeps its craters' freshness, how many), its grass's lists.
pub struct WholeAsked {
    pages: Option<(bool, usize)>,
    grass: Vec<(&'static str, usize, wgpu::BufferUsages)>,
}
/// That, made (`Scene::whole_given`).
pub struct WholeMade {
    pages: Option<(Pages, [wgpu::TextureView; crate::pages::KINDS])>,
    grass: Vec<(&'static str, wgpu::Buffer, u64)>,
}
impl WholeAsked {
    /// Made, on any thread, its pages blanked there; `goes_on`: the frame's turn at the card, and whether there is time for it (`blank.rs`).
    pub fn make(self, device: &wgpu::Device, queue: &crate::writes::Queue, goes_on: impl Fn() -> bool) -> WholeMade {
        let pages = self.pages.map(|(fresh, layers)| Pages::made(device, layers, fresh, |t| crate::blank::blank(device, queue, &[t], &goes_on)));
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
fn quarters(queue: &crate::writes::Queue, data: &Data, land: &Land) {
    queue.put(&data.pieces, 0, bytemuck::cast_slice(&land.quarters));
    if let Some(b) = data.buffers.get(WHICH) {
        queue.put(b, 0, bytemuck::cast_slice(&land.pages_of));
    }
}

/// The pictures a world's map is read from (`u_map`, its water, its climate).
pub const MAPS: [&str; 3] = ["u_map", "u_water", "u_climate"];

/// A world's map on cubes of the card's, by `MAPS`.
pub fn map_cubes(device: &wgpu::Device, queue: &crate::writes::Queue, p: &Placed) -> [wgpu::TextureView; 3] {
    let m = &p.mapped.map;
    // (Its water's fourth number, none on the map itself, its lake districts' share of lake, as less than nothing: what is seen of their lakes from
    // too high for them to be drawn, world/rules/fromHigh.wgsl pondsOnMap. Read as none but there.)
    let shares = &p.mapped.plan.shapes.lake_share;
    let wet: Vec<f32> =
        if 4 * shares.len() == m.wet.len() { m.wet.chunks_exact(4).zip(shares).flat_map(|(w, s)| [w[0], w[1], w[2], w[3] - s.max(0.0)]).collect() } else { m.wet.clone() };
    let cells: [&[f32]; 3] = [&m.cells, &wet, &m.climate];
    std::array::from_fn(|k| cube(device, queue, MAPS[k], m.size as u32, bytemuck::cast_slice(cells[k])))
}

fn cube(device: &wgpu::Device, queue: &crate::writes::Queue, label: &str, side: u32, data: &[u8]) -> wgpu::TextureView {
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
    queue.lay(t.as_image_copy(), data, size);
    t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() })
}
