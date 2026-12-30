//! The Tel'tak's measures, its port half: the lines its sheets are stretched between, as five of the owner's pictures give them, their cameras worked out
//! from 43 points of the ship seen in several of them (docs/TELTAK_PLAN.md, "Measured"). In the pictures' own unit; `placed` makes metres of it.
use super::laps::band_low;
use super::line::{Along, Line, Over, between, ruled, smooth, straight};
use crate::jumper::mesh::{add, cross, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::power;
use std::cell::RefCell;
use std::f64::consts::PI;

/// Metres in the pictures' unit: its size is this number alone. By its hatch, as the owner has it (2026-12-27: "the hatch being human sized should be the "reference" for size"):
/// 2 m clear in it between the brow and a floor low over the ground, which makes it 23.4 m long.
pub const SCALE: f64 = 1.296;
/// What is at the middle of its own frame, its foot (its wings' lowest) at 0, in that unit.
const FOOT: f64 = -3.3;
const MIDDLE: f64 = -1.15;
pub fn placed(p: V3) -> V3 {
    [p[0] * SCALE, (p[1] - FOOT) * SCALE, (p[2] - MIDDLE) * SCALE]
}
/// A place told in m, back in the pictures' unit.
pub fn told(p: V3) -> V3 {
    [p[0] / SCALE, p[1] / SCALE + FOOT, p[2] / SCALE + MIDDLE]
}
/// The ground its skids stand on, in that unit; how far down its nose goes to it, 4 degrees (the owner, 2026-12-28): their cosine and sine; the place of the pictures' own lines that ground is at.
pub const GROUND: f64 = -1.968;
const DOWN: P2 = [0.997_564, 0.069_756];
const STANDS: P2 = [-1.6, -2.07];
/// How low its belly lies, flat, where it would be in the ground, and its nose's own within that; how gently a line comes to it.
const BELLY: f64 = GROUND + 0.03;
const NOSE_LOW: f64 = BELLY + 0.045;
const GENTLY: f64 = 0.06;
/// A place of the pictures' lines, that were measured level: where it is with its nose down.
const fn turned([x, y, z]: V3) -> V3 {
    let (up, fore) = (y - STANDS[0], z - STANDS[1]);
    [x, GROUND + up * DOWN[0] - fore * DOWN[1], STANDS[1] + fore * DOWN[0] + up * DOWN[1]]
}
/// No lower than so.
const fn lain([x, y, z]: V3, low: f64) -> V3 {
    let over = (y - low + GENTLY).max(0.0);
    [x, if over < 2.0 * GENTLY { low + over * over / (4.0 * GENTLY) } else { y }, z]
}
pub(super) const fn tipped(p: V3) -> V3 {
    lain(turned(p), BELLY)
}
/// How much of the way that share takes to set out, and to come to rest: no notch in the middle of its brow, no corner where it is level.
const EASE: f64 = 0.25;
/// A line tipped so, but for a share of it that goes from none to all from one place to another by one of their three numbers: the rear shell's lower edge and all under it stay level, its
/// skids as high from end to end (the owner: "keeping the back bottom level horizontally so we keep the landing skids").
pub(super) const fn tips<const N: usize>(mut of: [V3; N], (by, [from, to]): (usize, P2)) -> [V3; N] {
    let mut k = 0;
    while k < N {
        let (p, q) = (of[k], turned(of[k]));
        let gone = ((p[by] - from) / (to - from)).clamp(0.0, 1.0);
        let (left, most) = (1.0 - gone, 1.0 - EASE);
        let kept = if gone < EASE {
            gone * gone / (2.0 * EASE)
        } else if left < EASE {
            most - left * left / (2.0 * EASE)
        } else {
            gone - EASE / 2.0
        } / most;
        of[k] = lain([p[0], q[1] + (p[1] - q[1]) * kept, q[2] + (p[2] - q[2]) * kept], BELLY);
        k += 1;
    }
    of
}
/// Its brow and the shell over it, by how far out: level again just past the hatch, whose head goes out under them.
const BROWS: P2 = [0.0, 3.0];
/// But the brow's fore edge goes down with the nose nearly to its foot, that its corner by the hull's cut lies on that (the owner, 2026-12-28, the open bay drawn round on the show's frame).
const BROW_FORE: P2 = [0.6, 3.8];
/// How much higher they are over the hatch than so: how much at the most, how far out that is, how far either way it goes.
const RISES: V3 = [0.11, 2.1, 2.05];
const fn raised<const N: usize>(mut of: [V3; N]) -> [V3; N] {
    let mut k = 0;
    while k < N {
        let off = (of[k][0] - RISES[1]) / RISES[2];
        let left = (1.0 - off * off).max(0.0);
        of[k][1] += RISES[0] * left * left;
        k += 1;
    }
    of
}
pub(super) const WHOLE: (usize, P2) = (0, [8.0, 9.0]);
pub(super) fn metres(over: Over) -> Over {
    Box::new(move |u, v| placed(over(u, v)))
}

/// The rear shell's front edge, from the ridge down to the band: an arch over the ship's middle, as the brow's (the owner, 2026-12-28; on the model it comes to a point there).
pub(super) const FRONT: [V3; 15] = raised(tips(
    [
        [0.000, 2.945, 1.571],
        [0.225, 2.895, 1.530],
        [0.450, 2.765, 1.338],
        [0.668, 2.599, 1.071],
        [0.878, 2.369, 0.843],
        [1.088, 2.083, 0.641],
        [1.303, 1.753, 0.451],
        [1.521, 1.400, 0.267],
        [1.749, 1.020, 0.071],
        [1.992, 0.625, -0.152],
        [2.255, 0.257, -0.411],
        [2.536, -0.064, -0.697],
        [2.861, -0.363, -1.007],
        [3.235, -0.676, -1.332],
        [3.628, -1.021, -1.653],
    ],
    (0, BROWS),
));
/// The gold band's upper edge, from there aft; the lip under it; the ridge from the top down to the back corner.
const BAND: [V3; 7] = {
    let mut band = [
        [3.587, -1.019, -1.690],
        [3.920, -1.014, -2.602],
        [4.263, -1.018, -3.600],
        [4.577, -1.026, -4.665],
        [4.778, -1.025, -5.682],
        [4.850, -0.999, -6.686],
        [4.791, -0.950, -7.659],
    ];
    band[0] = FRONT[14];
    band
};
pub(super) const LIP: [V3; 7] =
    [[4.061, -1.633, -2.242], [4.339, -1.621, -3.091], [4.664, -1.633, -4.057], [4.941, -1.652, -5.074], [5.107, -1.649, -6.090], [5.132, -1.627, -7.082], [4.952, -1.600, -8.015]];
const RIDGE: [V3; 8] = {
    let mut ridge = tips(
        [
            [0.000, 5.600, -3.880],
            [0.846, 4.475, -4.539],
            [1.547, 3.514, -5.096],
            [2.072, 2.779, -5.518],
            [2.816, 1.711, -6.127],
            [3.585, 0.625, -6.745],
            [4.278, -0.285, -7.270],
            [4.791, -0.950, -7.659],
        ],
        (1, [5.6, -1.03]),
    );
    ridge[7] = BAND[6];
    ridge
};
/// The brow's front edge, from its middle down to the hinge: an arch, round over the ship's middle (the owner, 2026-12-28, over the show's still: a sketch of its lip); its middle, from under the
/// shell to that edge.
pub(super) const BROW: [V3; 13] = raised(tips(
    [
        [0.000, 1.774, 4.341],
        [0.209, 1.750, 4.321],
        [0.463, 1.632, 4.195],
        [0.757, 1.338, 3.839],
        [1.059, 0.995, 3.502],
        [1.351, 0.658, 3.223],
        [1.643, 0.328, 2.967],
        [1.955, 0.008, 2.715],
        [2.308, -0.331, 2.461],
        [2.704, -0.682, 2.198],
        [3.115, -1.014, 1.916],
        [3.492, -1.288, 1.639],
        [3.823, -1.509, 1.384],
    ],
    (0, BROW_FORE),
));
pub(super) const BROW_MIDDLE: [V3; 6] = tips([[0.0, 2.645, 1.36], [0.0, 2.544, 2.481], [0.0, 2.386, 3.158], [0.0, 2.173, 3.714], [0.0, 1.950, 4.06], [0.0, 1.774, 4.341]], WHOLE);
/// Its outer end's line, from its fore edge's end aft and on in under the lip; the lower edge of the strip along that, over the wing's top.
pub(super) const BROW_LOW: [V3; 7] = from(
    [[3.823, -1.509, 1.384], [3.812, -1.408, 0.611], [3.828, -1.368, -0.157], [3.824, -1.354, -0.958], [3.775, -1.378, -1.770], [3.720, -1.413, -2.152], [3.668, -1.440, -2.555]],
    BROW[12],
);
pub(super) const STRIP_LOW: [V3; 8] = from(
    [
        [3.823, -1.509, 1.384],
        [3.919, -1.633, 0.971],
        [4.012, -1.674, 0.619],
        [4.054, -1.692, 0.019],
        [4.064, -1.700, -0.879],
        [4.050, -1.705, -1.697],
        [4.027, -1.693, -2.098],
        [3.996, -1.686, -2.550],
    ],
    BROW[12],
);
/// The same line from a place of another.
const fn from<const N: usize>(mut of: [V3; N], first: V3) -> [V3; N] {
    of[0] = first;
    of
}
/// The wing: its front edge out from its root, its lower edge aft, the seam between its two halves, its aft edge back to the corner.
pub(super) const WING_FRONT: [V3; 7] =
    [[3.880, -1.538, 1.392], [4.409, -1.742, 1.195], [4.880, -2.078, 0.866], [5.357, -2.401, 0.695], [5.707, -2.664, 0.753], [5.845, -2.822, 0.882], [5.907, -2.942, 0.919]];
pub(super) const WING_FOOT: [V3; 8] = [
    [5.907, -2.942, 0.919],
    [5.902, -3.003, 0.814],
    [5.881, -3.045, 0.607],
    [5.860, -3.073, 0.285],
    [5.844, -3.099, -0.220],
    [5.822, -3.133, -1.241],
    [5.819, -3.171, -2.256],
    [5.834, -3.214, -3.038],
];
pub(super) const WING_SEAM: [V3; 6] =
    [[4.021, -1.627, -2.240], [4.428, -1.823, -2.460], [4.945, -2.140, -2.784], [5.450, -2.543, -2.943], [5.795, -2.947, -2.973], [5.834, -3.214, -3.038]];
pub(super) const WING_AFT: [V3; 6] =
    [[5.815, -3.280, -3.028], [5.859, -3.060, -3.896], [5.710, -2.759, -5.200], [5.462, -2.485, -6.290], [5.259, -2.220, -7.060], [4.921, -1.815, -7.873]];
/// The side before the wing, under the brow: its seam with the nose; its lower edge and its upper one, in under the brow, back to the wing's root (`laps::side`).
/// (The show's own section there, the owner's line round it of 2026-12-28, `teltak-bay-outline`: down from under the brow, fore along the nose, then round to its foot. From the brow's height
/// down to the nose's, that is lower than the show's: that one goes down 4 degrees.)
pub(super) const SIDE_SEAM: [V3; 9] =
    [SIDE_IN[0], [2.28, -0.50, 1.96], [2.28, -0.65, 2.13], [2.28, -0.80, 2.42], [2.28, -1.13, 2.93], [2.28, -1.50, 3.40], [2.28, -1.70, 3.57], [2.28, -1.85, 3.575], SIDE_FOOT[0]];
/// How far fore that goes, at the most.
const SIDE_FORE: f64 = 3.60;
/// How far under that side's fore edge the nose goes on.
pub(super) const LAPS: f64 = 0.10;
pub(super) const SIDE_FOOT: [V3; 4] = tips([[2.280, -1.210, 3.440], [2.620, -1.330, 2.930], [3.000, -1.525, 2.420], [3.420, -1.720, 1.920]], (0, [2.28, 3.7]));
/// How far out that side goes, by the ground.
pub(super) const SIDE_OUT: f64 = 3.79;
pub(super) const SIDE_IN: [V3; 3] = raised(tips([[2.280, -0.300, 1.900], [2.750, -0.735, 1.700], [3.250, -1.160, 1.530]], (0, BROW_FORE)));
/// The nose, a section every so far from its tip aft: how far along, its half width at its rim, how high that is, its top, its foot, how square it is over its rim and
/// under it (1: straight from one to the other, 2: an ellipse). Its sides go straight down from its canopy to a rim low on it, flat underneath; under its canopy its top is not there.
const NOSE: [[f64; 7]; 13] = [
    [8.06, 0.0, -0.475, -0.475, -0.475, 2.0, 2.0],
    [8.02, 0.42, -0.50, -0.385, -0.575, 2.0, 2.0],
    [7.90, 0.79, -0.625, -0.275, -0.70, 2.0, 2.2],
    [7.62, 0.95, -0.715, -0.165, -0.828, 2.0, 2.4],
    [7.1, 1.185, -0.76, -0.062, -0.912, 2.0, 2.4],
    [6.7, 1.32, -0.80, 0.025, -0.955, 2.0, 2.6],
    [6.2, 1.474, -0.895, 0.204, -0.989, 1.596, 3.0],
    [5.6, 1.691, -0.96, 0.736, -1.04, 1.154, 3.4],
    [5.0, 1.878, -1.033, 1.412, -1.113, 1.015, 3.4],
    [4.4, 2.054, -1.113, 1.251, -1.193, 1.175, 3.4],
    [3.7, 2.253, -1.213, 1.209, -1.293, 1.257, 3.4],
    [2.7, 2.47, -1.32, 0.942, -1.40, 1.541, 3.4],
    [1.4, 2.47, -1.32, 0.942, -1.40, 1.541, 3.4],
];
/// How far fore of its seam with the side it begins to come out to that one's edge, and from how far out of the ship's middle: one goes in under the other all down that seam.
const COMES: P2 = [0.95, 1.55];
/// How much closer its net is towards its tip, where it bends the most.
pub const TO_TIP: f64 = 1.5;
/// How many of its lines along the ship are kept.
const KEPT: usize = 12;
/// The canopy's corners, read off the model in four of its pictures and tried on the show's own still of it landed (the owner, 2026-12-28: "The nose and cockpit from outside might need
/// readjustment too"; docs/teltak-plan/hull.md). Its roof's fore end and aft end on the middle, its outer ones, the edge between them going up aft; the point it ends in, far down the nose; its
/// frame's lower corner beside the windshield, and that corner's foot on the nose; its side's lower ones, on the nose too, where its two faces part and well under the brow. A sixth wider than
/// the model's by the windshield, that is as large as from inside; as high.
const ROOF_FORE: V3 = tipped([0.0, 0.907, 5.93]);
const ROOF_AFT: V3 = tipped([0.0, 1.983, 2.94]);
const ROOF_OUT: V3 = tipped([0.88, 0.83, 5.02]);
const ROOF_OUT_AFT: V3 = tipped([0.8045, 1.177, 2.7]);
const POINT: V3 = tipped([0.0, -0.148, 7.667]);
const SHIELD_OUT: V3 = tipped([0.583, 0.046, 6.746]);
const SHIELD_LOW: V3 = tipped([0.650, -0.025, 6.621]);
const SIDE_LOW: V3 = tipped([1.42, -0.02, 4.32]);
const SIDE_LOW_AFT: V3 = tipped([1.559, 0.2265, 2.384]);
/// The foot of the dark head over the windshield, on the middle and by the frame's side; the foot of the ridge down its middle post, on down the slope before the panes.
const HEAD: V3 = tipped([0.0, 0.715, 5.965]);
const HEAD_OUT: V3 = tipped([0.805, 0.75, 5.21]);
const RIDGE_FOOT: V3 = tipped([0.0, 0.212, 6.96]);
/// Port's half of the windshield, set back under its head's foot: its top and its foot by the post, its foot and its top outward, all in one plane; its foot's middle. As large as the show's
/// is from inside (the owner, 2026-12-27: "For windshield prefer measurements from inside shots"), the canopy round it.
const PANE: [V3; 4] = tips([[0.074, 0.6716, 5.905], [0.078, 0.29, 6.683], [0.533, 0.166, 6.576], [0.785, 0.717, 5.25]], WHOLE);
/// How much further aft the back's middle is than its corners, and how squarely it bends round to them.
const BULGE: f64 = 1.72;
const BENDS: f64 = 3.6;
/// The plane the hull is cut in either side: the brow's seam, the nose's.
pub const CUT: f64 = 2.28;
/// The brow's leans in going aft, as the model's does, and over the hatch goes up in an arch, that its head slides out under (S03E07, the owner's still of 2026-12-28): how far out it is, by
/// how far along the ship; under so high, a little lower, the plane is as it was.
const SEAM: [P2; 8] = [[-2.4, 1.84], [-1.1, 1.97], [-0.3, 2.045], [0.6, 2.075], [1.2, 2.07], [1.6, 2.09], [2.0, 2.17], [2.42, CUT]];
const SEAM_LOW: P2 = [-0.34, -0.50];
/// How far out it is cut, so far along the ship and up.
pub fn cut_at([z, y]: P2) -> f64 {
    let t = ((SEAM_LOW[0] - y) / (SEAM_LOW[0] - SEAM_LOW[1])).clamp(0.0, 1.0);
    let arch = arch_at(z);
    arch + (CUT - arch) * t * t * (3.0 - 2.0 * t)
}
fn arch_at(z: f64) -> f64 {
    let last = SEAM.len() - 1;
    if z >= SEAM[last][0] {
        return CUT;
    }
    if z <= SEAM[0][0] {
        return SEAM[0][1];
    }
    let i = (1..last).find(|i| z < SEAM[*i][0]).unwrap_or(last);
    let leg = |k: usize| (SEAM[k][1] - SEAM[k - 1][1]) / (SEAM[k][0] - SEAM[k - 1][0]);
    let slope = |k: usize| if k == 0 || k == last { 0.0 } else { (leg(k) + leg(k + 1)) / 2.0 };
    let long = SEAM[i][0] - SEAM[i - 1][0];
    let t = (z - SEAM[i - 1][0]) / long;
    let (t2, t3) = (t * t, t * t * t);
    SEAM[i - 1][1] * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(i - 1) * long * (t3 - 2.0 * t2 + t) + SEAM[i][1] * (3.0 * t2 - 2.0 * t3) + slope(i) * long * (t3 - t2)
}

pub(super) fn moved<const N: usize>(of: [V3; N], by: V3) -> [V3; N] {
    of.map(|p| add(p, by))
}
/// A line round the back at one height, from its middle to the corner `to`.
pub(super) fn round_back(to: V3) -> Along {
    Box::new(move |u| [to[0] * u, to[1], to[2] - BULGE * (1.0 - power(u, BENDS))])
}

pub fn flank() -> Over {
    metres(between(straight(FRONT[0], RIDGE[0]), smooth(&BAND), smooth(&FRONT), smooth(&RIDGE)))
}
pub fn back() -> Over {
    let ridge = Line::through(&RIDGE);
    let wide = RIDGE[RIDGE.len() - 1][0];
    metres(Box::new(move |u, v| {
        let k = ridge.at(v);
        [k[0] * u, k[1], k[2] - BULGE * power((k[0] / wide).clamp(0.0, 1.0), 0.85) * (1.0 - power(u, BENDS))]
    }))
}
/// How thick the wing's aft half is at its edges.
pub const EDGE_AFT: f64 = 0.10;
/// The gold band and the lip under it: along the flank, then round the back, each from the corner's own places.
const BAND_IN: V3 = [-0.07, -0.02, 0.0];
pub(super) const BAND_LOW: V3 = [-0.1, 0.2, 0.1];
const LIP_TOP: V3 = [-0.06, 0.21, 0.1];
pub fn band() -> Over {
    let mut top = moved(BAND, BAND_IN);
    top[0][2] -= 0.05;
    metres(ruled(smooth(&top), smooth(&band_low())))
}
pub fn lip() -> Over {
    let mut top = moved(LIP, LIP_TOP);
    top[0] = add(band_low()[0], [0.03, 0.01, 0.0]);
    let over = ruled(smooth(&top), smooth(&LIP));
    metres(Box::new(move |u, v| add(over(u, v), mul([1.0, 0.25, 0.0], 0.045 * sin(PI * v) * (12.0 * u).min(1.0)))))
}
/// In from its foot, all along: over the ledge.
pub fn lip_under() -> Over {
    metres(ruled(smooth(&LIP), smooth(&LIP.map(|p| add(p, [-0.25, 0.11, -0.08])))))
}
pub fn band_back() -> Over {
    metres(ruled(round_back(add(BAND[6], BAND_IN)), round_back(add(LIP[6], BAND_LOW))))
}
pub fn lip_back() -> Over {
    metres(ruled(round_back(add(LIP[6], LIP_TOP)), round_back(LIP[6])))
}
/// A section of the nose, `v` round it from its top's middle to its foot's.
fn section_at(k: usize, v: f64) -> V3 {
    let [z, wide, at, top, foot, over, under] = NOSE[k];
    let (a, far, e) = if v < 0.5 { (v * PI, top, 2.0 / over) } else { (PI - v * PI, foot, 2.0 / under) };
    [wide * power(sin(a).max(0.0), e), at + (far - at) * power(cos(a).max(0.0), e), z]
}
/// The nose: along it from its tip aft, round it from its top's middle to its foot's.
pub fn nose() -> Over {
    let plain = nose_plain();
    // (By how high: how far it is within the side's edge at their seam, how far along that is, how far out it is there.)
    let halved = |[mut a, mut b]: P2, less: &dyn Fn(f64) -> bool| {
        for _ in 0..14 {
            let m = (a + b) / 2.0;
            if less(m) { a = m } else { b = m }
        }
        a
    };
    let seam = Line::through(&SIDE_SEAM);
    let short: [V3; 17] = std::array::from_fn(|k| {
        let p = seam.at(k as f64 / 16.0);
        let at = |v: f64| told(plain(halved([0.0, 1.0], &|u| told(plain(u, v))[2] > p[2]), v));
        let x = at(halved([0.05, 0.499], &|v| at(v)[1] > p[1]))[0];
        [p[0] - 0.06 - x, p[1], x]
    });
    let short = Line::through(&short);
    let by_height = |line: &Line, y: f64| {
        let (mut a, mut b) = (0.0, 1.0);
        for _ in 0..16 {
            let m = (a + b) / 2.0;
            if line.at(m)[1] > y { a = m } else { b = m }
        }
        line.at((a + b) / 2.0)
    };
    Box::new(move |u, v| {
        let q = plain(u, v);
        let p = told(q);
        if p[0] < COMES[1] || p[2] > SIDE_FORE + COMES[0] {
            return q;
        }
        let [far, _, out] = by_height(&short, p[1]);
        let near = (1.0 - (p[2] - by_height(&seam, p[1])[2]) / COMES[0]).clamp(0.0, 1.0);
        let much = ((p[0] - COMES[1]) / (out - COMES[1]).max(0.3)).min(1.0);
        placed([p[0] + far.max(0.0) * much * near * near * (3.0 - 2.0 * near), p[1], p[2]])
    })
}
fn nose_plain() -> Over {
    // (Its line along the ship at the last few shares round it, kept: a net and a search ask for the same ones again and again.)
    let kept: RefCell<Vec<(f64, Line)>> = RefCell::default();
    metres(Box::new(move |u, v| {
        let mut kept = kept.borrow_mut();
        let k = kept.iter().position(|(at, _)| *at == v).unwrap_or_else(|| {
            if kept.len() == KEPT {
                kept.remove(0);
            }
            kept.push((v, Line::through(&std::array::from_fn::<V3, 13, _>(|k| lain(turned(section_at(k, v)), NOSE_LOW)))));
            kept.len() - 1
        });
        kept[k].1.at(power(u, TO_TIP))
    }))
}
/// How high the canopy's roof is there, gone on past its edges.
pub(super) fn roofed(x: f64, z: f64) -> f64 {
    let plates = [[ROOF_FORE, ROOF_AFT, ROOF_OUT], [ROOF_AFT, ROOF_OUT_AFT, ROOF_OUT]];
    plates.map(|[a, b, c]| (a, unit(cross(sub(b, a), sub(c, a))))).map(|(a, n)| a[1] - (n[0] * (x - a[0]) + n[2] * (z - a[2])) / n[1]).into_iter().fold(f64::MAX, f64::min)
}
/// Where its canopy's roof ends aft, by its side, and that side, by the nose.
pub(super) fn canopy_ends() -> [V3; 2] {
    [ROOF_OUT_AFT, SIDE_LOW_AFT]
}
/// A flat face, told as its fore edge's top and foot, then its aft edge's.
fn flat(a: V3, b: V3, c: V3, d: V3) -> Over {
    metres(ruled(straight(a, b), straight(c, d)))
}
/// Its roof, port's half: two flat plates, m, that meet in one line from the windshield's outer corner to the brow's middle; the second goes down to its side under the brow.
pub fn roof() -> [[V3; 3]; 2] {
    [[ROOF_FORE, ROOF_AFT, ROOF_OUT], [ROOF_AFT, ROOF_OUT_AFT, ROOF_OUT]].map(|c| c.map(placed))
}
/// Its pane's outer face: so far in from its frame's edge, in the unit.
pub const LET_IN: f64 = 0.012;
pub fn shield() -> Over {
    let [head, sill, low, out] = pane_in(LET_IN);
    flat(head, out, sill, low)
}
/// The corners of its pane so deep in.
pub fn pane_in(deep: f64) -> [V3; 4] {
    let way = unit(cross(sub(PANE[1], PANE[0]), sub(PANE[3], PANE[0])));
    PANE.map(|p| add(p, mul(way, if way[1] > 0.0 { -deep } else { deep })))
}
/// What frames it, port's half, each by its corners and a place it faces, m. Its head, from its roof's edge down, and that one's underside, in to the panes; the post between them, a ridge; its
/// frame's side; the slope from its foot to the canopy's point, the strip under that.
pub fn framing() -> [(Vec<V3>, V3); 11] {
    let [head, sill, low, out] = PANE;
    let slope = [0.5, 5.0, 9.0];
    let beside = [-5.0, 0.3, 6.2];
    [
        (vec![ROOF_FORE, ROOF_OUT, HEAD_OUT, HEAD], [0.3, 0.5, 9.0]),
        (vec![HEAD, HEAD_OUT, head], [0.3, -2.0, 9.0]),
        (vec![HEAD_OUT, out, head], [0.3, -2.0, 9.0]),
        (vec![HEAD, RIDGE_FOOT, sill, head], [5.0, 0.5, 6.5]),
        (vec![ROOF_OUT, SHIELD_OUT, low], beside),
        (vec![ROOF_OUT, low, out], beside),
        (vec![ROOF_OUT, out, HEAD_OUT], beside),
        (vec![RIDGE_FOOT, POINT, SHIELD_OUT], slope),
        (vec![RIDGE_FOOT, SHIELD_OUT, low], slope),
        (vec![RIDGE_FOOT, low, sill], slope),
        (vec![SHIELD_OUT, POINT, SHIELD_LOW], [4.0, 0.5, 9.0]),
    ]
    .map(|(c, to)| (c.into_iter().map(placed).collect(), placed(to)))
}
/// Its side's two plates, with a flat window in each (the aft one's frame bends in under it, as the model's): their corners, m, the top's and then the foot's, a window's each beside its plate's. They meet in one line, from
/// the roof's corner down to the nose.
pub fn sides() -> [[[V3; 4]; 2]; 2] {
    [[[SHIELD_OUT, ROOF_OUT, SIDE_LOW, SHIELD_LOW], SIDE_PANE], [[ROOF_OUT, ROOF_OUT_AFT, SIDE_LOW_AFT, SIDE_LOW], SIDE_PANE_AFT]].map(|plate| plate.map(|c| c.map(placed)))
}
/// What goes on from its foot, down into the nose: along each of that foot's three straight lines, from its point aft; straight in through the nose's face, to meet it in a clean line.
pub fn apron() -> [Over; 3] {
    const MANY: usize = 6;
    let nose = nose();
    [[POINT, SHIELD_LOW], [SHIELD_LOW, SIDE_LOW], [SIDE_LOW, SIDE_LOW_AFT]].map(|[a, b]| {
        let foot = |k: usize| {
            let t = k as f64 / MANY as f64;
            let p = add(a, mul(sub(b, a), t));
            let [u, v] = found(&nose, p);
            let (at, e) = (|u: f64, v: f64| told(nose(u, v)), 0.004);
            let [u, v] = [u.clamp(e, 1.0 - e), v.clamp(e, 1.0 - e)];
            let n = unit(cross(sub(at(u + e, v), at(u - e, v)), sub(at(u, v + e), at(u, v - e))));
            let n = if n[1] < 0.0 { mul(n, -1.0) } else { n };
            add(at(u, v), mul(n, -0.02))
        };
        let foot = Line::through(&(0..=MANY).map(foot).collect::<Vec<V3>>());
        metres(ruled(straight(a, b), Box::new(move |t| foot.at(t))))
    })
}
/// Where the nose is open under the canopy, for the room: a hand's breadth within its foot, then under the brow, as far aft as the nose goes.
pub const OPEN: [V3; 6] = tips([[0.0, -0.11, 7.45], [0.58, -0.05, 6.62], [1.33, -0.02, 4.35], [1.37, 0.18, 3.2], [1.44, 0.17, 2.42], [1.95, -0.02, 2.24]], WHOLE);
/// And under the side and the hull: from there down the seam with the side before the wing, `LAPS` aft of it, in along its foot, then fore within the pan, over which the cockpit's floor is.
pub const OPEN_LOW: [V3; 12] = tips(
    [
        [2.20, -0.089, 2.14],
        [2.22, -0.412, 2.80],
        [2.22, -0.779, 3.30],
        [2.25, -0.945, 3.48],
        [2.27, -1.091, 3.55],
        [2.27, -1.20, 3.45],
        [1.52, -1.29, 3.55],
        [1.27, -1.19, 4.4],
        [1.09, -1.08, 5.3],
        [0.82, -1.02, 5.85],
        [0.30, -0.98, 6.4],
        [0.0, -0.98, 6.43],
    ],
    WHOLE,
);
/// The side's windows' corners, each window flat, the top's fore and aft, the foot's aft and fore: the three-cornered one, the four-cornered one behind it, its top going up aft.
const SIDE_PANE: [V3; 4] = tips([[0.699, 0.150, 6.29], [0.920, 0.686, 5.055], [1.248, 0.178, 4.62], [0.761, 0.080, 6.18]], WHOLE);
const SIDE_PANE_AFT: [V3; 4] = tips([[0.932, 0.787, 4.775], [0.8985, 0.970, 3.47], [1.457, 0.290, 2.90], [1.425, 0.190, 4.24]], WHOLE);
/// The nose's gold: its upper line, then aft along the seam with the side before the wing; its foot, along the nose's rim.
pub const NOSE_GOLD: [V3; 7] = tips(
    [[1.298, -0.642, 6.795], [1.387, -0.687, 6.194], [1.515, -0.707, 5.598], [1.665, -0.708, 5.006], [1.828, -0.694, 4.4], [1.983, -0.672, 3.801], [2.117, -0.647, 3.197]],
    WHOLE,
);
/// (Aft of that seam, where the nose is open: it goes on in under the side. From where its upper line ends, or the two would cross over and over.)
pub const NOSE_SEAM: [V3; 3] = tips([[2.22, -0.60, 2.95], [2.24, -0.80, 3.10], [2.30, -1.22, 3.30]], WHOLE);
pub const NOSE_FOOT: [V3; 7] =
    tips([[2.30, -1.22, 3.30], [2.041, -1.104, 4.397], [1.87, -1.028, 4.999], [1.69, -0.95, 5.599], [1.499, -0.868, 6.205], [1.401, -0.827, 6.505], [1.336, -0.8, 6.7]], WHOLE);
/// Where its blue tip ends: from its top's middle out and aft to its rim, then under it.
pub const NOSE_BLUE: [V3; 13] = tips(
    [
        [0.0, -0.165, 7.6],
        [0.293, -0.15, 7.45],
        [0.55, -0.185, 7.34],
        [0.796, -0.241, 7.25],
        [0.912, -0.306, 7.15],
        [1.087, -0.434, 7.05],
        [1.191, -0.53, 6.95],
        [1.251, -0.609, 6.85],
        [1.299, -0.70, 6.76],
        [1.33, -0.81, 6.69],
        [1.22, -0.93, 6.76],
        [0.7, -0.94, 6.95],
        [0.0, -0.93, 7.1],
    ],
    WHOLE,
);

/// The shares of a sheet nearest a place, told in the pictures' unit.
pub fn found(over: &Over, p: V3) -> [f64; 2] {
    let p = placed(p);
    let far = |[u, v]: [f64; 2]| {
        let q = over(u, v);
        (0..3).fold(0.0, |s, k| s + (q[k] - p[k]) * (q[k] - p[k]))
    };
    let (mut at, mut step) = ([0.5, 0.5], 0.25);
    let mut best = far(at);
    while step > 1e-5 {
        let from = at;
        let near = (0..25).map(|k| [from[0] + (f64::from(k % 5) - 2.0) * step / 2.0, from[1] + (f64::from(k / 5) - 2.0) * step / 2.0].map(|v| v.clamp(0.0, 1.0)));
        for q in near {
            let d = far(q);
            if d < best {
                (at, best) = (q, d);
            }
        }
        step *= 0.7;
    }
    at
}
