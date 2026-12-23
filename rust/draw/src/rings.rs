//! The near ground kept: painted from straight above into rings round whoever walks, each twice as wide and half as fine as the one inside it, and painted
//! again only as one walks out of a ring's middle.
use base::bytemuck::{self, Pod, Zeroable};

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::pictures::{DEEP, Pictures};
use crate::programs::{Made, Programs};

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// How wet, and how much of a wood over it.
pub const MORE: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
/// How many rings; how many points a side each has; a tile of one, painted at a time; how many tiles a frame.
pub const RINGS: usize = 6;
pub const SIDE: u32 = 2048;
const TILE: u32 = 512;
const ACROSS: u32 = SIDE / TILE;
const A_FRAME: usize = 4;
/// How far the first ring reaches each way, m: 3.9 mm a point; the last, 32 times as far.
const FIRST: f64 = 4.0;
/// How near its land the eye first comes before the rings are made, m: far above what the last of them, 128 m each way, shows at all.
pub const MADE_FROM: f64 = 50_000.0;
pub const NAMES: [&str; 3] = ["u_ringColour", "u_ringShape", "u_ringMore"];

/// What the shaders are told of the rings (`rings.wgsl`): the part of each that is painted, on the chart, m (its least x and z, its most); then the width
/// of one of each one's points, m, 0 where nothing of it is painted.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    held: [[f32; 4]; RINGS],
    points: [[f32; 4]; RINGS],
}

/// A ring: sixteen tiles of the chart, each kept at its own place whatever the ring's (a tile's number along each way, by four): as one walks, only
/// the tiles that come in at its edge are painted. None: nothing painted there yet.
#[derive(Clone, Copy, Default)]
struct Ring {
    has: [Option<[i64; 2]>; (ACROSS * ACROSS) as usize],
    /// Those painted while some of the land was still waited for: holes may be in them, and they are painted again once it is whole.
    rough: [bool; (ACROSS * ACROSS) as usize],
    /// Its first tile, as it is wanted now.
    first: [i64; 2],
}
impl Ring {
    fn slot(tile: [i64; 2]) -> usize {
        (tile[0].rem_euclid(i64::from(ACROSS)) + i64::from(ACROSS) * tile[1].rem_euclid(i64::from(ACROSS))) as usize
    }
    fn painted(&self, tile: [i64; 2]) -> bool {
        self.has[Ring::slot(tile)] == Some(tile)
    }
    /// The tiles it wants, the nearest its middle first.
    fn wanted(&self) -> [[i64; 2]; (ACROSS * ACROSS) as usize] {
        const ORDER: [(i64, i64); 16] = [(1, 1), (2, 1), (1, 2), (2, 2), (0, 1), (3, 1), (0, 2), (3, 2), (1, 0), (2, 0), (1, 3), (2, 3), (0, 0), (3, 0), (0, 3), (3, 3)];
        ORDER.map(|(a, b)| [self.first[0] + a, self.first[1] + b])
    }
    /// The widest part of it that is painted whole, in tiles from its first: from where to where, each way.
    fn held(&self) -> [[i64; 2]; 2] {
        let n = i64::from(ACROSS);
        let whole = |lo: [i64; 2], hi: [i64; 2]| (lo[1]..hi[1]).all(|b| (lo[0]..hi[0]).all(|a| self.painted([self.first[0] + a, self.first[1] + b])));
        let mut best = [[0; 2]; 2];
        for (x0, x1, y0, y1) in (0..n).flat_map(|x0| (x0 + 1..=n).flat_map(move |x1| (0..n).flat_map(move |y0| (y0 + 1..=n).map(move |y1| (x0, x1, y0, y1))))) {
            let area = |r: [[i64; 2]; 2]| (r[1][0] - r[0][0]) * (r[1][1] - r[0][1]);
            if area([[x0, y0], [x1, y1]]) > area(best) && whole([x0, y0], [x1, y1]) {
                best = [[x0, y0], [x1, y1]];
            }
        }
        best
    }
}

