//! What would grow in the cells of the far tiles of trees, worked out by the card (docs/rust-plan/14-finishing-the-game/far-trees-on-the-card.md): by the
//! rule the processor has the near ones by (`world::patch::stand`, pass/sprouts.wgsl). A tile told is worked out in this beat or one of the next, copied back,
//! and taken once it is there: no beat waits for the card.
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use base::bytemuck;
use world::given::{Frame, Lattices};
use world::patch::trees::{BORDER, TILE};
use world::tiles::TileKey;

use crate::bound::What;
use crate::bound::made::SHARED;
use crate::groups::Source;
use crate::programs::Made;
use crate::scene::Scene;

/// What the program writes into, as it names it; the program.
const LIST: &str = "sproutsOf";
const BY: &str = "sprouts";
/// A tile's cells along a side, those round it with them; how many of them a run works out.
const ACROSS: u32 = (TILE + 2 * BORDER) as u32;
const RUN: u32 = 8;
const BYTES: u64 = (ACROSS * ACROSS) as u64 * size_of::<Cell>() as u64;

/// A cell as the rule leaves it (`world::patch::stand::Cell`).
pub type Cell = [u32; 4];

/// Where a tile is: nothing there; told, to be worked out; its orders given; its answer asked for; there; lost, the card having refused it.
const FREE: u8 = 0;
const TOLD: u8 = 1;
const SENT: u8 = 2;
const THERE: u8 = 3;
const LOST: u8 = 4;
const ASKED: u8 = 5;

/// A tile being worked out, and its room on the card (two lists of 100 kB), kept for the next.
struct One {
    /// Whose it is; none: free, or no longer wanted and free as soon as it is there.
    of: Option<u64>,
    state: Arc<AtomicU8>,
    frame: wgpu::Buffer,
    lattices: wgpu::Buffer,
    cells: wgpu::Buffer,
    back: wgpu::Buffer,
    /// Its tile's numbers, its list: none once the scene's own are bound anew.
    groups: Option<[wgpu::BindGroup; 2]>,
}
impl One {
    fn new(device: &wgpu::Device) -> One {
        use wgpu::BufferUsages as U;
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        One {
            of: None,
            state: Arc::default(),
            frame: buffer("a tile of trees' frame", size_of::<Frame>() as u64, U::UNIFORM | U::COPY_DST),
            lattices: buffer("a tile of trees' lattices", size_of::<Lattices>() as u64, U::UNIFORM | U::COPY_DST),
            cells: buffer(LIST, BYTES, U::STORAGE | U::COPY_SRC),
            back: buffer("what grows there, read", BYTES, U::MAP_READ | U::COPY_DST),
            groups: None,
        }
    }
    fn is(&self, state: u8) -> bool {
        self.state.load(Ordering::Acquire) == state
    }
    /// Its answer taken, and its room free again.
    fn taken<T>(&mut self, take: impl FnOnce(Option<&[Cell]>) -> T) -> T {
        let out = if self.is(THERE) {
            let out = match self.back.slice(..).get_mapped_range() {
                Ok(data) => take(Some(bytemuck::cast_slice(&data))),
                Err(_) => take(None),
            };
            self.back.unmap();
            out
        } else {
            take(None)
        };
        self.state.store(FREE, Ordering::Release);
        self.of = None;
        out
    }
}

#[derive(Default)]
pub struct Sprouts(Vec<One>);
impl Sprouts {
    /// Whether that tile was told and its answer not taken yet.
    pub fn asked(&self, of: u64) -> bool {
        self.0.iter().any(|s| s.of == Some(of))
    }
    /// A tile's answer, once it is there: its cells, row after row, those round it with them; none where the card refused it.
    pub fn take<T>(&mut self, of: u64, take: impl FnOnce(Option<&[Cell]>) -> T) -> Option<T> {
        let s = self.0.iter_mut().find(|s| s.of == Some(of) && (s.is(THERE) || s.is(LOST)))?;
        Some(s.taken(take))
    }
    /// None of those told wanted any more: another world's.
    pub fn let_go(&mut self) {
        for s in &mut self.0 {
            s.of = None;
            let _ = s.state.compare_exchange(TOLD, FREE, Ordering::AcqRel, Ordering::Acquire);
        }
    }
    /// What the scene binds is bound anew.
    pub(crate) fn unbound(&mut self) {
        self.0.iter_mut().for_each(|s| s.groups = None);
    }
}

