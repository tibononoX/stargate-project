//! What the suns' shader draws of a disc, asked of the card (draw/shaders/suns.wgsl).
mod common;

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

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
const MANY: usize = 40;
/// The card, one for all of these.
static CARD: LazyLock<Option<(wgpu::Device, draw::writes::Queue)>> = LazyLock::new(|| common::card(false).map(|c| (c.device.clone(), c.queue.clone())));
type Made = Arc<OnceLock<wgpu::ComputePipeline>>;
/// Each program by its text, some 1.3 s to make: a number it is asked with goes in `given_`, never in its text.
static MADE: LazyLock<Mutex<HashMap<String, Made>>> = LazyLock::new(Mutex::default);
/// So many answers of the card, by `run`: a program that writes them in `out_`, with all that the suns' shaders have of a disc, and what it is `given_`, if anything.
fn asked(told: &Told, run: &str, given: &[[f32; 4]]) -> Option<Vec<[f32; 4]>> {
    let (device, queue) = CARD.as_ref()?;
    let has = if given.is_empty() { String::new() } else { format!("@group(0) @binding(1) var<storage, read> given_: array<vec4f, {}>;\n", given.len()) };
    let text = [
        &include_str!("../../draw/shaders/suns_told.wgsl").replace("@group(3)", "@group(0)"),
        "\n",
        include_str!("../../draw/shaders/kinds.wgsl"),
        include_str!("../../draw/shaders/bent.wgsl"),
        include_str!("../../draw/shaders/close.wgsl"),
        include_str!("../../draw/shaders/life.wgsl"),
        include_str!("../../draw/shaders/dead.wgsl"),
        of("sunWide_"),
        of("OnSun_"),
        of("onSun_"),
        of("sunOff_"),
        of("sunDisc_"),
        &format!("@group(0) @binding(0) var<storage, read_write> out_: array<vec4f, {MANY}>;\n{has}{run}"),
    ]
    .concat();
    let made = MADE.lock().unwrap_or_else(|e| e.into_inner()).entry(text.clone()).or_default().clone();
    let pipeline = made.get_or_init(|| {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("a disc"), source: wgpu::ShaderSource::Wgsl(text.into()) });
        device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("run"), compilation_options: Default::default(), cache: None })
    });
    let size = (16 * MANY) as u64;
    let buffer = |size: u64, usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let (own, out, read) = (buffer(size_of::<Told>() as u64, Of::UNIFORM | Of::COPY_DST), buffer(size, Of::STORAGE | Of::COPY_SRC), buffer(size, Of::MAP_READ | Of::COPY_DST));
    queue.write_buffer(&own, 0, bytemuck::bytes_of(told));
    let with = buffer((16 * given.len().max(1)) as u64, Of::STORAGE | Of::COPY_DST);
    queue.write_buffer(&with, 0, bytemuck::cast_slice(given));
    let mut entries = vec![wgpu::BindGroupEntry { binding: 0, resource: out.as_entire_binding() }, wgpu::BindGroupEntry { binding: 129, resource: own.as_entire_binding() }];
    if !given.is_empty() {
        entries.push(wgpu::BindGroupEntry { binding: 1, resource: with.as_entire_binding() });
    }
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(MANY as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("its answers"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("a card");
    let bytes = read.slice(..).get_mapped_range().expect("its answers");
    let each = bytes.chunks_exact(16).map(bytemuck::pod_read_unaligned::<[f32; 4]>);
    Some(each.collect())
}
/// All the light of a disc, summed over the pixels round it, a share of what its star gives: its radius in pixels, from `from` of one to twelve hundred times that.
fn summed(told: &Told, from: f32) -> Option<Vec<(f32, [f32; 3])>> {
    let run = "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {
  let px = 3e-4;
  let wide = given_[0].x * pow(1.2, f32(id.x));
  let rs = sunWide_(wide * px, px);
  let way = normalize(vec3f(0.3, 0.5, -0.8));
  let right = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
  let up = cross(right, way);
  // (To the end of its soft edge.)
  let n = i32(ceil(rs * suns_.sun[0].shape.y * (1.0 + suns_.sun[0].edge.w) / px)) + 3;
  var sum = vec3f(0.0);
  for (var y = -n; y <= n; y++) {
    for (var x = -n; x <= n; x++) {
      let t = normalize(way + (right * (f32(x) + 0.31) + up * (f32(y) - 0.17)) * px);
      let its = sunDisc_(0, t, way, sunOff_(t, way), rs, px);
      sum += its.xyz * its.w;
    }
  }
  out_[id.x] = vec4f(sum * px * px / (3.1415927 * rs * rs), wide);
}";
    Some(asked(told, run, &[[from, 0.0, 0.0, 0.0]])?.into_iter().map(|[r, g, b, w]| (w, [r, g, b])).collect())
}