pub struct Rings {
    kept: [wgpu::Texture; 3],
    /// What `pack` lays of a tile seen from above, and where it is told how it sees: one of each for every tile painted in a frame.
    laid: Vec<Laid>,
    pack: Vec<wgpu::BindGroup>,
    each: [Ring; RINGS],
}
struct Laid {
    layers: [wgpu::TextureView; 4],
    w: wgpu::TextureView,
    deep: wgpu::TextureView,
    see: wgpu::Buffer,
    read: wgpu::BindGroup,
    /// Whether what paints it is told how it sees too.
    sees: bool,
}

fn half(k: usize) -> f64 {
    FIRST * f64::from(1u32 << k)
}
fn point(k: usize) -> f64 {
    2.0 * half(k) / f64::from(SIDE)
}

/// Whether all of a ring's tile lies so near a place of the chart, m.
fn lies_within(tile: [i64; 2], k: usize, at: [f64; 2], clear: f64) -> bool {
    let wide = f64::from(TILE) * point(k);
    let far = |c: usize| (tile[c] as f64 * wide - at[c]).abs().max(((tile[c] + 1) as f64 * wide - at[c]).abs());
    far(0).hypot(far(1)) <= clear
}

impl Rings {
    pub fn new(device: &wgpu::Device, programs: &Programs, data: &mut Data, pictures: &Pictures) -> Result<Rings, String> {
        use wgpu::{TextureFormat as F, TextureUsages as U, TextureViewDimension as D};
        let made = |label: &str, side: u32, layers: u32, format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let kept = core::array::from_fn(|k| made(NAMES[k], SIDE, RINGS as u32, if k == 2 { MORE } else { FORMAT }, U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC));
        for (name, t) in NAMES.iter().zip(&kept) {
            data.pictures.insert((*name).into(), t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D::D2Array), ..Default::default() }));
        }
        let none = made("no coarse piece", TILE, 1, F::Rg32Uint, U::TEXTURE_BINDING).create_view(&Default::default());
        let (mut laid, mut pack) = (Vec::new(), Vec::new());
        for _ in 0..A_FRAME {
            let g = made("a tile laid", TILE, 4, F::Rgba32Uint, U::TEXTURE_BINDING | U::RENDER_ATTACHMENT);
            let layer = |k: u32| g.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D::D2), base_array_layer: k, array_layer_count: Some(1), ..Default::default() });
            let all = g.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D::D2Array), ..Default::default() });
            let see = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("a tile seen from above"),
                size: size_of::<made::Draw>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let from = Source { data, pictures: Some(pictures), draws: Some(&see), own: None, numbers: &[], but: &[("u_g", &all), ("u_onceN", &none)] };
            let binds = |base: &str| Ok::<_, String>((programs.own.get(base).ok_or(format!("no {base}"))?, programs.binds.get(base).ok_or(format!("no {base}"))?));
            let (of_pack, of_ring) = (binds("pack")?, binds("ringed")?);
            pack.push(from.group(device, "a tile packed", of_pack.0, of_pack.1)?);
            laid.push(Laid {
                layers: core::array::from_fn(|k| layer(k as u32)),
                w: made("a tile's 1/w", TILE, 1, F::R32Uint, U::RENDER_ATTACHMENT).create_view(&Default::default()),
                deep: made("a tile's depth", TILE, 1, DEEP, U::RENDER_ATTACHMENT).create_view(&Default::default()),
                read: from.group(device, "a tile painted", of_ring.0, of_ring.1)?,
                sees: of_ring.1.iter().any(|b| b.what == crate::bound::What::Draw),
                see,
            });
        }
        Ok(Rings { kept, laid, pack, each: [Ring::default(); RINGS] })
    }

    /// A beat: the rings laid round an eye at that place of the chart, m; those it has walked out of begun again; a few tiles painted, the finest ring's
    /// first. `pieces`: how the near land's pieces are drawn (their buffers set, so many of them).
    /// `whole`: none of the land is waited for; a tile painted without that is painted again once it is. `clear`: how far round the eye the land they
    /// are painted from lies, m; a tile past it waits, its ground worked out where it is seen meanwhile (painted from none, it was blank, a grey patch
    /// before the gate till all the land had come: ticket 92).
    pub fn beat(&mut self, by: &By<'_>, encoder: &mut wgpu::CommandEncoder, (eye, whole, clear): ([f64; 2], bool, f64), pieces: impl Fn(&mut wgpu::RenderPass<'_>)) {
        for (k, r) in self.each.iter_mut().enumerate() {
            let wide = f64::from(TILE) * point(k);
            // (Its first tile: the one that puts the eye nearest its middle; held a little, so that a step to and fro paints nothing.)
            let first = [((eye[0] - half(k)) / wide).round() as i64, ((eye[1] - half(k)) / wide).round() as i64];
            let far = |c: usize| ((eye[c] - half(k)) / wide - r.first[c] as f64).abs() > 0.75;
            if r.has.iter().all(Option::is_none) || far(0) || far(1) {
                r.first = first;
            }
        }
        let (Some(Made::Draws(pack)), Some(Made::Draws(ringed))) = (by.programs.get("pack", None), by.programs.get("ringed", None)) else { return };
        let mut slot = 0;
        for k in 0..RINGS {
            for tile in self.each[k].wanted() {
                let again = whole && self.each[k].rough[Ring::slot(tile)];
                if slot == A_FRAME || (self.each[k].painted(tile) && !again) {
                    continue;
                }
                if !lies_within(tile, k, eye, clear) {
                    continue;
                }
                let (l, wide) = (&self.laid[slot], f64::from(TILE) * point(k));
                let first = [tile[0] as f64 * wide, tile[1] as f64 * wide];
                // (Seen from straight above: across by the chart's x, down the picture by its z, every point as far.)
                let mut see = [0f32; 16];
                (see[0], see[9], see[15]) = ((2.0 / wide) as f32, (2.0 / wide) as f32, 1.0);
                (see[12], see[13]) = (((eye[0] - first[0]) * 2.0 / wide - 1.0) as f32, ((eye[1] - first[1]) * 2.0 / wide - 1.0) as f32);
                by.queue.write_buffer(&l.see, 0, bytemuck::bytes_of(&see));
                self.lay(by, encoder, pack, slot, &pieces);
                self.paint(by, encoder, ringed, slot, k as u32, Ring::slot(tile) as u32);
                self.each[k].has[Ring::slot(tile)] = Some(tile);
                self.each[k].rough[Ring::slot(tile)] = !whole;
                slot += 1;
            }
        }
        let block = self.told();
        if let Some(b) = by.data.buffers.get("rings") {
            by.queue.write_buffer(b, 0, bytemuck::bytes_of(&block));
        }
    }
    fn told(&self) -> Block {
        let mut b = Block::zeroed();
        for (k, r) in self.each.iter().enumerate() {
            let ([lo, hi], wide) = (r.held(), f64::from(TILE) * point(k));
            let at = |t: i64, c: usize| ((r.first[c] + t) as f64 * wide) as f32;
            b.held[k] = [at(lo[0], 0), at(lo[1], 1), at(hi[0], 0), at(hi[1], 1)];
            b.points[k][0] = if hi[0] > lo[0] && hi[1] > lo[1] { point(k) as f32 } else { 0.0 };
        }
        b
    }

    fn lay(&self, by: &By<'_>, encoder: &mut wgpu::CommandEncoder, pack: &wgpu::RenderPipeline, slot: usize, pieces: &impl Fn(&mut wgpu::RenderPass<'_>)) {
        let l = &self.laid[slot];
        let clear = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let onto = |view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: clear });
        let colours = [onto(&l.layers[0]), onto(&l.layers[1]), onto(&l.layers[2]), onto(&l.layers[3]), onto(&l.w)];
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("a tile laid"),
            color_attachments: &colours,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &l.deep,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
            }),
            ..Default::default()
        });
        p.set_pipeline(pack);
        for (g, group) in by.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        p.set_bind_group(3, &self.pack[slot], &[0]);
        p.set_stencil_reference(1);
        pieces(&mut p);
    }
    fn paint(&self, by: &By<'_>, encoder: &mut wgpu::CommandEncoder, ringed: &wgpu::RenderPipeline, slot: usize, ring: u32, tile: u32) {
        let view = |t: &wgpu::Texture| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: ring,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let into = [view(&self.kept[0]), view(&self.kept[1]), view(&self.kept[2])];
        let keep = wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store };
        let colours = into.each_ref().map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: keep }));
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a tile painted"), color_attachments: &colours, ..Default::default() });
        p.set_pipeline(ringed);
        for (g, group) in by.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        p.set_bind_group(3, &self.laid[slot].read, if self.laid[slot].sees { &[0] } else { &[] });
        let side = TILE as f32;
        p.set_viewport((tile % ACROSS) as f32 * side, (tile / ACROSS) as f32 * side, side, side, 0.0, 1.0);
        p.draw(0..3, 0..1);
    }
    /// All of it to be painted again: another season, another world's light on it.
    pub fn anew(&mut self) {
        self.each = [Ring::default(); RINGS];
    }
    /// Whether every ring is painted whole.
    pub fn whole(&self) -> bool {
        self.each.iter().all(|r| r.wanted().iter().all(|t| r.painted(*t) && !r.rough[Ring::slot(*t)]))
    }
    /// One of a ring's pictures read back (of `NAMES`: 0 its colours, 1 its shape), waited for: for tools and tests.
    pub fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue, ring: u32, which: usize) -> Result<Vec<u8>, String> {
        crate::pictures::read_layer(device, queue, &self.kept[which], ring)
    }
}

