//! The sun's maps of the trees, on the card: two squares of depths as the light sees them (`world::moment::suns` says where and when), the near trees
//! drawn into the first by their corners at their middle level, the far ones into the second by their pictures turned to the sun.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use base::bytemuck;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::{Made, Programs};
use crate::strewn::{Drawn, Lain, Lot, Things};
use crate::trees::{Run, Stood, Trees};

/// The maps as the shaders name them: the near one, the far one, the other sun's (`BESIDE`; a point till one is drawn).
pub const NAMES: [&str; 3] = ["u_sunMap", "u_sunMap2", "u_sunMap3"];
pub const NEAR: usize = 0;
pub const BESIDE: usize = 2;
/// `Scene::trees_shade_far`'s two: the far one, and the wide one round it, the second layer of the same picture.
pub const FAR: usize = 0;
pub const WIDE: usize = 1;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The programs what lies among the trees is drawn into a map by: those of a world's own kinds (`sown.rs`), its stones' (`stones.rs`).
const STREWN: [&str; 2] = ["sownShade", "stoneShade"];

/// The room, bytes, a map's trees and its things have from the first: more than a wood seen from a jumper asks for, so that it grows in no frame.
const ROOM: [u64; 2] = [1 << 22, 1 << 20];

pub struct Suns {
    pub(crate) maps: [wgpu::TextureView; 3],
    wide: wgpu::TextureView,
    /// Whether the other sun's is a map, no more a point.
    beside: bool,
    /// How the light sees the first two, as a draw's own block (the other sun's drawn as the near one is, by its things).
    sees: [wgpu::Buffer; 2],
    /// The near trees' program's own group, and the far ones': with none of the maps bound.
    groups: [wgpu::BindGroup; 2],
    /// The near trees standing in the first map, by runs: kept from beat to beat.
    places: Option<wgpu::Buffer>,
    /// What lies among them in each map: each of its programs' own group (`STREWN`), and the list of those lying in it.
    strewn: [[wgpu::BindGroup; 2]; 2],
    lain: [Option<wgpu::Buffer>; 2],
    /// Their own times on the card, once asked where it tells them (none where it does not).
    clock: Option<Option<Clock>>,
    /// The first map's drawing, or the other sun's, begun this beat and not sent yet; whether it is timed: what casts into it is drawn on in it
    /// (`Scene::casts`), all in one sending (one each took 4 ms of a frame flown fast, when it is drawn again at every beat: 2026-12-25).
    begun: Option<(wgpu::CommandEncoder, bool)>,
}

/// What of them is no world's own: the first two maps and the wide one, the lists of what stands and lies in them, their clock. Handed to the scene gone over to
/// (`Scene::suns_from`): made anew in the first frame over it, they took 14 ms of it (2026-12-26).
pub(crate) struct Left {
    maps: [wgpu::TextureView; 3],
    places: Option<wgpu::Buffer>,
    lain: [Option<wgpu::Buffer>; 2],
    clock: Option<Option<Clock>>,
}
/// Two marks a map on the card, each map's read back a few frames later; a map is timed again only once its last time is read.
struct Clock {
    set: wgpu::QuerySet,
    /// Where the marks are written out: each map's at 256 bytes (as resolving asks), then copied to be read.
    resolved: wgpu::Buffer,
    read: [wgpu::Buffer; 3],
    there: [Arc<AtomicBool>; 3],
    busy: [bool; 3],
    period: f64,
    /// The last time read of each map, ms.
    last: [Option<f64>; 3],
}

