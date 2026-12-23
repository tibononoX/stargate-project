//! Its sides' and roof's plates (today's `ships/jumper.ts` `SIDE_PLATES`), the same on both sides: each standing at its own level on a base sunk
//! under the hull's surface, wide channels between them where the base shows. Along them from the hull's rear end at the roof (m) and round them
//! from the floor's middle (m); they run on past the hull's ends and its foot, to be cut to it. With them the faces that stand out of two of them
//! and the recess cut in one.
use super::super::P2;
use super::super::pods::{CORNER, FOOT};
use super::super::weapons::{seam_at, weapon_panel};

/// How deep the plates along the roof's shoulder lie, the deepest of all.
pub const SHOULDER: f64 = -0.045;
/// A plate: how far off the hull's surface, its outline, the holes in it; `seam`: its edges come against another's, its paint not rubbed there.
#[derive(Clone, Debug, PartialEq)]
pub struct SidePlate {
    pub level: f64,
    pub poly: Vec<P2>,
    pub holes: Vec<Vec<P2>>,
    pub seam: bool,
}
/// On the aft plate, over the pod: along its foot a long recess, so deep; over that a face like a flag standing out of it.
pub const AFT_RECESS: [P2; 6] = [[0.848, 3.48], [1.134, 3.24], [3.34, 3.24], [3.34, 3.36], [2.84, 3.36], [2.683, 3.48]];
pub const AFT_RECESS_DEEP: f64 = -0.1;
/// That plate's head, where it slants down to run on lower, fore of the flag.
pub const AFT_SLANT: [P2; 2] = [[1.31, 4.36], [2.075, 3.92]];
pub const AFT_FLAG: [P2; 6] = [[1.205, 3.998], [0.8316, 3.998], [1.112, 3.7885], [0.608, 3.7885], [0.732, 3.654], [1.803, 3.654]];
/// On the fore plate by the nose, the slants that lean as the face there does: how far aft one goes for each metre up.
const NOSE_LEAN: f64 = 0.235 / 0.24;
pub const NOSE_CHANNEL: [P2; 2] = [[5.995, 2.73], [6.45, 2.44]];
const CHANNEL_LEAN: f64 = (NOSE_CHANNEL[1][0] - NOSE_CHANNEL[0][0]) / (NOSE_CHANNEL[0][1] - NOSE_CHANNEL[1][1]);
/// The foot of the face's step down aft; how far along that line is so high.
const TRIM: P2 = [6.00917, 2.24];
const fn trim_at(r: f64) -> P2 {
    [TRIM[0] + (TRIM[1] - r) * NOSE_LEAN, r]
}
/// The end of the slot low down, on that line; the step where the upper plate's foot comes down to the nose.
pub const NOSE_SLOT_END: [P2; 2] = [trim_at(1.9), trim_at(1.84)];
pub const NOSE_STEP: [P2; 2] = [[7.425 + 0.1 * NOSE_LEAN, 2.44], [7.425, 2.54]];
/// Along the top of the face's aft part a strip of what was trimmed, put back: how high its foot is, where the middle of its end is.
const STRIP: [f64; 2] = [2.11, 5.3767];
const DROP_LEAN: f64 = (6.04083 - TRIM[0]) / (2.33 - TRIM[1]);
const fn strip_end(r: f64) -> P2 {
    [STRIP[1] + (r - (TRIM[1] + STRIP[0]) / 2.0) * DROP_LEAN, r]
}
/// On the fore plate beside the pod's panel a face that stands out of it, flat on it.
pub const FORE_FACE: [P2; 10] = [
    [7.64, 1.97],
    [7.405, 2.21],
    [6.33375 + 0.12 * CHANNEL_LEAN, 2.21],
    [6.33375, 2.33],
    [6.04083, 2.33],
    TRIM,
    strip_end(TRIM[1]),
    strip_end(STRIP[0]),
    trim_at(STRIP[0]),
    trim_at(1.97),
];
/// That face cut along the weapon bay's front edge (`seam_at`): what lies fore of it stays on the plate, what lies aft of it goes out with the
/// bay's panel.
fn cut_by(poly: &[P2], keep_fore: bool) -> Vec<P2> {
    let side = |[u, r]: P2| (u - seam_at(r)) * if keep_fore { 1.0 } else { -1.0 };
    let mut out = Vec::new();
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if sa * sb < 0.0 {
            let t = sa / (sa - sb);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}
pub fn face_kept() -> Vec<P2> {
    cut_by(&FORE_FACE, true)
}
pub fn face_out() -> Vec<P2> {
    cut_by(&FORE_FACE, false)
}

fn plain(level: f64, poly: &[P2]) -> SidePlate {
    SidePlate { level, poly: poly.to_vec(), holes: Vec::new(), seam: false }
}
/// The roof: a tongue from the rear, a long recess along it, and the roof over the nose round its end; the plates under it down to its shoulder.
fn roof() -> Vec<SidePlate> {
    vec![
        plain(
            0.0,
            &[
                [-0.2, 5.45],
                [4.44, 5.45],
                [4.42, 5.4],
                [4.25, 4.95],
                [3.94, 4.95],
                [3.975, 5.02],
                [3.965, 5.13],
                [3.575, 5.13],
                [3.575, 5.07],
                [1.455, 5.07],
                [1.455, 4.99],
                [0.955, 4.99],
                [0.955, 5.07],
                [0.375, 5.07],
                [0.375, 4.95],
                [-0.2, 4.95],
            ],
        ),
        // (Over the hood, where the roof is only so thick, that recess is not so deep.)
        plain(-0.05, &[[0.375, 5.07], [0.68, 5.07], [0.68, 4.93], [0.375, 4.93]]),
        // (At its fore end two small blocks, one a step over from the other.)
        plain(-0.06, &[[3.62, 5.03], [3.76, 5.03], [3.76, 5.095], [3.62, 5.095]]),
        plain(-0.06, &[[3.76, 4.965], [3.9, 4.965], [3.9, 5.03], [3.76, 5.03]]),
        plain(0.0, &[[4.53, 5.45], [9.9, 5.45], [9.9, 4.95], [4.34, 4.95], [4.51, 5.4]]),
        plain(-0.02, &[[-0.2, 4.95], [0.375, 4.95], [0.375, 4.93], [3.9, 4.93], [3.94, 4.95], [4.25, 4.95], [4.185, 4.75], [2.55, 4.75], [3.11, 4.47], [-0.2, 4.47]]),
        plain(-0.02, &[[2.97, 4.65], [4.245, 4.65], [4.34, 4.95], [9.9, 4.95], [9.9, 4.405], [5.605, 4.405], [5.565, 4.47], [3.255, 4.47]]),
        // Between the two long channels, aft and fore of the slanting one that joins them.
        plain(SHOULDER, &[[1.47, 4.36], [4.965, 4.36], [4.79, 4.06], [2.105, 4.06]]),
        plain(SHOULDER, &[[5.065, 4.36], [5.64, 4.36], [5.605, 4.405], [9.9, 4.405], [9.9, 4.06], [4.9, 4.06]]),
    ]
}
/// Under them: aft, down to the channel over the pod; the six-sided plate; fore, by the nose, the upper one and the lower one; under the pod, the
/// corner its panel leaves and the hull's own foot.
fn flanks() -> Vec<SidePlate> {
    let aft = [&[[-0.2, 4.36]][..], &AFT_SLANT, &[[4.55, 3.92], [4.6, 3.87], [4.98, 3.87], [4.6, 3.575], [4.045, 3.575], [3.64, 3.17], [-0.2, 3.17]]].concat();
    let upper = [
        &[[5.14, 3.92], [9.9, 3.92], [9.9, 3.42], [5.73, 3.42], [5.645, 3.31], [6.17, 3.31], [6.44, 3.12], [9.9, 3.12], [9.9, 2.44]][..],
        &NOSE_STEP,
        &[[6.505, 2.54], [6.025, 2.83], [5.28, 2.83], [5.57, 3.1], [5.14, 3.575], [4.76, 3.575]],
    ]
    .concat();
    // (Aft it ends at the weapon bay's panel, which takes all that end of the plate.)
    let panel = weapon_panel();
    let lower = [
        &[panel[2]][..],
        &NOSE_CHANNEL,
        &[[9.9, 2.44], [9.9, 2.16], [8.01, 2.16], [7.745, 1.95], [7.005, 1.94], [6.995, 1.9]],
        &NOSE_SLOT_END,
        &[[9.9, 1.84], [9.9, 1.3], [5.22, 1.3]],
        &[panel[4], panel[3]],
    ]
    .concat();
    vec![
        SidePlate { level: SHOULDER, poly: aft, holes: vec![AFT_RECESS.to_vec()], seam: false },
        plain(-0.02, &[[3.678, 3.093], [4.04, 3.455], [5.118, 3.455], [5.426, 3.115], [5.109, 2.82], [3.982, 2.82]]),
        plain(0.0, &upper),
        plain(0.0, &lower),
        SidePlate { level: -0.012, poly: CORNER.to_vec(), holes: Vec::new(), seam: true },
        plain(0.0, &[[-0.2, FOOT], [5.23, FOOT], [5.225, 1.3], [-0.2, 1.3]]),
    ]
}
pub fn side_plates() -> Vec<SidePlate> {
    [roof(), flanks()].concat()
}
