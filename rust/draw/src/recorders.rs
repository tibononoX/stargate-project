//! The card's recorders readied (docs/systems/memory-on-the-card.md). wgpu writes each pass of a frame in a list of its own, two with what stands between it
//! and the next, and keeps them with the recorder that wrote them; a new recorder has none, and the driver takes memory for each it makes, waiting for the
//! card each time. The recorders go round among all that asks for one: as a new world came, its making had many at once, and the frame after was handed one
//! that had written next to nothing: a hundred lists and more made in that frame, a second of stillness, and again at the next (2026-12-31, sampled on a
//! flight from world 3000 to its moon). So as many as go round are given their lists beforehand, on the thread that makes the world.

/// As many as go round at once: some of each frame on its way, and what writes beside it.
const MANY: usize = 12;
/// As many passes as a frame has, and one drawn beside it a little.
const PASSES: usize = 128;

/// All that are free now, and some more, have the lists a frame asks for: those that have them already lose nothing by it. On any thread but the frame's.
pub fn ready(device: &wgpu::Device) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    // (All of them held at once, or the same one would be handed round again.)
    let held: Vec<_> = (0..MANY).map(|_| device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readied") })).collect();
    let written: Vec<_> = held
        .into_iter()
        .map(|mut e| {
            (0..PASSES).for_each(|_| drop(e.begin_compute_pass(&Default::default())));
            e.finish()
        })
        .collect();
    drop(written);
}
