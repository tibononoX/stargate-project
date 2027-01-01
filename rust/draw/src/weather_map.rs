//! The weather's map on the card (docs/rust-weather-plan/05): six pictures over the whole world and in two windows round the eye, with their half sizes, at two
//! whole hours, made by the rule the processor asks (`world/rules/weather.wgsl`) from the systems it worked out; read moved along the wind between the two
//! (`shaders/weather_seen.wgsl`). Nothing of it is there till one is made: a game that draws no weather pays nothing.
use std::sync::Arc;

use base::bytemuck::{self, Pod, Zeroable};
use base::jobs::{Need, Pool, State};
use world::map::ways::{V3, dot, face_point};
use world::weather::cells::Shower;
use world::weather::systems::{Lows, Made as Weather, Systems, Systems_};
use world::weather::{Coming, Ground};
use world::worlds::Placed;

use crate::bound::{Bind, made};
use crate::making::Making;
use crate::programs::{Made, Order, Trust};

mod showers;
pub use showers::WIDE as SHOWERS;

/// Its pictures of four bytes; how wide each of its two windows is from its middle to its edges, km.
const PICTURES: u32 = 5;
pub const WINDOWS: [f64; 2] = [256.0, 25.6];
/// How far from a window's middle the eye may go before it is made anew round it, of that.
const LEAVES: f64 = 0.3;
/// How many beats a window stays before it is moved again: an eye that left a world fast had both made anew at every one, some two hundred pictures copied a frame.
pub const STAYS: u32 = 8;
const FACES: usize = 6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Ask {
    middle: [f32; 4],
    across: [f32; 4],
    down: [f32; 4],
    side: [i32; 4],
    long: [i32; 4],
}
/// What its reader is told (`weather_seen.wgsl` `WeatherHeld_`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Held {
    hour: [f32; 4],
    windows: [[[f32; 4]; 3]; 2],
    showers: [[f32; 4]; 3],
}
/// Its pictures, as its reader's names have them.
pub const READ: [&str; 7] = ["weatherHeld_", "u_weather", "u_weatherColumns", "u_weatherNear", "u_weatherNearColumns", "u_weatherShowers", "weatherHolds_"];

/// One of its two moments: which whole hour, and which of its six faces are still to be made.
struct Half {
    hour: Option<i64>,
    lacks: usize,
    near: [bool; 2],
    systems: wgpu::Buffer,
}
struct Runs {
    worked: wgpu::ComputePipeline,
    halved: wgpu::ComputePipeline,
}
/// In how many beats a world's first grounds are worked out, its clouds not come yet; and the next day's, ahead of it.
const FIRST: usize = 16;
const AHEAD: usize = 128;
/// What its climate has there in its season, and which day it was told; the next day's, being worked out.
struct Told {
    picture: wgpu::Texture,
    day: Option<i64>,
    coming: Option<(i64, Coming)>,
}
pub struct WeatherMap {
    side: u32,
    /// Its programs, not asked of the threads yet (`begun`); then asked.
    owed: Option<[Order; 2]>,
    made: [Option<Making>; 2],
    come_so_far: [Option<wgpu::ComputePipeline>; 2],
    runs: Option<Runs>,
    failed: Option<String>,
    halves: [Half; 2],
    /// How long one picture is with all its half sizes, and where each begins, in words.
    long: u32,
    begins: Vec<u32>,
    list: wgpu::Buffer,
    asks: Vec<wgpu::Buffer>,
    /// What each face and each window is worked out by, each half's; what each half size is.
    works: [Vec<wgpu::BindGroup>; 2],
    lessens: Vec<wgpu::BindGroup>,
    world: wgpu::BindGroup,
    /// Its second and third groups, which hold nothing.
    none: wgpu::BindGroup,
    pictures: [wgpu::Texture; 4],
    pub views: [wgpu::TextureView; 5],
    showers: showers::Showers,
    pub told: wgpu::Buffer,
    pub smooth: wgpu::Sampler,
    ground: Told,
    /// Where its windows' middles are, their east and north.
    windows: Option<[[V3; 3]; 2]>,
    /// How many beats ago each was moved; whether one is still to be.
    moved: [u32; 2],
    late: bool,
    room: (Lows, Systems, Box<Systems_>),
    radius: f64,
}

