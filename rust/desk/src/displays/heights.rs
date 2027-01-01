//! The land the jumper's displays draw in small (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, "The places in small are
//! the land there"): its own heights, read by a job off the frame's thread from the same squares the ground is drawn by, and laid in the list the solids' program reads
//! (`draw::solids`). Here: round pieces of land, one about each place looked at, the last three kept. No frame waits for one, nor asks for memory.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use world::caves::Site;
use world::caves::few::nearest;
use world::other_world::Which;
use world::patch::trees::{Tile, tile_at};
use world::tiles::{TileKey, TileNumbers};
use world::worlds::{Ground, Here, Own, Placed};

use super::small::V3;

/// So many heights along a round piece's side; how many of them its edge is from its middle: the slopes at its edge are read a little past it.
pub const SIDE: usize = 96;
pub const HALF: f64 = 45.0;
/// So many of them kept; where they are in the solids' list of heights, after the land ahead's own square.
const KEPT: usize = 3;
const FIRST: usize = super::ahead::SIDE * super::ahead::SIDE;
/// So many squares of the map kept by who reads them.
const SQUARES: usize = 24;
/// A place that lies in water is looked at from its shore: looked for so many steps out from its middle at the most, along each of the four ways.
const STEPS: usize = 40;

/// Who reads a world's ground on a job's thread: its squares, made once for all who read them.
pub struct Reads {
    of: Option<(Which, usize)>,
    ground: Option<Ground>,
    squares: Vec<(TileKey, Arc<TileNumbers>)>,
    keys: Vec<TileKey>,
    tile: Option<Tile>,
    /// The squares a search for caves reads (`caves::few`).
    own: Own,
    /// How many squares it has asked for, of this world and of others: what its reads cost, whatever else the computer is at.
    pub asked: usize,
}
impl Default for Reads {
    fn default() -> Reads {
        Reads { of: None, ground: None, squares: Vec::with_capacity(SQUARES + 1), keys: Vec::with_capacity(8), tile: None, own: Own::default(), asked: 0 }
    }
}
impl Reads {
    /// What is seen of the ground there from over it: how high, its water's top where it is wet, m over the gate's; whether it is wet. None: its squares cannot be held.
    pub fn at(&mut self, p: &Placed, d: V3) -> Option<(f64, bool)> {
        self.here(p, d).map(|g| (g.bed + g.water.max(0.0), g.sea || g.water > 0.0))
    }
    /// Another world's squares let go.
    fn on(&mut self, p: &Placed) {
        let of = (p.mapped.facts.which, p.mapped.map.size);
        if self.of != Some(of) {
            self.squares.clear();
            (self.of, self.ground, self.tile, self.own) = (Some(of), Some(Ground::new(of.1)), None, Own::default());
        }
    }
    /// The cave nearest a place, or about (`caves::few::nearest`). None: no more wanted; none in it: there is none near.
    pub fn cave(&mut self, p: &Placed, d: V3, still: &dyn Fn() -> bool) -> Option<Option<Arc<Site>>> {
        self.on(p);
        nearest(p, d, still, (self.ground.as_mut()?, &mut self.own))
    }
    /// All that is known of the ground there; none: its squares cannot be held.
    pub fn here(&mut self, p: &Placed, d: V3) -> Option<Here> {
        self.on(p);
        let (tile, _) = tile_at(p.lattice, p.globe.to_map(d));
        if self.tile != Some(tile) {
            p.lattice.reads(tile, &mut self.keys);
            for key in &self.keys {
                if !self.squares.iter().any(|s| s.0 == *key) {
                    if self.squares.len() >= SQUARES {
                        self.squares.remove(0);
                    }
                    self.asked += 1;
                    self.squares.push((*key, p.mapped.square(*key)));
                }
            }
            self.tile = Some(tile);
        }
        let (ground, squares) = (self.ground.as_mut()?, &self.squares);
        if !ground.hold(p, d, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)) {
            return None;
        }
        Some(ground.here(p, d))
    }
}

/// A round piece of land: whose world, about which way from its middle, how far from there to its edge, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub which: Which,
    pub way: V3,
    pub wide: f64,
}
/// One read: its lowest and its highest (m over the gate's ground), where it is in the solids' list of heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    pub first: usize,
    pub low: f64,
    pub high: f64,
}
/// The job's room.
struct Room {
    reads: Reads,
    place: Option<Arc<Placed>>,
    about: Option<Round>,
    out: Vec<[f32; 2]>,
    ends: Option<[f64; 2]>,
}

