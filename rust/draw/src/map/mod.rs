//! The star map in the game's view (`packet::map`, made by `ui`): today's map on the graphics card (glMap.ts), its programs put into WGSL
//! (rust/tools/today/mapShaders.mjs) but its points (points.wgsl, stars.wgsl, marks.wgsl), drawn as today's: the space behind and its stars over all,
//! the bodies farthest first each keeping its depth, the lines hidden by what stands in front of them, the marks over everything; the galaxy's glow
//! drawn once into a picture (glGalaxy.ts `picture`), its disc, its stars, the systems on it. Under the screens, cut to the map's part of the window.
//! Not a pass of the frame's list: it reads nothing of it.
mod blocks;
pub mod earth;
mod outlines;

use std::collections::HashMap;
use std::num::NonZeroU64;

use base::bytemuck;
use blocks::Block;
use packet::map::{Draw, Map, Meets, Program, Told, Value};

/// A star's, as star.wgsl has it: what its corners read first (made/star_corners.wgsl).
const STAR: Block = Block {
    bytes: 240,
    rows: &[
        ("u_quad", 0, 4, 1),
        ("u_lens", 16, 4, 1),
        ("u_depth", 32, 1, 1),
        ("u_zero", 36, 1, 1),
        ("u_px", 40, 1, 1),
        ("u_detail", 44, 1, 1),
        ("u_show", 48, 1, 1),
        ("u_frame", 64, 9, 1),
        ("u_core", 112, 3, 1),
        ("u_limb", 128, 3, 1),
        ("u_glow", 144, 4, 1),
        ("u_reach", 160, 1, 1),
        ("u_face", 176, 4, 1),
        ("u_waist", 192, 4, 1),
        ("u_pole", 208, 4, 1),
        ("u_power", 224, 1, 1),
    ],
};
/// The far stars' block, as points.wgsl has it.
const POINTS: Block = Block { bytes: 80, rows: &[("u_right", 0, 3, 1), ("u_up", 16, 3, 1), ("u_back", 32, 3, 1), ("u_lens", 48, 4, 1), ("u_dpr", 64, 1, 1), ("u_show", 68, 1, 1)] };
/// The galaxy's stars' and the systems' blocks, as stars.wgsl and marks.wgsl have them.
const STARS: Block = Block {
    bytes: 112,
    rows: &[("u_eye", 0, 3, 1), ("u_right", 16, 3, 1), ("u_up", 32, 3, 1), ("u_back", 48, 3, 1), ("u_lens", 64, 4, 1), ("u_f", 80, 1, 1), ("u_dpr", 84, 1, 1), ("u_show", 88, 1, 1), ("u_cell", 92, 1, 1), ("u_from", 96, 4, 1)],
};
const MARKS: Block = Block { bytes: 32, rows: &[("u_lens", 0, 4, 1), ("u_dpr", 16, 1, 1)] };
/// The galaxy's glow: so many pixels a side (glGalaxy.ts `PICTURE`), and its smaller copies down to one.
const PICTURE: u32 = 1024;
const LEVELS: u32 = 11;
const ALL: [Program; 9] = [Program::Space, Program::Points, Program::Line, Program::Star, Program::Hole, Program::World, Program::Disc, Program::Stars, Program::Marks];
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Over what is there, each colour already multiplied by how opaque it is (today's `blendFunc(ONE, ONE_MINUS_SRC_ALPHA)`).
const OVER: wgpu::BlendComponent =
    wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
/// What the maps are drawn with (ui/src/map: `Meets::`), for them to be made ahead: a test holds the list to what they ask.
const READY: [(Program, Meets); 13] = [
    (Program::Space, Meets::Over),
    (Program::Points, Meets::Over),
    (Program::Stars, Meets::Over),
    (Program::Marks, Meets::Over),
    (Program::Disc, Meets::Over),
    (Program::Line, Meets::Hidden),
    (Program::Line, Meets::Over),
    (Program::Star, Meets::Body),
    (Program::Star, Meets::Solid),
    (Program::Hole, Meets::Body),
    (Program::Hole, Meets::Solid),
    (Program::World, Meets::Body),
    (Program::World, Meets::Solid),
];
/// Each draw's numbers begin on so many bytes.
const STEP: u64 = 256;

fn block(p: Program) -> &'static Block {
    match p {
        Program::Space => &blocks::SPACE,
        Program::Points => &POINTS,
        Program::Line => &blocks::LINE,
        Program::Star => &STAR,
        Program::Hole => &blocks::HOLE,
        Program::World => &blocks::WORLD,
        Program::Disc => &blocks::DISC,
        Program::Stars => &STARS,
        Program::Marks => &MARKS,
    }
}
/// Its two modules' texts: its corners', its pixels'.
fn texts(p: Program) -> [&'static str; 2] {
    match p {
        Program::Space => [include_str!("../../shaders/map/made/space_corners.wgsl"), include_str!("../../shaders/map/made/space.wgsl")],
        Program::Points => [include_str!("../../shaders/map/points.wgsl"); 2],
        Program::Line => [include_str!("../../shaders/map/made/line_corners.wgsl"), include_str!("../../shaders/map/made/line.wgsl")],
        Program::Star => [include_str!("../../shaders/map/made/star_corners.wgsl"), include_str!("../../shaders/map/star.wgsl")],
        Program::Hole => [include_str!("../../shaders/map/made/hole_corners.wgsl"), concat!(include_str!("../../shaders/bent.wgsl"), include_str!("../../shaders/map/hole.wgsl"))],
        Program::World => [include_str!("../../shaders/map/made/world_corners.wgsl"), include_str!("../../shaders/map/made/world.wgsl")],
        Program::Disc => [include_str!("../../shaders/map/made/disc_corners.wgsl"), include_str!("../../shaders/map/made/disc.wgsl")],
        Program::Stars => [include_str!("../../shaders/map/stars.wgsl"); 2],
        Program::Marks => [include_str!("../../shaders/map/marks.wgsl"); 2],
    }
}
const GLOW: [&str; 2] = [include_str!("../../shaders/map/made/glow_corners.wgsl"), include_str!("../../shaders/map/glow.wgsl")];
const HALVE: &str = include_str!("../../shaders/map/halve.wgsl");