/// A sun one flies away from is as bright on the whole all the way, from a wide disc down to a point: what is spread over its pixels is all its light, by colour.
#[test]
fn a_disc_gives_all_its_light_however_wide() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    for edge in [[0.397, 0.503, 0.652, 2e-4], [0.1, 0.12, 0.15, 2e-4], [0.8, 1.2, 1.7, 0.02], [0.2, 0.2, 0.2, 0.3]] {
        (told.sun[0].edge, told.sun[0].disc, told.sun[0].shape) = (edge, [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0]);
        let Some(all) = summed(&told, 0.05) else { return println!("no card") };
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
    let stars = [("small cells", 2, 1, 0.02), ("great cells", 40, 1, 0.02), ("bands", 15, 2, 0.08), ("an oval", 6, 3, 0.03), ("a hole's face", 271, 5, 0.03), ("a hole's edge", 1043, 5, 0.1)];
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
        let Some(all) = summed(&told, 0.05) else { return println!("no card") };
        // (A hole's disc is as bright as its star, its middle of its star's colour, its rim redder.)
        let all: Vec<_> = if kind == 5 { all.into_iter().map(|(w, [r, g, b])| (w, [0.2126 * r + 0.7152 * g + 0.0722 * b; 3])).collect() } else { all };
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

/// From close, its ground boiling, a sun gives as much light as from far: its cells and the lanes between them make its own mean.
#[test]
fn a_boiling_sun_gives_its_own_light() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    let its = &mut told.sun[0];
    (its.edge, its.disc, its.shape) = ([0.397, 0.503, 0.652, 2e-4], [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 1.0]);
    (its.north, its.prime, its.low, its.high) = ([0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 77.0], [1.0, 1.0, 1.0, 1000.0], [1.0, 1.0, 1.0, 0.0]);
    its.close = [12.3, 0.0, 1.0, 0.0];
    let Some(all) = summed(&told, 0.15) else { return println!("no card") };
    println!("{:?}", &all[28..]);
    let off = all.iter().find(|(_, l)| l.iter().any(|c| (c - 1.0).abs() > 0.03));
    assert!(off.is_none(), "so many pixels its radius: {off:?}");
    // (Burning, as it does from close, it is redder, its embers and its edge taken off it, and still most of it.)
    told.sun[0].high[3] = 1.0;
    let Some(all) = summed(&told, 0.15) else { return };
    println!("{:?}", &all[28..]);
    let off = all.iter().skip(8).find(|(_, [r, g, b])| !(0.7..1.05).contains(r) || !(0.55..*r).contains(g) || !(0.4..*g).contains(b));
    assert!(off.is_none(), "burning, so many pixels its radius: {off:?}");
}

/// From low over a star, past the line a quarter turn from its middle, its rim, its arches and its soft edge go on as they were: they were cut there, all black under it.
#[test]
fn nothing_over_a_star_is_cut() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    let its = &mut told.sun[0];
    (its.edge, its.disc, its.shape) = ([0.4, 0.5, 0.65, 0.3], [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 1.0]);
    (its.north, its.prime, its.close) = ([0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 77.0], [12.3, 9.0, 1.0, 0.0]);
    its.settled();
    // (From so far out; then, for each of forty ways round: just before that line and just past it, and how much of its soft edge there is further and further from its middle.)
    for far in [1.0001f32, 1.003, 1.02, 1.15, 1.3] {
        let run = "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {
  let way = normalize(vec3f(0.3, 0.5, -0.8));
  let right = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
  let round_ = f32(id.x) * 0.157;
  let side = right * cos(round_) + cross(right, way) * sin(round_);
  let rs = asin(1.0 / given_[0].x);
  let light = vec3f(0.2126, 0.7152, 0.0722);
  let a = normalize(side + way * 2e-5);
  let b = normalize(side - way * 2e-5);
  let before = dot(sunArches_(0, a, way, sunOff_(a, way), rs, 1e-3), light);
  let past = dot(sunArches_(0, b, way, sunOff_(b, way), rs, 1e-3), light);
  var last = 1.0;
  var worse = 0.0;
  for (var i = 0; i < 300; i++) {
    let off = 3.14 * f32(i) / 300.0;
    let t = way * cos(off) + side * sin(off);
    let takes = sunDisc_(0, t, way, sunOff_(t, way), rs, 1e-3).w;
    worse = max(worse, max(takes - last, last - takes - 0.2));
    last = takes;
  }
  out_[id.x] = vec4f(before, past, worse, 0.0);
}";
        let Some(all) = asked(&told, run, &[[far, 0.0, 0.0, 0.0]]) else { return println!("no card") };
        println!("from {far}: {:?}", &all[..4]);
        for [before, past, worse, _] in all {
            assert!((before - past).abs() < 0.03 * before.max(past) + 2e-3, "from {far}: {before} then {past}");
            assert!(worse < 1e-3, "from {far}, its soft edge comes back or stops short by {worse}");
        }
    }
}

