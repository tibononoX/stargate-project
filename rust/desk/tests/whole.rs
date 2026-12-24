//! A world drawn whole from its seed, against what today's game made of it on the card (`rust/worlds`, out of git: a-view-of-today.md).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::{Flown, Hands};
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::smooth::Edges;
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
fn the_ground_s_looks_are_all_painted() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let whole = read(&card, scene.painted().expect("painted"), 0);
    // (Each its two faces, its tone and its height: none left flat, by a number no paint goes by, nor two alike, one painted in another's place.)
    let layers: Vec<&[u8]> = whole.chunks(whole.len() / world::moment::LAYERS).collect();
    for (l, layer) in layers.iter().enumerate() {
        let range = |c: usize| layer.chunks_exact(4).fold((255u8, 0u8), |(lo, hi), p| (lo.min(p[c]), hi.max(p[c])));
        let ((dark, light), (low, high)) = (range(0), range(1));
        assert!(light - dark > 2 && high - low > 20, "layer {l}: tones {dark} to {light}, heights {low} to {high}");
        assert!(!layers[..l].contains(layer), "layer {l} is another's");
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
    let from = From { place, wide: Some(eye.wide.into()), hour: number("hour").or(Some(10.0)), now: number("now"), clear: true, gate, today_s_land: true, ..From::default() };
    let size = told["size"].as_array()?.iter().filter_map(Value::as_f64).map(|v| v as u32).collect::<Vec<_>>();
    let which = asked("body").map_or(Some(Which::gate(seed)), |b| Which::named(seed, b))?;
    Some((which, from, std::fs::read(folder.join("picture.rgba")).ok()?, [size[0], size[1]]))
}
fn crowns(name: &str) -> Option<Crowns> {
    let data = std::fs::read(PathBuf::from("../worlds").join(name).join("card/frame.bin")).ok()?;
    base::bytemuck::try_pod_read_unaligned(&data).ok().map(|f| Crowns(Box::new(f)))
}

/// How far two pictures are apart: on average, of 255; the share of their pixels further than so much.
fn apart(ours: &[u8], theirs: &[u8], by: u8) -> (f64, f64) {
    let (mut sum, mut over, pixels) = (0u64, 0usize, theirs.len() / 4);
    for (a, b) in ours.chunks_exact(4).zip(theirs.chunks_exact(4)) {
        let apart = [0, 1, 2].map(|k| a[k].abs_diff(b[k]));
        sum += apart.iter().map(|v| u64::from(*v)).sum::<u64>();
        over += usize::from(apart.iter().any(|v| *v > by));
    }
    (sum as f64 / (3 * pixels) as f64, over as f64 / pixels as f64)
}

