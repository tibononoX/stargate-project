//! The puddle jumper, on the card: its meshes laid once (16 numbers a corner, triangles of 32 bits), then each of today's draw calls
//! (forms::jumper::told) a block of its own (`shp`), each its own group: into its own picture of the sun's depth, into the scene's sun map, or
//! into the view among the things, where its glass and its glows come after what is solid (`ship.wgsl`).
use std::collections::HashMap;

use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::{What, made};
use crate::groups::{Holds, Source};
use crate::programs::Made;

/// Its block, its pictures, as the shaders name them; its sun picture's side, px; its glyphs' picture (forms::jumper::told `GLYPH_BOX`).
pub const BLOCK: &str = "shp";
pub const SUN: &str = "u_sunDeep";
pub const GLYPHS: &str = "u_glyphs";
/// How open the places by it are to the light all round (forms::nooks, `nooks.wgsl`): its own picture of three ways, where it has one.
pub const NOOKS: &str = "u_nooks";
/// The soft noise what lies on it goes by, and on the gate (`forms::soft`, `soft.wgsl`): given with the rocks' grain (`strewn::Grain`), carried with it from world to world.
pub(crate) const SOFT: &str = "u_soft";
/// What lays its depth, before `ship` lights it.
const EARLY: &str = "ship_early";
pub const SUN_PX: u32 = 2048;
pub const GLYPHS_PX: [u32; 2] = [2048, 1756];

