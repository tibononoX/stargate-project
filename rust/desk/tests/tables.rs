//! Direct3D gives a program some 4 090 tables of what its pictures are read and drawn by, 64 to a table, whatever the card's memory: past them, whatever
//! is made is "out of memory", and the game ends (ticket 268). A world and three beside it, each whole, must fit, with room left for a switch.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use world::worlds::Which;

/// How many tables could still be had: by another device of the same card, which is lost by it, and only it.
fn left(card: &desk::card::Card) -> usize {
    let (device, _queue) = pollster::block_on(card.adapter.request_device(&Default::default())).expect("a device");
    let full = Arc::new(AtomicBool::new(false));
    let told = full.clone();
    device.on_uncaptured_error(Arc::new(move |_| told.store(true, Relaxed)));
    let picture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: 4, height: 4, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: common::PLAIN,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut all = Vec::new();
    while all.len() < 600_000 && !full.load(Relaxed) {
        all.push(picture.create_view(&Default::default()));
    }
    all.len() / 64
}

#[test]
fn a_world_leaves_room_for_those_beside_it() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let none = left(&card);
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    let opened = left(&card);
    f.settled(&card, &pool, &mut scene).expect("settled");
    let settled = left(&card);
    println!("of {none} tables, a world takes {} as it is opened, {} once all of it is in", none - opened, none - settled);
    // (Its own, three worlds beside it as whole, and the one a switch makes ready: five.)
    assert!(5 * (none - settled) < none, "no room for five");
}
