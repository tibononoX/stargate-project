//! A world drawn whole from its seed, against what today's game made of it on the card (`rust/worlds`, out of git: a-view-of-today.md).
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::{Flown, From};
use desk::open;
use desk::told::By;
use world::worlds::Which;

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
