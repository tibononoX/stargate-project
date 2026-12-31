//! What presses down what grows, on the card (docs/rust-plan/16-flying-better/10-what-a-ship-presses-down.md): each ship's sole (`sim::craft::sole`), given with its model; then, each frame, the ships that
//! stand or hover low near the eye and the places they lay in. Read by the grass, near and far, and by what grows among it (draw/shaders/pressed.wgsl).
use base::bytemuck;

use crate::data::Data;

/// The block, and the soles, two layers a ship, as the shaders name them.
pub const BLOCK: &str = "presses_";
pub const SOLES: &str = "u_soles";
/// Each ship seen from above (`onland.wgsl`).
pub const OUTLINES: &str = "u_outlines";
/// How many are told; how many kinds of ship there is room for; a sole's places, across and along.
pub const PRESSES: usize = 16;
const KINDS: usize = 8;
pub const PLACES: [u32; 2] = [128, 256];

/// One of them: which kind of ship; where its foot is on the chart, m, and its own three ways there, port, up and nose; how far its way in is open; how much is left of its print, 0 to 1 (none: it is
/// there itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub kind: usize,
    pub at: [f64; 3],
    pub turn: [f64; 9],
    pub open: f64,
    pub left: Option<f32>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Told {
    at: [f32; 4],
    port: [f32; 4],
    up: [f32; 4],
    nose: [f32; 4],
    sole: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    round: [f32; 4],
    many: [f32; 4],
    each: [Told; PRESSES],
}
/// A sole's frame: its first place, how wide one is, m; how far from the ship's foot it goes; at which level of detail it was measured.
#[derive(Clone, Copy, Debug)]
struct Frame {
    from: [f64; 2],
    cell: f64,
    reach: f64,
    level: usize,
}
#[derive(Default)]
pub struct Soles {
    of: [Option<Frame>; KINDS],
    /// Whether the card was last told of none.
    none: bool,
}
impl Soles {
    /// A ship's frame as the landing's mark reads its outline: its first place, how many places a metre (0: not there), its layer.
    pub(crate) fn outline(&self, layer: f32) -> [f32; 4] {
        self.of.get(layer as usize).copied().flatten().map_or([0.0, 0.0, 0.0, layer], |f| [f.from[0] as f32, f.from[1] as f32, (1.0 / f.cell) as f32, layer])
    }
    /// Those another scene has, their picture handed over with them (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Soles) {
        self.of = from.of;
    }
    fn block(&self, all: impl Iterator<Item = Press>) -> Block {
        let mut to: Block = bytemuck::Zeroable::zeroed();
        let mut many = 0;
        let with = all.filter_map(|p| Some((p, (*self.of.get(p.kind)?)?)));
        for (slot, (p, f)) in to.each.iter_mut().zip(with) {
            let t = p.turn.map(|v| v as f32);
            *slot = Told {
                at: [p.at[0] as f32, p.at[1] as f32, p.at[2] as f32, (2 * p.kind) as f32],
                port: [t[0], t[1], t[2], p.open as f32],
                up: [t[3], t[4], t[5], p.left.unwrap_or(2.0)],
                nose: [t[6], t[7], t[8], f.reach as f32],
                sole: [f.from[0] as f32, f.from[1] as f32, (1.0 / f.cell) as f32, 0.0],
            };
            many += 1;
        }
        to.many[0] = many as f32;
        // (All of them in one round: most of what grows is past it, and asks no more.)
        let told = &to.each[..many];
        let ends = |k: usize| told.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), t| (a.min(t.at[k] - t.nose[3]), b.max(t.at[k] + t.nose[3])));
        if many > 0 {
            let (x, z) = (ends(0), ends(2));
            to.round = [0.5 * (x.0 + x.1), 0.5 * (z.0 + z.1), 0.5 * (x.1 - x.0).hypot(z.1 - z.0), 0.0];
        }
        to
    }
}
/// The soles' picture, or the outlines', so many layers a ship: read only once a ship's is given.
fn picture(device: &wgpu::Device, (name, each): (&'static str, u32)) -> wgpu::TextureView {
    let d = wgpu::TextureDescriptor {
        label: Some(name),
        size: wgpu::Extent3d { width: PLACES[0], height: PLACES[1], depth_or_array_layers: each * KINDS as u32 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    device.create_texture(&d).create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}
/// Its block and its pictures, for a scene begun: nothing presses till it is told (`Scene::pressed`).
impl Data {
    pub(crate) fn pressed_begun(&mut self, device: &wgpu::Device) {
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Block>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        for of in [(SOLES, 2), (OUTLINES, 1)] {
            self.pictures.insert(of.0.into(), picture(device, of));
        }
    }
}
/// The block told of these.
fn tells(queue: &crate::writes::Queue, data: &Data, block: &Block) {
    if let Some(b) = data.buffers.get(BLOCK) {
        queue.put(b, 0, bytemuck::bytes_of(block));
    }
}

impl crate::scene::Scene {
    /// The soles another scene has on the card, handed over (`carried.rs`): whether any was not there yet.
    pub(crate) fn soles_from(&mut self, from: &crate::scene::Scene) -> bool {
        self.soles.hands(&from.soles);
        let mut new = false;
        for name in [SOLES, OUTLINES] {
            if let Some(p) = from.data.pictures.get(name).filter(|p| self.data.pictures.get(name) != Some(p)) {
                self.data.pictures.insert(name.into(), p.clone());
                new = true;
            }
        }
        new
    }
    /// A kind of ship's sole, measured on its model at a level of detail: its first place in its own frame, m, how wide one is, its places with its way in shut, then open. A coarser one than was given
    /// is left. Then it seen from above.
    pub fn sole_given(&mut self, queue: &crate::writes::Queue, (kind, level): (usize, usize), (from, cell): ([f64; 2], f64), layers: [&[u8]; 3]) {
        let Some(own) = self.soles.of.get_mut(kind).filter(|f| f.is_none_or(|f| f.level > level)) else { return };
        let ends = [0, 1].map(|k| from[k].abs().max((from[k] + cell * f64::from(PLACES[k])).abs()));
        *own = Some(Frame { from, cell, reach: ends[0].hypot(ends[1]), level });
        let kind = kind as u32;
        for (layer, (name, z)) in layers.into_iter().zip([(SOLES, 2 * kind), (SOLES, 2 * kind + 1), (OUTLINES, kind)]) {
            let Some(view) = self.data.pictures.get(name) else { return };
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: view.texture(), mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z }, aspect: wgpu::TextureAspect::All },
                layer,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * PLACES[0]), rows_per_image: Some(PLACES[1]) },
                wgpu::Extent3d { width: PLACES[0], height: PLACES[1], depth_or_array_layers: 1 },
            );
        }
    }
    /// What presses this frame, the most to be told first; those past the room, and those whose sole is not there yet, left out.
    pub fn pressed(&mut self, queue: &crate::writes::Queue, all: impl Iterator<Item = Press>) {
        let block = self.soles.block(all);
        let none = block.many[0] == 0.0;
        if !(none && self.soles.none) {
            tells(queue, &self.data, &block);
        }
        self.soles.none = none;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    fn soles() -> Soles {
        let mut s = Soles::default();
        s.of[1] = Some(Frame { from: [-4.0, -8.0], cell: 0.0625, reach: 9.0, level: 3 });
        s
    }
    fn at(kind: usize, x: f64, left: Option<f32>) -> Press {
        Press { kind, at: [x, 2.0, 0.0], turn: FLAT, open: 0.0, left }
    }

    /// Those whose sole is there are told, sixteen at the most; a ship itself apart from a print; all in the round they lie in.
    #[test]
    fn what_presses_is_told_with_its_sole() {
        let b = soles().block([at(0, 0.0, None), at(1, 10.0, None), at(1, -10.0, Some(0.4))].into_iter());
        assert_eq!((b.many[0], b.each[0].at, b.each[0].up[3], b.each[1].up[3]), (2.0, [10.0, 2.0, 0.0, 2.0], 2.0, 0.4));
        assert!(b.round[0] == 0.0 && b.round[2] >= 19.0 && b.each[0].sole == [-4.0, -8.0, 16.0, 0.0]);
        assert_eq!(soles().block((0..40).map(|k| at(1, f64::from(k), None))).many[0], PRESSES as f32);
        assert_eq!(soles().block([].into_iter()).many[0], 0.0);
    }
    /// The block and the soles as the shaders have them.
    #[test]
    fn the_shaders_read_as_many() {
        let (block, sole) = (include_str!("../shaders/pressing.wgsl"), include_str!("../shaders/pressed.wgsl"));
        assert!(block.contains(&format!("each: array<Press, {PRESSES}>")) && block.contains(&format!("vec2f({}.0, {}.0)", PLACES[0], PLACES[1])));
        assert!(block.contains(&format!("var<uniform> {BLOCK}: ")) && sole.contains(&format!("var {SOLES}: ")));
        // (Whatever draws what grows reads it, its shadow too.)
        let reads = |base: &str| crate::bound::made::PROGRAMS.iter().filter(|p| p.name.split('.').next() == Some(base)).any(|p| p.own.iter().any(|b| b.name == SOLES));
        assert!(["blades", "cards", "sown", "sown_early", "sownFar", "sownShade"].iter().all(|b| reads(b)));
    }
}