/// Nor is anything on it cut where it is passed by unlooked at, far enough from its place: all of it drawn with no such short cut (the lines marked `passed by`) is the same.
#[test]
fn what_is_passed_by_has_nothing_to_show() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    let its = &mut told.sun[0];
    (its.edge, its.disc, its.shape) = ([0.4, 0.5, 0.65, 0.3], [1.0; 4], [1.0; 4]);
    (its.north, its.prime, its.close) = ([0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 77.0], [12.3, 14.0, 1.0, 0.0]);
    (its.low, its.high, its.pace) = ([1.0, 1.0, 1.0, 0.0], [1.0; 4], [900.0, 0.06, 0.03, 1.0]);
    its.spots[0] = [0.48, 0.36, 0.8, 0.12];
    its.settled();
    // Each function again, whole, under another name.
    let texts = [include_str!("../../draw/shaders/life.wgsl"), include_str!("../../draw/shaders/close.wgsl")].concat().replace("\r\n", "\n");
    let whole = |name: &str| {
        let from = texts.find(&format!("\nfn {name}(")).expect("it is there") + 1;
        let text = &texts[from..from + texts[from..].find("\n}\n").expect("its end") + 3];
        assert!(text.contains("// passed by"), "{name} passes by nothing");
        text.lines().filter(|l| !l.ends_with("// passed by")).map(|l| l.replace(&format!("fn {name}("), &format!("fn {name}whole(")) + "\n").collect::<String>()
    };
    let wholes = ["sunFans_", "sunBows_", "sunRestless_", "sunDrawn_"].map(whole).concat();
    let run = format!(
        "{wholes}
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  let far = given_[0].x;
  let r = sunThree_(vec3u(id.x, 5u, 9u));
  let way = normalize(r - 0.5);
  let right = normalize(cross(way, vec3f(0.3, 0.9, 0.2)));
  var worst = vec4f(0.0);
  for (var j = 0u; j < 600u; j++) {{
    let q = sunThree_(vec3u(id.x, j, 77u));
    // A look somewhere over it, or a little past its edge.
    let round_ = 6.2831853 * q.x;
    let out_ = 1.25 * sqrt(q.y) / far;
    let t = normalize(way + (right * cos(round_) + cross(right, way) * sin(round_)) * out_ / sqrt(max(1.0 - out_ * out_, 0.02)));
    let c = far * dot(t, way);
    let in_ = c * c - far * far + 1.0;
    let hit = select(1e9, c - sqrt(max(in_, 0.0)), in_ > 0.0);
    worst.x = max(worst.x, length(sunFans_(0, t, way, far, hit, 1e-3) - sunFans_whole(0, t, way, far, hit, 1e-3)));
    worst.y = max(worst.y, length(sunBows_(0, t, way, far, hit, 1e-3, in_ > 0.0) - sunBows_whole(0, t, way, far, hit, 1e-3, in_ > 0.0)));
    if (in_ <= 0.0) {{ continue; }}
    let n = normalize(t * hit - way * far);
    let at = sunAt_(0, t, way, n);
    worst.z = max(worst.z, length(sunRestless_(0, n, 1e-3) - sunRestless_whole(0, n, 1e-3)));
    worst.w = max(worst.w, length(sunDrawn_(0, at, n).off - sunDrawn_whole(0, at, n).off));
  }}
  out_[id.x] = worst;
}}"
    );
    for far in [4.0, 1.5, 1.1, 1.01] {
        let Some(all) = asked(&told, &run, &[[far, 0.0, 0.0, 0.0]]) else { return println!("no card") };
        let worst = all.iter().fold([0f32; 4], |w, a| [0, 1, 2, 3].map(|c| w[c].max(a[c])));
        println!("from {far}, its fans, arches, regions and threads, beside all of them: {worst:?}");
        assert!(worst.iter().all(|&w| w < 2e-3), "from {far}: {worst:?}");
    }
}

