use std::collections::HashMap;

use base::arena::Arena;
use base::bytemuck;
use base::jobs::Pool;
use base::num::{Pad, V3, V4};
use packet::{Eye, Packet};
use world::pieces::Land;
use world::worlds::{Placed, Squares};

use crate::bound::{What, made};
use crate::data::Data;
use crate::eye;
use crate::given::{Given, Piece};
use crate::ground::{self, Ground, Makes};
use crate::groups::{Groups, Source};
use crate::list::{FRAME, Res, needed};
use crate::pictures::Pictures;
use crate::programs::{Programs, Trust};

/// The smallest step from one draw's numbers to the next.
pub(crate) const STEP: u64 = 256;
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
    /// The passes that run: with a screen to show it on, and without.
    pub(crate) runs: [Vec<bool>; 2],
    arena: Arena,
    /// The land made here, in the place of the view's own.
    ground: Option<Ground>,
}

/// What changes on the card as the eye moves, worked out before any of it is told: nothing here asks the computer for memory.
struct Moved<'a> {
    sees: [[f32; 16]; 2],
    pieces: Option<&'a [Piece]>,
}

impl Scene {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, pool: &Pool, given: Given, screen: wgpu::TextureFormat, trust: Trust) -> Result<Scene, String> {
        if given.halves.len() > 2 {
            return Err("its depth is in more than two parts".into());
        }
        let mut programs = Programs::new(device, &given.kind, given.has_near(), screen);
        programs.ask(device, pool, &trust, None);
        let data = Data::new(device, queue, &given)?;
        let pictures = Pictures::new(device, queue, given.size).ok_or("no pictures")?;
        let draws = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("draws"),
            size: 2 * STEP,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let groups = grouped(device, &programs, &Source { data: &data, pictures: Some(&pictures), draws: Some(&draws), own: None })?;
        let runs = [Res::Screen, Res::View].map(|r| needed(FRAME, &[r]));
        let first = eye::of(&given.halves[0].see);
        let mut s = Scene { given, data, pictures, groups, draws, programs, trust, eye: None, climbed: false, runs, arena: Arena::new(ARENA), ground: None };
        let halves: Vec<[f32; 16]> = s.given.halves.iter().map(|h| h.see).collect();
        for (k, see) in halves.iter().enumerate() {
            queue.write_buffer(&s.draws, STEP * k as u64, bytemuck::bytes_of(see));
        }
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
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None })?;
        Ok(())
    }
    /// Its squares as they are, the pieces it lacked made, those seen this beat in their place. False: its programs are not there yet.
    pub fn land(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, p: &Placed, squares: &Squares, land: &Land) -> bool {
        let Some(g) = &mut self.ground else { return true };
        g.squares(queue, squares);
        let by = Makes { programs: &self.programs, shared: &self.groups.shared, own: &self.groups.own };
        if !land.making.is_empty() && !g.make(queue, encoder, &by, p, &land.making) {
            return false;
        }
        ground::quarters(queue, &self.data, land);
        for h in &mut self.given.halves {
            (h.near, h.all) = (land.near as u32, land.quarters.len() as u32);
        }
        true
    }

    /// Another view's numbers in the place of this one's.
    pub fn give(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, given: Given) -> Result<(), String> {
        if given.kind != self.given.kind || given.has_near() != self.given.has_near() || given.halves.len() != self.given.halves.len() {
            return Err("another kind of world, or of view: it must be opened anew".into());
        }
        let data = Data::new(device, queue, &given)?;
        self.groups = grouped(device, &self.programs, &Source { data: &data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None })?;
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
            self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None })?;
        }
        Ok(())
    }

    /// The numbers the view was given with; how its nearest part was seen.
    pub fn numbers(&self) -> &made::Frame {
        &self.given.frame
    }
    pub fn sees(&self) -> &[f32; 16] {
        &self.given.halves[0].see
    }
    /// The eye the view was given with.
    pub fn first_eye(&self) -> Eye {
        eye::of(&self.given.halves[0].see)
    }
    /// How high it was over its sea's level, m.
    pub fn height(&self) -> f32 {
        self.given.frame.u_globe.y * self.given.world.R_
    }
    pub fn size(&self) -> [u32; 2] {
        self.pictures.size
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
        for (k, see) in moved.sees.iter().enumerate().take(self.given.halves.len()) {
            queue.write_buffer(&self.draws, STEP * k as u64, bytemuck::bytes_of(see));
        }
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
    let mut sees = [[0.0; 16]; 2];
    for (s, h) in sees.iter_mut().zip(&g.halves) {
        *s = eye::see(eye, &h.see, tall);
    }
    frame.u_way = bytemuck::cast::<[f32; 12], [Pad; 3]>(eye::way(eye, tall));
    if eye.at == [0.0; 3] {
        return Moved { sees, pieces: climbed.then(|| &*arena.list(g.pieces.len(), |k| g.pieces[k])) };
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
    Moved { sees, pieces: climbed.then(|| &*arena.list(g.pieces.len(), one)) }
}

fn grouped(device: &wgpu::Device, p: &Programs, from: &Source<'_>) -> Result<Groups, String> {
    let shared = |g: usize| from.group(device, "shared", &p.shared[g], made::SHARED[g]);
    let mut own = HashMap::new();
    for s in &p.slots {
        if !own.contains_key(s.base) {
            own.insert(s.base, (from.group(device, s.base, &p.own[s.base], s.program.own)?, s.program.own.iter().any(|b| b.what == What::Draw)));
        }
    }
    Ok(Groups { shared: [shared(0)?, shared(1)?, shared(2)?], own })
}