/// A draw's numbers laid into its block, by their names: a list's each on a four of floats, a matrix by columns of four.
pub fn laid(b: &Block, told: &Told) -> Vec<u8> {
    let mut out = vec![0u8; b.bytes];
    for (name, value) in told {
        let Some(&(_, at, floats, n)) = b.rows.iter().find(|r| r.0 == *name) else { continue };
        match value {
            Value::I(i) => out[at..at + 4].copy_from_slice(&i.to_le_bytes()),
            Value::F(v) => {
                // (A matrix's columns, a list's each: on a four of floats; a lone vector packed.)
                let (each, step) = if floats == 9 { (3, 16) } else if n > 1 { (floats, 16) } else { (floats, floats * 4) };
                for (k, x) in v.iter().enumerate() {
                    let place = at + (k / each) * step + (k % each) * 4;
                    if place + 4 <= out.len() && k < each * n.max(if floats == 9 { 3 } else { 1 }) {
                        out[place..place + 4].copy_from_slice(&x.to_le_bytes());
                    }
                }
            }
        }
    }
    out
}

pub struct Mapper {
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    pipelines: HashMap<(Program, Meets), wgpu::RenderPipeline>,
    modules: HashMap<Program, [wgpu::ShaderModule; 2]>,
    told: Option<(wgpu::Buffer, HashMap<Program, wgpu::BindGroup>)>,
    quad: wgpu::Buffer,
    lines: Option<wgpu::Buffer>,
    /// Points kept by their id; this frame's own.
    kept: HashMap<u64, wgpu::Buffer>,
    fresh: Vec<wgpu::Buffer>,
    depth: Option<(wgpu::Texture, wgpu::TextureView)>,
    /// A picture read (the galaxy's glow): its layout, its sampler; the glow once drawn, and what reads it.
    reads: wgpu::BindGroupLayout,
    smooth: wgpu::Sampler,
    /// What the worlds read: the gate's world's ground on a cube (draw/src/globed.rs) and Earth's land (`earth`, made once one is drawn, its sampler round
    /// the world east and west): their layout; no ground yet, an empty cube; the one it was made for and what reads it.
    cubes: wgpu::BindGroupLayout,
    earth: Earth,
    no_ground: wgpu::BindGroup,
    grounds: HashMap<i32, (wgpu::TextureView, wgpu::BindGroup)>,
    glow: Option<(wgpu::Texture, wgpu::BindGroup)>,
}

