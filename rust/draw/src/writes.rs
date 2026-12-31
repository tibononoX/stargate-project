//! What a frame writes into the card's buffers, by memory kept from frame to frame. The queue's own `write_buffer` asks the card for a new scrap of memory
//! each time, some hundred times a frame: 7 % of the window's thread, and where a job was taking a large piece of the card's memory at that moment the frame
//! waited for it, up to 0.7 s (2026-12-30). Only by the queue that was `open`ed, the window's own: a job's, a copy of it, writes the card's own way, and so
//! does a picture's with no window.
//!
//! The same order as the queue's: what is written is there for all that is sent after it (`send`), whoever wrote it.
//!
//! And orders nobody asks an answer of wait for the next that are sent (`later`), before them, in their order. Each sending takes the driver's lock, and a
//! job making a program or taking the card's memory may hold it: the gate, its burst, the trip and the suns' maps sent each of their draws alone, some
//! twenty a frame, and any of them could stop the picture (2026-12-31).
//!
//! It is the card's, and goes with it: kept by the window's thread instead, what it holds of the card was let go of as the program ended, its other threads
//! gone, and the driver waited for one of them for ever (2026-12-31).
use std::ops::Deref;
use std::sync::{Mutex, PoisonError};

use crate::belt::Belt;

/// What is longer, bytes, goes the queue's own way: a whole new list. A frame writes some hundred kilobytes, and at times a list of a megabyte and a little
/// (the prints', `tracked.rs`).
const LONG: u64 = 2 << 20;
/// So many orders wait at the most: where no frame comes to take them (a window that shows none), they go by themselves.
const WAIT: usize = 64;

