//! The window's frame written in short parts (docs/systems/memory-on-the-card.md). wgpu writes each pass in a list of its own, and one more for what stands
//! between it and the next, and keeps them with the recorder that wrote them, for the next that is handed it. The driver holds some 0.22 MB of the computer's
//! memory for each list, for good, and takes it a piece at a time, waiting for the card. The recorders go round among all that asks for one: a frame written
//! in one left its hundred lists in each of them, some 44 MB apiece; and as a new world came, whose making had many at once, the frames after were handed ones
//! that had none: a hundred made in a frame, a second of stillness (2026-12-31, sampled on a flight from world 3000 to its moon).
//!
//! In parts of a few passes, any recorder does for any part. Only the window's frame: what is drawn with no window goes in one, as it is asked.
//!
//! What a pass is told is only noted down; its lists are written as its part is closed, a fifth of the window's thread in low flight (2026-12-31, sampled). So a part
//! is closed by the frame's other hands (`Hands`) while the window's thread goes on to the next. It waits for none that is not begun: those it closes itself.
use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;

/// So many of a frame's passes in a part.
const EACH: usize = 8;
/// How many recorders are given their lists beforehand: two frames' parts, about.
const MANY: usize = 16;

/// A part, closed by whoever comes to it first.
struct Part {
    at: Mutex<At>,
    closed: Condvar,
}
enum At {
    Open(wgpu::CommandEncoder),
    InHand,
    Closed(wgpu::CommandBuffer),
    Failed,
}
impl Part {
    fn new(at: At) -> Arc<Part> {
        Arc::new(Part { at: Mutex::new(at), closed: Condvar::new() })
    }
    /// Closed here, if nobody has begun it.
    fn close(&self) {
        let mut at = self.at.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(*at, At::Open(_)) {
            return;
        }
        let At::Open(open) = std::mem::replace(&mut *at, At::InHand) else { return };
        drop(at);
        let now = catch_unwind(AssertUnwindSafe(|| open.finish())).map_or(At::Failed, At::Closed);
        *self.at.lock().unwrap_or_else(PoisonError::into_inner) = now;
        self.closed.notify_all();
    }
    /// Its orders, once whoever has it in hand is done. (A fault there is the frame's, as when it closed them all itself.)
    fn taken(&self) -> wgpu::CommandBuffer {
        self.close();
        let at = self.at.lock().unwrap_or_else(PoisonError::into_inner);
        let mut at = self.closed.wait_while(at, |at| matches!(at, At::InHand)).unwrap_or_else(PoisonError::into_inner);
        match std::mem::replace(&mut *at, At::Failed) {
            At::Closed(orders) => orders,
            _ => panic!("a part of the frame could not be written"),
        }
    }
}

/// The frame's other hands: a thread or two that close its parts, asleep between them, over as they are let go of.
#[derive(Default)]
pub struct Hands {
    way: Arc<Way>,
    threads: Vec<JoinHandle<()>>,
}
#[derive(Default)]
struct Way {
    waits: Mutex<(VecDeque<Arc<Part>>, bool)>,
    comes: Condvar,
}
impl Way {
    fn give(&self, part: Arc<Part>) {
        self.waits.lock().unwrap_or_else(PoisonError::into_inner).0.push_back(part);
        self.comes.notify_one();
    }
    fn works(&self) {
        // (At the frame's own step: it waits for what they have in hand.)
        base::late::frames_here();
        loop {
            let waits = self.waits.lock().unwrap_or_else(PoisonError::into_inner);
            let mut waits = self.comes.wait_while(waits, |(parts, over)| parts.is_empty() && !*over).unwrap_or_else(PoisonError::into_inner);
            let Some(part) = waits.0.pop_front() else { return };
            drop(waits);
            part.close();
        }
    }
}
impl Hands {
    /// As many as this computer has room for beside the window's thread and the jobs': none in a page.
    pub fn for_this_computer() -> Hands {
        let at_once = if cfg!(target_arch = "wasm32") { 0 } else { std::thread::available_parallelism().map_or(0, usize::from) };
        Hands::new(match at_once {
            0..4 => 0,
            4..8 => 1,
            _ => 2,
        })
    }
    pub fn new(many: usize) -> Hands {
        let way = Arc::new(Way::default());
        let one = |k| {
            let its = way.clone();
            std::thread::Builder::new().name(format!("the frame's orders {k}")).spawn(move || its.works()).ok()
        };
        Hands { threads: (0..many).filter_map(one).collect(), way }
    }
}
impl Drop for Hands {
    fn drop(&mut self) {
        self.way.waits.lock().unwrap_or_else(PoisonError::into_inner).1 = true;
        self.way.comes.notify_all();
        self.threads.drain(..).for_each(|t| drop(t.join()));
    }
}