impl Mapper {
    /// All it draws with made, on a job's thread before any map is opened: its programs, the galaxy's glow, Earth's land. Made as a map was first opened,
    /// they were 95 and 200 ms of that frame (2026-12-25).
    pub fn ready(device: &wgpu::Device, queue: &crate::writes::Queue, format: wgpu::TextureFormat) -> Mapper {
        let mut m = Mapper::new(device, format);
        for (p, meets) in READY {
            m.pipeline(device, p, meets);
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("map glow") });
        m.glow(device, &mut encoder);
        m.earth(queue);
        queue.send(encoder.finish());
        m
    }
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Mapper {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map told"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None },
                count: None,
            }],
        });
        let quad = device.create_buffer(&wgpu::BufferDescriptor { label: Some("map quad"), size: 32, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: true });
        if let Ok(mut v) = quad.slice(..).get_mapped_range_mut() {
            v.copy_from_slice(bytemuck::cast_slice(&[0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]));
        }
        quad.unmap();
        let reads = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map picture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("map picture"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let cubes = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map ground"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::Cube,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 3, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let earth = earth_picture(device);
        let none = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("map no ground"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 6 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: crate::globed::FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let none = none.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
        let no_ground = cube_group(device, &cubes, (&none, &smooth), &earth);
        Mapper {
            format,
            layout,
            pipelines: HashMap::new(),
            modules: HashMap::new(),
            told: None,
            quad,
            lines: None,
            kept: HashMap::new(),
            fresh: Vec::new(),
            depth: None,
            reads,
            smooth,
            cubes,
            earth,
            no_ground,
            grounds: HashMap::new(),
            glow: None,
        }
    }

    /// The galaxy's glow, drawn once (glGalaxy.ts `picture`), then each copy half the one before (WebGL's `generateMipmap`).
    fn glow(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        if self.glow.is_some() {
            return;
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("map glow"),
            size: wgpu::Extent3d { width: PICTURE, height: PICTURE, depth_or_array_layers: 1 },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let level = |l: u32| texture.create_view(&wgpu::TextureViewDescriptor { base_mip_level: l, mip_level_count: Some(1), ..Default::default() });
        let made = |t: &str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("map glow"), source: wgpu::ShaderSource::Wgsl(t.into()) });
        let unit = [wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 }];
        let pipeline = |corners: &wgpu::ShaderModule, pixels: &wgpu::ShaderModule, groups: &[Option<&wgpu::BindGroupLayout>]| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("map glow"), bind_group_layouts: groups, immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("map glow"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: corners,
                    entry_point: Some("corners"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Vertex, attributes: &unit })],
                },
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: pixels,
                    entry_point: Some("pixels"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba8Unorm, blend: None, write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pass = |encoder: &mut wgpu::CommandEncoder, into: &wgpu::TextureView, p: &wgpu::RenderPipeline, group: &wgpu::BindGroup, offsets: &[u32]| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("map glow"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: into,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(p);
            pass.set_bind_group(0, group, offsets);
            pass.set_vertex_buffer(0, self.quad.slice(..));
            pass.draw(0..4, 0..1);
        };
        // (Its numbers: u_zero alone, 0.)
        let zero = device.create_buffer(&wgpu::BufferDescriptor { label: Some("map glow"), size: STEP, usage: wgpu::BufferUsages::UNIFORM, mapped_at_creation: false });
        let told = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("map glow"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &zero, offset: 0, size: NonZeroU64::new(blocks::GLOW.bytes as u64) }) }],
        });
        let first = pipeline(&made(GLOW[0]), &made(GLOW[1]), &[Some(&self.layout)]);
        pass(encoder, &level(0), &first, &told, &[0]);
        let halve = made(HALVE);
        let halving = pipeline(&halve, &halve, &[Some(&self.reads)]);
        for l in 1..LEVELS {
            let from = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("map glow"),
                layout: &self.reads,
                entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&level(l - 1)) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.smooth) }],
            });
            pass(encoder, &level(l), &halving, &from, &[]);
        }
        let whole = texture.create_view(&Default::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("map glow"),
            layout: &self.reads,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&whole) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.smooth) }],
        });
        self.glow = Some((texture, group));
    }

    /// How many programs it has made: none more, once ready.
    pub fn programs(&self) -> usize {
        self.pipelines.len()
    }

    /// Earth's land put on the card, once.
    fn earth(&mut self, queue: &crate::writes::Queue) {
        if !self.earth.3 {
            let [w, h] = earth::SIZE;
            let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w as u32 * 4), rows_per_image: Some(h as u32) };
            queue.write_texture(self.earth.0.as_image_copy(), &earth::picture(earth::SIZE), layout, self.earth.0.size());
            self.earth.3 = true;
        }
    }

    fn pipeline(&mut self, device: &wgpu::Device, p: Program, meets: Meets) -> &wgpu::RenderPipeline {
        let [corners, pixels] = self.modules.entry(p).or_insert_with(|| {
            texts(p).map(|t| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("map"), source: wgpu::ShaderSource::Wgsl(t.into()) }))
        });
        self.pipelines.entry((p, meets)).or_insert_with(|| {
            let groups = match p {
                Program::Disc => vec![Some(&self.layout), Some(&self.reads)],
                Program::World => vec![Some(&self.layout), Some(&self.cubes)],
                _ => vec![Some(&self.layout)],
            };
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("map"), bind_group_layouts: &groups, immediate_size: 0 });
            let unit = [wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 }];
            let line = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x2];
            let star = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
            let mark = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32];
            let buffers = [Some(match p {
                Program::Line => wgpu::VertexBufferLayout { array_stride: 40, step_mode: wgpu::VertexStepMode::Vertex, attributes: &line },
                Program::Points | Program::Stars => wgpu::VertexBufferLayout { array_stride: 32, step_mode: wgpu::VertexStepMode::Instance, attributes: &star },
                Program::Marks => wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Instance, attributes: &mark },
                _ => wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Vertex, attributes: &unit },
            })];
            let (compare, write) = match meets {
                Meets::Over | Meets::Body => (wgpu::CompareFunction::Always, false),
                Meets::Solid => (wgpu::CompareFunction::Always, true),
                Meets::Hidden => (wgpu::CompareFunction::LessEqual, false),
            };
            let blend = (p != Program::Space).then_some(wgpu::BlendState { color: OVER, alpha: OVER });
            let topology = if p == Program::Line { wgpu::PrimitiveTopology::TriangleList } else { wgpu::PrimitiveTopology::TriangleStrip };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("map"),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: corners, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &buffers },
                primitive: wgpu::PrimitiveState { topology, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: pixels,
                    entry_point: Some("pixels"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.format,
                        blend,
                        write_mask: if meets == Meets::Solid { wgpu::ColorWrites::empty() } else { wgpu::ColorWrites::ALL },
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    /// Its numbers, as long as the most yet asked for, a group for each program on it.
    fn told(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, bytes: &[u8]) {
        // (Room past the last draw's numbers for the biggest block: each group is bound that wide.)
        let widest = ALL.iter().map(|p| block(*p).bytes as u64).max().unwrap_or(STEP);
        let size = bytes.len() as u64 + widest;
        if self.told.as_ref().is_none_or(|(b, _)| b.size() < size) {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("map told"),
                size: size.next_power_of_two(),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let groups = ALL
                .into_iter()
                .map(|p| {
                    let size = NonZeroU64::new(block(p).bytes as u64);
                    let resource = wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size });
                    (p, device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("map told"), layout: &self.layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource }] }))
                })
                .collect();
            self.told = Some((buffer, groups));
        }
        if let Some((b, _)) = &self.told {
            queue.put(b, 0, bytes);
        }
    }

    fn depth(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.depth.as_ref().is_some_and(|(t, _)| [t.width(), t.height()] == size) {
            return;
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("map depth"),
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        self.depth = Some((texture, view));
    }

    /// Each draw's numbers laid one after the other, its points and its lines' corners sent: where each draw's numbers begin, and what it draws.
    /// A world's ground is read from the cube its draw names (`cube`, a number of the draw's own, none in its program's block); one not given, what
    /// asks for it is told it is not there.
    fn sent(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, map: &Map) -> (Vec<u8>, Vec<(u32, Drawn)>) {
        let mut bytes: Vec<u8> = Vec::new();
        let mut fresh = Vec::new();
        let mut corners: Vec<[f32; 10]> = Vec::new();
        let mut out = Vec::with_capacity(map.draws.len());
        for d in &map.draws {
            let (p, told, drawn) = match d {
                Draw::Quad { program, told, .. } => (*program, told, Drawn::Quad(cube_of(told).filter(|k| self.grounds.contains_key(k)))),
                Draw::Points { program, told, id, points, count } => {
                    let sent = || {
                        let b = device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("map points"),
                            size: (points.len() * 4).max(64) as u64,
                            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        });
                        queue.put(&b, 0, bytemuck::cast_slice(points.as_slice()));
                        b
                    };
                    let kept = match id {
                        Some(id) => {
                            self.kept.entry(*id).or_insert_with(sent);
                            Kept::Id(*id)
                        }
                        None => {
                            fresh.push(sent());
                            Kept::Fresh(fresh.len() - 1)
                        }
                    };
                    (*program, told, Drawn::Points(kept, *count))
                }
                Draw::Lines { told, corners: c, .. } => {
                    let range = corners.len() as u32..(corners.len() + c.len()) as u32;
                    corners.extend_from_slice(c);
                    (Program::Line, told, Drawn::Lines(range))
                }
            };
            let at = bytes.len() as u32;
            let mut laid_out = laid(block(p), told);
            if p == Program::World && matches!(drawn, Drawn::Quad(None))
                && let Some(&(_, at, _, _)) = block(p).rows.iter().find(|r| r.0 == "u_cubed")
            {
                laid_out[at..at + 4].copy_from_slice(&0f32.to_le_bytes());
            }
            out.push((at, drawn));
            bytes.extend(laid_out);
            bytes.resize((bytes.len() as u64).next_multiple_of(STEP) as usize, 0);
        }
        self.kept.retain(|id, _| map.draws.iter().any(|d| matches!(d, Draw::Points { id: Some(i), .. } if i == id)));
        self.fresh = fresh;
        if !corners.is_empty() {
            let need = (corners.len() * 40) as u64;
            if self.lines.as_ref().is_none_or(|b| b.size() < need) {
                self.lines = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("map lines"),
                    size: need.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            if let Some(b) = &self.lines {
                queue.put(b, 0, bytemuck::cast_slice(&corners));
            }
        }
        (bytes, out)
    }

    /// The map over `into`, a window `size` px; nothing if it has no draws. `grounds`: the worlds' grounds on cubes, each by the number its draws name
    /// (`cube`): the gate's world's once baked (Scene::globe), the others' as kept.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &crate::writes::Queue,
        encoder: &mut wgpu::CommandEncoder,
        into: &wgpu::TextureView,
        size: [u32; 2],
        map: &Map,
        grounds: &[(i32, &wgpu::TextureView)],
    ) {
        if map.draws.is_empty() || size[0] == 0 || size[1] == 0 {
            return;
        }
        // (What reads a ground made again only for another cube; those no longer given let go.)
        self.grounds.retain(|k, _| grounds.iter().any(|(g, _)| g == k));
        for (k, g) in grounds {
            if self.grounds.get(k).is_none_or(|(was, _)| was != *g) {
                self.grounds.insert(*k, ((*g).clone(), cube_group(device, &self.cubes, (g, &self.smooth), &self.earth)));
            }
        }
        // (Earth's land put on the card the first time a world is drawn, as today's does once Earth is; made ahead, it is there: `ready`.)
        if map.draws.iter().any(|d| matches!(d, Draw::Quad { program: Program::World, .. })) {
            self.earth(queue);
        }
        let (bytes, drawn) = self.sent(device, queue, map);
        if map.draws.iter().any(|d| matches!(d, Draw::Quad { program: Program::Disc, .. })) {
            self.glow(device, encoder);
        }
        self.told(device, queue, &bytes);
        self.depth(device, size);
        for d in &map.draws {
            let (p, meets) = kind(d);
            self.pipeline(device, p, meets);
        }
        // (The map's part of the window, in its pixels.)
        let [x, y, w, h] = map.cut.map(|v| (v * map.scale).round().max(0.0));
        let (x, y) = (x.min(size[0] as f32), y.min(size[1] as f32));
        let (w, h) = (w.min(size[0] as f32 - x), h.min(size[1] as f32 - y));
        let (Some((_, groups)), Some((_, depth))) = (&self.told, &self.depth) else { return };
        if w < 1.0 || h < 1.0 {
            return;
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("map"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: into,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_viewport(x, y, w, h, 0.0, 1.0);
        pass.set_scissor_rect(x as u32, y as u32, w as u32, h as u32);
        for (d, (at, drawn)) in map.draws.iter().zip(drawn) {
            let (p, meets) = kind(d);
            let (Some(pipeline), Some(group)) = (self.pipelines.get(&(p, meets)), groups.get(&p)) else { continue };
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[at]);
            match drawn {
                Drawn::Quad(cube) => {
                    if p == Program::Disc {
                        let Some((_, glow)) = &self.glow else { continue };
                        pass.set_bind_group(1, glow, &[]);
                    }
                    if p == Program::World {
                        pass.set_bind_group(1, cube.and_then(|k| self.grounds.get(&k)).map_or(&self.no_ground, |(_, g)| g), &[]);
                    }
                    pass.set_vertex_buffer(0, self.quad.slice(..));
                    pass.draw(0..4, 0..1);
                }
                Drawn::Points(kept, count) => {
                    let b = match kept {
                        Kept::Id(id) => self.kept.get(&id),
                        Kept::Fresh(i) => self.fresh.get(i),
                    };
                    let Some(b) = b else { continue };
                    pass.set_vertex_buffer(0, b.slice(..));
                    pass.draw(0..4, 0..count);
                }
                Drawn::Lines(r) => {
                    let Some(b) = self.lines.as_ref().filter(|_| !r.is_empty()) else { continue };
                    pass.set_vertex_buffer(0, b.slice(..));
                    pass.draw(r, 0..1);
                }
            }
        }
    }
}

