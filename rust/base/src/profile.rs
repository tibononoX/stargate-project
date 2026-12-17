#![allow(unsafe_code)]

use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering::Relaxed};

/// What took time, where, from when, ns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub name: &'static str,
    pub lane: Lane,
    pub from: u64,
    pub took: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Frame,
    Job,
    Card,
}

#[derive(Default)]
struct Entry {
    /// One word, so that it is read whole or not at all.
    name: AtomicPtr<&'static str>,
    lane: AtomicUsize,
    from: AtomicU64,
    took: AtomicU64,
}

/// The last so many things that took time, always kept, told when a frame is late. Off, it costs a look at one flag.
pub struct Profiler {
    on: AtomicBool,
    clock: fn() -> u64,
    ring: Box<[Entry]>,
    at: AtomicUsize,
}

pub struct Open<'a> {
    of: &'a Profiler,
    name: &'static &'static str,
    lane: Lane,
    from: u64,
}
impl Drop for Open<'_> {
    fn drop(&mut self) {
        if self.from > 0 {
            self.of.note(self.name, self.lane, self.from, (self.of.clock)().saturating_sub(self.from));
        }
    }
}

const LANES: [Lane; 3] = [Lane::Frame, Lane::Job, Lane::Card];

impl Profiler {
    /// `clock`: ns, never 0.
    pub fn new(room: usize, clock: fn() -> u64) -> Profiler {
        Profiler { on: AtomicBool::new(true), clock, ring: (0..room).map(|_| Entry::default()).collect(), at: AtomicUsize::new(0) }
    }
    pub fn turn(&self, on: bool) {
        self.on.store(on, Relaxed);
    }
    pub fn now(&self) -> u64 {
        (self.clock)()
    }
    pub fn span(&self, lane: Lane, name: &'static &'static str) -> Open<'_> {
        Open { of: self, name, lane, from: if self.on.load(Relaxed) { (self.clock)() } else { 0 } }
    }
    pub fn note(&self, name: &'static &'static str, lane: Lane, from: u64, took: u64) {
        let e = &self.ring[self.at.fetch_add(1, Relaxed) % self.ring.len()];
        e.name.store(core::ptr::from_ref(name).cast_mut(), Relaxed);
        e.lane.store(lane as usize, Relaxed);
        e.from.store(from, Relaxed);
        e.took.store(took, Relaxed);
    }

    /// What began since then, in its order.
    pub fn since(&self, from: u64) -> Vec<Span> {
        let of = |e: &Entry| {
            let at = e.name.load(Relaxed);
            if at.is_null() {
                return None;
            }
            // SAFETY: only ever set from a `&'static`.
            let name: &'static str = unsafe { *at };
            let lane = LANES[e.lane.load(Relaxed)];
            Some(Span { name, lane, from: e.from.load(Relaxed), took: e.took.load(Relaxed) })
        };
        let mut all: Vec<Span> = self.ring.iter().filter_map(of).filter(|s| s.from >= from).collect();
        all.sort_by_key(|s| s.from);
        all
    }

    /// A late frame told: what ran in it, the longest first.
    pub fn told(&self, from: u64) -> String {
        let mut all = self.since(from);
        all.sort_by_key(|s| core::cmp::Reverse(s.took));
        let mut s = String::new();
        for p in all.iter().take(40) {
            writeln!(s, "{:>8.3} ms {:?} {} at {:.3}", p.took as f64 / 1e6, p.lane, p.name, (p.from - from) as f64 / 1e6).ok();
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
    }

    #[test]
    fn the_last_things_are_kept_and_off_costs_nothing() {
        let p = Profiler::new(4, clock);
        let from = p.now();
        for name in [&"a", &"b", &"c", &"d", &"e"] {
            drop(p.span(Lane::Frame, name));
        }
        p.note(&"card", Lane::Card, p.now(), 5_000_000);
        let names: Vec<_> = p.since(from).iter().map(|s| s.name).collect();
        assert_eq!(names.len(), 4);
        assert!(!names.contains(&"a") && p.told(from).starts_with("   5.000 ms Card card"));
        p.turn(false);
        drop(p.span(Lane::Frame, &"f"));
        assert!(p.since(from).iter().all(|s| s.name != "f"));
    }
}
