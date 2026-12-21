//! The sun's maps of the trees, on the card: two squares of depths as the light sees them (`world::moment::suns` says where and when), the near trees
//! drawn into the first by their corners at their middle level, the far ones into the second by their pictures turned to the sun.
use base::bytemuck;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::{Made, Programs};
use crate::strewn::{Lain, Lot, Things};
use crate::trees::{Run, Stood, Trees};

/// The maps as the shaders name them: the near one, the far one, one's own (none drawn into it yet).
pub const NAMES: [&str; 3] = ["u_sunMap", "u_sunMap2", "u_sunMap3"];
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub struct Suns {
    pub(crate) maps: [wgpu::TextureView; 2],
    /// How the light sees each, as a draw's own block.
    sees: [wgpu::Buffer; 2],
    /// The near trees' program's own group, and the far ones': with none of the maps bound.
    groups: [wgpu::BindGroup; 2],
    /// The near trees standing in the first map, by runs: kept from beat to beat.
    places: Option<wgpu::Buffer>,
    /// What lies among them in each map: the rocks' program's own group and the plants', and the list of those lying in it.
    strewn: [[wgpu::BindGroup; 2]; 2],
    lain: [Option<wgpu::Buffer>; 2],
}
/// What lies in a map: those lying, by lots of a kind.
pub type Strewn<'a> = (&'a [Lain], &'a [Lot]);

impl Suns {
    /// Its maps put in `data`, of so many points a side: the groups are to be made again after.
    pub fn new(device: &wgpu::Device, programs: &Programs, data: &mut Data, points: [u32; 2]) -> Result<Suns, String> {
        use wgpu::{BufferUsages as U, TextureUsages as T};
        let picture = |side: u32| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("a sun's map"),
                    size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: T::TEXTURE_BINDING | T::RENDER_ATTACHMENT,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default())
        };
        let (maps, none) = (points.map(picture), picture(1));
        let see = |_| device.create_buffer(&wgpu::BufferDescriptor { label: Some("how the light sees"), size: size_of::<made::Draw>() as u64, usage: U::UNIFORM | U::COPY_DST, mapped_at_creation: false });
        let sees = [0, 1].map(see);
        let but = NAMES.map(|n| (n, &none));
        let own = |name: &str| made::PROGRAMS.iter().find(|p| p.name == name).map(|p| p.own).ok_or(format!("no {name}"));
        let group = |k: usize, name: &'static str| Source { data, pictures: None, draws: Some(&sees[k]), own: None, numbers: &[], but: &but }.group(device, name, &programs.own[name], own(name)?);
        let groups = [group(0, "shady")?, group(1, "shadow")?];
        let strewn = [[group(0, "rockshade")?, group(0, "plantshade")?], [group(1, "rockshade")?, group(1, "plantshade")?]];
        for (name, map) in NAMES.iter().zip(&maps) {
            data.pictures.insert((*name).to_string(), map.clone());
        }
        Ok(Suns { maps, sees, groups, places: None, strewn, lain: [None, None] })
    }

    /// Those lying in a map told to the card.
    fn lie(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, k: usize, lying: &[Lain]) {
        let bytes: &[u8] = bytemuck::cast_slice(lying);
        if self.lain[k].as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.lain[k] = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the things in a sun's map"),
                size: (bytes.len() as u64).next_power_of_two().max(1 << 16),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(b) = self.lain[k].as_ref().filter(|_| !bytes.is_empty()) {
            queue.write_buffer(b, 0, bytes);
        }
    }
    /// And drawn into it: the rocks, the stones and the tuft, then the plants; none where their programs are not there yet.
    fn strew(&self, p: &mut wgpu::RenderPass<'_>, (programs, shared, things): (&Programs, &[wgpu::BindGroup; 3], &Things), k: usize, lots: &[Lot]) {
        let Some(lain) = &self.lain[k] else { return };
        for (which, name) in ["rockshade", "plantshade"].into_iter().enumerate() {
            let Some(Made::Draws(program)) = programs.get(name, None) else { continue };
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.strewn[k][which], &[0]);
            things.draw_with(p, which == 1, lain, lots);
        }
    }

    fn pass<'a>(&self, encoder: &'a mut wgpu::CommandEncoder, k: usize) -> wgpu::RenderPass<'a> {
        let depth = wgpu::RenderPassDepthStencilAttachment { view: &self.maps[k], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None };
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a sun's map"), depth_stencil_attachment: Some(depth), ..Default::default() })
    }

    /// The near map drawn again: as the light sees (`see`), the trees standing in it (`stood`, by `runs`, each at its middle level); none where no
    /// light shines. False: its program is not there yet.
    pub fn near(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), by: (&Programs, &[wgpu::BindGroup; 3], &Trees, &Things), see: &[f32; 16], (stood, runs): (&[Stood], &[Run]), lying: Strewn<'_>) -> bool {
        let (programs, shared, trees, things) = by;
        self.lie(device, queue, 0, lying.0);
        let Some(Made::Draws(program)) = programs.get("shady", None) else { return false };
        let bytes: &[u8] = bytemuck::cast_slice(stood);
        if self.places.as_ref().is_none_or(|b| b.size() < bytes.len() as u64) {
            self.places = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("the trees in the sun's map"),
                size: (bytes.len() as u64).next_power_of_two().max(1 << 16),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let Some(places) = &self.places else { return false };
        queue.write_buffer(places, 0, bytes);
        queue.write_buffer(&self.sees[0], 0, bytemuck::bytes_of(see));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut p = self.pass(&mut encoder, 0);
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.groups[0], &[0]);
            trees.draw_with(&mut p, places, runs);
            self.strew(&mut p, (programs, shared, things), 0, lying.1);
        }
        queue.submit([encoder.finish()]);
        true
    }
    /// The far map drawn again: the tiles of trees within it, each tree by its pictures turned to the sun.
    pub fn far(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), by: (&Programs, &[wgpu::BindGroup; 3], &Trees, &Things), see: &[f32; 16], tiles: &[u64], lying: Strewn<'_>) -> bool {
        let (programs, shared, trees, things) = by;
        self.lie(device, queue, 1, lying.0);
        let Some(Made::Draws(program)) = programs.get("shadow", None) else { return false };
        queue.write_buffer(&self.sees[1], 0, bytemuck::bytes_of(see));
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut p = self.pass(&mut encoder, 1);
            p.set_pipeline(program);
            for (g, shared) in shared.iter().enumerate() {
                p.set_bind_group(g as u32, shared, &[]);
            }
            p.set_bind_group(3, &self.groups[1], &[0]);
            trees.draw_tiles_of(&mut p, tiles);
            self.strew(&mut p, (programs, shared, things), 1, lying.1);
        }
        queue.submit([encoder.finish()]);
        true
    }
}

