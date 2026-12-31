//! An eye put somewhere by `--at` stands so high over its own ground, thousands of km from the gate (the owner, 2026-12-22: "You're almost 2km
//! above the ground, prevent that from happening"): its height as it is told, and as the land is drawn under it, read off the frame's depth
//! straight down.
mod common;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use desk::card::Card;
use desk::flown::{Flown, Hands};
use desk::start::From;
use desk::told::By;
use desk::{bench, open};
use draw::scene::Scene;
use world::worlds::Which;

const SIZE: [u32; 2] = [320, 180];

/// How far ahead what is drawn at each pixel of the frame is, m, row by row: its depth there (0.05 over how far ahead: piece.wgsl `placed`), read by
/// a pass of its own; endless where nothing is drawn.
fn ahead(card: &Card, scene: &Scene) -> Vec<f64> {
    let (deep, _) = scene.seen_deep().expect("a frame drawn");
    let d = &card.device;
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("a frame's depth"),
        source: wgpu::ShaderSource::Wgsl(
            "@group(0) @binding(0) var deep: texture_depth_2d;
             @group(0) @binding(1) var<storage, read_write> out: array<f32>;
             @compute @workgroup_size(1) fn main(@builtin(global_invocation_id) at: vec3u) {
               out[at.y * textureDimensions(deep).x + at.x] = textureLoad(deep, vec2i(at.xy), 0);
             }"
            .into(),
        ),
    });
    let pipeline = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
    let size = u64::from(SIZE[0] * SIZE[1] * 4);
    let made = |usage| d.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let (out, back) = (made(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC), made(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST));
    let entries = [wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(deep) }, wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() }];
    let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &entries });
    let mut encoder = d.create_command_encoder(&Default::default());
    {
        let mut p = encoder.begin_compute_pass(&Default::default());
        p.set_pipeline(&pipeline);
        p.set_bind_group(0, &group, &[]);
        p.dispatch_workgroups(SIZE[0], SIZE[1], 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    card.queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    d.poll(wgpu::PollType::wait_indefinitely()).expect("read");
    let data = back.slice(..).get_mapped_range().expect("there");
    data.chunks_exact(4).map(|b| 0.05 / f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))).collect()
}
fn middle(seen: &[f64]) -> f64 {
    seen[((SIZE[1] / 2) * SIZE[0] + SIZE[0] / 2) as usize]
}

fn put(card: &Card, pool: &Pool, seed: u32, on: [f64; 2], high: f64) -> (Flown, Scene) {
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 0.0, high, 0.0, 90.0], on: Some(on), hour: Some(14.0), now: Some(1.766332504044e12), clear: true, ..From::default() };
    let (mut flown, scene) = Flown::new(card, pool, Which::gate(seed), &from, (SIZE, common::PLAIN), trust).expect("a world");
    // (Its land alone: a plant under the eye would be read for it.)
    flown.bare = true;
    (flown, scene)
}
/// A frame drawn, onto no screen: its depths are the last one drawn's.
fn drawn(card: &Card, scene: &mut Scene) {
    let mut encoder = card.device.create_command_encoder(&Default::default());
    assert!(scene.draw(&card.queue, &mut encoder, None, None), "a program is not there");
    card.queue.submit([encoder.finish()]);
}

/// How light what is drawn from so far to so far is, of 255.
fn lightness(card: &Card, scene: &mut Scene, far: &[f64]) -> impl Fn(f64, f64) -> f64 {
    // (The picture's first row is its lowest: `Scene::picture`.)
    let p = bench::picture(card, scene).expect("a picture");
    let of: Vec<(f64, f64)> = far.iter().zip(p.chunks_exact(4)).map(|(d, c)| (*d, (2.0 * f64::from(c[0]) + 5.0 * f64::from(c[1]) + f64::from(c[2])) / 8.0)).collect();
    move |from, to| {
        let of: Vec<f64> = of.iter().filter(|(d, _)| (from..to).contains(d)).map(|(_, l)| *l).collect();
        assert!(of.len() > 200, "{} pixels of its land {from} to {to} m off", of.len());
        of.iter().sum::<f64>() / of.len() as f64
    }
}

/// A moon without air, no tree on it, at its noon from 60 m up: its clock shows the hour asked for (18.72 was shown for 12 on one, its land in the dark:
/// ticket 2), and its land is as light round the eye as farther. (Black within 170 m, all of it in the shade of maps of the sun's never drawn: ticket 1.)
#[test]
fn a_moon_without_air_is_lit_round_the_eye_at_the_hour_asked_for() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let which = Which::named(3000, "planet-3000-3-moon-3").expect("a moon");
    let from = From { place: [0.0, 0.0, 60.0, 0.0, 14.0], hour: Some(12.0), now: Some(1.766332504044e12), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, which, &from, (SIZE, common::PLAIN), trust).expect("a moon");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    drawn(&card, &mut scene);
    let (hour, latitude) = (flown.over.light.hour.heavens.hour, flown.over.place().gate.place.latitude);
    let far = ahead(&card, &scene);
    let light = lightness(&card, &mut scene, &far);
    let (near, farther) = (light(0.0, 140.0), light(220.0, 1500.0));
    println!("{latitude:.1} N, {hour:.2} h: its land {near:.0} of 255 within 140 m, {farther:.0} past 220 m");
    assert!((hour - 12.0).abs() < 0.05, "12 h asked for, {hour:.2} shown");
    assert!(near > 0.5 * farther && farther > 40.0, "its land {near:.0} of 255 near, {farther:.0} farther");
}

