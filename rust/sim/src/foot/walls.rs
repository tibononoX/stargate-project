//! What stands in his way (today's `onFoot.ts` `clearOf`, `clearOfOutline`, `upItsTop`, `inside`; `ground.ts` `ceilingAt`): kept out of what is too
//! high to get up onto and too low to go under, up a rock's top no steeper than he walks.
use super::{AHEAD, BUMP, DUCK, Ground, RADIUS, Solid, TALL};
use base::sums::length;

impl Ground<'_> {
    /// The underside of the lowest thing over someone whose feet are at `y`, if it hangs over any of the room he takes.
    pub(super) fn ceiling(&self, x: f64, z: f64, y: f64, room: f64) -> f64 {
        // (What has an outline hangs over what is within that, not over the square round it: in a jumper turned any way but square, those squares lay over
        // its whole cabin, and he crouched there by himself; the owner, 2026-12-25.)
        let hangs = |s: &Solid| {
            let near = x > s.x0 - room && x < s.x1 + room && z > s.z0 - room && z < s.z1 + room;
            near && (s.poly.is_none() || {
                let e = s.edge(x, z);
                e.within || length([x - e.x, z - e.z]) < room
            })
        };
        self.blocks.iter().filter_map(|s| s.low.filter(|low| *low > y + DUCK * 0.75 && *low < y + TALL * 2.0 && hangs(s))).fold(f64::INFINITY, f64::min)
    }
    /// Kept out of what is too high to get up onto and too low to go under: a wall stops him; already within its reach as he was (`from`), he goes
    /// no further into it, and out of it gently, `most` m at a time.
    pub(super) fn clear(&self, (mut x, mut z): (f64, f64), y: f64, tall: f64, from: (f64, f64), most: f64) -> (f64, f64) {
        for s in self.blocks {
            if s.poly.is_some() {
                (x, z) = clear_of_outline(s, (x, z), y, tall, from, most);
                continue;
            }
            let (nx, nz) = (x.max(s.x0).min(s.x1), z.max(s.z0).min(s.z1));
            if !s.in_way(nz, y, tall, BUMP) {
                continue;
            }
            let (dx, dz) = (x - nx, z - nz);
            let off = length([dx, dz]);
            let was = length([from.0 - from.0.max(s.x0).min(s.x1), from.1 - from.1.max(s.z0).min(s.z1)]);
            let clear = RADIUS.min(was + most);
            if off >= clear {
                continue;
            }
            if off > 1e-6 {
                x += (dx / off) * (clear - off);
                z += (dz / off) * (clear - off);
                continue;
            }
            // (Inside it: out by the nearest side.)
            let mut ways = [(x - s.x0 + RADIUS, -1.0, 0.0), (s.x1 - x + RADIUS, 1.0, 0.0), (s.z1 - z + RADIUS, 0.0, 1.0)];
            ways.sort_by(|a, b| a.0.total_cmp(&b.0));
            let push = most.min(ways[0].0);
            x += ways[0].1 * push;
            z += ways[0].2 * push;
        }
        (x, z)
    }
    /// Whether he fits there upright, `room` m of him all round, his feet at `y`: nothing he bumps into, nothing hanging lower than he is tall.
    pub fn fits(&self, x: f64, z: f64, y: f64, room: f64) -> bool {
        self.stops(x, z, y, room).is_none()
    }
    /// What of `blocks` he would bump into there, `room` m of him all round: the first of them.
    pub fn stops(&self, x: f64, z: f64, y: f64, room: f64) -> Option<usize> {
        self.blocks.iter().position(|s| {
            if x < s.x0 - room || x > s.x1 + room || z < s.z0 - room || z > s.z1 + room {
                return false;
            }
            if s.poly.is_some() {
                let e = s.edge(x, z);
                return s.in_way_at(x, z, y, TALL, BUMP) && (e.within || length([x - e.x, z - e.z]) < room);
            }
            let (nx, nz) = (x.max(s.x0).min(s.x1), z.max(s.z0).min(s.z1));
            s.in_way(nz, y, TALL, BUMP) && length([x - nx, z - nz]) < room
        })
    }
    /// Whether he would be in something there.
    pub(super) fn inside(&self, x: f64, z: f64, y: f64, tall: f64) -> bool {
        self.blocks.iter().any(|s| {
            if s.poly.is_some() { s.edge(x, z).within && s.in_way_at(x, z, y, tall, BUMP) } else { x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1 && s.in_way(z, y, tall, BUMP) }
        })
    }
}
/// The same against what has an outline of its own (a rock's: its sides as they are, its top where he meets it).
fn clear_of_outline(s: &Solid, (x, z): (f64, f64), y: f64, tall: f64, from: (f64, f64), most: f64) -> (f64, f64) {
    if !s.in_way_at(x, z, y, tall, BUMP) {
        return up_its_top(s, (x, z), y, from);
    }
    let (e, f) = (s.edge(x, z), s.edge(from.0, from.1));
    let was = if f.within { 0.0 } else { length([from.0 - f.x, from.1 - f.z]) };
    let clear = RADIUS.min(was + most);
    if !e.within {
        let off = length([x - e.x, z - e.z]);
        return if off >= clear { (x, z) } else { (x + e.nx * (clear - off), z + e.nz * (clear - off)) };
    }
    // (Inside it: out by its nearest side, gently.)
    let push = most.min(length([e.x - x, e.z - z]) + RADIUS);
    (x + e.nx * push, z + e.nz * push)
}
/// On something with a top of its own (a rock), going up it: no steeper than he walks, else along its face, as much of his way into it taken out.
fn up_its_top(s: &Solid, (x, z): (f64, f64), y: f64, from: (f64, f64)) -> (f64, f64) {
    let Some(surface) = s.surface.as_ref().filter(|_| s.edge(from.0, from.1).within) else { return (x, z) };
    let (dx, dz) = (x - from.0, z - from.1);
    let d = length([dx, dz]);
    if d < 1e-6 {
        return (x, z);
    }
    let (px, pz) = (x + (dx / d) * AHEAD, z + (dz / d) * AHEAD);
    if !(surface(px, pz) > y + BUMP) {
        return (x, z);
    }
    let e = 0.05;
    let (gx, gz) = (surface(px + e, pz) - surface(px - e, pz), surface(px, pz + e) - surface(px, pz - e));
    let g = length([gx, gz]);
    if !g.is_finite() || g < 1e-6 {
        return from;
    }
    let into = (dx * gx + dz * gz) / g;
    if into > 0.0 { (x - (gx / g) * into, z - (gz / g) * into) } else { (x, z) }
}
