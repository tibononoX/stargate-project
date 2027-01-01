//! The gate, on the card: its model's four pieces (a ninth of its frame, that ninth's side, its ring of signs, a ninth of its back) laid once, each
//! drawn as many times as it goes round; then the lines engraved in them, four corners a line. What it is told each frame is one block: its front's
//! numbers and its back's, then each thing drawn's own (`gate.wgsl`).
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::programs::Made;

/// The block, as the shaders name it; so many things are drawn at the most.
pub const BLOCK: &str = "gatesOf";
pub const DRAWN: usize = 28;
/// The fours its ring's signs' lights are told in.
pub const SIGN_FOURS: usize = 10;
/// A corner's numbers, and a line's with its neighbours' (forms::gate `CORNER`, `JOINED`).
const CORNER: usize = 9;
const LINE: usize = 15;

/// What the gate is told: its front's and its back's; each thing drawn's turn (cosine, sine) and its chevron's slide (its V's, its wedge's); which
/// ninth it is, how its chevron is lit, which side it is of (1 the front, 0 the back); how bright each sign of its ring glows, by its slot.
#[derive(Clone, Copy, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
#[repr(C)]
pub struct Told {
    pub front: made::Gate,
    pub back: made::Gate,
    pub turned: [[f32; 4]; DRAWN],
    pub which: [[f32; 4]; DRAWN],
    pub signs: [[f32; 4]; SIGN_FOURS],
}

impl Told {
    /// A uniform's numbers written where a side's block has them, by today's name. (Its place, four columns of three, is a whole matrix here; how deep
    /// it is carved has the name `u_carved`: tools/today/modules.mjs.)
    pub fn put(&mut self, back: bool, name: &str, v: &[f32]) {
        let name = if name == "u_relief" { "u_carved" } else { name };
        lay(bytemuck::bytes_of_mut(if back { &mut self.back } else { &mut self.front }), made::Gate::PARTS, name, v, name == "u_place");
    }
}
/// A uniform's numbers written where a block has them, by its name there; `place`: four columns of three, a whole matrix in the block (its
/// fourth row plain). Nothing where the block has no such name.
pub(crate) fn lay(bytes: &mut [u8], parts: &[base::num::Part], name: &str, v: &[f32], place: bool) {
    let Some(&base::num::Part { at, each, many, step, whole, .. }) = parts.iter().find(|p| p.name == name) else { return };
    let mut write = |to: usize, x: f32| {
        let four = if whole { (x as i32).to_le_bytes() } else { x.to_le_bytes() };
        if let Some(b) = bytes.get_mut(to..to + 4) {
            b.copy_from_slice(&four);
        }
    };
    if place {
        for (c, column) in v.chunks_exact(3).enumerate() {
            for (r, x) in column.iter().enumerate() {
                write(at + (c * 4 + r) * 4, *x);
            }
            write(at + (c * 4 + 3) * 4, if c == 3 { 1.0 } else { 0.0 });
        }
        return;
    }
    for (k, x) in v.iter().enumerate().take(each * many) {
        write(at + k / each * step + k % each * 4, *x);
    }
}

/// A piece as its model has it: its corners, its triangles, its lines (forms::gate `joined`); and as how many of those drawn it stands, the first of them.
pub struct Piece<'a> {
    pub corners: &'a [f32],
    pub triangles: &'a [u16],
    pub lines: &'a [f32],
    pub first: u32,
    pub many: u32,
}
#[derive(Clone)]
struct Laid {
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    count: u32,
    /// Its lines, once for each time it is drawn, each with which that is.
    lines: wgpu::Buffer,
    cut: u32,
    first: u32,
    many: u32,
}

/// Which lines are drawn: those of the front (the ninths', the ring's), of the sides, of the back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cuts {
    pub front: bool,
    pub side: bool,
    pub back: bool,
}

/// A gate as it is kept on the card: its pieces, the numbers of those drawn, its block, the waves its water throws. Made on any thread, then given to
/// whichever scene draws its world, as often as one does (`Scene::gate_given`).
#[derive(Clone)]
pub struct Kept {
    pieces: Vec<Laid>,
    numbers: wgpu::Buffer,
    block: wgpu::Buffer,
    waves: wgpu::TextureView,
}

