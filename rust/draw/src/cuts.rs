//! The window's frame written in short parts (docs/systems/memory-on-the-card.md). wgpu writes each pass in a list of its own, and one more for what stands
//! between it and the next, and keeps them with the recorder that wrote them, for the next that is handed it. The driver holds some 0.22 MB of the computer's
//! memory for each list, for good, and takes it a piece at a time, waiting for the card. The recorders go round among all that asks for one: a frame written
//! in one left its hundred lists in each of them, some 44 MB apiece; and as a new world came, whose making had many at once, the frames after were handed ones
//! that had none: a hundred made in a frame, a second of stillness (2026-12-31, sampled on a flight from world 3000 to its moon).
//!
//! In parts of a few passes, any recorder does for any part. Only the window's frame: what is drawn with no window goes in one, as it is asked.

/// So many of a frame's passes in a part.
const EACH: usize = 8;
/// How many recorders are given their lists beforehand: two frames' parts, about.
const MANY: usize = 16;

/// A frame's parts so far. Sent together, in their order, with the last (`Queue::send_all`): what is sent before the frame's end by others goes before all of
/// them, as it does before a frame in one.
pub struct Cuts {
    device: wgpu::Device,
    done: Vec<wgpu::CommandBuffer>,
    passes: usize,
}
impl Cuts {
    pub fn new(device: &wgpu::Device) -> Cuts {
        Cuts { device: device.clone(), done: Vec::with_capacity(16), passes: 0 }
    }
    /// What was written till now is a part; what comes goes in the next.
    pub fn cut(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let next = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("a part of a frame") });
        self.done.push(std::mem::replace(encoder, next).finish());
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
    pub fn ended(mut self, last: wgpu::CommandEncoder) -> Vec<wgpu::CommandBuffer> {
        self.done.push(last.finish());
        self.done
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
