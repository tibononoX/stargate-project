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
pub mod laps;
pub mod line;
pub mod lit;
pub mod low;
pub mod marks;
pub mod moves;
pub mod nooks;
pub mod paint;
pub mod panel;
mod pod;
mod pod_room;
pub mod room;
pub mod shape;
pub mod sheet;
pub mod solid;
pub mod writing;

use crate::jumper::V3;
use crate::jumper::hull::{Jumper, Window, span};
use crate::jumper::mesh::{Level, Mesh, STRIDE, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::pods::{mirrored, put};
use crate::jumper::relief::most;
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
/// How long its brow is along its outer end, that its strip goes on from.
const BROW_DOWN: f64 = 3.6;
/// How thick its hull is where its edge shows.
const THICK: f64 = 0.08;
/// How long a shell's round edge is told to be, over its round: so many squares there.
const ROUNDED: f64 = 1.2;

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
    flap: &'a Mesh,
    before: &'a Mesh,
    skid: &'a Mesh,
    keel: &'a Mesh,
    level: Level,
}
/// How wide the sill of its belly is that stays by its bay's foot, m; from where aft, and by how much further it is all there; how much wider it is by its aft end, that swings in as it goes.
const SILL: [f64; 4] = [0.17, 3.5, 0.9, 0.10];
/// How far aft the panel goes, in the unit: from there the ribbed wall, the ledge and the belly outboard stay.
const PANEL_AFT: f64 = -2.0;
/// From so far out, m, by how much further aft each step out.
const PANEL_LIP: [f64; 2] = [3.6 * shape::SCALE, 0.55];
/// Inboard its lining is kept only by its fore edge, where one sees in under it: aft of that are its rooms. How far aft of a line along that edge, in the unit.
const EAVES: [f64; 3] = [4.5, 0.9, 1.2];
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
        let flank = self.sheet(&laps::face(), [6.0, down], [1.0, 0.6, 0.2], false);
        let mut m = Marks::of(&flank, self.level);
        marks::flank(&mut m);
        self.put(&flank, hull, &m, Turned { foot: 0.12, ..Turned::default() });
        // (Its front edge, round; in under that all is dark, and the brow goes on.)
        let [rim, on] = laps::rim();
        self.plain(&self.sheet(&rim, [down, ROUNDED], [0.0, -0.4, 1.0], true), hull, Turned::default());
        self.plain(&self.sheet(&on, [0.8, ROUNDED], [0.0, -0.4, 1.0], false), hull, Turned::default());
        let [lining, shut] = laps::under();
        self.plain(&self.sheet(&lining, [6.0, 0.8], [0.0, -1.0, 0.0], false), dark, Turned::default());
        self.plain(&self.sheet(&shut, [6.0, 0.4], [0.0, 0.0, 1.0], false), dark, Turned::default());
        let back = self.sheet(&shape::back(), [4.6, down], [0.1, 0.4, -1.0], true);
        let mut m = Marks::of(&back, self.level);
        marks::back(&mut m);
        self.put(&back, hull, &m, Turned { foot: 0.12, ..Turned::default() });
        let gold = (paint::GOLD, mat::GOLD);
        self.plain(&self.sheet(&shape::band(), [6.0, 0.6], [1.0, 0.3, 0.0], false), gold, Turned::default());
        self.plain(&self.sheet(&shape::band_back(), [5.6, 0.6], [0.0, 0.3, -1.0], true), gold, Turned::default());
        let lip = Turned { top: 0.1, foot: 0.3, ..Turned::default() };
        self.plain(&self.sheet(&shape::lip(), [6.0, 0.7], [1.0, 0.3, 0.0], false), (paint::PALE, mat::STONE), Turned { foot: 0.0, ..lip });
        self.plain(&self.sheet(&shape::lip_under(), [6.0, 0.3], [0.0, -1.0, 0.0], false), (mul(paint::PALE, 0.55), mat::STONE), Turned::default());
        self.plain(&self.sheet(&shape::lip_back(), [5.6, 0.3], [0.0, 0.3, -1.0], true), (paint::PALE, mat::STONE), lip);
        let over = laps::brow();
        let brow = self.sheet(&over, [7.6, BROW_DOWN], [0.5, 1.0, 0.5], true);
        let mut m = Marks::of(&brow, self.level);
        marks::brow(&mut m, &over);
        brow.put((self.panel, self.glass), hull, &m.all, Turned { aft: 0.03, ..Turned::default() });
        let edge = self.sheet(&laps::brow_edge(), [7.6, ROUNDED], [0.2, 0.0, 1.0], true);
        let mut m = Marks::of(&edge, self.level);
        marks::brow_edge(&mut m, &over);
        edge.put((self.panel, self.glass), hull, &m.all, Turned::default());
        let over = laps::tail();
        let tail = self.sheet(&over, [7.6, 0.8], [0.3, 1.0, 0.0], false);
        let mut m = Marks::of(&tail, self.level);
        marks::tail(&mut m, &over);
        tail.put((self.panel, self.glass), hull, &m.all, Turned::default());
        self.on(self.lining, &brow.under(laps::thick_within), (paint::BELLY, mat::STONE), Turned::default());
    }
    fn wings(&self) {
        let (hull, shade, dark) = ((paint::HULL, mat::STONE), (mul(paint::HULL, 0.55), mat::STONE), (paint::DARK, mat::GAP));
        let up = [1.0, 0.8, 0.0];
        // (The aft half is the other's sheath: as thick at its edges as holds it.)
        let edge = shape::EDGE_AFT;
        let [aft, fore] = self.wing;
        let wing = self.sheet(&laps::wing_aft(), [6.0, 1.8], up, false);
        let mut m = Marks::of(&wing, self.level);
        marks::wing_aft(&mut m);
        wing.put((aft, self.glass), hull, &m.all, Turned { top: edge, foot: edge, fore: 0.0, aft: edge });
        self.on(aft, &self.sheet(&laps::wing_aft_edge(), [1.8, 0.1], [0.0, 0.0, 1.0], false), dark, Turned::default());
        self.on(aft, &wing.under(laps::thick_aft), (paint::BELLY, mat::STONE), Turned::default());
        // (The fore one round its front and its foot; as many squares there as its face has, and its underside.)
        let [along, down] = [3.6, 2.7];
        let wing = self.sheet(&laps::wing_fore(), [along, down], up, false);
        let mut m = Marks::of(&wing, self.level);
        marks::wing_fore(&mut m);
        wing.put((fore, self.glass), hull, &m.all, Turned::default());
        let [front, foot] = laps::wing_roll();
        self.on(fore, &self.sheet(&front, [down, 0.45], [0.4, 0.2, 1.0], false), hull, Turned::default());
        self.on(fore, &self.sheet(&foot, [along, 0.35], [1.0, -0.4, 0.0], false), hull, Turned::default());
        self.on(fore, &self.sheet(&laps::wing_below(), [along, down], up.map(|k| -k), false), (paint::BELLY, mat::STONE), Turned::default());
        let [end, floor] = laps::groove();
        self.on(fore, &self.sheet(&end, [down, 0.1], [0.0, 0.0, -1.0], false), shade, Turned::default());
        self.on(fore, &self.sheet(&floor, [down, 0.2], up, false), dark, Turned::default());
        let [cap, pin] = laps::root();
        self.on(fore, &self.sheet(&cap, [0.5, 0.2], [-1.0, 0.5, 0.0], false), dark, Turned::default());
        self.on(fore, &self.sheet(&pin, [0.5, 0.2], [0.0, 0.3, 1.0], false), dark, Turned::default());
        // The little wing over its top, on the panel: as many squares along as the brow has down its outer end. Then on in under the lip.
        for (over, long) in laps::flap().iter().zip([BROW_DOWN, 0.5]) {
            let flap = self.sheet(over, [long, 0.4], up, false);
            self.on(self.flap, &flap, (mul(paint::FRAME, 1.35), mat::STONE), Turned { foot: 0.05, ..Turned::default() });
            self.on(self.flap, &flap.under(|_, _| 0.04), dark, Turned::default());
        }
        // The side before it, its fore edge as deep as the nose goes on under it; the socket its root is in.
        let side = self.sheet(&laps::side(), [2.6, 1.3], [1.0, 0.3, 0.6], false);
        let mut m = Marks::of(&side, self.level);
        marks::side(&mut m);
        side.put((self.before, self.glass), hull, &m.all, Turned { foot: THICK, ..Turned::default() });
        self.on(self.before, &self.sheet(&laps::side_edge(THICK), [1.3, ROUNDED], [0.3, 0.1, 1.0], false), hull, Turned::default());
        for (over, (long, tone)) in laps::socket().iter().zip([(0.1, shade), (0.2, dark), (0.3, dark)]) {
            self.on(self.before, &self.sheet(over, [0.7, long], [0.5, -0.3, -1.0], false), tone, Turned::default());
        }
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
        // (What shuts the way in between that and the brow, far back; beside it, the nose going on up in there.)
        let hull = (paint::HULL, mat::STONE);
        self.plain(&self.sheet(&laps::neck(), [2.4, 0.4], [0.3, 0.0, 1.0], false), (mul(paint::HULL, 0.45), mat::STONE), Turned::default());
        for plate in laps::cheeks() {
            fit.piece(&plate, placed([4.0, 1.5, 6.0]), hull);
        }
        let [collar, by, on] = laps::collar();
        self.plain(&self.sheet(&collar, [1.5, 0.6], [0.4, 0.6, 1.0], false), hull, Turned::default());
        self.plain(&self.sheet(&by, [0.6, 0.3], [0.2, 0.1, 1.0], false), hull, Turned::default());
        self.plain(&self.sheet(&on, [2.8, 0.3], [0.2, 0.1, 1.0], false), hull, Turned::default());
        let (dark, post, side) = (mul(paint::FRAME, 0.62), mul(paint::PALE, 1.1), mul(paint::FRAME, 1.25));
        let tones = [dark, dark, dark, post, side, side, side, paint::HULL, paint::HULL, paint::HULL, mul(paint::FRAME, 0.8)];
        for ((c, to), tone) in shape::framing().into_iter().zip(tones) {
            fit.piece(&c, to, (tone, mat::STONE));
        }
        for leg in shape::apron() {
            self.plain(&self.flat(&leg, [1.6, 0.4], [1.0, 0.2, 0.3]), frame, Turned::default());
        }
        for plate in shape::sides() {
            fit.glazed(plate, 0.05 * shape::SCALE, placed([9.0, 5.0, 6.0]), [frame, (paint::SIGNS, mat::SIGNS)]);
        }
        // (Its windshield, let in to its frame: that one's lip round it.)
        let [rim, sunk] = [0.0, shape::LET_IN].map(|deep| shape::pane_in(deep).map(placed));
        let middle = mul(sunk.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
        for k in 0..4 {
            let j = (k + 1) % 4;
            fit.piece(&[rim[k], rim[j], sunk[j], sunk[k]], middle, (dark, mat::STONE));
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
        self.plain(&self.flat(&low::pan_fore(), [0.4, 0.4], down), belly, Turned::default());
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
    let [_, [plate, pane]] = shape::sides();
    let over = |[a, b, c]: [V3; 3], out: V3| {
        let n = unit(cross(sub(b, a), sub(c, a)));
        let n = if dot(n, out) < 0.0 { mul(n, -1.0) } else { n };
        move |p: V3| dot(n, sub([side * p[0], p[1], p[2]], a))
    };
    // (Aft of it that hull is its rooms' own cover.)
    let end = plate[2][2];
    let [fore, aft] = cut::parted(data, |p: V3| p[2] - end);
    let [out, within] = cut::parted(&fore, over([pane[0], pane[1], pane[3]], [1.0, 0.0, 0.0]));
    // (Over either of its roof's two plates.)
    let roof = shape::roof().map(|plate| over(plate, [0.0, 1.0, 0.0]));
    let [above, _] = cut::parted(&within, |p: V3| most(roof.each_ref().map(|of| of(p))));
    [aft, out, above].concat()
}
/// One side of it (1 port, -1 starboard) made on into the hull's and the panes' meshes: what of its hull is cut off what moves, then what moves.
fn half(side: f64, [solid, glass]: [&Mesh; 2], level: Level) -> (Vec<f32>, Vec<Moved>) {
    let own = [0; 10].map(|_| Mesh::new(level));
    let on = |to: &Mesh| if side > 0.0 { to.elsewhere(|p| p, |n| n) } else { mirrored(to) };
    let [solid, glass] = [solid, glass].map(on);
    let [aft, fore, panel, lining, long, tongue, fore_side, skid, keel, flap] = own.each_ref().map(on);
    let making = Making {
        solid: &solid,
        glass: &glass,
        wing: [&aft, &fore],
        panel: &panel,
        lining: &lining,
        long: &long,
        tongue: &tongue,
        flap: &flap,
        before: &fore_side,
        skid: &skid,
        keel: &keel,
        level,
    };
    making.shell();
    making.wings();
    making.nose();
    making.under();
    // (Its hatch in the starboard one alone.)
    bay::bay(&solid, level, side < 0.0);
    let [aft, fore, panel, lining, long, tongue, fore_side, skid, keel, flap] = own.map(|m| m.data());
    let [panel, lining] = [panel, lining].map(|data| off_canopy(&data, side));
    let [cut, end] = [placed([shape::CUT, 0.0, 0.0])[0], placed([0.0, 0.0, PANEL_AFT])[2]];
    let out = |p: V3| side * p[0] - cut;
    let [lining, within] = cut::parted(&lining, out);
    // (As far out as the bay's wall alone, but by its fore end: before that it would hang in the open bay.)
    let beyond = |p: V3| {
        let [x, y, z] = shape::told(p);
        let back = bay::back_at(y);
        side * x - back - (shape::CUT - back) * bay::lowers(z)
    };
    let [_, within] = cut::parted(&within, beyond);
    let eaves = |p: V3| {
        let [x, _, z] = shape::told(p);
        z - (EAVES[0] - EAVES[1] * x.abs() - EAVES[2])
    };
    let [eaves, _] = cut::parted(&within, eaves);
    let of = |what: Moves, data: Vec<f32>| Moved { what, data };
    let mut moves = vec![of(Moves::Wing(side), aft), of(Moves::WingFore(side), fore), of(Moves::Skid(side), skid), of(Moves::Keel, keel)];
    // Cut along the brow's seam, and the plane that is in but for its arch: what is inboard of it stays.
    let seam = |p: V3| {
        let [x, y, z] = shape::told(p);
        side * x - shape::cut_at([z, y])
    };
    let [panel, stays] = cut::parted(&panel, seam);
    // (By the lip as far aft as the shell's own edge: nothing stands out before that.)
    let edge = |p: V3| p[2] - end + PANEL_LIP[1] * (side * p[0] - PANEL_LIP[0]).max(0.0);
    let [before, behind] = cut::parted(&long, edge);
    // (What of its belly goes with them: a sill of it stays by the bay's foot, that clears its rooms on its way.)
    let [more, inboard] = cut::parted(&before, |p| out(p) - SILL[0] * ((SILL[1] - p[2]) / SILL[2]).clamp(0.0, 1.0) - SILL[3] * ((SILL[1] - 2.0 - p[2]) / 2.6).clamp(0.0, 1.0));
    let [tongue, chin] = cut::parted(&tongue, out);
    moves.extend([of(Moves::Panel(side), [panel, lining, flap].concat()), of(Moves::Tongue(side), [tongue, fore_side, more].concat())]);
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
    let (lo, hi) = span(corners(&outside).chain(moved.iter().filter(|m| matches!(m.what, Moves::Wing(_) | Moves::WingFore(_) | Moves::Panel(_))).flat_map(|m| corners(&m.data))));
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
