//! The person one plays, on the card: his model's corners and triangles laid once, then each frame his bones' places (12 numbers a joint) in his
//! block, `prs`; drawn among the things where the view sees him, and into the sun's near map for his shadow (`person.wgsl`).
use base::bytemuck;
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::groups::Source;
use crate::programs::Made;

/// The block, as the shaders name it.
pub const BLOCK: &str = "prs";
/// So many joints at the most (forms::person::model `MOST_JOINTS`).
pub const JOINTS: usize = 72;

/// What he is told: a place for his numbers, by today's names.
pub fn put(block: &mut made::Person, name: &str, v: &[f32]) {
    crate::gate::lay(bytemuck::bytes_of_mut(block), made::Person::PARTS, name, v, false);
}

#[derive(Default)]
pub struct Person {
    corners: Option<wgpu::Buffer>,
    triangles: Option<wgpu::Buffer>,
    count: u32,
    /// Whose they are, by a number of the giver's own.
    whose: u8,
    /// So many more of him drawn where he is, in the view and in his shadow: what several people would cost the card, for a measure alone.
    pub more: u32,
    /// Whether he is here this frame, and in the view.
    here: bool,
    /// The eye his bones are told from, on the chart.
    eye: [f64; 3],
    shown: bool,
    /// How the sun's near map sees him, and what his shadow's program reads: made when he first casts it.
    cast: Option<(wgpu::Buffer, wgpu::BindGroup)>,
}
impl Person {
    /// As another scene has him on the card (`carried.rs`).
    pub(crate) fn hands(&mut self, from: &Person) {
        if from.corners.is_some() {
            (self.corners, self.triangles, self.count, self.whose, self.cast) = (from.corners.clone(), from.triangles.clone(), from.count, from.whose, None);
        }
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.shown {
            p.set_stencil_reference(crate::frame::OF_HIM);
            self.body(p);
        }
    }
    fn body(&self, p: &mut wgpu::RenderPass<'_>) {
        let (Some(corners), Some(triangles)) = (&self.corners, &self.triangles) else { return };
        p.set_vertex_buffer(0, corners.slice(..));
        p.set_index_buffer(triangles.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..self.count, 0, 0..1 + self.more);
    }
}

impl crate::scene::Scene {
    /// His model given: whose it is, its corners (36 bytes each: forms::person::model `BUFFER`) and its triangles; from then on his programs have their block.
    pub fn person_put(&mut self, device: &wgpu::Device, whose: u8, corners: &[u8], triangles: &[u16]) -> Result<(), String> {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let mut even = triangles.to_vec();
        even.resize(triangles.len().next_multiple_of(2), 0);
        self.person.corners = Some(buffer("his corners", corners, wgpu::BufferUsages::VERTEX));
        self.person.triangles = Some(buffer("his triangles", bytemuck::cast_slice(&even), wgpu::BufferUsages::INDEX));
        (self.person.count, self.person.whose) = (triangles.len() as u32, whose);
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
    pub fn person_is(&self, whose: u8) -> bool {
        self.person_has() && self.person.whose == whose
    }
    /// This frame: what he is told (none: he is not here), the eye his bones are told from, and whether the view sees him (else he still casts his shadow).
    pub fn person_told(&mut self, queue: &wgpu::Queue, now: Option<(&made::Person, [f64; 3])>, seen: bool) {
        (self.person.here, self.person.shown) = (now.is_some(), now.is_some() && seen);
        if let (Some((told, eye)), Some(b)) = (now, self.data.buffers.get(BLOCK)) {
            self.person.eye = eye;
            queue.write_buffer(b, 0, bytemuck::bytes_of(told));
        }
    }
    /// His shadow added to the sun's near map, just drawn again as the light sees by `see`: as he was last told.
    pub(crate) fn person_cast(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), encoder: &mut wgpu::CommandEncoder, onto: usize, see: &[f32; 16]) {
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
        queue.write_buffer(sees, 0, bytemuck::bytes_of(&from));
        let depth = wgpu::RenderPassDepthStencilAttachment { view: &suns.maps[onto], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("him in the sun's map"), depth_stencil_attachment: Some(depth), ..Default::default() });
        p.set_pipeline(program);
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        p.set_bind_group(3, group, &[0]);
        self.person.body(&mut p);
    }
}