#[derive(Default)]
pub struct Gate {
    /// Its pieces, in the order they are drawn: the ninth, its side, the ring, the back.
    pieces: Vec<Laid>,
    /// The numbers of those drawn, one after another.
    numbers: Option<wgpu::Buffer>,
    /// How many small lamps the card has been told.
    lamps: f32,
    /// Its light, and the lamp one carries, as the card was last told them.
    lit: Same,
    carried: Same,
    /// Whether it stands here this frame, whether it is drawn, and which of its lines.
    here: bool,
    shown: bool,
    /// How the sun's near map sees it, as a draw's own block, and what its shadow's program reads: made when it is first cast.
    cast: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    cuts: Cuts,
}
/// Numbers told only as they change: each telling makes a buffer of its own to go through, some 20 us however few they are, and a lamp that is out is the same
/// each frame.
#[derive(Default)]
struct Same(Option<(wgpu::Buffer, Vec<f32>)>);
impl Same {
    fn tell(&mut self, queue: &crate::writes::Queue, to: &wgpu::Buffer, numbers: &[f32]) {
        match &mut self.0 {
            Some((b, last)) if b == to && last == numbers => return,
            Some((b, last)) if b == to => {
                last.clear();
                last.extend_from_slice(numbers);
            }
            other => *other = Some((to.clone(), numbers.to_vec())),
        }
        queue.put(to, 0, bytemuck::cast_slice(numbers));
    }
}
impl Kept {
    /// Of these pieces, in the order they are drawn.
    pub fn of(device: &wgpu::Device, queue: &crate::writes::Queue, pieces: &[Piece]) -> Kept {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        let numbers: Vec<f32> = (0..DRAWN).map(|i| i as f32).collect();
        let numbers = buffer("the gate's drawn", bytemuck::cast_slice(&numbers), wgpu::BufferUsages::VERTEX);
        debug_assert!(pieces.iter().all(|p| p.corners.len() % CORNER == 0 && (p.first + p.many) as usize <= DRAWN));
        let pieces = pieces
            .iter()
            .map(|p| {
                let each = p.lines.chunks_exact(LINE);
                let cut = each.len() as u32 * p.many;
                let lines: Vec<f32> = (0..p.many).flat_map(|k| each.clone().flat_map(move |l| l.iter().copied().chain([(p.first + k) as f32]))).collect();
                // (An empty list has no room on the card: one line's, never drawn.)
                let lines = if lines.is_empty() { vec![0.0; LINE + 1] } else { lines };
                let mut triangles: Vec<u16> = p.triangles.to_vec();
                triangles.resize(triangles.len().next_multiple_of(2), 0);
                Laid {
                    corners: buffer("a gate's corners", bytemuck::cast_slice(p.corners), wgpu::BufferUsages::VERTEX),
                    triangles: buffer("a gate's triangles", bytemuck::cast_slice(&triangles), wgpu::BufferUsages::INDEX),
                    count: p.triangles.len() as u32,
                    lines: buffer("a gate's lines", bytemuck::cast_slice(&lines), wgpu::BufferUsages::VERTEX),
                    cut,
                    first: p.first,
                    many: p.many,
                }
            })
            .collect();
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Told>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
        Kept { pieces, numbers, block: device.create_buffer(&d), waves: crate::gate_waves::picture(device, queue) }
    }
}
impl Gate {
    /// This frame: what it is told and which of its lines are drawn (none: there is none here); `seen`: whether it is in the view (out of it, it
    /// still casts its shadow).
    pub fn tell(&mut self, queue: &crate::writes::Queue, data: &Data, now: Option<(&Told, Cuts)>, seen: bool) {
        (self.here, self.shown) = (now.is_some(), now.is_some() && seen);
        let (Some((told, cuts)), Some(b)) = (now, data.buffers.get(BLOCK)) else { return };
        self.cuts = cuts;
        queue.put(b, 0, bytemuck::bytes_of(told));
    }
    /// How many triangles and lines of it are drawn this frame.
    pub fn count(&self) -> (u32, u32) {
        if !self.shown {
            return (0, 0);
        }
        let cut = |k: usize| self.pieces.get(k).map_or(0, |p| p.cut);
        let lines = if self.cuts.front { cut(0) + cut(2) } else { 0 } + if self.cuts.side { cut(1) } else { 0 } + if self.cuts.back { cut(3) } else { 0 };
        (self.pieces.iter().map(|p| p.count / 3 * p.many).sum(), lines)
    }
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.shown {
            self.faces(p);
        }
    }
    fn faces(&self, p: &mut wgpu::RenderPass<'_>) {
        let Some(numbers) = &self.numbers else { return };
        for piece in &self.pieces {
            p.set_vertex_buffer(0, piece.corners.slice(..));
            p.set_vertex_buffer(1, numbers.slice(u64::from(piece.first) * 4..u64::from(piece.first + piece.many) * 4));
            p.set_index_buffer(piece.triangles.slice(..), wgpu::IndexFormat::Uint16);
            p.draw_indexed(0..piece.count, 0, 0..piece.many);
        }
    }
    /// Its lines: the ninths' and the ring's, the sides', the back's, as today's draws them.
    pub(crate) fn cut(&self, p: &mut wgpu::RenderPass<'_>) {
        if !self.shown {
            return;
        }
        let Cuts { front, side, back } = self.cuts;
        for (k, _) in [front, side, front, back].iter().enumerate().filter(|(_, on)| **on) {
            let order = [0, 2, 1, 3];
            let Some(piece) = order.get(k).and_then(|k| self.pieces.get(*k)).filter(|p| p.cut > 0) else { continue };
            p.set_vertex_buffer(0, piece.lines.slice(..));
            p.draw(0..4, 0..piece.cut);
        }
    }
}

