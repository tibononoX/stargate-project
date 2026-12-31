//! What is worked out by the card of an air: the light it scatters many times and the sky's light on the land, once a world; the sky's picture, each beat. The
//! second and the third read back, some beats later, for the eye and the land's light.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::bytemuck;
use base::num::V4;
use rules::light::lum;
use rules::light::sky_light::{SKY_LIGHT, SkyLight};
use world::given::Frame;
use world::moment::{Back, Moment};
use world::sky::eye::Read;

use crate::bound::made;
use crate::data::Data;
use crate::groups::{Groups, Source};
use crate::programs::{Made, Programs};
use crate::writes::Writes;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const WIDE: u32 = 256;
const HIGH: u32 = 128;
/// Their programs, what each draws into, how large.
const ALL: [(&str, &str, [u32; 2]); 3] =
    [("many", "u_manyTimes", [64, 32]), ("skylight", "u_skyLight", [SKY_LIGHT[0] as u32, SKY_LIGHT[1] as u32]), ("skyview", "u_skyView", [WIDE, HIGH])];
/// The first two are held so many times as bright as they are, or a deep dusk fell under the least step of 16 bits and came down in stairs (`FAINTS_`, draw/shaders/bound.wgsl).
const HELD: f64 = 16384.0;
/// The sky's picture is read back every so many beats.
const READ: u32 = 6;

struct Table {
    into: wgpu::TextureView,
    frame: wgpu::Buffer,
    /// Groups 0 and 2: its own numbers; in the place of what it draws into, a picture of one point.
    groups: [wgpu::BindGroup; 2],
}
/// A picture on its way back from the card.
struct Coming {
    from: wgpu::Texture,
    to: wgpu::Buffer,
    row: u32,
    here: Arc<AtomicBool>,
    state: State,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Copied,
    Asked,
}
pub struct Tables {
    all: [Table; 3],
    /// Those made once a world are made.
    made: bool,
    light: Coming,
    sky: Coming,
    /// How open the eye was in the picture that is coming; beats since the last was asked for.
    open: f64,
    beats: u32,
    top: f64,
    /// What each is told, put together.
    told: Box<Frame>,
}

impl Tables {
    /// `top`: how high its world's air reaches, radii. `data` is to have its other pictures already: what they read of an air.
    pub fn new(device: &wgpu::Device, programs: &Programs, data: &mut Data, top: f64) -> Result<Tables, String> {
        use wgpu::TextureUsages as U;
        let picture = |label, [width, height]: [u32; 2]| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let textures = ALL.map(|(_, name, size)| picture(name, size));
        for ((_, name, _), t) in ALL.iter().zip(&textures) {
            data.pictures.insert((*name).into(), t.create_view(&Default::default()));
        }
        let none = picture("none", [1, 1]).create_view(&Default::default());
        let table = |k: usize| {
            let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
            let frame = device.create_buffer(&wgpu::BufferDescriptor { label: Some(ALL[k].0), size: size_of::<Frame>() as u64, usage, mapped_at_creation: false });
            let lattices = data.buffers.get("lattices").ok_or("no lattices")?.clone();
            let from = Source { data, pictures: None, draws: None, own: Some([&frame, &lattices]), numbers: &[], but: &[(ALL[k].1, &none)] };
            let group = |g: usize| from.group(device, ALL[k].0, &programs.shared[g], made::SHARED[g]);
            let groups = [group(0)?, group(2)?];
            Ok::<_, String>(Table { into: textures[k].create_view(&Default::default()), frame, groups })
        };
        let all = [table(0)?, table(1)?, table(2)?];
        let [_, light, sky] = textures;
        Ok(Tables { all, made: false, light: Coming::new(device, light), sky: Coming::new(device, sky), open: 1.0, beats: 0, top, told: Box::new(bytemuck::Zeroable::zeroed()) })
    }

    /// Those there are to be drawn this beat. False: their programs are not there yet.
    pub fn draw(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, programs: &Programs, groups: &Groups, m: &Moment) -> bool {
        let by = |k: usize| match programs.get(ALL[k].0, None) {
            Some(Made::Draws(p)) => groups.own.get(ALL[k].0).map(|g| (p, &g.0)),
            _ => None,
        };
        let (Some(many), Some(light), Some(sky)) = (by(0), by(1), by(2)) else { return false };
        let f = &mut *self.told;
        *f = *m.sky;
        let mut one = |k: usize, by, f: &Frame| self.all[k].drawn(queue, encoder, ALL[k].0, &groups.shared[1], by, f);
        if !self.made {
            // (The land's light from its star overhead, as 1, and from nothing else; then each body's is so much of it.)
            f.u_manyOn = 0.0;
            one(0, many, f);
            (f.u_sunAt, f.u_star, f.u_manyOn) = ([0.0, 1.0, 0.0].into(), [1.0; 3].into(), 1.0);
            (f.u_bodyLight[0], f.u_airglow) = (V4::new(0.0, 0.0, 0.0, 0.0), [0.0; 3].into());
            one(1, light, f);
            *f = *m.sky;
        }
        (f.u_view.x, f.u_view.y) = (m.opened as f32, 0.0);
        one(2, sky, f);
        if !self.made {
            self.light.copy(encoder);
            self.made = true;
        }
        self.beats += 1;
        if self.sky.state == State::Idle && self.beats >= READ {
            self.sky.copy(encoder);
            (self.open, self.beats) = (m.adapt, 0);
        }
        true
    }

