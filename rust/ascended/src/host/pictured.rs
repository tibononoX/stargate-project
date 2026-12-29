//! The pictures of the editor's windows read back: `--shot`, and a driven copy's of its windows out.
use packet::screens::Shapes;

use super::{Screen, cleared};

/// The window's picture drawn again into one that can be read back (`--shot`).
pub(super) fn offscreen(s: &mut Screen, encoder: &mut wgpu::CommandEncoder, size: [u32; 2], out: &Shapes) -> wgpu::Texture {
    let t = s.card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("the window's picture"),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: s.config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let into = t.create_view(&Default::default());
    cleared(encoder, &into);
    s.painter.draw(&s.card.device, &s.card.queue, encoder, &into, size, out);
    t
}

/// `shapes` drawn into a picture `size` px, sent to the card.
pub(super) fn alone(s: &mut Screen, shapes: &Shapes, size: [u32; 2]) -> wgpu::Texture {
    let mut encoder = s.card.device.create_command_encoder(&Default::default());
    let p = offscreen(s, &mut encoder, size, shapes);
    s.card.queue.submit([encoder.finish()]);
    p
}
/// `shapes` drawn into a picture `size` px and written to `to` (`--shot`, a window out's).
pub(super) fn pictured(s: &mut Screen, shapes: &Shapes, size: [u32; 2], to: &std::path::Path) -> Result<(), String> {
    let p = alone(s, shapes, size);
    let rgba = draw::pictures::read(&s.card.device, &s.card.queue, &p)?;
    let rgba = if s.config.format.remove_srgb_suffix() == wgpu::TextureFormat::Bgra8Unorm { bgra_to_rgba(rgba) } else { rgba };
    std::fs::write(to, rgba).map_err(|e| format!("{}: {e}", to.display()))?;
    println!("{}: {} x {}", to.display(), size[0], size[1]);
    Ok(())
}

pub(super) fn bgra_to_rgba(mut v: Vec<u8>) -> Vec<u8> {
    for p in v.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    v
}
