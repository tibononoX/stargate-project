//! The person one plays, on the card: his model's corners and triangles laid once, then each frame his bones' places (12 numbers a joint) in his
//! block, `prs`; drawn among the things where the view sees him, and into the sun's near map for his shadow (`person.wgsl`).
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::groups::Source;
use crate::programs::Made;

/// The block, as the shaders name it.
pub const BLOCK: &str = "prs";
/// The picture of what he wears (forms::person::worn, `Picture`), as they name it.
pub const WORN: &str = "u_tailored";
/// So many joints at the most (forms::person::model `MOST_JOINTS`).
pub const JOINTS: usize = 72;

/// What he is told: a place for his numbers, by today's names.
pub fn put(block: &mut made::Person, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Person::PARTS, name, v, false);
}

/// How the view shows him: not at all; whole; through his own eyes, all of him but his head.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows {
    #[default]
    Not,
    Whole,
    OwnEyes,
}

#[derive(Default)]
pub struct Person {
    corners: Option<wgpu::Buffer>,
    triangles: Option<wgpu::Buffer>,
    count: u32,
    /// Which of his triangles' corners his own eyes see: all but his head's.
    own: Vec<core::ops::Range<u32>>,
    /// Whose they are, by a number of the giver's own; whose clothes the picture is of.
    whose: u64,
    wears: u64,
    /// So many more of him drawn where he is, in the view and in his shadow: what several people would cost the card, for a measure alone.
    pub more: u32,
    /// Whether he is here this frame, and in the view.
    here: bool,
    /// The eye his bones are told from, on the chart.
    eye: [f64; 3],
    shows: Shows,
    /// How the sun's near map sees him, and what his shadow's program reads: made when he first casts it.
    cast: Option<(wgpu::Buffer, wgpu::BindGroup)>,
}
impl Person {
    /// As another scene has him on the card (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Person) {
        if from.corners.is_some() {
            (self.corners, self.triangles, self.count, self.whose, self.wears, self.cast) = (from.corners.clone(), from.triangles.clone(), from.count, from.whose, from.wears, None);
            self.own.clone_from(&from.own);
        }
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        let all = 0..self.count;
        let seen = match self.shows {
            Shows::Not => return,
            Shows::Whole => core::slice::from_ref(&all),
            Shows::OwnEyes => &self.own[..],
        };
        p.set_stencil_reference(crate::frame::OF_HIM);
        self.body(p, seen);
    }
    fn body(&self, p: &mut wgpu::RenderPass<'_>, which: &[core::ops::Range<u32>]) {
        let (Some(corners), Some(triangles)) = (&self.corners, &self.triangles) else { return };
        p.set_vertex_buffer(0, corners.slice(..));
        p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
        for run in which {
            p.draw_indexed(run.clone(), 0, 0..1 + self.more);
        }
    }
}