    /// Once the beat's work is the card's: what was copied asked for.
    pub fn sent(&mut self) {
        self.light.ask();
        self.sky.ask();
    }
    /// What has come since.
    pub fn back(&mut self, to: &mut Back) {
        if self.light.here() {
            let mut values = Vec::with_capacity(SKY_LIGHT[0] * SKY_LIGHT[1]);
            self.light.take(|_, v| values.push([v[0] / HELD, v[1] / HELD, v[2] / HELD]));
            to.light = Some(SkyLight { values, top: self.top });
        }
        if self.sky.here() {
            // (Its first rows are the lowest.)
            let mut sums = [0.0; 2];
            self.sky.take(|row, v| sums[usize::from(row >= HIGH / 2)] += lum([v[0], v[1], v[2]]));
            let [below, sky] = sums.map(|s| s / f64::from(WIDE * HIGH / 2) / self.open);
            to.read = Some(Read { sky, below });
        }
    }
}
impl Table {
    fn drawn(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, name: &str, land: &wgpu::BindGroup, by: (&wgpu::RenderPipeline, &wgpu::BindGroup), f: &Frame) {
        queue.put(&self.frame, 0, bytemuck::bytes_of(f));
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let colours = [Some(wgpu::RenderPassColorAttachment { view: &self.into, depth_slice: None, resolve_target: None, ops })];
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some(name), color_attachments: &colours, ..Default::default() });
        p.set_pipeline(by.0);
        for (k, group) in [&self.groups[0], land, &self.groups[1], by.1].into_iter().enumerate() {
            p.set_bind_group(k as u32, group, &[]);
        }
        p.draw(0..3, 0..1);
    }
}

impl Coming {
    fn new(device: &wgpu::Device, from: wgpu::Texture) -> Coming {
        let row = (from.width() * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let to = device.create_buffer(&wgpu::BufferDescriptor { label: Some("coming back"), size: u64::from(row * from.height()), usage, mapped_at_creation: false });
        Coming { from, to, row, here: Arc::new(AtomicBool::new(false)), state: State::Idle }
    }
    fn copy(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.row), rows_per_image: None };
        encoder.copy_texture_to_buffer(self.from.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &self.to, layout }, self.from.size());
        self.state = State::Copied;
    }
    fn ask(&mut self) {
        if self.state == State::Copied {
            let here = self.here.clone();
            here.store(false, Relaxed);
            self.to.slice(..).map_async(wgpu::MapMode::Read, move |r| here.store(r.is_ok(), Relaxed));
            self.state = State::Asked;
        }
    }
    fn here(&self) -> bool {
        self.state == State::Asked && self.here.load(Relaxed)
    }
    /// Each point told with its row; then it may be copied again.
    fn take(&mut self, mut of: impl FnMut(u32, [f64; 4])) {
        self.state = State::Idle;
        if let Ok(data) = self.to.slice(..).get_mapped_range() {
            for (k, row) in data.chunks_exact(self.row as usize).enumerate() {
                for b in row[..self.from.width() as usize * 8].chunks_exact(8) {
                    of(k as u32, core::array::from_fn(|c| half(u16::from_le_bytes([b[2 * c], b[2 * c + 1]]))));
                }
            }
        }
        self.to.unmap();
    }
}
/// A number kept in 16 bits.
fn half(v: u16) -> f64 {
    /// The least of them, 2^-24.
    const LEAST: f64 = 1.0 / 16_777_216.0;
    let (sign, e, m) = (u64::from(v >> 15), u64::from(v >> 10 & 31), u64::from(v & 1023));
    let of = match e {
        0 => m as f64 * LEAST,
        31 => f64::from(f32::MAX),
        // (Its own bits, moved where a longer number has them: by a power each, a picture of the sky was a ms of a frame.)
        _ => f64::from_bits((e + 1023 - 15) << 52 | m << 42),
    };
    if sign == 1 { -of } else { of }
}

#[cfg(test)]
mod tests {
    use super::{HELD, half};

    /// As dim as a night with no moon is told in many steps, not in one; and the brightest sky is not cut.
    #[test]
    fn a_deep_dusk_is_told_in_many_steps() {
        assert!(include_str!("../shaders/bound.wgsl").contains(&format!("const FAINTS_: f32 = {HELD:.1};")));
        assert!(1e-9 * HELD > 100.0 * half(1) && 1.5 * HELD < half(0x7bff));
    }

    #[test]
    fn numbers_of_16_bits() {
        for (v, is) in [(0x3c00u16, 1.0), (0xc000, -2.0), (0x3555, 0.333_251_953_125), (0x0001, 2f64.powi(-24)), (0x7bff, 65504.0)] {
            assert_eq!(half(v), is);
        }
    }
}