/// Nor is anything on its ground: walked across out of each of its restless regions, its threads and how much of a region, of the dark about one and of a filament there is change
/// by degrees, from far and from close.
#[test]
fn nothing_on_a_star_is_cut() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    let its = &mut told.sun[0];
    (its.edge, its.disc, its.shape) = ([0.4, 0.5, 0.65, 0.3], [1.0; 4], [1.0; 4]);
    (its.north, its.prime, its.close) = ([0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 77.0], [12.3, 14.0, 1.0, 0.0]);
    (its.low, its.high, its.pace) = ([1.0, 1.0, 1.0, 0.0], [1.0; 4], [900.0, 0.06, 0.03, 1.0]);
    its.spots[0] = [0.48, 0.36, 0.8, 0.12];
    its.settled();
    // (None: from far, each walk out of its own region. Else from half a radius over that one.)
    for near in [None, Some(0usize), Some(4), Some(9)] {
        if let Some(i) = near {
            let [x, y, z, _] = told.sun[0].places[i].map(f64::from);
            told.sun[0].lies_under([[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]], [-x, -y, -z], 0.5);
        }
        let run = "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {
  let near = given_[0].y > 0.5;
  let i = select(i32(id.x) % 14, i32(given_[0].x), near);
  let up = normalize(suns_.sun[0].places[i].xyz);
  let right = normalize(cross(up, vec3f(0.3, 0.9, 0.2)));
  let round_ = 0.7 + 0.157 * f32(id.x);
  let side = right * cos(round_) + cross(right, up) * sin(round_);
  var moved = vec3f(0.0);
  var had = vec3f(0.0);
  var worst = vec4f(0.0);
  for (var j = 0; j < 30000; j++) {
    let off = 2e-5 * f32(j);
    let n = up * cos(off) + side * sin(off);
    let t = select(-up, normalize(n - 1.5 * up), near);
    let at = sunAt_(0, t, -up, n);
    let now = sunDrawn_(0, at, n).off - at.off;
    let has = sunRestless_(0, n, 2e-3);
    if (j > 0) {
      worst = max(worst, vec4f(length(now - moved), abs(has - had)));
    }
    moved = now;
    had = has;
  }
  out_[id.x] = worst;
}";
        let Some(all) = asked(&told, run, &[[near.unwrap_or(0) as f32, f32::from(u8::from(near.is_some())), 0.0, 0.0]]) else { return println!("no card") };
        let worst = all.iter().fold([0f32; 4], |w, a| [0, 1, 2, 3].map(|c| w[c].max(a[c])));
        println!("{near:?}: the most any of it changes in a fifty thousandth of a radius: {worst:?}");
        assert!(worst[0] < 2e-4 && worst[1..].iter().all(|&w| w < 0.04), "{near:?}: {worst:?}");
    }
}

