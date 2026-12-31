use std::collections::HashMap;

use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::{Bind, Shape, What, made};
use crate::given::{Format, Given, Picture};

/// A view's numbers and pictures on the card.
pub struct Data {
    pub buffers: HashMap<String, wgpu::Buffer>,
    pub pictures: HashMap<String, wgpu::TextureView>,
    /// The air's picture's two layers, as its pass draws into them.
    pub(crate) airs: [wgpu::TextureView; 2],
    /// What the far trees seen as dots are told, its layers as their pass draws into them (`dotted.rs`).
    pub(crate) dotted: [wgpu::TextureView; 4],
    /// The water's top near the eye (`waters.rs`).
    pub(crate) tops: crate::waters::Tops,
    pub samplers: HashMap<&'static str, wgpu::Sampler>,
    pub pieces: wgpu::Buffer,
    pub grid: wgpu::Buffer,
    pub index: wgpu::Buffer,
    /// The walls that hang from a piece's edges (`given::walls`).
    pub walls: wgpu::Buffer,
    pub bytes: u64,
}

/// The grass's lists and blocks, near and far (`Grass`, `Meadow`), as the shaders name them.
pub(crate) fn grass_lists() -> impl Iterator<Item = (&'static str, usize, wgpu::BufferUsages)> {
    crate::grass::lists().into_iter().chain(crate::meadow::lists())
}

/// One of its grass's lists, of so many bytes, on any thread (the card's device is shared): it, and its size.
pub(crate) fn grass_list(device: &wgpu::Device, name: &str, bytes: usize, usage: wgpu::BufferUsages) -> (wgpu::Buffer, u64) {
    let size = (bytes as u64).next_multiple_of(16).max(16);
    // (Nought in every byte, as wgpu makes it.)
    (device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }), size)
}

/// What another pass draws into besides being read: the air's picture, as the eye climbs.
const DRAWN: &str = "u_farAirs";
/// Its size: so many ways round; so many heights of so many distances; its light and what it lets through (`pass/air.wgsl`).
pub(crate) const AIR: [u32; 3] = [96, 1280, 2];
/// How a layer of what the far trees' dots are told is kept, and how many they are (`dotted.rs`).
pub(crate) const DOTTED: (wgpu::TextureFormat, u32) = (crate::dotted::FORMAT, crate::dotted::LAYERS);

