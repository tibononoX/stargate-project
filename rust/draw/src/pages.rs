//! The finer relief of the land kept once worked out: a page a quarter of a piece, or from high up a piece, each with its half sizes, drawn as it comes to be seen.
use base::bytemuck;
use world::pieces::round::PAGING_HURRIED;
use world::pieces::{PAGES, Paging};

use crate::data::Data;
use crate::groups::Groups;
use crate::programs::{Made, Programs};

/// Its half sizes with itself: slopes told by 16 bits each way, how fresh its craters are by 8, how much higher it stands than its mesh by 16.
const SIZES: u32 = 6;
/// Its points a side.
const SIDE: u32 = 256;
const SLOPES: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;
const FRESH: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
const RISE: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
pub const KINDS: usize = 3;
/// Their names in the shaders, and the list that says which each quarter drawn reads.
const NAMES: [&str; KINDS] = ["u_pages", "u_fresh", "u_rises"];
pub const WHICH: &str = "pagesOf";

pub fn targets() -> Vec<Option<wgpu::ColorTargetState>> {
    [SLOPES, FRESH, RISE].map(|f| Some(f.into())).into()
}

pub struct Pages {
    /// Its pictures. A view of a layer's one size is had as it is drawn into, never kept: a program has some 260 000 on Direct3D, whatever the card's
    /// memory, and all of a world's pages' took 37 000 of them (ticket 268: with four worlds whole, the game ended "out of memory").
    kinds: [wgpu::Texture; KINDS],
    /// The quarters being drawn into their pages.
    quarters: wgpu::Buffer,
}
impl Pages {
    /// `layers`: as many as are to be held; `fresh`: whether its world has craters to be kept (one without air).
    /// With them, where there is no table of them yet, a point each in the place of its land's pages baked for afar (`Scene::afar`; made anew
    /// with each world's land, `Ground::new`). By the table: a view given empty has a point for every picture bound, those pages' too (`Given::empty`).
    pub fn new(device: &wgpu::Device, data: &mut Data, layers: usize, fresh: bool) -> Pages {
        let (pages, whole) = Pages::made(device, layers, fresh, |_| {});
        Pages::put(data, whole);
        if !data.buffers.contains_key(crate::afar::TABLE) {
            crate::afar::stand_ins(device, data);
        }
        pages
    }
    /// The same, made on any thread (the card's device is shared): its pictures for the shaders apart, put in their places by `put`; `blanks`: how each
    /// is blanked as it is made, if it is here (`blank.rs`).
    pub(crate) fn made(device: &wgpu::Device, layers: usize, fresh: bool, blanks: impl Fn(&wgpu::Texture)) -> (Pages, [wgpu::TextureView; KINDS]) {
        let own = [layers as u32, if fresh { layers as u32 } else { 1 }, layers as u32];
        let kinds: [wgpu::Texture; KINDS] = core::array::from_fn(|k| {
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(NAMES[k]),
                size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: own[k] },
                mip_level_count: SIZES,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: [SLOPES, FRESH, RISE][k],
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            blanks(&t);
            t
        });
        let whole = wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() };
        let views = [0, 1, 2].map(|k| kinds[k].create_view(&whole));
        let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        let quarters = device.create_buffer(&wgpu::BufferDescriptor { label: Some("pages made"), size: 4 * 64 * PAGING_HURRIED as u64, usage, mapped_at_creation: false });
        (Pages { kinds, quarters }, views)
    }
    /// A page's one size, to be drawn into; one there is but one layer of, whichever page it is.
    fn into(&self, layer: u32, size: u32) -> [wgpu::TextureView; KINDS] {
        self.kinds.each_ref().map(|t| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                usage: Some(wgpu::TextureUsages::RENDER_ATTACHMENT),
                base_mip_level: size,
                mip_level_count: Some(1),
                base_array_layer: layer.min(t.depth_or_array_layers() - 1),
                array_layer_count: Some(1),
                ..Default::default()
            })
        })
    }
    /// Its pictures put where the shaders read them, by their names.
    pub(crate) fn put(data: &mut Data, whole: [wgpu::TextureView; KINDS]) {
        for (name, view) in NAMES.iter().zip(whole) {
            data.pictures.insert((*name).into(), view);
        }
    }
    pub fn all(device: &wgpu::Device, data: &mut Data, fresh: bool) -> Pages {
        Pages::new(device, data, PAGES, fresh)
    }

    /// These drawn, each into its layer. False: their program is not there yet.
    pub fn make(&self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, by: (&Programs, &Groups, &Data), index: u32, these: &[Paging]) -> bool {
        let (programs, groups, data) = by;
        let (Some(Made::Draws(program)), Some((own, draw))) = (programs.get("pages", None), groups.own.get("pages")) else { return false };
        for (k, p) in these.iter().enumerate() {
            queue.put(&self.quarters, 4 * 64 * k as u64, bytemuck::cast_slice(&p.quarters));
        }
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        for (k, p) in these.iter().enumerate() {
            for size in 0..SIZES {
                let into = self.into(p.layer, size);
                let colours = [0, 1, 2].map(|t| Some(wgpu::RenderPassColorAttachment { view: &into[t], depth_slice: None, resolve_target: None, ops }));
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("pages"), color_attachments: &colours, ..Default::default() });
                for (g, group) in groups.shared.iter().enumerate() {
                    pass.set_bind_group(g as u32, group, &[]);
                }
                pass.set_pipeline(program);
                pass.set_bind_group(3, own, if *draw { &[0] } else { &[] });
                pass.set_vertex_buffer(0, data.grid.slice(..));
                pass.set_vertex_buffer(1, self.quarters.slice(..));
                pass.set_index_buffer(data.index.slice(..), wgpu::IndexFormat::Uint16);
                // (A piece's four quarters, a fourth of the page each, across and up as they lie in it.)
                let half = (SIDE >> size) as f32 / 2.0;
                for part in 0..p.parts {
                    if p.parts > 1 {
                        pass.set_viewport((part & 1) as f32 * half, (part >> 1) as f32 * half, half, half, 0.0, 1.0);
                    }
                    let which = 4 * k as u32 + part;
                    pass.draw_indexed(0..index, 0, which..which + 1);
                }
            }
        }
        true
    }
}
