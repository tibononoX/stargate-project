//! A large picture's first use, had ahead of the frame that needs it. What was never written the card's library blanks of itself in the first frame that
//! reads it, layer by layer and size by size: a world's pages, some 12,000 of them, took 32 ms of the frame its frame took the jumper in (2026-12-26).
//!
//! Zeros copied from a little buffer, not a pass that clears: a pass is two of the driver's lists, 0.22 MB of the computer's memory each (`cuts.rs`), and a
//! world's thousands, sent faster than the card did them, took more than a gigabyte for a while, and a frame waited 0.4 s as the driver gave it back
//! (2026-12-31).

/// So many layers in a go, of all its pictures together, the frame's own having their turn at the card between two.
const AT_ONCE: u32 = 128;

/// These pictures blank and there to be read (each may be copied into), from any thread that has the card; `goes_on`: asked before each go, the frame's
/// turn; false, the rest is left to the first frame that reads them. In a page the browser does it, as it likes.
pub fn blank(device: &wgpu::Device, queue: &crate::writes::Queue, pictures: &[&wgpu::Texture], goes_on: impl Fn() -> bool) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let row = |t: &wgpu::Texture, size: u32| ((t.width() >> size).max(1) * t.format().block_copy_size(None).unwrap_or(16)).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let most = pictures.iter().map(|t| t.depth_or_array_layers()).max().unwrap_or(0);
    let largest = pictures.iter().map(|t| u64::from(row(t, 0)) * u64::from(t.height())).max().unwrap_or(0);
    // (Never written: wgpu has it all zeros.)
    let zeros = device.create_buffer(&wgpu::BufferDescriptor { label: Some("zeros"), size: largest, usage: wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let each_go = (AT_ONCE / pictures.len().max(1) as u32).max(1);
    for first in (0..most).step_by(each_go as usize) {
        if !goes_on() {
            return;
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("pictures blanked") });
        for t in pictures.iter().filter(|t| t.depth_or_array_layers() > first) {
            let layers = first..(first + each_go).min(t.depth_or_array_layers());
            for (size, layer) in (0..t.mip_level_count()).flat_map(|size| layers.clone().map(move |layer| (size, layer))) {
                let (width, height) = ((t.width() >> size).max(1), (t.height() >> size).max(1));
                let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row(t, size)), rows_per_image: Some(height) };
                let to = wgpu::TexelCopyTextureInfo { mip_level: size, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..t.as_image_copy() };
                encoder.copy_buffer_to_texture(wgpu::TexelCopyBufferInfo { buffer: &zeros, layout }, to, wgpu::Extent3d { width, height, depth_or_array_layers: 1 });
            }
            // (Told read from now on too, or the frame turns each layer over.)
            let which = wgpu::wgt::TextureSelector { mips: 0..t.mip_level_count(), layers };
            let read = wgpu::wgt::TextureTransition { texture: *t, selector: Some(which), state: wgpu::TextureUses::RESOURCE };
            encoder.transition_resources(std::iter::empty(), std::iter::once(read));
        }
        queue.send(encoder.finish());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures that held something are blank after it, every layer at every size, of more layers than a go has too.
    #[test]
    fn every_layer_is_blank_at_every_size() {
        let Some((device, queue)) = crate::belt::tests::a_card() else { return };
        use wgpu::TextureUsages as U;
        let one = |side: u32, layers: u32, format: wgpu::TextureFormat| {
            let size = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers };
            let d = wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 3,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: U::COPY_DST | U::COPY_SRC | U::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            };
            let each = format.block_copy_size(None).expect("a colour");
            let bytes: u32 = (0..3).map(|l| (side >> l) * (side >> l) * each * layers).sum();
            crate::pictures::laid(&device, &queue, &d, &vec![9; bytes as usize])
        };
        let all = [one(100, 70, wgpu::TextureFormat::Rgba8Unorm), one(36, 3, wgpu::TextureFormat::Rgba16Float)];
        let sums = || -> Vec<u64> {
            let asked: Vec<_> = all
                .iter()
                .flat_map(|t| (0..3).map(move |size| (t, size)))
                .map(|(t, size)| crate::pictures::ask_layers_at(&device, &queue, t, (0, t.depth_or_array_layers()), size))
                .collect();
            device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
            asked.iter().map(|a| a.read().expect("there").expect("read").iter().map(|b| u64::from(*b)).sum()).collect()
        };
        assert!(sums().iter().all(|s| *s > 0), "they hold something");
        blank(&device, &queue, &all.each_ref(), || true);
        assert_eq!(sums(), [0; 6]);
    }
}