impl Clock {
    fn new(device: &wgpu::Device, queue: &crate::writes::Queue) -> Option<Clock> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("a sun's map's time"), size, usage, mapped_at_creation: false });
        Some(Clock {
            set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("the sun's maps' times"), ty: wgpu::QueryType::Timestamp, count: 6 }),
            resolved: buffer(768, wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: [0, 1, 2].map(|_| buffer(16, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST)),
            there: Default::default(),
            busy: [false; 3],
            period: f64::from(queue.get_timestamp_period()),
            last: [None; 3],
        })
    }
    /// Map `k`'s last time read, if it came; then whether it may be timed now.
    fn ready(&mut self, k: usize) -> bool {
        if self.busy[k] && self.there[k].swap(false, Ordering::AcqRel) {
            if let Ok(data) = self.read[k].slice(..).get_mapped_range() {
                let mark = |i: usize| data.get(8 * i..8 * i + 8).and_then(|b| b.try_into().ok()).map_or(0, u64::from_le_bytes);
                self.last[k] = Some(mark(1).saturating_sub(mark(0)) as f64 * self.period / 1e6);
            }
            self.read[k].unmap();
            self.busy[k] = false;
        }
        !self.busy[k]
    }
    fn writes(&self, k: usize) -> wgpu::RenderPassTimestampWrites<'_> {
        let k = 2 * k as u32;
        wgpu::RenderPassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: Some(k + 1) }
    }
    /// After map `k`'s pass: its marks written out to be read.
    fn resolve(&self, encoder: &mut wgpu::CommandEncoder, k: usize) {
        let (at, from) = (256 * k as u64, 2 * k as u32);
        encoder.resolve_query_set(&self.set, from..from + 2, &self.resolved, at);
        encoder.copy_buffer_to_buffer(&self.resolved, at, &self.read[k], 0, 16);
    }
    /// Its answer asked for, once it is sent.
    fn asked(&mut self, k: usize) -> Box<dyn FnOnce() + Send> {
        self.busy[k] = true;
        let (there, read) = (self.there[k].clone(), self.read[k].clone());
        Box::new(move || read.slice(..).map_async(wgpu::MapMode::Read, move |ok| there.store(ok.is_ok(), Ordering::Release)))
    }
}
fn picture(device: &wgpu::Device, side: u32, layers: u32) -> wgpu::Texture {
    use wgpu::TextureUsages as T;
    device.create_texture(&wgpu::TextureDescriptor {
            label: Some("a sun's map"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: T::TEXTURE_BINDING | T::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
}
/// One layer of it, to draw into; or all of them (`None`), as the shaders read them.
fn layer(of: &wgpu::Texture, which: Option<u32>) -> wgpu::TextureView {
    let dimension = Some(if which.is_some() { wgpu::TextureViewDimension::D2 } else { wgpu::TextureViewDimension::D2Array });
    of.create_view(&wgpu::TextureViewDescriptor { dimension, base_array_layer: which.unwrap_or(0), array_layer_count: which.map(|_| 1), ..Default::default() })
}
/// Maps another world's shadows were in, as new ones are: nought all over.
fn emptied(device: &wgpu::Device, queue: &crate::writes::Queue, maps: &[wgpu::TextureView; 3]) {
    let mut encoder = device.create_command_encoder(&Default::default());
    for view in maps {
        let depth = wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None };
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a sun's map emptied"), depth_stencil_attachment: Some(depth), ..Default::default() });
    }
    queue.send(encoder.finish());
}
/// What lies in a map: those lying, by lots of a kind.
pub type Strewn<'a> = (&'a [Lain], &'a [Lot]);

impl Suns {
    /// Its maps put in `data`, of so many points a side, or those another scene had (`left`), emptied: the groups are to be made again after.
    pub(crate) fn new((device, queue): (&wgpu::Device, &crate::writes::Queue), programs: &Programs, data: &mut Data, points: [u32; 2], left: Option<Left>) -> Result<Suns, String> {
        use wgpu::BufferUsages as U;
        let none = layer(&picture(device, 1, 1), Some(0));
        let nones = layer(&picture(device, 1, 1), None);
        let left = left.filter(|l| [0, 1].iter().all(|k| l.maps[*k].texture().width() == points[*k]));
        let ([near, far, wide], places, lain, clock) = match left {
            Some(l) => {
                emptied(device, queue, &l.maps);
                (l.maps, l.places, l.lain, l.clock)
            }
            None => {
                let (near, far) = (picture(device, points[0], 1), picture(device, points[1], 2));
                ([layer(&near, Some(0)), layer(&far, Some(0)), layer(&far, Some(1))], None, [None, None], None)
            }
        };
        let maps = [near, far, none.clone()];
        let see = |_| device.create_buffer(&wgpu::BufferDescriptor { label: Some("how the light sees"), size: size_of::<made::Draw>() as u64, usage: U::UNIFORM | U::COPY_DST, mapped_at_creation: false });
        let sees = [0, 1].map(see);
        let but = [(NAMES[0], &none), (NAMES[1], &nones), (NAMES[2], &none)];
        let own = |name: &str| made::PROGRAMS.iter().find(|p| p.name == name).map(|p| p.own).ok_or(format!("no {name}"));
        let group = |k: usize, name: &'static str| Source { data, pictures: None, draws: Some(&sees[k]), own: None, numbers: &[], but: &but }.group(device, name, &programs.own[name], own(name)?);
        let groups = [group(0, "shady")?, group(1, "shadow")?];
        let strewn = [[group(0, STREWN[0])?, group(0, STREWN[1])?], [group(1, STREWN[0])?, group(1, STREWN[1])?]];
        for (name, map) in NAMES.iter().zip([maps[0].clone(), layer(maps[1].texture(), None), maps[2].clone()]) {
            data.pictures.insert((*name).to_string(), map);
        }
        Ok(Suns { maps, wide, beside: false, sees, groups, places, strewn, lain, clock, begun: None })
    }
    /// What the scene gone over to may have of it.
    fn left(self) -> Left {
        let [near, far, _] = self.maps;
        Left { maps: [near, far, self.wide], places: self.places, lain: self.lain, clock: self.clock }
    }

    /// Those lying in a map told to the card.
    fn lie(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, k: usize, lying: &[Lain]) {
        let bytes: &[u8] = bytemuck::cast_slice(lying);
        if self.lain[k].as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.lain[k] = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the things in a sun's map"),
                size: (bytes.len() as u64).next_power_of_two().max(ROOM[1]),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = self.lain[k].as_ref().filter(|_| !bytes.is_empty()) {
            queue.put(b, 0, bytes);
        }
    }
    /// And drawn into it: those of the world's own kinds, then its stones; none where their programs are not there yet.
    fn strew(&self, p: &mut wgpu::RenderPass<'_>, (programs, shared, things): (&Programs, &[wgpu::BindGroup; 3], &Things), k: usize, lots: &[Lot]) {
        let Some(lain) = &self.lain[k] else { return };
        for (which, name) in STREWN.into_iter().enumerate() {
            let Some(Made::Draws(program)) = programs.get(name, None) else { continue };
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.strewn[k][which], &[0]);
            things.draw_with(p, Drawn::of(name), lain, lots);
        }
    }

    /// Map `k`'s pass, timed when its clock is free (`timed`).
    fn pass<'a>(&self, encoder: &'a mut wgpu::CommandEncoder, k: usize, timed: bool) -> wgpu::RenderPass<'a> {
        let view = if k == BESIDE + 1 { &self.wide } else { &self.maps[k] };
        let depth = wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None };
        let timestamp_writes = self.clock.as_ref().and_then(Option::as_ref).filter(|_| timed).map(|c| c.writes(k.min(2)));
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a sun's map"), depth_stencil_attachment: Some(depth), timestamp_writes, ..Default::default() })
    }
    /// Before map `k` is drawn: its clock made once, its last time read; whether this drawing is timed.
    fn timing(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), k: usize) -> bool {
        self.clock.get_or_insert_with(|| Clock::new(device, queue)).as_mut().is_some_and(|c| c.ready(k))
    }
    /// After it: its marks written out, then sent with it; asked for once sent.
    fn timed(&mut self, queue: &crate::writes::Queue, mut encoder: wgpu::CommandEncoder, k: usize, timed: bool) {
        let then = self.clock.as_mut().and_then(Option::as_mut).filter(|_| timed).map(|c| {
            c.resolve(&mut encoder, k);
            c.asked(k)
        });
        queue.later_then(encoder.finish(), then);
    }
    /// Each map's last time on the card, ms: the near one, the far one, the wide one; none till one is read.
    pub fn took(&self) -> [Option<f64>; 3] {
        self.clock.as_ref().and_then(Option::as_ref).map_or([None; 3], |c| c.last)
    }

    /// The near map drawn again (`onto` `NEAR`; `BESIDE`: the other sun's, of the same things): as the light sees (`see`), the trees standing in it (`stood`,
    /// by `runs`, each at its middle level); none where no light shines. False: its program is not there yet.
    pub fn near(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), onto: usize, by: (&Programs, &[wgpu::BindGroup; 3], &Trees, &Things), see: &[f32; 16], (stood, runs): (&[Stood], &[Run]), lying: Strewn<'_>) -> bool {
        let (programs, shared, trees, things) = by;
        self.lie(device, queue, 0, lying.0);
        let timed = onto == NEAR && self.timing((device, queue), 0);
        let Some(Made::Draws(program)) = programs.get("shady", None) else { return false };
        let bytes: &[u8] = bytemuck::cast_slice(stood);
        if self.places.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.places = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the trees in the sun's map"),
                size: (bytes.len() as u64).next_power_of_two().max(ROOM[0]),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let Some(places) = &self.places else { return false };
        queue.put(places, 0, bytes);
        queue.put(&self.sees[0], 0, bytemuck::bytes_of(see));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut p = self.pass(&mut encoder, onto, timed);
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.groups[0], &[0]);
            trees.draw_with(&mut p, places, runs);
            self.strew(&mut p, (programs, shared, things), 0, lying.1);
        }
        self.begun = Some((encoder, timed));
        true
    }
    /// And sent, all that casts into it drawn.
    fn sent(&mut self, queue: &crate::writes::Queue) {
        if let Some((encoder, timed)) = self.begun.take() {
            self.timed(queue, encoder, 0, timed);
        }
    }
    /// The far map drawn again, or the wide one (`which`: `FAR`, `WIDE`): the tiles of trees within it, each tree by its pictures turned to the sun.
    pub fn far(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), which: usize, by: (&Programs, &[wgpu::BindGroup; 3], &Trees, &Things), see: &[f32; 16], tiles: &[u64], lying: Strewn<'_>) -> bool {
        let (programs, shared, trees, things) = by;
        self.lie(device, queue, 1, lying.0);
        let timed = self.timing((device, queue), 1 + which);
        let Some(Made::Draws(program)) = programs.get("shadow", None) else { return false };
        queue.put(&self.sees[1], 0, bytemuck::bytes_of(see));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut p = self.pass(&mut encoder, if which == WIDE { BESIDE + 1 } else { 1 }, timed);
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.groups[1], &[0]);
            trees.draw_tiles_of(&mut p, tiles);
            self.strew(&mut p, (programs, shared, things), 1, lying.1);
        }
        self.timed(queue, encoder, 1 + which, timed);
        true
    }
}

