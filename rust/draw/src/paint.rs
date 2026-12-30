//! The ground's textures of a world, painted by the card from its seed: a layer a beat, each once its painter is made, their half sizes, then each layer's mean read back.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::bytemuck::{self, Zeroable};
use base::num::V4;
use world::given::Frame;
use world::moment::LAYERS;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::{Made, Programs};
use crate::writes::Writes;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(crate) const NAME: &str = "u_ground";
const SIDE: u32 = 512;
const SIZES: u32 = SIDE.ilog2() + 1;
const ROW: u64 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as u64;

/// What each painter paints, by the materials' numbers: a family of grounds a program (`shaders/programs.txt`, `paint.0` on), made side by side.
const PARTS: [&[i32]; 9] = [&[1, 14, 15], &[3, 18, 19], &[6, 16, 17], &[4, 8, 20, 21], &[5, 9, 10, 22, 23, 24], &[11, 12, 13], &[0, 2, 7, 25, 26, 27], &[28, 29, 30], &[31]];
fn part(layer: u32) -> Option<u32> {
    PARTS.iter().position(|p| p.contains(&(layer as i32 / 2))).map(|p| p as u32)
}
/// How far it is.
#[derive(Clone, Copy, PartialEq)]
enum At {
    /// Those painted, a bit each.
    Painting(u64),
    /// Their means copied; asked for.
    Copied,
    Asked,
    Done,
}
pub struct Paint {
    texture: wgpu::Texture,
    /// Each layer's numbers; then what each size but the last is read by.
    told: Vec<wgpu::BindGroup>,
    sizes: Vec<wgpu::BindGroup>,
    means: wgpu::Buffer,
    here: Arc<AtomicBool>,
    at: At,
}

impl Paint {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, programs: &Programs, data: &mut Data, (seed, stuff): (u32, (i32, f32))) -> Result<Paint, String> {
        use wgpu::{BufferUsages as B, TextureUsages as U, TextureViewDimension::D2Array};
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: LAYERS as u32 },
            mip_level_count: SIZES,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        data.pictures.insert(NAME.into(), texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D2Array), ..Default::default() }));
        let lattices = data.buffers.get("lattices").ok_or("no lattices")?.clone();
        let buffer = |size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("the paint's"), size, usage: usage | B::COPY_DST, mapped_at_creation: false });
        let mut frame = Box::new(Frame::zeroed());
        frame.u_paint_seed = seed;
        (frame.u_paint_rock, frame.u_paint_life) = stuff;
        let told = (0..LAYERS as i32)
            .map(|k| {
                let b = buffer(size_of::<Frame>() as u64, B::UNIFORM);
                (frame.u_paint_material, frame.u_paint_variant) = (k / 2, k % 2);
                queue.put(&b, 0, bytemuck::bytes_of(&*frame));
                Source::of_a_piece(data, &b, &lattices).group(device, "a layer", &programs.shared[0], made::SHARED[0])
            })
            .collect::<Result<_, _>>()?;
        let own = made::PROGRAMS.iter().find(|p| p.name == "halve").ok_or("no halve")?.own;
        let sizes = (0..SIZES - 1)
            .map(|size| {
                let view = texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D2Array), base_mip_level: size, mip_level_count: Some(1), ..Default::default() });
                Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &[(NAME, &view)] }.group(device, "a size", &programs.own["halve"], own)
            })
            .collect::<Result<_, _>>()?;
        let means = buffer(LAYERS as u64 * ROW, B::MAP_READ);
        Ok(Paint { texture, told, sizes, means, here: Arc::default(), at: At::Painting(0) })
    }

    /// A layer more, of those whose painter is there, with its half sizes; after the last, the means copied.
    pub fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, shared: &[wgpu::BindGroup; 3], none: &wgpu::BindGroup) {
        let At::Painting(done) = self.at else { return };
        let Some(Made::Draws(halve)) = programs.get("halve", None) else { return };
        let next = (0..LAYERS as u32).filter(|k| done >> k & 1 == 0).find_map(|k| match programs.get("paint", part(k)) {
            Some(Made::Draws(p)) => Some((k, p)),
            _ => None,
        });
        let Some((layer, paint)) = next else { return };
        for size in 0..SIZES {
            let into = self.texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_mip_level: size,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            });
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("paint"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(if size == 0 { paint } else { halve });
            let own = if size == 0 { none } else { &self.sizes[size as usize - 1] };
            for (k, group) in [&self.told[layer as usize], &shared[1], &shared[2], own].into_iter().enumerate() {
                p.set_bind_group(k as u32, group, &[]);
            }
            p.draw(0..3, 0..1);
        }
        let from = wgpu::TexelCopyTextureInfo { mip_level: SIZES - 1, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..self.texture.as_image_copy() };
        let layout = wgpu::TexelCopyBufferLayout { offset: u64::from(layer) * ROW, bytes_per_row: Some(ROW as u32), rows_per_image: None };
        encoder.copy_texture_to_buffer(from, wgpu::TexelCopyBufferInfo { buffer: &self.means, layout }, wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 });
        let done = done | 1 << layer;
        self.at = if done.count_ones() == LAYERS as u32 { At::Copied } else { At::Painting(done) };
    }
    pub fn sent(&mut self) {
        if self.at == At::Copied {
            let here = self.here.clone();
            self.means.slice(..).map_async(wgpu::MapMode::Read, move |r| here.store(r.is_ok(), Relaxed));
            self.at = At::Asked;
        }
    }
    /// Each layer's mean, once: from then on it may be drawn with.
    pub fn back(&mut self) -> Option<[V4<f32>; LAYERS]> {
        if self.at != At::Asked || !self.here.load(Relaxed) {
            return None;
        }
        self.at = At::Done;
        let data = self.means.slice(..).get_mapped_range().ok()?;
        Some(core::array::from_fn(|k| V4::from(core::array::from_fn(|c| f32::from(data[k * ROW as usize + c]) / 255.0))))
    }
    /// All of it to be painted again once it is done, by its programs as they are now.
    pub fn anew(&mut self) {
        if self.at == At::Done {
            self.means.unmap();
            (self.here, self.at) = (Arc::default(), At::Painting(0));
        }
    }
    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each layer is painted by the program that has its rule: another's would leave it blank.
    #[test]
    fn a_ground_is_painted_by_its_own_painter() {
        for layer in 0..LAYERS as u32 {
            let of = part(layer).expect("each has its painter");
            let text = made::PROGRAMS.iter().find(|p| p.name == format!("paint.{of}")).and_then(|p| p.pixels).expect("it is told");
            let from = text.find("fn groundFace_").or(text.find("fn main_")).expect("its rules");
            let cases = text[from..].lines().take_while(|l| !l.contains("default")).filter_map(|l| l.split_once("case ")?.1.split_once(':'));
            let all: Vec<i32> = cases.flat_map(|(n, _)| n.split(',').map(|n| n.trim().parse().expect("a number")).collect::<Vec<_>>()).collect();
            assert_eq!(all, PARTS[of as usize], "paint.{of}");
        }
    }
}
