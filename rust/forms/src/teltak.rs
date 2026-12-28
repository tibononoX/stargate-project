//! The Tel'tak, the Goa'uld cargo ship (the owner, 2026-12-27; docs/TELTAK_PLAN.md): its hull; its wings, the panels before them, its skids, its keel and its hatch, which move (`moves`); the bay those
//! panels leave (`bay`); its inside (`room`).
//! Its nose towards +z, its port side +x, its wings' lowest at y = 0 as it flies. Told as the jumper's meshes are (`Jumper`), so that the same passes draw it.
mod bay;
pub mod bulkhead;
mod cockpit;
mod console;
mod cut;
mod fit;
pub mod hatch;
mod hold;
pub mod hood;
pub mod line;
pub mod lit;
pub mod low;
pub mod marks;
pub mod moves;
pub mod paint;
pub mod panel;
mod pod;
mod pod_room;
pub mod room;
pub mod shape;
pub mod sheet;
pub mod solid;
pub mod writing;

use crate::jumper::hull::{Jumper, Window, span};
use crate::jumper::mesh::{Level, Mesh, STRIDE, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::pods::{mirrored, put};
use crate::jumper::relief::most;
use crate::jumper::{P2, V3};
use base::sums::length;
use fit::Fit;
use line::Over;
use marks::Marks;
use moves::{Moved, Moves};
use shape::placed;
use sheet::{Sheet, Turned};

/// A square's side on its sheets at each level, in the pictures' unit, as all their lengths here.
const STEPS: [f64; 4] = [0.24, 0.42, 0.75, 1.3];
/// How much wider they are where a sheet is flat, or hardly bends.
const FLAT: f64 = 3.0;
/// How thick its hull is where its edge shows.
const THICK: f64 = 0.08;

/// What one half of it is made into: its hull, its panes; its wing's two halves; what is cut where its panel is: the whole of a sheet outboard, its
/// lining, what goes only as far aft as the panel does; what the panel before that is of, its belly cut as the first is, its side whole; its skid; its keel.
struct Making<'a> {
    solid: &'a Mesh,
    glass: &'a Mesh,
    wing: [&'a Mesh; 2],
    panel: &'a Mesh,
    lining: &'a Mesh,
    long: &'a Mesh,
    tongue: &'a Mesh,
    before: &'a Mesh,
    skid: &'a Mesh,
    keel: &'a Mesh,
    level: Level,
}
/// How far aft the panel goes, in the unit: from there the ribbed wall, the ledge and the belly outboard stay.
const PANEL_AFT: f64 = -2.0;
/// Inboard its lining is kept only by its fore edge, where one sees in under it: aft of that are its rooms. How far aft of a line along that edge, in the unit.
const EAVES: [f64; 3] = [4.5, 0.9, 0.6];
/// The plate that shuts what one would see over its nose, in under its brow, from its rooms' wall out: how far along the ship; its corners, either side alike.
const BEHIND_AT: f64 = 2.20;
const BEHIND: [&[P2]; 2] = [
    &[[1.77, -1.25], [2.15, -1.25], [2.15, -0.65], [1.635, -0.65]],
    &[[1.635, -0.65], [2.15, -0.65], [2.15, -0.51], [2.08, -0.13], [1.90, 0.05], [1.72, 0.24], [1.52, 0.44], [1.24, 0.44]],
];
impl Making<'_> {
    /// A sheet some so long along and down, facing the side `out` is on.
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
        self.on(self.solid, sheet, paint, turned);
    }
    fn on(&self, to: &Mesh, sheet: &Sheet, paint: (V3, f64), turned: Turned) {
        sheet.put((to, self.glass), paint, &[], turned);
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
        brow.put((self.panel, self.glass), hull, &m.all, Turned { foot: 0.22, aft: 0.34, ..Turned::default() });
        self.on(self.lining, &brow.under(|_, _| 0.22), dark, Turned::default());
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
            let to = (self.wing[usize::from(!aft)], self.glass);
            // (The aft half is the other's sheath: as thick at its edges as holds it. The fore one's own edges are made apart.)
            let edge = shape::EDGE_AFT;
            let turned = if aft { Turned { top: edge, foot: edge, fore: edge, aft: edge } } else { Turned { aft: shape::thick_fore(1.0, 0.0), ..Turned::default() } };
            wing.put(to, hull, &m.all, turned);
            wing.under(if aft { shape::thick_aft } else { shape::thick_fore }).put(to, (paint::BELLY, mat::STONE), &[], Turned::default());
        }
        self.on(self.wing[1], &self.sheet(&shape::wing_roll(), [3.6, 0.35], [0.4, 0.2, 1.0], false), hull, Turned::default());
        for (end, way) in [(0.0, [-1.0, 0.5, 0.0]), (1.0, [1.0, -0.8, 0.0])] {
            self.on(self.wing[1], &self.sheet(&shape::wing_edge(end), [2.7, 0.1], way, false), (mul(paint::HULL, 0.55), mat::STONE), Turned::default());
            self.on(self.wing[1], &self.sheet(&shape::wing_roll_end(end), [0.35, 0.1], way, false), (paint::DARK, mat::STONE), Turned::default());
        }
        self.on(self.wing[1], &self.sheet(&shape::ring(), [1.9, 0.72], [0.0, 1.0, 0.0], false), (mul(paint::FRAME, 0.6), mat::STONE), Turned::default());
        self.on(self.panel, &self.sheet(&shape::hinge(), [3.7, 0.3], [1.0, 0.2, 0.0], false), (paint::FRAME, mat::STONE), Turned::default());
        // (Its fore edge as deep as the nose goes on under it.)
        let side = self.sheet(&shape::side(), [2.6, 1.3], [1.0, 0.3, 0.6], false);
        let mut m = Marks::of(&side, self.level);
        marks::side(&mut m);
        side.put((self.before, self.glass), hull, &m.all, Turned { fore: 2.0 * THICK, foot: THICK, ..Turned::default() });
    }
    fn nose(&self) {
        let over = shape::nose();
        let nose = self.sheet(&over, [9.0, 6.4], [0.5, 1.0, 0.3], false);
        let mut m = Marks::of(&nose, self.level);
        marks::nose(&mut m, &over);
        self.put(&nose, (paint::HULL, mat::STONE), &m, Turned::default());
        let frame = (paint::FRAME, mat::STONE);
        // (Its canopy's roof; its windshield's frame, the slope down to the canopy's point.)
        let fit = Fit { to: self.solid, level: self.level };
        for plate in shape::roof() {
            fit.piece(&plate, placed([3.0, 9.0, 6.0]), (paint::HULL, mat::STONE));
        }
        for plate in shape::neck() {
            fit.piece(&plate, placed([2.0, 1.5, 9.0]), frame);
        }
        for ((c, to), tone) in shape::framing().into_iter().zip([mul(paint::FRAME, 0.8), paint::FRAME, paint::FRAME, paint::HULL, paint::FRAME]) {
            fit.piece(&c, to, (tone, mat::STONE));
        }
        for leg in shape::apron() {
            self.plain(&self.flat(&leg, [1.6, 0.4], [1.0, 0.2, 0.3]), frame, Turned::default());
        }
        for plate in shape::sides() {
            fit.glazed(plate, 0.05 * shape::SCALE, placed([9.0, 5.0, 6.0]), [frame, (paint::SIGNS, mat::SIGNS)]);
        }
        let over = shape::shield();
        let face = self.flat(&over, [1.0, 0.9], [0.2, 0.7, 1.0]);
        let mut m = Marks::of(&face, self.level);
        marks::shield(&mut m, &over);
        self.put(&face, frame, &m, Turned::default());
    }
    fn under(&self) {
        let (belly, down) = ((paint::BELLY, mat::STONE), [0.0, -1.0, 0.0]);
        let (over, out) = (low::keel(), [1.0, -0.8, 0.0]);
        let keel = self.sheet(&over, [11.0, 1.0], out, false);
        let mut m = Marks::of(&keel, self.level);
        marks::barred(&mut m, &over, 1);
        keel.put((self.keel, self.glass), belly, &m.all, Turned::default());
        self.on(self.keel, &self.sheet(&low::keel_foot(), [11.0, 0.15], down, false), belly, Turned::default());
        self.on(self.keel, &self.flat(&low::keel_end(), [1.5, 0.9], [0.0, -0.5, -1.0]), belly, Turned::default());
        self.on(self.keel, &self.flat(&low::keel_tail(), [0.15, 0.9], [0.0, -0.5, -1.0]), belly, Turned::default());
        self.plain(&self.sheet(&low::keel_guide(), [11.0, 0.3], out, false), belly, Turned::default());
        self.plain(&self.sheet(&low::keel_lip(), [11.0, 0.1], down, false), belly, Turned::default());
        // The pan under its cockpit, a pane in its side; the flat of its belly.
        let over = low::pan_side();
        let side = self.sheet(&over, [3.2, 0.5], [1.0, -0.3, 0.2], false);
        let mut m = Marks::of(&side, self.level);
        marks::barred(&mut m, &over, 0);
        self.put(&side, belly, &m, Turned::default());
        self.plain(&self.sheet(&low::pan(), [5.0, 1.2], down, true), belly, Turned::default());
        // (As many squares along it as what goes on outboard from it, or its rooms' floor would come through where that begins to rise.)
        self.plain(&self.sheet(&low::flat(), [6.6, 1.2 / FLAT], down, false), belly, Turned::default());
        self.on(self.tongue, &self.sheet(&low::fore(), [2.8, 1.8], down, false), belly, Turned::default());
        self.plain(&self.flat(&low::chin(), [1.6, 1.0], down), belly, Turned::default());
        self.plain(&self.sheet(&low::cheek(), [1.0, 0.4], [1.0, 0.0, 0.3], false), belly, Turned::default());
        self.on(self.long, &self.flat(&low::step(), [2.6, 0.6], [0.0, -0.4, -1.0]), belly, Turned::default());
        self.on(self.long, &self.sheet(&low::along(), [6.6, 1.5], down, false), belly, Turned::default());
        for (over, along) in low::aft().iter().zip([1.6, 2.9]) {
            self.plain(&self.sheet(over, [along, 2.8], down, false), belly, Turned::default());
        }
        // The wall its skid slides along, down to the ledge; the skid, seen from both its sides.
        let wall = self.sheet(&low::wall(), [8.9, 0.3], [1.0, 0.0, 0.0], false);
        self.on(self.long, &wall.under(|_, _| 0.02), belly, Turned::default());
        self.on(self.long, &wall, belly, Turned::default());
        let skid = self.sheet(&low::skid(), [5.6, 0.45], [1.0, 0.2, 0.0], false);
        for (side, edge) in [(skid.under(|_, _| 0.12), 0.0), (skid, 0.12)] {
            let mut m = Marks::of(&side, self.level);
            marks::teeth(&mut m);
            side.put((self.skid, self.glass), (mul(paint::FRAME, 0.8), mat::STONE), &m.all, Turned { top: 0.0, foot: edge, fore: edge, aft: edge });
        }
        let dark = (paint::DARK, mat::GAP);
        self.on(self.long, &self.sheet(&low::ledge(), [8.9, 0.5], down, false), dark, Turned::default());
        self.plain(&self.sheet(&low::ledge_back(), [5.0, 0.6], down, false), belly, Turned::default());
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
/// What is outside its canopy, on one side of it, of some of its hull: its brow's edge and lining hang over that, and would come through into the cockpit.
fn off_canopy(data: &[f32], side: f64) -> Vec<f32> {
    let [_, [plate, _]] = shape::sides();
    let over = |[a, b, c]: [V3; 3], out: V3| {
        let n = unit(cross(sub(b, a), sub(c, a)));
        let n = if dot(n, out) < 0.0 { mul(n, -1.0) } else { n };
        move |p: V3| dot(n, sub([side * p[0], p[1], p[2]], a))
    };
    // (Aft of it that hull is its rooms' own cover.)
    let end = plate[2][2];
    let [fore, aft] = cut::parted(data, |p: V3| p[2] - end);
    let [out, within] = cut::parted(&fore, over([plate[0], plate[1], plate[3]], [1.0, 0.0, 0.0]));
    let [above, _] = cut::parted(&within, over([plate[0], plate[1], shape::roof()[0][1]], [0.0, 1.0, 0.0]));
    [aft, out, above].concat()
}
/// One side of it (1 port, -1 starboard) made on into the hull's and the panes' meshes: what of its hull is cut off what moves, then what moves.
fn half(side: f64, [solid, glass]: [&Mesh; 2], level: Level) -> (Vec<f32>, Vec<Moved>) {
    let own = [0; 9].map(|_| Mesh::new(level));
    let on = |to: &Mesh| if side > 0.0 { to.elsewhere(|p| p, |n| n) } else { mirrored(to) };
    let [solid, glass] = [solid, glass].map(on);
    let [aft, fore, panel, lining, long, tongue, fore_side, skid, keel] = own.each_ref().map(on);
    let making = Making {
        solid: &solid,
        glass: &glass,
        wing: [&aft, &fore],
        panel: &panel,
        lining: &lining,
        long: &long,
        tongue: &tongue,
        before: &fore_side,
        skid: &skid,
        keel: &keel,
        level,
    };
    making.shell();
    making.wings();
    making.nose();
    making.under();
    if side < 0.0 {
        bay::bay(&solid, level);
    }
    let [aft, fore, panel, lining, long, tongue, fore_side, skid, keel] = own.map(|m| m.data());
    let [panel, lining] = [panel, lining].map(|data| off_canopy(&data, side));
    let [cut, end] = [placed([shape::CUT, 0.0, 0.0])[0], placed([0.0, 0.0, PANEL_AFT])[2]];
    let out = |p: V3| side * p[0] - cut;
    let [lining, within] = cut::parted(&lining, out);
    // (To starboard as far out as the bay's wall alone: before that it would hang in the open bay.)
    let beyond = |p: V3| {
        let [x, y, _] = shape::told(p);
        -x - bay::back_at(y)
    };
    let within = if side < 0.0 { cut::parted(&within, beyond)[1].clone() } else { within };
    let eaves = |p: V3| {
        let [x, _, z] = shape::told(p);
        z - (EAVES[0] - EAVES[1] * x.abs() - EAVES[2])
    };
    let [eaves, _] = cut::parted(&within, eaves);
    let of = |what: Moves, data: Vec<f32>| Moved { what, data };
    let mut moves = vec![of(Moves::Wing(side), aft), of(Moves::WingFore(side), fore), of(Moves::Skid(side), skid), of(Moves::Keel, keel)];
    // (No door to port: all of its hull there stays; the owner, 2026-12-27.)
    if side > 0.0 {
        return ([panel, lining, long, tongue, fore_side, eaves].concat(), moves);
    }
    // Cut along the brow's seam, and the plane that is in but for its arch: what is inboard of it stays.
    let seam = |p: V3| {
        let [x, y, z] = shape::told(p);
        side * x - shape::cut_at([z, y])
    };
    let [panel, stays] = cut::parted(&panel, seam);
    let [before, behind] = cut::parted(&long, |p| p[2] - end);
    let [more, inboard] = cut::parted(&before, out);
    let [tongue, chin] = cut::parted(&tongue, out);
    moves.extend([of(Moves::Panel, [panel, more, lining].concat()), of(Moves::Tongue, [tongue, fore_side].concat())]);
    ([stays, behind, inboard, chin, eaves].concat(), moves)
}
/// The Tel'tak at a level of detail, 0 its finest.
pub fn make_teltak(level: Level) -> Jumper {
    let [solid, glass, inside] = [0; 3].map(|_| Mesh::new(level));
    let mut moved = Vec::new();
    let mut hull = Vec::new();
    for side in [1.0, -1.0] {
        let (stays, moves) = half(side, [&solid, &glass], level);
        hull.extend(stays);
        moved.extend(moves);
    }
    hatch::pocket(&Fit { to: &solid, level });
    // (What closes the way in between its nose and its brow, aft of the canopy.)
    for side in [1.0, -1.0] {
        for plate in BEHIND {
            let c: Vec<V3> = plate.iter().map(|[x, y]| fit::on(side, [*x, *y, BEHIND_AT])).collect();
            Fit { to: &solid, level }.piece(&c, fit::on(side, [1.9, 0.0, 9.0]), (paint::DARK, mat::GAP));
        }
    }
    // (Its keel's two halves go as one.)
    let (halves, mut moved): (Vec<Moved>, Vec<Moved>) = moved.into_iter().partition(|m| m.what == Moves::Keel);
    moved.push(Moved { what: Moves::Keel, data: halves.into_iter().flat_map(|m| m.data).collect() });
    let walls = room::room(&inside, level);
    let [outside, fore] = [[solid.data(), hull].concat(), [inside.data(), walls].concat()];
    let glass = glass.data();
    moved.push(Moved { what: Moves::Frame, data: hatch::frame(level) });
    moved.push(Moved { what: Moves::Sleeve, data: hatch::sleeve(level) });
    moved.extend(hatch::leaves(level).into_iter().enumerate().map(|(k, data)| Moved { what: Moves::Leaf(k), data }));
    moved.extend(bulkhead::leaves(level).into_iter().enumerate().map(|(k, data)| Moved { what: Moves::Door(k), data }));
    moved.push(Moved { what: Moves::Hood, data: hood::hood(level) });
    // (All it reaches, its wings out or on their way in, its hatch shut or open.)
    let reached = |m: &Moved| -> Vec<V3> {
        [0.0, 0.25, 0.5, 0.75, 1.0]
            .iter()
            .flat_map(|k| {
                let at = moves::place_of(m.what, [*k, 1.0 - *k, 1.0 - *k, 0.0, 0.0]);
                corners(&m.data).map(move |p| put(&at, p)).collect::<Vec<_>>()
            })
            .collect()
    };
    let all: Vec<V3> = corners(&outside).chain(moved.iter().flat_map(reached)).collect();
    let (least, most_) = span(all.iter().copied());
    let centre = mul(add(least, most_), 0.5);
    let radius = all.iter().fold(0.0, |r, p| most([r, length(sub(*p, centre))]));
    let (lo, hi) = span(corners(&outside).chain(moved.iter().filter(|m| matches!(m.what, Moves::Wing(_) | Moves::WingFore(_) | Moves::Panel)).flat_map(|m| corners(&m.data))));
    let lightable = Some([placed([-2.35, room::FLOOR - 0.05, room::AFT - 0.1]), placed([2.35, 2.0, 6.75])]);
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