/// World 66's desert (its ground far under the gate's) and world 6's sand (far over it), looked at straight down from the height asked, then a
/// little down from there: the eye so high over the land, as it is told and as the land is drawn; and the land near the eye as light as what lies
/// farther. (Black before, both by sums that held near the gate's level alone: the mist's, where there is none, and which tiles are near.)
#[test]
fn an_eye_put_far_off_stands_over_its_own_ground_and_sees_it() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    for (seed, on, high, level) in [(66, [-50.67755, 4.68224], 1.7, -300.0), (6, [27.0619, -91.58568], 5.0, 300.0)] {
        let (mut flown, mut scene) = put(&card, &pool, seed, on, high);
        flown.settled(&card, &pool, &mut scene).expect("settled");
        // (By day there: the hour asked for is its gate's, which may lie half round its world from it.)
        for _ in 0..12 {
            if flown.over.light.hour.sun.at[1] > 0.4 {
                break;
            }
            flown.later(2.0);
            flown.settled(&card, &pool, &mut scene).expect("settled");
        }
        drawn(&card, &mut scene);
        let (told, seen, ground) = (flown.high(), middle(&ahead(&card, &scene)), flown.over.under.high);
        println!("world {seed}: asked {high} m up, told {told:.2}, drawn {seen:.2}, its ground {ground:.0} m over the gate's");
        // (So far at the least: the gates move while the worlds do.)
        assert!(ground / level > 1.0, "world {seed}: too near its gate's level, its ground {ground:.0} m over the gate's");
        assert!((told - high).abs() < 0.1 && (seen - high).abs() < 0.1, "world {seed}: asked {high} m up, told {told}, drawn {seen}");

        flown.at.pitch = 0.14;
        flown.settled(&card, &pool, &mut scene).expect("settled");
        drawn(&card, &mut scene);
        let far = ahead(&card, &scene);
        let light = lightness(&card, &mut scene, &far);
        let (near, farther) = (light(0.0, 60.0), light(130.0, 50_000.0));
        println!("world {seed}: its land {near:.0} of 255 within 60 m, {farther:.0} past 130 m");
        assert!(near > 0.6 * farther && farther > 40.0, "world {seed}: its land {near:.0} of 255 near, {farther:.0} farther");
    }
}

/// As its window runs, a beat a frame, the land coming in meanwhile: it is told so high as it was put from when it has landed on; then the fine land under it is drawn, and stays.
/// (Waited for, two minutes at the most: 4 s were given it, and a computer full of other jobs took 4 to 22, whatever the build, ticket 297.)
#[test]
fn an_eye_put_far_off_lands_as_its_window_runs() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let (mut flown, mut scene) = put(&card, &pool, 66, [-48.39553, -8.22035], 1.7);
    let (from, mut landed, mut looked, mut right) = (Instant::now(), None, Duration::ZERO, None);
    while right.is_none_or(|r: Duration| from.elapsed() < r + Duration::from_secs(1)) {
        assert!(landed.is_some() || from.elapsed() < Duration::from_secs(60), "not landed in a minute");
        assert!(right.is_some() || from.elapsed() < Duration::from_secs(120), "the land under it not right in two minutes");
        flown.go(&Hands::default(), 0.5, 1.0 / 60.0);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        flown.beat(&card, &pool, &mut scene, &mut encoder, 1.0 / 60.0).expect("a beat");
        card.queue.submit([encoder.finish()]);
        flown.sent(&mut scene);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        if landed.is_none() && flown.landed() {
            landed = Some(from.elapsed());
        }
        if landed.is_some() {
            assert!((flown.high() - 1.7).abs() < 0.1, "landed, told {} m up", flown.high());
        }
        if landed.is_some() && right.is_none() && from.elapsed() > looked + Duration::from_millis(500) {
            looked = from.elapsed();
            drawn(&card, &mut scene);
            right = ((middle(&ahead(&card, &scene)) - 1.7).abs() < 0.1).then(|| from.elapsed());
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    drawn(&card, &mut scene);
    let (told, seen) = (flown.high(), middle(&ahead(&card, &scene)));
    let [landed, right] = [landed, right].map(|t| t.expect("landed").as_secs_f64());
    println!("landed after {landed:.1} s, its land right after {right:.1}; 1 s later told {told:.2} m up, drawn {seen:.2}");
    assert!((told - 1.7).abs() < 0.1 && (seen - 1.7).abs() < 0.1, "told {told}, drawn {seen}");
}
