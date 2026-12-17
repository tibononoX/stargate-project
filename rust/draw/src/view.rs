//! What the card is given for one view, as today's game gives it (rust/tools/writeOut.mjs, makeShaders.mjs): the numbers of the frame and the world, the
//! textures, the land's pieces. Read from `view.txt` and the files it names.

use std::collections::HashMap;
use wgpu::util::DeviceExt;

use crate::Files;

/// The land's pieces in one part of the depth: which of the list, the first `near` of them the near ones; how they are seen.
pub struct Half {
    pub range: [f32; 2],
    pub pieces: wgpu::Buffer,
    pub first: u32,
    pub near: u32,
    pub all: u32,
    pub see: [f32; 16],
}

pub struct View {
    pub size: [u32; 2],
    pub kind: String,
    /// The blocks and the lists, by name; `land` and `sky`, the frame's own for each.
    pub numbers: HashMap<String, wgpu::Buffer>,
    /// The frame's numbers as they were given, for what changes as the eye moves.
    pub frames: HashMap<String, Vec<u8>>,
    pub pictures: HashMap<String, wgpu::TextureView>,
    /// The pieces' own numbers, 16 each (terrainGlsl.ts: a_middle, a_along, a_across, a_from).
    pub pieces: Vec<f32>,
    pub grid: wgpu::Buffer,
    pub index: wgpu::Buffer,
    pub corners: u32,
    pub halves: Vec<Half>,
    pub skies: u32,
    /// Its world's, m.
    pub radius: f32,
    /// What all of it takes on the card, bytes.
    pub bytes: u64,
}

fn word<'a>(w: &[&'a str], k: usize) -> Result<&'a str, String> {
    w.get(k).copied().ok_or_else(|| format!("view.txt: too short: {}", w.join(" ")))
}
fn number<T: std::str::FromStr>(w: &[&str], k: usize) -> Result<T, String> {
    word(w, k)?.parse().map_err(|_| format!("view.txt: a number: {}", w.join(" ")))
}

impl View {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, files: &dyn Files) -> Result<View, String> {
        let buffer = |label: &str, data: &[u8], usage| {
            // (A list's length a whole number of fours.)
            let mut data = data.to_vec();
            data.resize(data.len().next_multiple_of(16), 0);
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: &data, usage })
        };
        let text = files.text("view.txt")?;
        let mut view = View {
            size: [1, 1],
            kind: String::new(),
            numbers: HashMap::new(),
            frames: HashMap::new(),
            pictures: HashMap::new(),
            pieces: Vec::new(),
            grid: buffer("none", &[0; 16], wgpu::BufferUsages::VERTEX),
            index: buffer("none", &[0; 16], wgpu::BufferUsages::INDEX),
            corners: 0,
            halves: Vec::new(),
            skies: 0,
            radius: 1.0,
            bytes: 0,
        };
        let mut depths = None;
        let mut lists: HashMap<String, wgpu::Buffer> = HashMap::new();
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            match w.first().copied() {
                Some("size") => view.size = [number(&w, 1)?, number(&w, 2)?],
                Some("kind") => view.kind = word(&w, 1)?.into(),
                Some("skies") => view.skies = number(&w, 1)?,
                Some(of @ ("frame" | "numbers")) => {
                    let (name, data) = (word(&w, 1)?, files.read(word(&w, 2)?)?);
                    let usage = wgpu::BufferUsages::COPY_DST | if name.starts_with("u_") { wgpu::BufferUsages::STORAGE } else { wgpu::BufferUsages::UNIFORM };
                    let made = buffer(name, &data, usage);
                    view.bytes += made.size();
                    if name == "World_" {
                        view.radius = data.first_chunk().map_or(1.0, |b| f32::from_le_bytes(*b));
                    }
                    view.numbers.insert(name.into(), made);
                    if of == "frame" {
                        view.frames.insert(name.into(), data);
                    }
                }
                Some("mesh") => {
                    view.grid = buffer("the grid's corners", &files.read(word(&w, 1)?)?, wgpu::BufferUsages::VERTEX);
                    view.index = buffer("the grid's triangles", &files.read(word(&w, 2)?)?, wgpu::BufferUsages::INDEX);
                    view.corners = number(&w, 3)?;
                }
                Some("half") => {
                    let name = word(&w, 3)?;
                    if !lists.contains_key(name) {
                        let data = files.read(name)?;
                        if lists.is_empty() {
                            view.pieces = data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
                        }
                        lists.insert(name.into(), buffer("the pieces", &data, wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST));
                    }
                    let mut see = [0.0; 16];
                    for (k, s) in see.iter_mut().enumerate() {
                        *s = number(&w, 7 + k)?;
                    }
                    view.halves.push(Half {
                        range: [number(&w, 1)?, number(&w, 2)?],
                        pieces: lists[name].clone(),
                        first: number(&w, 4)?,
                        near: number(&w, 5)?,
                        all: number(&w, 6)?,
                        see,
                    });
                }
                Some("texture") => {
                    let name = word(&w, 1)?;
                    let size = wgpu::Extent3d { width: number(&w, 3)?, height: number(&w, 4)?, depth_or_array_layers: number(&w, 5)? };
                    let none = vec![0; 4 * size.depth_or_array_layers as usize];
                    let levels: Vec<Vec<u8>> = w[6..].iter().map(|f| if *f == "-" { Ok(none.clone()) } else { files.read(f) }).collect::<Result<_, _>>()?;
                    let (picture, bytes) = if word(&w, 2)? == "depth" {
                        depths.get_or_insert_with(|| Depths::new(device)).made(device, queue, name, size, &levels[0])
                    } else {
                        picture(device, queue, name, word(&w, 2)?, size, &levels)?
                    };
                    view.bytes += bytes;
                    view.pictures.insert(name.into(), picture);
                }
                _ => {}
            }
        }
        if view.halves.is_empty() {
            return Err("view.txt: no pieces".into());
        }
        Ok(view)
    }
}

