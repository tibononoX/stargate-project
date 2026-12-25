//! What the suns' shader draws of a disc, asked of the card (draw/shaders/suns.wgsl).
mod common;

use base::bytemuck;
use wgpu::BufferUsages as Of;
use world::sky::faces::{SunTold, Told};

/// The shader's own words for a function, or a thing of its own, as they are there.
fn of(name: &str) -> &'static str {
    let all = include_str!("../../draw/shaders/suns.wgsl");
    if let Some(from) = all.find(&format!("struct {name} ")) {
        return &all[from..from + all[from..].find('\n').expect("its line") + 1];
    }
    let from = all.find(&format!("fn {name}(")).expect("a function");
    let to = all[from..].find("\n}\n").map(|e| from + e + 3).expect("its end");
    let line = all[from..].find('\n').map(|e| from + e + 1).expect("its line");
    if all[from..line].trim_end().ends_with('}') { &all[from..line] } else { &all[from..to] }
}
/// All the light of a disc, summed over the pixels round it, a share of what its star gives: its radius in pixels, from a twentieth of one to sixty.
fn summed(told: &Told) -> Option<Vec<(f32, [f32; 3])>> {
    const MANY: usize = 40;
    let card = common::card(false)?;
    let text = format!(
        "{}\n{}{}{}{}{}{}
@group(0) @binding(0) var<storage, read_write> out_: array<vec4f, {MANY}>;
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  let px = 3e-4;
  let wide = 0.05 * pow(1.2, f32(id.x));
  let rs = sunWide_(wide * px, px);
  let way = normalize(vec3f(0.3, 0.5, -0.8));
  let right = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
  let up = cross(right, way);
  // (To the end of its soft edge.)
  let n = i32(ceil(rs * suns_.sun[0].shape.y * (1.0 + suns_.sun[0].edge.w) / px)) + 3;
  var sum = vec3f(0.0);
  for (var y = -n; y <= n; y++) {{
    for (var x = -n; x <= n; x++) {{
      let t = normalize(way + (right * (f32(x) + 0.31) + up * (f32(y) - 0.17)) * px);
      let its = sunDisc_(0, t, way, sunOff_(t, way), rs, px);
      sum += its.xyz * its.w;
    }}
  }}
  out_[id.x] = vec4f(sum * px * px / (3.1415927 * rs * rs), wide);
}}",
        include_str!("../../draw/shaders/suns_told.wgsl").replace("@group(3)", "@group(0)"),
        include_str!("../../draw/shaders/kinds.wgsl"),
        of("sunWide_"),
        of("OnSun_"),
        of("onSun_"),
        of("sunOff_"),
        of("sunDisc_"),
    );
    let device = &card.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("a disc"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("run"), compilation_options: Default::default(), cache: None });
    let size = (16 * MANY) as u64;
    let buffer = |size: u64, usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let (own, out, read) = (buffer(size_of::<Told>() as u64, Of::UNIFORM | Of::COPY_DST), buffer(size, Of::STORAGE | Of::COPY_SRC), buffer(size, Of::MAP_READ | Of::COPY_DST));
    card.queue.write_buffer(&own, 0, bytemuck::bytes_of(told));
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: out.as_entire_binding() }, wgpu::BindGroupEntry { binding: 129, resource: own.as_entire_binding() }],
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
    let each = bytes.chunks_exact(16).map(bytemuck::pod_read_unaligned::<[f32; 4]>);
    Some(each.map(|[r, g, b, w]| (w, [r, g, b])).collect())
}

/// A sun one flies away from is as bright on the whole all the way, from a wide disc down to a point: what is spread over its pixels is all its light, by colour.
#[test]
fn a_disc_gives_all_its_light_however_wide() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    for edge in [[0.397, 0.503, 0.652, 2e-4], [0.1, 0.12, 0.15, 2e-4], [0.8, 1.2, 1.7, 0.02], [0.2, 0.2, 0.2, 0.3]] {
        (told.sun[0].edge, told.sun[0].disc, told.sun[0].shape) = (edge, [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0]);
        let Some(all) = summed(&told) else { return println!("no card") };
        let off = all.iter().find(|(_, l)| l.iter().any(|c| (c - 1.0).abs() > 0.01));
        assert!(off.is_none(), "{edge:?}, so many pixels its radius: {off:?}");
    }
}

/// So is each kind of star, whatever it has on its face: great cells, bands, an oval, a hole's disc. (An oval gives more seen from over its pole than from its side; the one
/// hole seen from its world is as the show has it.)
#[test]
fn each_kind_gives_its_own_light() {
    let unit = |v: [f64; 3]| { let l = v.iter().map(|c| c * c).sum::<f64>().sqrt(); v.map(|c| c / l) };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let way = unit([0.3, 0.5, -0.8]);
    let over_waist = { let north = unit(cross(way, [0.2, 0.9, 0.1])); [way, cross(north, way), north] };
    let any_way = [[0.8, 0.0, -0.6], [0.36, 0.8, 0.48], [0.48, -0.6, 0.64]];
    let stars = [("small cells", 2, 1, 0.02), ("great cells", 40, 1, 0.02), ("bands", 15, 2, 0.08), ("an oval", 6, 3, 0.03), ("a hole's face", 271, 4, 0.03), ("a hole's edge", 1043, 4, 0.1)];
    let mut met = Vec::new();
    for (what, seed, kind, most) in stars {
        let system = rules::system::star_system(&rules::environment::seeded_planet(seed), seed);
        let star = &system.stars[0];
        let oval = rules::oval::oval_of(&system, star, seed);
        // (Bands as its worlds see them, from over its waist: its two halves are not alike.)
        let its = SunTold::seen_whole(star, oval, (seed, 1.765e12), if kind == 2 { over_waist } else { any_way }, way);
        assert_eq!(its.shape[3] as i32, kind, "{what}: seed {seed} has none now, find another");
        let mut told = Told::default();
        (told.white[3], told.sun[0]) = (1.0, its);
        let Some(all) = summed(&told) else { return println!("no card") };
        let far = |l: &[f32; 3]| l.iter().fold(0f32, |m, c| if c.is_nan() { f32::INFINITY } else { m.max((c - 1.0).abs()) });
        let worst = all.iter().fold((0.0, 0.0), |m, (wide, l)| if far(l) > m.1 { (*wide, far(l)) } else { m });
        println!("{what}, seed {seed}: off by {} at {} pixels; {:?}", worst.1, worst.0, all[all.len() - 1]);
        if worst.1 >= most {
            println!("{:?}\n{:?}", (its.shape, its.low, its.high, its.disc), all.iter().map(|(w, l)| format!("{w:.2}: {:.3} {:.3} {:.3}", l[0], l[1], l[2])).collect::<Vec<_>>());
        }
        met.push((what, worst, worst.1 < most));
    }
    assert!(met.iter().all(|m| m.2), "{met:?}");
}
