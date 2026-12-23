//! The world one is on, its ground from afar baked on a cube once it is drawn whole, and laid on its ball in the star map as today's (`u_cubed`).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::worlds::Which;

/// Its ground from afar, baked on a cube for the star map once the world is drawn whole: its land's colours, its seas, never black nor all one. Its
/// coasts, lakes and lines crisp, as today's surface.ts bakes them, yet never stairs (9b, h; `world/rules/fromHigh.wgsl` `bakeWide_`): of its
/// neighbouring texels, more than 20,000 pairs a colour apart by over 48 of 255 (17,167 before, 22,259 after, 2026-12-22), and of them no more
/// than 40 in 1,000 a hard step, a texel each side within 6 of its own neighbour (37 before, 33 after).
#[test]
fn the_ground_from_afar_is_baked() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    assert!(scene.globe().is_some(), "baked");
    let faces = scene.globe_read(&card.device, &card.queue).expect("read");
    let _ = std::fs::write("../out/globe-3000.rgba", &faces);
    let points = faces.chunks_exact(4).count() as f64;
    let mean: [f64; 3] = core::array::from_fn(|k| faces.chunks_exact(4).map(|p| f64::from(p[k])).sum::<f64>() / points);
    let apart = faces.chunks_exact(4).map(|p| (0..3).map(|k| (f64::from(p[k]) - mean[k]).powi(2)).sum::<f64>()).sum::<f64>() / points;
    println!("its mean colour {mean:.1?}, {:.1} apart", apart.sqrt());
    assert!(mean.iter().sum::<f64>() > 60.0 && apart.sqrt() > 10.0, "{mean:?}, {apart}");
    let (sharp, steps) = steps_of(&faces, 512);
    println!("{sharp} pairs of texels over 48 of 255 apart, {steps} of them hard steps ({:.0} in 1,000)", 1000.0 * steps as f64 / sharp.max(1) as f64);
    assert!(sharp > 20_000 && steps * 1000 <= 40 * sharp, "{sharp} {steps}");
}

/// Of the faces' neighbouring texels (`side` a face, one under the other), how many pairs are over 48 of 255 apart in a colour, and how many of
/// those are a hard step: the texel before and the one after each within 6 of its own.
fn steps_of(faces: &[u8], side: usize) -> (usize, usize) {
    let at = |x: usize, y: usize| &faces[4 * (y * side + x)..4 * (y * side + x) + 3];
    let apart = |a: &[u8], b: &[u8]| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0);
    let (mut sharp, mut steps) = (0, 0);
    let rows = faces.len() / 4 / side;
    for y in 0..rows {
        for x in 0..side {
            for (dx, dy) in [(1, 0), (0, 1)] {
                // (Never across a face's edge, nor from a texel at one.)
                let (x0, y0, x2, y2, x3, y3) = (x.wrapping_sub(dx), y.wrapping_sub(dy), x + dx, y + dy, x + 2 * dx, y + 2 * dy);
                if x0 >= side || y0 >= rows || x3 >= side || y3 >= rows || y0 / side != y3 / side {
                    continue;
                }
                if apart(at(x, y), at(x2, y2)) > 48 {
                    sharp += 1;
                    steps += usize::from(apart(at(x0, y0), at(x, y)) <= 6 && apart(at(x2, y2), at(x3, y3)) <= 6);
                }
            }
        }
    }
    (sharp, steps)
}