impl Scene {
    /// Whether the card may work tiles out: its world's land is there, and the program.
    pub fn sprouts_able(&self) -> bool {
        self.ground.is_some() && matches!(self.programs.get(BY, None), Some(Made::Runs(_)))
    }
    /// A tile to be worked out, by its numbers, its rim's first cell its first, and the land's squares it reads (`Grower::told`). False: some of these are not on the card.
    pub fn sprout(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), of: u64, (frame, lattices, reads): (&Frame, &Lattices, &[TileKey])) -> bool {
        if !self.sprouts_able() || !self.ground.as_ref().is_some_and(|g| reads.iter().all(|k| g.squares.has(*k))) {
            return false;
        }
        let all = &mut self.trees.sprouts.0;
        let k = all.iter().position(|s| s.of.is_none() && s.is(FREE)).unwrap_or_else(|| {
            all.push(One::new(device));
            all.len() - 1
        });
        let s = &mut all[k];
        queue.put(&s.frame, 0, bytemuck::bytes_of(frame));
        queue.put(&s.lattices, 0, bytemuck::bytes_of(lattices));
        s.of = Some(of);
        s.state.store(TOLD, Ordering::Release);
        true
    }
    /// A beat: no more than `most` of those told worked out.
    pub fn sprouts_worked(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), most: usize) {
        // (Those no longer wanted that have come since: free.)
        for s in self.trees.sprouts.0.iter_mut().filter(|s| s.of.is_none() && (s.is(THERE) || s.is(LOST))) {
            s.taken(|_| ());
        }
        let Some(Made::Runs(by)) = self.programs.get(BY, None) else { return };
        if !self.trees.sprouts.0.iter().any(|s| s.is(TOLD)) {
            return;
        }
        let of = Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] };
        let (Some(layout), Some(binds)) = (self.programs.own.get(BY), self.programs.binds.get(BY)) else { return };
        // (A draw's block is among what it binds, unread.)
        let at: &[u32] = if binds.iter().any(|b| b.what == What::Draw) { &[0] } else { &[] };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("what grows far off") });
        let mut sent = 0;
        for s in self.trees.sprouts.0.iter_mut().filter(|s| s.is(TOLD)).take(most) {
            if s.groups.is_none() {
                let frame = Source { own: Some([&s.frame, &s.lattices]), ..of }.group(device, "a tile of trees", &self.programs.shared[0], SHARED[0]);
                let list = Source { numbers: &[(LIST, &s.cells)], ..of }.group(device, BY, layout, binds);
                s.groups = frame.and_then(|f| Ok([f, list?])).inspect_err(|e| eprintln!("the far trees by the card: {e}")).ok();
            }
            let Some([frame, list]) = &s.groups else {
                s.state.store(LOST, Ordering::Release);
                continue;
            };
            {
                let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(BY), timestamp_writes: None });
                p.set_pipeline(by);
                p.set_bind_group(0, frame, &[]);
                p.set_bind_group(1, &self.groups.shared[1], &[]);
                p.set_bind_group(2, &self.groups.shared[2], &[]);
                p.set_bind_group(3, list, at);
                p.dispatch_workgroups(ACROSS.div_ceil(RUN), ACROSS.div_ceil(RUN), 1);
            }
            encoder.copy_buffer_to_buffer(&s.cells, 0, &s.back, 0, BYTES);
            s.state.store(SENT, Ordering::Release);
            sent += 1;
        }
        if sent == 0 {
            return;
        }
        queue.send(encoder.finish());
        // (Asked for once the orders are sent: a list being read may be in none of them.)
        for s in self.trees.sprouts.0.iter().filter(|s| s.is(SENT)) {
            s.state.store(ASKED, Ordering::Release);
            let state = s.state.clone();
            s.back.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { THERE } else { LOST }, Ordering::Release));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The program works out as many cells as are copied back.
    #[test]
    fn as_many_as_the_program_s() {
        let text = include_str!("../shaders/pass/sprouts.wgsl");
        assert!(text.contains(&format!("const SPROUTS_ACROSS_: u32 = {ACROSS}u;")), "{ACROSS}");
        assert!(text.contains(&format!("@workgroup_size({RUN}, {RUN})")), "{RUN}");
    }
}
