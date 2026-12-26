//! What the rules are given for a patch of the planet's ground, worked out in 64 bits from its middle, so that they go from there in small numbers: where its
//! map lies under it, where its noises' cells begin, the volcanoes that reach it. A tile of trees is one (`trees`); so will be a piece of the land drawn.
pub mod around;
pub mod fires;
pub mod held;
pub mod read;
pub mod stand;
pub mod trees;

use core::sync::atomic::{AtomicBool, Ordering};

use base::num::{Pad, V2, V3 as Three, V4};
use base::sums::sin_cos;

use crate::given::{Frame, Lattices};
use crate::map::GlobeMap;
use crate::map::craters::CRATER_CELLS;
pub use crate::map::own::Carved;
use crate::map::own::{Own, SIZES};
use crate::map::place::{Placed, ridges_of};
use crate::map::rolling::mid_shift;
use crate::map::ways::{Turns, V3, cross, dot, long, unit};
use fires::Fire;
use read::{Exact, steps_from};

/// Each noise of what is seen of the ground: its size, m, in the order of `world/rules/made/look.wgsl`.
const LOOKS: [f64; 36] = [
    420.0, 150.0, 38.0, 15.0, 1.9, 6.3, 7.0, 13.0, 3.7, 4.3, 5.1, 11.0, 5.0, 60.0, 47.0, 900.0, 230.0, 190.0, 520.0, 190.0, 26000.0, 7300.0, 9.0, 3000.0, 800.0, 190.0, 26.0, 9.0,
    7.0, 11.0, 11.0, 11.0, 3.0, 3.0, 3.0, 700.0,
];
/// The turns the relief's first lattice takes, and the look's.
const RELIEF_TURN: usize = 3;
const LOOK_TURN: usize = 17;
const LATTICES: usize = SIZES.len() + CRATER_CELLS.len();
/// Its wide noises: its rolling land's four sizes, then how cut it is.
const WIDE: usize = 5;

/// A planet with its gate placed, as its ground is read: from the gate's directions (x right, y up, z towards who faces the gate) to the map's, by columns.
pub struct Globe {
    pub radius: f64,
    pub turn: [f64; 9],
    /// The sea over the gate's ground, m; how much a share of mountains raises its crests; how much colder a m up, °C.
    pub land: [f64; 3],
    pub fires: Vec<Fire>,
    fine: f64,
    /// Where in its relief's pattern its gate stands, m.
    gate: V3,
    mid: V3,
    relief: [[f64; 9]; LATTICES],
    looks: [[f64; 9]; LOOKS.len()],
    /// Whether it is drawn with the look from high up (the game's own: `Sky::from_high`; told by `Flown::look_from_high` at the start, before any
    /// tile is made, and as one goes to it): the rules worked out here (what stands, the ground one is on) go by it as the card's do, their near
    /// land as ragged as the far land's (world/rules/fromHigh.wgsl `nearWay_`). All else of it never changes.
    pub from_high: AtomicBool,
    /// The far land coloured by its levels (the sky's `tinted`, the same).
    pub tinted: AtomicBool,
}