pub struct Heights {
    hand: Hand<Room>,
    /// What the hand was asked, and where it goes.
    asked: Option<(Round, usize)>,
    kept: [Option<(Round, Land)>; KEPT],
    /// The next to be let go; what is looked at now.
    next: usize,
    wanted: Option<Round>,
}
impl Default for Heights {
    fn default() -> Heights {
        let room = Room { reads: Reads::default(), place: None, about: None, out: Vec::with_capacity(SIDE * SIDE), ends: None };
        Heights { hand: Hand::new(room, read), asked: None, kept: [None; KEPT], next: 0, wanted: None }
    }
}
impl Heights {
    /// A round piece looked at this frame: it, once it is read.
    pub fn round(&mut self, r: Round) -> Option<Land> {
        self.wanted = Some(r);
        self.kept.iter().flatten().find(|k| k.0 == r).map(|k| k.1)
    }
    /// Another card, or its lists made anew: all of it to be read again.
    pub fn lost(&mut self) {
        self.kept = [None; KEPT];
    }
    /// A frame: what was read laid on the card, the piece looked at asked for.
    pub fn beat(&mut self, pool: &Pool, place: &Arc<Placed>, queue: &draw::writes::Queue, scene: &Scene) {
        if let Some((r, slot)) = self.asked {
            let first = FIRST + slot * SIDE * SIDE;
            match self.hand.take(|room| room.ends.inspect(|_| scene.solids_high(queue, first, &room.out))) {
                At::Working => {}
                At::Done(Some([low, high])) => {
                    self.kept[slot] = Some((r, Land { first, low, high }));
                    self.asked = None;
                }
                At::Done(None) | At::Free | At::Failed => self.asked = None,
            }
        }
        let Some(r) = self.wanted.take() else { return };
        if self.asked.is_some() || r.which != place.mapped.facts.which || self.kept.iter().flatten().any(|k| k.0 == r) {
            return;
        }
        let slot = self.next;
        let told = |room: &mut Room| (room.place, room.about, room.ends) = (Some(place.clone()), Some(r), None);
        if self.hand.ask(pool, Need::Ahead, told) {
            (self.asked, self.kept[slot], self.next) = (Some((r, slot)), None, (slot + 1) % KEPT);
        }
    }
}

/// Two ways square to one that goes out from the middle, level there: across, and back.
pub fn level(up: V3) -> [V3; 2] {
    let a = if up[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let unit = |a: V3| {
        let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        a.map(|v| v / l)
    };
    // (Across, up and back turned as the land's own three are: the other way round, all was laid left for right till 2026-12-26.)
    let x = unit(cross(a, up));
    [x, cross(x, up)]
}
/// The job: one round piece read, a row at a time while it is wanted.
fn read(r: &mut Room, wanted: &Wanted<'_>) {
    let (Some(place), Some(about)) = (r.place.take(), r.about.take()) else { return };
    r.ends = None;
    let radius = place.globe.radius;
    let [x, z] = level(about.way);
    let way = |a: f64, b: f64| {
        let d: V3 = core::array::from_fn(|k| about.way[k] + (x[k] * a + z[k] * b) / radius);
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        d.map(|v| v / l)
    };
    let Some([ox, oz]) = shore(&mut r.reads, &place, &way, about.wide, wanted) else { return };
    let step = about.wide / HALF;
    let middle = 0.5 * (SIDE as f64 - 1.0);
    r.out.clear();
    let mut ends = [f64::INFINITY, f64::NEG_INFINITY];
    for j in 0..SIDE {
        if !wanted.still() {
            return;
        }
        for i in 0..SIDE {
            let (a, b) = (i as f64 - middle, j as f64 - middle);
            let Some((high, wet)) = r.reads.at(&place, way(ox + a * step, oz + b * step)) else { return };
            if a.hypot(b) <= HALF {
                ends = [ends[0].min(high), ends[1].max(high)];
            }
            r.out.push([high as f32, f32::from(u8::from(wet))]);
        }
    }
    r.ends = Some(ends);
}
/// Where to look at it from: its middle, or, that in water, the nearest dry land found along the four ways; none: it is not wanted any more, or cannot be read.
fn shore(reads: &mut Reads, p: &Placed, way: &dyn Fn(f64, f64) -> V3, wide: f64, wanted: &Wanted<'_>) -> Option<[f64; 2]> {
    if !reads.at(p, way(0.0, 0.0))?.1 {
        return Some([0.0; 2]);
    }
    for k in 1..=STEPS {
        let far = 0.6 * wide * k as f64;
        for [a, b] in [[far, 0.0], [-far, 0.0], [0.0, far], [0.0, -far]] {
            if !wanted.still() {
                return None;
            }
            if !reads.at(p, way(a, b))?.1 {
                return Some([a, b]);
            }
        }
    }
    Some([0.0; 2])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two level ways are a unit long and square to the way up and to each other, at the poles too; back is a quarter turn from across.
    #[test]
    fn the_level_ways_are_square() {
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        for up in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.6, 0.48, -0.64]] {
            let [x, z] = level(up);
            for v in [dot(x, x) - 1.0, dot(z, z) - 1.0, dot(x, z), dot(x, up), dot(z, up)] {
                assert!(v.abs() < 1e-12, "{up:?}: {v}");
            }
            let back = [x[1] * up[2] - x[2] * up[1], x[2] * up[0] - x[0] * up[2], x[0] * up[1] - x[1] * up[0]];
            assert!(dot(back, z) > 0.999, "{up:?}: turned over");
        }
    }
    /// The heights kept fit in the solids' list, after the land ahead's own.
    #[test]
    fn the_rounds_fit_in_the_list() {
        const { assert!(FIRST + KEPT * SIDE * SIDE <= draw::solids::HIGHS_MOST) };
        assert!(HALF + 0.02 * HALF + 1.0 < 0.5 * (SIDE as f64 - 1.0));
    }
}
