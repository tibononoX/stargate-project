//! A world drawn whole: its land, its sky, its light, all by what each moment tells.
use base::bytemuck;
use base::num::V4;
use rules::galaxy::{GalaxySky, STAR_CELLS};
use rules::light::air::TABLE;
use rules::light::rim::{HIGH as RIM_HIGH, WIDE as RIM_WIDE};
use world::moment::{Back, Moment, Over};
use world::sky::{PLANETS, SunsTold};
use world::sky::given::AIR_TEXELS;

use crate::aurora::Aurora;
use crate::bound::{What, made};
use crate::data::Data;
use crate::globed::{Elsewhere, Globed, SkyGrounds};
use crate::groups::Source;
use crate::opened::Of;
use crate::paint::Paint;
use crate::rings::{self, Rings};
use crate::scene::{Scene, Standing, grouped};
use crate::shade::{self, Shade};
use crate::tables::Tables;

/// What a sky's suns are told by is as large as the card has it.
const _: () = assert!(size_of::<SunsTold>() == size_of::<made::SunFaces>());

/// What else a world drawn whole has on the card: its air's tables, the other planets' airs, its sky's own numbers.
pub(crate) struct Whole {
    tables: Tables,
    /// The star's light through its air (`Light::through`).
    through: wgpu::Texture,
    airs: wgpu::Texture,
    pub(crate) sky: wgpu::Buffer,
    paint: Paint,
    /// The near ground kept, made the first time its eye comes near its land (`ground_rings`).
    pub(crate) rings: Option<Rings>,
    /// How high the eye is over its land, m, and how wide a pixel is at the least, a share of how far it is (`ground_rings`).
    over: (f64, f64),
    shade: Shade,
    /// The far air's, wider and coarser (`Scene::air_shade_made`).
    pub(crate) air_shade: Option<Shade>,
    aurora: Aurora,
    globed: Globed,
    /// The sky's bodies' grounds, made the first time one comes.
    grounds: Option<SkyGrounds>,
}
impl Whole {
    pub(crate) fn sized(&mut self, device: &wgpu::Device, data: &mut Data, window: [u32; 2]) {
        self.aurora = Aurora::new(device, data, window);
    }
}

/// The star's light through its air and, in the rows under it, the air's rim: one picture for the two, as the near land's colour reads as many as a card allows.
fn air_tables(through: &[V4<f32>], rim: &[V4<f32>]) -> Vec<V4<f32>> {
    let mut all = through.to_vec();
    all.resize(TABLE[0] * (TABLE[1] + RIM_HIGH), V4::new(0.0, 0.0, 0.0, 0.0));
    for (to, row) in all[TABLE[0] * TABLE[1]..].chunks_mut(TABLE[0]).zip(rim.chunks(RIM_WIDE)) {
        to[..RIM_WIDE].copy_from_slice(row);
    }
    all
}

