//! How soft a shadow's edge is (world/rules/falls/shade.wgsl `softShade_`), asked of the card over a sun's picture made up here.
mod common;

use base::bytemuck;
use wgpu::BufferUsages as Of;

const MANY: usize = 64;
/// How open a place is on the mean of its pixels' turns, so many places by the way across: over a sun's picture 33 m each way and 150 m deep, seen from straight over the ground.
/// `kept`: what the picture has at one of its points (`p`, `lies` how deep the ground is there); `x`: how far across the place is, m, by `k`; `leans`: how much the ground falls
/// across, m a metre.
fn open(kept: &str, x: &str, leans: f32) -> Option<Vec<f32>> {
    let card = common::card(false)?;
    let shade = include_str!("../../world/rules/falls/shade.wgsl");
    let from = shade.find("var<private> grainAt_").expect("its pixel");
    let its = &shade[from..from + shade[from..].find("\n}\n").expect("its end") + 3];
    let text = format!(
        "
struct Told_ {{ u_sunsee: mat4x4f, u_shaded: f32, u_light: vec2f }}
var<private> fr: Told_;
fn lies_(x: f32) -> f32 {{ return 0.5 + {leans:?} * x / 300.0; }}
fn fetch_u_sunMap(p: vec2i) -> f32 {{
  let lies = lies_((f32(p.x) + 0.5) / 4096.0 * 66.0 - 33.0);
  return {kept};
}}
// (As the card's own comparing reader: its four nearest points, each by how near it is.)
fn shade_u_sunMap(q: vec3f) -> f32 {{
  let p = q.xy * 4096.0 - 0.5;
  let w = fract(p);
  let at = vec2i(floor(p));
  var sum = 0.0;
  for (var i = 0; i < 4; i++) {{
    let o = vec2i(i & 1, i >> 1u);
    let by = mix(1.0 - w, w, vec2f(o));
    sum += by.x * by.y * step(q.z, fetch_u_sunMap(at + o));
  }}
  return sum;
}}
{its}
@group(0) @binding(0) var<storage, read_write> out_: array<f32, {MANY}>;
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  fr.u_sunsee = mat4x4f(vec4f(1.0 / 33.0, 0.0, 0.0, 0.0), vec4f(0.0, 0.0, -1.0 / 150.0, 0.0), vec4f(0.0, 1.0 / 33.0, 0.0, 0.0), vec4f(0.0, 0.0, 0.0, 1.0));
  fr.u_shaded = 1.00465;
  let k = f32(id.x);
  let x = {x};
  var sum = 0.0;
  for (var i = 0; i < 256; i++) {{
    grainAt_ = vec2f(f32(i % 16), f32(i / 16));
    fr.u_light = vec2f(0.0, fract(0.618034 * f32(i)));
    sum += softShade_(vec3f(x / 66.0 + 0.5, 0.5, lies_(x)), normalize(vec3f({leans:?}, 1.0, 0.0)));
  }}
  out_[id.x] = sum / 256.0;
}}"
    );
    let device = &card.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("a soft edge"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("run"),
        compilation_options: Default::default(),
        cache: None,
    });
    let size = (4 * MANY) as u64;
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let (out, read) = (buffer(Of::STORAGE | Of::COPY_SRC), buffer(Of::MAP_READ | Of::COPY_DST));
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: out.as_entire_binding() }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(MANY as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &read, 0, size);
    card.queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("its answers"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("a card");
    let bytes = read.slice(..).get_mapped_range().expect("its answers");
    Some(bytes.chunks_exact(4).map(bytemuck::pod_read_unaligned::<f32>).collect())
}

/// Under a straight edge `high` m over the ground, the shade is whole on one side and gone on the other, and the way between, from a tenth to nine tenths of the light, is the
/// wider the higher it is: some three centimetres at a hand's height (the picture's own points), wider at 6 m, and never over some twelve.
#[test]
fn a_shadow_is_softer_the_farther_its_caster() {
    let mut last = 0.0;
    for (high, least, most) in [(0.3, 0.0, 0.035), (6.0, 0.03, 0.07), (30.0, 0.06, 0.13)] {
        let Some(all) = open(&format!("select(1.0, lies - {high:?} / 300.0, p.x < 2048)"), "(k - 31.5) * 0.004", 0.0) else { return println!("no card") };
        assert!(all[0] < 0.02 && all[MANY - 1] > 0.98, "{high} m: {all:?}");
        assert!(all.windows(2).all(|w| w[1] > w[0] - 0.03), "{high} m, lighter all the way: {all:?}");
        let wide = 0.004 * all.iter().filter(|o| (0.1..0.9).contains(*o)).count() as f32;
        assert!((least..=most).contains(&wide) && wide >= last, "{high} m: {wide} m wide");
        last = wide;
    }
}

/// A slope with nothing over it is in the sun all over, however it leans.
#[test]
fn a_slope_does_not_shade_itself() {
    for leans in [0.0, 0.5, 2.0, 4.0] {
        let Some(all) = open("lies", "k * 0.013", leans) else { return println!("no card") };
        assert!(all.iter().all(|o| *o > 0.99), "{leans}: {all:?}");
    }
}
