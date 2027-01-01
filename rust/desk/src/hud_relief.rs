//! The HUD's relief in hover (rust/docs/systems/the-jumpers-hud.md, phase 3): what it knows of the land under the jumper, kept from frame to frame on a
//! grid fixed to the land. Its ground's heights, a few points a frame, nearest first; what stands there (`hud_stands.rs`), a share a frame, all
//! of it within `KEPT`; whether the jumper may set down where it is. Drawn by `hud_holo.rs`.
use world::moment::Chart;
use world::worlds::Which;

use crate::hud_stands::{Room, SHARES, Stands};

/// The block's radius, m: the nearest (or twice the ship's length, none so near that it fills it), held up to so high over the ground (m); the farthest, as high as the ship's hologram
/// is shown (the owner, 2027-01-01: "smoothly and linearly zoom in/out as you get high, and not by steps like right now / Until maybe at 20m high it's on max zoom level").
const NEAREST: f64 = 25.0;
const LOW: f64 = 20.0;
const FARTHEST: f64 = 400.0;
/// The radii its ground is read for (m), a grid each, the least that holds the block: as it is drawn nothing tells one from the next (`hud_pictured.rs`).
pub const RADII: [f64; 5] = [32.0, 64.0, 128.0, 256.0, 512.0];
/// The grid's cells across the half side of each; how many it reads round the spot, as far as the block's corners.
pub const CELLS: i64 = 10;
const REACH: i64 = 17;
/// Its slots along a side: a cell's slot is its place on the land modulo so many, more than the cells it reads across.
const SIDE: usize = 36;
/// A place so near one of its points, of a cell, is on it.
const ON: f64 = 1e-6;
/// So many things standing kept at the most; none farther from the jumper than so far (m).
const MOST: usize = 8192;
pub const KEPT: f64 = 200.0;
/// How many of the grid's points are read a frame.
pub const READS: usize = 32;
/// Too steep to set down: a slope over 15°, rise over run (a guess: the jumper has no rule for it yet).
pub const STEEP: f64 = 0.267_949_192;

/// Whether the jumper may set down where it is: clear, or refused by what (the word its form was told with, or the land's own: too steep, the sea).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    Clear,
    Refused(&'static str),
}

/// A grid's slots, each the cell it holds, its ground's height, whether it is the sea.
type Slots = [Option<([i64; 2], f64, bool)>; SIDE * SIDE];

