//! Nothing stands over a cave's mouth (docs/rust-plan/27-caves.md, C7): a world's caves as they are found, once for all who ask; and those whose opening a tile of what
//! grows or lies may reach.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Cell, Site, cave_of, cells_round};
use crate::map::ways::V3;
use crate::patch::trees::Tile;
use crate::worlds::{Ground, Own, Placed};
use base::sums::length;

/// So many squares known at the most: then they are asked for again.
const KNOWN: usize = 8192;
/// Nothing stands where so much land or less lies over the roof, m, or where the floor is so little over the land.
const THIN: f64 = 0.6;
const FLUSH: f64 = 0.1;

/// The squares of a world looked at already, each with its cave if it has one.
#[derive(Default)]
pub struct Found(pub(super) Mutex<HashMap<Cell, Option<Arc<Site>>>>);

impl Placed {
    /// The cave of a square, if it has one: found once, whoever asks. For a job's thread.
    pub fn cave(&self, cell: Cell, ground: &mut Ground, own: &mut Own) -> Option<Arc<Site>> {
        let known = || self.caves.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(there) = known().get(&cell) {
            return there.clone();
        }
        // (Nobody waits for it: two that ask at once find the same.)
        let site = cave_of(self, cell, ground, own).map(Arc::new);
        let mut known = known();
        if known.len() >= KNOWN {
            known.clear();
        }
        known.insert(cell, site.clone());
        site
    }
}

/// Who keeps the mouths near a tile bare: a reader of the land of its own.
#[derive(Default)]
pub struct Bare {
    ground: Option<(usize, Ground)>,
    own: Own,
    cells: Vec<Cell>,
    sites: Vec<Arc<Site>>,
}
impl Bare {
    /// Those whose mouth a tile so many cells wide may reach.
    pub fn look(&mut self, p: &Placed, t: Tile, wide: f64) {
        let (size, radius) = (p.mapped.map.size, p.globe.radius);
        let at = |a: f64, b: f64| p.globe.from_map(p.lattice.way(t.face, (f64::from(t.i) + a) * wide, (f64::from(t.j) + b) * wide));
        let d = at(0.5, 0.5);
        let reach = radius * [[0.0, 0.0], [1.0, 1.0]].map(|[a, b]| length::<3>(core::array::from_fn(|k| at(a, b)[k] - d[k]))).into_iter().fold(0.0, f64::max);
        if self.ground.as_ref().is_none_or(|g| g.0 != size) {
            self.ground = Some((size, Ground::new(size)));
        }
        self.sites.clear();
        let Some((_, ground)) = &mut self.ground else { return };
        cells_round(p, d, reach, &mut self.cells);
        for c in &self.cells {
            let near = |s: &Arc<Site>| length(s.chart.flat(d, radius)) < reach + s.open() + 2.0 * s.cave.half_at(0.0);
            self.sites.extend(p.cave(*c, ground, &mut self.own).filter(near));
        }
    }
    /// Whether a thing of so much room round it, m, stands clear of them all.
    pub fn keeps(&mut self, p: &Placed, way: impl Fn() -> V3, room: f64) -> bool {
        if self.sites.is_empty() {
            return true;
        }
        let way = way();
        let (radius, own) = (p.globe.radius, &mut self.own);
        let Some((_, ground)) = &mut self.ground else { return true };
        self.sites.iter().all(|s| {
            let [x, z] = s.chart.flat(way, radius);
            if length([x, z]) > s.open() + 2.0 * s.cave.half_at(0.0) + room || !ground.hold_own(p, s.chart.turn[1], own) {
                return true;
            }
            let open = |[x, z]: [f64; 2]| {
                let land = ground.bed(p, s.chart.way([x, z], radius)) - s.high;
                s.cave.at([x, z]).is_some_and(|h| h.floor - FLUSH < land && land < h.roof + THIN)
            };
            ![[0.0, 0.0], [room, 0.0], [-room, 0.0], [0.0, room], [0.0, -room]].into_iter().any(|[a, b]| open([x + a, z + b]))
        })
    }
}
