//! The showers round the eye in a picture of their own: the map holds two whole hours, and one lives an hour at the most, so each is laid where it stands at the moment that
//! is, every frame (`pass/weather_showers.wgsl`), told by the square it reaches into.
use std::sync::Arc;

use base::bytemuck;
use base::jobs::{Need, Pool, State};
use world::map::ways::{V3, cross, dot};
use world::weather::cells::Shower;

use super::{NONE, four, nothing, program};
use crate::making::Making;
use crate::programs::{Made, Order, Texts, Trust};

/// How far its edges are from the eye, km; its side; how many squares a side they are told by.
pub const WIDE: f64 = 256.0;
const SIDE: u32 = 512;
const SQUARES: usize = 16;
/// So many told at the most, once for each square one reaches into: past that none more is.
const MOST: usize = 8192;
const HEAD: usize = SQUARES * SQUARES;

pub(super) struct Showers {
    /// Its program, not asked of a thread yet; then asked.
    owed: Option<Order>,
    made: Option<Making>,
    run: Option<wgpu::ComputePipeline>,
    failed: Option<String>,
    told: wgpu::Buffer,
    laid: wgpu::Buffer,
    picture: wgpu::Texture,
    none: wgpu::BindGroup,
    group: wgpu::BindGroup,
    /// Each square's, then two a shower; how many each square has; those that reach into it: the square, then as they are told.
    list: Vec<[f32; 4]>,
    near: Vec<(u16, [[f32; 4]; 2])>,
    /// What its reader is told (`weather_seen.wgsl` `WeatherHeld_`): nought while none are seen.
    pub held: [[f32; 4]; 3],
}
impl Showers {
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, trust: &Trust) -> (Showers, wgpu::TextureView) {
        use wgpu::BufferUsages as U;
        let of = program("weather_showers");
        let buffer = |label, size: usize, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage, mapped_at_creation: false });
        let ask = buffer("showersAsk_", 16, U::UNIFORM | U::COPY_DST);
        queue.put(&ask, 0, bytemuck::bytes_of(&[WIDE as f32, SIDE as f32, SQUARES as f32, 0.0]));
        let told = buffer("showersTold_", 16 * (HEAD + 2 * MOST), U::STORAGE | U::COPY_DST);
        let laid = buffer("showersLaid_", 8 * (SIDE * SIDE) as usize, U::STORAGE | U::COPY_SRC);
        let picture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("u_weatherShowers"),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let fourth = crate::groups::layout(device, "the showers", of.own);
        let one = |name: &str| match name {
            "showersAsk_" => ask.as_entire_binding(),
            "showersTold_" => told.as_entire_binding(),
            _ => laid.as_entire_binding(),
        };
        let entries: Vec<_> = of.own.iter().map(|b| wgpu::BindGroupEntry { binding: b.at, resource: one(b.name) }).collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("the showers"), layout: &fourth, entries: &entries });
        let none = nothing(device);
        let layouts = [Some(&none.0), Some(&none.0), Some(&none.0), Some(&fourth)];
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("the showers"), bind_group_layouts: &layouts, immediate_size: 0 });
        let texts = Texts { corners: None, pixels: None, run: of.run.map(Arc::from) };
        let owed = Some(Order::runner(device, (of.name, of.entry), texts, layout, trust));
        let view = picture.create_view(&Default::default());
        let (list, near) = (Vec::with_capacity(HEAD + 2 * MOST), Vec::with_capacity(MOST));
        (Showers { owed, made: None, run: None, failed: None, told, laid, picture, none: none.1, group, list, near, held: [NONE; 3] }, view)
    }
    pub fn begun(&mut self, pool: &Pool) {
        if let Some(order) = self.owed.take() {
            self.made = Some(Making::of(order, pool, Need::Ahead, Arc::default()));
        }
    }
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }
    fn come(&mut self) {
        match self.made.as_mut().map(Making::take) {
            None | Some(State::Waiting) => return,
            Some(State::Done(Ok((Made::Runs(p), _)))) => self.run = Some(p),
            Some(State::Done(Err(e))) => self.failed = Some(e),
            Some(_) => self.failed = Some("a thread of its own ended".into()),
        }
        self.made = None;
    }
    /// Those alive at `hours` round the eye laid, a world of so many km's radius: `much` of them seen.
    pub fn lay(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, all: &[Shower], (hours, eye, radius): (f64, V3, f64), much: f32) {
        self.come();
        self.held = [NONE; 3];
        let Some(run) = self.run.clone().filter(|_| much > 0.0) else { return };
        let l = base::sums::far(eye[0], eye[2]).max(1e-9);
        let east = [eye[2] / l, 0.0, -eye[0] / l];
        let north = cross(eye, east);
        self.held = [four(eye, WIDE / radius), four(east, f64::from(much)), four(north, 0.0)];
        told(all, (hours, radius), [eye, east, north], &mut self.near, &mut self.list);
        queue.put(&self.told, 0, bytemuck::cast_slice(&self.list));
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("the showers"), timestamp_writes: None });
            pass.set_pipeline(&run);
            (0..3).for_each(|g| pass.set_bind_group(g, &self.none, &[]));
            pass.set_bind_group(3, &self.group, &[]);
            pass.dispatch_workgroups(SIDE.div_ceil(8), SIDE.div_ceil(8), 1);
        }
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo { buffer: &self.laid, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * SIDE), rows_per_image: Some(SIDE) } },
            self.picture.as_image_copy(),
            wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
        );
    }
}
/// Those alive told by the squares they reach into, on the plane that touches the world under the eye.
fn told(all: &[Shower], (hours, radius): (f64, f64), [eye, east, north]: [V3; 3], near: &mut Vec<(u16, [[f32; 4]; 2])>, list: &mut Vec<[f32; 4]>) {
    near.clear();
    let square = 2.0 * WIDE / SQUARES as f64;
    'all: for s in all {
        let age = s.age(hours);
        let stands = Shower::shown(age);
        if !(0.0..1.0).contains(&age) || stands <= 0.0 {
            continue;
        }
        let at = s.at(hours);
        let up = dot(at, eye);
        if up < 0.5 {
            continue;
        }
        let [x, y] = [dot(at, east), -dot(at, north)].map(|v| v / up * radius);
        let squares = |v: f64| [v - s.wide, v + s.wide].map(|v| ((v + WIDE) / square).floor());
        let ([i0, i1], [j0, j1]) = (squares(x), squares(y));
        let last = SQUARES as f64 - 1.0;
        if i1 < 0.0 || j1 < 0.0 || i0 > last || j0 > last {
            continue;
        }
        let one = [[x, y, s.wide, stands], [s.rains * s.wide, s.rain(age, 0.0), s.strong, 0.0]].map(|r| r.map(|v| v as f32));
        for j in j0.max(0.0) as usize..=j1.min(last) as usize {
            for i in i0.max(0.0) as usize..=i1.min(last) as usize {
                if near.len() == MOST {
                    break 'all;
                }
                near.push(((j * SQUARES + i) as u16, one));
            }
        }
    }
    near.sort_unstable_by_key(|n| n.0);
    list.clear();
    let mut from = 0;
    for k in 0..HEAD {
        let many = near[from..].iter().take_while(|n| usize::from(n.0) == k).count();
        list.push([(HEAD + 2 * from) as f32, many as f32, 0.0, 0.0]);
        from += many;
    }
    list.extend(near.iter().flat_map(|n| n.1));
}
#[cfg(test)]
mod tests {
    use super::*;

