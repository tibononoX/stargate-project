//! A viewer's view bounded to its patch (the owner, 2026-12-22: "nature viewer should show only the patch of forest/grass/any vegetation
//! shown, not the far distant horizon, make it like the webgl viewer"): past so far from the spot its orbit turns round, measured along the
//! ground, and where nothing was drawn (its sky), the web's tree maker's plain backdrop (glTrees.ts, its clear colour 0.72, 0.84, 0.95), its
//! edge cut hard as the web's is. Laid over the view's picture once its frame is drawn, by the frame's own depth: each place of the window at
//! `SO_NEAR / depth` ahead along its way (`packet::eye::way`, as the sky's passes read it), the spot straight ahead (the orbit looks at it).
use base::bytemuck;

/// The web's tree maker's backdrop, as its picture holds it.
pub const BACKDROP: [f32; 4] = [0.72, 0.84, 0.95, 1.0];

/// How far the land of a patch reaches round its spot, its trees within `reach`, m: as the web's tree maker's ground does round its trees
/// (TreeMaker.tsx: 30 m and 1.4 times its farthest tree, 70 m at least), so that none of them is cut and its edge is bare ground.
pub fn ground(reach: f64) -> f64 {
    (30.0 + 1.4 * reach).max(70.0)
}

const SHADER: &str = r"
struct Bound { way: array<vec4f, 3>, size: vec2f, ahead: f32, reach: f32, backdrop: vec4f }
@group(0) @binding(0) var<uniform> b: Bound;
@group(0) @binding(1) var deep: texture_depth_2d;
// (piece.wgsl NEAREST_: the depth a place has is so much over how far ahead it is.)
const NEAR: f32 = 0.05;

@vertex
fn corners(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  let c = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4f(c * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let d = textureLoad(deep, vec2i(at.xy), 0);
  if (d > 0.0) {
    let way = mat3x3f(b.way[0].xyz, b.way[1].xyz, b.way[2].xyz);
    let p = way * vec3f(at.xy / b.size * 2.0 - 1.0, 1.0) * (NEAR / d);
    let off = p - way * vec3f(0.0, 0.0, 1.0) * b.ahead;
    if (length(off.xz) <= b.reach) {
      discard;
    }
  }
  return b.backdrop;
}
";

pub struct Bounded {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    told: wgpu::Buffer,
}

impl Bounded {
    pub fn new(device: &wgpu::Device) -> Bounded {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("a viewer's patch"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("a viewer's patch"),
            entries: &[
                entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(1, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("a viewer's patch"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("pixels"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: draw::pictures::COLOUR, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let told = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("a viewer's patch"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Bounded { pipeline, layout, told }
    }

    /// The scene's picture, its last frame drawn, cut to `reach` m round the spot `ahead` m straight ahead of its eye.
    pub fn cut(&self, (device, queue): (&wgpu::Device, &wgpu::Queue), encoder: &mut wgpu::CommandEncoder, scene: &draw::scene::Scene, (ahead, reach): (f64, f64)) {
        let Some((deep, way)) = scene.seen_deep() else { return };
        let size = scene.size();
        let mut told = [0.0f32; 20];
        told[..12].copy_from_slice(&way);
        told[12..16].copy_from_slice(&[size[0] as f32, size[1] as f32, ahead as f32, reach as f32]);
        told[16..].copy_from_slice(&BACKDROP);
        queue.write_buffer(&self.told, 0, bytemuck::cast_slice(&told));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("a viewer's patch"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.told.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(deep) },
            ],
        });
        let into = scene.picture().create_view(&Default::default());
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("a viewer's patch"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &into,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        p.set_pipeline(&self.pipeline);
        p.set_bind_group(0, &group, &[]);
        p.draw(0..3, 0..1);
    }
}
