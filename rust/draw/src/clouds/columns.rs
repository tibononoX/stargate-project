//! The columns of the clouds near, worked out ahead (docs/rust-weather-plan/12-phases.md, weather 5): three windows round the eye, each a strip a beat into the one of its two
//! pictures that is not read (`pass/cloudColumns.wgsl`), then turned to. What the flat clouds ask at every pixel, the march (`pass/cloudMarch.wgsl`) reads here, twice a step.
use base::bytemuck::{self, Pod, Zeroable};
use world::map::ways::{V3, cross, dot};

use crate::groups::Groups;
use crate::programs::{Made, Programs};

/// As the shaders name what is here: what it is asked, what it makes, what its readers are told, its picture.
pub(crate) const ASK: &str = "columnsAsk_";
pub(crate) const MADE: &str = "columnsMade_";
pub(crate) const HELD: &str = "columnsHeld_";
pub(crate) const PICTURE: &str = "u_cloudColumns";
/// How far each window's edges are from its middle, km; how many points a side; in how many strips it is made.
pub const WIDE: [f64; 3] = [24.0, 96.0, 384.0];
const SIDE: u32 = 768;
const STRIPS: u32 = 4;
/// How far from its middle the eye may go before a window is laid anew round it, of its width; and how far its clouds may drift, of a point's, before it is made again.
const LEAVES: f64 = 0.12;
const DRIFTS: f64 = 0.1;
/// As fast as any goes, km an hour of the world's: a window is made again by the clock as if all went so.
const FASTEST: f64 = 60.0;
/// How far aside the wind leans what stands in it, a km of its height, for each km/h of it; and the most.
const LEANS: [f64; 2] = [0.007, 0.3];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Ask {
    middle: [f32; 4],
    across: [f32; 4],
    down: [f32; 4],
    strip: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Held {
    windows: [[[f32; 4]; 3]; 3],
    slid: [f32; 4],
    leans: [f32; 4],
}
/// A window as it is read, or as it is being made: its middle, east and north; which hour it was begun at, and with how much of the showers round the eye.
#[derive(Clone, Copy, Debug)]
struct Window {
    axes: [V3; 3],
    hours: f64,
    singly: f32,
}
pub struct Columns {
    ask: wgpu::Buffer,
    list: wgpu::Buffer,
    told: wgpu::Buffer,
    picture: wgpu::Texture,
    view: wgpu::TextureView,
    windows: [Option<Window>; 3],
    /// Which of its two pictures each is read from.
    slot: [u32; 3],
    /// The one being made, and how many of its strips are.
    making: Option<(usize, Window, u32)>,
    /// How far the wind has carried what is smaller than a column, km, and when that was last told.
    slid: V3,
    last: Option<f64>,
}
fn four(v: V3, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}
fn round(eye: V3) -> [V3; 3] {
    let l = base::sums::far(eye[0], eye[2]).max(1e-9);
    let east = [eye[2] / l, 0.0, -eye[0] / l];
    [eye, east, cross(eye, east)]
}
/// Which window is to be made next, if any: one that is not there, the widest first, for it is seen by the most of the view; else the nearest that the eye has left or whose clouds have drifted.
fn next(windows: &[Option<Window>; 3], (hours, eye, radius): (f64, V3, f64), singly: f32) -> Option<usize> {
    let stale = |k: usize| {
        let Some(w) = &windows[k] else { return true };
        let gone: V3 = core::array::from_fn(|i| eye[i] - w.axes[0][i]);
        let point = 2.0 * WIDE[k] / f64::from(SIDE);
        dot(gone, gone).sqrt() * radius > LEAVES * WIDE[k] || (hours - w.hours).abs() * FASTEST > DRIFTS * point || (singly - w.singly).abs() > 0.02
    };
    (0..3).rev().find(|k| windows[*k].is_none()).or_else(|| (0..3).find(|k| stale(*k)))
}
impl Columns {
    pub fn new(device: &wgpu::Device) -> Columns {
        use wgpu::BufferUsages as U;
        let buffer = |label, size: usize, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage, mapped_at_creation: false });
        let picture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(PICTURE),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 12 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Columns {
            ask: buffer(ASK, size_of::<Ask>(), U::UNIFORM | U::COPY_DST),
            list: buffer(MADE, (16 * SIDE * SIDE / STRIPS) as usize, U::STORAGE | U::COPY_SRC),
            told: buffer(HELD, size_of::<Held>(), U::UNIFORM | U::COPY_DST),
            view: picture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }),
            picture,
            windows: [None; 3],
            slot: [0; 3],
            making: None,
            slid: [0.0; 3],
            last: None,
        }
    }
    pub(crate) fn buffers(&self) -> [(&'static str, &wgpu::Buffer); 3] {
        [(ASK, &self.ask), (MADE, &self.list), (HELD, &self.told)]
    }
    pub(crate) fn view(&self) -> &wgpu::TextureView {
        &self.view
    }
    /// Whether all three are there to be read.
    pub fn whole(&self) -> bool {
        self.windows.iter().all(Option::is_some)
    }
    /// A beat: a strip of the window that needs it most, and what its readers are told. `hours` of the world's, the eye the way `eye` in its map's frame, a world of so many km's radius, how much
    /// of the showers round the eye is seen, the wind aloft there, km/h in that frame.
    pub(crate) fn beat(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, (programs, groups): (&Programs, &Groups), at: (f64, V3, f64), (singly, aloft): (f32, V3)) {
        let (hours, eye, radius) = at;
        // (A moment put elsewhere by hand carries nothing.)
        let on = self.last.replace(hours).map_or(0.0, |l| hours - l);
        if (0.0..1.0).contains(&on) {
            self.slid = core::array::from_fn(|k| (self.slid[k] + aloft[k] * on) % AGAIN);
        }
        if self.making.is_none() {
            self.making = next(&self.windows, at, singly).map(|k| (k, Window { axes: round(eye), hours, singly }, 0));
        }
        if let (Some((k, w, strip)), Some(Made::Runs(by)), Some((own, _))) = (self.making, programs.get("cloudColumns", None), groups.own.get("cloudColumns")) {
            self.strip(queue, encoder, (by, own, groups), (k, &w, strip, radius));
            self.making = Some((k, w, strip + 1));
            if strip + 1 == STRIPS {
                (self.windows[k], self.slot[k], self.making) = (Some(w), 1 - self.slot[k], None);
            }
        }
        let swift = dot(aloft, aloft).sqrt();
        let leans = aloft.map(|v| v / swift.max(1e-9) * (LEANS[0] * swift).min(LEANS[1]));
        let windows = core::array::from_fn(|k| match &self.windows[k] {
            Some(w) => [four(w.axes[0], WIDE[k] / radius), four(w.axes[1], f64::from(self.slot[k])), four(w.axes[2], 1.0)],
            None => [[0.0; 4]; 3],
        });
        queue.put(&self.told, 0, bytemuck::bytes_of(&Held { windows, slid: four(self.slid, 0.0), leans: four(leans, 0.0) }));
    }
    fn strip(&self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, (by, own, groups): (&wgpu::ComputePipeline, &wgpu::BindGroup, &Groups), (k, w, strip, radius): (usize, &Window, u32, f64)) {
        let (rows, half) = (SIDE / STRIPS, WIDE[k] / radius);
        let times = |v: V3, by: f64| four(v.map(|c| c * by), 0.0);
        let told = [SIDE as f32, (strip * rows) as f32, rows as f32, (2.0 * WIDE[k] / f64::from(SIDE)) as f32];
        queue.put(&self.ask, 0, bytemuck::bytes_of(&Ask { middle: four(w.axes[0], 0.0), across: times(w.axes[1], half), down: times(w.axes[2], -half), strip: told }));
        {
            let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("the clouds' columns"), timestamp_writes: None });
            for (g, group) in groups.shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.set_pipeline(by);
            p.set_bind_group(3, own, &[]);
            p.dispatch_workgroups(SIDE.div_ceil(8), rows.div_ceil(8), 1);
        }
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(8 * SIDE), rows_per_image: Some(rows) };
        let z = 2 * (2 * k as u32 + 1 - self.slot[k]);
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo { buffer: &self.list, layout },
            wgpu::TexelCopyTextureInfo { texture: &self.picture, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: strip * rows, z }, aspect: wgpu::TextureAspect::All },
            wgpu::Extent3d { width: SIDE, height: rows, depth_or_array_layers: 2 },
        );
    }
}
/// Past so many km the small shapes come round again: both of the march's blocks of them do (`cloudIn_`, 3.1 and 0.57 km), and a tower's bulges (17.67).
const AGAIN: f64 = 3.1 * 57.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// None is there: the widest first; all there, none is made while nothing moves; the nearest first as the eye leaves it.
    #[test]
    fn the_window_that_needs_it_most_is_made() {
        let (eye, radius) = ([0.0, 0.0, 1.0], 6000.0);
        let w = Window { axes: round(eye), hours: 5.0, singly: 1.0 };
        assert_eq!(next(&[None; 3], (5.0, eye, radius), 1.0), Some(2));
        assert_eq!(next(&[Some(w), None, Some(w)], (5.0, eye, radius), 1.0), Some(1));
        assert_eq!(next(&[Some(w); 3], (5.0, eye, radius), 1.0), None);
        let on = world::map::ways::unit([4.0 / radius, 0.0, 1.0]);
        assert_eq!(next(&[Some(w); 3], (5.0, on, radius), 1.0), Some(0), "4 km on, its smallest alone is left");
        assert!(next(&[Some(w); 3], (6.0, eye, radius), 1.0).is_some(), "an hour on its clouds have drifted");
        for wide in [3.1, 0.57, 17.67] {
            assert!((AGAIN / wide - (AGAIN / wide).round()).abs() < 1e-9, "the shapes {wide} km wide jump as the drift comes round");
        }
    }
}
