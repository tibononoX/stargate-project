//! The jumper's windshield, in clear weather (the owner, 2026-12-22: "The view of outside should be identical to external view, the hud is just
//! drawn on top of the glass"): from its pilot's seat, flying, the land and the sky through it as they are without it; from outside, hovering, its
//! glass seen. What lies on that of the places it stood in shows from the seat too, but never bothers. Each picture written for the eye (`out/windshield-*.rgba`, its rows from the top, four bytes a pixel, 1584 by 861).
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
use sim::beat::{Asked, MODE, ENGINE, VIEW};
use sim::craft::{Craft, ShipId};
use world::worlds::Which;

const SIZE: [u32; 2] = [1584, 861];

/// A few frames drawn as the window would, its glass left out of each or not, the last read and written there.
fn pictured(card: &Card, pool: &Pool, (f, s): (&mut Flown, &mut Scene), name: &str, glass: bool) -> Vec<u8> {
    for _ in 0..8 {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        if f.beat(card, pool, s, &mut encoder, 1.0 / 60.0).expect("a beat") {
            if !glass {
                s.ship_left("shipGlass");
            }
            s.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.submit([encoder.finish()]);
        s.sent(&mut f.over.back);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
    }
    let picture = draw::pictures::read(&card.device, &card.queue, s.picture()).expect("read");
    let row = SIZE[0] as usize * 4;
    let shown: Vec<u8> = picture.chunks_exact(row).rev().flatten().copied().collect();
    std::fs::create_dir_all("../out").ok();
    std::fs::write(format!("../out/windshield-{name}.rgba"), &shown).expect("written");
    shown
}

/// Its mean colour within [x0, x1) x [y0, y1), of 255.
fn mean(p: &[u8], [x0, x1, y0, y1]: [usize; 4]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for y in y0..y1 {
        for x in x0..x1 {
            for (c, s) in sum.iter_mut().enumerate() {
                *s += f64::from(p[(y * SIZE[0] as usize + x) * 4 + c]);
            }
        }
    }
    sum.map(|s| s / ((x1 - x0) * (y1 - y0)) as f64)
}

#[test]
fn through_the_windshield_the_land_is_as_outside() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), clear: true, ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut s) = Flown::new(&card, &pool, Which::gate(3000), &from, (SIZE, common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut s).expect("settled");
    let sat = Asked { walks: true, ..Asked::default() };
    f.step(&sat);
    f.sit();
    f.step(&Asked { does: ENGINE, ..sat });
    for _ in 0..400 {
        f.step(&Asked { fly: [0.0, 0.0, 0.6, 0.0, 0.0, 0.0], ..sat });
    }
    // (Hovering, seen from outside, from in front of it: its glass drawn, over what is behind it.)
    f.step(&Asked { does: VIEW, ..sat });
    let ahead = Asked { head: [std::f64::consts::PI, 0.0], ..sat };
    for _ in 0..240 {
        f.step(&ahead);
    }
    f.settled(&card, &pool, &mut s).expect("settled round it");
    let [with, without] = [true, false].map(|glass| pictured(&card, &pool, (&mut f, &mut s), if glass { "outside" } else { "outside-bare" }, glass));
    let seen = with.chunks_exact(4).zip(without.chunks_exact(4)).filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 24)).count();
    println!("from outside, its glass seen at {seen} pixels");
    assert!(seen > 2000, "its glass seen from outside: {seen} pixels");
    f.step(&Asked { does: VIEW, ..sat });
    // (Flying, from its pilot's seat.)
    for k in 0..900 {
        f.step(&Asked { fly: [0.0, 0.0, 1.0, 0.0, 0.0, 0.0], does: if k == 600 { MODE } else { 0 }, throttle: 0.5, ..sat });
    }
    // (Its nose held up a while, then level: a hand on its stick.)
    for k in 0..2400 {
        let nose = sim::views::ways_in(f.ship.as_ref().unwrap().flying.ship.q)[2];
        let held = if k < 1200 { 0.2 } else { 0.0 };
        f.step(&Asked { fly: [0.0, 0.0, 0.0, 0.0, (-4.0 * (nose[1] - held)).clamp(-1.0, 1.0), 0.0], throttle: 0.5, ..sat });
    }
    assert!(f.ship.as_ref().unwrap().flying.ship.flies, "in flight mode");
    println!("flying {:.0} m up", f.ship.as_ref().unwrap().high.unwrap_or(f64::NAN));
    if let Err(e) = f.settled(&card, &pool, &mut s) {
        println!("flying: {e}");
    }
    let id = ShipId::own(3000, Craft::Jumper);
    let bears = |f: &mut Flown, k: usize, old: usize| {
        let (lain, aged) = (world::moment::ship_worn::SHOWN[k].1, world::moment::ship_aged::AGES[old].1);
        f.fleet.wears(id, desk::ships_worn::Bears { lain, podded: Default::default(), aged, seen: desk::clocked::now_ms() });
    };
    bears(&mut f, 0, 0);
    let [with, without] = [true, false].map(|glass| pictured(&card, &pool, (&mut f, &mut s), if glass { "flight" } else { "flight-bare" }, glass));
    // (The windshield's land, and its sky: as without its glass, but for the land gone by between.)
    for (part, at) in [("land", [600, 1500, 470, 620]), ("sky", [600, 1500, 100, 380])] {
        let (a, b) = (mean(&with, at), mean(&without, at));
        println!("through the windshield, its {part}: {a:.1?} with its glass, {b:.1?} without");
        assert!((0..3).all(|c| (a[c] - b[c]).abs() < 2.0), "its {part} through the windshield as without its glass: {a:.1?}, {b:.1?}");
    }
    // (All it can bear on it, on glass as old as can be: seen at its rim, the middle of the view hardly changed.)
    for (k, name) in [(1, "sand"), (3, "moss"), (4, "ice")] {
        bears(&mut f, k, 3);
        let marked = pictured(&card, &pool, (&mut f, &mut s), name, true);
        let seen = marked.chunks_exact(4).zip(with.chunks_exact(4)).filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 16)).count();
        let middle = [700, 1000, 250, 550];
        let (a, b) = (mean(&marked, middle), mean(&with, middle));
        println!("{name} on its windshield: {seen} pixels, its middle {a:.1?} where {b:.1?}");
        // (A thin veil over all of it: "The whole windshield needs some faint layer of dirt".)
        let veiled = (250..550).flat_map(|y| (700..1000).map(move |x| (y * SIZE[0] as usize + x) * 4)).filter(|i| (0..3).any(|c| marked[i + c].abs_diff(with[i + c]) > 1)).count();
        assert!(veiled > 45_000, "{name} in the middle: {veiled} of 90,000 pixels");
        assert!(seen > 4000, "{name} seen from the seat: {seen} pixels");
        assert!((0..3).all(|c| (a[c] - b[c]).abs() < 26.0), "{name} on it: {a:.1?}, {b:.1?}");
    }
}