fn program(name: &str) -> &'static crate::bound::Program {
    made::PROGRAMS.iter().find(|p| p.name == name).unwrap_or(&made::PROGRAMS[0])
}
/// Its own bindings in the first group: the world's block alone.
fn world_bind() -> Vec<Bind> {
    made::SHARED[0].iter().filter(|b| b.name == "world_").copied().collect()
}
/// What its two programs bind in the fourth, by their numbers: one group serves both.
fn own_binds() -> Vec<Bind> {
    let [worked, halved] = MAKES.map(|n| program(n).own);
    let mut own = worked.to_vec();
    own.extend(halved.iter().filter(|b| !worked.iter().any(|a| a.at == b.at)));
    own.sort_by_key(|b| b.at);
    own
}
const MAKES: [&str; 2] = ["weather_worked", "weather_halved"];
fn orders(device: &wgpu::Device, trust: &Trust) -> [Order; 2] {
    let (world, own) = (world_bind(), own_binds());
    MAKES.map(|n| Order::runner(device, program(n), (&world, &own), trust))
}
/// What makes each of its programs, the showers' too: no frame's list has them, and a release brings them as the rest (`all_made.rs`).
pub(crate) fn every(device: &wgpu::Device, trust: &Trust) -> impl Iterator<Item = Order> {
    orders(device, trust).into_iter().chain([showers::order(device, trust)])
}
const NONE: [f32; 4] = [0.0; 4];
fn four(v: V3, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}
impl WeatherMap {
    /// For one world, `side` a face, its programs asked of a thread; nothing is worked out yet.
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, pool: &Pool, trust: &Trust, p: &Placed, side: u32) -> WeatherMap {
        let mut map = WeatherMap::laid(device, queue, trust, p, side);
        map.begun(pool);
        map
    }
    /// Its programs asked of a thread, once.
    pub fn begun(&mut self, pool: &Pool) {
        if let Some(owed) = self.owed.take() {
            self.made = owed.map(|order| Some(Making::of(order, pool, Need::Ahead, Arc::default())));
        }
        self.showers.begun(pool);
    }
    /// All of it but its programs, which wait for `begun`: on any thread.
    pub fn laid(device: &wgpu::Device, queue: &crate::writes::Queue, trust: &Trust, p: &Placed, side: u32) -> WeatherMap {
        use wgpu::BufferUsages as U;
        let levels = side.ilog2() + 1;
        let mut begins = vec![0];
        (0..levels).for_each(|l| begins.push(begins[l as usize] + (side >> l) * (side >> l).max(64)));
        // (Each picture at a whole row of the longest: the five of a window go in one copy, and none begins off the 512 bytes Direct3D asks, for which wgpu
        // makes a buffer of its own at each copy.)
        let long = begins[levels as usize].next_multiple_of(side.max(128));
        let buffer = |label, size: u64, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | U::COPY_DST, mapped_at_creation: false });
        let list = buffer("weatherMade_", u64::from(long) * 24, U::STORAGE | U::COPY_SRC);
        let numbers = buffer("the weather's world", size_of_val(&p.numbers) as u64, U::UNIFORM);
        queue.put(&numbers, 0, bytemuck::bytes_of(&p.numbers));
        let (pictures, [a, b, c, e]) = pictures_of(device, side, levels);
        let (showers, near) = showers::Showers::new(device, queue, trust);
        let views = [a, b, c, e, near];
        let smooth = smooth(device);
        let asks: Vec<_> = (0..FACES + WINDOWS.len() + levels as usize - 1).map(|_| buffer("weatherAsk_", size_of::<Ask>() as u64, U::UNIFORM)).collect();
        let halves = [0, 1].map(|_| Half { hour: None, lacks: FACES, near: [false; 2], systems: buffer("systems_", size_of::<Systems_>() as u64, U::UNIFORM) });
        let ground = ground_of(device, p.mapped.plan.weather.size as u32);
        let ground_view = ground.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::CubeArray), ..Default::default() });
        let own = own_binds();
        let (first, fourth) = (crate::groups::layout(device, "the weather's world", &world_bind()), crate::groups::layout(device, "the weather's map", &own));
        let group = |ask: &wgpu::Buffer, systems: &wgpu::Buffer| {
            let entries: Vec<_> = own
                .iter()
                .map(|b| wgpu::BindGroupEntry {
                    binding: b.at,
                    resource: match b.name {
                        "systems_" => systems.as_entire_binding(),
                        "weatherAsk_" => ask.as_entire_binding(),
                        "weatherMade_" => list.as_entire_binding(),
                        "u_weatherLand" => wgpu::BindingResource::TextureView(&ground_view),
                        _ => wgpu::BindingResource::Sampler(&smooth),
                    },
                })
                .collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("the weather's map"), layout: &fourth, entries: &entries })
        };
        let works = [0, 1].map(|h: usize| asks[..FACES + WINDOWS.len()].iter().map(|a| group(a, &halves[h].systems)).collect());
        let lessens = asks[FACES + WINDOWS.len()..].iter().map(|a| group(a, &halves[0].systems)).collect();
        let entries: Vec<_> = world_bind().iter().map(|b| wgpu::BindGroupEntry { binding: b.at, resource: numbers.as_entire_binding() }).collect();
        let world = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("the weather's world"), layout: &first, entries: &entries });
        let none = nothing(device);
        let owed = Some(orders(device, trust));
        let told = buffer(READ[0], size_of::<Held>() as u64, U::UNIFORM);
        let room = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
        let map = WeatherMap {
            side,
            owed,
            made: [None, None],
            come_so_far: [None, None],
            runs: None,
            failed: None,
            halves,
            long,
            begins,
            list,
            asks,
            works,
            lessens,
            world,
            none: none.1,
            pictures,
            views,
            showers,
            told,
            smooth,
            ground: Told { picture: ground, day: None, coming: None },
            windows: None,
            moved: [STAYS; 2],
            late: false,
            room,
            radius: p.mapped.map.radius_km,
        };
        map.asked_once(queue);
        map
    }
    /// What each face is and each half size, which never change.
    fn asked_once(&self, queue: &crate::writes::Queue) {
        let long = [self.long as i32, 0, 0, 0];
        for f in 0..FACES {
            let at = |s, t| face_point(f, s, t);
            let middle = at(0.5, 0.5);
            let to = |p: V3| std::array::from_fn(|k| p[k] - middle[k]);
            let ask = Ask { middle: four(middle, 0.0), across: four(to(at(1.0, 0.5)), 0.0), down: four(to(at(0.5, 1.0)), 0.0), side: [self.side as i32, 0, 0, 0], long };
            queue.put(&self.asks[f], 0, bytemuck::bytes_of(&ask));
        }
        for (l, ask) in (1..).zip(&self.asks[FACES + WINDOWS.len()..]) {
            let side = [(self.side >> l) as i32, l, self.begins[l as usize - 1] as i32, self.begins[l as usize] as i32];
            queue.put(ask, 0, bytemuck::bytes_of(&Ask { middle: NONE, across: NONE, down: NONE, side, long }));
        }
    }
    /// What was wrong with its programs, if anything.
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref().or_else(|| self.showers.failed())
    }
    /// Whether both its moments are whole.
    pub fn whole(&self) -> bool {
        self.halves.iter().all(|h| h.hour.is_some() && h.lacks == 0 && h.near == [true; 2])
    }
    /// What of it is not there, in words.
    pub fn waits_for(&self) -> String {
        let halves = self.halves.each_ref().map(|h| (h.hour.is_some(), h.lacks, h.near));
        format!("programs {}, each moment told, its rows lacking, its windows {halves:?}", if self.runs.is_some() { "there" } else { "not there" })
    }
    /// Whether a window is still to be moved round the eye: till then it stands where it was.
    pub fn late(&self) -> bool {
        self.late
    }
    fn come(&mut self) -> bool {
        if self.runs.is_some() {
            return true;
        }
        for (m, kept) in self.made.iter_mut().zip(&mut self.come_so_far) {
            match m.as_mut().map(Making::take) {
                None | Some(State::Waiting) => continue,
                Some(State::Done(Ok((Made::Runs(p), _)))) => *kept = Some(p),
                Some(State::Done(Err(e))) => self.failed = Some(e),
                Some(_) => self.failed = Some("a thread of its own ended".into()),
            }
            *m = None;
        }
        if let [Some(worked), Some(halved)] = &self.come_so_far {
            self.runs = Some(Runs { worked: worked.clone(), halved: halved.clone() });
        }
        self.runs.is_some()
    }
    /// A beat's share of it: `hours` since the epoch, the eye the way `eye` of its map's frame, `most` faces made at once (a page of them some 0.05 ms). How
    /// many faces and windows it made.
    pub fn beat(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, of: (&Weather, &Placed), (hours, eye): (f64, V3), most: usize) -> usize {
        if !self.come() {
            return 0;
        }
        let now = hours.floor() as i64;
        for hour in [now, now + 1] {
            if !self.grounded(queue, of, hour) {
                return 0;
            }
            self.turn_to(queue, of, hour);
        }
        if let Some((_, c)) = &mut self.ground.coming {
            c.go(&of.1.mapped.plan.weather, AHEAD);
        }
        self.look(queue, eye);
        // (Its faces counted by themselves: an eye so fast that its windows are made each beat had left the next hour without any, and at that hour no cloud.)
        let (mut made, mut faces) = (0, 0);
        for hour in [now, now + 1] {
            let h = hour.rem_euclid(2) as usize;
            while self.halves[h].lacks > 0 && faces < most {
                let face = FACES - self.halves[h].lacks;
                self.make(encoder, h, face);
                self.halves[h].lacks -= 1;
                (made, faces) = (made + 1, faces + 1);
            }
            // (Both its moments' windows in one beat, or the eye would see one place's beside another's.)
            for w in 0..WINDOWS.len() {
                if !self.halves[h].near[w] {
                    self.make(encoder, h, FACES + w);
                    self.halves[h].near[w] = true;
                    made += 1;
                }
            }
        }
        self.tell(queue, hours);
        made
    }
    /// The half that holds an hour turned to it, if it held another.
    fn turn_to(&mut self, queue: &crate::writes::Queue, (weather, p): (&Weather, &Placed), hour: i64) {
        let half = &mut self.halves[hour.rem_euclid(2) as usize];
        if half.hour == Some(hour) {
            return;
        }
        (half.hour, half.lacks, half.near) = (Some(hour), FACES, [false; 2]);
        let (lows, systems, told) = &mut self.room;
        let table = &p.mapped.plan.weather;
        weather.at(table, hour as f64, lows, systems);
        systems.give(weather, told);
        queue.put(&half.systems, 0, bytemuck::bytes_of(&**told));
    }
    /// What its climate has there told for this hour's day, if it had another's; false while a world's first is still being worked out, a share a beat.
    /// (Its warmth goes with its year: told again once a day of ours.)
    fn grounded(&mut self, queue: &crate::writes::Queue, (weather, p): (&Weather, &Placed), hour: i64) -> bool {
        let (table, day) = (&p.mapped.plan.weather, hour.div_euclid(24));
        let Told { picture, day: was, coming } = &mut self.ground;
        let begun = |hour: i64| Coming::new(table, weather.tracks.clock.season_at(hour as f64));
        // (Asked only as a half is turned: the two hours may be two days'.)
        if *was == Some(day) || self.halves[hour.rem_euclid(2) as usize].hour == Some(hour) {
            return true;
        }
        let mut its = coming.take().filter(|c| c.0 == day).unwrap_or_else(|| (day, begun(hour)));
        if !its.1.go(table, if was.is_none() { FIRST } else { 1 }) {
            *coming = Some(its);
            return false;
        }
        (*was, *coming) = (Some(day), Some((day + 1, begun((day + 1) * 24))));
        let grounds = its.1.had();
        let four = |g: &Ground, k: usize| [g.on(), g.skies, g.falls, g.place][k];
        let cells: Vec<[f32; 4]> = (0..4).flat_map(|k| grounds.of.iter().map(move |g| four(g, k))).collect();
        let side = table.size as u32;
        queue.lay(picture.as_image_copy(), bytemuck::cast_slice(&cells), wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 24 });
        true
    }
    /// Its windows round the eye, moved once it is far from their middles: after the first time, one a beat, and none that was moved less than `STAYS` beats ago.
    /// One that waits stays where it was, as its reader is told.
    fn look(&mut self, queue: &crate::writes::Queue, eye: V3) {
        let (first, mut one) = (self.windows.is_none(), false);
        let mut windows = self.windows.unwrap_or([[[0.0; 3]; 3]; 2]);
        self.late = false;
        for (k, (w, wide)) in windows.iter_mut().zip(WINDOWS).enumerate() {
            let gone = std::array::from_fn::<f64, 3, _>(|k| eye[k] - w[0][k]);
            self.moved[k] = self.moved[k].saturating_add(1);
            if !first && dot(gone, gone).sqrt() * self.radius < LEAVES * wide {
                continue;
            }
            if !first && (one || self.moved[k] < STAYS) {
                self.late = true;
                continue;
            }
            (one, self.moved[k]) = (true, 0);
            let l = base::sums::far(eye[0], eye[2]).max(1e-9);
            let east = [eye[2] / l, 0.0, -eye[0] / l];
            *w = [eye, east, world::map::ways::cross(eye, east)];
            let half = wide / self.radius;
            let times = |v: V3, by: f64| four(v.map(|c| c * by), 0.0);
            let ask = Ask { middle: four(eye, 0.0), across: times(w[1], half), down: times(w[2], -half), side: [self.side as i32, 0, 0, 0], long: [self.long as i32, 0, 0, 0] };
            queue.put(&self.asks[FACES + k], 0, bytemuck::bytes_of(&ask));
            self.halves.iter_mut().for_each(|h| h.near[k] = false);
        }
        self.windows = Some(windows);
    }
    /// A face, or a window (from the seventh on), of a half: worked out, halved, copied to its pictures.
    fn make(&self, encoder: &mut wgpu::CommandEncoder, half: usize, which: usize) {
        let Some(runs) = &self.runs else { return };
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("the weather's map"), timestamp_writes: None });
            pass.set_bind_group(0, &self.world, &[]);
            (1..3).for_each(|g| pass.set_bind_group(g, &self.none, &[]));
            pass.set_pipeline(&runs.worked);
            pass.set_bind_group(3, &self.works[half][which], &[]);
            pass.dispatch_workgroups(self.side.div_ceil(8), self.side.div_ceil(8), 1);
            pass.set_pipeline(&runs.halved);
            for (l, group) in (1..).zip(&self.lessens) {
                pass.set_bind_group(3, group, &[]);
                pass.dispatch_workgroups((self.side >> l).div_ceil(8), (self.side >> l).div_ceil(8), 1);
            }
        }
        let (half, which) = (half as u32, which as u32);
        for l in 0..=self.lessens.len() as u32 {
            let side = self.side >> l;
            let row = side.max(64);
            // (So many of its pictures from `k` on, to layers one after the other of one of the card's.)
            let mut copied = |k: u32, many: u32, to: usize, layer: u32| {
                let offset = 4 * u64::from(k * self.long + self.begins[l as usize]);
                let layout = wgpu::TexelCopyBufferLayout { offset, bytes_per_row: Some(4 * row), rows_per_image: Some(self.long / row) };
                encoder.copy_buffer_to_texture(
                    wgpu::TexelCopyBufferInfo { buffer: &self.list, layout },
                    wgpu::TexelCopyTextureInfo { texture: &self.pictures[to], mip_level: l, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
                    wgpu::Extent3d { width: side, height: side, depth_or_array_layers: many },
                );
            };
            match which.checked_sub(FACES as u32) {
                None => {
                    (0..PICTURES).for_each(|k| copied(k, 1, 0, 6 * (PICTURES * half + k) + which));
                    copied(PICTURES, 1, 1, 6 * half + which);
                }
                Some(w) => {
                    copied(0, PICTURES, 2, PICTURES * (2 * w + half));
                    copied(PICTURES, 1, 3, 2 * w + half);
                }
            }
        }
    }
    /// Its reader told which moment it is. While the later hour is being made (some beats as an hour begins), the earlier stands alone.
    fn tell(&self, queue: &crate::writes::Queue, hours: f64) {
        let first = (hours.floor() as i64).rem_euclid(2) as usize;
        let later = &self.halves[1 - first];
        let u = if later.lacks == 0 { hours - hours.floor() } else { 0.0 };
        let of = |k: usize| self.windows.map_or([NONE; 3], |w| [four(w[k][0], WINDOWS[k] / self.radius), four(w[k][1], 0.0), four(w[k][2], 0.0)]);
        let held = Held { hour: [u as f32, first as f32, self.radius as f32, WINDOWS.len() as f32], windows: [of(0), of(1)], showers: self.showers.held };
        queue.put(&self.told, 0, bytemuck::bytes_of(&held));
    }
    /// The showers alive round the eye at a moment (`world::weather::round`), laid before the `beat` that tells of them; `much`: how far they stand in the place of its towers.
    pub fn rained(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, all: &[Shower], (hours, eye): (f64, V3), much: f32) {
        self.showers.lay(queue, encoder, all, (hours, eye, self.radius), much);
    }
    /// Whether the showers told are laid: their program came.
    pub fn showers_come(&self) -> bool {
        self.showers.held[1][3] > 0.0
    }
    /// What it weighs on the card, bytes.
    pub fn bytes(&self) -> u64 {
        let one: u64 = (0..=self.lessens.len()).map(|l| 4 * u64::from(self.side >> l).pow(2)).sum();
        one * (60 + 12 + 20 + 4) + 24 * u64::from(self.long)
    }
}
/// A group that holds nothing, and its layout.
fn nothing(device: &wgpu::Device) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let layout = crate::groups::layout(device, "nothing", &[]);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("nothing"), layout: &layout, entries: &[] });
    (layout, group)
}
/// Its pictures, over all and in its windows, and how they are read.
fn pictures_of(device: &wgpu::Device, side: u32, levels: u32) -> ([wgpu::Texture; 4], [wgpu::TextureView; 4]) {
    let (bytes, halves) = (wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureFormat::Rg16Float);
    let pictures = [(60, bytes), (12, halves), (20, bytes), (4, halves)].map(|(layers, format)| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("the weather's map"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    });
    let views = core::array::from_fn(|k| {
        let dimension = Some(if k < 2 { wgpu::TextureViewDimension::CubeArray } else { wgpu::TextureViewDimension::D2Array });
        pictures[k].create_view(&wgpu::TextureViewDescriptor { dimension, ..Default::default() })
    });
    (pictures, views)
}
fn smooth(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(READ[6]),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}
fn ground_of(device: &wgpu::Device, side: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("u_weatherLand"),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 24 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}
/// What it holds at places, asked of the card through its reader and waited for: for tests and tools, never in a frame. Each a way and how much ground a pixel
/// holds, km; each told its low, middle, high clouds and its towers, how hard it rains, what falls, its two columns.
pub fn asked(device: &wgpu::Device, queue: &crate::writes::Queue, map: &WeatherMap, ways: &[[f32; 4]]) -> Result<Vec<[f32; 8]>, String> {
    use wgpu::BufferUsages as U;
    let (of, size) = (program("weather_asked"), ways.len() as u64 * 32);
    let buffer = |size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("the weather asked"), size, usage, mapped_at_creation: false });
    let (list, out, back) = (buffer(size / 2, U::STORAGE | U::COPY_DST), buffer(size, U::STORAGE | U::COPY_SRC), buffer(size, U::MAP_READ | U::COPY_DST));
    queue.put(&list, 0, bytemuck::cast_slice(ways));
    let fourth = crate::groups::layout(device, "the weather asked", of.own);
    let none = nothing(device);
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&none.0), Some(&none.0), Some(&none.0), Some(&fourth)], immediate_size: 0 });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(of.name), source: wgpu::ShaderSource::Wgsl(of.run.ok_or("it does not run")?.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(of.name),
        layout: Some(&layout),
        module: &module,
        entry_point: Some(of.entry),
        compilation_options: Default::default(),
        cache: None,
    });
    let entries: Vec<_> = of
        .own
        .iter()
        .map(|b| wgpu::BindGroupEntry {
            binding: b.at,
            resource: match READ.iter().position(|n| *n == b.name) {
                Some(0) => map.told.as_entire_binding(),
                Some(6) => wgpu::BindingResource::Sampler(&map.smooth),
                Some(k) => wgpu::BindingResource::TextureView(&map.views[k - 1]),
                None if b.name == "weatherWays_" => list.as_entire_binding(),
                None => out.as_entire_binding(),
            },
        })
        .collect();
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &fourth, entries: &entries });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        (0..3).for_each(|g| pass.set_bind_group(g, &none.1, &[]));
        pass.set_bind_group(3, &group, &[]);
        pass.dispatch_workgroups((ways.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    queue.send(encoder.finish());
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let data = back.slice(..).get_mapped_range().map_err(|e| format!("{e:?}"))?;
    Ok(data.chunks_exact(32).map(bytemuck::pod_read_unaligned).collect())
}