/// What a beat of the rings draws with.
pub struct By<'a> {
    pub queue: &'a wgpu::Queue,
    pub programs: &'a Programs,
    pub shared: &'a [wgpu::BindGroup; 3],
    pub data: &'a Data,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tile waits for the land it is painted from (ticket 92): none with the coarsest pieces underfoot, all once they are far, those near enough else.
    #[test]
    fn a_tile_waits_for_its_land() {
        let eye = [101.0, -57.0];
        let many = |k: usize, clear: f64| {
            let wide = f64::from(TILE) * point(k);
            let r = Ring { first: [0, 1].map(|c| ((eye[c] - half(k)) / wide).round() as i64), ..Ring::default() };
            r.wanted().iter().filter(|t| lies_within(**t, k, eye, clear)).count()
        };
        for k in 0..RINGS {
            assert_eq!([many(k, f64::NEG_INFINITY), many(k, -20.0), many(k, 0.0), many(k, 1000.0), many(k, f64::INFINITY)], [0, 0, 0, 16, 16], "ring {k}");
            let some = many(k, 1.2 * half(k));
            assert!(some > 0 && some < 16, "ring {k}: {some}");
        }
    }

    #[test]
    fn a_ring_holds_the_widest_part_painted_whole() {
        let mut r = Ring { first: [10, -3], ..Ring::default() };
        assert_eq!(r.held()[0], r.held()[1].map(|_| r.held()[0][0]), "nothing painted, nothing held");
        for t in r.wanted() {
            r.has[Ring::slot(t)] = Some(t);
        }
        assert_eq!(r.held(), [[0, 0], [4, 4]]);
        // One step on along x: the tiles of its new last column are those of its old first, to be painted again; the three before are held.
        r.first = [11, -3];
        assert_eq!(r.held(), [[0, 0], [3, 4]]);
        assert_eq!(r.wanted().iter().filter(|t| !r.painted(**t)).count(), 4);
        // Each tile has its own place, whatever the ring's.
        let mut slots: Vec<usize> = r.wanted().iter().map(|t| Ring::slot(*t)).collect();
        slots.sort_unstable();
        assert_eq!(slots, (0..16).collect::<Vec<_>>());
    }
}
