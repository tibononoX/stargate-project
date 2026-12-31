//! The sea's waves on the card (docs/rust-plan/28-water, WA1): four pictures of 256 by 256 waves made each frame by `shaders/pass/sea_waves.wgsl` from what raises them
//! (`world::moment::waves`), read by `world/rules/seaWaves.wgsl` wherever water lies. None is made where there is no water, nor from so high
//! that none is as wide as a pixel. With them their white (WA2), in four pictures more: where a crest folds too far it breaks, and what it left fades on the water. A sea
//! come upon has its last seconds gone through first, or it would be bare till its next crests broke.
use base::bytemuck;
use world::moment::waves::{Ask, LINGERS, SIDE, TIME, Told, WIDES};

use crate::bound::{Program, made};
use crate::data::Data;
use crate::groups::Groups;
use crate::programs::{Made, Programs};
use crate::times::Times;
use crate::waters::{self, Tops};

/// Each picture's whole and its smaller copies: where each begins, how long its rows are, how wide it is, points (`SEA_COPIES_`); how long they are together.
const COPIES: [[u32; 3]; 6] = [[0, 256, 256], [65536, 128, 128], [81920, 64, 64], [86016, 32, 32], [87040, 32, 16], [87552, 32, 8]];
const LONG: u32 = 87808;
const PICTURES: u32 = WIDES.len() as u32;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// What makes them, in order, and how many of its jobs each does: the first once for good, the second once for a wind.
const STEPS: [(&str, [u32; 3]); 5] =
    [("sea_laced", [32, 32, PICTURES]), ("sea_begun", [16, 16, PICTURES]), ("sea_rows", [128, PICTURES, 1]), ("sea_columns", [256, PICTURES, 1]), ("sea_halved", [8, 8, 2 * PICTURES])];
/// So many moments before a sea come upon are gone through for its white, so far apart, s: two and a half times as long as white stays, or a part of what lies there was missing; and no
/// further apart than a short crest takes to fold over: 0.3 s apart, half of those that broke were never seen to.
const BEFORE: usize = 90;
const APART: f64 = 0.1;
/// What they are told and what holds them, as the shaders name them.
const ASK: &str = "seaAsk_";
const TOLD: &str = "seaTold_";
const MADE: &str = "seaMade_";
const LISTS: [(&str, u64); 4] = [
    ("seaBegun_", (PICTURES * 128 * 128 * 8) as u64),
    ("seaRows_", (PICTURES * 256 * 256 * 16) as u64),
    (MADE, (2 * PICTURES * LONG * 8) as u64),
    ("seaFoam_", (PICTURES * 256 * 256 * 8) as u64),
];
const PICTURE: &str = "u_seaPictures";

