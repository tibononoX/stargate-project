//! The memory a frame's writes go through on their way to the card (`writes.rs`): pieces both the processor and the card can reach, written, sent, and had
//! back once the card has read them. wgpu's own (`StagingBelt`) keeps for good as many as the busiest moment asked for: each sending shuts the piece it
//! wrote in, so a loading's some hundred sendings, before the card is through with the first, left 97 pieces of 2 MB at a gate and 203 by a moon
//! (2026-12-31). Here a piece is small, and those a stretch of sendings had no use for are let go of.
use std::sync::{Arc, Mutex, PoisonError};

/// How large a piece is, bytes; what is longer has one of its own size, kept as the others are.
const PIECE: u64 = 256 << 10;
/// So many sendings are a stretch: some two seconds of frames.
const STRETCH: u32 = 1024;

struct Piece {
    buffer: wgpu::Buffer,
    /// Written so far.
    to: u64,
}
impl Piece {
    fn holds(&self, size: u64) -> bool {
        self.to + size <= self.buffer.size()
    }
}

pub(crate) struct Belt {
    device: wgpu::Device,
    /// Being written; written, to be asked back once sent; free, the last had back last.
    open: Vec<Piece>,
    shut: Vec<Piece>,
    free: Vec<Piece>,
    /// Those the card is done with, told on whatever thread learns it.
    back: Arc<Mutex<Vec<Piece>>>,
    /// The fewest free at once since the stretch began, how many sendings ago that was, how many pieces there are.
    spare: usize,
    sent: u32,
    many: usize,
}
impl Belt {
    pub fn new(device: &wgpu::Device) -> Belt {
        Belt { device: device.clone(), open: Vec::new(), shut: Vec::new(), free: Vec::new(), back: Arc::default(), spare: 0, sent: 0, many: 0 }
    }
    /// These bytes (a whole number of fours) put there by these orders.
    pub fn write(&mut self, by: &mut wgpu::CommandEncoder, (to, at): (&wgpu::Buffer, u64), bytes: &[u8]) {
        let size = bytes.len() as u64;
        let k = self.open.iter().position(|p| p.holds(size)).unwrap_or_else(|| {
            let piece = self.piece(size);
            self.open.push(piece);
            self.open.len() - 1
        });
        let p = &mut self.open[k];
        let from = p.to;
        p.buffer.slice(from..from + size).get_mapped_range_mut().expect("a piece being written is the processor's").copy_from_slice(bytes);
        p.to = (from + size).next_multiple_of(wgpu::MAP_ALIGNMENT);
        by.copy_buffer_to_buffer(&p.buffer, from, to, at, size);
    }
    fn piece(&mut self, size: u64) -> Piece {
        self.had_back();
        // (The last had back first: those nobody needs stay at the front.)
        let free = self.free.iter().rposition(|p| p.holds(size)).map(|k| self.free.remove(k));
        self.spare = self.spare.min(self.free.len());
        free.unwrap_or_else(|| {
            self.many += 1;
            let usage = wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC;
            let d = wgpu::BufferDescriptor { label: Some("what is written"), size: size.max(PIECE), usage, mapped_at_creation: true };
            Piece { buffer: self.device.create_buffer(&d), to: 0 }
        })
    }
    fn had_back(&mut self) {
        let mut back = self.back.lock().unwrap_or_else(PoisonError::into_inner);
        self.free.extend(back.drain(..).map(|p| Piece { to: 0, ..p }));
    }
    /// Before the orders are sent: no piece they read is the processor's any more.
    pub fn shut(&mut self) {
        self.open.iter().for_each(|p| p.buffer.unmap());
        self.shut.append(&mut self.open);
    }
    /// After: each asked back, for when the card is done with it.
    pub fn sent(&mut self) {
        for p in self.shut.drain(..) {
            let (buffer, back) = (p.buffer.clone(), self.back.clone());
            // (A card lost gives none back: gone with it.)
            buffer.slice(..).map_async(wgpu::MapMode::Write, move |told| {
                if told.is_ok() {
                    back.lock().unwrap_or_else(PoisonError::into_inner).push(p);
                }
            });
        }
        self.sent += 1;
        if self.sent == STRETCH {
            self.had_back();
            self.many -= self.spare;
            self.free.drain(..self.spare);
            (self.sent, self.spare) = (0, self.free.len());
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// What the card answers at once, as it does with no page to wait in.
    fn now<T>(asked: impl Future<Output = T>) -> T {
        let mut by = std::task::Context::from_waker(std::task::Waker::noop());
        let std::task::Poll::Ready(t) = std::pin::pin!(asked).poll(&mut by) else { panic!("a card that is waited for") };
        t
    }
    /// A card, where there is one, and the way to write to it.
    pub(crate) fn a_card() -> Option<(wgpu::Device, crate::writes::Queue)> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = now(instance.request_adapter(&Default::default())).ok()?;
        let (device, queue) = now(adapter.request_device(&Default::default())).expect("a card");
        Some((device, queue.into()))
    }

    /// What the card has not read yet takes a piece each; once that is over they go, all but what a frame needs, and what is written still lands.
    #[test]
    fn what_a_burst_took_is_let_go() {
        let Some((device, queue)) = a_card() else { return };
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let to = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 2 * PIECE, usage, mapped_at_creation: false });
        let mut belt = Belt::new(&device);
        let mut send = |bytes: &[u8], times: usize| {
            let mut by = device.create_command_encoder(&Default::default());
            for _ in 0..times {
                belt.write(&mut by, (&to, 0), bytes);
                belt.write(&mut by, (&to, 8), &[7; 4]);
                belt.shut();
            }
            queue.send(by.finish());
            belt.sent();
            device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
            belt.many
        };
        assert_eq!(send(&[1; 64], 60), 60);
        // (Longer than a piece, now and then: one of its own.)
        let last = (0..2 * STRETCH).map(|k| send(&vec![2; if k % 300 == 0 { PIECE as usize + 4 } else { 64 }], 1)).last();
        assert!(last.is_some_and(|many| many <= 3), "{last:?} pieces kept");
        to.slice(..16).map_async(wgpu::MapMode::Read, |r| r.expect("read"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
        assert_eq!(to.slice(..16).get_mapped_range().expect("there")[..], [2, 2, 2, 2, 2, 2, 2, 2, 7, 7, 7, 7, 2, 2, 2, 2]);
    }
}