impl Globe {
    pub fn new(map: &GlobeMap, turn: [f64; 9], sea: f64, carved: Carved) -> Globe {
        let (radius, turns) = (map.radius_km * 1000.0, Turns::default());
        let scaled = |i: usize, size: f64| turns.of(i).map(|v| v / size);
        Globe {
            radius,
            turn,
            land: [sea, ridges_of(map), map.land.lapse / 1000.0],
            fires: map.fires.iter().map(|v| Fire::on(v, radius, carved.at(), |d| off_map(&turn, d))).collect(),
            fine: Own::new(map.radius_km, carved).fine(),
            gate: carved.at(),
            mid: mid_shift(radius),
            relief: core::array::from_fn(|i| scaled(RELIEF_TURN + i, if i < SIZES.len() { SIZES[i] } else { CRATER_CELLS[i - SIZES.len()] })),
            looks: core::array::from_fn(|i| scaled(LOOK_TURN + i, LOOKS[i])),
            from_high: AtomicBool::new(true),
            tinted: AtomicBool::new(false),
        }
    }
    pub fn to_map(&self, d: V3) -> V3 {
        on_map(&self.turn, d)
    }
    /// The planet's axis, in its own frame.
    pub fn pole(&self) -> V3 {
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|v| self.to_map(v)[1])
    }
    pub fn from_map(&self, q: V3) -> V3 {
        off_map(&self.turn, q)
    }
    /// Where the relief is read under the way d.
    pub fn point(&self, d: V3) -> V3 {
        let (r, at) = (self.radius, self.gate);
        [r * d[0] + at[0], r * (d[1] - 1.0) + at[1], r * d[2] + at[2]]
    }
    /// What is molten round the way d, as lamps (`fires::molten_round`), and the way each is.
    pub fn molten_round(&self, d: V3, out: &mut Vec<fires::Molten>) {
        fires::molten_round(&self.fires, self.point(d), out);
        for l in out.iter_mut() {
            let from: V3 = core::array::from_fn(|k| l.at[k] - self.gate[k] + if k == 1 { self.radius } else { 0.0 });
            let n = crate::map::ways::long(from);
            l.at = from.map(|v| v / n);
        }
    }
    /// A frame of the rules worked out here told its look as the card's frames are (`u_globe`'s fourth, 2 more).
    pub fn look(&self, f: &mut Frame) {
        f.u_globe.w = if self.from_high.load(Ordering::Relaxed) { 2.0 + if self.tinted.load(Ordering::Relaxed) { 8.0 } else { 0.0 } } else { 0.0 };
    }
    /// What is the whole world's, whatever the patch.
    pub fn give(&self, f: &mut Frame) {
        let t = &self.turn;
        f.u_toMap = core::array::from_fn(|c| pad([t[3 * c], t[3 * c + 1], t[3 * c + 2]]));
        (f.u_land, f.u_sea, f.u_fine) = (three(self.land), self.land[0] as f32, self.fine as f32);
    }
    /// The land round a middle: `on`, on the cube, the gate's frame; `way`, the way there, the map's; `exact`, its map's places worked out here (none: in
    /// steps); `reach`, how far from it its points lie, m; `high`, a height near its own that its heights are told from, m, whole.
    pub fn land_from(&self, f: &mut Frame, l: &mut Lattices, at: Middle<'_>) {
        let n = long(at.on);
        let middle = at.on.map(|v| v / n);
        let q = self.point(middle);
        f.u_middle = three(at.on);
        self.lattices_at(q, l);
        let mut k = self.radius / 80_000.0;
        for i in 0..WIDE {
            let cut = self.radius / 350_000.0;
            let p = if i < WIDE - 1 { core::array::from_fn(|j| middle[j] * k + self.mid[j]) } else { middle.map(|v| v * cut + 4.4) };
            let (cell, within) = split(p);
            (f.u_wideCell[i], f.u_wideIn[i]) = (whole(cell), Pad { v: Three::from(within), pad: 0.0 });
            k *= 2.1;
        }
        let steps = steps_from(at.way, self.radius);
        (f.u_aside, f.u_warpAt) = (three(steps.aside), three(steps.warp_at));
        for j in 0..3 {
            (f.u_warpCell[j], f.u_warpIn[j]) = (whole(steps.warp_cell[j]), Pad { v: Three::from(steps.warp_in[j]), pad: 0.0 });
            (f.u_base[j], f.u_inBase[j]) = (whole(steps.base[j]), V4::new(steps.in_base[j][0], steps.in_base[j][1], 0.0, 0.0));
        }
        f.u_exact = V2::new(0, 0);
        if let Some(e) = at.exact {
            let axis = e.face >> 1;
            f.u_exact = V2::new(1, axis as i32);
            f.u_base[axis] = whole([e.face as i32, e.base[0], e.base[1]]);
            f.u_local = e.local.map(|v| V4::new(v[0], v[1], 0.0, 0.0));
            f.u_ring = e.ring.map(V4::from);
        }
        f.u_high = at.high.round() as f32;
        f.u_fireCount = fires::give(&self.fires, q, at.reach, &mut f.u_fires);
    }
    /// Where the relief's lattices begin for a point and those near it.
    pub fn lattices_at(&self, q: V3, l: &mut Lattices) {
        for (i, m) in self.relief.iter().enumerate() {
            let (cell, within) = split(times(m, q));
            (l.cell[i], l.within[i]) = (V4::new(cell[0], cell[1], cell[2], 0), V4::new(within[0], within[1], within[2], 0.0));
        }
        // (Its flat sheets: `rules/sheet.wgsl`.)
        let way: V3 = core::array::from_fn(|k| (q[k] - self.gate[k]) / self.radius + f64::from(u8::from(k == 1)));
        for k in 0..3 {
            let out = if way[k].abs() < 0.1 { 0.1f64.copysign(way[k]) } else { way[k] };
            let on = [way[(k + 1) % 3] / out, way[(k + 2) % 3] / out];
            let at = on.map(|t| self.radius * t.atan());
            let cell = at.map(|m| (m / SHEET).floor());
            l.sheet[k] = V4::new(cell[0] as i32, cell[1] as i32, 2 * k as i32 + i32::from(out < 0.0), 0);
            l.sheetIn[k] = V4::new((at[0] - SHEET * cell[0]) as f32, (at[1] - SHEET * cell[1]) as f32, on[0] as f32, on[1] as f32);
        }
    }
    /// The look's noises from the same middle, so that a step from there reads them.
    pub fn look_from(&self, f: &mut Frame, on: V3) {
        let (n, r) = (long(on), self.radius);
        let d = on.map(|v| v / n);
        let p = [r * d[0], r * (d[1] - 1.0), r * d[2]];
        for (i, m) in self.looks.iter().enumerate() {
            let (cell, within) = split(times(m, p));
            (f.u_lookCell[i], f.u_lookIn[i]) = (whole(cell), Pad { v: Three::from(within), pad: 0.0 });
        }
    }
}
/// How wide a cell of a flat sheet is, m (`rules/sheet.wgsl` `SHEET_`).
const SHEET: f64 = 1024.0;
/// A patch's middle, and what is known of its points.
pub struct Middle<'a> {
    pub on: V3,
    pub way: V3,
    pub exact: Option<&'a Exact>,
    pub reach: f64,
    pub high: f64,
}

