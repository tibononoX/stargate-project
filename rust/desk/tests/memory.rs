#![allow(unsafe_code)]
mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::backtrace::Backtrace;
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

use base::jobs::{Need, Pool};
use common::{card, scene};
use draw::times::Times;
use packet::Packet;
use world::worlds::{Eye, Worlds};

/// The computer's memory, each time it is asked for told: who asked, while a frame runs.
struct Told;
/// Bytes there are in all now.
static HELD: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
    static OURS: Cell<usize> = const { Cell::new(0) };
}

/// Ours, if a function of ours is the first after the standard library's own. (`Times::sent` gives wgpu what it is to call once the times are there, which it
/// takes in a box: its own way, and the profiler's alone.)
fn ours(trace: &str) -> bool {
    let calls = trace.lines().filter_map(|l| l.trim().split_once(": ").map(|(_, f)| f));
    let first = calls
        .skip_while(|f| !f.contains("Told"))
        .find(|f| ["draw::", "base::", "desk::", "packet::", "world::", "wgpu", "naga"].iter().any(|c| f.trim_start_matches('<').starts_with(c)));
    first.is_some_and(|f| !["wgpu", "naga", "Times>::sent"].iter().any(|n| f.contains(n)))
}

// SAFETY: the system's own, counted.
unsafe impl GlobalAlloc for Told {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ON.replace(false) {
            ASKED.set(ASKED.get() + 1);
            let trace = Backtrace::force_capture().to_string();
            if ours(&trace) {
                OURS.set(OURS.get() + 1);
                println!("{trace}");
            }
            ON.set(true);
        }
        HELD.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static MEMORY: Told = Told;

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
            s.draw(&mut encoder, None, times.as_mut());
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
