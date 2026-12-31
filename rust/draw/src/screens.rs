//! The screens drawn over the frame (`packet::screens`, made by `ui`): after the world's picture is in the window's, each run of triangles cut to
//! its rectangle, coloured by its picture, laid over what is there. Not a pass of the frame's list: it reads nothing of it and the list never
//! reads it. Its pictures are kept by id, changed as they are told; its corners and indices go into lists on the card that only grow.
use std::collections::HashMap;

use base::bytemuck;
use packet::screens::{Picture, Shapes};

const SHADER: &str = "
struct Told { size: vec2f, pad: vec2f };
@group(0) @binding(0) var<uniform> told: Told;
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var read: sampler;
struct Corner { @builtin(position) at: vec4f, @location(0) uv: vec2f, @location(1) colour: vec4f };
@vertex fn corners(@location(0) a: vec4f, @location(1) colour: vec4f) -> Corner {
  return Corner(vec4f(a.x / told.size.x * 2.0 - 1.0, 1.0 - a.y / told.size.y * 2.0, 0.0, 1.0), a.zw, colour);
}
@fragment fn pixels(c: Corner) -> @location(0) vec4f { return c.colour * textureSample(picture, read, c.uv); }";

/// Over what is there, each colour already multiplied by how opaque it is.
const OVER: wgpu::BlendComponent =
    wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };

struct Kept {
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
}

pub struct Screens {
    pipeline: wgpu::RenderPipeline,
    told: wgpu::Buffer,
    told_group: wgpu::BindGroup,
    pictures_layout: wgpu::BindGroupLayout,
    samplers: [wgpu::Sampler; 2],
    pictures: HashMap<u64, Kept>,
    /// Corners, colours, indices: as long as the most yet asked for.
    lists: [Option<wgpu::Buffer>; 3],
}

impl Screens {
    /// For a window whose pictures are `format`.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Screens {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("screens"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let told_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("screens told"),
            entries: &[entry(0, wgpu::ShaderStages::VERTEX, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })],
        });
        let pictures_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("screens picture"),
            entries: &[
                entry(
                    0,
                    wgpu::ShaderStages::FRAGMENT,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(1, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("screens"),
            bind_group_layouts: &[Some(&told_layout), Some(&pictures_layout)],
            immediate_size: 0,
        });
        let buffers = [
            Some(wgpu::VertexBufferLayout { array_stride: 16, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x4] }),
            Some(wgpu::VertexBufferLayout { array_stride: 4, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![1 => Unorm8x4] }),
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("screens"),
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &buffers },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("pixels"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: OVER, alpha: OVER }), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let told = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screens told"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let told_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("screens told"),
            layout: &told_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }],
        });
        let sampler = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("screens"),
                mag_filter: filter,
                min_filter: filter,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            })
        };
        let samplers = [sampler(wgpu::FilterMode::Nearest), sampler(wgpu::FilterMode::Linear)];
        Screens { pipeline, told, told_group, pictures_layout, samplers, pictures: HashMap::new(), lists: [None, None, None] }
    }

    fn picture(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, p: &Picture) {
        let [width, height] = p.size;
        if p.rgba.len() != (width * height * 4) as usize || width == 0 || height == 0 {
            return;
        }
        if p.at.is_none() {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("screens picture"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("screens picture"),
                layout: &self.pictures_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.samplers[usize::from(p.smooth)]) },
                ],
            });
            self.pictures.insert(p.id, Kept { texture, group });
        }
        let Some(kept) = self.pictures.get(&p.id) else { return };
        let [x, y] = p.at.unwrap_or([0, 0]);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &kept.texture, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
            &p.rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }

    fn list(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, which: usize, bytes: &[u8], usage: wgpu::BufferUsages) {
        let size = (bytes.len() as u64).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT).max(256);
        if self.lists[which].as_ref().is_none_or(|b| b.size() < size) {
            let size = size.next_power_of_two();
            self.lists[which] =
                Some(device.create_buffer(&wgpu::BufferDescriptor { label: Some("screens list"), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        }
        let (Some(b), false) = (&self.lists[which], bytes.is_empty()) else { return };
        // (Written by whole fours of bytes: a list of colours is, of corners and indices too.)
        queue.put(b, 0, bytes);
    }

    /// A picture of the card's own lent as egui's `TextureId::User(n)` (`ui::shapes`: its id `2 n + 1`), drawn as it is when drawn, nearest
    /// or smooth: the editor's view of the world. Lent again after the picture is made anew (a resize, a lost card); `None` takes it back.
    pub fn lend(&mut self, device: &wgpu::Device, user: u64, picture: Option<&wgpu::Texture>, smooth: bool) {
        let id = user * 2 + 1;
        let Some(texture) = picture else {
            self.pictures.remove(&id);
            return;
        };
        let view = texture.create_view(&Default::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("screens lent"),
            layout: &self.pictures_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.samplers[usize::from(smooth)]) },
            ],
        });
        self.pictures.insert(id, Kept { texture: texture.clone(), group });
    }

    /// `shapes` over `into`, a window `size` px.
    pub fn draw(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, into: &wgpu::TextureView, size: [u32; 2], shapes: &Shapes) {
        for p in &shapes.pictures {
            self.picture(device, queue, p);
        }
        for id in &shapes.freed {
            self.pictures.remove(id);
        }
        if shapes.runs.is_empty() {
            return;
        }
        queue.put(&self.told, 0, bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, 0.0, 0.0]));
        self.list(device, queue, 0, bytemuck::cast_slice(&shapes.corners), wgpu::BufferUsages::VERTEX);
        self.list(device, queue, 1, bytemuck::cast_slice(&shapes.colours), wgpu::BufferUsages::VERTEX);
        self.list(device, queue, 2, bytemuck::cast_slice(&shapes.indices), wgpu::BufferUsages::INDEX);
        let [Some(corners), Some(colours), Some(indices)] = &self.lists else { return };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("screens"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: into,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.told_group, &[]);
        pass.set_vertex_buffer(0, corners.slice(..));
        pass.set_vertex_buffer(1, colours.slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        for r in &shapes.runs {
            let [x, y, w, h] = r.cut;
            let (x, y) = (x.min(size[0]), y.min(size[1]));
            let (w, h) = (w.min(size[0] - x), h.min(size[1] - y));
            let Some(kept) = self.pictures.get(&r.picture) else { continue };
            if w == 0 || h == 0 || r.count == 0 {
                continue;
            }
            pass.set_scissor_rect(x, y, w, h);
            pass.set_bind_group(1, &kept.group, &[]);
            pass.draw_indexed(r.first..r.first + r.count, 0, 0..1);
        }
    }
}
