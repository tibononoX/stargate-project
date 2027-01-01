//! The water worked out as it runs near the eye, on the card (docs/rust-plan/28-water/07, WA12): 512 by 512 points half a metre apart, a step or a few a frame (`shaders/pass/ran.wgsl`)
//! as the moment tells (`world::moment::ran`), after the sea's waves are made, which come in to it. Its bed is the water as the land's pieces last drew it from above
//! (`waters.rs`). Read by the water's top (`shaders/ranAt.wgsl`).
use base::bytemuck;
use world::moment::ran::{Ask, Done, SIDE};

use crate::data::Data;
use crate::groups::Groups;
use crate::programs::{Made, Programs};
use crate::times::Times;

const ASK: &str = "ranAsk_";
const PICTURE: &str = "u_ran";
const POINTS: u64 = (SIDE * SIDE) as u64;
/// The water twice over, its bed, what is read of it: 14 MB with the picture.
const LISTS: [(&str, u64); 3] = [("ranWater_", 2 * POINTS * 16), ("ranBed_", POINTS * 8), ("ranMade_", POINTS * 8)];
/// What works it out, in order: the first and the last once a frame, those between once a step.
const STEPS: [&str; 4] = ["ran_laid", "ran_run", "ran_filled", "ran_told"];
type Step<'a> = (&'a wgpu::ComputePipeline, &'a wgpu::BindGroup);

pub struct Ran {
    ask: wgpu::Buffer,
    lists: [wgpu::Buffer; 3],
    picture: wgpu::Texture,
    view: wgpu::TextureView,
    /// How many steps this frame has still to take; None: it does not run.
    steps: Option<u32>,
    runs: bool,
    done: Done,
}
impl Ran {
    pub(crate) fn new(device: &wgpu::Device, room: bool) -> Ran {
        use wgpu::BufferUsages as U;
        let buffer = |name, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size, usage, mapped_at_creation: false });
        let side = if room { SIDE as u32 } else { 1 };
        let picture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(PICTURE),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Ran {
            ask: buffer(ASK, size_of::<Ask>() as u64, U::UNIFORM | U::COPY_DST),
            lists: LISTS.map(|(name, size)| buffer(name, if room { size } else { 16 }, U::STORAGE | U::COPY_SRC | U::COPY_DST)),
            view: picture.create_view(&Default::default()),
            picture,
            steps: None,
            runs: false,
            done: Done::default(),
        }
    }
    /// Among a view's own, by their names.
    pub(crate) fn put(&self, data: &mut Data) {
        for (name, b) in LISTS.iter().map(|l| l.0).zip(&self.lists).chain([(ASK, &self.ask)]) {
            data.buffers.insert(name.into(), b.clone());
        }
        data.pictures.insert(PICTURE.into(), self.view.clone());
    }
    /// What a moment tells of it.
    pub(crate) fn told(&mut self, queue: &crate::writes::Queue, ask: &Ask) {
        queue.put(&self.ask, 0, bytemuck::bytes_of(&self.done.told(ask)));
        self.runs = ask.stood[3] > 0.0;
        self.steps = self.runs.then_some(ask.steps[0]);
    }
    /// A step more in the next frame, though the clock stands: for a timing, whose frames are all of one moment.
    pub(crate) fn again(&mut self) {
        self.steps = self.runs.then_some(1);
    }
    /// The water has just been drawn from above, for the next frame to read its bed by.
    pub(crate) fn from_above(&mut self) {
        self.done.from_above();
    }
    /// This frame's, once all that works it out is there.
    pub(crate) fn beat(&mut self, encoder: &mut wgpu::CommandEncoder, (programs, groups): (&Programs, &Groups), times: Option<&mut Times>) {
        let by = |name: &str| {
            let Some(Made::Runs(run)) = programs.get(name, None) else { return None };
            Some((run, &groups.own.get(name)?.0))
        };
        let [Some(a), Some(b), Some(c), Some(d)] = STEPS.map(by) else { return };
        // (A frame drawn again of one moment takes no step more.)
        let Some(steps) = self.steps.take() else { return };
        self.work(encoder, &groups.shared, [a, b, c, d], (true, steps), times.map(|t| t.computing("ran")));
        self.done.worked();
    }
    fn work(&self, encoder: &mut wgpu::CommandEncoder, shared: &[wgpu::BindGroup; 3], [laid, run, filled, told]: [Step<'_>; 4], (lays, steps): (bool, u32), marks: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        {
            let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("the water near the eye"), timestamp_writes: marks });
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            let mut one = |(run, own): Step<'_>| {
                p.set_pipeline(run);
                p.set_bind_group(3, own, &[]);
                p.dispatch_workgroups(SIDE as u32 / 8, SIDE as u32 / 8, 1);
            };
            if lays {
                one(laid);
            }
            for _ in 0..steps {
                one(run);
                one(filled);
            }
            one(told);
        }
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * SIDE as u32), rows_per_image: Some(SIDE as u32) };
        encoder.copy_buffer_to_texture(wgpu::TexelCopyBufferInfo { buffer: &self.lists[2], layout }, self.picture.as_image_copy(), self.picture.size());
    }
}