pub struct Waves {
    ask: wgpu::Buffer,
    told: wgpu::Buffer,
    /// What makes the moments before this one, then this one's.
    before: wgpu::Buffer,
    lists: [wgpu::Buffer; 4],
    picture: wgpu::Texture,
    view: wgpu::TextureView,
    /// The water's top near the eye, that they move.
    pub(crate) tops: Tops,
    /// By what they are begun, and whether that is still to be done; whether any is to be seen, and whether this frame is still to make them.
    by: Option<Ask>,
    anew: bool,
    /// Whether the field that tears the white is there; whether a sea is whose white was not made in the frame before; whether this one whitens.
    laced: bool,
    upon: bool,
    whitens: bool,
    seen: bool,
    wanted: bool,
}
/// What a view that has no sea of its own binds in their place: none told, a point of each.
pub(crate) fn none(device: &wgpu::Device, data: &mut Data) {
    let w = Waves::of(device, LISTS.map(|(name, _)| (name, 16)), 1, 1, false);
    w.put(data);
}
impl crate::scene::Scene {
    /// As its world comes to be drawn whole.
    pub(crate) fn waves_begun(&mut self, device: &wgpu::Device) {
        let waves = Waves::new(device);
        waves.put(&mut self.data);
        self.waves = Some(waves);
    }
    /// Made again in the next frame, nothing new told: for a timing.
    pub fn waves_again(&mut self) {
        if let Some(waves) = &mut self.waves {
            waves.again();
        }
    }
}
impl Waves {
    pub fn new(device: &wgpu::Device) -> Waves {
        Waves::of(device, LISTS, SIDE as u32, COPIES.len() as u32, true)
    }
    fn of(device: &wgpu::Device, lists: [(&str, u64); 4], side: u32, copies: u32, room: bool) -> Waves {
        use wgpu::BufferUsages as U;
        let buffer = |name, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size, usage, mapped_at_creation: false });
        let picture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(PICTURE),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 2 * PICTURES },
            mip_level_count: copies,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = picture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        Waves {
            ask: buffer(ASK, size_of::<Ask>() as u64, U::UNIFORM | U::COPY_DST),
            before: buffer("the sea before", ((BEFORE + 1) * size_of::<Ask>()) as u64, U::COPY_SRC | U::COPY_DST),
            told: buffer(TOLD, size_of::<Told>() as u64, U::UNIFORM | U::COPY_DST),
            lists: lists.map(|(name, size)| buffer(name, size, U::STORAGE | U::COPY_SRC)),
            picture,
            view,
            tops: Tops::new(device, room),
            by: None,
            anew: false,
            laced: false,
            upon: true,
            whitens: false,
            seen: false,
            wanted: false,
        }
    }
    /// Among a view's own, by their names.
    pub(crate) fn put(&self, data: &mut Data) {
        let lists = LISTS.iter().zip(&self.lists).map(|((name, _), b)| (*name, b));
        for (name, b) in lists.chain([(ASK, &self.ask), (TOLD, &self.told)]) {
            data.buffers.insert(name.into(), b.clone());
        }
        data.pictures.insert(PICTURE.into(), self.view.clone());
        data.pictures.insert(waters::NAME.into(), self.tops.beds.clone());
    }
    /// What a moment tells of them.
    pub(crate) fn told(&mut self, queue: &crate::writes::Queue, (ask, told): &(Ask, Told)) {
        queue.put(&self.ask, 0, bytemuck::bytes_of(ask));
        queue.put(&self.told, 0, bytemuck::bytes_of(told));
        // (All but the clock.)
        let mut still = *ask;
        (still.more[2], still.foam) = (0.0, [0.0; 4]);
        self.anew |= self.by.replace(still) != Some(still);
        self.seen = told.world[3] > 0.0;
        self.whitens = told.white[3] > 0.0;
        // (A sea that a rising wind begins to whiten is not come upon: it was bare.)
        self.upon |= ask.foam[1] > 0.0 || !self.seen;
        if self.upon {
            let bare = Ask { foam: [0.0; 4], ..*ask };
            queue.put(&self.ask, 0, bytemuck::bytes_of(&bare));
        }
        if self.upon && self.seen && self.whitens {
            let mut all = [*ask; BEFORE + 1];
            for (k, one) in all[..BEFORE].iter_mut().enumerate() {
                one.more[2] = (f64::from(ask.more[2]) - (BEFORE - k) as f64 * APART / TIME).rem_euclid(1.0) as f32;
                // (Nothing of what was there: another sea's.)
                one.foam[0] = if k == 0 { 0.0 } else { (-APART / LINGERS).exp() as f32 };
            }
            all[BEFORE].foam[0] = (-APART / LINGERS).exp() as f32;
            queue.put(&self.before, 0, bytemuck::cast_slice(&all));
        }
        self.wanted = self.seen;
    }
    /// Made again in the next frame though nothing new is told: for a timing, whose frames are all of one moment.
    pub(crate) fn again(&mut self) {
        self.wanted = self.seen;
    }
    /// This frame's, if any is to be seen and all that makes them is there: till then the pictures are flat, the sea a little too calm.
    pub(crate) fn beat(&mut self, encoder: &mut wgpu::CommandEncoder, (programs, groups): (&Programs, &Groups), times: Option<&mut Times>) {
        let by = |k: usize| {
            let Some(Made::Runs(run)) = programs.get(STEPS[k].0, None) else { return None };
            Some((run, &groups.own.get(STEPS[k].0)?.0))
        };
        let [Some(a), Some(b), Some(c), Some(d), Some(e)] = [0, 1, 2, 3, 4].map(by) else { return };
        self.made(encoder, &groups.shared, [a, b, c, d, e], times.filter(|_| self.wanted).map(|t| t.computing("waves")));
    }
    fn made(&mut self, encoder: &mut wgpu::CommandEncoder, shared: &[wgpu::BindGroup; 3], steps: [(&wgpu::ComputePipeline, &wgpu::BindGroup); 5], marks: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        if !std::mem::take(&mut self.wanted) {
            return;
        }
        let (whitens, mut laced, mut begun) = (self.whitens, std::mem::replace(&mut self.laced, true), !std::mem::take(&mut self.anew));
        let mut run = |encoder: &mut wgpu::CommandEncoder, marks: Option<wgpu::ComputePassTimestampWrites<'_>>, last: bool| {
            let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("the sea's waves"), timestamp_writes: marks });
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            for (k, ((run, own), (_, [x, y, z]))) in steps.into_iter().zip(STEPS).enumerate() {
                if match k {
                    0 => std::mem::replace(&mut laced, true),
                    1 => std::mem::replace(&mut begun, true),
                    4 => !last,
                    _ => false,
                } {
                    continue;
                }
                p.set_pipeline(run);
                p.set_bind_group(3, own, &[]);
                p.dispatch_workgroups(x, y, if k == 4 && !whitens { PICTURES } else { z });
            }
        };
        if std::mem::take(&mut self.upon) && whitens {
            let size = size_of::<Ask>() as u64;
            for k in 0..BEFORE as u64 {
                encoder.copy_buffer_to_buffer(&self.before, k * size, &self.ask, 0, size);
                run(encoder, None, false);
            }
            encoder.copy_buffer_to_buffer(&self.before, BEFORE as u64 * size, &self.ask, 0, size);
        }
        run(encoder, marks, true);
        for (level, [from, row, side]) in (0..).zip(COPIES) {
            // (A picture's rows are not one after the other through them all: each picture's copies are together.)
            for z in 0..if whitens { 2 * PICTURES } else { PICTURES } {
                let layout = wgpu::TexelCopyBufferLayout { offset: 8 * u64::from(z * LONG + from), bytes_per_row: Some(8 * row), rows_per_image: Some(side) };
                let to = wgpu::TexelCopyTextureInfo { texture: &self.picture, mip_level: level, origin: wgpu::Origin3d { x: 0, y: 0, z }, aspect: wgpu::TextureAspect::All };
                encoder.copy_buffer_to_texture(wgpu::TexelCopyBufferInfo { buffer: &self.lists[2], layout }, to, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 });
            }
        }
    }
}

