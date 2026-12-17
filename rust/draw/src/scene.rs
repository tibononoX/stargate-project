use std::collections::HashMap;

use base::arena::Arena;
use base::bytemuck;
use base::jobs::Pool;
use base::num::{Pad, V3, V4};
use packet::{Eye, Packet};
use rules::galaxy::{GalaxySky, STAR_CELLS};
use rules::light::air::TABLE;
use world::moment::{Back, Moment, Over};
use world::pieces::Land;
use world::sky::PLANETS;
use world::sky::given::AIR_TEXELS;
use world::worlds::{Placed, Squares};

use crate::aurora::Aurora;
use crate::bound::{What, made};
use crate::data::Data;
use crate::eye;
use crate::given::{Given, Piece};
use crate::ground::{self, Ground, Makes};
use crate::groups::{Groups, Source};
use crate::list::{FRAME, Res, needed};
use crate::pages::Pages;
use crate::paint::Paint;
use crate::pictures::Pictures;
use crate::programs::{Programs, Trust};
use crate::shade::Shade;
use crate::tables::Tables;

/// What a frame's own lists take, bytes: the pieces moved, and a little.
const ARENA: usize = 1 << 20;

/// A view drawn: what it was given, what of it is on the card, what it is drawn with.
pub struct Scene {
    pub(crate) given: Given,
    pub(crate) data: Data,
    pub(crate) pictures: Pictures,
    pub(crate) groups: Groups,
    pub(crate) draws: wgpu::Buffer,
    pub programs: Programs,
    pub trust: Trust,
    /// The eye as it was last drawn from, on a window so large; whether it has climbed since the air's picture was drawn.
    eye: Option<(Eye, [u32; 2])>,
    pub(crate) climbed: bool,
    /// Whether northern lights lie over the land, the eye over them.
    pub(crate) northern: bool,
    /// The passes that run: with a screen to show it on, and without.
    pub(crate) runs: [Vec<bool>; 2],
    arena: Arena,
    /// The land made here, in the place of the view's own.
    ground: Option<Ground>,
    /// A world drawn whole by its own numbers (`over`).
    whole: Option<Whole>,
}
/// What else a world drawn whole has on the card: its air's tables, the other planets' airs, its sky's own numbers.
struct Whole {
    tables: Tables,
    airs: wgpu::Texture,
    sky: wgpu::Buffer,
    paint: Paint,
    shade: Shade,
    aurora: Aurora,
}

/// What changes on the card as the eye moves, worked out before any of it is told: nothing here asks the computer for memory.
struct Moved<'a> {
    see: [f32; 16],
    pieces: Option<&'a [Piece]>,
}