/// From the gate's directions (x right, y up, z towards who faces it) to the map's, by columns: its up its place on the map; the view it faces, so far round
/// from the equator's way.
pub fn to_map(place: &Placed) -> [f64; 9] {
    turned(place.up, place.facing)
}
/// The same of a gate that stands there, facing so.
pub fn turned(up: V3, facing: f64) -> [f64; 9] {
    let pole = [0.0, if up[1] < 0.0 { -1.0 } else { 1.0 }, 0.0];
    // (Away from the pole behind the view, along the ground.)
    let by = dot(up, pole);
    let equator = unit(core::array::from_fn(|k| up[k] * by - pole[k]));
    let right = cross(equator, up);
    let (s, c) = sin_cos(facing);
    let ahead = unit(core::array::from_fn(|k| equator[k] * c + right[k] * s));
    let r = cross(ahead, up);
    [r[0], r[1], r[2], up[0], up[1], up[2], -ahead[0], -ahead[1], -ahead[2]]
}
/// The map's way for a way of the gate's land, and back.
pub fn on_map(turn: &[f64; 9], d: V3) -> V3 {
    core::array::from_fn(|r| turn[r] * d[0] + turn[3 + r] * d[1] + turn[6 + r] * d[2])
}
pub fn off_map(turn: &[f64; 9], q: V3) -> V3 {
    core::array::from_fn(|c| turn[3 * c] * q[0] + turn[3 * c + 1] * q[1] + turn[3 * c + 2] * q[2])
}
fn times(m: &[f64; 9], q: V3) -> V3 {
    core::array::from_fn(|r| m[3 * r] * q[0] + m[3 * r + 1] * q[1] + m[3 * r + 2] * q[2])
}
/// A place's whole cell, and where in it.
fn split(p: V3) -> ([i32; 3], [f32; 3]) {
    (p.map(|v| v.floor() as i32), p.map(|v| (v - v.floor()) as f32))
}
fn three(v: V3) -> Three<f32> {
    Three::from(v.map(|v| v as f32))
}
fn pad(v: V3) -> Pad {
    Pad { v: three(v), pad: 0.0 }
}
fn whole(v: [i32; 3]) -> Pad<i32> {
    Pad { v: Three::from(v), pad: 0.0 }
}
