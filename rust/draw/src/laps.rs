//! The card's work of a frame that no pass of its list tells (`times.rs`): the land's pieces made, the near ground's rings, the land baked for afar, the
//! weather's map, the grass's numbers. The orders are cut in stretches, a mark at the end of each, an empty pass that writes the card's time: what a
//! stretch took is told by its name, whatever is in it, so that nothing of a frame's orders goes untold.
//!
//! Only by the queue that opens it (`Times::opens`, the window's own), and in the orders it was opened for: a job's queue, a picture with no window, tell
//! nothing. They are the queue's, and go with it: a thread keeps nothing of a card's (`writes.rs`).
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What a frame has made of the land one comes to, each stretch by its name: its pieces, their pages, the land drawn for its own shadows (its quarters), the near ground's
/// tiles, the land baked for afar (thousands of places worked out).
pub const PIECES: &str = "the land's pieces";
pub const PAGED: &str = "the land's pages";
pub const SHADOWS: &str = "the land's shadows";
pub const TILES: &str = "the near ground's tiles";
pub const BAKED: &str = "the land baked for afar";

/// So many marks a frame at the most.
pub(crate) const MOST: u32 = 24;

/// Each stretch told: its name, the mark it ends at (it begins at the one before), and how many of what it makes it made.
pub(crate) type Told = Vec<(&'static str, u32, f64)>;

struct Open {
    set: wgpu::QuerySet,
    /// Between a frame's orders begun and their end.
    on: bool,
    marks: u32,
    told: Told,
}
/// A queue's; a copy of it is the same one.
#[derive(Clone, Default)]
pub struct Laps(Arc<Mutex<Option<Open>>>);
impl Laps {
    fn held(&self) -> MutexGuard<'_, Option<Open>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// A frame's orders begun: what is marked in them from now on goes in that set, a mark at once.
    pub(crate) fn open(&self, set: &wgpu::QuerySet, encoder: &mut wgpu::CommandEncoder) {
        match &mut *self.held() {
            Some(o) if o.set == *set => {
                (o.on, o.marks) = (true, 0);
                o.told.clear();
            }
            o => *o = Some(Open { set: set.clone(), on: true, marks: 0, told: Told::with_capacity(MOST as usize) }),
        }
        self.begin(encoder);
    }
    /// A mark, nothing told of what came before it: passes that tell their own times.
    pub fn begin(&self, encoder: &mut wgpu::CommandEncoder) {
        self.mark(encoder, None);
    }
    /// What was ordered since the last mark, told by that name.
    pub fn lap(&self, encoder: &mut wgpu::CommandEncoder, name: &'static str) {
        self.lap_of(encoder, name, 0.0);
    }
    /// The same, `many` things made in it: what one of them takes is learned from it (`Times::made`).
    pub fn lap_of(&self, encoder: &mut wgpu::CommandEncoder, name: &'static str, many: f64) {
        self.mark(encoder, Some((name, many)));
    }
    /// What a frame made of the land one comes to, each kind by its own name, `many` of them.
    pub fn pieces(&self, encoder: &mut wgpu::CommandEncoder, many: usize) {
        self.lap_of(encoder, PIECES, many as f64);
    }
    pub fn paged(&self, encoder: &mut wgpu::CommandEncoder, many: usize) {
        self.lap_of(encoder, PAGED, many as f64);
    }
    pub fn shadows(&self, encoder: &mut wgpu::CommandEncoder, many: usize) {
        self.lap_of(encoder, SHADOWS, many as f64);
    }
    pub fn tiles(&self, encoder: &mut wgpu::CommandEncoder, many: usize) {
        self.lap_of(encoder, TILES, many as f64);
    }
    pub fn baked(&self, encoder: &mut wgpu::CommandEncoder, many: f64) {
        self.lap_of(encoder, BAKED, many);
    }
    /// All that `orders` puts there told by that name, as one: nothing in it is told apart.
    pub fn whole<T>(&self, encoder: &mut wgpu::CommandEncoder, name: &'static str, orders: impl FnOnce(&mut wgpu::CommandEncoder) -> T) -> T {
        self.begin(encoder);
        let was = self.held().as_mut().is_some_and(|o| std::mem::replace(&mut o.on, false));
        let done = orders(encoder);
        self.held().iter_mut().for_each(|o| o.on = was);
        self.lap(encoder, name);
        done
    }
    fn mark(&self, encoder: &mut wgpu::CommandEncoder, name: Option<(&'static str, f64)>) {
        let mut held = self.held();
        let Some(o) = held.as_mut().filter(|o| o.on && o.marks < MOST) else { return };
        let writes = wgpu::ComputePassTimestampWrites { query_set: &o.set, beginning_of_pass_write_index: Some(o.marks), end_of_pass_write_index: None };
        drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("a stretch timed"), timestamp_writes: Some(writes) }));
        o.told.extend(name.map(|(n, many)| (n, o.marks, many)));
        o.marks += 1;
    }
    /// The frame's stretches, if they are that set's, put in `into`: how many marks they are told by. No more are marked till it is opened again.
    pub(crate) fn taken(&self, set: &wgpu::QuerySet, into: &mut Told) -> u32 {
        into.clear();
        let mut held = self.held();
        let Some(o) = held.as_mut().filter(|o| o.on && o.set == *set) else { return 0 };
        o.on = false;
        std::mem::swap(&mut o.told, into);
        o.marks
    }
}
