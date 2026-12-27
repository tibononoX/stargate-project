//! Under its floor (today's `ships/jumper.ts` `belly`): the nose's underside, from the face's and the cheeks' feet back to where the sides' lower
//! part slopes down from it; the tray between the sides' feet, down to its flat bottom; the relief in that: a frame round a dark field sunk up into
//! it, a spine down its middle, panels, fins, cylinders, what stands on the spine. Across (m, its port side +) and along from where its two floor
//! plates meet (m: forward on the fore plate, back on the aft one).
use super::super::laid::{Worn, every};
use super::super::mesh::{Mesh, colour, mat, mul, unit, with_hole, with_holes};
use super::super::relief::Surface;
use super::super::shape::{CHIN, MEET, Round, SKIRT, TRAY};
use super::super::{P2, V3};
use super::drawn::{AFT_BLOCK, AFT_BOTTLE, AFT_BOTTLE_HOLE, AFT_DISCS, AFT_SPINE, AFT_SPINE_END, FORE_BOTTLE, FORE_BOTTLE_HOLES, FORE_BOX, FORE_SPINE};
use super::measures::{CHEEK_TIP, Hull, NoseZone, TIP};
use crate::jumper::trig::{cos, sin};
use std::f64::consts::PI;

/// The field: its half width, how far fore and aft of where the plates meet, how deep up into the tray; how deep the spine lies.
struct Belly {
    half: f64,
    fore: f64,
    aft: f64,
    deep: f64,
    spine: f64,
}
const BELLY: Belly = Belly { half: 1.0075, fore: 3.185, aft: 2.365, deep: 0.13, spine: 0.04 };
const METAL: V3 = [0.36, 0.37, 0.355];
fn fore_panels() -> [Vec<P2>; 2] {
    [vec![[0.2, 3.12], [0.97, 3.12], [0.94, 2.62], [0.62, 2.35], [0.2, 2.42]], vec![[0.47, 1.83], [0.47, 1.2], [0.74, 0.95], [0.97, 0.95], [0.97, 2.12], [0.8, 2.12]]]
}
const FORE_PANEL_UP: f64 = 0.1;
/// The fins: from so far along to so far (aft under 0), so many, reaching out from the spine to here: no further than the second panel where that is.
struct Fins {
    from: f64,
    to: f64,
    n: usize,
    reach: f64,
    short: f64,
    until: f64,
    up: f64,
}
const FINS: Fins = Fins { from: 1.75, to: -0.27, n: 11, reach: 0.7, short: 0.45, until: 1.15, up: 0.075 };
/// A ringed disc on the spine: where, how big, its ring from so far to so far.
const FORE_DISC: (P2, f64, [f64; 2]) = ([0.0, 1.7475], 0.1635, [0.195, 0.2225]);
/// The cylinders either side of the spine aft: how far out, how thick, their lengths.
const CYLINDERS: (f64, f64, [[f64; 2]; 3]) = (0.47, 0.062, [[0.4, 0.86], [0.96, 1.3], [1.4, 1.95]]);
const DOWN: V3 = [0.0, -1.0, 0.0];

fn level(y: f64) -> Surface<'static> {
    Surface::new(move |x, z, h| [x, y - h, z], |_, _| DOWN, Vec::new())
}
fn mirror(pts: &[P2]) -> Vec<P2> {
    pts.iter().map(|&[x, v]| [-x, v]).collect()
}

