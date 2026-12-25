//! The land's own shadow on the card: its pieces' depths as their light sees them, drawn again when told (world::pieces::shade); the far air's, wider and coarser
//! (world::pieces::air_shade), with the new light alone.
use base::bytemuck;
use world::pieces::round::Quarter;
use world::pieces::{ROOM, air_shade, shade};

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::{Made, Programs};
use crate::scene::Scene;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState { constant: 3, slope_scale: 0.3, clamp: 0.0 };
/// Which picture it is, and its side, points: the one the land reads; the one the far air asks, and that one's block.
pub const LAND: (&str, usize) = ("u_landMap", shade::SIDE);
pub const AIR: (&str, usize) = ("u_airMap", air_shade::SIDE);
pub const AIR_SEES: &str = "airSees";
/// The far air's block (`falls/airs.wgsl` `AirSees_`): from the eye to its picture; how much of it shows.
pub type AirSees = [[f32; 4]; 5];

/// A picture of depths, so many points wide.
pub(crate) fn picture(device: &wgpu::Device, name: &str, side: usize) -> wgpu::TextureView {
    use wgpu::TextureUsages as T;
    let side = side as u32;
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(name),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: T::TEXTURE_BINDING | T::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    t.create_view(&Default::default())
}

impl Data {
    /// None of the land's shade in the far air, till a new light's scene has a picture of it (`Scene::air_shade_made`): a point, and a block of noughts.
    pub(crate) fn no_shade_in_the_air(&mut self, device: &wgpu::Device) {
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let size = size_of::<AirSees>() as u64;
        self.buffers.insert(AIR_SEES.into(), device.create_buffer(&wgpu::BufferDescriptor { label: Some(AIR_SEES), size, usage, mapped_at_creation: false }));
        self.pictures.insert(AIR.0.into(), picture(device, AIR.0, 1));
    }
}

impl Scene {
    /// The far air's picture made (some 17 MB), once its light is the new one's and it is drawn by itself: none before.
    pub(crate) fn air_shade_made(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let wanted = self.new_light && !self.beside_only;
        let Some(w) = self.whole.as_mut().filter(|w| wanted && w.air_shade.is_none()) else { return Ok(()) };
        w.air_shade = Some(Shade::new(device, &self.programs, &mut self.data, AIR)?);
        self.regroup(device)?;
        self.sky_group(device)
    }
}

pub struct Shade {
    into: wgpu::TextureView,
    quarters: wgpu::Buffer,
    see: wgpu::Buffer,
    /// Groups 2 and 3: with nothing in its own picture's place; how the light sees.
    groups: [wgpu::BindGroup; 2],
}
impl Shade {
    /// Its picture (`LAND`, `AIR`) put in `data`, whose others are to be there already.
    pub fn new(device: &wgpu::Device, programs: &Programs, data: &mut Data, (name, side): (&str, usize)) -> Result<Shade, String> {
        use wgpu::BufferUsages as U;
        let (into, none) = (picture(device, name, side), picture(device, "none", 1));
        data.pictures.insert(name.into(), into.clone());
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | U::COPY_DST, mapped_at_creation: false });
        let quarters = buffer("shade's pieces", 4 * ROOM as u64 * 64, U::VERTEX);
        let see = buffer("how the light sees", size_of::<made::Draw>() as u64, U::UNIFORM);
        let own = made::PROGRAMS.iter().find(|p| p.name == "shade").ok_or("no shade")?.own;
        let from = Source { data, pictures: None, draws: Some(&see), own: None, numbers: &[], but: &[(LAND.0, &none)] };
        let groups = [from.group(device, "shade", &programs.shared[2], made::SHARED[2])?, from.group(device, "shade", &programs.own["shade"], own)?];
        Ok(Shade { into, quarters, see, groups })
    }
    /// Drawn again. False: its program is not there yet.
    pub fn draw(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, programs: &Programs, shared: &[wgpu::BindGroup; 3], data: &Data, told: (&[Quarter], &[f32; 16])) -> bool {
        let Some(Made::Draws(program)) = programs.get("shade", None) else { return false };
        let many = told.0.len().min(4 * ROOM);
        queue.write_buffer(&self.quarters, 0, bytemuck::cast_slice(&told.0[..many]));
        queue.write_buffer(&self.see, 0, bytemuck::bytes_of(told.1));
        let depth = wgpu::RenderPassDepthStencilAttachment {
            view: &self.into,
            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
            stencil_ops: None,
        };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("shade"), depth_stencil_attachment: Some(depth), ..Default::default() });
        p.set_pipeline(program);
        p.set_bind_group(0, &shared[0], &[]);
        p.set_bind_group(1, &shared[1], &[]);
        p.set_bind_group(2, &self.groups[0], &[]);
        p.set_bind_group(3, &self.groups[1], &[0]);
        p.set_vertex_buffer(0, data.grid.slice(..));
        p.set_vertex_buffer(1, self.quarters.slice(..));
        p.set_index_buffer(data.index.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..(data.index.size() / 2) as u32, 0, 0..many as u32);
        true
    }
}