    fn one(from: V3, wide: f64) -> Shower {
        Shower { from, born: 0.0, goes: [0.0; 3], life: 1.0, wide, rains: 0.5, hard: 4.0, strong: 1.0, warmth: 20.0, land: 1.0, key: 0 }
    }
    /// Each is told to every square it reaches into and to no other; one that is dead or out of the picture to none.
    #[test]
    fn each_is_told_where_it_reaches() {
        let (radius, eye, east) = (6000.0, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let at = |x: f64, y: f64| world::map::ways::unit([x / radius, -y / radius, 1.0]);
        let all = [one(at(16.0, 16.0), 10.0), one(at(1.0, 1.0), 9.0), one(at(400.0, 0.0), 14.0), Shower { born: -2.0, ..one(at(16.0, 16.0), 10.0) }];
        let (mut near, mut list) = (Vec::new(), Vec::new());
        told(&all, (0.5, radius), [eye, east, cross(eye, east)], &mut near, &mut list);
        assert_eq!(near.len(), 5, "one in its own square, one in four");
        let many: f32 = list[..HEAD].iter().map(|l| l[1]).sum();
        assert_eq!(many as usize, near.len());
        let mid = &list[8 * SQUARES + 8];
        assert_eq!(mid[1], 2.0, "both reach into the square east and south of the eye");
        let first = list[mid[0] as usize];
        assert!((first[2] - 10.0).abs() < 1e-3 || (first[2] - 9.0).abs() < 1e-3);
    }
}