/// Where a draw goes: its own picture from the sun, one of the scene's sun maps (`suns::NEAR`, `suns::BESIDE`), the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Onto {
    Sun,
    Cast(usize),
    View,
}
#[derive(Clone)]
struct Laid {
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    count: u32,
}
/// A ship at one level on the card: its meshes, each by its own number, and the glyphs' picture, one for all ships. Made on any thread; kept, any scene is given it in no time.
#[derive(Clone)]
pub struct Given {
    meshes: Vec<(usize, Laid)>,
    glyphs: wgpu::TextureView,
}
impl Given {
    /// `had`: the glyphs' picture where a scene has it (`Scene::ship_glyphs`), else its bytes as `with_smaller` leaves them.
    pub fn made((device, queue): (&wgpu::Device, &crate::writes::Queue), meshes: &[(usize, Vec<f32>, Vec<u32>)], had: Result<wgpu::TextureView, &[u8]>) -> Given {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let meshes = meshes.iter().map(|(k, corners, triangles)| {
            // (A mesh of no triangles has a corner of nothing, never drawn.)
            let (c, t): (&[f32], &[u32]) = if triangles.is_empty() { (&[0.0; 16], &[0, 0, 0]) } else { (corners, triangles) };
            (*k, Laid { corners: buffer("a jumper's corners", bytemuck::cast_slice(c), wgpu::BufferUsages::VERTEX), triangles: buffer("a jumper's triangles", bytemuck::cast_slice(t), wgpu::BufferUsages::INDEX), count: triangles.len() as u32 })
        });
        let glyphs = had.unwrap_or_else(|bytes| {
            let d = picture("the jumper's glyphs", GLYPHS_PX, wgpu::TextureFormat::Rg8Unorm, glyph_levels(), wgpu::TextureUsages::TEXTURE_BINDING);
            device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::LayerMajor, bytes).create_view(&Default::default())
        });
        Given { meshes: meshes.collect(), glyphs }
    }
}
fn picture(label: &str, [width, height]: [u32; 2], format: wgpu::TextureFormat, mip_level_count: u32, usage: wgpu::TextureUsages) -> wgpu::TextureDescriptor<'_> {
    wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None }
}
/// How open the places by a ship are, on the card: so wide, high and deep, four bytes a place. Made on any thread.
pub fn nooks((device, queue): (&wgpu::Device, &crate::writes::Queue), [width, height, depth_or_array_layers]: [u32; 3], bytes: &[u8]) -> wgpu::TextureView {
    let of = picture("a ship's nooks", [width, height], wgpu::TextureFormat::Rgba8Unorm, 1, wgpu::TextureUsages::TEXTURE_BINDING);
    let of = wgpu::TextureDescriptor { size: wgpu::Extent3d { width, height, depth_or_array_layers }, dimension: wgpu::TextureDimension::D3, ..of };
    let of = wgpu::TextureDescriptor { usage: of.usage | wgpu::TextureUsages::COPY_DST, ..of };
    device.create_texture_with_data(queue, &of, wgpu::util::TextureDataOrder::LayerMajor, bytes).create_view(&Default::default())
}
fn glyph_levels() -> u32 {
    32 - GLYPHS_PX[0].max(GLYPHS_PX[1]).leading_zeros()
}
/// The glyphs' picture, two bytes a pixel, with its smaller sizes after it.
pub fn with_smaller(first: &[u8]) -> Vec<u8> {
    halved(first, GLYPHS_PX, glyph_levels())
}
#[derive(Clone, Copy)]
struct Drawn {
    program: &'static str,
    slot: usize,
    mesh: usize,
}
#[derive(Default)]
pub struct Ship {
    meshes: HashMap<usize, Laid>,
    /// A block a draw, made as many are asked for; each program's group for each.
    slots: Vec<wgpu::Buffer>,
    groups: HashMap<(&'static str, usize), (wgpu::BindGroup, bool)>,
    /// What each program's groups hold but their own block: they are made again only once that is another. Those still to be made of the draws it had in
    /// the scene that hands it over (`carried.rs`).
    holds: HashMap<&'static str, Holds>,
    owed: Vec<(&'static str, usize)>,
    used: usize,
    /// Its own picture from the sun; what is drawn now into it, the sun map, the view.
    sun: Option<wgpu::TextureView>,
    /// How open the places by it are: none, all of it is.
    nooks: Option<wgpu::TextureView>,
    pending: Vec<(Onto, Drawn)>,
    view: Vec<Drawn>,
    /// Those being sent, kept from one time to the next.
    sent: Vec<Drawn>,
    /// Its block as who is in it is told it (`person.rs`): what its first draw into the view was, this frame.
    aboard: Option<wgpu::Buffer>,
    /// What holds it all, its least corner and its greatest in its own frame, m; and how surely it stands as the sun's near map has it, 0 to 1.
    stands: ([[f32; 3]; 2], f32),
    /// What it bears of the places it stood in (`ship_worn.wgsl`).
    worn: [[[f32; 4]; 4]; 2],
    scars: [f32; 4],
    /// Whether the person is in it, lit as it is within; whether it goes with the one who plays.
    his: bool,
    with: bool,
}
impl Ship {
    /// As another scene has it on the card: its meshes, its picture from the sun, its block and its draws' own (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Ship) {
        if from.sun.is_some() {
            (self.meshes, self.sun, self.nooks, self.aboard) = (from.meshes.clone(), from.sun.clone(), from.nooks.clone(), from.aboard.clone());
            self.slots.extend(from.slots.iter().skip(self.slots.len()).cloned());
            self.owed.clear();
            self.owed.extend(from.groups.keys().filter(|k| !self.groups.contains_key(*k)));
        }
    }
    fn laid(&self, p: &mut wgpu::RenderPass<'_>, d: &Drawn, program: &'static str) {
        let (Some(m), Some((group, draw))) = (self.meshes.get(&d.mesh), self.groups.get(&(program, d.slot))) else { return };
        p.set_bind_group(3, group, if *draw { &[0] } else { &[] });
        p.set_vertex_buffer(0, m.corners.slice(..));
        p.set_index_buffer(m.triangles.slice(..), wgpu::IndexFormat::Uint32);
        p.draw_indexed(0..m.count, 0, 0..1);
    }
    /// One of its meshes on the card: its corners, its triangles, how many numbers those are.
    pub(crate) fn mesh(&self, k: usize) -> Option<(&wgpu::Buffer, &wgpu::Buffer, u32)> {
        self.meshes.get(&k).map(|m| (&m.corners, &m.triangles, m.count))
    }
    pub(crate) fn goes_with_him(&self) -> bool {
        self.with
    }
    /// Its draws into the view by this program, in today's order.
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, program: &str) {
        // (Its depth first, then its light: the same draws, each program's own group.)
        let early = program == EARLY;
        for d in self.view.iter().filter(|d| d.program == if early { "ship" } else { program }) {
            self.laid(p, d, if early { EARLY } else { d.program });
        }
    }
}

