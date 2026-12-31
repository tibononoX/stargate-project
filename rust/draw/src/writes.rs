//! What a frame writes into the card's buffers, by memory kept from frame to frame. The queue's own `write_buffer` asks the card for a new scrap of memory
//! each time, some hundred times a frame: 7 % of the window's thread, and where a job was taking a large piece of the card's memory at that moment the frame
//! waited for it, up to 0.7 s (2026-12-30). Only by the queue that was `open`ed, the window's own: a job's, a copy of it, writes the card's own way, and so
//! does a picture's with no window.
//!
//! The same order as the queue's: what is written is there for all that is sent after it (`send`), whoever wrote it.
//!
//! It is the card's, and goes with it: kept by the window's thread instead, what it holds of the card was let go of as the program ended, its other threads
//! gone, and the driver waited for one of them for ever (2026-12-31).
use std::ops::Deref;
use std::sync::{Mutex, PoisonError};

use wgpu::util::StagingBelt;

/// Taken at a time, bytes: a frame writes some hundred kilobytes, and at times a list of a megabyte and a little (the prints', `tracked.rs`). What is longer (a
/// whole new list) goes the queue's own way, and is not kept.
const CHUNK: u64 = 2 << 20;

struct Open {
    device: wgpu::Device,
    belt: StagingBelt,
    /// The copies of what was written since the last orders sent.
    copies: Option<wgpu::CommandEncoder>,
}
impl Open {
    /// What was put since the last orders sent, as orders: to be sent before `belt.recall`.
    fn copied(&mut self) -> Option<wgpu::CommandBuffer> {
        let copies = self.copies.take()?;
        self.belt.finish();
        Some(copies.finish())
    }
}

/// A card's queue, and the way a frame writes to it.
pub struct Queue {
    own: wgpu::Queue,
    kept: Mutex<Option<Open>>,
    /// What a frame's other work took, by stretches.
    pub laps: crate::laps::Laps,
}
impl From<wgpu::Queue> for Queue {
    fn from(own: wgpu::Queue) -> Queue {
        Queue { own, kept: Mutex::default(), laps: Default::default() }
    }
}
/// Another to the same card, for a job: what it writes goes the card's own way, and no stretch of its orders is told.
impl Clone for Queue {
    fn clone(&self) -> Queue {
        self.own.clone().into()
    }
}
impl Deref for Queue {
    type Target = wgpu::Queue;
    fn deref(&self) -> &wgpu::Queue {
        &self.own
    }
}
impl Queue {
    /// From now on what is written goes by the memory kept: asked each frame, once is enough. In a page the queue's own way is the browser's, made for it.
    pub fn open(&self, device: &wgpu::Device) {
        if !cfg!(target_arch = "wasm32") {
            self.kept.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| Open {
                device: device.clone(),
                belt: StagingBelt::new(device.clone(), CHUNK),
                copies: None,
            });
        }
    }
    /// No more: its memory let go of. What was written and not sent is lost, with the card it was for.
    pub fn shut(&self) {
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
    fn with<T>(&self, does: impl FnOnce(&mut Open) -> T) -> Option<T> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).as_mut().map(does)
    }
    /// These bytes put there, for all that is sent from now on: a whole number of fours, from one.
    pub fn put(&self, to: &wgpu::Buffer, at: u64, bytes: &[u8]) {
        let Some(size) = wgpu::BufferSize::new(bytes.len() as u64) else { return };
        if size.get() <= CHUNK {
            let put = self.with(|o| {
                let copies = o.copies.get_or_insert_with(|| o.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("what is written") }));
                o.belt.write_buffer(copies, to, at, size).copy_from_slice(bytes);
            });
            if put.is_some() {
                return;
            }
        } else if let Some(copies) = self.with(Open::copied).flatten() {
            // (What was put before it goes first: the queue's own writes come before all orders not yet sent.)
            self.own.submit([copies]);
            self.with(|o| o.belt.recall());
        }
        self.own.write_buffer(to, at, bytes);
    }
    /// Orders sent, after what was put.
    pub fn send(&self, orders: wgpu::CommandBuffer) -> Option<wgpu::SubmissionIndex> {
        self.send_all([orders])
    }
    /// The same of several, in their order.
    pub fn send_all(&self, orders: impl IntoIterator<Item = wgpu::CommandBuffer>) -> Option<wgpu::SubmissionIndex> {
        // (Sent with nothing of it held: what a sending ends may be told on this thread.)
        let Some(copies) = self.with(Open::copied).flatten() else { return self.own.submit(orders) };
        let sent = self.own.submit([copies].into_iter().chain(orders));
        self.with(|o| o.belt.recall());
        sent
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// Every write and every sending goes by these: one that did not would come before what was put sooner, or leave it out.
    #[test]
    fn nothing_is_written_or_sent_another_way() {
        fn look(folder: &Path, wrong: &mut Vec<String>) {
            for f in std::fs::read_dir(folder).expect("a folder").flatten().map(|f| f.path()) {
                if f.is_dir() {
                    look(&f, wrong);
                } else if f.extension().is_some_and(|e| e == "rs") && !f.ends_with("writes.rs") {
                    let text = std::fs::read_to_string(&f).expect("a file");
                    let own = |l: &str| [".write_buffer(", ".write_buffer_with(", ".submit("].iter().any(|w| l.contains(w));
                    wrong.extend(text.lines().enumerate().filter(|(_, l)| own(l)).map(|(k, _)| format!("{}:{}", f.display(), k + 1)));
                }
            }
        }
        let mut wrong = Vec::new();
        ["src", "../desk/src"].iter().for_each(|f| look(Path::new(f), &mut wrong));
        assert!(wrong.is_empty(), "by `Queue::put` and `Queue::send` (draw/src/writes.rs): {wrong:#?}");
    }
}
