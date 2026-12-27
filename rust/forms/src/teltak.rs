//! The Tel'tak, the Goa'uld cargo ship (the owner, 2026-12-27; docs/TELTAK_PLAN.md): its hull, its wings and its hatch, which move (`moves`), its inside (`room`).
//! Its nose towards +z, its port side +x, its wings' lowest at y = 0 as it flies. Told as the jumper's meshes are (`Jumper`), so that the same passes draw it.
mod cockpit;
pub mod hatch;
pub mod line;
pub mod low;
pub mod marks;
pub mod moves;
pub mod paint;
pub mod room;
pub mod shape;
pub mod sheet;

use crate::jumper::V3;
use crate::jumper::hull::{Jumper, Window, span};
use crate::jumper::mesh::{Level, Mesh, STRIDE, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::pods::{mirrored, put};
use crate::jumper::relief::most;
use base::sums::length;
use line::Over;
use marks::Marks;
use moves::{Moved, Moves};
use shape::placed;
use sheet::{Sheet, Turned};

/// A square's side on its sheets at each level, m.
const STEPS: [f64; 4] = [0.24, 0.42, 0.75, 1.3];
/// How much wider they are where a sheet is flat, or hardly bends.
const FLAT: f64 = 3.0;
/// How thick its hull is where its edge shows, m.
const THICK: f64 = 0.08;

/// What one half of it is made into: its hull, its panes, its wing, its inside.
struct Making<'a> {
    solid: &'a Mesh,
    glass: &'a Mesh,
    wing: &'a Mesh,
    room: &'a Mesh,
    level: Level,
}
impl Making<'_> {
    /// A sheet some so many metres along and down, facing the side `out` is on.
    fn sheet(&self, over: &Over, [along, down]: [f64; 2], out: V3, middle: bool) -> Sheet {
        let many = |long: f64| most([1.0, (long / STEPS[self.level]).ceil()]) as usize;
        Sheet::new(over, [many(along), many(down)], out, middle)
    }
    /// One that is flat, or nearly.
    fn flat(&self, over: &Over, [along, down]: [f64; 2], out: V3) -> Sheet {
        self.sheet(over, [along / FLAT, down / FLAT], out, false)
    }
    fn put(&self, sheet: &Sheet, paint: (V3, f64), marks: &Marks, turned: Turned) {
        sheet.put((self.solid, self.glass), paint, &marks.all, turned);
    }
    fn plain(&self, sheet: &Sheet, paint: (V3, f64), turned: Turned) {
        sheet.put((self.solid, self.glass), paint, &[], turned);
    }

    fn shell(&self) {
        let (hull, dark) = ((paint::HULL, mat::STONE), (paint::DARK, mat::GAP));
        // (The three that meet along the ridge and along the shell's front edge have as many squares there.)
        let down = 8.4;
        let flank = self.sheet(&shape::flank(), [6.0, down], [1.0, 0.6, 0.2], false);
        let mut m = Marks::of(&flank, self.level);
        marks::flank(&mut m);
        self.put(&flank, hull, &m, Turned { foot: 0.12, ..Turned::default() });
        self.plain(&self.sheet(&shape::step(), [down, 0.3], [0.2, 0.2, 1.0], false), (paint::FRAME, mat::STONE), Turned::default());
        let back = self.sheet(&shape::back(), [4.6, down], [0.1, 0.4, -1.0], true);
        let mut m = Marks::of(&back, self.level);
        marks::back(&mut m);
        self.put(&back, hull, &m, Turned { foot: 0.12, ..Turned::default() });
        let gold = (paint::GOLD, mat::GOLD);
        self.plain(&self.sheet(&shape::band(), [6.0, 0.6], [1.0, 0.3, 0.0], false), gold, Turned::default());
        self.plain(&self.sheet(&shape::band_fore(), [0.9, 0.5], [0.4, 0.2, 1.0], false), (paint::FRAME, mat::STONE), Turned::default());
        self.plain(&self.sheet(&shape::band_back(), [5.6, 0.6], [0.0, 0.3, -1.0], true), gold, Turned::default());
        let lip = Turned { top: 0.1, foot: 0.3, ..Turned::default() };
        self.plain(&self.sheet(&shape::lip(), [6.0, 0.3], [1.0, 0.3, 0.0], false), (paint::PALE, mat::STONE), lip);
        self.plain(&self.sheet(&shape::lip_back(), [5.6, 0.3], [0.0, 0.3, -1.0], true), (paint::PALE, mat::STONE), lip);
        let over = shape::brow();
        let brow = self.sheet(&over, [7.6, 3.2], [0.5, 1.0, 0.5], true);
        let mut m = Marks::of(&brow, self.level);
        marks::brow(&mut m, &over);
        self.put(&brow, hull, &m, Turned { foot: 0.22, aft: 0.34, ..Turned::default() });
        self.plain(&brow.under(|_, _| 0.22), dark, Turned::default());
    }
    fn wings(&self) {
        let hull = (paint::HULL, mat::STONE);
        for (over, size, aft) in [(shape::wing_fore(), [3.6, 2.7], false), (shape::wing_aft(), [6.0, 1.8], true)] {
            let wing = self.sheet(&over, size, [1.0, 0.8, 0.0], false);
            let mut m = Marks::of(&wing, self.level);
            if aft {
                marks::wing_aft(&mut m)
            } else {
                marks::wing_fore(&mut m)
            }
            let to = (self.wing, self.glass);
            wing.put(to, hull, &m.all, Turned { top: THICK, foot: 0.06, fore: 0.06, aft: 0.06 });
            // (Thin at its edges, thicker towards its middle: its root the thickest.)
            let thick = move |u: f64, v: f64| 0.06 + 0.9 * u * (1.0 - u) * v * (1.0 - v) * (1.6 - v);
            wing.under(thick).put(to, (paint::BELLY, mat::STONE), &[], Turned::default());
        }
        self.plain(&self.sheet(&shape::hinge(), [3.7, 0.3], [1.0, 0.2, 0.0], false), (paint::FRAME, mat::STONE), Turned::default());
        self.plain(&self.sheet(&shape::side(), [2.6, 1.3], [1.0, 0.3, 0.6], false), hull, Turned { fore: THICK, foot: THICK, ..Turned::default() });
    }
    fn nose(&self) {
        let over = shape::nose();
        let nose = self.sheet(&over, [9.0, 6.4], [0.5, 1.0, 0.3], false);
        let mut m = Marks::of(&nose, self.level);
        marks::nose(&mut m, &over);
        self.put(&nose, (paint::HULL, mat::STONE), &m, Turned::default());
        let frame = (paint::FRAME, mat::STONE);
        self.plain(&self.flat(&shape::roof(), [2.4, 0.9], [0.3, 1.0, 0.1]), (paint::HULL, mat::STONE), Turned::default());
        self.plain(&self.flat(&shape::facet(), [0.6, 0.9], [0.2, 1.0, 0.8]), (paint::HULL, mat::STONE), Turned::default());
        self.plain(&self.sheet(&shape::apron(), [4.8, 0.4], [1.0, 0.2, 0.3], false), (paint::HULL, mat::STONE), Turned::default());
        type Of = fn(&mut Marks, &Over);
        let faces: [(Over, [f64; 2], V3, Of); 3] = [
            (shape::shield(), [1.0, 0.9], [0.2, 0.7, 1.0], marks::shield),
            (shape::side_fore(), [2.0, 1.6], [1.0, 0.5, 0.3], marks::side_fore),
            (shape::side_aft(), [1.8, 1.0], [1.0, 0.5, 0.1], marks::side_aft),
        ];
        for (over, size, out, of) in faces {
            let face = self.flat(&over, size, out);
            let mut m = Marks::of(&face, self.level);
            of(&mut m, &over);
            self.put(&face, frame, &m, Turned::default());
        }
    }
    fn under(&self) {
        let (belly, down) = ((paint::BELLY, mat::STONE), [0.0, -1.0, 0.0]);
        let (over, out) = (low::keel(), [1.0, -0.8, 0.0]);
        let keel = self.sheet(&over, [11.0, 1.0], out, false);
        let mut m = Marks::of(&keel, self.level);
        marks::keel(&mut m, &over);
        self.put(&keel, belly, &m, Turned::default());
        self.plain(&self.sheet(&low::keel_foot(), [11.0, 0.15], down, false), belly, Turned::default());
        self.plain(&self.flat(&low::keel_end(), [1.5, 0.9], [0.0, -0.5, -1.0]), belly, Turned::default());
        self.plain(&self.sheet(&low::fore(), [3.2, 2.2], down, false), belly, Turned::default());
        self.plain(&self.flat(&low::chin(), [1.6, 1.0], down), belly, Turned::default());
        self.plain(&self.sheet(&low::cheek(), [1.0, 0.4], [1.0, 0.0, 0.3], false), belly, Turned::default());
        self.plain(&self.flat(&low::step(), [2.6, 0.6], [0.0, -0.4, -1.0]), belly, Turned::default());
        self.plain(&self.sheet(&low::along(), [6.3, 2.6], down, false), belly, Turned::default());
        self.plain(&self.sheet(&low::aft(), [4.4, 2.8], down, false), belly, Turned::default());
        // The ribbed wall, seen from within as it flies and from outside once its wing is folded; the ledge over it.
        let wall = self.sheet(&low::wall(), [8.9, 0.7], [1.0, 0.0, 0.0], false);
        for side in [wall.under(|_, _| 0.2), wall] {
            let mut m = Marks::of(&side, self.level);
            marks::ribs(&mut m);
            self.put(&side, (paint::HULL, mat::STONE), &m, Turned { foot: 0.1, fore: 0.1, aft: 0.1, ..Turned::default() });
        }
        let dark = (paint::DARK, mat::GAP);
        self.plain(&self.sheet(&low::ledge(), [8.9, 0.5], down, false), dark, Turned::default());
        self.plain(&self.sheet(&low::ledge_back(), [5.0, 0.6], down, false), belly, Turned::default());
    }
    /// The windshield's frame from within, its hole in it.
    fn frame_within(&self) {
        let over = shape::shield();
        let face = self.flat(&over, [1.0, 0.9], [0.2, 0.7, 1.0]).under(|_, _| marks::REVEAL);
        let mut m = Marks::of(&face, self.level);
        marks::shield_within(&mut m, &over);
        face.put((self.room, self.glass), (paint::GILT, mat::GILT), &m.all, Turned::default());
    }
}

