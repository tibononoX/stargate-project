//! The planet's ground as it is from afar, unlit, baked once a world onto the six faces of a cube: what the star map lays on the gate's world's ball
//! (today's maps/groundWorker.ts, by the land's own colours: pass/globed.wgsl).
use crate::programs::{Made, Programs};

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Points a face, as today's gate's world (ground.ts GROUND_SIDE).
pub const SIDE: u32 = 512;
/// Points a face of another world's, as today's (ground.ts NEIGHBOUR_SIDE).
pub const SMALL: u32 = 128;
/// The smallest copy a kept ground has (today's surfaceTexture.ts SMALLEST).
pub const LEAST: u32 = 8;

/// So many sizes a kept ground of `side` points a face has, down to `LEAST`.
pub const fn levels(side: u32) -> u32 {
    (side / LEAST).ilog2() + 1
}

/// What faces reflect on the mean over the ball (today's groundWorker.ts lightOf): each texel's colour made light, by how much of the ball it covers.
pub fn mean_of(faces: &[u8], side: usize) -> [f64; 3] {
    let mut sum = [0.0; 4];
    for (t, px) in faces.chunks_exact(4).enumerate() {
        let (i, j) = (t % side, (t / side) % side);
        let (a, b) = ((2.0 * (i as f64 + 0.5)) / side as f64 - 1.0, (2.0 * (j as f64 + 0.5)) / side as f64 - 1.0);
        let w = 1.0 / (1.0 + a * a + b * b).powf(1.5);
        for c in 0..3 {
            sum[c] += w * rules::light::reflects(f64::from(px[c]) / 255.0);
        }
        sum[3] += w;
    }
    core::array::from_fn(|c| sum[c] / sum[3].max(1e-9))
}
/// Each point the mean of the four under it: read at the middle of the four, smoothly.
const HALVE: &str = "
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var read: sampler;
@vertex
fn corners(@builtin(vertex_index) k: u32) -> @builtin(position) vec4f {
  return vec4f(f32(k / 2u) * 4.0 - 1.0, f32(k % 2u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  return textureSampleLevel(picture, read, at.xy * 2.0 / vec2f(textureDimensions(picture)), 0.0);
}
";

pub struct Globed {
    /// The six faces one under the other, as they are painted; then the cube they are copied into.
    flat: wgpu::Texture,
    cube: wgpu::Texture,
    view: wgpu::TextureView,
    baked: bool,
}

impl Globed {
    pub fn new(device: &wgpu::Device) -> Globed {
        let made = |label: &str, height: u32, layers: u32, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: SIDE, height, depth_or_array_layers: layers },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        use wgpu::TextureUsages as U;
        let flat = made("the ground's faces", 6 * SIDE, 1, U::RENDER_ATTACHMENT | U::COPY_SRC | U::TEXTURE_BINDING);
        let cube = made("the ground's cube", SIDE, 6, U::TEXTURE_BINDING | U::COPY_DST);
        let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
        Globed { flat, cube, view, baked: false }
    }

    /// Baked, once its program is there and the frame told: the world's own numbers, its map, its climate.
    pub fn bake(&mut self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, shared: &[wgpu::BindGroup; 3], own: Option<&(wgpu::BindGroup, bool)>) {
        let (false, Some(Made::Draws(globed)), Some((group, sees))) = (self.baked, programs.get("globed", None), own) else { return };
        {
            let into = self.flat.create_view(&Default::default());
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the ground's faces"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(globed);
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.set_bind_group(3, group, if *sees { &[0] } else { &[] });
            p.draw(0..3, 0..1);
        }
        for face in 0..6 {
            let from = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: face * SIDE, z: 0 }, ..self.flat.as_image_copy() };
            let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: 0, z: face }, ..self.cube.as_image_copy() };
            encoder.copy_texture_to_texture(from, to, wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 });
        }
        self.baked = true;
    }
    /// The cube, once baked.
    pub fn cube(&self) -> Option<&wgpu::TextureView> {
        self.baked.then_some(&self.view)
    }
    /// The ground as another world's is kept, `side` points a face (today's NEIGHBOUR_SIDE, 128, or as fine as the gate's world's, 512), with its
    /// smaller copies down to `LEAST` (today's surfaceTexture.ts mipsOf): its faces halved, each point the mean of the four under it, put on a cube
    /// of its own. None till it is baked.
    pub fn kept(&self, device: &wgpu::Device, queue: &wgpu::Queue, side: u32) -> Option<wgpu::Texture> {
        if !self.baked || side > SIDE || !side.is_power_of_two() || side < LEAST {
            return None;
        }
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("the ground halved"), source: wgpu::ShaderSource::Wgsl(HALVE.into()) });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("the ground halved"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("pixels"), compilation_options: Default::default(), targets: &[Some(FORMAT.into())] }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        use wgpu::TextureUsages as U;
        let levels = levels(side);
        let cube = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("a world's ground kept"),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 6 },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: U::TEXTURE_BINDING | U::COPY_DST | U::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        let (mut from, mut size) = (None::<wgpu::Texture>, SIDE);
        loop {
            // (This size's faces into the cube, once it is as small as it keeps.)
            if size <= side {
                let flat = from.as_ref().unwrap_or(&self.flat);
                for face in 0..6 {
                    let at = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: face * size, z: 0 }, ..flat.as_image_copy() };
                    let to = wgpu::TexelCopyTextureInfo { mip_level: (side / size).ilog2(), origin: wgpu::Origin3d { x: 0, y: 0, z: face }, ..cube.as_image_copy() };
                    encoder.copy_texture_to_texture(at, to, wgpu::Extent3d { width: size, height: size, depth_or_array_layers: 1 });
                }
            }
            if size <= LEAST {
                break;
            }
            size /= 2;
            let into = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("the ground halved"),
                size: wgpu::Extent3d { width: size, height: 6 * size, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let read = from.as_ref().unwrap_or(&self.flat).create_view(&Default::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("the ground halved"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&read) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) }],
            });
            {
                let view = into.create_view(&Default::default());
                let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
                let colours = [Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops })];
                let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the ground halved"), color_attachments: &colours, ..Default::default() });
                p.set_pipeline(&pipeline);
                p.set_bind_group(0, &group, &[]);
                p.draw(0..3, 0..1);
            }
            from = Some(into);
        }
        queue.submit([encoder.finish()]);
        Some(cube)
    }
    /// The faces read back, one under the other, waited for: for tools and tests.
    pub fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Vec<u8>, String> {
        crate::pictures::read_layer(device, queue, &self.flat, 0)
    }
}