impl crate::scene::Scene {
    /// The sun's near map drawn again with the trees standing in it; `points`: the maps' sides, as they are first made. False: not yet (its programs,
    /// or the trees' pictures, which the far one reads, are not there).
    pub fn trees_shade_near(&mut self, card: (&wgpu::Device, &wgpu::Queue), points: [u32; 2], see: &[f32; 16], trees: (&[Stood], &[Run]), lying: Strewn<'_>) -> bool {
        self.sunned(card.0, points) && self.suns.as_mut().is_some_and(|s| s.near(card, (&self.programs, &self.groups.shared, &self.trees, &self.things), see, trees, lying))
    }
    /// The far one, with the tiles of trees within it.
    pub fn trees_shade_far(&mut self, card: (&wgpu::Device, &wgpu::Queue), points: [u32; 2], see: &[f32; 16], tiles: &[u64], lying: Strewn<'_>) -> bool {
        self.sunned(card.0, points) && self.suns.as_mut().is_some_and(|s| s.far(card, (&self.programs, &self.groups.shared, &self.trees, &self.things), see, tiles, lying))
    }
    /// The maps made, once all that draws into them is there: from then on they are what the shaders read.
    fn sunned(&mut self, device: &wgpu::Device, points: [u32; 2]) -> bool {
        if self.suns.is_some() {
            return true;
        }
        if self.pictured.is_none() || ["shady", "shadow", "rockshade", "plantshade"].iter().any(|n| self.programs.get(n, None).is_none()) {
            return false;
        }
        let Ok(suns) = Suns::new(device, &self.programs, &mut self.data, points) else { return false };
        self.suns = Some(suns);
        self.regroup(device).is_ok()
    }
}