impl Data {
    /// Its grass's lists, near and far, if it has none: not in a scene drawn only beside another's (`Scene::new_beside`), whose eye is never near
    /// enough to see its grass, till it is made whole (`Scene::whole_land`). Some 43 MB.
    pub(crate) fn has_grass(&self) -> bool {
        grass_lists().all(|(name, ..)| self.buffers.contains_key(name))
    }
    pub(crate) fn grass(&mut self, device: &wgpu::Device) {
        for (name, bytes, usage) in grass_lists() {
            if !self.buffers.contains_key(name) {
                let (b, size) = grass_list(device, name, bytes, usage);
                self.buffers.insert(name.into(), b);
                self.bytes += size;
            }
        }
    }
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, g: &Given) -> Result<Data, String> {
        let mut bytes = 0;
        let mut buffer = |label: &str, data: &[u8], usage| {
            let mut whole = data.to_vec();
            whole.resize(data.len().next_multiple_of(16).max(16), 0);
            bytes += whole.len() as u64;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents: &whole, usage: usage | wgpu::BufferUsages::COPY_DST })
        };
        let uniform = wgpu::BufferUsages::UNIFORM;
        let blocks: [(&str, &[u8]); 13] = [
            // (None laid in beside: `Scene::beside_airs`.)
            (crate::scene::BESIDES, bytemuck::bytes_of(&[[-1.0f32; 4], [1.0; 4]])),
            // (No ring painted, till those of a whole world are: `Rings`.)
            ("rings", &[0; size_of::<crate::rings::Block>()]),
            ("smoothing", &[0; size_of::<crate::smooth::Block>()]),
            ("shafts", &[0; size_of::<crate::shafts::Block>()]),
            // (Its suns drawn as they were, till they are told as they are: `Scene::told`.)
            ("suns_", &[0; size_of::<made::SunFaces>()]),
            // (No gate's water gone through.)
            ("thr", &[0; size_of::<crate::scene::Through>()]),
            ("fr", bytemuck::bytes_of(&*g.frame)),
            ("world_", bytemuck::bytes_of(&g.world)),
            ("gate_", bytemuck::bytes_of(&g.gate)),
            ("torch_", bytemuck::bytes_of(&g.torch)),
            ("mounds_", bytemuck::bytes_of(&*g.mounds)),
            ("lattices", bytemuck::bytes_of(&g.lattices)),
            ("tables", made::TABLES),
        ];
        let mut buffers: HashMap<String, wgpu::Buffer> = blocks.into_iter().map(|(n, d)| (n.to_string(), buffer(n, d, uniform))).collect();
        for (name, data) in &g.lists {
            buffers.insert(name.clone(), buffer(name, data, wgpu::BufferUsages::STORAGE));
        }
        // (Where pieces are made: room for it only where a world's are, `Ground`.)
        buffers.insert("making".into(), buffer("making", &[], wgpu::BufferUsages::STORAGE));
        // (What the trees drawn by their pictures are told: `Scene::trees_afar`.)
        buffers.insert(crate::pictured::AFAR.into(), buffer(crate::pictured::AFAR, &vec![0; size_of::<made::Afar>()], wgpu::BufferUsages::UNIFORM));
        buffers.insert(crate::pictured::DOTS.into(), buffer(crate::pictured::DOTS, &vec![0; size_of::<made::Dots>()], wgpu::BufferUsages::UNIFORM));
        // (A tree's sides as its pictures are made: `Pictured`.)
        buffers.insert(crate::pictured::LIST.into(), buffer(crate::pictured::LIST, &vec![0; (crate::pictured::FRAMES * crate::pictured::FRAMES) as usize * size_of::<made::Bake>()], wgpu::BufferUsages::STORAGE));
        // (A thing's sides as its pictures are made, and what the things seen by them are told: `Specks`.)
        buffers.insert(crate::specks::LIST.into(), buffer(crate::specks::LIST, &vec![0; (crate::specks::FRAMES * crate::specks::FRAMES) as usize * size_of::<made::Painted>()], wgpu::BufferUsages::STORAGE));
        buffers.insert(crate::specks::OWN.into(), buffer(crate::specks::OWN, &vec![0; size_of::<made::Specks>()], wgpu::BufferUsages::UNIFORM));
        // (A world's own kinds' numbers: none till its are made, `Scene::sown_told`.)
        buffers.insert(crate::sown::BLOCK.into(), buffer(crate::sown::BLOCK, &vec![0; size_of::<crate::sown::Kinds>()], wgpu::BufferUsages::UNIFORM));
        buffers.insert(crate::stones::BLOCK.into(), buffer(crate::stones::BLOCK, &vec![0; size_of::<crate::stones::Kinds>()], wgpu::BufferUsages::UNIFORM));
        // (The grass's lists: `grass`, where its grass may be drawn.)
        // (The pool's trees' own numbers: none till a world's are grown, `Trees`.)
        buffers.insert(crate::trees::LIST.into(), buffer(crate::trees::LIST, &vec![0; crate::trees::MOST * size_of::<made::Tree>()], wgpu::BufferUsages::STORAGE));
        // (How supple each of them and of the things' kinds is: still till it is told, `Scene::supple_told`.)
        buffers.insert(crate::sway::LIST.into(), buffer(crate::sway::LIST, &vec![0; crate::sway::BYTES], wgpu::BufferUsages::UNIFORM));
        // (What crossed the ground near: none till it is told, `Scene::tracks_told`.)
        buffers.insert(crate::tracked::LIST.into(), buffer(crate::tracked::LIST, &vec![0; crate::tracked::BYTES], wgpu::BufferUsages::STORAGE));
        buffers.insert(crate::pages::WHICH.into(), buffer(crate::pages::WHICH, &vec![0; 8 * g.pieces.len()], wgpu::BufferUsages::STORAGE));
        let pieces = buffer("the pieces", bytemuck::cast_slice(&g.pieces), wgpu::BufferUsages::VERTEX);
        let grid = buffer("the grid's corners", &g.grid, wgpu::BufferUsages::VERTEX);
        let index = buffer("the grid's triangles", &g.index, wgpu::BufferUsages::INDEX);
        let walls = buffer("the walls under its edges", &crate::given::walls(), wgpu::BufferUsages::INDEX);
        let mut pictures = HashMap::new();
        let mut depths = None;
        // (Always of its own size: a pass draws it, whatever a view recorded holds of today's.)
        let (whole, airs) = air(device);
        pictures.insert(DRAWN.to_string(), whole);
        let dotted = crate::dotted::Dotted::new(device, false);
        pictures.insert(crate::dotted::NAME.to_string(), dotted.whole);
        let tops = crate::waters::Tops::new(device, false);
        pictures.insert(crate::waters::NAME.to_string(), tops.beds.clone());
        for p in g.pictures.iter().filter(|p| p.name != DRAWN && p.name != crate::dotted::NAME && p.name != crate::waters::NAME) {
            let (view, size) = match p.format {
                Format::Depth => depths.get_or_insert_with(|| Depths::new(device)).made(device, queue, p)?,
                Format::Colour(format, each) => picture(device, queue, p, format, each)?,
            };
            bytes += size;
            pictures.insert(p.name.clone(), view);
        }
        // (What a mean is taken of: a point, till a tree's pictures are made.)
        for name in crate::pictured::FINE.into_iter().chain(crate::pictured::NAMES).chain(crate::pictured::FAR_NAMES).chain(crate::pictured::SMALL).chain(crate::specks::NAMES).chain([crate::looks::NAME, crate::meadow::PICTURES]) {
            let t = point(device, name, 1, crate::pictured::FORMAT);
            let dimension = (!crate::pictured::FINE.contains(&name)).then_some(wgpu::TextureViewDimension::D2Array);
            pictures.insert(name.to_string(), t.create_view(&wgpu::TextureViewDescriptor { dimension, ..Default::default() }));
        }
        // (The rocks' grain: a point each, till it is given, `Scene::grain`.)
        for name in crate::strewn::GRAIN {
            pictures.insert(name.to_string(), crate::strewn::block(device, queue, name, 1, &[&[0; 4]]));
        }
        // (The rings' pictures: a point each where no whole world has its own.)
        for (k, name) in crate::rings::NAMES.iter().enumerate() {
            let t = point(device, name, crate::rings::RINGS as u32, if k == 2 { crate::rings::MORE } else { crate::rings::FORMAT });
            pictures.insert((*name).to_string(), t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }));
        }
        Ok(Data { buffers, pictures, airs, dotted: dotted.layers, tops, samplers: samplers(device), pieces, grid, index, walls, bytes })
    }
}