impl Scene {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, pool: &Pool, given: Given, screen: wgpu::TextureFormat, trust: Trust) -> Result<Scene, String> {
        let mut programs = Programs::new(device, &given.kind, given.has_near(), screen);
        programs.ask(device, pool, &trust, None);
        let mut data = Data::new(device, queue, &given)?;
        // (None but where a world's land is made: `live`.)
        Pages::new(device, &mut data, 1, false);
        let pictures = Pictures::new(device, queue, given.size).ok_or("no pictures")?;
        let draws = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("draws"),
            size: size_of::<made::Draw>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let groups = grouped(device, &programs, &Source { data: &data, pictures: Some(&pictures), draws: Some(&draws), own: None, but: None })?;
        let runs = [Res::Screen, Res::View].map(|r| needed(FRAME, &[r]));
        let first = eye::of(&given.see);
        let mut s =
            Scene { given, data, pictures, groups, draws, programs, trust, eye: None, climbed: false, northern: false, runs, arena: Arena::new(ARENA), ground: None, whole: None };
        queue.write_buffer(&s.draws, 0, bytemuck::bytes_of(&s.given.see));
        s.eye = Some((first, s.given.size));
        Ok(s)
    }

    /// The same on a card that took the place of a lost one: all made again from what the processor kept, the eye where it was.
    pub fn again(self, device: &wgpu::Device, queue: &wgpu::Queue, pool: &Pool, screen: wgpu::TextureFormat) -> Result<Scene, String> {
        let (eye, size) = (self.eye, self.pictures.size);
        let mut s = Scene::new(device, queue, pool, self.given, screen, self.trust)?;
        s.resize(device, queue, size)?;
        if let Some((eye, _)) = eye {
            s.look(queue, &Packet { eye });
        }
        Ok(s)
    }

    /// A world's land in the place of the view's own: its map at once, its squares and its pieces as they come (`land`).
    pub fn live(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, p: &Placed) -> Result<(), String> {
        self.given.world = p.numbers;
        self.ground = Some(Ground::new(device, queue, p, &self.programs, &mut self.data)?);
        if let Some(b) = self.data.buffers.get("world_") {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&p.numbers));
        }
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, but: None })?;
        Ok(())
    }
    /// A world drawn whole: its land, its sky, its light, all by what each moment tells (`told`).
    pub fn over(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, o: &Over) -> Result<(), String> {
        use wgpu::TextureFormat as F;
        let [wide, high] = TABLE;
        let mut put = |name: &str, t: &wgpu::Texture| self.data.pictures.insert(name.into(), t.create_view(&Default::default()));
        put("u_through", &picture(device, queue, "u_through", [wide as u32, high as u32], F::Rgba32Float, bytemuck::cast_slice(&o.through)));
        let airs = picture(device, queue, "u_planetAirs", [AIR_TEXELS as u32, PLANETS as u32], F::Rgba32Float, bytemuck::bytes_of(&Moment::default().airs));
        put("u_planetAirs", &airs);
        let sky = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("the sky's"),
            size: size_of::<made::Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tables = Tables::new(device, &self.programs, &mut self.data, o.sky.air.top)?;
        let paint = Paint::new(device, queue, &self.programs, &mut self.data, o.sky.seed)?;
        let shade = Shade::new(device, &self.programs, &mut self.data)?;
        let aurora = Aurora::new(device, &mut self.data, self.pictures.size);
        self.live(device, queue, &o.place)?;
        self.whole = Some(Whole { tables, airs, sky, paint, shade, aurora });
        self.sky_group(device)
    }
    /// Its stars, which come after it.
    pub fn stars(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, g: &GalaxySky) -> Result<(), String> {
        let wide = 6 * STAR_CELLS as u32;
        let t = picture(device, queue, "u_starCells", [wide, g.picture.len() as u32 / 4 / wide], wgpu::TextureFormat::Rgba8Unorm, &g.picture);
        self.data.pictures.insert("u_starCells".into(), t.create_view(&Default::default()));
        self.group(device)
    }
    fn group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, but: None })?;
        self.sky_group(device)
    }
    fn sky_group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        if let (Some(w), Some(lattices)) = (&self.whole, self.data.buffers.get("lattices")) {
            self.groups.sky = Some(Source::of_a_piece(&self.data, &w.sky, lattices).group(device, "the sky's", &self.programs.shared[0], made::SHARED[0])?);
        }
        Ok(())
    }
    /// What a moment tells. False: its programs are not there yet.
    pub fn told(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, m: &Moment, shade: &world::pieces::shade::Shade) -> bool {
        let Some(w) = &mut self.whole else { return false };
        for (name, data) in [("fr", bytemuck::bytes_of(&*m.frame)), ("lattices", bytemuck::bytes_of(&m.lattices))] {
            if let Some(b) = self.data.buffers.get(name) {
                queue.write_buffer(b, 0, data);
            }
        }
        queue.write_buffer(&w.sky, 0, bytemuck::bytes_of(&*m.sky));
        queue.write_buffer(&self.draws, 0, bytemuck::bytes_of(&m.see));
        write(queue, &w.airs, bytemuck::bytes_of(&m.airs));
        self.climbed |= m.frame.u_farAir.w > 0.5;
        if shade.draws && !w.shade.draw(queue, encoder, &self.programs, &self.groups.shared, &self.data, shade) {
            return false;
        }
        let lights = m.frame.u_auroraOn;
        self.northern = lights.x > 0.0 && lights.y > 0.0;
        if lights.x > 0.0 && !w.aurora.draw(encoder, &self.programs, &self.groups) {
            return false;
        }
        if let Some((none, _)) = self.groups.own.get("paint") {
            w.paint.draw(encoder, &self.programs, &self.groups.shared, none);
        }
        w.tables.draw(queue, encoder, &self.programs, &self.groups, m)
    }
    /// Once the frame is the card's: what it is to send back asked for; what has come since, taken.
    pub fn sent(&mut self, back: &mut Back) {
        if let Some(w) = &mut self.whole {
            w.tables.sent();
            w.tables.back(back);
            w.paint.sent();
            if let Some(means) = w.paint.back() {
                back.ground = Some(means);
            }
        }
    }
    /// Its squares as they are, the pieces it lacked made, those seen this beat in their place. False: its programs are not there yet.
    pub fn land(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, p: &Placed, squares: &Squares, land: &Land) -> bool {
        let Some(g) = &mut self.ground else { return true };
        g.squares(queue, squares);
        let by = Makes { programs: &self.programs, shared: &self.groups.shared, own: &self.groups.own };
        if !land.making.is_empty() && !g.make(queue, encoder, &by, p, &land.making) {
            return false;
        }
        let index = (self.given.index.len() / 2) as u32;
        if !land.paging.is_empty() && !g.pages.make(queue, encoder, (&self.programs, &self.groups, &self.data), index, &land.paging) {
            return false;
        }
        ground::quarters(queue, &self.data, land);
        (self.given.near, self.given.fine, self.given.all) = (land.near as u32, land.fine as u32, land.quarters.len() as u32);
        true
    }

    /// Another view's numbers in the place of this one's.
    pub fn give(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, given: Given) -> Result<(), String> {
        if given.kind != self.given.kind || given.has_near() != self.given.has_near() {
            return Err("another kind of world, or of view: it must be opened anew".into());
        }
        let data = Data::new(device, queue, &given)?;
        self.groups = grouped(device, &self.programs, &Source { data: &data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, but: None })?;
        (self.given, self.data) = (given, data);
        if let Some((eye, _)) = self.eye.take() {
            self.look(queue, &Packet { eye });
        }
        Ok(())
    }

    /// The shaders' tables given anew: no program is made again for them.
    pub fn tables(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        if let Some(b) = self.data.buffers.get("tables").filter(|_| bytes.len() == made::TABLES.len()) {
            queue.write_buffer(b, 0, bytes);
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) -> Result<(), String> {
        if size != self.pictures.size && size[0] > 0 && size[1] > 0 {
            self.pictures = Pictures::new(device, queue, size).ok_or("no pictures")?;
            if let Some(w) = &mut self.whole {
                w.aurora = Aurora::new(device, &mut self.data, size);
            }
            self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, but: None })?;
            self.sky_group(device)?;
        }
        Ok(())
    }

    /// The numbers the view was given with; how its nearest part was seen.
    pub fn numbers(&self) -> &made::Frame {
        &self.given.frame
    }
    pub fn sees(&self) -> &[f32; 16] {
        &self.given.see
    }
    /// The eye the view was given with.
    pub fn first_eye(&self) -> Eye {
        eye::of(&self.given.see)
    }
    /// How high it was over its sea's level, m.
    pub fn height(&self) -> f32 {
        self.given.frame.u_globe.y * self.given.world.R_
    }
    pub fn size(&self) -> [u32; 2] {
        self.pictures.size
    }
    /// Its ground's textures, once it is a world drawn whole.
    pub fn painted(&self) -> Option<&wgpu::Texture> {
        self.whole.as_ref().map(|w| w.paint.texture())
    }
    /// What the view's data and the frame's pictures take on the card, bytes.
    pub fn bytes(&self) -> [u64; 2] {
        [self.data.bytes, self.pictures.bytes]
    }
    /// The view as it was last drawn, its first row the lowest.
    pub fn picture(&self) -> &wgpu::Texture {
        &self.pictures.view
    }

    /// Seen from there on: the pieces, what they are lit and coloured by as the eye's place changes it, the sky's ways.
    pub fn look(&mut self, queue: &wgpu::Queue, p: &Packet) {
        let size = self.pictures.size;
        if self.eye == Some((p.eye, size)) {
            return;
        }
        let was = self.eye.map(|(e, _)| e.at);
        self.eye = Some((p.eye, size));
        self.arena.empty();
        let climbed = was != Some(p.eye.at);
        let mut frame = *self.given.frame;
        let moved = moved(&self.arena, &self.given, &p.eye, size[1] as f32 / size[0] as f32, climbed, &mut frame);
        queue.write_buffer(&self.draws, 0, bytemuck::bytes_of(&moved.see));
        if let Some(b) = self.data.buffers.get("fr") {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&frame));
        }
        if let Some(pieces) = moved.pieces {
            queue.write_buffer(&self.data.pieces, 0, bytemuck::cast_slice(pieces));
        }
        self.climbed |= climbed;
    }
}