/// A texture filled level by level.
fn picture(device: &wgpu::Device, queue: &wgpu::Queue, name: &str, format: &str, size: wgpu::Extent3d, levels: &[Vec<u8>]) -> Result<(wgpu::TextureView, u64), String> {
    let (format, each) = match format {
        "rgba32float" => (wgpu::TextureFormat::Rgba32Float, 16),
        "rgba16float" => (wgpu::TextureFormat::Rgba16Float, 8),
        "rgba8unorm" => (wgpu::TextureFormat::Rgba8Unorm, 4),
        "rgba8unorm-srgb" => (wgpu::TextureFormat::Rgba8UnormSrgb, 4),
        "r32float" => (wgpu::TextureFormat::R32Float, 4),
        "rgba32uint" => (wgpu::TextureFormat::Rgba32Uint, 16),
        "r8uint" => (wgpu::TextureFormat::R8Uint, 1),
        other => return Err(format!("{name}: {other}?")),
    };
    // (Which of them are cubes, or lists of pictures, their shaders say: here by their name alone.)
    let dimension = match name {
        "u_map" | "u_water" | "u_climate" => wgpu::TextureViewDimension::Cube,
        "u_tiles" | "u_ground" | "u_where" | "u_planetGrounds" | "u_planetNear" => wgpu::TextureViewDimension::D2Array,
        _ => wgpu::TextureViewDimension::D2,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(name),
        size,
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        // (The air's picture is drawn anew as the eye climbs.)
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | if name == "u_farAirs" { wgpu::TextureUsages::RENDER_ATTACHMENT } else { wgpu::TextureUsages::empty() },
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut bytes = 0;
    for (level, data) in levels.iter().enumerate() {
        let of = wgpu::Extent3d { width: (size.width >> level).max(1), height: (size.height >> level).max(1), ..size };
        let wanted = (of.width * of.height * of.depth_or_array_layers * each) as usize;
        if data.len() != wanted {
            return Err(format!("{name}, level {level}: {} bytes, not {wanted}", data.len()));
        }
        bytes += wanted as u64;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: level as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(of.width * each), rows_per_image: Some(of.height) },
            of,
        );
    }
    Ok((texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), ..Default::default() }), bytes))
}

/// Shadow maps filled from lists of numbers: a depth texture takes no copy, so each is drawn, a triangle over it.
struct Depths {
    pipeline: wgpu::RenderPipeline,
}

impl Depths {
    fn new(device: &wgpu::Device) -> Depths {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("depths"),
            source: wgpu::ShaderSource::Wgsl(
                "@group(0) @binding(0) var<storage, read> d: array<f32>;
@group(0) @binding(1) var<uniform> w: vec4u;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @builtin(frag_depth) f32 { return d[u32(p.y) * w.x + u32(p.x)]; }"
                    .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("depths"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: None, compilation_options: Default::default(), targets: &[] }),
            multiview_mask: None,
            cache: None,
        });
        Depths { pipeline }
    }

    fn made(&self, device: &wgpu::Device, queue: &wgpu::Queue, name: &str, size: wgpu::Extent3d, data: &[u8]) -> (wgpu::TextureView, u64) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(name),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        let mut wide = size.width.to_le_bytes().to_vec();
        wide.resize(16, 0);
        let numbers = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("depths"), contents: data, usage: wgpu::BufferUsages::STORAGE });
        let wide = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("depths"), contents: &wide, usage: wgpu::BufferUsages::UNIFORM });
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("depths"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: numbers.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wide.as_entire_binding() }],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("depths"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bound, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
        (view, u64::from(size.width) * u64::from(size.height) * 4)
    }
}
