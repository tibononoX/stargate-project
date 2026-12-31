mod common;

use base::bytemuck;
use common::{Answers, POINTS, Point, given, one, points};
use make::join::Library;
use wgpu::util::DeviceExt;

const PX: f32 = 2.0;
/// What the card and the processor may be apart, for each answer: m, then rise over run, m, a share, and the sums' own. The card may join a product and a
/// sum in one step, and its roots and divisions are a hair looser.
const APART: [(&str, f32, f32); 10] = [
    ("the land's height, m", 1e-2, 3e-4),
    ("its slope, x", 1e-3, 1e-6),
    ("its slope, y", 1e-3, 1e-6),
    ("its slope, z", 1e-3, 1e-6),
    ("its craters, m", 2e-2, 1e-4),
    ("how fresh they are", 1e-2, 2e-6),
    ("exp", 1e-5, 2e-6),
    ("log", 1e-6, 2e-7),
    ("sin", 1e-6, 4e-7),
    ("atan2", 1e-6, 2e-7),
];

const ENTRY: &str = "
struct Point { q: vec3f, over: f32, up: vec3f, px: f32, land: vec2f, climate: array<f32, 3>, pad: array<f32, 3>, lies: vec4f }
@group(1) @binding(0) var<storage, read> points: array<Point>;
@group(1) @binding(1) var<storage, read_write> answers: array<array<f32, 10>>;
@compute @workgroup_size(64)
fn asked(@builtin(global_invocation_id) id: vec3u) {
  let n = id.x + id.y * 4096u;
  if (n >= arrayLength(&points)) { return; }
  let p = points[n];
  let climate = vec3f(p.climate[0], p.climate[1], p.climate[2]);
  let h = reliefHere(p.q, p.land, p.over, climate, p.px, 3.0 * p.px, p.up, p.lies);
  let v = slopesHere(p.q, p.land, p.over, climate, p.px, 150.0, p.up, p.lies);
  let c = cratersHere(p.q, p.up, p.over, p.px, 7);
  let f = freshHere(p.q, p.up, p.over, p.px);
  let t = sumsHere(climate.x, climate.y);
  answers[n] = array<f32, 10>(h, v.x, v.y, v.z, c, f, t.x, t.y, t.z, t.w);
}
";

const SEA: &str = "
struct Point { q: vec3f, over: f32, up: vec3f, px: f32, land: vec2f, climate: array<f32, 3>, pad: array<f32, 3>, lies: vec4f }
@group(1) @binding(0) var<storage, read> points: array<Point>;
@group(1) @binding(1) var<storage, read_write> answers: array<array<f32, 10>>;
@compute @workgroup_size(64)
fn asked(@builtin(global_invocation_id) id: vec3u) {
  let n = id.x + id.y * 4096u;
  if (n >= arrayLength(&points)) { return; }
  let p = points[n];
  gullyUp_ = p.up;
  uphill_ = p.lies.xyz;
  overBed_ = p.lies.w;
  bedUnder_ = 2000.0 * p.lies.w;
  mapHigh_ = p.over;
  byShore_ = hilled(p.over);
  let whole = reliefAt(p.q, p.land, p.px);
  let is = shored(p.over, midAt(p.up, p.px, p.over), whole_, mean_);
  let told = floorStands(p.up, p.q, p.px, p.over, p.land.x);
  answers[n] = array<f32, 10>(told.x, is, told.y, whole, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
}
";

const FLOOR: &str = "
struct Point { q: vec3f, over: f32, up: vec3f, px: f32, land: vec2f, climate: array<f32, 3>, pad: array<f32, 3>, lies: vec4f }
@group(1) @binding(0) var<storage, read> points: array<Point>;
@group(1) @binding(1) var<storage, read_write> answers: array<array<f32, 10>>;
@compute @workgroup_size(64)
fn asked(@builtin(global_invocation_id) id: vec3u) {
  let n = id.x + id.y * 4096u;
  if (n >= arrayLength(&points)) { return; }
  let p = points[n];
  // (A place of a face, there and back; not on its very edge, which is two faces' at once.)
  let face = i32(n % 6u);
  let st = 0.005 + 0.99 * fract(vec2f(f32(n) * 0.7548777, f32(n) * 0.5698403));
  var on: i32;
  let back = onCube_(offCube_(face, st), &on);
  // (Its map's land so high over the sea, and a crater dug to so deep under the sea; then with no water there, and with a lake's, 20 m over the sea; the first by points 2 km apart, the last again by points 50 m apart.)
  let m = vec4f(p.over, 0.0, 0.0, 0.0);
  answers[n] = array<f32, 10>(back.x - st.x, back.y - st.y, f32(on - face), craterFloor_(p.over, 0.0, p.px, 2000.0, m), craterFloor_(p.over, 0.0, -1.0, 50.0, m),
    craterFloor_(p.over, 20.0, p.px, 50.0, m), craterFloor_(p.over, 0.0, p.px, 50.0, m),
    floorHere_(p.over, 0.0, p.px, 50.0), floorHere_(p.over, 0.0, p.px, 1500.0), floorHere_(p.over, 20.0, p.px, 50.0));
}
";

fn device(backends: wgpu::Backends) -> Option<(wgpu::Device, wgpu::Queue)> {
    let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
    wanted.backends = backends;
    let adapter = pollster::block_on(
        wgpu::Instance::new(wanted).request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() }),
    )
    .ok()?;
    println!("{} by {:?}", adapter.get_info().name, adapter.get_info().backend);
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

