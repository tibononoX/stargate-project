//! The grass near, on the card: every tuft's numbers worked out once a frame (a pass of its own, before anything is drawn of them), then its blades
//! drawn off them, six a tuft; by bands, from near to far: the first's blades bend, the others' are plain.
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::data::Data;
use crate::programs::{Made, Programs};
use crate::groups::Groups;

/// A patch's tufts in the table: 128 a square metre, all of them shown to `WHOLE` m, then fewer the farther (`grass/tuft.wgsl` `there`), 32 at 20 m, which was
/// all there were (the owner, 2026-12-24: "we'll need denser grass (the real one, not the ground flat texture)"). Room for so many patches' numbers, and for
/// so many tufts'.
pub const TUFTS: usize = 2048;
pub const WHOLE: f64 = 5.0;
pub const PATCHES: usize = 1024;
pub const ROOM: usize = 1 << 18;
/// A patch's numbers, and a tuft's, in bytes.
pub const PATCH: usize = 48 * 4;
pub const TUFT: usize = 16 * 4;
/// The lists, as the shaders name them: the table of a patch's tufts, the patches in view, the bands, every tuft's numbers.
pub const TABLE: &str = "tuftTable";
pub const PATCHES_OF: &str = "patchesOf";
pub const BANDS: &str = "bands";
pub const TUFTS_OF: &str = "tuftsOf";
/// Where someone walks through it and went these last seconds (`world::moment::trodden`), as the shaders name it; how many places.
pub const TRODDEN: &str = "trodden";
pub const TRODDEN_PLACES: usize = 16;
/// How many bands.
pub const MANY: usize = 3;