/// A frame's parts so far. Sent together, in their order, with the last (`Queue::send_all`): what is sent before the frame's end by others goes before all of
/// them, as it does before a frame in one.
pub struct Cuts {
    device: wgpu::Device,
    done: Vec<Arc<Part>>,
    passes: usize,
    /// Who else closes them, if anybody.
    way: Option<Arc<Way>>,
}
impl Cuts {
    pub fn new(device: &wgpu::Device) -> Cuts {
        Cuts { device: device.clone(), done: Vec::with_capacity(16), passes: 0, way: None }
    }
    /// The same, its parts closed by those hands too.
    pub fn by(device: &wgpu::Device, hands: &Hands) -> Cuts {
        Cuts { way: (!hands.threads.is_empty()).then(|| hands.way.clone()), ..Cuts::new(device) }
    }
    /// What was written till now is a part; what comes goes in the next.
    pub fn cut(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let next = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("a part of a frame") });
        let part = Part::new(At::Open(std::mem::replace(encoder, next)));
        match &self.way {
            Some(way) => way.give(part.clone()),
            None => part.close(),
        }
        self.done.push(part);
        self.passes = 0;
    }
    /// One more pass written.
    pub(crate) fn passed(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.passes += 1;
        if self.passes == EACH {
            self.cut(encoder);
        }
    }
    /// All of them, `last` the one being written.
    pub fn ended(self, last: wgpu::CommandEncoder) -> Vec<wgpu::CommandBuffer> {
        let last = last.finish();
        // (From the last given: the others' hands come from the first.)
        self.done.iter().rev().for_each(|p| p.close());
        self.done.iter().map(|p| p.taken()).chain([last]).collect()
    }
}

/// The recorders a frame will be handed have the lists its parts ask for: on the thread that made a world, before that is drawn.
pub fn ready(device: &wgpu::Device) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    // (All of them held at once, or the same one would be handed round again.)
    let held: Vec<_> = (0..MANY).map(|_| device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readied") })).collect();
    let written: Vec<_> = held
        .into_iter()
        .map(|mut e| {
            (0..EACH).for_each(|_| drop(e.begin_compute_pass(&Default::default())));
            e.finish()
        })
        .collect();
    drop(written);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Cuts, Hands};
    use crate::belt::tests::a_card;

    /// Closed by whoever, the parts go to the card in their order, every one; those of a frame given up go with it, and hinder none after.
    #[test]
    fn parts_closed_by_other_hands_keep_their_order() {
        let Some((device, queue)) = a_card() else { return };
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
        let line = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4 * 41, usage, mapped_at_creation: false });
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4, usage, mapped_at_creation: false });
        let between = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4, usage: line.usage(), mapped_at_creation: false });
        for many in 0..3 {
            let hands = Hands::new(many);
            for frame in 1..20u32 {
                queue.put(&line, 0, &[0; 4 * 41]);
                queue.put(&line, 0, &frame.to_le_bytes());
                let mut encoder = device.create_command_encoder(&Default::default());
                let mut cuts = Cuts::by(&device, &hands);
                // (Handed on from place to place: one part out of its turn, and it does not come to the end.)
                for k in 0..40 {
                    encoder.copy_buffer_to_buffer(&line, 4 * k, &between, 0, 4);
                    encoder.copy_buffer_to_buffer(&between, 0, &line, 4 * k + 4, 4);
                    cuts.cut(&mut encoder);
                }
                if frame % 5 == 0 {
                    continue;
                }
                encoder.copy_buffer_to_buffer(&line, 4 * 40, &read, 0, 4);
                let parts = cuts.ended(encoder);
                assert_eq!(parts.len(), 41);
                queue.send_all(parts);
                read.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
                device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                assert_eq!(read.slice(..).get_mapped_range().unwrap()[..], frame.to_le_bytes());
                read.unmap();
            }
        }
    }
}