impl crate::scene::Scene {
    /// The gate given, and its DHD if there is one, as they are kept on the card: from then on their programs have their blocks and their pictures.
    pub fn gate_given(&mut self, device: &wgpu::Device, gate: &Kept, dhd: Option<&crate::dhd::Kept>) -> Result<(), String> {
        (self.gate.pieces, self.gate.numbers, self.gate.cast) = (gate.pieces.clone(), Some(gate.numbers.clone()), None);
        self.data.buffers.insert(BLOCK.into(), gate.block.clone());
        self.data.bytes += gate.block.size();
        self.data.pictures.insert(crate::gate_waves::NAME.into(), gate.waves.clone());
        if let Some(dhd) = dhd {
            self.dhd_kept(dhd);
        }
        self.worn_held(device);
        self.regroup(device)
    }
    /// Whether they are, in the numbers it has now.
    pub fn gate_has(&self) -> bool {
        !self.gate.pieces.is_empty() && self.data.buffers.contains_key(BLOCK)
    }
    /// The gate's light on what is round it, this frame: its block's numbers in their order (`Gate_`).
    pub fn gate_light(&mut self, queue: &crate::writes::Queue, numbers: &[f32]) {
        if let Some(buffer) = self.data.buffers.get("gate_") {
            self.gate.lit.tell(queue, buffer, numbers);
        }
    }
    /// The small lamps, with the new light (`sim::lamps`), each frame while there is any: where the boxes of the ground they light begin, each lamp, each box's own.
    pub fn small_lamps(&mut self, queue: &crate::writes::Queue, (by, lamps, boxes): ([f32; 4], &[f32], &[[u32; 4]])) {
        use core::mem::offset_of;
        let Some(buffer) = self.data.buffers.get("gate_") else { return };
        // (None, and none before: the lists are as they were, and nothing reads them.)
        if by[3] == 0.0 && self.gate.lamps == 0.0 {
            return;
        }
        self.gate.lamps = by[3];
        queue.put(buffer, offset_of!(made::Gate_, lampsBy_) as u64, bytemuck::bytes_of(&by));
        if by[3] > 0.0 {
            queue.put(buffer, offset_of!(made::Gate_, lampsAre_) as u64, bytemuck::cast_slice(&lamps[..8 * by[3] as usize]));
            queue.put(buffer, offset_of!(made::Gate_, lampsIn_) as u64, bytemuck::cast_slice(boxes));
        }
    }
    /// His flashlight, or the jumper's headlight, on what is round it this frame: its block's numbers in their order (`Torch_`; `sim::torch`).
    pub fn torch_light(&mut self, queue: &crate::writes::Queue, numbers: &[f32; 20]) {
        if let Some(buffer) = self.data.buffers.get("torch_") {
            self.gate.carried.tell(queue, buffer, numbers);
        }
    }
    /// The lips of soil round the rocks near (`Mounds_`; `desk::lips`), told when they change.
    pub fn lips_told(&self, queue: &crate::writes::Queue, block: &made::Mounds_) {
        if let Some(buffer) = self.data.buffers.get("mounds_") {
            queue.put(buffer, 0, bytemuck::bytes_of(block));
        }
    }
    /// This frame's gate: `Gate::tell`.
    pub fn gate_told(&mut self, queue: &crate::writes::Queue, now: Option<(&Told, Cuts)>, seen: bool) {
        self.gate.tell(queue, &self.data, now, seen);
    }
    /// The gate's shadow added to the sun's near map, just drawn again as the light sees by `see`: where it stands, as it was last told. Nothing
    /// where there is none, or before the maps or its program are there.
    pub(crate) fn gate_cast(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), encoder: &mut wgpu::CommandEncoder, onto: usize, see: &[f32; 16]) {
        const NAME: &str = "gateshade";
        let (Some(suns), Some(Made::Draws(program)), true) = (&self.suns, self.programs.get(NAME, None), self.gate.here && self.gate_has()) else { return };
        if self.gate.cast.is_none() {
            let d = wgpu::BufferDescriptor { label: Some("how the light sees the gate"), size: size_of::<made::Draw>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
            let sees = device.create_buffer(&d);
            let (Some(layout), Some(binds)) = (self.programs.own.get(NAME), self.programs.binds.get(NAME)) else { return };
            let Ok(group) = Source { data: &self.data, pictures: None, draws: Some(&sees), own: None, numbers: &[], but: &[] }.group(device, NAME, layout, binds) else { return };
            self.gate.cast = Some((sees, group));
        }
        let Some((sees, group)) = &self.gate.cast else { return };
        queue.put(sees, 0, bytemuck::bytes_of(see));
        let depth = wgpu::RenderPassDepthStencilAttachment { view: &suns.maps[onto], depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }), stencil_ops: None };
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("the gate in the sun's map"), depth_stencil_attachment: Some(depth), ..Default::default() });
        p.set_pipeline(program);
        for (g, shared) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, shared, &[]);
        }
        p.set_bind_group(3, group, &[0]);
        self.gate.faces(&mut p);
    }
}
