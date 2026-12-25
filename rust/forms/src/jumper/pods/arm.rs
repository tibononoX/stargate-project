//! A drive pod's arm, after the show's own (its pod out, seen close from behind): level, low, in lengths one out of another. Out of the
//! well under the cabin's bench a broad casing, its inner end still in there when it is out; out of that a flare, as broad at its root, drawn in to the
//! knuckle's own section (the owner, 2026-12-25: "should go IN the casement and go wider at its base"); out of that the knuckle, a faceted block open
//! at its outer end; out of its mouth a flat plate, narrow by the knuckle, its
//! edges arched out to a frame along the panel, two rods along it, two white rams lying on it; in the frame's outer edge the two pinions the
//! panel's racks run on. Shut, the plate and its rams are in the knuckle, each length in the one before it, all in the well, the frame in the bay under the folded engine.
//! Each made shut, in the hull's own frame, its port side.
use super::places::REACH;
use super::{BAY_BACK, PIVOTS, SLIDE_Z, WELL};
use crate::jumper::bodies::{Paint, athwart, level, upright};
use crate::jumper::engine::{DARK, METAL, PALE, STEEL, WHITE};
use crate::jumper::laid::{Worn, every};
use crate::jumper::mesh::{Mesh, colour, cross, dot, mat, mul, sub, unit, with_holes};
use crate::jumper::relief::{Surface, inset};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How much of the way out each length goes: the casing, the flare, the knuckle, the plate with its frame.
pub const SLIDES: [f64; 4] = [0.28, 0.45, 0.72, 1.0];
/// The pinions: how far off the panel's inner face their axle runs, how far out of that their teeth meet the racks', how far out their teeth and
/// the gaps between these reach, how many; how far along the ship each one's middle is, how wide it is.
pub const AXLE: f64 = 0.073;
pub const PITCH: f64 = 0.05;
pub(super) const TEETH: usize = 10;
const TOOTH: P2 = [0.043, 0.0555];
pub const PINIONS_Z: P2 = [-1.63, -0.3];
pub const PINION_WIDE: f64 = 0.08;

/// The casing and the flare, shut: from where to where across; where the flare leaves its root's section and comes to its neck's.
pub const ROOT_X: P2 = [0.68, 1.11];
const DRAWN_IN: P2 = [0.74, 1.05];
/// The flare's section (along the ship from the arm's middle, up) at its root and at its neck. (Its root's aft side slopes as the bay's does.)
const ROOT: [P2; 6] = [[-0.525, 0.129], [0.92, 0.129], [0.92, 0.325], [0.86, 0.3745], [-0.74, 0.3745], [-0.8, 0.325]];
const NECK: [P2; 6] = [[-0.518, 0.129], [0.518, 0.129], [0.518, 0.29], [0.43, 0.3745], [-0.43, 0.3745], [-0.518, 0.29]];
/// Round a length, the one it slides out of: how far off its mouth is, and its outside (along the ship; less up and down, `FLAT` of it).
const ROUND: P2 = [0.005, 0.011];
const FLAT: P2 = [0.55, 0.65];
/// How high the plate is, its foot and its top.
const PLATE: P2 = [0.168, 0.203];
/// The knuckle: its two blocks' sections (along the ship from its middle, up) and the mouth in each; from where to where across.
const KNUCKLE: [P2; 6] = [[-0.5, 0.14], [0.5, 0.14], [0.5, 0.285], [0.42, 0.364], [-0.42, 0.364], [-0.5, 0.285]];
const KNUCKLE_IN: [P2; 4] = [[-0.462, 0.156], [0.462, 0.156], [0.462, 0.322], [-0.462, 0.322]];
const NOSE: [P2; 6] = [[-0.485, 0.14], [0.485, 0.14], [0.485, 0.25], [0.4, 0.328], [-0.4, 0.328], [-0.485, 0.25]];
const NOSE_IN: [P2; 6] = [[-0.455, 0.156], [0.455, 0.156], [0.455, 0.25], [0.39, 0.312], [-0.39, 0.312], [-0.455, 0.25]];
pub const KNUCKLE_X: [f64; 3] = [0.68, 0.99, 1.11];
/// The frame along the panel: from where to where across, and along the ship from the arm's middle; the openings in it.
pub const FRAME_X: P2 = [1.135, 1.455];
pub const FRAME_Z: P2 = [-0.64, 1.0];
const OPENINGS: [[f64; 4]; 3] = [[1.2, 1.375, -0.49, -0.2], [1.2, 1.385, 0.2, 0.56], [1.2, 1.375, 0.64, 0.92]];
/// The rams: how far either side of the arm's middle, how thick, from where to where across.
pub const RAMS: [f64; 4] = [0.145, 0.045, 0.7, 1.15];

