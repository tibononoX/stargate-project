//! The aurora's picture, half as wide as the window: what the sky adds to its own light, and what is laid over the land from above it.
use crate::data::Data;
use crate::groups::Groups;
use crate::programs::{Made, Programs};

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const NAME: &str = "u_aurora";
/// Over what is there as light adds in an eye: 1 - (1 - a) (1 - b).
pub const OVER: wgpu::BlendState = {
    let screen = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrc, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: screen, alpha: screen }
};

/// The same over a picture of light: added, what the picture tells besides (how fast what is there goes) kept.
pub const ADDED: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
    alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
};

pub struct Aurora {
    into: wgpu::TextureView,
}
impl Aurora {
    pub fn new(device: &wgpu::Device, data: &mut Data, window: [u32; 2]) -> Aurora {
        let [width, height] = window.map(|v| v.div_ceil(2).max(1));
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let into = t.create_view(&Default::default());
        data.pictures.insert(NAME.into(), into.clone());
        Aurora { into }
    }
    /// Drawn for this beat. False: its program is not there yet.
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, groups: &Groups) -> bool {
        let (Some(Made::Draws(program)), Some((own, _))) = (programs.get("aurora", None), groups.own.get("aurora")) else { return false };
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let colours = [Some(wgpu::RenderPassColorAttachment { view: &self.into, depth_slice: None, resolve_target: None, ops })];
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("aurora"), color_attachments: &colours, ..Default::default() });
        p.set_pipeline(program);
        for (k, group) in groups.shared.iter().chain([own]).enumerate() {
            p.set_bind_group(k as u32, group, &[]);
        }
        p.draw(0..4, 0..1);
        true
    }
}
