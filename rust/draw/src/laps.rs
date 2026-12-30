//! The card's work of a frame that no pass of its list tells (`times.rs`): the land's pieces made, the near ground's rings, the land baked for afar, the
//! weather's map, the grass's numbers. The orders are cut in stretches, a mark at the end of each, an empty pass that writes the card's time: what a
//! stretch took is told by its name, whatever is in it, so that nothing of a frame's orders goes untold.
//!
//! Only on the thread that opens it (`Times::opens`, the window's), and in the orders it was opened for: a world's scene drawn beside, a picture with no
//! window, tell nothing.
use std::cell::RefCell;

/// So many marks a frame at the most.
pub(crate) const MOST: u32 = 24;

/// Each stretch told: its name, and the mark it ends at; it begins at the one before.
pub(crate) type Told = Vec<(&'static str, u32)>;

struct Open {
    set: wgpu::QuerySet,
    /// Between a frame's orders begun and their end.
    on: bool,
    marks: u32,
    told: Told,
}
thread_local!(static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) });

/// A frame's orders begun: what is marked in them from now on goes in that set, a mark at once.
pub(crate) fn open(set: &wgpu::QuerySet, encoder: &mut wgpu::CommandEncoder) {
    OPEN.with_borrow_mut(|o| match o {
        Some(o) if o.set == *set => {
            (o.on, o.marks) = (true, 0);
            o.told.clear();
        }
        o => *o = Some(Open { set: set.clone(), on: true, marks: 0, told: Told::with_capacity(MOST as usize) }),
    });
    begin(encoder);
}
/// A mark, nothing told of what came before it: passes that tell their own times.
pub fn begin(encoder: &mut wgpu::CommandEncoder) {
    mark(encoder, None);
}
/// What was ordered since the last mark, told by that name.
pub fn lap(encoder: &mut wgpu::CommandEncoder, name: &'static str) {
    mark(encoder, Some(name));
}
/// All that `orders` puts there told by that name, as one: nothing in it is told apart.
pub fn whole<T>(encoder: &mut wgpu::CommandEncoder, name: &'static str, orders: impl FnOnce(&mut wgpu::CommandEncoder) -> T) -> T {
    begin(encoder);
    let was = OPEN.with_borrow_mut(|o| o.as_mut().is_some_and(|o| std::mem::replace(&mut o.on, false)));
    let done = orders(encoder);
    OPEN.with_borrow_mut(|o| o.iter_mut().for_each(|o| o.on = was));
    lap(encoder, name);
    done
}
fn mark(encoder: &mut wgpu::CommandEncoder, name: Option<&'static str>) {
    OPEN.with_borrow_mut(|o| {
        let Some(o) = o.as_mut().filter(|o| o.on && o.marks < MOST) else { return };
        let writes = wgpu::ComputePassTimestampWrites { query_set: &o.set, beginning_of_pass_write_index: Some(o.marks), end_of_pass_write_index: None };
        drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("a stretch timed"), timestamp_writes: Some(writes) }));
        o.told.extend(name.map(|n| (n, o.marks)));
        o.marks += 1;
    });
}
/// The frame's stretches, if they are that set's, put in `into`: how many marks they are told by. No more are marked till it is opened again.
pub(crate) fn taken(set: &wgpu::QuerySet, into: &mut Told) -> u32 {
    into.clear();
    OPEN.with_borrow_mut(|o| {
        let Some(o) = o.as_mut().filter(|o| o.on && o.set == *set) else { return 0 };
        o.on = false;
        std::mem::swap(&mut o.told, into);
        o.marks
    })
}