fn hull(k: f64) -> V3 {
    mul(colour(mat::HULL), k)
}
fn boxed([x0, x1]: P2, [z0, z1]: P2) -> Vec<P2> {
    vec![[x0, SLIDE_Z + z0], [x1, SLIDE_Z + z0], [x1, SLIDE_Z + z1], [x0, SLIDE_Z + z1]]
}
/// A section so much larger all round.
fn larger(of: &[P2; 6], by: f64) -> [P2; 6] {
    of.map(|[z, y]| [z + by.copysign(z), if y > 0.2 { y + by * FLAT[1] } else { y - by * FLAT[0] }])
}
fn placed(of: &[P2]) -> Vec<P2> {
    of.iter().map(|[z, y]| [SLIDE_Z + z, *y]).collect()
}
/// A length's skin, through its sections one after another out from the hull, and its outer end's face round its mouth, dark within.
fn sleeve(mesh: &Mesh, rows: &[(f64, [P2; 6])], mouth: &[P2; 6], col: V3) {
    for w in rows.windows(2) {
        let ((xa, a), (xb, b)) = (w[0], w[1]);
        let at = |x: f64, [z, y]: P2| [x, y, SLIDE_Z + z];
        for i in 0..6 {
            let j = (i + 1) % 6;
            let quad = [at(xa, a[i]), at(xa, a[j]), at(xb, b[j]), at(xb, b[i])];
            let n = unit(cross(sub(quad[2], quad[0]), sub(quad[3], quad[1])));
            let out = [0.0, (a[i][1] + a[j][1]) / 2.0 - 0.25, (a[i][0] + a[j][0]) / 2.0];
            let n = if dot(n, out) > 0.0 { n } else { mul(n, -1.0) };
            let lit = mul(col, if n[1] < -0.5 { 0.7 } else { 0.86 + 0.14 * n[1].max(0.0) });
            for half in [[0, 1, 2], [0, 2, 3]] {
                mesh.flat(&half.map(|k| quad[k]), n, lit, mat::HULL);
            }
        }
    }
    let (Some((from, _)), Some((end, last))) = (rows.first(), rows.last()) else { return };
    let mouth = placed(mouth);
    mesh.laid(&upright(*end), &with_holes(&placed(last), std::slice::from_ref(&mouth)), 0.0, mul(col, 1.05), mat::HULL, false, None);
    mesh.wall(&upright(0.0), &mouth, [from.max(end - 0.12), *end], mul(col, 0.35), mat::HULL, true, &every);
}
/// Its top's outline between its sections, from above.
fn top_of(rows: &[(f64, [P2; 6])]) -> Vec<P2> {
    rows.iter().map(|(x, r)| [*x, SLIDE_Z + r[4][0]]).chain(rows.iter().rev().map(|(x, r)| [*x, SLIDE_Z + r[3][0]])).collect()
}
/// The casing: broad, its inner end in the well when it is out.
pub fn casing(mesh: &Mesh) {
    let [from, to] = ROOT_X;
    let (outside, col) = (larger(&ROOT, ROUND[1]), hull(0.95));
    let rows = [(from, outside), (to, outside)];
    sleeve(mesh, &rows, &larger(&ROOT, ROUND[0]), col);
    mesh.worn(&level(outside[3][1]), &top_of(&rows), 0.0, col, Worn::default());
}
/// The flare: as broad at its root as what it slides out of, its neck round the knuckle; a panel's seam on its top, a pale line round its neck.
pub fn flare(mesh: &Mesh) {
    let ([from, to], [x0, x1]) = (ROOT_X, DRAWN_IN);
    let (rows, col) = ([(from, ROOT), (x0, ROOT), (x1, NECK), (to, NECK)], hull(1.05));
    sleeve(mesh, &rows, &larger(&KNUCKLE, ROUND[0]), col);
    let (top, outline) = (level(ROOT[3][1]), top_of(&rows));
    mesh.worn(&top, &outline, 0.0, col, Worn::default());
    if mesh.level > 1 {
        return;
    }
    let seam = inset(&outline, 0.05);
    mesh.groove(&top, &[&seam[..], &seam[..1]].concat(), 0.01, -0.0015, None);
    mesh.laid(&top, &[[x1 + 0.012, SLIDE_Z - 0.43], [x1 + 0.022, SLIDE_Z - 0.43], [x1 + 0.022, SLIDE_Z + 0.43], [x1 + 0.012, SLIDE_Z + 0.43]], 0.0018, WHITE, METAL, false, None);
}
/// The knuckle: its body, its nose lower and narrower, their mouth dark; a pale band round it, a groove across its top.
pub fn knuckle(mesh: &Mesh) {
    let along = placed;
    let [back, step, nose] = KNUCKLE_X;
    let paint = Paint { mat: mat::HULL, col: hull(1.12), inside: hull(0.3) };
    mesh.body(&upright(0.0), &along(&KNUCKLE), &[along(&KNUCKLE_IN)], [back, step], paint);
    mesh.body(&upright(0.0), &along(&NOSE), &[along(&NOSE_IN)], [step, nose], Paint { col: hull(1.2), ..paint });
    mesh.laid(&upright(back + 0.012), &along(&KNUCKLE_IN), 0.0, hull(0.15), mat::GAP, false, None);
    if mesh.level > 1 {
        return;
    }
    let band: Vec<P2> = along(&KNUCKLE.map(|[z, y]| [z * 1.005, if y > 0.2 { y + 0.0025 } else { y }]));
    mesh.body(&upright(0.0), &band, &[along(&KNUCKLE_IN)], [0.815, 0.827], Paint::of(METAL, WHITE));
    mesh.laid(&level(KNUCKLE[3][1] + 0.0015), &boxed([back + 0.02, step], [0.17, 0.185]), 0.0, colour(mat::GAP), mat::GAP, false, None);
    // (On its nose's two shoulders a small raised block.)
    for z in [-0.3, 0.2] {
        mesh.body(&level(NOSE[3][1]), &boxed([step + 0.02, nose - 0.025], [z, z + 0.1]), &[], [-0.004, 0.008], Paint::of(mat::HULL, hull(1.05)));
    }
}