/// A picture of one point, in so many layers, till what it stands for is made.
fn point(device: &wgpu::Device, name: &str, layers: u32, format: wgpu::TextureFormat) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(name),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: layers },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// The shape a picture is read in, as the shaders tell it.
fn shape_of(name: &str) -> wgpu::TextureViewDimension {
    let all = made::SHARED.iter().copied().flatten().chain(made::PROGRAMS.iter().flat_map(|p| p.own));
    match all.filter(|b| b.name == name).find_map(|b| if let What::Picture(s, _) = b.what { Some(s) } else { None }) {
        Some(Shape::Cube) => wgpu::TextureViewDimension::Cube,
        Some(Shape::D2Array) => wgpu::TextureViewDimension::D2Array,
        _ => wgpu::TextureViewDimension::D2,
    }
}
fn is_depth(name: &str) -> bool {
    let of = |b: &Bind| b.name == name && matches!(b.what, What::Picture(_, crate::bound::Of::Depth));
    made::SHARED.iter().copied().flatten().chain(made::PROGRAMS.iter().flat_map(|p| p.own)).any(of)
}

/// The air's picture: as it is read, and each layer as it is drawn into.
fn air(device: &wgpu::Device) -> (wgpu::TextureView, [wgpu::TextureView; 2]) {
    let [width, height, depth_or_array_layers] = AIR;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(DRAWN),
        size: wgpu::Extent3d { width, height, depth_or_array_layers },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let layer = |base_array_layer| {
        texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer, array_layer_count: Some(1), ..Default::default() })
    };
    (texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }), [layer(0), layer(1)])
}