impl Person {
    /// How the view shows him, as last told.
    pub fn shows(&self) -> Shows {
        self.shows
    }
}
impl crate::scene::Scene {
    /// The picture of what he wears given, whose it is by a number of the giver's own: a square of `side` dots a side, four bytes a dot, and its smaller sizes made here. Given before his model.
    pub fn person_wears(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), whose: u64, side: u32, dots: &[u8]) {
        if self.person.wears == whose && self.data.pictures.contains_key(WORN) {
            return;
        }
        let mut all = dots.to_vec();
        let (mut from, mut wide) = (0, side as usize);
        while wide > 4 {
            let half = wide / 2;
            for y in 0..half {
                for x in 0..half {
                    let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| from + ((2 * y + b) * wide + 2 * x + a) * 4);
                    let dot: [u8; 4] = core::array::from_fn(|k| (four.iter().map(|i| u32::from(all[i + k])).sum::<u32>().div_ceil(4)) as u8);
                    all.extend(dot);
                }
            }
            (from, wide) = (from + wide * wide * 4, half);
        }
        let d = wgpu::TextureDescriptor {
            label: Some(WORN),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            mip_level_count: (side / wide as u32).ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let picture = crate::pictures::laid(device, queue, &d, &all);
        if self.data.pictures.insert(WORN.into(), picture.create_view(&Default::default())).is_none() {
            self.data.bytes += all.len() as u64;
        }
        self.person.wears = whose;
    }
    /// His model given: whose it is, its corners (40 bytes each: forms::person::model `BUFFER`), its triangles and which of them his own eyes see; from then on his programs have their block.
    pub fn person_put(&mut self, device: &wgpu::Device, whose: u64, corners: &[u8], (triangles, own): (&[u16], Vec<core::ops::Range<u32>>)) -> Result<(), String> {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let mut even = triangles.to_vec();
        even.resize(triangles.len().next_multiple_of(2), 0);
        self.person.corners = Some(buffer("his corners", corners, wgpu::BufferUsages::VERTEX));
        self.person.triangles = Some(buffer("his triangles", bytemuck::cast_slice(&even), wgpu::BufferUsages::INDEX));
        (self.person.count, self.person.whose, self.person.own) = (triangles.len() as u32, whose, own);
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<made::Person>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        // (Another's in its place: the block is as large.)
        if self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d)).is_none() {
            self.data.bytes += d.size;
        }
        // (In the jumper he is lit as it is within: its block, there before there is one.)
        self.ship_block(device);
        self.person.cast = None;
        self.regroup(device)
    }
    /// Whether his model is, in the numbers the scene has now.
    pub fn person_has(&self) -> bool {
        self.person.corners.is_some() && self.data.buffers.contains_key(BLOCK)
    }
    /// Whether it is that one's.
    pub fn person_is(&self, whose: u64) -> bool {
        self.person_has() && self.person.whose == whose
    }
    /// This frame: what he is told (none: he is not here), the eye his bones are told from, and how the view shows him (he casts his shadow all the same).
    pub fn person_told(&mut self, queue: &crate::writes::Queue, now: Option<(&made::Person, [f64; 3])>, shows: Shows) {
        (self.person.here, self.person.shows) = (now.is_some(), if now.is_some() { shows } else { Shows::Not });
        if let (Some((told, eye)), Some(b)) = (now, self.data.buffers.get(BLOCK)) {
            self.person.eye = eye;
            queue.put(b, 0, bytemuck::bytes_of(told));
        }
    }
    /// His shadow added to the sun's near map, just drawn again as the light sees by `see`: as he was last told.
    pub(crate) fn person_cast(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), encoder: &mut wgpu::CommandEncoder, onto: usize, see: &[f32; 16]) {
        const NAME: &str = "personshade";
        let (Some(suns), Some(Made::Draws(program)), true) = (&self.suns, self.programs.get(NAME, None), self.person.here && self.person_has()) else { return };
        if self.person.cast.is_none() {
            let d = wgpu::BufferDescriptor { label: Some("how the light sees him"), size: size_of::<made::Draw>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            let sees = device.create_buffer(&d);
            let (Some(layout), Some(binds)) = (self.programs.own.get(NAME), self.programs.binds.get(NAME)) else { return };
            let Ok(group) = Source { data: &self.data, pictures: None, draws: Some(&sees), own: None, numbers: &[], but: &[] }.group(device, NAME, layout, binds) else { return };
            self.person.cast = Some((sees, group));
        }
        let Some((sees, group)) = &self.person.cast else { return };
        // (The light sees places on the chart, his are from the eye.)
        let mut from = *see;
        for i in 0..4 {
            from[12 + i] = (f64::from(see[12 + i]) + (0..3).map(|k| f64::from(see[4 * k + i]) * self.person.eye[k]).sum::<f64>()) as f32;
        }
        queue.put(sees, 0, bytemuck::bytes_of(&from));
        let depth = wgpu::RenderPassDepthStencilAttachment { view: &suns.maps[onto], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("him in the sun's map"), depth_stencil_attachment: Some(depth), ..Default::default() });
        p.set_pipeline(program);
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        p.set_bind_group(3, group, &[0]);
        self.person.body(&mut p, core::slice::from_ref(&(0..self.person.count)));
    }
}
