//! A world drawn whole from its seed, against what today's game made of it on the card (`rust/worlds`, out of git: a-view-of-today.md).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::{Flown, Hands};
use desk::open;
use desk::start::From;
use desk::told::By;
use serde_json::Value;
use world::moment::Crowns;
use world::worlds::{Stand, Which};

/// A size of a layered picture, four bytes a point.
fn read(card: &desk::card::Card, t: &wgpu::Texture, size: u32) -> Vec<u8> {
    let (side, layers) = (t.width() >> size, t.depth_or_array_layers());
    let row = (side * 4).next_multiple_of(256);
    let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
    let b = card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * side * layers), usage, mapped_at_creation: false });
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(side) };
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { mip_level: size, ..t.as_image_copy() },
        wgpu::TexelCopyBufferInfo { buffer: &b, layout },
        wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
    );
    card.queue.submit([encoder.finish()]);
    b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    card.device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
    let data = b.slice(..).get_mapped_range().expect("there");
    data.chunks_exact(row as usize).flat_map(|r| &r[..side as usize * 4]).copied().collect()
}

#[test]
fn the_ground_s_textures_are_today_s() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let t = scene.painted().expect("painted");
    for size in 0..10 {
        let Ok(today) = std::fs::read(format!("../worlds/1km/card/u_ground.{size}.bin")) else { return println!("no view is here") };
        let ours = read(&card, t, size);
        assert_eq!(ours.len(), today.len());
        let off = |by: u8| ours.iter().zip(&today).filter(|(a, b)| a.abs_diff(**b) > by).count() as f64 / today.len() as f64;
        println!("size {size}: {:.4} % other, {:.4} % by more than 2", 100.0 * off(0), 100.0 * off(2));
        assert!(off(2) < 1e-3, "size {size}");
    }
}

/// How a view of today's was taken: its world, from where, when; the picture it made.
fn view(name: &str) -> Option<(Which, From, Vec<u8>, [u32; 2])> {
    let folder = PathBuf::from("../worlds").join(name);
    let told: Value = serde_json::from_str(&std::fs::read_to_string(folder.join("frame.json")).ok()?).ok()?;
    let url = told["url"].as_str()?.to_string();
    let asked = |n: &str| url.split(['?', '&']).find_map(|p| p.strip_prefix(n)?.strip_prefix('='));
    let number = |n: &str| asked(n).and_then(|v| v.parse::<f64>().ok());
    let seed = number("seed").unwrap_or(3000.0) as u32;
    let of = |n: &str| -> Option<Vec<f64>> {
        let u = told["draws"].as_array()?.iter().find_map(|d| d["uniforms"].get(n))?;
        u["v"].as_array().map(|v| v.iter().filter_map(Value::as_f64).collect())
    };
    let (see, at) = (of("u_see")?, of("u_eyeAt")?);
    let eye = packet::eye::of(&core::array::from_fn(|k| see[k] as f32));
    let place = [at[0], at[2], at[1], f64::from(eye.yaw).to_degrees(), f64::from(eye.pitch).to_degrees()];
    // (Its gate where today's stood, where today's answers say: ours may be drawn elsewhere, a cell on a hair of a limit judged otherwise.)
    let stood = || -> Option<Stand> {
        let line = std::fs::read_to_string(format!("../answers/places/{seed}.jsonl")).ok()?;
        let place = serde_json::from_str::<Value>(line.lines().next()?).ok()?.get_mut("place")?.take();
        Some(Stand::At(serde_json::from_value(place["up"].clone()).ok()?, place["facing"].as_f64()?))
    };
    let gate = asked("body").map_or_else(|| stood().unwrap_or(Stand::Drawn), |_| Stand::Drawn);
    let from = From { place, wide: Some(eye.wide.into()), hour: number("hour").or(Some(10.0)), now: number("now"), clear: true, gate, ..From::default() };
    let size = told["size"].as_array()?.iter().filter_map(Value::as_f64).map(|v| v as u32).collect::<Vec<_>>();
    let which = asked("body").map_or(Some(Which::gate(seed)), |b| Which::named(seed, b))?;
    Some((which, from, std::fs::read(folder.join("picture.rgba")).ok()?, [size[0], size[1]]))
}
fn crowns(name: &str) -> Option<Crowns> {
    let data = std::fs::read(PathBuf::from("../worlds").join(name).join("card/frame.bin")).ok()?;
    base::bytemuck::try_pod_read_unaligned(&data).ok().map(|f| Crowns(Box::new(f)))
}

/// Within the plan's bounds: 0.2 of 255 on average, 3 for 99.9 % of the pixels. Only the woods' colours from afar are the view's (phase 4).
#[test]
fn whole_worlds_are_drawn_as_today() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let mut wrong = Vec::new();
    for name in ["1km", "37km", "moon", "space", "night", "cold", "dry", "late", "suns", "dusk"] {
        let Some((which, from, today, size)) = view(name) else { continue };
        let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
        let (mut flown, mut scene) = Flown::new(&card, &pool, which, &from, (size, common::PLAIN), trust).expect("a world");
        flown.over.light.crowns = crowns(name).or_else(|| crowns("1km"));
        flown.settled(&card, &pool, &mut scene).expect("settled");
        let ours = desk::bench::picture(&card, &mut scene).expect("a picture");
        let (mut sum, mut over, pixels) = (0u64, 0usize, today.len() / 4);
        for (a, b) in ours.chunks_exact(4).zip(today.chunks_exact(4)) {
            let apart = [0, 1, 2].map(|k| a[k].abs_diff(b[k]));
            sum += apart.iter().map(|v| u64::from(*v)).sum::<u64>();
            over += usize::from(apart.iter().any(|v| *v > 3));
        }
        let (mean, share) = (sum as f64 / (3 * pixels) as f64, over as f64 / pixels as f64);
        println!("{name}: {mean:.4} of 255, {:.3} % over 3", 100.0 * share);
        if mean > 0.2 || share > 1e-3 {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// On foot over a world's land for a minute: always as high over the ground, never a jump.
#[test]
fn one_walks_on_the_ground() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.walk();
    let hands = Hands { go: [0.0, 0.0, 1.0], fast: 5.0 };
    f.go(&hands, 0.0, 1.0 / 60.0);
    let (first, mut most) = (f.at.up, 0f64);
    for _ in 0..3600 {
        let was = f.at.y;
        f.go(&hands, 0.0, 1.0 / 60.0);
        most = most.max((f.at.y - was).abs());
    }
    let gone = f.over.radius() * first.iter().zip(f.at.up).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
    println!("{gone:.0} m gone, {:.1} cm up or down at most in a beat", 100.0 * most);
    assert!((250.0..310.0).contains(&gone) && most < 0.15, "{gone} m, {most} m");
}