/// Under its floor. `flank`: the side's corners, from its foot up.
pub fn belly(solid: &Mesh, hull: &Hull, flank: &[Round]) {
    let (s, e, col) = (&hull.s, hull.e, colour(mat::HULL));
    let meet = e.rear_at(0.0) + MEET;
    let (zf, zs, chin) = (hull.nose_end(0.0, NoseZone::Face), hull.skirt_end(0.0), hull.chin_at());
    // Between the cheeks, under the face's foot, the chin, set back; either side of it the cheeks' underside runs on, down to the sides' foot.
    let low: Vec<P2> = flank.iter().filter(|c| c.p[1] <= 0.0).map(|c| c.p).collect();
    solid.flat(&[[-CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, chin], [CHEEK_TIP, -SKIRT, chin], [-CHEEK_TIP, -SKIRT, chin]], [0.0, 0.0, 1.0], mul(col, 0.7), mat::HULL);
    let lip = hull.nose_end(TIP, NoseZone::Face);
    solid.flat(&[[-CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, chin], [CHEEK_TIP, TIP, lip], [-CHEEK_TIP, TIP, lip]], DOWN, mul(col, 0.5), mat::HULL);
    for side in [1.0, -1.0] {
        solid.laid(&level(0.0), &[[side * CHEEK_TIP, zs], [side * s.keel, zs], [side * s.keel, zf], [side * CHEEK_TIP, zf]], 0.0, mul(col, 0.9), mat::HULL, false, None);
        let across: Vec<V3> = low.iter().chain(&[[CHEEK_TIP, 0.0], [CHEEK_TIP, -SKIRT]]).map(|&[x, y]| [side * x, y, hull.skirt_end(y)]).collect();
        solid.flat(&across, unit([0.0, CHIN.foot - CHIN.top, SKIRT]), mul(col, 0.95), mat::HULL);
        solid.flat(&[[side * CHEEK_TIP, 0.0, zs], [side * CHEEK_TIP, -SKIRT, chin], [side * CHEEK_TIP, 0.0, chin]], [-side, 0.0, 0.0], mul(col, 0.8), mat::HULL);
    }
    // The sides' underside, flat, in to the tray.
    let d = TRAY.deep;
    let tray = |y: f64| meet + TRAY.fore + TRAY.slope * (y + d);
    let [x0, y0] = low[0];
    let (za, zb) = (e.rear_at(y0), hull.skirt_end(y0));
    for side in [1.0, -1.0] {
        solid.flat(&[[side * x0, y0, za], [side * x0, y0, zb], [side * TRAY.top, y0, tray(y0)], [side * TRAY.top, y0, za]], DOWN, mul(col, 0.8), mat::HULL);
    }
    solid.flat(&[[-x0, y0, zb], [x0, y0, zb], [TRAY.top, y0, tray(y0)], [-TRAY.top, y0, tray(y0)]], DOWN, mul(col, 0.8), mat::HULL);
    // The tray: its sides, its fore end (its rear is the rear's), its flat bottom.
    for side in [1.0, -1.0] {
        let n = unit([side * (y0 + d), TRAY.half - TRAY.top, 0.0]);
        solid.flat(&[[side * TRAY.top, y0, za], [side * TRAY.top, y0, tray(y0)], [side * TRAY.half, -d, tray(-d)], [side * TRAY.half, -d, e.rear_at(-d)]], n, col, mat::HULL);
    }
    solid.flat(&[[-TRAY.top, y0, tray(y0)], [TRAY.top, y0, tray(y0)], [TRAY.half, -d, tray(-d)], [-TRAY.half, -d, tray(-d)]], unit([0.0, -TRAY.slope, 1.0]), col, mat::HULL);
    let floor = level(-d);
    let (zr, zt) = (e.rear_at(-d), tray(-d));
    let outline = [[-TRAY.half, zr], [TRAY.half, zr], [TRAY.half, zt], [-TRAY.half, zt]];
    let field = [[-BELLY.half, meet - BELLY.aft], [BELLY.half, meet - BELLY.aft], [BELLY.half, meet + BELLY.fore], [-BELLY.half, meet + BELLY.fore]];
    solid.laid(&floor, &with_hole(&outline, &field), 0.0, col, mat::HULL, false, None);
    solid.wall(&floor, &field, [-BELLY.deep, 0.0], mul(colour(mat::BELLY), 0.9), mat::BELLY, true, &every);
    solid.laid(&floor, &field, -BELLY.deep, colour(mat::BELLY), mat::BELLY, false, None);
    solid.worn(&floor, &field, 0.0, col, Worn { hole: true, ..Worn::default() });
    relief(solid, &floor, meet);
    on_spine_all(solid, &floor, meet);
    // The cylinders either side of the spine aft, on one rod each.
    let (cx, r, runs) = CYLINDERS;
    for side in [-1.0, 1.0] {
        let (x, y) = (side * cx, BELLY.deep - r - d);
        let rod = |a: f64, b: f64, r: f64, col: V3| solid.rod([x, y, meet - b], [x, y, meet - a], r, col, mat::BELLY);
        for [a, b] in runs {
            rod(a, b, r, mul(METAL, 1.2));
        }
        rod(runs[0][0] - 0.05, runs[2][1] + 0.05, r * 0.65, mul(METAL, 0.6));
    }
}
/// Each plate's outlines to the floor's own: forward from where they meet on the fore plate, back on the aft one.
fn fore(pts: &[P2], meet: f64) -> Vec<P2> {
    pts.iter().map(|&[x, v]| [x, meet + v]).collect()
}
fn aft(pts: &[P2], meet: f64) -> Vec<P2> {
    pts.iter().map(|&[x, v]| [x, meet - v]).collect()
}
/// In the field: the spine, and either side alike the panels of the hull's own paint, a block, the fins across the channel.
fn relief(solid: &Mesh, floor: &Surface, meet: f64) {
    let col = colour(mat::HULL);
    let raise = |poly: &[P2], up: f64, col: V3| solid.slab(floor, poly, -BELLY.deep, -BELLY.deep + up, col, mat::BELLY, None);
    raise(&fore(FORE_SPINE, meet), BELLY.deep - BELLY.spine, METAL);
    raise(&aft(AFT_SPINE, meet), BELLY.deep - BELLY.spine, METAL);
    raise(&aft(AFT_SPINE_END, meet), BELLY.deep - 0.104, METAL);
    for flip in [false, true] {
        let m = |p: &[P2]| if flip { mirror(p) } else { p.to_vec() };
        for panel in fore_panels() {
            solid.slab(floor, &fore(&m(&panel), meet), -BELLY.deep, -BELLY.deep + FORE_PANEL_UP, mul(col, 1.4), mat::HULL, None);
        }
        solid.slab(floor, &aft(&m(AFT_BLOCK), meet), -BELLY.deep, -BELLY.spine, mul(col, 1.4), mat::HULL, None);
        for k in 0..FINS.n {
            let v = FINS.from + ((FINS.to - FINS.from) * k as f64) / (FINS.n - 1) as f64;
            let reach = if v > FINS.until { FINS.short } else { FINS.reach };
            raise(&fore(&m(&[[0.3175, v - 0.03], [0.3175, v + 0.03], [reach, v + 0.005], [reach, v - 0.005]]), meet), FINS.up, mul(METAL, 1.15));
        }
    }
}
/// On the spine, standing to the frame's level: the block, the ringed disc, the two discs, the bottles with their pockets.
fn on_spine_all(solid: &Mesh, floor: &Surface, meet: f64) {
    let on_spine = |poly: &[P2], holes: &[Vec<P2>]| {
        solid.laid(floor, &with_holes(poly, holes), 0.0, mul(METAL, 1.3), mat::BELLY, false, None);
        solid.wall(floor, poly, [-BELLY.spine, 0.0], mul(METAL, 0.7), mat::BELLY, false, &every);
        for h in holes {
            solid.wall(floor, h, [-BELLY.spine, 0.0], mul(METAL, 0.7), mat::BELLY, true, &every);
        }
    };
    let on_spine = |poly: &[P2], holes: &[Vec<P2>]| solid.rounded(20.0, || on_spine(poly, holes));
    let circle = |[cx, cz]: P2, r: f64| -> Vec<P2> { (0..24).map(|k| [cx + r * cos((2.0 * PI * f64::from(k)) / 24.0), cz + r * sin((2.0 * PI * f64::from(k)) / 24.0)]).collect() };
    on_spine(&fore(FORE_BOX, meet), &[]);
    on_spine(&fore(FORE_BOTTLE, meet), &FORE_BOTTLE_HOLES.iter().map(|h| fore(h, meet)).collect::<Vec<_>>());
    on_spine(&aft(AFT_BOTTLE, meet), &[aft(AFT_BOTTLE_HOLE, meet)]);
    let (at, r, ring) = FORE_DISC;
    let disc_at = fore(&[at], meet)[0];
    on_spine(&circle(disc_at, r), &[]);
    on_spine(&circle(disc_at, ring[1]), &[circle(disc_at, ring[0])]);
    for d in aft(AFT_DISCS, meet) {
        on_spine(&circle(d, 0.1), &[]);
    }
}
