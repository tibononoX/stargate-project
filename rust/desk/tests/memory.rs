#![allow(unsafe_code)]
mod common;
#[path = "common/told.rs"]
mod told;

use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

use base::jobs::{Need, Pool};
use common::{card, scene};
use desk::flown::{Flown, Hands};
use desk::start::From;
use draw::times::Times;
use packet::Packet;
use told::{ASKED, HELD, ON, OURS};
use world::worlds::{Eye, Worlds};

/// Once loaded, a frame asks for no memory: not where it looks, not where it draws. What wgpu asks for as it is spoken to is counted, and told.
#[test]
fn a_frame_asks_for_no_memory() {
    let pool = Pool::new(8);
    for card in [true, false].into_iter().filter_map(card) {
        let mut s = scene(&card, &pool);
        let mut times = Times::new(&card.device, &card.queue);
        let mut eye = s.first_eye();
        let mut asked = Vec::new();
        for k in 0..20 {
            draw::eye::go(&mut eye, 1.0, 0.5, 1.0);
            ON.set(k >= 15);
            s.look(&card.queue, &Packet { eye });
            let mut encoder = card.device.create_command_encoder(&Default::default());
            s.draw(&card.queue, &mut encoder, None, times.as_mut());
            card.queue.submit([encoder.finish()]);
            times.as_mut().map(Times::sent);
            ON.set(false);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            asked.push(ASKED.replace(0));
        }
        println!("{}: wgpu asked {:?} times in the last five frames", card.name, &asked[15..]);
        assert_eq!(OURS.get(), 0, "a frame of ours asks for memory");
    }
}

/// Two worlds there, one flown over low: a beat asks for no memory, though squares are wanted, made and let go. How much each world holds is told.
#[test]
fn a_beat_of_worlds_asks_for_no_memory() {
    let pool = Pool::new(4);
    let mut worlds = Worlds::new(4, 64, 4);
    let mut was = HELD.load(Relaxed);
    let ids = [3000, 114].map(|seed| {
        let id = worlds.ask(world::worlds::Which::gate(seed), Need::Ahead, &pool).expect("room for it");
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(2));
        }
        let now = HELD.load(Relaxed);
        println!("seed {seed}: {:.1} MB", (now - was) as f64 / 1e6);
        was = now;
        id
    });
    let mut gone = 0;
    for k in 0..1500 {
        let a = f64::from(k) * 0.002;
        // (Its rooms first filled, and its first squares let go.)
        ON.set(k > 750);
        worlds.beat(&[(ids[0], Eye { at: [a.cos(), 0.0, a.sin()], high: 300.0, reach: 0.5 })], &pool);
        ON.set(false);
        std::thread::sleep(Duration::from_millis(2));
        gone = worlds.get(ids[0]).expect("there").squares.told().let_go;
    }
    println!("{gone} squares let go; {} asked in all; {:.1} MB more", ASKED.replace(0), (HELD.load(Relaxed) as f64 - was as f64) / 1e6);
    assert!(gone > 100 && OURS.replace(0) == 0, "a beat of worlds asks for memory");
}

/// A whole world flown over, low and fast, then higher: a beat of it, all it is told and drawn by, asks for no memory once it has had what it needs.
#[test]
fn a_beat_of_a_whole_world_asks_for_no_memory() {
    let pool = Pool::new(6);
    let Some(card) = card(false) else { return };
    let trust = desk::open::trust(&card, Default::default(), &std::path::PathBuf::from("../cache"));
    let from = From { hour: Some(10.0), now: Some(1.797e12), ..From::default() };
    let (mut f, mut s) = Flown::new(&card, &pool, world::worlds::Which::gate(3000), &from, ([640, 360], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut s).expect("settled");
    for k in 0..600 {
        ON.set(k > 200 && k % 13 == 0);
        f.go(&Hands { go: [0.3, if k < 400 { 0.0 } else { 1.0 }, 1.0], fast: 1.0 }, 2.0, 1.0 / 60.0);
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let there = f.beat(&card, &pool, &mut s, &mut encoder, 1.0 / 60.0).expect("a beat");
        if there {
            s.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.submit([encoder.finish()]);
        s.sent(&mut f.over.back);
        ON.set(false);
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        std::thread::sleep(Duration::from_millis(2));
    }
    println!("{:.1} km up at its end; asked {} times, wgpu's included", f.high() / 1000.0, ASKED.replace(0));
    assert_eq!(OURS.replace(0), 0, "a beat of ours asks for memory");
}