/// The grounds the sky's bodies are drawn with (today's glSky360.ts `planetGrounds`, `nearGround`): their kept cubes copied into one picture of six
/// layers a place (`u_planetGrounds`, `SMALL` a side, its smaller copies), and the finer one's into another (`u_planetNear`, `SIDE`); which is in each,
/// each copied once, as it comes.
pub struct SkyGrounds {
    pub all: wgpu::Texture,
    pub near: wgpu::Texture,
    held: Vec<Option<i32>>,
    near_held: Option<i32>,
}
impl SkyGrounds {
    pub fn new(device: &wgpu::Device, places: u32) -> SkyGrounds {
        let made = |label: &str, side: u32, layers: u32| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
                mip_level_count: levels(side),
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                // (Read as light, as today's SRGB8_ALPHA8: as they are painted, a planet's land came out bleached in the sky. Ticket 24.)
                format: FORMAT.add_srgb_suffix(),
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        SkyGrounds { all: made("the sky's grounds", SMALL, 6 * places), near: made("the near one's ground", SIDE, 6), held: vec![None; places as usize], near_held: None }
    }
    /// Each place's kept cube (by the number it is kept by), copied if it is not there yet; the finer one's. Copies only on the card.
    pub fn put(&mut self, encoder: &mut wgpu::CommandEncoder, places: &[Option<(i32, &wgpu::Texture)>], near: Option<(i32, &wgpu::Texture)>) {
        for (k, place) in places.iter().enumerate().take(self.held.len()) {
            let Some((key, cube)) = place else { continue };
            if self.held[k] != Some(*key) && cube.width() == SMALL && cube.mip_level_count() == levels(SMALL) {
                copy(encoder, cube, &self.all, 6 * k as u32);
                self.held[k] = Some(*key);
            }
        }
        if let Some((key, cube)) = near
            && self.near_held != Some(key)
            && cube.width() == SIDE
            && cube.mip_level_count() == levels(SIDE)
        {
            copy(encoder, cube, &self.near, 0);
            self.near_held = Some(key);
        }
    }
}
/// A kept cube's six faces, every size, into layers of a picture from `layer`.
fn copy(encoder: &mut wgpu::CommandEncoder, cube: &wgpu::Texture, into: &wgpu::Texture, layer: u32) {
    for level in 0..cube.mip_level_count() {
        let side = cube.width() >> level;
        let from = wgpu::TexelCopyTextureInfo { mip_level: level, ..cube.as_image_copy() };
        let to = wgpu::TexelCopyTextureInfo { mip_level: level, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..into.as_image_copy() };
        encoder.copy_texture_to_texture(from, to, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 6 });
    }
}
