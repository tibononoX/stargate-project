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

/// The card lost with the ships in the view, by a gate in its jungle: all of it drawn on the next as it was, nothing left from the first.
#[test]
fn a_lost_card_has_all_of_it_again() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let seen = |f: &mut Flown, card: &desk::card::Card, scene: &mut draw::scene::Scene| {
        (0..30).for_each(|_| _ = f.frame(card, &pool, scene, 1.0 / 60.0).expect("a frame"));
        draw::pictures::read(&card.device, &card.queue, scene.picture()).expect("read")
    };
    let was = seen(&mut f, &card, &mut scene);
    let had = left(&card);
    let mut held = desk::memory::Memory::default();
    let name = card.name.clone();
    let mut told = |when: &str| {
        let gb = |v: Option<[u64; 2]>| v.map_or([0.0; 2], |v| v.map(|v| v as f64 / 1e9));
        let h = held.held(&name);
        println!("{when}: {:.2?} GB of the card, {:.2?} of the computer", gb(h.vram), gb(h.ram));
    };
    told("with its card");
    card.lose();
    told("lost");
    // (As the window does: it, and all that was on it, let go of. What they held counts among what the next may have.)
    let size = scene.size();
    drop((scene, card));
    told("its scene let go of");
    let next = common::card(false).expect("the card again");
    let trust = open::trust(&next, By::default(), &PathBuf::from("../cache"));
    let mut scene = f.again(&next, &pool, (size, common::PLAIN), trust).expect("all made again");
    told("another scene made");
    f.settled(&next, &pool, &mut scene).expect("settled");
    let (off, most) = common::lit_off(&was, &seen(&mut f, &next, &mut scene));
    println!("the picture on the next card is {off:.2} of 255 off the one before, {most} at the most");
    assert!(off < 4.0, "not all of it is there again");
    let has = left(&next);
    println!("tables left: {had} before, {has} after");
    assert!(has + 200 > had, "the lost card's are still held");
}
