//! How much of the sun's disc is seen from the eye (today's sunSeen.ts; the owner, 2026-12-21, its glare drawn through the woods as if they were not there):
//! sixteen points spread over the disc of each of its suns, drawn once all that stands is and the open gate's water (list.rs, the pass "through": before that water
//! was there, till 2026-12-25, the sun's glare lay over it, and another sun's over all) at the depth nothing drawn has, an occlusion query each, read
//! a frame or two later. Their share seen holds its glare in the eye and its veil (world::moment::light). Out of the view (its points clipped), as
//! last seen; from a ship's rooms, as its walls are before it (desk/src/jumpered.rs `suns_behind_walls`).
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use crate::writes::Writes;

/// How many points over its disc; how far out on it they go, in its radius. Each reading is taken whole: today's took 0.6 of each, and a sun gone behind
/// the leaves was still told some thousandths seen frames after, its glare a sun drawn where none is seen (2026-12-21).
pub const POINTS: usize = 16;
const OUT: f64 = 0.85;
/// Its own sun, and as many others as the frame tells the glare of.
pub const SUNS: usize = 3;
const ALL: usize = SUNS * POINTS;

#[cfg(target_arch = "wasm32")]
mod counted {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(module = "/src/counted.js")]
    extern "C" {
        pub fn catches(device: &JsValue);
        pub fn caught() -> JsValue;
        pub fn into(set: &JsValue);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle,
    /// Its points told: drawn with the frame.
    Asked,
    /// Its answers copied out of the frame, then asked to be read.
    Copied,
    Reading,
}

pub struct SunSeen {
    /// How many of each disc's points were in the window when last asked for, none where it was not.
    asked: [usize; SUNS],
    set: wgpu::QuerySet,
    /// The same as the browser has it, which our library does not give a pass (`counted.js`).
    #[cfg(target_arch = "wasm32")]
    its: wasm_bindgen::JsValue,
    spots: wgpu::Buffer,
    answers: wgpu::Buffer,
    read: wgpu::Buffer,
    state: State,
    drawn: Cell<bool>,
    here: Arc<AtomicBool>,
}