/// What is kept from frame to frame: each slot the cell it holds (its place over the cell's size, on the chart), its ground's height there (m over the
/// gate's ground, raised to the sea) and whether it is the sea; every thing standing round, as each share last told it; what the grid is of
/// (its world, its chart, its radius's place in `RADII`); what of the things' last shares stood in the jumper's room, and how many shares were told.
pub struct Relief {
    slots: Slots,
    /// The grid of the radius before, and its cells' size, m: shown where this one is not read yet, so that nothing is missing as it zooms.
    was: (Slots, f64),
    stands: [Vec<Stands>; SHARES],
    pub(crate) of: Option<(Which, Chart, usize)>,
    in_room: [Option<&'static str>; SHARES],
    told: usize,
}
impl Default for Relief {
    fn default() -> Relief {
        Relief { slots: [None; SIDE * SIDE], was: ([None; SIDE * SIDE], 1.0), stands: Default::default(), of: None, in_room: [None; SHARES], told: 0 }
    }
}
impl Relief {
    /// How wide a ship's block is asked to be at a height over the ground (m): each metre up, as much wider for how wide it is.
    pub fn radius_for(high: f64, craft: sim::craft::Craft) -> f64 {
        let near = NEAREST.max(2.0 * crate::hud_stands::outline(craft)[2]);
        near * (FARTHEST / near).powf(((high - LOW) / (craft.spec().shows_ground - LOW)).clamp(0.0, 1.0))
    }
    /// The place in `RADII` of the grid a block so wide is read on.
    pub fn grid_for(radius: f64) -> usize {
        RADII.iter().position(|r| *r >= 0.999 * radius).unwrap_or(RADII.len() - 1)
    }
    /// The size of its cells, m.
    fn size(&self) -> Option<f64> {
        Some(RADII[self.of?.2] / CELLS as f64)
    }
    /// This frame's reads, for the grid of a world, a chart and a radius about a place of the chart (m): at most `READS` of the points it lacks round
    /// the place read (`read`: its ground's height there and whether it is the sea; none, not there yet), nearest first. How many were tried.
    pub fn beat(&mut self, of: (Which, Chart, usize), at: [f64; 2], read: &mut dyn FnMut([f64; 2]) -> Option<(f64, bool)>) -> usize {
        if self.of != Some(of) {
            // (Another radius alone: the same land, what stands on it too.)
            let mut back = false;
            if let Some(before) = self.of.filter(|o| (o.0, o.1) == (of.0, of.1)) {
                core::mem::swap(&mut self.slots, &mut self.was.0);
                back = core::mem::replace(&mut self.was.1, RADII[before.2] / CELLS as f64) == RADII[of.2] / CELLS as f64;
            } else {
                self.was.0.fill(None);
                self.stands.iter_mut().for_each(Vec::clear);
                (self.in_room, self.told) = ([None; SHARES], 0);
            }
            // (Back to the one before: what it read is still so; each slot says which cell it holds.)
            if !back {
                self.slots.fill(None);
            }
            self.of = Some(of);
        }
        let size = RADII[of.2] / CELLS as f64;
        let middle = [(at[0] / size).round() as i64, (at[1] / size).round() as i64];
        let mut tried = 0;
        for ring in 0..=REACH {
            for k in 0..ring_cells(ring) {
                let [dx, dz] = ring_cell(ring, k);
                if dx * dx + dz * dz > REACH * REACH {
                    continue;
                }
                let key = [middle[0] + dx, middle[1] + dz];
                let slot = slot_of(key);
                if self.slots[slot].is_some_and(|(k, _, _)| k == key) {
                    continue;
                }
                if tried == READS {
                    return tried;
                }
                tried += 1;
                if let Some((g, sea)) = read([key[0] as f64 * size, key[1] as f64 * size]) {
                    self.slots[slot] = Some((key, g, sea));
                }
            }
        }
        tried
    }
    /// How many of its points are read.
    pub fn held(&self) -> usize {
        self.slots.iter().flatten().count()
    }
    /// The four points round a place of the chart, each's height and whether it is the sea, and how far the place is between them; none, one not read.
    fn round(&self, p: [f64; 2]) -> Option<([(f64, bool); 4], [f64; 2])> {
        Relief::round_in(&self.slots, self.size()?, p)
    }
    fn round_in(slots: &Slots, size: f64, p: [f64; 2]) -> Option<([(f64, bool); 4], [f64; 2])> {
        let (fx, fz) = (p[0] / size, p[1] / size);
        let (i, j) = (fx.floor() as i64, fz.floor() as i64);
        let g = |key: [i64; 2]| slots[slot_of(key)].filter(|(k, _, _)| *k == key).map(|(_, g, s)| (g, s));
        Some(([g([i, j])?, g([i + 1, j])?, g([i, j + 1])?, g([i + 1, j + 1])?], [fx - i as f64, fz - j as f64]))
    }
    /// The ground's height at a place of the chart (m), from the four points round it, by the grid before where this one is not read; none, by neither.
    pub fn height(&self, p: [f64; 2]) -> Option<f64> {
        self.ground(p).map(|g| g.0)
    }
    /// The same, and whether it is the sea (one of the four is; on one of them, that one alone: a shore is where it is on each grid).
    pub fn ground(&self, p: [f64; 2]) -> Option<(f64, bool)> {
        self.round(p).or_else(|| Relief::round_in(&self.was.0, self.was.1, p)).map(Relief::between)
    }
    fn between(([(a, x), (b, y), (c, z), (d, w)], [tx, tz]): ([(f64, bool); 4], [f64; 2])) -> (f64, bool) {
        let [left, right, near, far] = [tx < 1.0 - ON, tx > ON, tz < 1.0 - ON, tz > ON];
        ((a + (b - a) * tx) * (1.0 - tz) + (c + (d - c) * tx) * tz, x && left && near || y && right && near || z && left && far || w && right && far)
    }
    /// Whether a place of the chart is the sea, by the four points round it; none, not read (by this grid itself, as what it may set down on).
    pub fn wet(&self, p: [f64; 2]) -> Option<bool> {
        Some(self.round(p)?.0.iter().any(|(_, sea)| *sea))
    }
    /// How steep the ground is there, rise over run, over a cell either way; none, not read.
    pub fn slope(&self, p: [f64; 2]) -> Option<f64> {
        let e = self.size()?;
        let at = |x: f64, z: f64| Some(Relief::between(self.round([p[0] + x, p[1] + z])?).0);
        let (dx, dz) = (at(e, 0.0)? - at(-e, 0.0)?, at(0.0, e)? - at(0.0, -e)?);
        Some(dx.hypot(dz) / (2.0 * e))
    }
    /// Which share of what stands is told this frame.
    pub fn share(&self) -> usize {
        self.told % SHARES
    }
    /// This frame's share of what stands round (`around` tells each of it): every thing of it within `KEPT` of the jumper kept, in place of what that share told before (the owner,
    /// 2026-12-22: "Have the hologram display all the trees around the jumper"), those standing in the jumper's room noted.
    pub fn stood(&mut self, room: &Room, around: &mut dyn FnMut(&mut dyn FnMut(Stands))) {
        let share = self.told % SHARES;
        let (kept, mut word) = (&mut self.stands[share], None);
        kept.clear();
        // (Its room made once, as it is first told: grown as more came near, it would ask for memory in a frame.)
        kept.reserve(MOST / SHARES);
        around(&mut |s: Stands| {
            if word.is_none() && room.holds(&s) {
                word = Some(s.what);
            }
            if kept.len() < MOST / SHARES && (s.at[0] - room.at[0]).hypot(s.at[1] - room.at[1]) <= KEPT {
                kept.push(s);
            }
        });
        self.in_room[share] = word;
        self.told += 1;
    }
    /// How many things it keeps.
    pub fn kept(&self) -> usize {
        self.stands.iter().map(Vec::len).sum()
    }
    /// What stands within so far of a place of the chart (m), every thing the relief draws.
    pub fn stands_near(&self, at: [f64; 2], reach: f64) -> impl Iterator<Item = &Stands> {
        self.stands_round(at, reach).filter(|s| s.drawn)
    }
    /// The same, those it does not draw too (the gate, with its own mark; a ship, by its model).
    pub fn stands_round(&self, at: [f64; 2], reach: f64) -> impl Iterator<Item = &Stands> {
        self.stands.iter().flatten().filter(move |s| within([s.at[0] - at[0], s.at[1] - at[1]], reach))
    }
    /// Whether the jumper may set down in its room: refused by what stands in it, the sea under it or its ground too steep; none, not all of it known
    /// yet (every share told, its ground read).
    pub fn landing(&self, room: &Room) -> Option<Landing> {
        if self.told < SHARES {
            return None;
        }
        if let Some(what) = self.in_room.iter().flatten().next() {
            return Some(Landing::Refused(what));
        }
        let (mut wet, mut steep) = (false, false);
        for q in room.points() {
            wet |= self.wet(q)?;
            steep |= self.slope(q)? > STEEP;
        }
        Some(if wet {
            Landing::Refused("WATER")
        } else if steep {
            Landing::Refused("TOO STEEP")
        } else {
            Landing::Clear
        })
    }
}
/// Whether it is no longer than that, by its square, which costs next to nothing; its true length asked for only where the two are the same but for a hair.
fn within([x, z]: [f64; 2], reach: f64) -> bool {
    let (long, most) = (x * x + z * z, reach * reach);
    if (long - most).abs() > 1e-9 * most { long < most } else { x.hypot(z) <= reach }
}
/// How many cells a ring about the middle has, so far out (in cells).
fn ring_cells(ring: i64) -> i64 {
    if ring == 0 { 1 } else { 8 * ring }
}
/// A ring's cell, by its place round it.
fn ring_cell(ring: i64, k: i64) -> [i64; 2] {
    if ring == 0 {
        return [0, 0];
    }
    let side = 2 * ring;
    let (edge, at) = (k / side, k % side);
    match edge {
        0 => [-ring + at, -ring],
        1 => [ring, -ring + at],
        2 => [ring - at, ring],
        _ => [-ring, ring - at],
    }
}
fn slot_of([x, z]: [i64; 2]) -> usize {
    x.rem_euclid(SIDE as i64) as usize * SIDE + z.rem_euclid(SIDE as i64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_stands::Form;

    fn of(k: usize) -> (Which, Chart, usize) {
        (Which::gate(3000), Chart::default(), k)
    }
    fn tree(at: [f64; 2], middle: f64) -> Stands {
        Stands { at, foot: 0.0, form: Form::Crown { low: middle - 2.0, high: middle + 2.0, wide: 2.0, trunk: 0.3 }, what: "TREES", drawn: true, tree: None }
    }

    /// The grid is read so many points a frame, nearest the jumper first, each once while its cell is the same; moved by a cell, only the new points
    /// are read; another radius reads it again.
    #[test]
    fn a_point_is_read_once_nearest_first() {
        let mut r = Relief::default();
        let mut asked = Vec::new();
        let mut read = |c: [f64; 2]| {
            asked.push(c);
            Some((0.0, false))
        };
        assert_eq!(r.beat(of(0), [0.0, 0.0], &mut read), READS);
        assert_eq!(asked[0], [0.0, 0.0], "the spot under it first");
        let far = |c: &[f64; 2]| c[0].abs().max(c[1].abs());
        assert!(asked.windows(2).all(|w| far(&w[0]) <= far(&w[1])), "nearest first");
        let mut frames = 1;
        while r.beat(of(0), [0.0, 0.0], &mut |_| Some((0.0, false))) > 0 {
            frames += 1;
        }
        let whole = r.held();
        println!("{whole} points in {frames} frames");
        assert!(whole > 800 && frames < 32, "{whole} points, {frames} frames");
        // (Moved by a cell: the new edge alone.)
        let size = RADII[0] / CELLS as f64;
        let mut more = 0;
        r.beat(of(0), [size, 0.0], &mut |_| {
            more += 1;
            Some((0.0, false))
        });
        assert!(more > 0 && more < 40, "{more} read anew after a cell");
        assert_eq!(r.beat(of(1), [size, 0.0], &mut |_| Some((0.0, false))), READS, "another radius: read again");
        // (Back to the one before, as one hovers between two: nothing to read again.)
        assert_eq!(r.beat(of(0), [0.0, 0.0], &mut |_| Some((0.0, false))), 0, "kept");
    }
    /// It zooms with no step, by as much of itself each metre, from its nearest at 20 m to its farthest where the hologram goes; the grid read holds it.
    #[test]
    fn it_zooms_evenly_with_its_height() {
        for craft in sim::craft::ALL {
            let (top, at) = (craft.spec().shows_ground, |h: f64| Relief::radius_for(h, craft));
            assert!(at(0.0) == at(LOW) && at(LOW) >= 2.0 * crate::hud_stands::outline(craft)[2], "{craft:?}");
            assert!((at(top) - FARTHEST).abs() < 1e-6 && at(top) == at(top + 50.0), "{craft:?}");
            let each = at(LOW + 1.0) / at(LOW);
            assert!(each > 1.0 && each < 1.06, "{craft:?}: {each}");
            for h in 20..top as usize {
                let (a, b) = (at(h as f64), at(h as f64 + 1.0));
                assert!((b / a - each).abs() < 1e-9, "{craft:?}, {h} m: {a} to {b}");
                assert!(RADII[Relief::grid_for(a)] >= 0.999 * a);
            }
        }
    }

    /// Another radius asked for: what was read is shown till its own points are, the edge too as it zooms in; what it may set down on waits for them.
    #[test]
    fn nothing_is_missing_as_it_zooms() {
        for (from, to, edge) in [(4, 3, 380.0), (1, 2, 45.0)] {
            let mut r = Relief::default();
            while r.beat(of(from), [0.0, 0.0], &mut |c| Some((0.1 * c[0], false))) > 0 {}
            for _ in 0..SHARES {
                r.stood(&Room { at: [0.0, 0.0], ahead: [0.0, -1.0], ..Room::default() }, &mut |out| out(tree([12.0, 1.0], 6.0)));
            }
            let mut frames = 0;
            while r.beat(of(to), [0.0, 0.0], &mut |c| Some((0.1 * c[0], false))) > 0 {
                let h = r.height([edge, 3.0]).expect("still there");
                assert!((h - 0.1 * edge).abs() < 1e-9 && r.kept() == SHARES, "{h}");
                assert!(frames > 0 || r.slope([edge, 3.0]).is_none(), "not judged by the grid before");
                frames += 1;
            }
            assert!(frames > 1);
        }
        let mut r = Relief::default();
        while r.beat(of(1), [0.0, 0.0], &mut |_| Some((0.0, false))) > 0 {}
        r.beat((Which::gate(114), Chart::default(), 2), [0.0, 0.0], &mut |_| None);
        assert_eq!(r.height([3.0, 3.0]), None, "another world's: nothing of the last");
    }
    /// A slope over 15° is too steep to set down, one under it is not; the height between points is theirs, mixed.
    #[test]
    fn a_slope_over_fifteen_degrees_is_too_steep() {
        for (rise, steep) in [(0.2, false), (0.35, true)] {
            let mut r = Relief::default();
            while r.beat(of(1), [0.0, 0.0], &mut |c| Some((rise * c[0] + 0.5 * rise * c[1], false))) > 0 {}
            let s = r.slope([3.0, -2.0]).expect("read");
            let slope = rise * 1.25f64.sqrt();
            assert!((s - slope).abs() < 1e-9, "{s} for {slope}");
            assert_eq!(s > STEEP, steep, "rise {rise}");
            let h = r.height([3.3, -2.7]).expect("read");
            assert!((h - rise * (3.3 - 0.5 * 2.7)).abs() < 1e-9, "{h}");
        }
    }

    /// What stands is kept in room made once, as it is first told: however many more come near, a frame asks for no memory.
    #[test]
    fn what_stands_is_kept_in_room_made_once() {
        let room = Room { at: [0.0, 0.0], ahead: [0.0, -1.0], ..Room::default() };
        let mut r = Relief::default();
        let mut told = |many: usize| {
            for _ in 0..SHARES {
                r.stood(&room, &mut |out| (0..many).for_each(|_| out(tree([12.0, 1.0], 6.0))));
            }
            (r.kept(), r.stands.each_ref().map(|s| (s.as_ptr(), s.capacity())))
        };
        let (few, first) = told(1);
        let (all, last) = told(MOST);
        assert_eq!((few, all), (SHARES, MOST), "as many kept as there is room for");
        assert_eq!(first, last, "in the room first made");
    }

    /// What stands is told a share a frame, every thing kept; the landing is said only once every share is told and the ground read, refused
    /// by what stands in the room, by the sea, by a slope; clear else.
    #[test]
    fn it_may_set_down_only_where_nothing_stands_and_the_ground_is_fit() {
        let room = Room { at: [0.0, 0.0], ahead: [0.0, -1.0], ..Room::default() };
        let read = |r: &mut Relief, ground: &dyn Fn([f64; 2]) -> (f64, bool)| while r.beat(of(0), [0.0, 0.0], &mut |c| Some(ground(c))) > 0 {};
        let mut r = Relief::default();
        read(&mut r, &|_| (0.0, false));
        // (Two in one cell to its right, one 6 m ahead: ahead is -z.)
        let things = [tree([12.0, 1.0], 6.0), tree([12.4, 0.6], 9.0), tree([0.5, -6.0], 5.0)];
        let mut told = 0;
        for k in 0..SHARES {
            assert_eq!(r.landing(&room), None, "not all told yet");
            r.stood(&room, &mut |out| {
                for (_, t) in things.iter().enumerate().filter(|(i, _)| i % SHARES == k) {
                    told += 1;
                    out(*t);
                }
            });
        }
        assert_eq!(told, 3);
        let kept: Vec<f64> = r.stands_near([0.0, 0.0], 25.0).map(|s| s.form.top()).collect();
        assert!(kept.contains(&11.0) && kept.contains(&8.0) && kept.contains(&7.0), "every thing kept: {kept:?}");
        assert_eq!(r.landing(&room), Some(Landing::Refused("TREES")), "a tree 6 m ahead, its crown 2 m round and low, its outline 4.6 m ahead");
        let mut clear = Relief::default();
        read(&mut clear, &|_| (0.0, false));
        for _ in 0..SHARES {
            clear.stood(&room, &mut |out| out(tree([12.0, 1.0], 6.0)));
        }
        assert_eq!(clear.landing(&room), Some(Landing::Clear));
        let mut wet = Relief::default();
        read(&mut wet, &|c| (0.0, c[0] > 2.0));
        for _ in 0..SHARES {
            wet.stood(&room, &mut |_| {});
        }
        assert_eq!(wet.landing(&room), Some(Landing::Refused("WATER")));
        let mut steep = Relief::default();
        read(&mut steep, &|c| (0.4 * c[1], false));
        for _ in 0..SHARES {
            steep.stood(&room, &mut |_| {});
        }
        assert_eq!(steep.landing(&room), Some(Landing::Refused("TOO STEEP")));
    }
}
