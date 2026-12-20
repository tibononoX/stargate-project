//! What lies among the trees, on the card: the rocks' grain, two small blocks of noises every rock is painted with.
use wgpu::util::DeviceExt;

/// The grain's two blocks, as the shaders name them: a soft noise and how it climbs; spots, flecks and two more noises.
pub const GRAIN: [&str; 2] = ["u_relief", "u_marks"];

/// A block of four bytes a place, with its smaller ones (`sizes`: the first `side` a side, each next half as wide).
pub(crate) fn block(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, side: u32, sizes: &[&[u8]]) -> wgpu::TextureView {
    let bytes: Vec<u8> = sizes.iter().flat_map(|s| s.iter().copied()).collect();
    let d = wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
        mip_level_count: sizes.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::MipMajor, &bytes).create_view(&Default::default())
}

impl crate::scene::Scene {
    /// The rocks' grain given: each block with its smaller ones, the first `side` a side. From then on it is what the things' shaders read.
    pub fn grain(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, side: u32, blocks: [&[&[u8]]; 2]) -> Result<(), String> {
        for (name, sizes) in GRAIN.iter().zip(blocks) {
            self.data.pictures.insert((*name).to_string(), block(device, queue, name, side, sizes));
        }
        self.regroup(device)
    }
}