fn moved<'a>(arena: &'a Arena, g: &Given, eye: &Eye, tall: f32, climbed: bool, frame: &mut made::Frame) -> Moved<'a> {
    let see = eye::see(eye, tall);
    frame.u_way = bytemuck::cast::<[f32; 12], [Pad; 3]>(eye::way(eye, tall));
    if eye.at == [0.0; 3] {
        return Moved { see, pieces: climbed.then(|| &*arena.list(g.pieces.len(), |k| g.pieces[k])) };
    }
    // (The pieces moved the other way, and back where their places on the planet are read from.)
    let f = &g.frame.u_eyeFrame;
    let by =
        |a: V3<f32>, b: V3<f32>, c: V3<f32>| [a.x, a.y, a.z].into_iter().zip([b.x, b.y, b.z]).zip([c.x, c.y, c.z]).map(|((a, b), c)| a * eye.at[0] + b * eye.at[1] + c * eye.at[2]);
    let mut way = [0.0; 3];
    for (w, v) in way.iter_mut().zip(by(f[0].v, f[1].v, f[2].v)) {
        *w = v;
    }
    let radius = g.world.R_;
    frame.u_lift = V3 { x: frame.u_lift.x + way[0], y: frame.u_lift.y + way[1], z: frame.u_lift.z + way[2] };
    frame.u_globe.y += eye.at[1] / radius;
    let [near, far] = eye::air_reach(frame.u_globe.y * radius, radius);
    frame.u_farAir = V4 { x: near, y: far, ..frame.u_farAir };
    let one = |k: usize| {
        let mut p = g.pieces[k];
        (0..3).for_each(|i| p[12 + i] -= way[i]);
        p
    };
    Moved { see, pieces: climbed.then(|| &*arena.list(g.pieces.len(), one)) }
}

fn grouped(device: &wgpu::Device, p: &Programs, from: &Source<'_>) -> Result<Groups, String> {
    let shared = |g: usize| from.group(device, "shared", &p.shared[g], made::SHARED[g]);
    let mut own = HashMap::new();
    for s in &p.slots {
        if !own.contains_key(s.base) {
            own.insert(s.base, (from.group(device, s.base, &p.own[s.base], s.program.own)?, s.program.own.iter().any(|b| b.what == What::Draw)));
        }
    }
    Ok(Groups { shared: [shared(0)?, shared(1)?, shared(2)?], sky: None, own })
}
fn picture(device: &wgpu::Device, queue: &wgpu::Queue, name: &str, [width, height]: [u32; 2], format: wgpu::TextureFormat, data: &[u8]) -> wgpu::Texture {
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
fn write(queue: &wgpu::Queue, t: &wgpu::Texture, data: &[u8]) {
    let each = t.format().block_copy_size(None).unwrap_or(4);
    queue.write_texture(t.as_image_copy(), data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(t.width() * each), rows_per_image: None }, t.size());
}