fn picture(device: &wgpu::Device, queue: &crate::writes::Queue, p: &Picture, format: wgpu::TextureFormat, each: u32) -> Result<(wgpu::TextureView, u64), String> {
    let dimension = shape_of(&p.name);
    let [width, height, layers] = if dimension == wgpu::TextureViewDimension::Cube { [p.size[0], p.size[1], 6] } else { p.size };
    let missing = p.levels.is_empty();
    let format = if missing && is_depth(&p.name) { wgpu::TextureFormat::Depth32Float } else { format };
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: layers };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(&p.name),
        size,
        mip_level_count: p.levels.len().max(1) as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut bytes = 0;
    for (level, data) in p.levels.iter().enumerate() {
        let of = wgpu::Extent3d { width: (width >> level).max(1), height: (height >> level).max(1), ..size };
        let wanted = (of.width * of.height * layers * each) as usize;
        if data.len() != wanted {
            return Err(format!("{}, level {level}: {} bytes, not {wanted}", p.name, data.len()));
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

/// One of them alone: for what asks the card something in a test.
pub(crate) fn sampler_of(device: &wgpu::Device, name: &str) -> wgpu::Sampler {
    let mut all = samplers(device);
    all.remove(name).unwrap_or_else(|| device.create_sampler(&Default::default()))
}
/// The samplers, by the names the shaders call them.
fn samplers(device: &wgpu::Device) -> HashMap<&'static str, wgpu::Sampler> {
    use wgpu::AddressMode::{ClampToEdge as Held, Repeat};
    use wgpu::{FilterMode::Linear, MipmapFilterMode as Mip};
    let one = |label, round: [wgpu::AddressMode; 2], mip, compare, sharp| {
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            address_mode_u: round[0],
            address_mode_v: round[1],
            mag_filter: Linear,
            min_filter: Linear,
            mipmap_filter: mip,
            compare,
            anisotropy_clamp: sharp,
            ..Default::default()
        })
    };
    HashMap::from([
        ("held", one("held", [Held, Held], Mip::Linear, None, 1)),
        ("rounds", one("rounds", [Repeat, Held], Mip::Nearest, None, 1)),
        ("shaded", one("shaded", [Held, Held], Mip::Nearest, Some(wgpu::CompareFunction::LessEqual), 1)),
        ("paint", one("paint", [Repeat, Repeat], Mip::Linear, None, 8)),
        ("turned", one("turned", [Repeat, Repeat], Mip::Linear, None, 1)),
        // (The DHD's keys' symbols, seen at a slant: as today's, four times as sharp that way.)
        ("engraved", one("engraved", [Held, Held], Mip::Linear, None, 4)),
        // (The event horizon's picture on its sheet: smooth, held at its edges, eight times as sharp at a slant, as today's.)
        ("surfaced", one("surfaced", [Held, Held], Mip::Linear, None, 8)),
        // (The tunnel's: its wall's clouds go round every way; its picture and the last view are held at their edges.)
        ("clouded", device.create_sampler(&wgpu::SamplerDescriptor { label: Some("clouded"), address_mode_u: Repeat, address_mode_v: Repeat, address_mode_w: Repeat, mag_filter: Linear, min_filter: Linear, mipmap_filter: Mip::Linear, ..Default::default() })),
        ("walled", one("walled", [Held, Held], Mip::Linear, None, 1)),
        // (The weather's map; the shapes its clouds are cut to, going on past their sides.)
        ("weatherHolds_", one("weatherHolds_", [Held, Held], Mip::Linear, None, 1)),
        ("cloudHolds_", device.create_sampler(&wgpu::SamplerDescriptor { label: Some("cloudHolds_"), address_mode_u: Repeat, address_mode_v: Repeat, address_mode_w: Repeat, mag_filter: Linear, min_filter: Linear, mipmap_filter: Mip::Linear, ..Default::default() })),
        ("wased", device.create_sampler(&wgpu::SamplerDescriptor { label: Some("wased"), address_mode_u: wgpu::AddressMode::MirrorRepeat, address_mode_v: Held, mag_filter: Linear, min_filter: Linear, mipmap_filter: Mip::Linear, ..Default::default() })),
        // (Round every way: a block of noise goes on past its sides.)
        ("grained", device.create_sampler(&wgpu::SamplerDescriptor { label: Some("grained"), address_mode_u: Repeat, address_mode_v: Repeat, address_mode_w: Repeat, mag_filter: Linear, min_filter: Linear, mipmap_filter: Mip::Linear, ..Default::default() })),
    ])
}

/// Shadow maps filled from lists of numbers: a depth picture takes no copy, so each is drawn, a triangle over it.
struct Depths {
    pipeline: wgpu::RenderPipeline,
}
const DEPTHS: &str = "
@group(0) @binding(0) var<storage, read> d: array<f32>;
@group(0) @binding(1) var<uniform> w: vec4u;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @builtin(frag_depth) f32 { return d[u32(p.y) * w.x + u32(p.x)]; }";

impl Depths {
    fn new(device: &wgpu::Device) -> Depths {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("depths"), source: wgpu::ShaderSource::Wgsl(DEPTHS.into()) });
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

    fn made(&self, device: &wgpu::Device, queue: &crate::writes::Queue, p: &Picture) -> Result<(wgpu::TextureView, u64), String> {
        let [width, height, _] = p.size;
        let data = p.levels.first().filter(|d| d.len() == (width * height * 4) as usize).ok_or(format!("{}: not {width} x {height}", p.name))?;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&p.name),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        let given = |contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("depths"), contents, usage });
        let (numbers, wide) = (given(data, wgpu::BufferUsages::STORAGE), given(bytemuck::bytes_of(&[width, 0, 0, 0]), wgpu::BufferUsages::UNIFORM));
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("depths"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: numbers.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wide.as_entire_binding() }],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let depth = wgpu::RenderPassDepthStencilAttachment {
                view: &view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("depths"),
                color_attachments: &[],
                depth_stencil_attachment: Some(depth),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bound, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.send(encoder.finish());
        Ok((view, u64::from(width) * u64::from(height) * 4))
    }
}
