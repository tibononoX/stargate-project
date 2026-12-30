//! Where each lot kept on the card (a tile of far trees, of far things) stands on the chart now: a move a lot, all in one buffer, told in one write.
//! One in each lot's own buffer was one write a tile, some 8 µs each: 30 ms in the frame the chart was laid anew in, some 3,600 tiles moved at once
//! (the owner's flight of 2026-12-25).
use base::bytemuck;
use crate::writes::Writes;

/// A move's bytes: from the chart a lot was laid on to the chart now, (cos, sin) of its turn and (x, z), m; read by each of the lot (`laid.rs` `TILED`;
/// the chart laid anew, a tile is moved, not made again: desk/src/spread.rs).
const MOVE: u64 = 16;

#[derive(Default)]
pub struct Moves {
    buffer: Option<wgpu::Buffer>,
    all: Vec<[f32; 4]>,
    free: Vec<u32>,
    /// Whether some are not told yet.
    untold: bool,
}
impl Moves {
    /// Room for so many from the first: none asked for as they come and go.
    pub fn room(&mut self, many: usize) {
        if self.all.capacity() == 0 {
            self.all.reserve(many);
            self.free.reserve(many);
        }
    }
    /// A lot's, kept from now on: its place among them.
    pub fn put(&mut self, moved: [f32; 4]) -> u32 {
        let at = self.free.pop().unwrap_or(self.all.len() as u32);
        if at as usize == self.all.len() {
            self.all.push(moved);
        }
        self.set(at, moved);
        at
    }
    pub fn set(&mut self, at: u32, moved: [f32; 4]) {
        if let Some(m) = self.all.get_mut(at as usize) {
            *m = moved;
            self.untold = true;
        }
    }
    /// A lot let go: its place for another.
    pub fn gone(&mut self, at: u32) {
        self.free.push(at);
    }
    /// Told to the card if some changed: before anything sent draws by them.
    pub fn tell(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if !std::mem::take(&mut self.untold) {
            return;
        }
        let size = self.all.len() as u64 * MOVE;
        if self.buffer.as_ref().is_none_or(|b| b.size() < size) {
            let size = (self.all.capacity() as u64 * MOVE).max(size);
            let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
            self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor { label: Some("where the tiles stand"), size, usage, mapped_at_creation: false }));
        }
        if let Some(b) = &self.buffer {
            queue.put(b, 0, bytemuck::cast_slice(&self.all));
        }
    }
    /// A lot's as a draw reads it; none before the first is told.
    pub(crate) fn of(&self, at: u32) -> Option<wgpu::BufferSlice<'_>> {
        let from = u64::from(at) * MOVE;
        self.buffer.as_ref().filter(|b| from + MOVE <= b.size()).map(|b| b.slice(from..from + MOVE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lot let go leaves its place to the next, and no other's is touched.
    #[test]
    fn places_are_used_again() {
        let mut m = Moves::default();
        m.room(8);
        let at = [1.0, 2.0, 3.0].map(|v| m.put([v; 4]));
        assert_eq!(at, [0, 1, 2]);
        m.gone(1);
        m.set(2, [5.0; 4]);
        assert_eq!((m.put([9.0; 4]), m.put([7.0; 4])), (1, 3));
        assert_eq!(m.all, [[1.0; 4], [9.0; 4], [5.0; 4], [7.0; 4]]);
    }
}