/// However low one is over a star its ground has something on it, about as much at every height; and it stands still under an eye that goes: the same place told from two eyes
/// some way apart is the same.
#[test]
fn its_ground_is_there_at_every_height() {
    type V = [f64; 3];
    let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let unit = |v: V| { let l = dot(v, v).sqrt(); v.map(|c| c / l) };
    let cross = |a: V, b: V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let axes = [[0.8, 0.0, -0.6], [0.36, 0.8, 0.48], [0.48, -0.6, 0.64]];
    let up = unit([0.3, 0.5, -0.8]);
    let east = unit(cross(up, [0.0, 1.0, 0.0]));
    for (what, kind, its_own) in [("boiling", 1.0f32, 0.0f32), ("too hot to boil", 0.0, 0.0), ("streaming", 0.0, 1.0), ("a white dwarf", 0.0, 2.0), ("banks of cloud", 2.0, 0.0)] {
        let mut had: Vec<(f64, f32)> = Vec::new();
        let all = [0.3, 0.03, 3e-3, 3e-4, 3e-5, 3e-6, 3e-7];
        for &high in if kind == 1.0 { &all[..] } else { &all[1..4] } {
            let fine = high * 1.2e-3;
            // (Two eyes, the second gone some thirty pixels of its ground beside the first: further, its cells hide one another otherwise.)
            let mut seen: Vec<Vec<[f32; 4]>> = Vec::new();
            for gone in [0.0, 0.04 * high] {
                let eye_up = unit([0, 1, 2].map(|i| up[i] + east[i] * gone));
                let eye = eye_up.map(|c| c * (1.0 + high));
                let mut told = Told::default();
                told.white[3] = 1.0;
                let its = &mut told.sun[0];
                (its.edge, its.disc, its.shape) = ([0.4, 0.5, 0.65, 2e-4], [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, kind]);
                (its.north, its.prime) = ([axes[2][0] as f32, axes[2][1] as f32, axes[2][2] as f32, 0.0], [0.8, 0.0, -0.6, 77.0]);
                (its.low, its.high, its.close) = ([1.0, 1.0, 1.0, its_own], [1.0; 4], [12.3, 0.0, 1.0, 0.0]);
                let way = eye_up.map(|c| -c);
                its.lies_under(axes, way, high);
                // (Forty places in a row of its ground, two pixels apart.)
                let mut given: Vec<[f32; 4]> = (0..MANY).map(|i| {
                    let on = unit([0, 1, 2].map(|c| up[c] + east[c] * fine * 2.0 * (i as f64 - 20.0)));
                    let t = unit([0, 1, 2].map(|c| on[c] - eye[c]));
                    [t[0] as f32, t[1] as f32, t[2] as f32, 0.0]
                }).collect();
                given.push([way[0] as f32, way[1] as f32, way[2] as f32, fine as f32]);
                let run = "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {
  let t = given_[id.x].xyz;
  let way = given_[40].xyz;
  out_[id.x] = vec4f(sunGround_(0, sunAt_(0, t, way, -way), -way, 0.9, given_[40].w), 1.0);
}";
                let Some(all) = asked(&told, run, &given) else { return println!("no card") };
                seen.push(all);
            }
            let mean = seen[0].iter().map(|a| a[1]).sum::<f32>() / MANY as f32;
            let has = (seen[0].iter().map(|a| (a[1] - mean).powi(2)).sum::<f32>() / MANY as f32).sqrt() / mean;
            let slid = seen[0].iter().zip(&seen[1]).map(|(a, b)| (a[1] - b[1]).powi(2)).sum::<f32>();
            let slid = (slid / MANY as f32).sqrt() / mean;
            println!("{what}, {high:e} radii over it: {has:.3} of its light comes and goes, {slid:.3} as the eye goes");
            had.push((high, has));
            // (Slid by all the eye went, it would be 1.4 times as much as comes and goes; its relief alone, a pixel's worth.)
            // (What streams comes from the point under each eye.)
            assert!(its_own == 1.0 || slid < 0.35 * has + 0.005, "{what}, {high:e} over it: its ground slid, {slid} beside {has}");
        }
        let least = if kind == 1.0 { 0.04 } else { 0.012 };
        assert!(had.iter().all(|h| h.1 > least), "{what}: {had:?}");
    }
}

