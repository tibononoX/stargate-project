//! The jumper's HUD in the program (rust/docs/systems/the-jumpers-hud.md): sat in, powered, it shows on the glass in each of its modes; none with its
//! power off. Each mode's picture written for the eye (`out/hud-*.rgba`, its rows from the top, four bytes a pixel, 1584 by 861 as the second round's).
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::card::Card;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use sim::beat::{Asked, MODE, POWER};
use world::worlds::Which;

const SIZE: [u32; 2] = [1584, 861];

/// A few frames drawn as the window would, the last read and written there.
fn pictured(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), name: &str) -> usize {
    // (From high up some of its land may still be waited for: drawn as it is.)
    if let Err(e) = f.settled(card, pool, s) {
        println!("{name}: {e}");
    }
    for _ in 0..12 {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        if f.beat(card, pool, s, &mut encoder, 1.0 / 60.0).expect("a beat") {
            s.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.submit([encoder.finish()]);
        s.sent(&mut f.over.back);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
    }
    let picture = draw::pictures::read(&card.device, &card.queue, s.picture()).expect("read");
    // (Its rows from the top, as shown.)
    let row = SIZE[0] as usize * 4;
    let shown: Vec<u8> = picture.chunks_exact(row).rev().flatten().copied().collect();
    std::fs::create_dir_all("../out").ok();
    std::fs::write(format!("../out/hud-{name}.rgba"), &shown).expect("written");
    f.hud_marks()
}

/// Sat in its pilot's seat: powered and lifted, in hover; in flight mode, climbing ahead; nose up into space: the HUD is laid in each, more than its
/// rail alone; its power off, none.
#[test]
fn it_shows_from_the_pilot_s_seat_in_each_mode() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut s) = Flown::new(&card, &pool, Which::gate(3000), &from, (SIZE, common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut s).expect("settled");
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: POWER, ..sat });
    for _ in 0..400 {
        f.step(&Asked { fly: [0.0, 0.0, 0.6, 0.0, 0.0, 0.0], ..sat });
    }
    let hover = pictured(&card, &pool, (&mut f, &mut s), "hover");
    for k in 0..600 {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 300 { MODE } else { 0 }, throttle: 0.5, ..sat });
    }
    // (Its nose held up a while, then level: a hand on its stick.)
    for k in 0..2400 {
        let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2];
        let held = if k < 1200 { 0.2 } else { 0.0 };
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, (-4.0 * (nose[1] - held)).clamp(-1.0, 1.0), 0.0], throttle: 0.5, ..sat });
    }
    let b = f.ship.as_ref().unwrap().flying.ship;
    assert!(b.flies, "in flight mode");
    let flight = pictured(&card, &pool, (&mut f, &mut s), "flight");
    let mut k = 0;
    while k < 30_000 && f.ship.as_ref().unwrap().flying.space.is_none() {
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, if k < 700 { 1.0 } else { 0.0 }, 0.0], throttle: 1.0, ..sat });
        k += 1;
    }
    for _ in 0..240 {
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, -0.6, 0.0], throttle: 0.2, ..sat });
    }
    let space = pictured(&card, &pool, (&mut f, &mut s), "space");
    println!("marks laid: hover {hover}, flight {flight}, space {space} (space mode after {k} beats)");
    assert!(hover > 100 && flight > 100 && space > 100, "laid: {hover} {flight} {space}");
    f.step(&Asked { does: POWER, ..sat });
    for _ in 0..600 {
        f.step(&sat);
    }
    let off = pictured(&card, &pool, (&mut f, &mut s), "off");
    assert_eq!(off, 0, "its power off, nothing of it");
}