/// The plate's outline and its frame's, in one, round from the plate's inner end: its aft edge arched, its fore one a web straight to the frame;
/// notches in the frame's outer edge for the pinions and for the foot of the bar between these.
fn plate_outline() -> Vec<P2> {
    let ([fx, out], [aft, fore]) = (FRAME_X, FRAME_Z);
    let mut all =
        vec![[0.695, -0.25], [0.8, -0.25], [0.88, -0.262], [0.95, -0.29], [1.01, -0.33], [1.06, -0.375], [1.1, -0.42], [1.125, -0.47], [fx, -0.53], [fx, aft], [out, aft]];
    let pinion = PINION_WIDE / 2.0 + 0.012;
    for (z, w) in [(PINIONS_Z[0], pinion), (PIVOTS[1], 0.06), (PINIONS_Z[1], pinion)] {
        let at = z - SLIDE_Z;
        all.extend([[out, at - w], [out - 0.06, at - w], [out - 0.06, at + w], [out, at + w]]);
    }
    all.extend([[out, fore], [fx, fore], [fx, 0.47], [1.1, 0.43], [0.82, 0.25], [0.695, 0.25]]);
    all.into_iter().map(|[x, z]| [x, SLIDE_Z + z]).collect()
}
/// The arm's last length: the plate and its frame, the frame's raised border, two rods along it, its rams, the pinions' lugs.
pub fn plate(mesh: &Mesh) {
    let (outline, [_, top]) = (plate_outline(), PLATE);
    let openings: Vec<Vec<P2>> = OPENINGS.iter().map(|&[x0, x1, z0, z1]| boxed([x0, x1], [z0, z1])).collect();
    let paint = Paint::of(mat::HULL, hull(1.1));
    mesh.body(&level(0.0), &outline, &openings, PLATE, paint);
    if mesh.level > 2 {
        return;
    }
    let raised = |x: P2, z: P2| mesh.body(&level(top), &boxed(x, z), &[], [-0.004, 0.02], Paint::of(mat::HULL, hull(1.22)));
    let ([fx, out], [aft, fore]) = (FRAME_X, FRAME_Z);
    raised([fx + 0.012, fx + 0.045], [aft + 0.02, -0.26]);
    raised([fx + 0.012, fx + 0.045], [0.26, fore - 0.02]);
    raised([out - 0.05, out - 0.012], [PIVOTS[1] - SLIDE_Z + 0.075, PINIONS_Z[1] - SLIDE_Z - 0.09]);
    for z in [aft + 0.02, -0.17, 0.12, 0.58, fore - 0.055] {
        raised([fx + 0.05, out - 0.065], [z, z + 0.035]);
    }
    for z in [-0.045, 0.045] {
        mesh.rod([0.7, top + 0.005, SLIDE_Z + z], [out - 0.055, top + 0.005, SLIDE_Z + z], 0.009, mul(PALE, 0.8), METAL);
    }
    rams(mesh, top);
    for z in PINIONS_Z {
        for way in [-1.0, 1.0] {
            let at = z + way * (PINION_WIDE / 2.0 + 0.017);
            let ear = [[out - 0.075, 0.172], [out - 0.01, 0.166], [out + 0.03, 0.18], [out + 0.03, 0.212], [out - 0.005, 0.228], [out - 0.075, 0.22]];
            mesh.body(&athwart(at), &ear, &[], [-0.011, 0.011], Paint::of(METAL, mul(STEEL, 0.8)));
        }
    }
}
/// The white rams lying on the plate: a round-ended length, a dark neck, a thin disc, a neck, a round-ended length; a dark saddle under each.
fn rams(mesh: &Mesh, top: f64) {
    let [apart, r, from, to] = RAMS;
    let (long, y) = (to - from, top + r + 0.004);
    let end = 0.145;
    let cap = |k: f64| [r * (1.0 - cos(k * PI / 2.0)) * 0.85, r * sin(k * PI / 2.0)];
    let near: Vec<P2> = [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|k| cap(*k)).chain([[end - 0.008, r], [end, r - 0.008], [end, 0.0]]).collect();
    for way in [-1.0, 1.0] {
        let z = SLIDE_Z + way * apart;
        mesh.turned([from, y, z], [1.0, 0.0, 0.0], &near, 14, (WHITE, METAL));
        mesh.turned([to, y, z], [-1.0, 0.0, 0.0], &near, 14, (WHITE, METAL));
        mesh.rod([from + end - 0.005, y, z], [to - end + 0.005, y, z], r * 0.68, mul(DARK, 1.2), METAL);
        mesh.turned(
            [from + long / 2.0 - 0.014, y, z],
            [1.0, 0.0, 0.0],
            &[[0.0, 0.0], [0.0, r - 0.004], [0.004, r], [0.024, r], [0.028, r - 0.004], [0.028, 0.0]],
            14,
            (WHITE, METAL),
        );
        for x in [from + end + 0.03, to - end - 0.06] {
            mesh.block([x, top - 0.002, z - 0.024], [x + 0.03, y, z + 0.024], mul(DARK, 1.6), METAL);
        }
    }
}