impl SunSeen {
    pub fn new(device: &wgpu::Device) -> SunSeen {
        let bytes = (ALL * 8) as u64;
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        #[cfg(target_arch = "wasm32")]
        if let Some(d) = device.as_webgpu() {
            counted::catches(d);
        }
        let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("sun seen"), ty: wgpu::QueryType::Occlusion, count: ALL as u32 });
        SunSeen {
            asked: [0; SUNS],
            #[cfg(target_arch = "wasm32")]
            its: counted::caught(),
            set,
            spots: buffer("the sun's points", (ALL * 16) as u64, wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST),
            answers: buffer("the sun's points seen", bytes, wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer("the sun's points read", bytes, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
            state: State::Idle,
            drawn: Cell::new(false),
            here: Arc::new(AtomicBool::new(false)),
        }
    }
    /// Asked again once the last is read: `see` as the land's draws have it; `suns` the way to each one's middle in the land's frame, and its radius (0: none).
    pub fn ask(&mut self, queue: &wgpu::Queue, see: &[f32; 16], suns: [[f32; 4]; SUNS]) {
        if self.state != State::Idle {
            return;
        }
        let way = |s: [f32; 4]| [0, 1, 2].map(|k| f64::from(s[k]));
        // (Those over the window's edge are drawn nowhere: a disc cut by it was told half hidden in an open sky, and stayed so once out of it.)
        self.asked = suns.map(|s| if s[3] > 0.0 && in_window(see, way(s)) { spots_of(way(s), f64::from(s[3])).iter().filter(|w| in_window(see, **w)).count() } else { 0 });
        if self.asked == [0; SUNS] {
            return;
        }
        let spots = suns.map(|s| spots_of(way(s), f64::from(s[3])).map(|w| [w[0] as f32, w[1] as f32, w[2] as f32, 0.0]));
        queue.put(&self.spots, 0, base::bytemuck::cast_slice(&spots));
        self.state = State::Asked;
    }
    /// The set its pass counts into, while it is asked: told as that pass is begun.
    pub fn counting(&self) -> Option<&wgpu::QuerySet> {
        #[cfg(target_arch = "wasm32")]
        if self.state == State::Asked {
            counted::into(&self.its);
        }
        (self.state == State::Asked).then_some(&self.set)
    }
    /// Each point, counted: its program set.
    pub fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.state != State::Asked {
            return;
        }
        p.set_vertex_buffer(0, self.spots.slice(..));
        for k in 0..ALL as u32 {
            p.begin_occlusion_query(k);
            p.draw(k..k + 1, 0..1);
            p.end_occlusion_query();
        }
        self.drawn.set(true);
    }
    /// After the frame's passes: what they counted copied out; asked anew next frame where it was not drawn.
    pub fn copy(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if self.state != State::Asked {
            return;
        }
        self.state = if self.drawn.replace(false) {
            encoder.resolve_query_set(&self.set, 0..ALL as u32, &self.answers, 0);
            encoder.copy_buffer_to_buffer(&self.answers, 0, &self.read, 0, self.read.size());
            State::Copied
        } else {
            State::Idle
        };
    }
    /// Once the frame is the card's.
    pub fn sent(&mut self) {
        if self.state == State::Copied {
            let here = self.here.clone();
            here.store(false, Relaxed);
            self.read.slice(..).map_async(wgpu::MapMode::Read, move |r| here.store(r.is_ok(), Relaxed));
            self.state = State::Reading;
        }
    }
    /// How much of each is seen, 0 to 1, where a reading has come since; one that was not in the window is left as it is told.
    pub fn back(&mut self, seen: &mut Option<[f64; SUNS]>) {
        if self.state != State::Reading || !self.here.load(Relaxed) {
            return;
        }
        let passed = self.read.slice(..).get_mapped_range().ok().map(|d| {
            let of = |s: usize| d[s * POINTS * 8..][..POINTS * 8].chunks_exact(8).filter(|c| c.iter().any(|b| *b != 0)).count();
            core::array::from_fn::<_, SUNS, _>(of)
        });
        self.read.unmap();
        self.state = State::Idle;
        let Some(passed) = passed else { return };
        let seen = seen.get_or_insert([1.0; SUNS]);
        for s in (0..SUNS).filter(|s| self.asked[*s] > 0) {
            seen[s] = (passed[s] as f64 / self.asked[s] as f64).min(1.0);
        }
    }
}

/// The ways to the points over a disc `radius` (radians) round the way `sun` (a unit way): a sunflower's, even and in no rows.
pub fn spots_of(sun: [f64; 3], radius: f64) -> [[f64; 3]; POINTS] {
    let side = if sun[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = unit(cross(sun, side));
    let v = cross(u, sun);
    core::array::from_fn(|i| {
        let r = OUT * ((i as f64 + 0.5) / POINTS as f64).sqrt();
        let a = i as f64 * 2.399_963_229_728_653;
        let [x, y] = [r * a.cos(), r * a.sin()];
        unit([0, 1, 2].map(|k| sun[k] + radius * (x * u[k] + y * v[k])))
    })
}
/// Whether a way is within the window of `see` (column after column: a way, its fourth 0, the eye's place left out).
pub fn in_window(see: &[f32; 16], way: [f64; 3]) -> bool {
    let c = [0, 1, 3].map(|r| (0..3).map(|k| f64::from(see[4 * k + r]) * way[k]).sum::<f64>());
    c[2] > 0.0 && (c[0] / c[2]).abs() < 1.0 && (c[1] / c[2]).abs() < 1.0
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let l = if l > 0.0 { l } else { 1.0 };
    a.map(|c| c / l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_points_lie_on_its_disc() {
        let (sun, r) = (unit([0.3, 0.5, -0.8]), 0.01);
        for s in spots_of(sun, r) {
            let off = (s[0] * sun[0] + s[1] * sun[1] + s[2] * sun[2]).min(1.0).acos();
            assert!(off < r && off > 0.0, "{off}");
        }
    }

    #[test]
    fn ahead_is_in_the_window_behind_is_not() {
        let see = packet::eye::see(&packet::Eye { yaw: 0.0, pitch: 0.0, roll: 0.0, at: [0.0; 3], wide: 1.0 }, 1.0);
        assert!(in_window(&see, [0.0, 0.0, -1.0]));
        assert!(!in_window(&see, [0.0, 0.0, 1.0]));
        assert!(!in_window(&see, [1.0, 0.0, -0.1]));
    }
}
