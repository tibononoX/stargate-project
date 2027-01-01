//! The caves near, on the card (rust/docs/systems/caves-made.md; docs/rust-plan/27-caves.md, C3): each its walls' mesh, given once as it is made, and what it is told each
//! frame, where it lies and what it is painted as. Drawn with what stands on the land, before the land's colour.
//! The hole in the land (C4): the land is drawn whole, as it was; the sheet of it over a cave's mouth is then drawn over it, marking where it is the nearest (`caveLid`), and
//! there the land is taken away again, its depth and its mark (`caveHole`): the cave's walls lie behind. What of the land stands behind that and not over the opening is
//! then drawn there (`cavePack`, ticket 298).
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

/// Their list, as the shaders name it (`cave.wgsl`); so many at once at the most.
pub const BLOCK: &str = "cavesOf";
pub const MOST: usize = 4;
/// The mark of the land over their mouths, till it is taken away; what stays of it then (its two lowest bits none: no land); and once other land is there.
const MARK: u32 = 0xa0;
pub(crate) const TAKEN: u32 = 0x20;
pub(crate) const AGAIN: u32 = TAKEN | 1;

/// A wall's corner: where it is in the cave, m; its way out, into the cave, and how far it may wander from where it was cut, 0 to 1; the way out of all that meets
/// there, and whether it wanders down to a hand's width (1) or sways alone (0); how much of the sky it sees, 0 to 1; how much land lies over it, m.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Corner {
    pub at: [f32; 3],
    pub out: [i8; 4],
    pub soft: [i8; 4],
    pub sky: f32,
    pub over: f32,
}
/// A way, and a share, as a corner has them.
pub fn small([x, y, z]: [f32; 3], more: f32) -> [i8; 4] {
    [x, y, z, more].map(|c| (127.0 * c.clamp(-1.0, 1.0)).round() as i8)
}
/// So many joints of its beds told, four by four (`cave.wgsl` `ends`).
pub const ENDS: usize = 32;
/// What one is told (`cave.wgsl` `CaveOf`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Told {
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub back: [f32; 4],
    pub at: [f32; 4],
    pub rock: [f32; 4],
    pub dust: [f32; 4],
    pub how: [f32; 4],
    /// How fast its beds climb along its x and its z; the first layer of its own rock's pictures (none: under 0), how wet it is; where each of its beds begins.
    pub beds: [f32; 4],
    pub ends: [[f32; 4]; ENDS],
    /// Its mouth and a hole in its roof (none: noughts), each an oval: its middle, its two ways.
    pub open: [[[f32; 4]; 3]; 2],
    /// The land round its mouth: its cover's number, whether it is in the south; its world's two mosses (none: under 0).
    pub land: [f32; 4],
    /// What of it is open, seen from over it.
    pub gaps: [Gap; 2],
}
/// Where the grass is left out over one, told after whoever walks through it (`tufts.wgsl` `Gap`): where it lies on the chart (its x and z), where along the cave
/// it begins and how far apart its sides are told, m (0: none there); its two ways on the chart, across and along; how far it reaches to each side.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Gap {
    pub at: [f32; 4],
    pub way: [f32; 4],
    pub sides: [[f32; 2]; 32],
}
pub(crate) const GAPS: usize = 2 * MOST * size_of::<Gap>();
/// A mesh on the card; from afar the first `far` of its triangles' corners' numbers are drawn, near the rest.
#[derive(Clone)]
struct Laid {
    corners: wgpu::Buffer,
    faces: wgpu::Buffer,
    far: u32,
    count: u32,
}
/// A cave's walls on the card, and the land over what of it is open, made on any thread that has it.
#[derive(Clone)]
pub struct Walls {
    walls: Laid,
    lid: Option<Laid>,
}
impl Walls {
    /// (`faces`: as it was cut, `fine`: the same cut finer, both of `corners`.)
    pub fn of(device: &wgpu::Device, (corners, faces, fine): (&[Corner], &[[u32; 3]], &[[u32; 3]]), (over, lid): (&[[f32; 3]], &[[u32; 3]])) -> Walls {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let laid = |corners: &[u8], faces: &[[u32; 3]], far: usize| Laid {
            corners: buffer("a cave's corners", corners, wgpu::BufferUsages::VERTEX),
            faces: buffer("a cave's triangles", bytemuck::cast_slice(faces), wgpu::BufferUsages::INDEX),
            far: 3 * far as u32,
            count: 3 * faces.len() as u32,
        };
        let both = [faces, fine].concat();
        Walls { walls: laid(bytemuck::cast_slice(corners), &both, faces.len()), lid: (!lid.is_empty()).then(|| laid(bytemuck::cast_slice(over), lid, lid.len())) }
    }
}

/// Those there are, each at its number; which are drawn this frame, and which of them as they are near, a bit each.
#[derive(Default)]
pub struct Caves {
    walls: [Option<Walls>; MOST],
    drawn: u32,
    near: u32,
    which: Option<wgpu::Buffer>,
}
impl Caves {
    pub(crate) fn drawn(&self) -> bool {
        self.drawn != 0
    }
    /// Their walls, or the lids over them.
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, base: &str) {
        let Some(which) = &self.which else { return };
        p.set_stencil_reference(MARK);
        for (k, w) in self.walls.iter().enumerate().filter(|(k, _)| self.drawn >> k & 1 == 1) {
            let Some(w) = w.as_ref().and_then(|w| if base == "cave" { Some(&w.walls) } else { w.lid.as_ref() }) else { continue };
            p.set_vertex_buffer(0, w.corners.slice(..));
            p.set_vertex_buffer(1, which.slice(..));
            p.set_index_buffer(w.faces.slice(..), wgpu::IndexFormat::Uint32);
            let faces = if self.near >> k & 1 == 1 && w.count > w.far { w.far..w.count } else { 0..w.far };
            p.draw_indexed(faces, 0, k as u32..k as u32 + 1);
        }
    }
}

impl crate::scene::Scene {
    /// Their list made, on this card: once, before the first cave's frame.
    pub fn caves_put(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: (MOST * size_of::<Told>()) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        let count: [u32; MOST] = core::array::from_fn(|k| k as u32);
        self.caves.which = Some(device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("which cave"), contents: bytemuck::cast_slice(&count), usage: wgpu::BufferUsages::VERTEX }));
        self.regroup(device)
    }
    pub fn caves_has(&self) -> bool {
        self.caves.which.is_some()
    }
    /// Where the grass is left out over them.
    pub fn caves_gapped(&mut self, queue: &crate::writes::Queue, gaps: &[[Gap; 2]; MOST]) {
        if let Some(b) = self.data.buffers.get(crate::grass::TRODDEN) {
            queue.put(b, crate::grass::TRODDEN_PLACES as u64 * 16, bytemuck::cast_slice(gaps));
        }
    }
    /// One's walls given, at its number, or taken away.
    pub fn cave_walls(&mut self, at: usize, walls: Option<Walls>) {
        self.caves.walls[at] = walls;
    }
    /// This frame's: what each is told, at its number, and whether it is near (none: not drawn).
    pub fn caves_told(&mut self, queue: &crate::writes::Queue, told: &[Option<(Told, bool)>; MOST]) {
        (self.caves.drawn, self.caves.near) = (0, 0);
        let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.caves.which.is_some()) else { return };
        for (k, t) in told.iter().enumerate() {
            if let Some((t, near)) = t {
                queue.put(b, (k * size_of::<Told>()) as u64, bytemuck::bytes_of(t));
                self.caves.drawn |= 1 << k;
                self.caves.near |= u32::from(*near) << k;
            }
        }
    }
}