/// A sun lives as the real one does (docs/rust-plan/19-the-suns/08-a-suns-life.md): of its face a small part burns well over the rest, wide places are dark, and small eruptions stand
/// all over it; it is seen to stir, from afar as from low over it; and one that is quiet has none of it.
#[test]
fn a_sun_lives_as_the_real_one_does() {
    // (A star like the Sun, at a moment of its life: what is on it at places all over the half of it one sees, each so many of its radii wide to the eye.)
    let face = |stir: f32, time: f32, fine: f64, wide: f64| {
        let mut told = Told::default();
        told.white[3] = 1.0;
        let its = &mut told.sun[0];
        (its.edge, its.disc, its.shape) = ([0.4, 0.5, 0.65, 2e-4], [1.0, 1.0, 1.0, 0.0], [1.0; 4]);
        (its.north, its.prime) = ([0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 77.0]);
        (its.low, its.high) = ([1.0, 1.0, 1.0, 0.0], [1.0; 4]);
        (its.close, its.pace) = ([12.3, 10.0, 1.0, 0.0], [time, 0.06, 0.03, stir]);
        its.settled();
        let run = format!(
            "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  let way = vec3f(0.0, 0.0, -1.0);
  let wide = given_[0].x;
  let fine = given_[0].y;
  var got = vec4f(0.0);
  for (var i = 0u; i < 250u; i++) {{
    let j = f32(i * {MANY}u + id.x) + 0.5;
    let down = wide * j / 10000.0;
    let z = 1.0 - down;
    let n = vec3f(vec2f(cos(2.3999632 * j), sin(2.3999632 * j)) * sqrt(down * (2.0 - down)), z);
    let t = normalize(n - vec3f(0.0, 0.0, 3.0));
    let l = dot(sunGround_(0, sunAt_(0, t, way, n), n, max(z, 0.05), fine), vec3f(0.2126, 0.7152, 0.0722));
    got += vec4f(select(l, 1e9, l != l || l < 0.0), f32(l > 0.35), f32(l > 0.8), f32(l < 0.1)) / 250.0;
  }}
  out_[id.x] = got;
}}"
        );
        asked(&told, &run, &[[wide as f32, fine as f32, 0.0, 0.0]])
    };
    let mean = |all: &[[f32; 4]], i: usize| all.iter().map(|a| a[i]).sum::<f32>() / MANY as f32;
    let (Some(alive), Some(quiet)) = (face(0.5, 5000.0, 2.5e-3, 0.7), face(0.0, 5000.0, 2.5e-3, 0.7)) else { return println!("no card") };
    let [light, over, far_over, dark] = [0, 1, 2, 3].map(|i| mean(&alive, i));
    println!("light {light:.3}; well over it {over:.4}, far over {far_over:.4}, dark {dark:.3}; a quiet one {:.3}", mean(&quiet, 0));
    // (Its ground is held down, a sixth of a quiet one's, so that what burns on it has where to rise to.)
    assert!((0.1..0.3).contains(&light) && (0.004..0.15).contains(&over) && (5e-4..0.05).contains(&far_over) && (0.05..0.6).contains(&dark), "{light} {over} {far_over} {dark}");
    assert!((0.85..1.15).contains(&mean(&quiet, 0)), "a quiet one's ground is as it was");
    // (What changes in a second of play, and in a sixtieth of one, each spot beside itself: seen to move, from afar as from low over it, and never flickering.)
    let stirs = |s: f32, fine: f64, wide: f64| {
        let (was, then) = (face(0.5, 5000.0, fine, wide)?, face(0.5, 5000.0 + s, fine, wide)?);
        Some(was.iter().zip(&then).map(|(a, b)| (a[0] - b[0]).abs()).sum::<f32>() / MANY as f32 / mean(&was, 0))
    };
    for (what, fine, wide) in [("from afar", 2.5e-3, 0.7), ("from low over it", 2e-6, 3e-7)] {
        let [second, frame] = [1.0, 1.0 / 60.0].map(|s| stirs(s, fine, wide).unwrap_or_default());
        println!("{what} {second:.4} of it changes in a second, {frame:.5} in a frame");
        assert!((0.01..1.0).contains(&second) && frame < 0.02, "{what}: {second} in a second, {frame} in a frame");
    }
}

/// Past a black hole a star is seen where its light truly comes from, by the exact sum of its bend; and what goes nearer than 2.6 of the hole's radii is lost in it.
#[test]
fn a_hole_bends_light_as_it_truly_does() {
    let mut told = Told::default();
    told.white[3] = 1.0;
    (told.sun[0].shape[3], told.sun[0].north, told.sun[0].close) = (7.0, [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 20000.0]);
    // (How far beside it the look would pass, in its radii; how much it is bent, radians.)
    let exact = [(2.8f32, 2.2991), (3.0, 1.7194), (4.0, 0.8587), (6.0, 0.4526), (10.0, 0.2361), (20.0, 0.1081), (39.0, 0.0533), (41.0, 0.0506), (80.0, 0.0255)];
    let beside = exact.iter().map(|e| e.0).chain([2.5, 2.59, 2.605]).map(|b| format!("{b:?}")).collect::<Vec<_>>().join(", ");
    let run = format!(
        "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  let beside = array<f32, 12>({beside});
  if (id.x >= 12u) {{ return; }}
  let way = normalize(vec3f(0.3, 0.5, -0.8));
  let to = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
  let s = beside[id.x] / 20000.0;
  let d = way * sqrt(1.0 - s * s) + to * s;
  let its = holeNear_(0, d, way, 1e-5);
  out_[id.x] = vec4f(atan2(length(cross(d, its.way)), dot(d, its.way)), its.hides, dot(cross(d, its.way), cross(d, way)), 0.0);
}}"
    );
    let Some(all) = asked(&told, &run, &[]) else { return println!("no card") };
    println!("{:?}", &all[..12]);
    for ((beside, bend), its) in exact.iter().zip(&all) {
        assert!((its[0] / bend - 1.0).abs() < 0.006 && its[1] == 0.0 && its[2] > 0.0, "{beside}: {its:?}, not {bend}");
    }
    assert!(all[9][1] == 1.0 && all[10][1] == 1.0 && all[11][1] == 0.0, "its shadow's edge: {:?}", &all[9..12]);
}

