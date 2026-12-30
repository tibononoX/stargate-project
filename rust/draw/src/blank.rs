//! A large picture's first use, had ahead of the frame that needs it. What was never written the card's library blanks of itself in the first frame that
//! reads it, layer by layer and size by size: a world's pages, some 12,000 of them, took 32 ms of the frame its frame took the jumper in (2026-12-26).
use crate::writes::Writes;

/// So many layers in a go, of all its pictures together, the frame's own having their turn at the card between two; so many of them in a pass (four of 8 bytes a point: what WebGPU
/// promises).
const AT_ONCE: u32 = 128;
const A_PASS: usize = 4;

/// These pictures blank and there to be read, from any thread that has the card; `goes_on`: asked before each go, the frame's turn; false, the rest is
/// left to the first frame that reads them. In a page the browser does it, as it likes.
pub fn blank(device: &wgpu::Device, queue: &wgpu::Queue, pictures: &[&wgpu::Texture], goes_on: impl Fn() -> bool) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let most = pictures.iter().map(|t| t.depth_or_array_layers()).max().unwrap_or(0);
    let each_go = (AT_ONCE / pictures.len().max(1) as u32).max(1);
    for first in (0..most).step_by(each_go as usize) {
        if !goes_on() {
            return;
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("pictures blanked") });
        for t in pictures.iter().filter(|t| t.depth_or_array_layers() > first) {
            let layers = first..(first + each_go).min(t.depth_or_array_layers());
            for size in 0..t.mip_level_count() {
                let each: Vec<_> = layers.clone().map(|layer| one(t, layer, size)).collect();
                for some in each.chunks(A_PASS) {
                    let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
                    let into: Vec<_> = some.iter().map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })).collect();
                    encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("pictures blanked"), color_attachments: &into, ..Default::default() });
                }
            }
            // (Told read from now on too, or the frame turns each layer over.)
            let which = wgpu::wgt::TextureSelector { mips: 0..t.mip_level_count(), layers };
            let read = wgpu::wgt::TextureTransition { texture: *t, selector: Some(which), state: wgpu::TextureUses::RESOURCE };
            encoder.transition_resources(std::iter::empty(), std::iter::once(read));
        }
        queue.send(encoder.finish());
    }
}
/// A layer of a picture at one of its sizes.
fn one(t: &wgpu::Texture, layer: u32, size: u32) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: size,
        mip_level_count: Some(1),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}
