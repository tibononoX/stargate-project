//! The water's own top near the eye (docs/rust-plan/28-water, WA3 and WA6): a net of its own round the eye, moved by the sea's waves (`pass/water_corners.wgsl`), over what lies
//! under it (`pass/water.wgsl`), its depth first. How deep the water is there it has from the land's pieces, drawn flat from above just before (`pass/bed.wgsl`).
use core::ops::Range;

use crate::pictures::BEDS_AS;
use crate::scene::Scene;
use world::pieces::Quarter;

/// The picture of the water from above: its points a side, 2 m each (`beds.wgsl`, `BEDS_` twice).
pub(crate) const BEDS: u32 = 768;
pub(crate) const NAME: &str = "u_beds";
/// A ring of the net is so many edges from its middle to its side; how many rings; how many edges of one the next smaller surely covers, from the middle (it is laid up to one of
/// its own edges aside, and its last is on this one's net).
const SIDE: u16 = 48;
const RINGS: u32 = 7;
const HOLE: u16 = 22;

/// The water from above, as it is drawn and read; the net's triangles, and from which on they lie past the hole.
pub struct Tops {
    pub beds: wgpu::TextureView,
    index: wgpu::Buffer,
    past: u32,
    all: u32,
}
impl Tops {
    /// 9 MB, once a world is drawn whole; else a point.
    pub(crate) fn new(device: &wgpu::Device, room: bool) -> Tops {
        use wgpu::util::DeviceExt;
        let beds = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width: if room { BEDS } else { 1 }, height: if room { BEDS } else { 1 }, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: BEDS_AS,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let (index, past) = net();
        let all = index.len() as u32;
        let index = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("the water's net"), contents: base::bytemuck::cast_slice(&index), usage: wgpu::BufferUsages::INDEX });
        Tops { beds: beds.create_view(&Default::default()), index, past, all }
    }
    /// Its top, ring by ring, the nearest first.
    fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        p.set_index_buffer(self.index.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..self.all, 0, 0..1);
        p.draw_indexed(self.past..self.all, 0, 1..RINGS);
    }
}
/// A ring's triangles, those over the smaller ones first; from which on they are not.
fn net() -> (Vec<u16>, u32) {
    let quads = |inside: bool| {
        (0..2 * SIDE).flat_map(move |z| (0..2 * SIDE).map(move |x| [x, z])).filter(move |at| at.iter().all(|v| (SIDE - HOLE..SIDE + HOLE).contains(v)) == inside).flat_map(|[x, z]| {
            let row = 2 * SIDE + 1;
            let a = z * row + x;
            [a, a + 1, a + row, a + 1, a + row + 1, a + row]
        })
    };
    let mut all: Vec<u16> = quads(true).collect();
    let past = all.len() as u32;
    all.extend(quads(false));
    (all, past)
}

/// Which pieces may have any water drawn apart, `reach` m off at the most, run by run: by how far off they lie along the ground, however high or low their water does.
pub(crate) fn near(quarters: &[Quarter], radius: f64, reach: f64, out: &mut Vec<Range<u32>>) {
    out.clear();
    let long = |v: [f64; 3]| v.iter().map(|v| v * v).sum::<f64>().sqrt();
    let three = |q: &Quarter, k: usize| [q[k], q[k + 1], q[k + 2]].map(f64::from);
    for (k, q) in (0u32..).zip(quarters) {
        let (middle, from) = (three(q, 0), three(q, 12));
        let l = long(middle);
        let up = middle.map(|v| v / l);
        let high: f64 = (0..3).map(|k| up[k] * from[k]).sum();
        // (A piece is 32 of its steps wide: from its middle to its corner 23.)
        if long([0, 1, 2].map(|k| from[k] - high * up[k])) > reach + 23.0 * radius * long(three(q, 4)) / l {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.end == k => last.end = k + 1,
            _ => out.push(k..k + 1),
        }
    }
}

impl Scene {
    /// The water near the eye: from above, by the land's pieces near; its top.
    pub(crate) fn water_drawn(&self, p: &mut wgpu::RenderPass<'_>, base: &str) {
        let Some(tops) = self.waves.as_ref().map(|w| &w.tops).filter(|_| self.with(p, base, None).is_some()) else { return };
        if base == "bed" { self.beds_drawn(p) } else { tops.draw(p) }
    }
    fn beds_drawn(&self, p: &mut wgpu::RenderPass<'_>) {
        p.set_vertex_buffer(0, self.data.grid.slice(..));
        p.set_vertex_buffer(1, self.data.pieces.slice(..));
        p.set_index_buffer(self.data.index.slice(..), wgpu::IndexFormat::Uint16);
        let triangles = (self.given.index.len() / 2) as u32;
        self.watered.iter().for_each(|these| p.draw_indexed(0..triangles, 0, these.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces within reach are drawn, in as few runs as they lie in; those past it are not.
    #[test]
    fn the_pieces_near_are_those_the_shader_may_draw() {
        let radius = 6.0e6;
        let one = |off: f32, step: f32| -> Quarter {
            let mut q = [0.0; 16];
            (q[1], q[4], q[12], q[13]) = (1.0, step / radius as f32, off, -2.0);
            q
        };
        let mut out = Vec::new();
        near(&[one(0.0, 1.0), one(255.0, 1.0), one(300.0, 1.0), one(3000.0, 200.0), one(5000.0, 200.0)], radius, 240.0, &mut out);
        assert_eq!(out, [0..2, 3..4]);
    }

    /// The net reaches past the furthest water there is to draw, wherever the eye stands on it; the picture from above does too; each ring's hole is within the one before it.
    #[test]
    fn the_net_reaches_past_the_water() {
        let furthest = world::moment::waves::REACHES[1];
        let last = 0.25 * f64::from(1 << (RINGS - 1));
        assert!(f64::from(SIDE - 1) * last > furthest && f64::from(BEDS) > furthest);
        assert!(f64::from(HOLE) + 1.0 <= f64::from(SIDE - 1) / 2.0);
        let corners = include_str!("../shaders/pass/water_corners.wgsl");
        assert!(corners.contains(&format!("const SIDE_: i32 = {SIDE};")));
        assert!(include_str!("../shaders/beds.wgsl").contains(&format!("const BEDS_: f32 = {BEDS}.0;")));
        let (all, past) = net();
        assert_eq!((all.len(), past), (6 * 96 * 96, 6 * 44 * 44));
        assert!(all.iter().all(|n| u32::from(*n) < 97 * 97));
    }
}