fn corners(data: &[f32]) -> impl Iterator<Item = V3> + '_ {
    data.chunks_exact(STRIDE).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])
}
/// The near side of its windshield's two planes, by the one between them: through the innermost of its panes, a centimetre further in.
fn window(glass: &[f32]) -> Window {
    let over = shape::shield();
    let (a, b, c) = (over(0.5, 0.0), over(0.5, 1.0), over(0.0, 0.5));
    let n = cross(sub(b, a), sub(c, a));
    let n = unit(if n[2] < 0.0 { [0.0, -n[1], -n[2]] } else { [0.0, n[1], n[2]] });
    Window { n, d: corners(glass).fold(f64::INFINITY, |m, p| m.min(dot(p, n))) - 0.01 }
}
/// The Tel'tak at a level of detail, 0 its finest.
pub fn make_teltak(level: Level) -> Jumper {
    let [solid, glass, inside, port, starboard] = [0; 5].map(|_| Mesh::new(level));
    let turned = [mirrored(&solid), mirrored(&glass), mirrored(&inside), mirrored(&starboard)];
    for (solid, glass, room, wing) in [(&solid, &glass, &inside, &port), (&turned[0], &turned[1], &turned[2], &turned[3])] {
        let making = Making { solid, glass, wing, room, level };
        making.shell();
        making.wings();
        making.nose();
        making.under();
        making.frame_within();
    }
    room::room(&inside, level);
    let [outside, fore, door] = hatch::hatched(&solid.data(), &inside.data(), level);
    let glass = glass.data();
    let moved = vec![Moved { what: Moves::Wing(1.0), data: port.data() }, Moved { what: Moves::Wing(-1.0), data: starboard.data() }, Moved { what: Moves::Hatch, data: door }];
    // (All it reaches, its wings out or on their way in, its hatch shut or open.)
    let reached = |m: &Moved| -> Vec<V3> {
        [0.0, 0.25, 0.5, 0.75, 1.0]
            .iter()
            .flat_map(|k| {
                let at = moves::place_of(m.what, *k, *k);
                corners(&m.data).map(move |p| put(&at, p)).collect::<Vec<_>>()
            })
            .collect()
    };
    let all: Vec<V3> = corners(&outside).chain(moved.iter().flat_map(reached)).collect();
    let (least, most_) = span(all.iter().copied());
    let centre = mul(add(least, most_), 0.5);
    let radius = all.iter().fold(0.0, |r, p| most([r, length(sub(*p, centre))]));
    let (lo, hi) = span(corners(&outside).chain(moved[..2].iter().flat_map(|m| corners(&m.data))));
    let lightable = Some([placed([-2.25, room::FLOOR - 0.05, -4.4]), placed([2.25, 1.35, 6.75])]);
    let window = window(&glass);
    let none = Vec::new;
    Jumper {
        fore,
        aft: none(),
        ramp: none(),
        pods: Vec::new(),
        weapons: Vec::new(),
        leaves: Vec::new(),
        glass,
        moved,
        lightable,
        outside,
        lo,
        hi,
        window,
        centre,
        radius,
        holds: [least, most_],
    }
}
/// How long, how wide and how high it is, m, to the tenth.
pub fn size(of: &Jumper) -> V3 {
    let tenth = |v: f64| base::sums::fixed(v, 1);
    [tenth(of.hi[2] - of.lo[2]), tenth(of.hi[0] - of.lo[0]), tenth(of.hi[1] - of.lo[1])]
}