impl Scene {
    /// A world drawn whole: its land, its sky, its light, all by what each moment tells (`told`).
    pub fn over(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, o: &Of) -> Result<(), String> {
        use wgpu::TextureFormat as F;
        let mut put = |name: &str, t: &wgpu::Texture| self.data.pictures.insert(name.into(), t.create_view(&Default::default()));
        let size = [TABLE[0] as u32, (TABLE[1] + RIM_HIGH) as u32];
        let through = picture(device, queue, "u_through", size, F::Rgba32Float, bytemuck::cast_slice(&air_tables(&o.through, &o.rim)));
        put("u_through", &through);
        let airs = picture(device, queue, "u_planetAirs", [AIR_TEXELS as u32, PLANETS as u32], F::Rgba32Float, bytemuck::bytes_of(&Moment::default().airs));
        put("u_planetAirs", &airs);
        let sky = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("the sky's"),
            size: size_of::<made::Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tables = Tables::new(device, &self.programs, &mut self.data, o.top)?;
        let paint = Paint::new(device, queue, &self.programs, &mut self.data, (o.seed, o.stuff))?;
        let shade = Shade::new(device, &self.programs, &mut self.data, shade::LAND)?;
        let aurora = Aurora::new(device, &mut self.data, self.pictures.size);
        self.waves_begun(device);
        self.live_for(device, queue, &o.place, (o.room, o.pages))?;
        self.whole = Some(Whole { tables, through, airs, sky, paint, rings: None, over: (0.0, 0.0), shade, air_shade: None, aurora, globed: Globed::new(device), grounds: None });
        self.air_shade_made(device)?;
        self.sky_group(device)
    }
    /// The star's light through its air told again, its table made again (`Light::look_from_high`).
    pub fn through_anew(&self, queue: &crate::writes::Queue, o: &Over) {
        if let Some(w) = &self.whole {
            write(queue, &w.through, bytemuck::cast_slice(&air_tables(&o.light.through, &o.light.rim.0)));
        }
    }
    /// The near ground as it is kept, a ring's colours (the root of half of each), once all are painted: for tools and tests.
    pub fn kept_ground(&self, device: &wgpu::Device, queue: &crate::writes::Queue, ring: u32, which: usize) -> Result<Vec<u8>, String> {
        self.whole.as_ref().and_then(|w| w.rings.as_ref()).filter(|r| r.whole()).ok_or("its rings are not painted")?.read(device, queue, ring, which)
    }
    /// Which of the near ground's rings are kept now, 0 the finest there is; ring k in layer k % `rings::RINGS`: for tests.
    pub fn rings_kept(&self) -> std::ops::Range<usize> {
        self.whole.as_ref().and_then(|w| w.rings.as_ref()).map_or(0..0, rings::Rings::kept)
    }
    /// How open to the sky the ground of each of those kept is on the mean, as the card measured it last, waited for: for tests.
    pub fn rings_meant(&self, device: &wgpu::Device, queue: &crate::writes::Queue) -> Result<Vec<f32>, String> {
        let b = self.data.buffers.get(rings::MEANT).ok_or("its rings are not made")?;
        let by_layer = rings::means_read(device, queue, b)?;
        Ok(self.rings_kept().map(|k| by_layer[k % rings::RINGS]).collect())
    }
    /// How many tiles of the near ground's rings a frame may paint at the most from now on (`rings::A_FRAME` as it is made).
    pub fn tiles_most(&mut self, most: usize) {
        if let Some(r) = self.whole.as_mut().and_then(|w| w.rings.as_mut()) {
            r.most = most;
        }
    }
    /// How many tiles of the near ground's rings were painted so far: for timings.
    pub fn tiles_painted(&self) -> usize {
        self.whole.as_ref().and_then(|w| w.rings.as_ref()).map_or(0, |r| r.painted)
    }
    /// The ground's textures to be painted again, by the shaders as they are now (`crate::paint`); the near ground kept is of the old ones till `ground_anew`.
    pub fn textures_anew(&mut self) {
        if let Some(w) = &mut self.whole {
            w.paint.anew();
        }
    }
    /// The near ground to be painted again, all of it.
    pub fn ground_anew(&mut self) {
        if let Some(r) = self.whole.as_mut().and_then(|w| w.rings.as_mut()) {
            r.anew();
        }
    }
    /// The near ground to be painted again within `reach` m of a place of the chart: what lies on it changed.
    pub fn ground_again(&mut self, at: [f64; 2], reach: f64) {
        if let Some(r) = self.whole.as_mut().and_then(|w| w.rings.as_mut()) {
            r.again(at, reach);
        }
    }
    /// Whether some of the near ground is still to be painted, or painted again.
    pub fn ground_waits(&self) -> bool {
        self.whole.as_ref().and_then(|w| w.rings.as_ref()).is_some_and(|r| !r.whole())
    }
    /// The near ground's rings made, the first time its eye is within `rings::MADE_FROM` of its land (`high`, m): a world's scene made ahead and
    /// drawn beside one's own, whose eye is always far off, never has them (some 270 MB of the card's: six rings of 2048 x 2048 points and the
    /// tiles they are laid from). `pixel`: how wide a pixel is at the least, a share of how far it is: what of them is painted hangs on both. Till then its shaders read a point where they are, as where no world is drawn whole.
    /// `room`: what they are kept in, made apart (`rings::Room`): asked for by who sees that they are lacked (`lacks_rings`).
    pub fn ground_rings(&mut self, device: &wgpu::Device, (high, pixel): (f64, f64), room: Option<rings::Room>) -> Result<(), String> {
        let Some(w) = &mut self.whole else { return Ok(()) };
        w.over = (high, pixel);
        let Some(room) = room.filter(|_| w.rings.is_none()) else { return Ok(()) };
        w.rings = Some(Rings::new(device, &self.programs, (&mut self.data, &self.pictures), room)?);
        self.regroup(device)
    }
    /// Those taken out of it, to be let go of once no frame draws from them: its eye far off, on a card of little memory. Made again as at first.
    pub fn rings_out(&mut self, device: &wgpu::Device) -> Result<Option<Rings>, String> {
        let Some(rings) = self.whole.as_mut().and_then(|w| w.rings.take()) else { return Ok(None) };
        crate::data::no_rings(device, &mut self.data.pictures);
        self.regroup(device)?;
        Ok(Some(rings))
    }
    /// Whether they are to be made now, its eye so high, and are not there.
    pub fn lacks_rings(&self, high: f64) -> bool {
        high <= rings::MADE_FROM && self.whole.as_ref().is_some_and(|w| w.rings.is_none())
    }
    /// Its stars, which come after it.
    pub fn stars(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, g: &GalaxySky) -> Result<(), String> {
        let wide = 6 * STAR_CELLS as u32;
        let t = picture(device, queue, "u_starCells", [wide, g.picture.len() as u32 / 4 / wide], wgpu::TextureFormat::Rgba8Unorm, &g.picture);
        self.data.pictures.insert("u_starCells".into(), t.create_view(&Default::default()));
        self.group(device)
    }
    fn group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] })?;
        self.sky_group(device)
    }
    pub(crate) fn sky_group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        if let (Some(w), Some(lattices)) = (&self.whole, self.data.buffers.get("lattices")) {
            self.groups.sky = Some(Source::of_a_piece(&self.data, &w.sky, lattices).group(device, "the sky's", &self.programs.shared[0], made::SHARED[0])?);
        }
        Ok(())
    }
    /// What a moment tells. False: its programs are not there yet.
    pub fn told(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, m: &Moment, o: &Over) -> bool {
        self.sun_seen.ask(queue, &m.see, m.suns());
        let Some(w) = &self.whole else { return false };
        for (name, data) in [("fr", bytemuck::bytes_of(&*m.frame)), ("lattices", bytemuck::bytes_of(&m.lattices)), ("suns_", bytemuck::bytes_of(&m.faces))] {
            if let Some(b) = self.data.buffers.get(name) {
                queue.put(b, 0, data);
            }
        }
        queue.put(&w.sky, 0, bytemuck::bytes_of(&*m.sky));
        // (The sun in the eye laid over all at the end, its glare none before: shafts.rs.)
        crate::shafts::made_blind(queue, &w.sky, &m.sky);
        let none = ([0.0; 4], [[0.0; 4]; 2]);
        let glare = self.data.buffers.get("fr").map_or(none, |fr| crate::shafts::made_blind(queue, fr, &m.frame));
        let own = m.faces.sun.iter().any(|s| s.halo[0][0] > 0.0);
        let (rays, glare, own) = if self.hidden.no_sun_in_the_eye() { ([0.0; 3], none, false) } else { (m.shafts, glare, own) };
        let (mut b, laid) = crate::shafts::told(&m.see, m.sun, rays, glare, own, self.pictures.window);
        b.pool = if self.hidden.hides("sheet") { 0.0 } else { self.horizon.middle };
        (b.glows, b.squeeze) = self.aside.glow.as_mut().map_or((0.0, 0.0), |g| (g.told(&m.see, self.pictures.window[1]), g.much.squeeze as f32));
        if let Some(into) = self.data.buffers.get("shafts") {
            queue.put(into, 0, bytemuck::bytes_of(&b));
        }
        self.sun_laid = laid;
        self.aside.standing = Some(Standing { see: m.see, way: bytemuck::cast(m.frame.u_way), sky: Some(bytemuck::cast(m.sky.u_way)), stood: Some(m.stood), clock: m.frame.u_wind.w, open: m.frame.u_adapted.y });
        queue.put(&self.draws, 0, bytemuck::bytes_of(&m.see));
        write(queue, &w.airs, bytemuck::bytes_of(&m.airs));
        let Some(w) = &mut self.whole else { return false };
        self.meadow.lies([m.frame.u_here.x, m.frame.u_here.y]);
        self.climbed |= m.frame.u_farAir.w > 0.5;
        let (shade, airs) = (&o.shade, &o.air_shade);
        if shade.draws && !w.shade.draw(queue, encoder, &self.programs, &self.groups.shared, &self.data, (&shade.quarters, &shade.see)) {
            return false;
        }
        if let (Some(a), Some(b)) = (&w.air_shade, self.data.buffers.get(shade::AIR_SEES)) {
            let ([x, y, z, at], much) = (bytemuck::cast::<[f32; 16], [[f32; 4]; 4]>(m.air_sees.0), m.air_sees.1);
            queue.put(b, 0, bytemuck::bytes_of::<shade::AirSees>(&[x, y, z, at, [much, 0.0, 0.0, 0.0]]));
            if airs.draws && !a.draw(queue, encoder, &self.programs, &self.groups.shared, &self.data, (&airs.quarters, &airs.see)) {
                return false;
            }
        }
        let shadows = [(shade.draws, shade.quarters.len()), (airs.draws, airs.quarters.len())];
        queue.laps.shadows(encoder, shadows.iter().map(|(draws, n)| if *draws { *n } else { 0 }).sum());
        let lights = m.frame.u_auroraOn;
        self.northern = lights.x > 0.0 && lights.y > 0.0;
        if lights.x > 0.0 && !w.aurora.draw(encoder, &self.programs, &self.groups) {
            return false;
        }
        if let Some(waves) = &mut self.waves {
            waves.told(queue, &m.waves);
            waves.ran.told(queue, &m.ran);
        }
        // (Its ground from afar on a cube, once, for the star map.)
        w.globed.bake(encoder, &self.programs, &self.groups.shared, self.groups.own.get("globed"));
        if let Some((none, _)) = self.groups.own.get("paint") {
            w.paint.draw(encoder, &self.programs, &self.groups.shared, none);
        }
        queue.laps.lap(encoder, "the ground's textures");
        // (Once the ground's textures have their means: the near ground painted from above, a few tiles of its rings.)
        if m.frame.u_groundOn > 0.5
            && let Some(rings) = &mut w.rings
        {
            let before = rings.painted;
            let (data, triangles) = (&self.data, (self.given.index.len() / 2) as u32);
            let mean = self.groups.own.get("ring_mean").map(|g| &g.0);
            let by = rings::By { queue, programs: &self.programs, shared: &self.groups.shared, mean, data };
            self.land_under.seen(m.frame.u_eyeFrame.map(|a| [a.v.x, a.v.y, a.v.z]), rings.reaches());
            let over = rings::Over { high: w.over.0, pixel: w.over.1 };
            rings.beat(&by, encoder, ([f64::from(m.frame.u_eyeAt.x), f64::from(m.frame.u_eyeAt.z)], self.land_whole, self.land_clear), over, &self.land_under, |p, runs| {
                p.set_vertex_buffer(0, data.grid.slice(..));
                p.set_vertex_buffer(1, data.pieces.slice(..));
                p.set_index_buffer(data.index.slice(..), wgpu::IndexFormat::Uint16);
                runs.iter().for_each(|r| p.draw_indexed(0..triangles, 0, r.clone()));
            });
            queue.laps.tiles(encoder, rings.painted - before);
        }
        w.tables.draw(queue, encoder, &self.programs, &self.groups, m)
    }
    /// Once the frame is the card's: what it is to send back asked for; what has come since, taken.
    pub fn sent(&mut self, back: &mut Back) {
        self.sun_seen.sent();
        self.sun_seen.back(&mut back.sun_seen);
        if let Some(w) = &mut self.whole {
            w.tables.sent();
            w.tables.back(back);
            w.paint.sent();
            if let Some(means) = w.paint.back() {
                back.ground = Some(means);
            }
        }
    }
    /// Its ground from afar on a cube, once baked: what the star map lays on its ball.
    pub fn globe(&self) -> Option<&wgpu::TextureView> {
        self.whole.as_ref().and_then(|w| w.globed.cube())
    }
    /// Its ground as another world's is kept, `side` points a face, on a cube of its own (`Globed::kept`), once what baked it was sent: what the
    /// star map and the sky keep of a world once its scene is gone.
    pub fn globe_kept(&self, device: &wgpu::Device, queue: &crate::writes::Queue, side: u32) -> Option<wgpu::Texture> {
        self.whole.as_ref()?.globed.kept(device, queue, side)
    }
    /// The sky's bodies' grounds (`u_planetGrounds`, `u_planetNear`): each of its places' kept cube, by the number it is kept by (`places`, the sky's
    /// places, `world::sky::PLANETS`), and the finer one's, copied as they come. Its pictures are made the first time one comes.
    pub fn sky_grounds(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, places: &[Option<(i32, &wgpu::Texture)>], near: Option<(i32, &wgpu::Texture)>) -> Result<(), String> {
        let Some(w) = &mut self.whole else { return Ok(()) };
        let made = w.grounds.is_none();
        if made && places.iter().all(Option::is_none) && near.is_none() {
            return Ok(());
        }
        let g = w.grounds.get_or_insert_with(|| SkyGrounds::new(device, PLANETS as u32));
        g.put(encoder, places, near);
        if made {
            let array = wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() };
            self.data.pictures.insert("u_planetGrounds".into(), g.all.create_view(&array));
            self.data.pictures.insert("u_planetNear".into(), g.near.create_view(&array));
            return self.group(device);
        }
        Ok(())
    }
    /// Another world's ground from afar, baked by this scene's own program from that world's map (`maps`, `ground::map_cubes`), its numbers
    /// (`world`, its `world_`) and its frame (its moment as it would be told there: `m`), kept `side` points a face (`Globed::kept`):
    /// the very colours it would have on its ball were one on it. None till the program is there. None of this world's finer tiles are read (its
    /// frame's `u_levelReach` none): they are not that world's. What it is baked in and kept from (`into`) is made beforehand, on any thread.
    pub fn bake_elsewhere<N: bytemuck::Pod>(&self, device: &wgpu::Device, queue: &crate::writes::Queue, (world, maps): (&N, &[(&str, &wgpu::TextureView)]), m: &Moment, into: &mut Elsewhere) -> Option<wgpu::Texture> {
        let (Some(_), Some(layout), Some(binds)) = (&self.whole, self.programs.own.get("globed"), self.programs.binds.get("globed")) else { return None };
        let numbers = |label: &str, bytes: &[u8]| {
            let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes.len() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            queue.put(&b, 0, bytes);
            b
        };
        let mut frame = *m.frame;
        frame.u_levelReach = Default::default();
        let (world, frame) = (numbers("another world's", bytemuck::bytes_of(world)), numbers("another world's frame", bytemuck::bytes_of(&frame)));
        let source = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[("world_", &world), ("fr", &frame)], but: maps };
        let shared = [0, 1, 2].map(|g| source.group(device, "another world's", &self.programs.shared[g], made::SHARED[g]));
        let [Ok(a), Ok(b), Ok(c)] = shared else { return None };
        let own = (source.group(device, "another world's", layout, binds).ok()?, binds.iter().any(|b| b.what == What::Draw));
        let mut encoder = device.create_command_encoder(&Default::default());
        let kept = into.bake(&mut encoder, &self.programs, &[a, b, c], &own)?;
        queue.send(encoder.finish());
        Some(kept)
    }
    /// Its ground's faces, one under the other, once baked: for tools and tests.
    pub fn globe_read(&self, device: &wgpu::Device, queue: &crate::writes::Queue) -> Result<Vec<u8>, String> {
        self.whole.as_ref().filter(|w| w.globed.cube().is_some()).ok_or("its ground is not baked")?.globed.read(device, queue)
    }
    /// Its ground's textures, once it is a world drawn whole.
    pub fn painted(&self) -> Option<&wgpu::Texture> {
        self.whole.as_ref().map(|w| w.paint.texture())
    }
}

fn picture(device: &wgpu::Device, queue: &crate::writes::Queue, name: &str, [width, height]: [u32; 2], format: wgpu::TextureFormat, data: &[u8]) -> wgpu::Texture {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(name),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    write(queue, &t, data);
    t
}
fn write(queue: &crate::writes::Queue, t: &wgpu::Texture, data: &[u8]) {
    queue.lay(t.as_image_copy(), data, t.size());
}
