//! Two ways of hearing one place, mixed in step, one of them let out (docs/systems/the-sound-mixer.md; the Ascended Editor's audio tuner: today's against a
//! proposition). Both go on whichever is heard, so that a swap falls at the same place in time; what comes out is handed back to be measured.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::BLOCK;
use crate::clips::Clips;
use crate::ears::Ears;
use crate::mixer::{HUSHED, Mixer, Order};

/// Orders each way's ring holds.
const ORDERS: usize = 2048;

pub struct Two {
    ways: [(Mixer, rtrb::Consumer<Order>); 2],
    blocks: [Vec<f32>; 2],
    /// Whether the second is the one let out; how much of it is, now.
    second: Arc<AtomicBool>,
    now: f32,
    came: rtrb::Producer<f32>,
}
/// The other end of it, on the side that is no sound thread.
pub struct Ends {
    /// The first way's orders, the second's.
    pub orders: [rtrb::Producer<Order>; 2],
    pub second: Arc<AtomicBool>,
    /// What came out, its channels one after another; what nobody takes in a second is lost.
    pub came: rtrb::Consumer<f32>,
}
impl Two {
    pub fn new(ears: Ears, rate: f32, clips: &Arc<Clips>) -> (Two, Ends) {
        let ([a, b], (out, came)) = ([rtrb::RingBuffer::new(ORDERS), rtrb::RingBuffer::new(ORDERS)], rtrb::RingBuffer::new(rate as usize * ears.channels()));
        let second = Arc::new(AtomicBool::new(false));
        let way = |orders| (Mixer::new(ears, rate, clips.clone()), orders);
        let block = || vec![0.0; BLOCK * ears.channels()];
        let two = Two { ways: [way(a.1), way(b.1)], blocks: [block(), block()], second: second.clone(), now: 0.0, came: out };
        (two, Ends { orders: [a.0, b.0], second, came })
    }
    pub fn channels(&self) -> usize {
        self.ways[0].0.channels()
    }
    /// One block, each way's orders taken first.
    pub fn block(&mut self, out: &mut [f32]) {
        for ((mixer, orders), block) in self.ways.iter_mut().zip(&mut self.blocks) {
            while let Ok(o) = orders.pop() {
                mixer.order(o);
            }
            mixer.block(block);
        }
        let ch = self.channels();
        let to = if self.second.load(Ordering::Relaxed) { 1.0 } else { 0.0 };
        let by = BLOCK as f32 / (HUSHED * self.ways[0].0.rate);
        let (was, now) = (self.now, self.now + (to - self.now).clamp(-by, by));
        self.now = now;
        for (k, o) in out.iter_mut().enumerate() {
            let w = was + (now - was) * (k / ch + 1) as f32 / BLOCK as f32;
            *o = self.blocks[0][k] * (1.0 - w) + self.blocks[1][k] * w;
            let _ = self.came.push(*o);
        }
    }
}