type Earth = (wgpu::Texture, wgpu::TextureView, wgpu::Sampler, bool);

fn cube_group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, (view, sampler): (&wgpu::TextureView, &wgpu::Sampler), earth: &Earth) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("map ground"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&earth.1) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&earth.2) },
        ],
    })
}

/// Earth's land's picture, empty till a world is drawn (today's glMap.ts: 720 by 360, read smoothly, round the world east and west, held at the poles).
fn earth_picture(device: &wgpu::Device) -> Earth {
    let [w, h] = earth::SIZE;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("map earth"),
        size: wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let wraps = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("map earth"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    (texture, view, wraps, false)
}

/// What a draw draws, once sent: the quad, its points (kept by their id, or this frame's), its corners of the lines' list.
enum Drawn {
    /// A quad, and the ground it reads.
    Quad(Option<i32>),
    Points(Kept, u32),
    Lines(std::ops::Range<u32>),
}
enum Kept {
    Id(u64),
    Fresh(usize),
}
/// The ground a draw reads, by its number (`cube`).
fn cube_of(told: &Told) -> Option<i32> {
    told.iter().find_map(|(n, v)| match (n, v) {
        (&"cube", Value::I(k)) => Some(*k),
        _ => None,
    })
}
/// A draw's program, and how it meets what is drawn already.
fn kind(d: &Draw) -> (Program, Meets) {
    match d {
        Draw::Quad { program, meets, .. } => (*program, *meets),
        Draw::Points { program, .. } => (*program, Meets::Over),
        Draw::Lines { meets, .. } => (Program::Line, *meets),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_s_map_programs_are_good_wgsl() {
        use wgpu::naga;
        for (p, [a, b]) in ALL.into_iter().map(|p| (format!("{p:?}"), texts(p))).chain([("glow".into(), GLOW), ("halve".into(), [HALVE; 2])]) {
            for (k, t) in [a, b].into_iter().enumerate() {
                let module = naga::front::wgsl::parse_str(t).unwrap_or_else(|e| panic!("{p:?} {k}: {}", e.emit_to_string(t)));
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
                    .validate(&module)
                    .unwrap_or_else(|e| panic!("{p:?} {k}: {e:?}"));
            }
        }
    }

    #[test]
    fn numbers_are_laid_where_the_block_has_them() {
        let b = laid(&blocks::WORLD, &vec![("u_sun", Value::F(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])), ("u_mode", Value::I(2)), ("u_frame", Value::F((1..=9).map(|k| k as f32).collect()))]);
        let f = |at: usize| f32::from_le_bytes(b[at..at + 4].try_into().expect("four bytes"));
        let row = |n: &str| blocks::WORLD.rows.iter().find(|r| r.0 == n).expect("a row").1;
        assert_eq!([f(row("u_sun")), f(row("u_sun") + 8), f(row("u_sun") + 16), f(row("u_sun") + 24)], [1.0, 3.0, 4.0, 6.0], "each of a list on a four");
        assert_eq!([f(row("u_frame") + 16), f(row("u_frame") + 40)], [4.0, 9.0], "a matrix by columns of four");
        assert_eq!(i32::from_le_bytes(b[row("u_mode")..row("u_mode") + 4].try_into().expect("four bytes")), 2);
        assert_eq!(laid(&POINTS, &vec![("u_lens", Value::F(vec![1.0, 2.0, 3.0, 4.0]))])[48..64], bytemuck::cast_slice::<f32, u8>(&[1.0, 2.0, 3.0, 4.0])[..]);
    }
}