/// From far off, where the planet is small, its night side stays dark past its day's edge: world 3000 from 200,000 km straight down at 4 h, a
/// crescent lit. The far air's picture, too coarse for a planet so small, laid its lit air's light over the night side in patches (the owner,
/// 2026-12-21, of the planet seen from its moon: "That shadow doesn't look right"); there each pixel now sums its own way through the air
/// (`world/rules/fromHigh.wgsl` `airToSeen`). Of its disc up to a seventh of its radius from its middle towards the light, past the day's
/// edge, no pixel is lit (the brightest 2 of 255): before, 28 of 644 were, by up to 64. The picture is left in `rust/out/night-3000.rgba` (320 x 180) to be
/// looked at.
#[test]
fn the_night_side_from_afar_stays_dark() {
    const SIZE: [u32; 2] = [320, 180];
    const UP: f64 = 2e8;
    const WIDE: f64 = 0.12;
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { place: [0.0, 0.0, UP, 0.0, 90.0], wide: Some(WIDE), hour: Some(4.0), now: Some(1_765_000_000_000.0), clear: true, ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, (SIZE, common::PLAIN), trust).expect("a world");
    flown.look_from_high(true, &card, &scene);
    flown.settled(&card, &pool, &mut scene).expect("settled");
    // (Drawn once, its edges not smoothed over frames: one frame's picture.)
    let mut encoder = card.device.create_command_encoder(&Default::default());
    assert!(scene.draw(&card.queue, &mut encoder, None, None), "drawn");
    card.queue.submit([encoder.finish()]);
    let pixels = draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read");
    let _ = std::fs::write("../out/night-3000.rgba", &pixels);
    // (Its disc round the window's middle, a little inside its edge; the way to its light on the window by where its light lies.)
    let r = flown.over.radius();
    let whole = (r / ((r + UP).powi(2) - r * r).sqrt()) / WIDE * f64::from(SIZE[0]) / 2.0;
    let disc = 0.95 * whole;
    let on: Vec<([f64; 2], f64)> = pixels
        .chunks_exact(4)
        .enumerate()
        .map(|(k, p)| ([(k % SIZE[0] as usize) as f64 + 0.5 - f64::from(SIZE[0]) / 2.0, (k / SIZE[0] as usize) as f64 + 0.5 - f64::from(SIZE[1]) / 2.0], p[..3].iter().map(|c| f64::from(*c)).sum::<f64>() / 3.0))
        .filter(|([x, y], _)| x * x + y * y < disc * disc)
        .collect();
    let all: f64 = on.iter().map(|(_, l)| l).sum();
    let to = [0, 1].map(|i| on.iter().map(|(p, l)| p[i] * l).sum::<f64>() / all);
    let n = (to[0] * to[0] + to[1] * to[1]).sqrt();
    let night: Vec<f64> = on.iter().filter(|(p, _)| (0.0..1.0 / 7.0).contains(&((p[0] * to[0] + p[1] * to[1]) / n / whole))).map(|(_, l)| *l).collect();
    let lit = night.iter().filter(|l| **l > 16.0).count();
    println!("its disc {:.0} pixels across, {} of them; up to a seventh of its radius towards the light, {lit} of {} lit, the brightest {:.0} of 255", 2.0 * whole, on.len(), night.len(), night.iter().fold(0.0f64, |m, l| m.max(*l)));
    assert!(night.len() > 100 && all > 0.0 && lit == 0, "{lit} of {}", night.len());
}

/// The planet's map of the world one is on lays that ground on its ball (today's `u_cubed`): drawn as the game draws it, over black, its ball is
/// no longer its stand-in's few colours; the picture is left in `rust/out/planet-3000.rgba` (1280 x 720) to be looked at.
#[test]
fn the_planet_s_map_shows_its_ground() {
    const SIZE: [u32; 2] = [1280, 720];
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let mut here = ui::Here::default();
    desk::whereabouts::here_of(&mut here, &mut None, &flown, (None, SIZE));
    let chart = here.map.as_ref().and_then(|m| m.chart.clone()).expect("its chart");
    // (A place where the map puts it on the ball, by its latitude and its longitude east of the gate's (system.rs on_ball, as today's onBall): on the
    // cube, the way its map has it. Its gate, and a place some 30 degrees east of it.)
    let (g, gate) = (chart.ground.expect("its ground's frame told"), chart.gate.expect("its gate"));
    let way = flown.over.place().globe.to_map([0.0, 1.0, 0.0]);
    let (sa, ca) = 0.5f64.sin_cos();
    for p in [way, [way[0] * ca + way[2] * sa, way[1], way[2] * ca - way[0] * sa], [way[0] * ca - way[2] * sa, way[1], way[2] * ca + way[0] * sa]] {
        let [lat, lon] = world::other_world::lat_lon_on_planet(3000, p).map(f64::to_degrees);
        let [lat, lon] = [lat.to_radians(), (lon - gate[1]).to_radians()];
        let s = [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
        let on: [f64; 3] = core::array::from_fn(|r| (0..3).map(|c| g[3 * c + r] * s[c]).sum());
        println!("{:.4?} on the cube, {p:.4?} on the map", on);
        assert!((0..3).all(|k| (on[k] - p[k]).abs() < 1e-3), "{on:?} {p:?}");
    }
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
    let size = wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 };
    let texture = card.device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None });
    let view = texture.create_view(&Default::default());
    let mut mapper = draw::map::Mapper::new(&card.device, format);
    let mut s = ui::Screens::new(Default::default(), true);
    s.show(Some(ui::Shown::Map(ui::MapLevel::Planet)));
    for k in 0..40 {
        let mut input = ui::Input { size: SIZE, time: 0.03 * f64::from(k), ..ui::Input::default() };
        let (shapes, _) = s.frame(&mut input, &here);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops })],
            ..Default::default()
        }));
        if let Some(map) = &shapes.map {
            mapper.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, map, &scene.globe().map(|g| (0, g)).into_iter().collect::<Vec<_>>());
        }
        card.queue.submit([encoder.finish()]);
    }
    let pixels = draw::pictures::read_layer(&card.device, &card.queue, &texture, 0).expect("read");
    let _ = std::fs::write("../out/planet-3000.rgba", &pixels);
    // (Its ball's many colours: how many of 4096 boxes of them its pixels fill, the sky's dark ones left out.)
    let mut boxes = std::collections::HashSet::new();
    for p in pixels.chunks_exact(4).filter(|p| p[..3].iter().map(|c| u32::from(*c)).sum::<u32>() > 90) {
        boxes.insert((p[0] / 16, p[1] / 16, p[2] / 16));
    }
    println!("{} boxes of colours", boxes.len());
    assert!(boxes.len() > 60, "{}", boxes.len());
}