/// Its lists and its blocks on the card, each so many bytes: a patch's tufts, the patches in view, the bands, every tuft's numbers (which its
/// blades read one a tuft), where someone walks through it.
pub(crate) fn lists() -> [(&'static str, usize, wgpu::BufferUsages); 5] {
    use wgpu::BufferUsages as U;
    [
        (TABLE, TUFTS * 16, U::STORAGE),
        (PATCHES_OF, PATCHES * PATCH, U::STORAGE),
        (BANDS, 64, U::UNIFORM),
        (TUFTS_OF, ROOM * TUFT, U::STORAGE | U::VERTEX),
        (TRODDEN, TRODDEN_PLACES * 16 + crate::caves::GAPS, U::UNIFORM),
    ]
}

/// The bands this frame: where each one's patches begin among those told, how many they are, how many tufts of each are worked out, where its
/// tufts' numbers begin.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
struct Bands {
    first: [u32; 4],
    count: [u32; 4],
    each: [u32; 4],
    from: [u32; 4],
}
#[derive(Default)]
pub struct Grass {
    /// A tuft's blades, bent then plain: their corners (seven numbers each), how many.
    meshes: Option<[(wgpu::Buffer, u32); 2]>,
    bands: Bands,
}
impl Grass {
    /// A tuft's blades given, bent and plain, and the table of a patch's tufts (four numbers each).
    pub fn give(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, data: &Data, blades: [&[f32]; 2], table: &[f32]) {
        let made = |corners: &[f32]| (device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("a tuft's blades"), contents: bytemuck::cast_slice(corners), usage: wgpu::BufferUsages::VERTEX }), (corners.len() / 7) as u32);
        self.meshes = Some(blades.map(made));
        // (Nobody walks in it till told.)
        self.tread(queue, data, &[]);
        if let Some(b) = data.buffers.get(TABLE) {
            queue.put(b, 0, bytemuck::cast_slice(&table[..table.len().min(4 * TUFTS)]));
        }
    }
    pub fn given(&self) -> bool {
        self.meshes.is_some()
    }
    /// The patches in view this frame, band after band (48 numbers each), and how many tufts of each band's patches are worked out. Those there is no
    /// room for are left out, the farthest first.
    pub fn tell(&mut self, queue: &crate::writes::Queue, data: &Data, patches: &[f32], bands: [(u32, u32); MANY]) {
        let (mut first, mut from) = (0u32, 0u32);
        self.bands = Bands::default();
        for (k, (count, each)) in bands.into_iter().enumerate() {
            let each = each.min(TUFTS as u32);
            let room = ((PATCHES as u32 - first).min(count), (ROOM as u32 - from).checked_div(each).unwrap_or(0));
            let count = room.0.min(room.1);
            (self.bands.first[k], self.bands.count[k], self.bands.each[k], self.bands.from[k]) = (first, count, each, from);
            first += count;
            from += count * each;
        }
        let told = &patches[..patches.len().min(first as usize * 48)];
        if let (Some(p), Some(b)) = (data.buffers.get(PATCHES_OF).filter(|_| !told.is_empty()), data.buffers.get(BANDS)) {
            queue.put(p, 0, bytemuck::cast_slice(told));
            queue.put(b, 0, bytemuck::bytes_of(&self.bands));
        }
    }
    /// Where someone walks through it now and went these last seconds: each place's x, its ground's height, z, how long ago (s; under 0, none),
    /// the first where they stand.
    pub fn tread(&self, queue: &crate::writes::Queue, data: &Data, trail: &[[f32; 4]]) {
        if let Some(b) = data.buffers.get(TRODDEN) {
            let mut all = [[0.0, 0.0, 0.0, -1.0]; TRODDEN_PLACES];
            all.iter_mut().zip(trail).for_each(|(to, p)| *to = *p);
            queue.put(b, 0, bytemuck::cast_slice(&all));
        }
    }
    /// How many tufts are worked out this frame.
    pub fn count(&self) -> u32 {
        (0..MANY).map(|k| self.bands.count[k] * self.bands.each[k]).sum()
    }
    /// Every tuft's numbers worked out for this frame.
    pub(crate) fn work(&self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, groups: &Groups) {
        let many = self.count();
        let (Some(Made::Runs(by)), Some((own, _))) = (programs.get("tufts", None), groups.own.get("tufts")) else { return };
        if many == 0 || self.meshes.is_none() {
            return;
        }
        let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("tufts"), timestamp_writes: None });
        for (g, group) in groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        p.set_pipeline(by);
        p.set_bind_group(3, own, &[]);
        p.dispatch_workgroups(many.div_ceil(64), 1, 1);
    }
    /// Its blades, band by band, off the tufts' numbers.
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>, data: &Data) {
        let (Some(meshes), Some(tufts)) = (&self.meshes, data.buffers.get(TUFTS_OF)) else { return };
        for k in 0..MANY {
            let many = u64::from(self.bands.count[k] * self.bands.each[k]);
            if many == 0 {
                continue;
            }
            let (corners, count) = &meshes[usize::from(k > 0)];
            let from = u64::from(self.bands.from[k]) * TUFT as u64;
            p.set_vertex_buffer(0, corners.slice(..));
            p.set_vertex_buffer(1, tufts.slice(from..from + many * TUFT as u64));
            p.draw(0..*count, 0..many as u32);
        }
    }
}

impl crate::scene::Scene {
    /// A tuft's blades, bent and plain, and the table of a patch's tufts, given once.
    pub fn grass_given(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, blades: [&[f32]; 2], table: &[f32]) {
        self.grass.give(device, queue, &self.data, blades, table);
    }
    /// The patches in view this frame, band after band, and how many tufts of each band's patches are worked out.
    pub fn grass_told(&mut self, queue: &crate::writes::Queue, patches: &[f32], bands: [(u32, u32); MANY]) {
        self.grass.tell(queue, &self.data, patches, bands);
    }
    /// Where someone walks through the grass and went these last seconds (`world::moment::trodden::Trail::told`).
    pub fn grass_trodden(&mut self, queue: &crate::writes::Queue, trail: &[[f32; 4]]) {
        self.grass.tread(queue, &self.data, trail);
    }
}