/// What `asked` answers of each point, by the blocks its text reads: each its place in the first group and what it holds.
fn asked(device: &wgpu::Device, queue: &wgpu::Queue, text: &str, blocks: &[(u32, &[u8])], points: &[Point]) -> Vec<Answers> {
    let buffer = |data: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: data, usage });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("the rules"), source: wgpu::ShaderSource::Wgsl(text.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("asked"),
        compilation_options: Default::default(),
        cache: None,
    });
    let uniform = wgpu::BufferUsages::UNIFORM;
    let given: Vec<_> = blocks.iter().map(|(at, data)| (*at, buffer(data, uniform))).collect();
    let size = (points.len() * size_of::<Answers>()) as u64;
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let list = [(0, buffer(bytemuck::cast_slice(points), wgpu::BufferUsages::STORAGE)), (1, out.clone())];
    let group = |n: u32, given: &[(u32, wgpu::Buffer)]| {
        let entries: Vec<_> = given.iter().map(|(b, g)| wgpu::BindGroupEntry { binding: *b, resource: g.as_entire_binding() }).collect();
        device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(n), entries: &entries })
    };
    let groups = [group(0, &given), group(1, &list)];
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &groups[0], &[]);
        pass.set_bind_group(1, &groups[1], &[]);
        pass.dispatch_workgroups(64, (points.len() as u32).div_ceil(4096), 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let data = back.slice(..).get_mapped_range().expect("read");
    data.chunks_exact(size_of::<Answers>()).map(bytemuck::pod_read_unaligned).collect()
}