/// Earth seen from elsewhere, the Planet level framed on it: its own land from its picture (draw's map `earth`, today's `u_mapped`), its seas
/// blue and its land green or sandy; the picture is left in `rust/out/earth-sol.rgba` (1280 x 720) to be looked at.
#[test]
fn earth_s_ball_shows_its_own_land() {
    const SIZE: [u32; 2] = [1280, 720];
    let Some(card) = common::card(false) else { return };
    let map = ui::map_framed(ui::EARTH, false, SIZE.map(|v| v as f32), 1.765e12);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
    let size = wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 };
    let texture = card.device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None });
    let view = texture.create_view(&Default::default());
    let mut mapper = draw::map::Mapper::new(&card.device, format);
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops })],
        ..Default::default()
    }));
    mapper.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, &map, &[]);
    card.queue.submit([encoder.finish()]);
    let pixels = draw::pictures::read_layer(&card.device, &card.queue, &texture, 0).expect("read");
    let _ = std::fs::write("../out/earth-sol.rgba", &pixels);
    // (Its seas, bluer than anything else; its land, greener than blue.)
    let lit = pixels.chunks_exact(4).filter(|p| p[..3].iter().map(|c| u32::from(*c)).sum::<u32>() > 60);
    let (sea, land) = lit.map(|p| p[..3].iter().map(|c| i32::from(*c)).collect::<Vec<_>>()).fold((0, 0), |(s, l), p| (s + usize::from(p[2] > p[0] + 30 && p[2] > p[1]), l + usize::from(p[1] > p[2] + 10 && p[1] >= p[0])));
    println!("{sea} px of sea, {land} of land");
    assert!(sea > 2000 && land > 1000, "{sea} {land}");
}