/// What stands round a dead star is there to see from thousands of its radii off to within them, is never brighter than an eye can bear, and never jumps: the whole of a view of it
/// changes by little in a sixtieth of a second, a pulsar's turning as fast as it is ever shown to, a magnetar's flashing.
#[test]
fn a_dead_star_never_flickers() {
    let unit = |v: [f64; 3]| { let l = v.iter().map(|c| c * c).sum::<f64>().sqrt(); v.map(|c| c / l) };
    let (north, way) = (unit([0.2, 0.96, 0.1]), unit([0.3, 0.1, -0.95]));
    for (what, strong) in [("a pulsar", 1.0f32), ("a magnetar", 0.3)] {
        for (far, wide) in [(170_000.0f32, 0.1f32), (30_000.0, 0.5), (4000.0, 0.9), (220.0, 0.9), (6.0, 0.9)] {
            let mut seen: Vec<[f32; 2]> = Vec::new();
            for beat in 0..8 {
                let mut told = Told::default();
                told.white[3] = 1.0;
                let its = &mut told.sun[0];
                let time = 100.0 + f64::from(beat) / 60.0;
                its.shape = [1.0, 1.0, 1.5, 4.0];
                its.north = [north[0] as f32, north[1] as f32, north[2] as f32, 0.0];
                let b = rules::dead::beam(north, -time / 2.4);
                (its.beam, its.turns) = ([b[0] as f32, b[1] as f32, b[2] as f32, 1.0], [far, strong, 0.4 + beat as f32 / 60.0, if strong < 1.0 { 1.0 } else { 0.0 }]);
                its.close = [(time / 20.0) as f32, 0.0, 1.0, 0.0];
                let run = format!(
                    "
@compute @workgroup_size(1) fn run(@builtin(global_invocation_id) id: vec3u) {{
  let way = vec3f({:?}, {:?}, {:?});
  let right = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
  let up = cross(right, way);
  let wide = given_[0].x;
  var sum = 0.0;
  var most = 0.0;
  for (var i = 0; i < 2000; i++) {{
    let at = vec2f(f32(i % 50) - 24.5, f32(i32(id.x) * 40 + i / 50) - 799.5) / vec2f(25.0, 800.0);
    let c = sunDead_(0, normalize(way + (right * at.x + up * at.y) * wide), way, 1.0, wide / 25.0);
    let l = dot(c, vec3f(0.2126, 0.7152, 0.0722));
    sum += select(l, 1e9, l != l || l < 0.0);
    most = max(most, max(c.x, max(c.y, c.z)));
  }}
  out_[id.x] = vec4f(sum / 2000.0, most, 0.0, 0.0);
}}",
                    way[0] as f32, way[1] as f32, way[2] as f32
                );
                let Some(all) = asked(&told, &run, &[[wide, 0.0, 0.0, 0.0]]) else { return println!("no card") };
                seen.push([all.iter().map(|a| a[0]).sum::<f32>() / MANY as f32, all.iter().fold(0.0, |m, a| m.max(a[1]))]);
            }
            println!("{what} from {far}: {seen:?}");
            assert!(seen.iter().all(|s| s[0] > 1e-4 && s[1] < 30.0), "{what} from {far}: {seen:?}");
            assert!(seen.windows(2).all(|w| (w[1][0] / w[0][0] - 1.0).abs() < 0.08), "{what} from {far} jumps: {seen:?}");
        }
    }
}