struct Open {
    device: wgpu::Device,
    belt: Belt,
    /// The copies of what was written since the last orders given, and what was drawn among them (`within`): how many times.
    copies: Option<wgpu::CommandEncoder>,
    drawn: usize,
    /// The orders given since the last sending, the copies each reads before it; and what waits for them to be sent.
    waiting: Vec<wgpu::CommandBuffer>,
    after: Vec<After>,
}
/// What is done once some orders are sent.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
pub type After = Box<dyn FnOnce() + Send>;
/// In a page nothing waits (`open`), so it is done at once, on the thread that asks: in one with threads the card's things may not go to another.
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub type After = Box<dyn FnOnce()>;
impl Open {
    /// All that waits, what was put last with it: to be sent before `belt.sent`, and before what is done after.
    fn all(&mut self) -> Option<(Vec<wgpu::CommandBuffer>, Vec<After>)> {
        self.waiting.extend(self.copies.take().map(wgpu::CommandEncoder::finish));
        if self.waiting.is_empty() {
            return None;
        }
        self.belt.shut();
        self.drawn = 0;
        Some((std::mem::take(&mut self.waiting), std::mem::take(&mut self.after)))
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
                belt: Belt::new(device),
                copies: None,
                drawn: 0,
                waiting: Vec::new(),
                after: Vec::new(),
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
        if bytes.is_empty() {
            return;
        }
        if bytes.len() as u64 <= LONG {
            let put = self.with(|o| {
                let copies = o.copies.get_or_insert_with(|| o.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("what is written") }));
                o.belt.write(copies, (to, at), bytes);
            });
            if put.is_some() {
                return;
            }
        } else if self.with(|o| o.copies.is_some() || !o.waiting.is_empty()) == Some(true) {
            // (What was put before it goes first: the queue's own writes come before all orders not yet sent.)
            self.send_all([]);
        }
        self.own.write_buffer(to, at, bytes);
    }
    /// A picture's rows laid there, one after another in `bytes` with nothing between, the same way: the queue's own (`write_texture`) asks the card for
    /// memory each time, and waits for whoever is at it (a world put on the card by a job held a frame up for 100 ms, 2026-12-31).
    pub fn lay(&self, into: wgpu::TexelCopyTextureInfo<'_>, bytes: &[u8], size: wgpu::Extent3d) {
        let rows = (size.height * size.depth_or_array_layers) as usize;
        if bytes.is_empty() || rows == 0 {
            return;
        }
        let row = bytes.len() / rows;
        if row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize) as u64 * rows as u64 <= LONG {
            let laid = self.with(|o| {
                let copies = o.copies.get_or_insert_with(|| o.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("what is written") }));
                o.belt.lay(copies, into, (bytes, row), size);
            });
            if laid.is_some() {
                return;
            }
        } else if self.with(|o| o.copies.is_some() || !o.waiting.is_empty()) == Some(true) {
            self.send_all([]);
        }
        self.own.write_texture(into, bytes, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: Some(size.height) }, size);
    }
    /// A picture's every size, the largest first, one after another in `bytes`, each with all its layers.
    pub fn lay_sizes(&self, t: &wgpu::Texture, bytes: &[u8]) {
        let (each, mut left) = (t.format().block_copy_size(None).unwrap_or(4), bytes);
        for level in 0..t.mip_level_count() {
            let size = wgpu::Extent3d { width: (t.width() >> level).max(1), height: (t.height() >> level).max(1), ..t.size() };
            let its;
            (its, left) = left.split_at((size.width * size.height * size.depth_or_array_layers * each) as usize);
            self.lay(wgpu::TexelCopyTextureInfo { mip_level: level, ..t.as_image_copy() }, its, size);
        }
    }
    /// Orders sent, after what was put.
    pub fn send(&self, orders: wgpu::CommandBuffer) -> Option<wgpu::SubmissionIndex> {
        self.send_all([orders])
    }
    /// The same of several, in their order.
    pub fn send_all(&self, orders: impl IntoIterator<Item = wgpu::CommandBuffer>) -> Option<wgpu::SubmissionIndex> {
        // (Sent with nothing of it held: what a sending ends may be told on this thread.)
        let Some((waiting, after)) = self.with(Open::all).flatten() else { return self.own.submit(orders) };
        let sent = self.own.submit(waiting.into_iter().chain(orders));
        self.with(|o| o.belt.sent());
        after.into_iter().for_each(|f| f());
        sent
    }
    /// Orders for the next sending, before all it brings and after what was put till now: a picture the frame reads. Not one asked back at once (`then`).
    pub fn later(&self, orders: wgpu::CommandBuffer) {
        self.later_then(orders, None);
    }
    /// The same, written by `draws` into the very list what is put goes in, one after another: what a draw is told and the draw, each sent by itself, are five
    /// of the driver's lists, and three this way; the gate's water and a ride have some twenty draws a frame. It puts nothing itself (that would come after what it draws).
    pub fn within<T>(&self, device: &wgpu::Device, draws: impl FnOnce(&mut wgpu::CommandEncoder) -> T) -> T {
        let label = wgpu::CommandEncoderDescriptor { label: Some("what is written") };
        // (Not held meanwhile: who draws may ask for the queue.)
        let kept = self.with(|o| o.copies.take());
        let windows = kept.is_some();
        let mut encoder = kept.flatten().unwrap_or_else(|| device.create_command_encoder(&label));
        let drew = draws(&mut encoder);
        if !windows {
            self.send(encoder.finish());
            return drew;
        }
        let many = self.with(|o| {
            debug_assert!(o.copies.is_none(), "put while it was drawn");
            // (Put all the same: after it, in its place.)
            if let Some(put) = o.copies.replace(encoder) {
                o.waiting.extend(o.copies.replace(put).map(wgpu::CommandEncoder::finish));
            }
            o.drawn += 1;
            o.drawn
        });
        if many.is_some_and(|m| m >= WAIT) {
            self.send_all([]);
        }
        drew
    }
    /// The same, and what is to be done once they are sent: a buffer they fill asked back.
    pub fn later_then(&self, orders: wgpu::CommandBuffer, then: Option<After>) {
        let mut mine = Some((orders, then));
        let many = self.with(|o| {
            if let Some((orders, then)) = mine.take() {
                o.waiting.extend(o.copies.take().map(wgpu::CommandEncoder::finish));
                o.waiting.push(orders);
                o.after.extend(then);
            }
            o.waiting.len()
        });
        if many.is_some_and(|m| m >= WAIT) {
            self.send_all([]);
        }
        // (A job's, or a picture's with no window: at once.)
        if let Some((orders, then)) = mine {
            self.send(orders);
            then.into_iter().for_each(|f| f());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// Orders that wait are sent before those sent after them, each with what was put before it: a buffer copied twice, written anew between, holds both.
    #[test]
    fn what_waits_goes_first_in_its_order() {
        let Some((device, queue)) = crate::belt::tests::a_card() else { return };
        let made = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage, mapped_at_creation: false });
        use wgpu::BufferUsages as U;
        let (from, to) = (made(U::COPY_DST | U::COPY_SRC), made(U::COPY_DST | U::MAP_READ));
        let copied = |at: u64| {
            let mut e = device.create_command_encoder(&Default::default());
            e.copy_buffer_to_buffer(&from, 0, &to, at, 4);
            e.finish()
        };
        for windowed in [true, false] {
            if windowed {
                queue.open(&device);
            } else {
                queue.shut();
            }
            queue.put(&from, 0, &[1; 4]);
            queue.later(copied(0));
            queue.put(&from, 0, &[2; 4]);
            queue.later(copied(4));
            queue.put(&from, 0, &[3; 4]);
            let back = to.clone();
            queue.later_then(copied(8), Some(Box::new(move || back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read")))));
            if windowed {
                queue.send_all([]);
            }
            device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
            assert_eq!(to.slice(..12).get_mapped_range().expect("there")[..], [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]);
            to.unmap();
            // (Drawn into one list with what is put before each, the same; and none waits for ever where no frame comes.)
            for k in 0..2u8 {
                queue.put(&from, 0, &[10 + k; 4]);
                queue.within(&device, |e| e.copy_buffer_to_buffer(&from, 0, &to, 4 * u64::from(k), 4));
            }
            assert_eq!(queue.with(|o| (o.waiting.len(), o.copies.is_some())), windowed.then_some((0, true)), "one list of all");
            queue.put(&from, 0, &[12; 4]);
            (0..super::WAIT).for_each(|_| queue.within(&device, |e| e.copy_buffer_to_buffer(&from, 0, &to, 8, 4)));
            assert_eq!(queue.with(|o| o.drawn), windowed.then_some(2), "sent by themselves");
            queue.send_all([]);
            to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read"));
            device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
            assert_eq!(to.slice(..12).get_mapped_range().expect("there")[..], [10, 10, 10, 10, 11, 11, 11, 11, 12, 12, 12, 12]);
            to.unmap();
        }
    }

    /// A picture's rows, however long, land as they are, layer by layer, after what was put before them and before what is put next; so on a job's own way.
    #[test]
    fn rows_are_laid_as_they_are_told() {
        let Some((device, queue)) = crate::belt::tests::a_card() else { return };
        for (windowed, wide) in [(true, 3), (true, 64), (false, 3)] {
            if windowed {
                queue.open(&device);
            } else {
                queue.shut();
            }
            let size = wgpu::Extent3d { width: wide, height: 5, depth_or_array_layers: 2 };
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let told: Vec<u8> = (0..wide * 5 * 2 * 4).map(|k| (k % 251) as u8).collect();
            queue.lay(t.as_image_copy(), &vec![9; told.len()], size);
            let odd = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            queue.put(&odd, 0, &[1; 4]);
            queue.lay(t.as_image_copy(), &told, size);
            let layer = (wide * 5 * 4) as usize;
            for k in 0..2 {
                let read = crate::pictures::read_layer(&device, &queue, &t, k).expect("read");
                assert!(read == told[k as usize * layer..][..layer], "{wide} wide, layer {k}, windowed {windowed}");
            }
        }
        queue.shut();
    }

    /// Every write and every sending goes by these: one that did not would come before what was put sooner, or leave it out.
    #[test]
    fn nothing_is_written_or_sent_another_way() {
        fn look(folder: &Path, wrong: &mut Vec<String>) {
            for f in std::fs::read_dir(folder).expect("a folder").flatten().map(|f| f.path()) {
                if f.is_dir() {
                    look(&f, wrong);
                } else if f.extension().is_some_and(|e| e == "rs") && !f.ends_with("writes.rs") {
                    let text = std::fs::read_to_string(&f).expect("a file");
                    let own = |l: &str| [".write_buffer(", ".write_buffer_with(", ".write_texture(", ".submit("].iter().any(|w| l.contains(w));
                    wrong.extend(text.lines().enumerate().filter(|(_, l)| own(l)).map(|(k, _)| format!("{}:{}", f.display(), k + 1)));
                }
            }
        }
        let mut wrong = Vec::new();
        ["src", "../desk/src"].iter().for_each(|f| look(Path::new(f), &mut wrong));
        assert!(wrong.is_empty(), "by `Queue::put` and `Queue::send` (draw/src/writes.rs): {wrong:#?}");
    }
}