/// The other worlds' grounds, kept on the card for the map and the sky (desk/src/afar.rs): each made and baked by the very program that bakes the world
/// one is on's, so that a world baked from elsewhere is the world as it is once one is on it (World 3000's from its own scene, its finer tiles left
/// out); a neighbour of it its own, not World 3000's. And the sky reads the same (skyward.rs): told what is kept, the neighbour in it has its ground's
/// place among the planets', its turn, and that place holds its kept cube.
#[test]
fn other_worlds_grounds_are_their_own() {
    use desk::afar::SMALL;
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(0.0), ..From::default() };
    let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    flown.settled(&card, &pool, &mut scene).expect("settled");
    let env = rules::environment::seeded_planet(3000);
    let system = rules::system::star_system(&env, 3000);
    let rocky = system.planets.iter().position(|p| !p.gate && matches!(p.kind, rules::system::PlanetKind::Rocky)).expect("a rocky neighbour");
    let next = Which::named(3000, &rocky.to_string()).expect("its world");
    let (own, next) = ((Which::gate(3000), SMALL), (next, SMALL));
    let mut afar = desk::afar::Afar::default();
    let began = std::time::Instant::now();
    while afar.kept.len() < 2 && began.elapsed().as_secs() < 120 {
        afar.beat((&card.device, &card.queue), &pool, &scene, &[next, own], flown.now());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let faces = |t: &wgpu::Texture| (0..6).flat_map(|k| draw::pictures::read_layer(&card.device, &card.queue, t, k).expect("read")).collect::<Vec<u8>>();
    let cube = |w| faces(&afar.of(w).expect("kept").cube);
    let (elsewhere, neighbour) = (cube(own), cube(next));
    let here = faces(&scene.globe_kept(&card.device, &card.queue, SMALL).expect("its own"));
    let apart = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(x, y)| f64::from(x.abs_diff(*y))).sum::<f64>() / a.len() as f64;
    let (same, other) = (apart(&elsewhere, &here), apart(&neighbour, &here));
    println!("World 3000 from elsewhere {same:.2} apart from its own on average, its neighbour {other:.2}, in {:.1} s", began.elapsed().as_secs_f64());
    let _ = std::fs::write("../out/afar-3000.rgba", &neighbour);
    // (Its heights in its alpha, a share of its highest land: many of them, some low, some high.)
    let heights: std::collections::BTreeSet<u8> = neighbour.chunks_exact(4).map(|p| p[3]).collect();
    println!("its heights: {} kinds, {:?} to {:?}", heights.len(), heights.first(), heights.last());
    assert!(heights.len() > 32 && heights.first() < Some(&64), "{heights:?}");
    assert!(same < 4.0 && other > 3.0 * same.max(1.0), "{same} {other}");
    // (The sky told, a moment drawn: the neighbour has its ground's place, its turn, and the place's cube is its own.)
    // (What it reflects on the mean, read back without waiting: as its faces, and what the sky lights it by.)
    while afar.of(next).and_then(|k| k.mean).is_none() && began.elapsed().as_secs() < 130 {
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("polled");
        afar.beat((&card.device, &card.queue), &pool, &scene, &[next, own], flown.now());
    }
    let mean = afar.of(next).and_then(|k| k.mean).expect("its mean");
    let theirs = desk::afar::mean_of(&neighbour, SMALL as usize);
    println!("its mean {mean:.3?}");
    assert!((0..3).all(|c| (mean[c] - theirs[c]).abs() < 1e-9 && mean[c] > 0.0), "{mean:?} {theirs:?}");
    let mut sky = desk::skyward::Skyward::default();
    sky.afar = afar;
    let before = flown.over.light.sky.neighbours.iter().find(|n| n.index == rocky).expect("its neighbour").reflects;
    sky.tell(&mut flown);
    let lit = flown.over.light.sky.neighbours.iter().find(|n| n.index == rocky).expect("its neighbour");
    println!("it reflects {before:.3?} as its seed estimates it, {:.3?} by its ground", lit.reflects);
    assert!(lit.drawn.mean == mean && lit.reflects != before, "{:?}", lit.drawn.mean);
    let mut encoder = card.device.create_command_encoder(&Default::default());
    flown.beat(&card, &pool, &mut scene, &mut encoder, 0.016).expect("a beat");
    let afar = std::mem::take(&mut sky.afar);
    let (places, _) = sky.places(&afar, &flown);
    let held: Vec<(usize, i32)> = places.iter().enumerate().filter_map(|(k, p)| p.map(|p| (k, p.0))).collect();
    let planets = &flown.over.light.hour.planets;
    println!("{} bodies in the sky, grounds in {held:?}", planets.len());
    let it = planets.iter().find(|p| p.index == Some(rocky)).expect("the neighbour in the sky");
    let (slot, turn) = it.ground.expect("its ground told");
    assert!(slot < world::sky::PLANET_SLOTS - 1, "{slot}");
    assert!(((0..4).map(|k| turn[k] * turn[k]).sum::<f64>() - 1.0).abs() < 1e-9, "{turn:?}");
    assert_eq!(held, vec![(slot, afar.of(next).expect("kept").key)]);
    let row = planets.iter().position(|p| p.index == Some(rocky)).expect("its row");
    assert_eq!(flown.moment.airs[row][4].w, slot as f32, "its place told the sky's program");
    assert!(planets[row].mean == mean, "the sky draws it by its ground's mean");
    scene.sky_grounds(&card.device, &mut encoder, &places, None).expect("put");
    card.queue.submit([encoder.finish()]);
}

/// The land straight down from 100 km (world 3000, 22.7 N, 40.9 W), where its pages baked for afar begin to come in at the view's rim: the same whichever
/// tiles of eight pixels its pixels fall in (ticket 87: tiles that read no page beside tiles that did cut the rim into squares, up to 54 of 255 apart).
/// Drawn twice, the second 8 pixels narrower with every way through a pixel the same: each pixel lies 4 further in its tile.
#[test]
fn the_pages_come_in_by_pixels_not_by_tiles() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let picture = |across: u32| {
        let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
        let wide = Some(f64::from(across) / 1280.0);
        let from = From { place: [0.0, 0.0, 100_000.0, 0.0, 90.0], on: Some([22.7, -40.9]), hour: Some(12.0), now: Some(1.765e12), clear: true, wide, ..From::default() };
        let (mut flown, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([across, 720], common::PLAIN), trust).expect("a world");
        flown.look_from_high(true, &card, &scene);
        flown.settled(&card, &pool, &mut scene).expect("settled");
        desk::bench::picture(&card, &mut scene).expect("a picture")
    };
    let (one, other) = (picture(1280), picture(1272));
    let (mut apart, mut most) = (0usize, 0u8);
    for y in 0..720usize {
        for x in 0..1272usize {
            let (a, b) = (4 * (1280 * y + x + 4), 4 * (1272 * y + x));
            let by = (0..3).map(|k| one[a + k].abs_diff(other[b + k])).max().unwrap_or(0);
            (apart, most) = (apart + usize::from(by > 8), most.max(by));
        }
    }
    println!("{apart} pixels over 8 of 255 apart, {most} at the most");
    assert!(apart < 60, "{apart} pixels change with the tile they fall in, by up to {most} of 255");
}
