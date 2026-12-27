//! The Tel'tak, the Goa'uld cargo ship (the owner, 2026-12-27; docs/TELTAK_PLAN.md): its outside, whole, its wings out as it flies. Its nose towards +z, its port
//! side +x, its wings' lowest at y = 0. Told as the jumper's meshes are (`Jumper`), so that the same passes draw it: a hull that does not move, and its panes.
pub mod line;
pub mod marks;
pub mod paint;
pub mod shape;
pub mod sheet;

use crate::jumper::V3;
use crate::jumper::hull::{Jumper, Window, span};
use crate::jumper::mesh::{Level, Mesh, STRIDE, mat, mul, sub};
use crate::jumper::pods::mirrored;
use crate::jumper::relief::most;
use base::sums::length;
use line::Over;
use marks::Marks;
use sheet::{Sheet, Turned};

/// A square's side on its sheets at each level, m.
const STEPS: [f64; 4] = [0.24, 0.42, 0.75, 1.3];
/// How much wider they are where a sheet is flat, or hardly bends.
const FLAT: f64 = 3.0;
/// How thick its hull is where its edge shows, m.
const THICK: f64 = 0.08;

struct Making<'a> {
    solid: &'a Mesh,
    glass: &'a Mesh,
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
        self.plain(&self.sheet(&shape::band_back(), [5.6, 0.6], [0.0, 0.3, -1.0], true), gold, Turned::default());
        let lip = Turned { top: 0.1, foot: 0.3, ..Turned::default() };
        self.plain(&self.sheet(&shape::lip(), [6.0, 0.3], [1.0, 0.3, 0.0], false), (paint::PALE, mat::STONE), lip);
        self.plain(&self.sheet(&shape::lip_back(), [5.6, 0.3], [0.0, 0.3, -1.0], true), (paint::PALE, mat::STONE), lip);
        let over = shape::brow();
        let brow = self.sheet(&over, [7.6, 3.2], [0.5, 1.0, 0.5], true);
        let mut m = Marks::of(&brow, self.level);
        marks::brow(&mut m, &over);
        self.put(&brow, hull, &m, Turned { foot: 0.22, aft: THICK, ..Turned::default() });
        self.plain(&brow.under(|_, _| 0.22), dark, Turned::default());
    }
    fn wings(&self) {
        let hull = (paint::HULL, mat::STONE);
        for (over, size, aft) in [(shape::wing_fore(), [3.6, 2.7], false), (shape::wing_aft(), [6.0, 1.8], true)] {
            let wing = self.sheet(&over, size, [1.0, 0.8, 0.0], false);
            let mut m = Marks::of(&wing, self.level);
            if aft { marks::wing_aft(&mut m) } else { marks::wing_fore(&mut m) }
            self.put(&wing, hull, &m, Turned { top: THICK, foot: 0.06, fore: 0.06, aft: 0.06 });
            // (Thin at its edges, thicker towards its middle: its root the thickest.)
            let thick = move |u: f64, v: f64| 0.06 + 0.9 * u * (1.0 - u) * v * (1.0 - v) * (1.6 - v);
            self.plain(&wing.under(thick), (paint::BELLY, mat::STONE), Turned::default());
        }
        self.plain(&self.sheet(&shape::hinge(), [3.7, 0.3], [1.0, 0.2, 0.0], false), (paint::FRAME, mat::STONE), Turned::default());
        self.plain(&self.sheet(&shape::side(), [2.6, 1.3], [1.0, 0.3, 0.6], false), hull, Turned { fore: THICK, foot: THICK, ..Turned::default() });
    }
    fn nose(&self) {
        let nose = self.sheet(&shape::nose(), [9.0, 6.4], [0.5, 1.0, 0.3], false);
        let mut m = Marks::of(&nose, self.level);
        marks::nose(&mut m);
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
        self.plain(&self.flat(&shape::under(), [11.5, 3.9], down), belly, Turned::default());
        self.plain(&self.flat(&shape::under_aft(), [4.9, 1.6], down), belly, Turned::default());
        self.plain(&self.flat(&shape::keel(), [10.4, 1.3], [0.5, -1.0, 0.0]), belly, Turned::default());
        self.plain(&self.flat(&shape::keel_end(), [1.9, 0.9], [0.0, -0.3, -1.0]), belly, Turned::default());
        self.plain(&self.flat(&shape::keel_tail(), [4.3, 1.2], [0.3, -1.0, -0.3]), belly, Turned::default());
    }
}

/// The Tel'tak at a level of detail, 0 its finest.
pub fn make_teltak(level: Level) -> Jumper {
    let (solid, glass) = (Mesh::new(level), Mesh::new(level));
    for (solid, glass) in [(solid.clone(), glass.clone()), (mirrored(&solid), mirrored(&glass))] {
        let making = Making { solid: &solid, glass: &glass, level };
        making.shell();
        making.wings();
        making.nose();
        making.under();
    }
    let outside = solid.data();
    let corners = || outside.chunks_exact(STRIDE).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]);
    let (lo, hi) = span(corners());
    let centre = mul([lo[0] + hi[0], lo[1] + hi[1], lo[2] + hi[2]], 0.5);
    let radius = corners().fold(0.0, |r, p| most([r, length(sub(p, centre))]));
    // (Nothing of it is a room yet: seen through its windshield from nowhere.)
    let window = Window { n: [0.0, 0.0, 1.0], d: f64::INFINITY };
    let none = Vec::new;
    Jumper { fore: none(), aft: none(), ramp: none(), pods: Vec::new(), weapons: Vec::new(), leaves: Vec::new(), glass: glass.data(), outside, lo, hi, window, centre, radius, holds: [lo, hi] }
}
/// How long, how wide and how high it is, m, to the tenth.
pub fn size(of: &Jumper) -> V3 {
    let tenth = |v: f64| base::sums::fixed(v, 1);
    [tenth(of.hi[2] - of.lo[2]), tenth(of.hi[0] - of.lo[0]), tenth(of.hi[1] - of.lo[1])]
}