#[test]
fn the_card_answers_as_the_processor() {
    let library = Library::read(&[std::path::Path::new("rules")]).expect("the rules");
    let text =
        |swaps: &[(String, String)]| library.joined_with("land", &["reliefHere", "slopesHere", "cratersHere", "freshHere", "sumsHere"], true, swaps).expect("joined").text + ENTRY;
    // (By the sums written out in the rules, and by the card's own, which it draws with: shaders/programs.txt.)
    let sums = [("our sums", text(&[])), ("its own", text(&[("sums".into(), "sums_card".into())]))];
    let mut cards = 0;
    for backend in [wgpu::Backends::VULKAN, wgpu::Backends::DX12] {
        let Some((device, queue)) = device(backend) else { continue };
        cards += 1;
        // (A living world with its mountains' ranges too, 9b, i: today's blocks have none.)
        for (kind, (by, text)) in ["living", "living with its ranges", "airless"].iter().flat_map(|k| sums.iter().map(move |s| (*k, s))) {
            let (mut world, lattices) = given(kind.split(' ').next().unwrap_or(kind));
            if kind.contains("ranges") {
                world.ranges_ = world::numbers::RANGES as f32;
                world.gullies_ = 1.0;
                world.spurs_ = world::numbers::SPURS as f32;
            }
            let mut all = points(&world, POINTS);
            all.iter_mut().for_each(|p| p.px = PX);
            let card = asked(&device, &queue, text, &[(1, bytemuck::bytes_of(&world)), (5, bytemuck::bytes_of(&lattices)), (10, &library.tables.bytes)], &all);
            let (mut most, mut sum, mut over) = ([0f32; 10], [0f64; 10], [0usize; 10]);
            // (The card's own sums are held to ten times less, its angles to a hundred; what the rules make of them, to the same.)
            // (Its gullies' and its ledges' slopes, some of them cliffs that begin within a metre of height, to five times as far.)
            let sharp = |k: usize| if kind.contains("ranges") && (1..4).contains(&k) { 5.0 } else { 1.0 };
            // (Their land with its spurs some three times as steep: its height and its slopes twice as far, the same millimetre aside being more of them.)
            let steep = |k: usize| if kind.contains("ranges") && k < 4 { 2.0 } else { 1.0 };
            let looser = |k: usize| sharp(k) * steep(k) * if *by == "our sums" { 1.0 } else { [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 10.0, 10.0, 10.0, 100.0][k] };
            for (p, c) in all.iter().zip(&card) {
                let o = one(&world, &lattices, p, PX);
                for k in 0..10 {
                    let d = (o[k] - c[k]).abs() / if k == 6 { o[k].max(1.0) } else { 1.0 };
                    most[k] = most[k].max(d);
                    // (Those too far apart are counted, not averaged: where one layer of rock meets the next the slope changes at once, by up to three
                    // fifths of itself, its height running on (ledges.wgsl), and a point within a millimetre of there may lie on either.)
                    let near = d <= APART[k].1 * looser(k);
                    sum[k] += if near { f64::from(d) } else { 0.0 };
                    over[k] += usize::from(!near);
                }
            }
            for k in 0..10 {
                let mean = (sum[k] / POINTS as f64) as f32;
                println!("  {kind}, {by}, {}: {mean:.2e} on average, {:.2e} at most; {} over {:.0e}", APART[k].0, most[k], over[k], APART[k].1);
                assert!(mean <= APART[k].2 * looser(k), "{kind}: {}: {mean} on average", APART[k].0);
                assert!(over[k] * 10_000 <= POINTS, "{kind}: {}: {} points too far apart", APART[k].0, over[k]);
            }
        }
    }
    if cards == 0 {
        println!("no card here: nothing compared");
    }
}

/// The sea's floor lies within what is told of it before its relief is worked out (world/rules/openSea.wgsl `floorStands`): by that, deep water has none worked
/// out, nor any far from its ice's edges. In seas of 20 m to 5 km, their floors from flat to all mountains, seen from one's feet to 10 km a pixel.
#[test]
fn the_sea_s_floor_lies_within_what_is_told_of_it_first() {
    let library = Library::read(&["rules", "../draw/shaders"].map(std::path::Path::new)).expect("the rules");
    let swaps = [("sums".into(), "sums_card".into())];
    let text = library.joined_with("openSea", &["floorStands", "reliefAt", "shored", "midAt", "hilled", "gullyUp_", "whole_", "mean_", "uphill_", "overBed_", "bedUnder_", "mapHigh_"], true, &swaps).expect("joined").text + SEA;
    let Some((device, queue)) = device(wgpu::Backends::DX12) else { return println!("no card here: nothing asked") };
    // (The frame's own block, of which the floor reads nothing but noughts.)
    let frame = vec![0u8; 65536];
    // (Its mountains by their own noise, and by their streams, as a world of the game's has them.)
    for ranges in [0.0, world::numbers::RANGES as f32] {
        let (mut world, lattices) = given("living");
        (world.ranges_, world.gullies_, world.spurs_) = (ranges, 1.0, world::numbers::SPURS as f32);
        for px in [0.5f32, 50.0, 1000.0, 10_000.0] {
            let mut all = points(&world, POINTS);
            for (k, p) in all.iter_mut().enumerate() {
                p.px = px;
                p.over = -20.0 - 4980.0 * (k as f32 / POINTS as f32);
            }
            let blocks: [(u32, &[u8]); 4] = [(0, &frame), (1, bytemuck::bytes_of(&world)), (5, bytemuck::bytes_of(&lattices)), (10, &library.tables.bytes)];
            let floors = asked(&device, &queue, &text, &blocks, &all);
            let (mut out, mut most, mut wide) = (0, f32::MIN, 0.0f64);
            for (f, p) in floors.iter().zip(&all) {
                assert!(f[0].is_finite() && f[1].is_finite() && f[2].is_finite());
                let past = (f[0] - f[1]).max(f[1] - f[2]);
                (out, wide) = (out + usize::from(past > 0.0), wide + f64::from(f[2] - f[0]));
                most = if p.over < -1000.0 { most.max(past) } else { most };
            }
            println!("ranges of {ranges} m, a pixel of {px} m: {out} of {POINTS} outside, the nearest of its limits {:.1} m off under 1 km; {:.0} m told apart on average", -most, wide / POINTS as f64);
            assert_eq!(out, 0, "a pixel of {px} m");
        }
    }
}