/// A pinion's outline, round its axle, a gap between two teeth facing the racks.
fn toothed(faces: f64) -> Vec<P2> {
    let step = 2.0 * PI / TEETH as f64;
    let at = |turn: f64, r: f64| [r * cos(turn), r * sin(turn)];
    let from = faces / step + 0.5;
    (0..TEETH).flat_map(|k| [(-0.3, TOOTH[0]), (-0.12, TOOTH[1]), (0.12, TOOTH[1]), (0.3, TOOTH[0])].map(|(t, r)| at((from + k as f64 + t) * step, r))).collect()
}
/// The two pinions, each on a stub of axle between its lugs. `axle`: where that is, shut (across, up); `faces`: which way the racks
/// are from it (radians).
pub fn pinions(mesh: &Mesh, axle: P2, faces: f64) {
    let col = mul(STEEL, 1.05);
    for z in PINIONS_Z {
        let on = Surface::new(move |x, y, h| [axle[0] + x, axle[1] + y, z + h], |_, _| [0.0, 0.0, 1.0], Vec::new());
        mesh.body(&on, &toothed(faces), &[], [-PINION_WIDE / 2.0, PINION_WIDE / 2.0], Paint::of(METAL, col));
        let reach = PINION_WIDE / 2.0 + 0.034;
        mesh.rod([axle[0], axle[1], z - reach], [axle[0], axle[1], z + reach], 0.015, WHITE, METAL);
    }
}

/// Shut, the casing is in the well under the bench, and out its inner end still is.
pub fn fits_in_well() -> bool {
    let all = larger(&ROOT, ROUND[1]);
    let within = |[z, y]: P2| {
        let aft = WELL.foot + (WELL.aft - WELL.foot) * ((y - WELL.low) / (WELL.knee - WELL.low)).min(1.0);
        y > WELL.low && y < WELL.high && SLIDE_Z + z < WELL.fore && SLIDE_Z + z > aft
    };
    ROOT_X[0] > WELL.back && ROOT_X[0] + SLIDES[0] * REACH < BAY_BACK && all.into_iter().all(within)
}