/// Within the plan's bounds: 0.2 of 255 on average; today's pictures have four samples a pixel, ours one, so at the land's edges two pixels in a thousand
/// may be over 3 with the edges not smoothed (measured: 0.16 % at most, over a moon), and, smoothed over several frames, which also takes the grain of
/// a pixel's own middle away, 0.35 on average and twelve in a thousand (measured: 0.28 over a moon, 0.9 % a kilometre up). Only the woods' colours
/// from afar are the view's (phase 4). The land alone: today's pictures here are taken without its trees.
#[test]
fn whole_worlds_are_drawn_as_today() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let mut wrong = Vec::new();
    for name in ["1km", "37km", "moon", "space", "night", "cold", "dry", "late", "suns", "dusk"] {
        let Some((which, from, today, size)) = view(name) else { continue };
        let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
        let (mut flown, mut scene) = Flown::new(&card, &pool, which, &from, (size, common::PLAIN), trust).expect("a world");
        flown.bare = true;
        // (Today's look from high up, as its pictures were taken: the game's own since 2026-12-21 is part 11's, `--old-look` the way back.)
        flown.look_from_high(false, &card, &scene);
        flown.over.light.crowns = crowns(name).or_else(|| crowns("1km"));
        flown.settled(&card, &pool, &mut scene).expect("settled");
        for (edges, most, many) in [(Edges::Off, 0.2, 2e-3), (Edges::Frames, 0.35, 12e-3)] {
            scene.smoothing().edges = edges;
            let ours = desk::bench::picture(&card, &mut scene).expect("a picture");
            let (mean, share) = apart(&ours, &today, 3);
            println!("{name}, {edges:?}: {mean:.4} of 255, {:.3} % over 3", 100.0 * share);
            if mean > most || share > many {
                wrong.push((name, edges));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Flying fast and turning, low over hills against the sky: the frame as it is smoothed over those before is the frame drawn alone, but for its edges
/// and a pixel's grain. A past carried to the wrong place, or kept where it should not be, would show as trails. Measured, of 255, over the bare land:
/// 0.9 on average standing still, and the same flying. With its wood under the eye (2026-12-20), whose far trees are dots a pixel or two wide: 2.4
/// standing still (the lone frame's dots are jagged, the smoothed ones not) and 4.4 flying, where the past is read between its points and what is a
/// pixel fine is softened (5.2 before the past was read sharply, `pass/smooth.wgsl` `before_`); the two pictures looked at, no trail in them. With the clean
/// air and haze by place (plan part 11, B2, 2026-12-21) the woods show more of their crowns' edges through it: 2.7 to 3.1 standing still, 4.6 to 5.3
/// flying, of their pixels over 24 2.3 % to 3.4 % and 5.6 % to 7.9 %; the difference looked at, the crowns' edges everywhere alike, no trail.
#[test]
fn a_moving_eye_leaves_no_trail() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 0.0, 300.0, 30.0, 12.0], hour: Some(10.0), now: Some(0.0), clear: true, ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let mut told = Vec::new();
    for (name, hands, turn) in [("still", Hands::default(), 0.0), ("flying", Hands { go: [1.0, 0.0, 0.6], fast: 1.0 }, 6.0)] {
        scene.smoothing().edges = Edges::Frames;
        for _ in 0..40 {
            f.go(&hands, 0.5, 1.0 / 60.0);
            f.at.yaw -= turn * 2.0 * f64::from(f.wide()) / 640.0;
            let mut encoder = card.device.create_command_encoder(&Default::default());
            let there = f.beat(&card, &pool, &mut scene, &mut encoder, 1.0 / 60.0).expect("a beat");
            assert!(there && scene.draw(&card.queue, &mut encoder, None, None));
            card.queue.submit([encoder.finish()]);
            scene.sent(&mut f.over.back);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        }
        let smoothed = desk::bench::seen(&card, &scene).expect("seen");
        scene.smoothing().edges = Edges::Off;
        let alone = desk::bench::picture(&card, &mut scene).expect("a picture");
        let (mean, share) = apart(&smoothed, &alone, 24);
        println!("{name}: {mean:.3} of 255 from the frame alone, {:.3} % of its pixels over 24", 100.0 * share);
        told.push((mean, share));
    }
    let [still, flying] = [told[0], told[1]];
    assert!(still.0 < 3.5 && flying.0 < still.0 + 2.5 && flying.1 < still.1 + 0.05, "{told:?}");
}

/// Walking, the near ground is read from the rings it is kept in, painted a tile at a time as one goes: after a hundred metres of it the picture is the one
/// drawn with every ring painted afresh at that place, but for what the land's own detail was where each tile came in (measured: 0.065 of 255, six pixels
/// in a thousand over 3). A tile left where it should have been painted again, or read from the wrong place, would show.
#[test]
fn the_ground_kept_on_the_way_is_the_ground_painted_afresh() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 20.0, 2.0, 30.0, 8.0], hour: Some(10.0), now: Some(0.0), clear: true, ..From::default() };
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    scene.smoothing().edges = Edges::Off;
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.walk();
    let hands = Hands { go: [0.4, 0.0, 1.0], fast: 5.0 };
    for _ in 0..1200 {
        f.go(&hands, 0.0, 1.0 / 60.0);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let there = f.beat(&card, &pool, &mut scene, &mut encoder, 1.0 / 60.0).expect("a beat");
        assert!(there && scene.draw(&card.queue, &mut encoder, None, None));
        card.queue.submit([encoder.finish()]);
        scene.sent(&mut f.over.back);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
    }
    f.settled(&card, &pool, &mut scene).expect("settled");
    let walked = desk::bench::picture(&card, &mut scene).expect("a picture");
    scene.ground_anew();
    f.settled(&card, &pool, &mut scene).expect("settled");
    let afresh = desk::bench::picture(&card, &mut scene).expect("a picture");
    let (mean, share) = apart(&walked, &afresh, 3);
    println!("{mean:.4} of 255 from the ground painted afresh, {:.3} % of its pixels over 3", 100.0 * share);
    assert!(mean < 0.2 && share < 0.02, "{mean} of 255, {share} over 3");
}

/// On foot over a world's land for a minute: always as high over the ground, never a jump; then the star map raised over him, and shut.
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
    // (A minute at a sprint, 6.2 m/s on the level, less what stops him on the way.)
    assert!((300.0..375.0).contains(&gone) && most < 0.15, "{gone} m, {most} m");
    // (The star map raised on foot, and shut: it stopped the game, 2026-12-24, the ground asked for twice at once.)
    f.walking.map = Some(900.0);
    for _ in 0..120 {
        f.go(&Hands::default(), 0.0, 1.0 / 60.0);
    }
    assert!(f.walking.map_eye.is_some_and(|(e, under, _)| e.at[1] > under + 100.0), "the map's view is over the ground");
    f.walking.map = None;
    for _ in 0..240 {
        f.go(&Hands::default(), 0.0, 1.0 / 60.0);
    }
    assert!(f.walking.map_eye.is_none(), "shut, his own eyes again");
}

/// What is asked, kept beat by beat and played again from the same place, ends at the same place to the bit: a minute on foot among the rocks,
/// turning, jumping and sprinting, then a flight up and away.
#[test]
fn a_recorded_walk_and_flight_end_at_the_same_place() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let begun = |card: &desk::card::Card| {
        let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
        let (mut f, mut scene) = Flown::new(card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
        f.settled(card, &pool, &mut scene).expect("settled");
        f
    };
    let mut f = begun(&card);
    f.keep();
    f.walk();
    for k in 0..3600u32 {
        if k == 2700 {
            f.walk();
        }
        f.at.yaw += 0.004 * f64::from(k % 500) / 500.0;
        let hands = Hands { go: [if k % 700 < 100 { 0.6 } else { 0.0 }, if k % 240 < 3 || k > 2700 { 1.0 } else { 0.0 }, 1.0], fast: if k % 900 < 300 { 5.0 } else { 1.0 } };
        f.go(&hands, 0.5, 1.0 / 60.0);
    }
    let (kept, first) = (f.kept(), f.at);
    assert_eq!(kept.len(), 7200 * sim::beat::BYTES, "two beats a frame, kept");
    let mut again = begun(&card);
    again.play(&kept);
    println!("{:.1} m up at its end, {:.0} m from the gate", first.y, again.over.radius() * (1.0 - first.up[1] * first.up[1]).max(0.0).sqrt());
    assert_eq!((again.at.up.map(f64::to_bits), again.at.y.to_bits()), (first.up.map(f64::to_bits), first.y.to_bits()), "played again, it ends elsewhere");
    assert!(first.y > 20.0, "it flew up");
}