/// A place of the map's faces, and its floors, by how high its land is and how deep its water (`FLOOR`); none with no card here.
fn floors() -> Vec<(Answers, Point)> {
    let library = Library::read(&["rules", "../draw/shaders"].map(std::path::Path::new)).expect("the rules");
    let swaps = [("sums".into(), "sums_card".into())];
    let text = library.joined_with("openSea", &["craterFloor_", "floorHere_", "onCube_", "offCube_"], true, &swaps).expect("joined").text + FLOOR;
    let Some((device, queue)) = device(wgpu::Backends::DX12) else {
        println!("no card here: nothing asked");
        return Vec::new();
    };
    let mut all = points(&given("living").0, 6000);
    for (k, p) in all.iter_mut().enumerate() {
        (p.over, p.px) = (k as f32 / 10.0 - 100.0, 1.0 + k as f32 / 5.0);
    }
    asked(&device, &queue, &text, &[(0, &vec![0u8; 65536])], &all).into_iter().zip(all).collect()
}

/// A crater dug under the sea's level in land that the map has over it is deep water by its own depth (`craterFloor_`, ticket 191), nothing else moved: not low
/// land by points far apart, nor low land that lies under the sea by its map already, nor where there is no water, nor under a lake of its own height. And a way through a place of the map's faces is that place's (`offCube_`, ticket 142).
#[test]
fn a_crater_under_the_sea_is_as_deep_as_it_was_dug() {
    for (a, p) in floors() {
        assert!(a[0].abs() < 1e-5 && a[1].abs() < 1e-5 && a[2] == 0.0, "a face's place there and back: {a:?}");
        let floor = if p.over <= 40.0 { p.over } else if p.over >= 80.0 { -p.px } else { a[3].clamp(-p.px, p.over) };
        assert!((a[3] - floor).abs() < 0.01 && a[4] == p.over && a[5] == p.over, "land {} m up, water {} m deep: {a:?}", p.over, p.px);
        let near = if p.over <= 0.0 { p.over } else if p.px >= 9.0 && p.over >= 4.0 || p.over >= 80.0 { -p.px } else { a[6].clamp(-p.px, p.over) };
        assert!((a[6] - near).abs() < 0.01, "land {} m up, water {} m deep, from near: {a:?}", p.over, p.px);
    }
}

/// Near the eye the sea's floor is where the land's own points have it (`floorHere_`), but not where it lies deeper than they can tell, 256 m: told as that, the floor of a cold deep sea was some 20 degrees colder than it is, and all the sea round
/// the eye ice (2026-12-30). None of it from 1,500 m off, nor under a lake.
#[test]
fn a_deep_sea_s_floor_is_its_map_s() {
    for (a, p) in floors() {
        let near = if p.px <= 150.0 { -p.px } else if p.px >= 240.0 { p.over } else { a[7].clamp(p.over.min(-p.px), p.over.max(-p.px)) };
        assert!((a[7] - near).abs() < 0.01 && a[8] == p.over && a[9] == p.over, "its map's floor at {} m, its water told {} m deep: {a:?}", p.over, p.px);
    }
}