impl crate::scene::Scene {
    /// The sun's near map drawn again with the trees standing in it; `points`: the maps' sides, as they are first made. False: not yet (its programs,
    /// or the trees' pictures, which the far one reads, are not there; `treeless`: none will come, its rocks and its things alone throw their shadows).
    pub fn trees_shade_near(&mut self, card: (&wgpu::Device, &crate::writes::Queue), points: ([u32; 2], bool), see: &[f32; 16], trees: (&[Stood], &[Run]), lying: Strewn<'_>) -> bool {
        self.sunned(card, points) && self.suns.as_mut().is_some_and(|s| s.near(card, NEAR, (&self.programs, &self.groups.shared, &self.trees, &self.things), see, trees, lying))
    }
    /// The other sun's, of the same things, of so many points: made the first time one is asked for.
    pub fn trees_shade_beside(&mut self, card: (&wgpu::Device, &crate::writes::Queue), points: u32, see: &[f32; 16], trees: (&[Stood], &[Run]), lying: Strewn<'_>) -> bool {
        let Some(s) = self.suns.as_mut() else { return false };
        if !s.beside {
            (s.beside, s.maps[BESIDE]) = (true, layer(&picture(card.0, points, 1), Some(0)));
            self.data.pictures.insert(NAMES[BESIDE].to_string(), s.maps[BESIDE].clone());
            if self.regroup(card.0).is_err() {
                return false;
            }
        }
        self.suns.as_mut().is_some_and(|s| s.near(card, BESIDE, (&self.programs, &self.groups.shared, &self.trees, &self.things), see, trees, lying))
    }
    /// The far one, or the wide one (`which`), with the tiles of trees within it.
    pub fn trees_shade_far(&mut self, card: (&wgpu::Device, &crate::writes::Queue), which: usize, points: ([u32; 2], bool), see: &[f32; 16], tiles: &[u64], lying: Strewn<'_>) -> bool {
        self.sunned(card, points) && self.suns.as_mut().is_some_and(|s| s.far(card, which, (&self.programs, &self.groups.shared, &self.trees, &self.things), see, tiles, lying))
    }
    /// What casts its shadow of its own added to the sun's near map (or the other sun's, `onto`), just begun again as the light sees by `see`: the gate, its
    /// DHD, him on foot, the jumper.
    pub fn casts(&mut self, card: (&wgpu::Device, &crate::writes::Queue), onto: usize, see: &[f32; 16]) {
        let Some((mut encoder, timed)) = self.suns.as_mut().and_then(|s| s.begun.take()) else { return };
        self.gate_cast(card, &mut encoder, onto, see);
        self.dhd_cast(card, &mut encoder, onto, see);
        self.person_cast(card, &mut encoder, onto, see);
        for k in 0..=self.moored.len() {
            self.ship_in_turn(k);
            self.ship_laid(&mut encoder, crate::ship::Onto::Cast(onto), false);
        }
        self.ship_in_turn(0);
        if let Some(s) = &mut self.suns {
            s.begun = Some((encoder, timed));
        }
    }
    /// That map sent to the card, all that casts into it in it.
    pub fn shade_sent(&mut self, queue: &crate::writes::Queue) {
        if let Some(s) = &mut self.suns {
            s.sent(queue);
        }
    }
    /// Whether the sun's maps are on the card: till then nothing is to be read as in their shadow.
    pub fn suns_there(&self) -> bool {
        self.suns.is_some()
    }
    /// The sun's maps' last times on the card, ms: the near one, the far one, the wide one (none till drawn and read, or where the card tells no time).
    pub fn suns_took(&self) -> [Option<f64>; 3] {
        self.suns.as_ref().map_or([None; 3], Suns::took)
    }
    /// The maps made, once all that draws into them is there: from then on they are what the shaders read.
    fn sunned(&mut self, card: (&wgpu::Device, &crate::writes::Queue), (points, treeless): ([u32; 2], bool)) -> bool {
        if self.suns.is_some() {
            return true;
        }
        if (self.pictured.is_none() && !treeless) || ["shady", "shadow", "sownShade", "stoneShade"].iter().any(|n| self.programs.get(n, None).is_none()) {
            return false;
        }
        let Ok(suns) = Suns::new(card, &self.programs, &mut self.data, points, self.aside.suns_left.take()) else { return false };
        self.suns = Some(suns);
        self.regroup(card.0).is_ok()
    }
    /// The sun's maps of the scene it takes the place of, for its own; or those that one was handed and never used.
    pub(crate) fn suns_from(&mut self, from: &mut crate::scene::Scene) {
        if self.suns.is_none() {
            self.aside.suns_left = from.suns.take().map(Suns::left).or_else(|| from.aside.suns_left.take());
        }
    }
}