/// How the sea leans along x and z at places, the spread left to its roughness and how high it stands, m; then how much of the pixel is white; made and read on the card and waited for: for tests, never in
/// a frame. Each place: how far off the eye, m along its chart; how wide a pixel is there, m; 1 on a lake.
pub fn asked(device: &wgpu::Device, queue: &crate::writes::Queue, (ask, told): (&Ask, &Told), places: &[[f32; 4]]) -> Result<Vec<[[f32; 4]; 2]>, String> {
    use wgpu::BufferUsages as U;
    let mut waves = Waves::new(device);
    let size = size_of_val(places) as u64;
    let buffer = |size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("the sea asked"), size, usage, mapped_at_creation: false });
    let (list, out, back) = (buffer(size, U::STORAGE | U::COPY_DST), buffer(2 * size, U::STORAGE | U::COPY_SRC), buffer(2 * size, U::MAP_READ | U::COPY_DST));
    queue.put(&list, 0, bytemuck::cast_slice(places));
    let sampler = crate::data::sampler_of(device, "paint");
    let nothing = crate::groups::layout(device, "nothing", &[]);
    let none = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &nothing, entries: &[] });
    // (Of the frame's own group: the one sampler it reads by, the shaders' lists of numbers.)
    let tables = wgpu::util::DeviceExt::create_buffer_init(device, &wgpu::util::BufferInitDescriptor { label: Some("tables"), contents: made::TABLES, usage: U::UNIFORM });
    let shares: Vec<_> = made::SHARED[0].iter().filter(|b| ["paint", "tables"].contains(&b.name)).copied().collect();
    let first = crate::groups::layout(device, "the paint", &shares);
    let resource = |name: &str| if name == "paint" { wgpu::BindingResource::Sampler(&sampler) } else { tables.as_entire_binding() };
    let entries: Vec<_> = shares.iter().map(|b| wgpu::BindGroupEntry { binding: b.at, resource: resource(b.name) }).collect();
    let first_ = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &first, entries: &entries });
    let run_of = |name: &str| -> Result<(wgpu::ComputePipeline, wgpu::BindGroup), String> {
        let of: &Program = made::PROGRAMS.iter().find(|p| p.name == name).ok_or(name)?;
        let fourth = crate::groups::layout(device, name, of.own);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(of.run.ok_or("it does not run")?.into()) });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&first), Some(&nothing), Some(&nothing), Some(&fourth)], immediate_size: 0 });
        let run = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name), layout: Some(&layout), module: &module, entry_point: Some(of.entry), compilation_options: Default::default(), cache: None });
        let resource = |name: &str| match name {
            ASK => waves.ask.as_entire_binding(),
            TOLD => waves.told.as_entire_binding(),
            PICTURE => wgpu::BindingResource::TextureView(&waves.view),
            "seaPlaces_" => list.as_entire_binding(),
            "seaSaid_" => out.as_entire_binding(),
            _ => waves.lists[LISTS.iter().position(|l| l.0 == name).unwrap_or(0)].as_entire_binding(),
        };
        let entries: Vec<_> = of.own.iter().map(|b| wgpu::BindGroupEntry { binding: b.at, resource: resource(b.name) }).collect();
        Ok((run, device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(name), layout: &fourth, entries: &entries })))
    };
    let steps = [run_of(STEPS[0].0)?, run_of(STEPS[1].0)?, run_of(STEPS[2].0)?, run_of(STEPS[3].0)?, run_of(STEPS[4].0)?];
    let read = run_of("sea_asked")?;
    let mut encoder = device.create_command_encoder(&Default::default());
    let shared = [first_, none.clone(), none];
    waves.told(queue, &(*ask, *told));
    waves.made(&mut encoder, &shared, [0, 1, 2, 3, 4].map(|k| (&steps[k].0, &steps[k].1)), None);
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&read.0);
        shared.iter().enumerate().for_each(|(g, of)| pass.set_bind_group(g as u32, of, &[]));
        pass.set_bind_group(3, &read.1, &[]);
        pass.dispatch_workgroups((places.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, 2 * size);
    queue.send(encoder.finish());
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let data = back.slice(..).get_mapped_range().map_err(|e| format!("{e:?}"))?;
    Ok(bytemuck::pod_collect_to_vec(&data))
}
