//! The planet's ground as it is from afar, unlit, baked once a world onto the six faces of a cube: what the star map lays on the gate's world's ball
//! (today's maps/groundWorker.ts, by the land's own colours: pass/globed.wgsl).
use crate::programs::{Made, Programs};

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Points a face, as today's gate's world (ground.ts GROUND_SIDE).
pub const SIDE: u32 = 512;

pub struct Globed {
    /// The six faces one under the other, as they are painted; then the cube they are copied into.
    flat: wgpu::Texture,
    cube: wgpu::Texture,
    view: wgpu::TextureView,
    baked: bool,
}

impl Globed {
    pub fn new(device: &wgpu::Device) -> Globed {
        let made = |label: &str, height: u32, layers: u32, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: SIDE, height, depth_or_array_layers: layers },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        use wgpu::TextureUsages as U;
        let flat = made("the ground's faces", 6 * SIDE, 1, U::RENDER_ATTACHMENT | U::COPY_SRC);
        let cube = made("the ground's cube", SIDE, 6, U::TEXTURE_BINDING | U::COPY_DST);
        let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
        Globed { flat, cube, view, baked: false }
    }

    /// Baked, once its program is there and the frame told: the world's own numbers, its map, its climate.
    pub fn bake(&mut self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, shared: &[wgpu::BindGroup; 3], own: Option<&(wgpu::BindGroup, bool)>) {
        let (false, Some(Made::Draws(globed)), Some((group, sees))) = (self.baked, programs.get("globed", None), own) else { return };
        {
            let into = self.flat.create_view(&Default::default());
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the ground's faces"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(globed);
            for (g, group) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.set_bind_group(3, group, if *sees { &[0] } else { &[] });
            p.draw(0..3, 0..1);
        }
        for face in 0..6 {
            let from = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: face * SIDE, z: 0 }, ..self.flat.as_image_copy() };
            let to = wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: 0, z: face }, ..self.cube.as_image_copy() };
            encoder.copy_texture_to_texture(from, to, wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 });
        }
        self.baked = true;
    }
    /// The cube, once baked.
    pub fn cube(&self) -> Option<&wgpu::TextureView> {
        self.baked.then_some(&self.view)
    }
    /// The faces read back, one under the other, waited for: for tools and tests.
    pub fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Vec<u8>, String> {
        crate::pictures::read_layer(device, queue, &self.flat, 0)
    }
}
