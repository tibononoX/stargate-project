//! The world one is on, its ground from afar baked on a cube once it is drawn whole, and laid on its ball in the star map as today's (`u_cubed`).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::worlds::Which;

/// Its ground from afar, baked on a cube for the star map once the world is drawn whole: its land's colours, its seas, never black nor all one.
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
    desk::whereabouts::here_of(&mut here, &mut None, &flown, (false, SIZE));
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
            mapper.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, map, scene.globe());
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
    mapper.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, &map, None);
    card.queue.submit([encoder.finish()]);
    let pixels = draw::pictures::read_layer(&card.device, &card.queue, &texture, 0).expect("read");
    let _ = std::fs::write("../out/earth-sol.rgba", &pixels);
    // (Its seas, bluer than anything else; its land, greener than blue.)
    let lit = pixels.chunks_exact(4).filter(|p| p[..3].iter().map(|c| u32::from(*c)).sum::<u32>() > 60);
    let (sea, land) = lit.map(|p| p[..3].iter().map(|c| i32::from(*c)).collect::<Vec<_>>()).fold((0, 0), |(s, l), p| (s + usize::from(p[2] > p[0] + 30 && p[2] > p[1]), l + usize::from(p[1] > p[2] + 10 && p[1] >= p[0])));
    println!("{sea} px of sea, {land} of land");
    assert!(sea > 2000 && land > 1000, "{sea} {land}");
}
