//! What a frame writes into the card's buffers, by memory kept from frame to frame. The queue's own `write_buffer` asks the card for a new scrap of memory
//! each time, some hundred times a frame: 7 % of the window's thread, and where a job was taking a large piece of the card's memory at that moment the frame
//! waited for it, up to 0.7 s (2026-12-30). Only on the thread that `open`s it, the window's: a job's writes, and a picture's with no window, go the
//! queue's own way.
//!
//! The same order as the queue's: what is written is there for all that is sent after it (`send`), whoever wrote it.
use std::cell::RefCell;

use wgpu::util::StagingBelt;

/// Taken at a time, bytes: a frame writes some hundred kilobytes. What is longer (a whole new list) goes the queue's own way, and is not kept.
const CHUNK: u64 = 1 << 20;

struct Open {
    device: wgpu::Device,
    queue: wgpu::Queue,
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
thread_local!(static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) });

/// From now on this thread's writes to that queue go this way: asked each frame, once is enough; another card's, that one's from then on.
/// In a page the queue's own way is the browser's, made for it.
pub fn open(device: &wgpu::Device, queue: &wgpu::Queue) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    OPEN.with_borrow_mut(|o| {
        if o.as_ref().is_none_or(|o| o.queue != *queue) {
            *o = Some(Open { device: device.clone(), queue: queue.clone(), belt: StagingBelt::new(device.clone(), CHUNK), copies: None });
        }
    });
}
/// No more: its memory let go of. What was written and not sent is lost, with the card it was for.
pub fn shut() {
    OPEN.with_borrow_mut(|o| *o = None);
}

pub trait Writes {
    /// These bytes put there, for all that is sent from now on: a whole number of fours, from one.
    fn put(&self, to: &wgpu::Buffer, at: u64, bytes: &[u8]);
    /// Orders sent, after what was put.
    fn send(&self, orders: wgpu::CommandBuffer) -> Option<wgpu::SubmissionIndex>;
}
/// The one open for this queue, on this thread.
fn with<T>(queue: &wgpu::Queue, does: impl FnOnce(&mut Open) -> T) -> Option<T> {
    OPEN.with_borrow_mut(|o| o.as_mut().filter(|o| o.queue == *queue).map(does))
}
impl Writes for wgpu::Queue {
    fn put(&self, to: &wgpu::Buffer, at: u64, bytes: &[u8]) {
        let Some(size) = wgpu::BufferSize::new(bytes.len() as u64) else { return };
        if size.get() <= CHUNK {
            let put = with(self, |o| {
                let copies = o.copies.get_or_insert_with(|| o.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("what is written") }));
                o.belt.write_buffer(copies, to, at, size).copy_from_slice(bytes);
            });
            if put.is_some() {
                return;
            }
        } else if let Some(copies) = with(self, Open::copied).flatten() {
            // (What was put before it goes first: the queue's own writes come before all orders not yet sent.)
            self.submit([copies]);
            with(self, |o| o.belt.recall());
        }
        self.write_buffer(to, at, bytes);
    }
    fn send(&self, orders: wgpu::CommandBuffer) -> Option<wgpu::SubmissionIndex> {
        // (Sent with nothing of it borrowed: what a sending ends may be told on this thread.)
        let Some(copies) = with(self, Open::copied).flatten() else { return self.submit([orders]) };
        let sent = self.submit([copies, orders]);
        with(self, |o| o.belt.recall());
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
        assert!(wrong.is_empty(), "by `Writes::put` and `Writes::send` (draw/src/writes.rs): {wrong:#?}");
    }
}
