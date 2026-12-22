//! A drive pod's arm, after the show's own (its pod out, seen close from behind): level, low, in lengths one out of another. A thin tray out of the
//! well under the cabin's bench; on it the knuckle, a faceted block open at its outer end; out of its mouth a flat plate, narrow by the knuckle, its
//! edges arched out to a frame along the panel, two rods along it, two white rams lying on it; in the frame's outer edge the two pinions the
//! panel's racks run on. Shut, the plate and its rams are in the knuckle, the knuckle in the well, the frame in the bay under the folded engine.
//! Each made shut, in the hull's own frame, its port side.
use super::{PIVOTS, SLIDE_Z, WELL};
use crate::jumper::bodies::{Paint, athwart, level, upright};
use crate::jumper::engine::{DARK, METAL, PALE, STEEL, WHITE};
use crate::jumper::mesh::{Mesh, colour, mat, mul};
use crate::jumper::relief::Surface;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How much of the way out each length goes: the tray, the knuckle, the plate with its frame.
pub const SLIDES: [f64; 3] = [0.36, 0.72, 1.0];
/// The pinions: how far off the panel's inner face their axle runs, how far out of that their teeth meet the racks', how far out their teeth and
/// the gaps between these reach, how many; how far along the ship each one's middle is, how wide it is.
pub const AXLE: f64 = 0.073;
pub const PITCH: f64 = 0.05;
pub(super) const TEETH: usize = 10;
const TOOTH: P2 = [0.043, 0.0555];
pub const PINIONS_Z: P2 = [-1.63, -0.3];
pub const PINION_WIDE: f64 = 0.08;

/// How high each length is (its foot, its top); the tray's half width and how far out from the hull's middle it reaches, shut.
const TRAY: P2 = [0.122, 0.136];
pub const TRAY_WIDE: f64 = 0.505;
pub const TRAY_X: P2 = [0.68, 1.46];
const PLATE: P2 = [0.168, 0.203];
/// The knuckle: its two blocks' sections (along the ship from its middle, up) and the mouth in each; from where to where across.
const KNUCKLE: [P2; 6] = [[-0.5, 0.14], [0.5, 0.14], [0.5, 0.29], [0.42, 0.378], [-0.42, 0.378], [-0.5, 0.29]];
const KNUCKLE_IN: [P2; 4] = [[-0.462, 0.156], [0.462, 0.156], [0.462, 0.322], [-0.462, 0.322]];
const NOSE: [P2; 6] = [[-0.485, 0.14], [0.485, 0.14], [0.485, 0.25], [0.4, 0.335], [-0.4, 0.335], [-0.485, 0.25]];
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
/// The tray: flat, a lip along each side, a notch in its outer end.
pub fn tray(mesh: &Mesh) {
    let (w, [x0, x1]) = (TRAY_WIDE, TRAY_X);
    let outline = [[x0, -w], [x1 - 0.1, -w], [x1, 0.1 - w], [x1, -0.17], [x1 - 0.06, -0.11], [x1 - 0.06, 0.11], [x1, 0.17], [x1, w - 0.1], [x1 - 0.1, w], [x0, w]];
    mesh.body(&level(0.0), &outline.map(|[x, z]| [x, SLIDE_Z + z]), &[], TRAY, Paint::of(mat::HULL, hull(0.95)));
}
/// The knuckle: its body, its nose lower and narrower, their mouth dark; a pale band round it, a groove across its top.
pub fn knuckle(mesh: &Mesh) {
    let along = |of: &[P2]| of.iter().map(|[z, y]| [SLIDE_Z + z, *y]).collect::<Vec<P2>>();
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

/// The well under the bench the arm slides out of: how far in it is lit.
pub fn fits_in_well() -> bool {
    let (w, [x0, _], [y0, _]) = (SLIDE_Z + TRAY_WIDE, TRAY_X, TRAY);
    let high = KNUCKLE.iter().fold(0.0, |m: f64, p| m.max(p[1]));
    x0 > WELL.back && y0 > WELL.low && high < WELL.high && w < WELL.fore && SLIDE_Z - TRAY_WIDE > WELL.aft
}