impl crate::scene::Scene {
    /// A level of it given, and its own picture from the sun made: from then on its programs have their block. The glyphs' picture is the first one's given.
    pub fn ship_put(&mut self, device: &wgpu::Device, given: &Given) -> Result<(), String> {
        self.ship.meshes.extend(given.meshes.iter().map(|(k, laid)| (*k, laid.clone())));
        if self.ship.sun.is_some() {
            return Ok(());
        }
        self.ship_block(device);
        let sun = device.create_texture(&picture("the jumper's sun", [SUN_PX; 2], crate::shade::FORMAT, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING));
        let first = self.ship_glyphs().is_none();
        if first {
            self.data.pictures.insert(GLYPHS.into(), given.glyphs.clone());
        }
        self.ship.sun = Some(sun.create_view(&Default::default()));
        if first { self.regroup(device) } else { Ok(()) }
    }
    /// The glyphs' picture, where a ship has been given. (Not the blank one a scene begins with, `Given::empty`: taken for it, no ship had its signs.)
    pub fn ship_glyphs(&self) -> Option<wgpu::TextureView> {
        self.data.pictures.get(GLYPHS).filter(|v| [v.texture().width(), v.texture().height()] == GLYPHS_PX).cloned()
    }
    /// How open the places by it are (`nooks`), given: the draws it has are made anew by it, once.
    pub fn ship_nooks(&mut self, device: &wgpu::Device, of: &wgpu::TextureView) -> Result<(), String> {
        if self.ship.nooks.as_ref() == Some(of) {
            return Ok(());
        }
        self.ship.nooks = Some(of.clone());
        self.one_regrouped(device)
    }
    /// Whether its meshes are.
    pub fn ship_has(&self) -> bool {
        !self.ship.meshes.is_empty() && self.ship.sun.is_some()
    }
    /// One of the ships in turn, for all that is asked of it here till another is: the jumper is 0, any other its own number (`desk::shipped`). Between frames the jumper.
    pub fn ship_in_turn(&mut self, k: usize) {
        if self.in_turn > 0 {
            core::mem::swap(&mut self.ship, &mut self.moored[self.in_turn - 1]);
        }
        while self.moored.len() < k {
            self.moored.push(Ship::default());
        }
        if k > 0 {
            core::mem::swap(&mut self.ship, &mut self.moored[k - 1]);
        }
        self.in_turn = k;
    }
    /// How many there have been.
    pub fn ships(&self) -> usize {
        self.moored.len() + 1
    }
    /// Its own pictures by their names, while a group of a draw of its own is made: that from the sun (what the name had: that of whom he is in, `ship_lights_him`), and its nooks'.
    fn own_named(&mut self) -> [(&'static str, Option<wgpu::TextureView>); 2] {
        let own = [(SUN, self.ship.sun.clone()), (NOOKS, self.ship.nooks.clone())];
        own.map(|(name, v)| (name, v.and_then(|v| self.data.pictures.insert(name.into(), v))))
    }
    fn own_back(&mut self, first: [(&'static str, Option<wgpu::TextureView>); 2]) {
        for (name, v) in first {
            if let Some(v) = v {
                self.data.pictures.insert(name.into(), v);
            }
        }
    }
    fn ship_slot(&mut self, device: &wgpu::Device, k: usize) {
        self.ship_block(device);
        while self.ship.slots.len() <= k {
            let b = self.ship_buffer(device);
            self.ship.slots.push(b);
        }
    }
    fn ship_buffer(&mut self, device: &wgpu::Device) -> wgpu::Buffer {
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<made::Ship>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.data.bytes += d.size;
        device.create_buffer(&d)
    }
    /// Its block and its own picture from the sun, there by their names whether there is a jumper or not: the person's program reads both, for who is in it.
    pub(crate) fn ship_block(&mut self, device: &wgpu::Device) {
        // (By those names is the jumper's, whichever is in turn.)
        if self.in_turn > 0 {
            let k = self.in_turn;
            self.ship_in_turn(0);
            self.ship_block(device);
            return self.ship_in_turn(k);
        }
        if self.ship.aboard.is_none() {
            self.ship.aboard = Some(self.ship_buffer(device));
        }
        if let Some(b) = self.ship.aboard.as_ref().filter(|_| !self.data.buffers.contains_key(BLOCK)) {
            self.data.buffers.insert(BLOCK.into(), b.clone());
        }
        // (Of three ways, whatever the point a scene begins with is.)
        if self.data.pictures.get(NOOKS).is_none_or(|v| v.texture().dimension() != wgpu::TextureDimension::D3) {
            let of = wgpu::TextureDescriptor { dimension: wgpu::TextureDimension::D3, ..picture("no ship's nooks", [1; 2], wgpu::TextureFormat::Rgba8Unorm, 1, wgpu::TextureUsages::TEXTURE_BINDING) };
            self.data.pictures.insert(NOOKS.into(), device.create_texture(&of).create_view(&Default::default()));
        }
        if !self.data.pictures.contains_key(SUN) {
            let d = wgpu::TextureDescriptor {
                label: Some("no jumper's sun"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: crate::shade::FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            };
            let sun = self.ship.sun.clone().unwrap_or_else(|| device.create_texture(&d).create_view(&Default::default()));
            self.data.pictures.insert(SUN.into(), sun);
        }
    }
    /// Told before its draws: what holds it all, and how surely it stands as it was drawn into the sun's near map.
    pub fn ship_stands(&mut self, holds: [[f64; 3]; 2], still: f32) {
        self.ship.stands = (holds.map(|c| c.map(|v| v as f32)), still);
    }
    /// Told before its draws: what lies on it, its film, its moss, its dust, its cold, then the same of its pods, folded away but in flight; the marks it keeps for good (`ship_aged.wgsl`).
    pub fn ship_worn(&mut self, worn: [[[f32; 4]; 4]; 2], scars: [f32; 4]) {
        (self.ship.worn, self.ship.scars) = (worn, scars);
    }
    /// Whether who one plays is in it: he is lit by its block (by the jumper's, in none); whether it is the one that goes with him. Told of each before any is drawn.
    pub fn ship_has_him(&mut self, his: bool, with: bool) {
        (self.ship.his, self.ship.with) = (his, with);
    }
    /// Whom he is in shades him as it does its own cabin: by its own picture from the sun, whichever of them it is. (The first one's till 2026-12-29: in any other he was
    /// lit through its walls.) All told `ship_has_him`; his program's group is made again only as he goes from one to another.
    pub fn ship_lights_him(&mut self, device: &wgpu::Device) -> Result<(), String> {
        const HIS: &str = "person";
        let Some(sun) = self.his_ship().and_then(|s| s.sun.clone()).filter(|_| !self.ship_shades_him()) else { return Ok(()) };
        self.data.pictures.insert(SUN.into(), sun);
        let (Some(layout), Some(binds), Some(was)) = (self.programs.own.get(HIS), self.programs.binds.get(HIS), self.groups.own.get_mut(HIS)) else { return Ok(()) };
        was.0 = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] }.group(device, HIS, layout, binds)?;
        Ok(())
    }
    fn his_ship(&self) -> Option<&Ship> {
        core::iter::once(&self.ship).chain(&self.moored).find(|s| s.his)
    }
    /// Whether it is so: the picture he is shaded by is that of the one he is in (in none: no matter which).
    pub fn ship_shades_him(&self) -> bool {
        self.his_ship().and_then(|s| s.sun.as_ref()).is_none_or(|sun| self.data.pictures.get(SUN) == Some(sun))
    }
    /// A frame begun: none of its draws are there yet (but none: it is not here).
    pub fn ship_begun(&mut self) {
        self.ship.used = 0;
        self.ship.pending.clear();
        self.ship.view.clear();
    }
    /// The draws of one of its programs into the view let go, this frame: what lies behind them seen as it is without them (`desk/tests/by_the_gate/windshield.rs`).
    pub fn ship_left(&mut self, program: &str) {
        self.ship.view.retain(|d| d.program != program);
    }
    /// One of today's draw calls: by this program, of this mesh, told so (today's names), into that.
    pub fn ship_drawn(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), program: &'static str, mesh: usize, told: &[(&str, Vec<f32>)], onto: Onto) -> Result<(), String> {
        let slot = self.ship.used;
        self.ship.used += 1;
        self.ship_slot(device, slot);
        let mut block: made::Ship = bytemuck::Zeroable::zeroed();
        for (name, v) in told {
            crate::gate::lay(bytemuck::bytes_of_mut(&mut block), made::Ship::PARTS, name, v, false);
        }
        let (holds, still) = self.ship.stands;
        // (Beside its corners: how surely it stands; whether it goes with the one who plays.)
        for (to, (c, w)) in block.u_holds.iter_mut().zip(holds.into_iter().zip([still, if self.ship.with { 1.0 } else { 0.0 }])) {
            *to = [c[0], c[1], c[2], w].into();
        }
        let [on, podded] = self.ship.worn;
        for (to, v) in block.u_worn.iter_mut().zip(on).chain(block.u_podded.iter_mut().zip(podded)) {
            *to = v.into();
        }
        block.u_scars = self.ship.scars.into();
        queue.put(&self.ship.slots[slot], 0, bytemuck::bytes_of(&block));
        // (The jumper's is what he reads where he is in none.)
        let his = if self.in_turn > 0 { self.data.buffers.get(BLOCK).filter(|_| self.ship.his) } else { self.ship.aboard.as_ref().filter(|_| self.moored.iter().all(|s| !s.his)) };
        if let Some(b) = his.filter(|_| onto == Onto::View && self.ship.view.is_empty()) {
            queue.put(b, 0, bytemuck::bytes_of(&block));
        }
        for program in [program, EARLY].into_iter().take(if program == "ship" { 2 } else { 1 }) {
            if !self.ship.groups.contains_key(&(program, slot)) {
                self.ship_grouped(device, (program, slot))?;
            }
        }
        let drawn = Drawn { program, slot, mesh };
        if onto == Onto::View { self.ship.view.push(drawn) } else { self.ship.pending.push((onto, drawn)) }
        Ok(())
    }
    /// The group of a draw of its own, made.
    fn ship_grouped(&mut self, device: &wgpu::Device, (program, slot): (&'static str, usize)) -> Result<(), String> {
        // (Its block by that name is this draw's own while its group is made, and its own pictures.)
        let named = self.own_named();
        let first = self.data.buffers.insert(BLOCK.into(), self.ship.slots[slot].clone());
        let made = match (self.programs.own.get(program), self.programs.binds.get(program)) {
            (Some(layout), Some(binds)) => {
                let source = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] };
                self.ship.holds.entry(program).or_insert_with(|| source.holds(binds, BLOCK));
                source.group(device, program, layout, binds).map(|g| (g, binds.iter().any(|b| b.what == What::Draw)))
            }
            _ => Err(format!("{program}: no such program")),
        };
        if let Some(b) = first {
            self.data.buffers.insert(BLOCK.into(), b);
        }
        self.own_back(named);
        self.ship.groups.insert((program, slot), made?);
        Ok(())
    }
    /// Those made again that hold what is another now (the sun's picture, made after its first draws are listed), of all the ships.
    pub(crate) fn ship_regrouped(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let mut done = Ok(());
        for k in 0..self.ships() {
            self.ship_in_turn(k);
            done = done.and(self.one_regrouped(device));
        }
        self.ship_in_turn(0);
        done
    }
    fn one_regrouped(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let named = self.own_named();
        let mut all: Vec<_> = self.ship.groups.keys().copied().collect();
        all.sort_unstable();
        let source = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] };
        let (mut of, mut same) = ("", false);
        let holds = &mut self.ship.holds;
        all.retain(|&(program, _)| {
            if program != of {
                let now = self.programs.binds.get(program).map(|b| source.holds(b, BLOCK));
                (of, same) = (program, now.as_ref().is_some_and(|h| holds.get(program) == Some(h)));
                if let Some(h) = now {
                    holds.insert(program, h);
                }
            }
            !same
        });
        self.own_back(named);
        all.into_iter().try_for_each(|of| self.ship_grouped(device, of))
    }
    /// Some of the draws it had in the scene that hands it over got ready here, `most` a frame: made in the first frame over another world, they took 17 ms
    /// of it (2026-12-26); the others after it. True: none is left.
    pub fn ship_ahead(&mut self, device: &wgpu::Device, most: usize) -> Result<bool, String> {
        let owes = if self.ship.owed.is_empty() { self.moored.iter().position(|s| !s.owed.is_empty()).map_or(0, |k| k + 1) } else { 0 };
        self.ship_in_turn(owes);
        let made = self.one_ahead(device, most);
        self.ship_in_turn(0);
        made?;
        Ok(!self.ship_owes())
    }
    fn one_ahead(&mut self, device: &wgpu::Device, most: usize) -> Result<(), String> {
        for _ in 0..most {
            let Some(of) = self.ship.owed.pop() else { break };
            if of.1 < self.ship.slots.len() && !self.ship.groups.contains_key(&of) {
                self.ship_grouped(device, of)?;
            }
        }
        Ok(())
    }
    /// Whether some are left to be got ready so.
    pub fn ship_owes(&self) -> bool {
        !(self.ship.owed.is_empty() && self.moored.iter().all(|s| s.owed.is_empty()))
    }
    /// What was drawn into its own picture from the sun (`clear`: that picture emptied first), or into the sun's near map, sent to the card.
    pub fn ship_sent(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), onto: Onto, clear: bool) {
        queue.within(device, |encoder| self.ship_laid(encoder, onto, clear));
    }
    /// The same into a sending begun.
    pub(crate) fn ship_laid(&mut self, encoder: &mut wgpu::CommandEncoder, onto: Onto, clear: bool) {
        let mut pending = core::mem::take(&mut self.ship.sent);
        pending.clear();
        pending.extend(self.ship.pending.iter().filter(|(o, _)| *o == onto).map(|(_, d)| *d));
        self.ship.pending.retain(|(o, _)| *o != onto);
        let program = if onto == Onto::Sun { "shipSun" } else { "shipShade" };
        let target = match onto {
            Onto::Sun => self.ship.sun.clone(),
            Onto::Cast(k) => self.suns.as_ref().map(|s| s.maps[k].clone()),
            Onto::View => None,
        };
        let (Some(target), Some(Made::Draws(pipeline))) = (target, self.programs.get(program, None)) else {
            self.ship.sent = pending;
            return;
        };
        {
            let load = if clear { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load };
            let depth = wgpu::RenderPassDepthStencilAttachment { view: &target, depth_ops: Some(wgpu::Operations { load, store: wgpu::StoreOp::Store }), stencil_ops: None };
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the jumper from the sun"), depth_stencil_attachment: Some(depth), ..Default::default() });
            p.set_pipeline(pipeline);
            for (g, shared) in self.groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            for d in &pending {
                self.ship.laid(&mut p, d, program);
            }
        }
        self.ship.sent = pending;
    }
}
/// A picture of two bytes a pixel with its smaller sizes after it, each pixel the mean of the four over it.
fn halved(first: &[u8], [w, h]: [u32; 2], levels: u32) -> Vec<u8> {
    let (mut all, mut from, mut size) = (vec![0u8; 2 * (w * h) as usize], 0usize, [w as usize, h as usize]);
    let given = first.len().min(all.len());
    all[..given].copy_from_slice(&first[..given]);
    for _ in 1..levels {
        let next = [(size[0] / 2).max(1), (size[1] / 2).max(1)];
        let at = |x: usize, y: usize, c: usize| u32::from(all[from + 2 * (y.min(size[1] - 1) * size[0] + x.min(size[0] - 1)) + c]);
        let level: Vec<u8> = (0..2 * next[0] * next[1])
            .map(|k| {
                let (x, y, c) = (2 * (k / 2 % next[0]), 2 * (k / 2 / next[0]), k % 2);
                ((at(x, y, c) + at(x + 1, y, c) + at(x, y + 1, c) + at(x + 1, y + 1, c) + 2) / 4) as u8
            })
            .collect();
        from += 2 * size[0] * size[1];
        all.extend(level);
        size = next;
    }
    all
}
