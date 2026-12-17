#![allow(unsafe_code)]
mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::backtrace::Backtrace;
use std::cell::Cell;

use base::jobs::Pool;
use common::{card, scene};
use draw::times::Times;
use packet::Packet;

/// The computer's memory, each time it is asked for told: who asked, while a frame runs.
struct Told;
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
    static OURS: Cell<usize> = const { Cell::new(0) };
}

/// Ours, if a function of ours is the first after the standard library's own. (`Times::sent` gives wgpu what it is to call once the times are there, which it
/// takes in a box: its own way, and the profiler's alone.)
fn ours(trace: &str) -> bool {
    let calls = trace.lines().filter_map(|l| l.trim().split_once(": ").map(|(_, f)| f));
    let first =
        calls.skip_while(|f| !f.contains("Told")).find(|f| ["draw::", "base::", "desk::", "packet::", "wgpu", "naga"].iter().any(|c| f.trim_start_matches('<').starts_with(c)));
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
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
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