/// A frame asked of it by itself: its own ask; the sea's waves of that moment; its water from above, where it reads its bed anew (`beds.wgsl`: its points row after row, each how deep, how
/// high its top, how much drawn apart, how cold).
pub type Asked = (Ask, (world::moment::waves::Ask, world::moment::waves::Told), Option<Vec<[f32; 4]>>);

/// The water as it goes, frame after frame, begun as told (water: how much, m, how fast along x and z, how white; beds: how deep under the still level, m, and that level), row after row; with
/// the waves of each of its frames coming in, seen after every so many of them (each; the last one it was, then all of it): for tests, never in a frame.
pub fn asked(device: &wgpu::Device, queue: &crate::writes::Queue, beds: &[[f32; 2]], water: &[[f32; 4]], frames: impl Iterator<Item = Asked>, each: usize, mut see: impl FnMut(usize, Vec<[f32; 4]>)) -> Result<(), String> {
    let (alone, ran, mut waves) = (crate::by_itself::Alone::new(device), Ran::new(device, true), crate::waves::Waves::new(device));
    let size = wgpu::Extent3d { width: crate::waters::BEDS, height: crate::waters::BEDS, depth_or_array_layers: 1 };
    let above = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(crate::waters::NAME),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: crate::pictures::BEDS_AS,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let beds_ = above.create_view(&Default::default());
    let steps = STEPS.map(|name| {
        alone.runs(name, |name| {
            Some(match name {
                ASK => ran.ask.as_entire_binding(),
                "u_beds" => wgpu::BindingResource::TextureView(&beds_),
                _ => match LISTS.iter().position(|l| l.0 == name) {
                    Some(k) => ran.lists[k].as_entire_binding(),
                    None => waves.bound(name)?,
                },
            })
        })
    });
    let [a, b, c, d] = steps.map(|s| s.map_err(|e| e.to_string()));
    let steps = [a?, b?, c?, d?];
    let sea = waves.steps(&alone)?;
    queue.put(&ran.lists[0], 0, bytemuck::cast_slice(water));
    queue.put(&ran.lists[1], 0, bytemuck::cast_slice(beds));
    for (k, (ask, comes, seen)) in frames.enumerate() {
        let mut encoder = device.create_command_encoder(&Default::default());
        queue.put(&ran.ask, 0, bytemuck::bytes_of(&ask));
        if let Some(seen) = &seen {
            queue.lay(above.as_image_copy(), bytemuck::cast_slice(seen), size);
        }
        if comes.1.world[0] > 0.0 {
            waves.told(queue, &comes);
            waves.made(&mut encoder, &alone.shared, [0, 1, 2, 3, 4].map(|k| (&sea[k].0, &sea[k].1)), None);
        }
        ran.work(&mut encoder, &alone.shared, [0, 1, 2, 3].map(|k| (&steps[k].0, &steps[k].1)), (seen.is_some(), ask.steps[0]), None);
        if (k + 1) % each == 0 {
            see(k, alone.read(queue, encoder, &ran.lists[0], POINTS * 16)?);
        } else {
            queue.send(encoder.finish());
            device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
