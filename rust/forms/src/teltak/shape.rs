//! The Tel'tak's measures, its port half: the lines its sheets are stretched between, as five of the owner's pictures give them, their cameras worked out
//! from 43 points of the ship seen in several of them (docs/TELTAK_PLAN.md, "Measured"). In the pictures' own unit; `placed` makes metres of it.
use super::line::{Along, Line, Over, between, mix, ruled, smooth, straight};
use crate::jumper::mesh::{add, cross, dot, mul, sub, unit};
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

/// The rear shell's front edge, from the ridge down to the band.
const FRONT: [V3; 15] = raised(tips(
    [
        [0.0, 2.9, 1.98],
        [0.223, 2.891, 1.636],
        [0.454, 2.795, 1.318],
        [0.671, 2.624, 1.055],
        [0.88, 2.389, 0.832],
        [1.081, 2.109, 0.64],
        [1.309, 1.75, 0.443],
        [1.511, 1.417, 0.276],
        [1.75, 1.031, 0.077],
        [2.004, 0.647, -0.144],
        [2.287, 0.269, -0.405],
        [2.561, -0.051, -0.674],
        [2.856, -0.355, -0.972],
        [3.216, -0.692, -1.34],
        [3.58, -1.03, -1.7],
    ],
    (0, BROWS),
));
/// The gold band's upper edge, from there aft; the lip under it; the ridge from the top down to the back corner.
const BAND: [V3; 7] =
    [[3.58, -1.03, -1.7], [3.883, -1.039, -2.612], [4.181, -1.042, -3.614], [4.437, -1.04, -4.684], [4.6, -1.037, -5.699], [4.667, -1.033, -6.695], [4.63, -1.03, -7.66]];
pub(super) const LIP: [V3; 7] =
    [[4.1, -1.6, -2.07], [4.343, -1.621, -2.998], [4.614, -1.63, -4.027], [4.85, -1.628, -5.076], [4.998, -1.623, -6.101], [5.027, -1.619, -7.094], [4.92, -1.62, -8.03]];
const RIDGE: [V3; 8] = tips(
    [
        [0.0, 5.6, -3.88],
        [0.846, 4.475, -4.539],
        [1.547, 3.514, -5.096],
        [2.072, 2.779, -5.518],
        [2.816, 1.711, -6.127],
        [3.561, 0.609, -6.747],
        [4.178, -0.328, -7.271],
        [4.63, -1.03, -7.66],
    ],
    (1, [5.6, -1.03]),
);
/// The brow's front edge, from its middle down to the hinge; its middle, from under the shell to that edge.
const BROW: [V3; 13] = raised(tips(
    [
        [0.0, 1.72, 4.5],
        [0.163, 1.648, 4.371],
        [0.425, 1.494, 4.144],
        [0.768, 1.224, 3.819],
        [1.069, 0.936, 3.522],
        [1.352, 0.641, 3.249],
        [1.645, 0.331, 2.981],
        [1.935, 0.032, 2.737],
        [2.287, -0.308, 2.464],
        [2.675, -0.654, 2.184],
        [3.1405, -1.034, 1.855],
        [3.527, -1.334, 1.562],
        [3.83, -1.57, 1.3],
    ],
    (0, BROWS),
));
const BROW_MIDDLE: [V3; 6] = tips([[0.0, 2.6, 1.98], [0.0, 2.544, 2.481], [0.0, 2.386, 3.158], [0.0, 2.173, 3.714], [0.0, 1.918, 4.196], [0.0, 1.72, 4.5]], WHOLE);
const BROW_FOOT: V3 = [4.05, -1.6, -2.1];
/// The wing: its front edge out from the hinge, its lower edge aft, the seam between its two leaves, its aft edge back to the corner.
const WING_FRONT: [V3; 7] =
    [[3.86, -1.83, 1.57], [4.251, -2.031, 1.296], [4.708, -2.278, 0.992], [5.096, -2.481, 0.84], [5.417, -2.674, 0.851], [5.649, -2.872, 0.96], [5.8, -3.05, 1.07]];
const WING_FOOT: [V3; 5] = [[5.8, -3.05, 1.07], [5.817, -3.161, 0.498], [5.813, -3.26, -0.798], [5.811, -3.263, -2.001], [5.85, -3.28, -2.98]];
const WING_SEAM: [V3; 6] = [[4.1, -1.62, -2.1], [4.495, -1.844, -2.376], [4.996, -2.173, -2.687], [5.429, -2.566, -2.903], [5.697, -2.934, -2.984], [5.85, -3.28, -2.98]];
const WING_AFT: [V3; 6] = [[5.85, -3.28, -3.04], [5.84, -3.097, -3.908], [5.696, -2.76, -5.194], [5.468, -2.406, -6.255], [5.249, -2.102, -7.009], [4.95, -1.7, -7.85]];
/// The side before the wing, under the brow: its seam with the nose, its lower edge back to the hinge, where it goes in under the brow.
/// (Level where the nose is down: by its foot the seam is the nose's, by its head the brow's.)
pub(super) const SIDE_SEAM: [V3; 5] = {
    let mut seam = tips([[2.28, -0.3, 1.9], [2.28, -0.635, 2.407], [2.28, -0.751, 2.854], [2.28, -0.936, 3.337], [2.28, -1.13, 3.59]], (1, [-1.0, -0.3]));
    seam[0] = SIDE_IN[0];
    seam
};
/// How far under that side's fore edge the nose goes on.
pub(super) const LAPS: f64 = 0.10;
const SIDE_FOOT: [V3; 6] =
    tips([[2.28, -1.13, 3.59], [2.549, -1.19, 2.972], [2.93, -1.43, 2.498], [3.317, -1.636, 2.118], [3.613, -1.748, 1.834], [3.86, -1.83, 1.57]], (0, [2.28, 3.86]));
/// How far out that side goes, by the ground.
pub(super) const SIDE_OUT: f64 = SIDE_FOOT[5][0];
const SIDE_IN: [V3; 4] = raised(tips([[2.28, -0.3, 1.9], [2.85, -0.97, 1.5], [3.3, -1.5, 1.0], [3.62, -1.76, 0.8]], (0, BROWS)));
/// The nose, a section every so far from its tip aft: how far along, its half width at its rim, how high that is, its top, its foot, how square it is over its rim and
/// under it (1: straight from one to the other, 2: an ellipse). Its sides go straight down from its canopy to a rim low on it, flat underneath; under its canopy its top is not there.
const NOSE: [[f64; 7]; 13] = [
    [8.0, 0.0, -0.485, -0.485, -0.485, 2.0, 2.0],
    [7.97, 0.42, -0.50, -0.39, -0.575, 2.0, 2.0],
    [7.86, 0.79, -0.625, -0.275, -0.70, 2.0, 2.3],
    [7.6, 0.95, -0.715, -0.165, -0.828, 2.0, 2.4],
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
/// How much closer its net is towards its tip, where it bends the most.
pub const TO_TIP: f64 = 1.5;
/// How many of its lines along the ship are kept.
const KEPT: usize = 12;
/// The canopy's corners: its roof's fore end and aft end on the middle, its outer ones; the point it ends in, far down the nose; its frame's lower corner beside the
/// windshield, and that corner's foot on the nose; its side's lower ones, on the nose too, where its two faces part and well under the brow.
const ROOF_FORE: V3 = tipped([0.0, 0.80, 5.80]);
const ROOF_AFT: V3 = tipped([0.0, 1.80, 2.94]);
const ROOF_OUT: V3 = tipped([0.945, 0.853, 4.93]);
const ROOF_OUT_AFT: V3 = tipped([1.285, 0.762, 2.7]);
const POINT: V3 = tipped([0.0, -0.148, 7.667]);
const SHIELD_OUT: V3 = tipped([0.583, 0.046, 6.746]);
const SHIELD_LOW: V3 = tipped([0.647, -0.025, 6.621]);
const SIDE_LOW: V3 = tipped([1.42, -0.02, 4.32]);
const SIDE_LOW_AFT: V3 = tipped([1.5832, 0.1961, 2.374]);
/// Port's half of the windshield, set back under its roof's edge: its top and its foot by the post, its foot and its top outward, all in one plane; its foot's middle. As large as the show's
/// is from inside (the owner, 2026-12-27: "For windshield prefer measurements from inside shots"), the canopy round it.
const PANE: [V3; 4] = tips([[0.074, 0.70, 5.847], [0.078, 0.29, 6.683], [0.533, 0.166, 6.576], [0.82, 0.77, 5.114]], WHOLE);
const PANE_FOOT: V3 = tipped([0.0, 0.3113, 6.7013]);
/// How much further aft the back's middle is than its corners, and how squarely it bends round to them.
const BULGE: f64 = 1.72;
const BENDS: f64 = 3.6;
/// The plane the hull is cut in either side: the brow's seam, the nose's.
pub const CUT: f64 = 2.28;
/// Over the hatch the brow's goes up in an arch, that its head slides out under (S03E07, the owner's still of 2026-12-28): how much further in at the most; from where to where along the ship
/// it comes to that, and goes back from it; under so high the plane is as it was.
const ARCH: f64 = 0.30;
const ARCHED: [P2; 2] = [[-0.9, 0.7], [2.35, 1.5]];
const ARCH_LOW: f64 = -0.40;
/// How far out it is cut, so far along the ship and up.
pub fn cut_at([z, y]: P2) -> f64 {
    let [up, back] = ARCHED.map(|[from, to]| {
        let g = ((z - from) / (to - from)).clamp(0.0, 1.0);
        g * g * (3.0 - 2.0 * g)
    });
    if y < ARCH_LOW { CUT } else { CUT - ARCH * up.min(back) }
}

/// The places the brow goes in under the rear shell by.
fn brow_under() -> Vec<V3> {
    let last = (FRONT.len() - 1) as f64;
    let mut all: Vec<V3> = FRONT
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let deep = 0.32 + (0.12 - 0.32) * i as f64 / last;
            add(*p, [-0.55 * deep, -0.8 * deep, 0.0])
        })
        .collect();
    all[0] = BROW_MIDDLE[0];
    all[1][0] = 0.16;
    all
}
fn moved<const N: usize>(of: [V3; N], by: V3) -> [V3; N] {
    of.map(|p| add(p, by))
}
/// A line round the back at one height, from its middle to the corner `to`.
pub(super) fn round_back(to: V3) -> Along {
    Box::new(move |u| [to[0] * u, to[1], to[2] - BULGE * (1.0 - power(u, BENDS))])
}

pub fn flank() -> Over {
    metres(between(straight(FRONT[0], RIDGE[0]), smooth(&BAND), smooth(&FRONT), smooth(&RIDGE)))
}
/// The gold band's and the lip's fore end, in under the brow's edge: nothing is seen through between them.
pub fn band_fore() -> Over {
    let along = [add(BAND[0], BAND_IN), add(LIP[0], BAND_LOW), add(LIP[0], LIP_TOP), LIP[0]];
    let edge = move |u: f64| {
        let k = ((u * 3.0) as usize).min(2);
        mix(along[k], along[k + 1], u * 3.0 - k as f64)
    };
    metres(ruled(Box::new(edge), Box::new(move |u| add(edge(u), [-0.16, -0.1, 0.45]))))
}
/// The step from the rear shell's front edge in to the brow, and through it.
pub fn step() -> Over {
    let inner: Vec<V3> = FRONT.iter().zip(brow_under()).map(|(a, b)| mix(*a, b, 1.15)).collect();
    metres(ruled(smooth(&FRONT), smooth(&inner)))
}
pub fn brow() -> Over {
    let mut under = brow_under();
    under.push(BROW_FOOT);
    metres(between(smooth(&under), smooth(&BROW), smooth(&BROW_MIDDLE), straight(BROW_FOOT, BROW[BROW.len() - 1])))
}
pub fn back() -> Over {
    let ridge = Line::through(&RIDGE);
    let wide = RIDGE[RIDGE.len() - 1][0];
    metres(Box::new(move |u, v| {
        let k = ridge.at(v);
        [k[0] * u, k[1], k[2] - BULGE * power((k[0] / wide).clamp(0.0, 1.0), 0.85) * (1.0 - power(u, BENDS))]
    }))
}
/// The gold band and the lip under it: along the flank, then round the back, each from the corner's own places.
const BAND_IN: V3 = [-0.07, -0.02, 0.0];
const BAND_LOW: V3 = [-0.1, 0.2, 0.1];
const LIP_TOP: V3 = [-0.06, 0.21, 0.1];
pub fn band() -> Over {
    metres(ruled(smooth(&moved(BAND, BAND_IN)), smooth(&moved(LIP, BAND_LOW))))
}
pub fn lip() -> Over {
    metres(ruled(smooth(&moved(LIP, LIP_TOP)), smooth(&LIP)))
}
pub fn band_back() -> Over {
    metres(ruled(round_back(add(BAND[6], BAND_IN)), round_back(add(LIP[6], BAND_LOW))))
}
pub fn lip_back() -> Over {
    metres(ruled(round_back(add(LIP[6], LIP_TOP)), round_back(LIP[6])))
}
pub fn wing_fore() -> Over {
    metres(between(straight(WING_FRONT[0], WING_SEAM[0]), smooth(&WING_FOOT), smooth(&WING_FRONT), smooth(&WING_SEAM)))
}
pub fn wing_aft() -> Over {
    let top = moved(LIP, [-0.1, 0.05, 0.0]);
    metres(between(smooth(&top), smooth(&WING_AFT), smooth(&moved(WING_SEAM, [0.0, 0.0, -0.05])), straight(top[6], WING_AFT[5])))
}
/// A long knuckle between the brow's foot and the wing's edge.
pub fn hinge() -> Over {
    metres(Box::new(|u, v| {
        let (a, b) = (mix(BROW[BROW.len() - 1], BROW_FOOT, u), mix(WING_FRONT[0], WING_SEAM[0], u));
        let p = mix(a, b, v);
        [p[0] + sin(PI * v) * 0.07 * (1.0 - 0.6 * u), p[1], p[2]]
    }))
}
/// The side before the wing: round, fuller to the hinge, as a barrel the wing's front edge goes on from.
pub fn side() -> Over {
    let over = between(smooth(&SIDE_IN), smooth(&SIDE_FOOT), smooth(&SIDE_SEAM), straight(SIDE_IN[3], SIDE_FOOT[5]));
    metres(Box::new(move |u, v| add(over(u, v), mul([0.62, 0.35, 0.70], 0.10 * sin(PI * v) * (3.0 * u).min(1.0)))))
}
/// How round the wing's front edge is at the hinge; how much thinner by its tip.
const ROLL: P2 = [0.11, 0.55];
fn roll(v: f64) -> f64 {
    ROLL[0] * (1.0 - ROLL[1] * v)
}
/// How thick the fore half of a wing is, in shares of it: as its front edge there, thin from a third of the way aft; the aft one, its sheath.
pub fn thick_fore(u: f64, v: f64) -> f64 {
    let by = (1.0 - u / 0.3).max(0.0);
    0.05 + (2.0 * roll(v) - 0.05) * by * by + 0.25 * u * (1.0 - u) * v * (1.0 - v)
}
pub fn thick_aft(u: f64, v: f64) -> f64 {
    EDGE_AFT + 0.8 * u * (1.0 - u) * v * (1.0 - v) * (1.6 - v)
}
pub const EDGE_AFT: f64 = 0.12;
/// The wing's front edge so far along it: where, the way out of its face there, the way fore of it, the way along it.
fn wing_edge_at(edge: &Line, over: &Over, u: f64) -> [V3; 4] {
    let e = 0.01;
    let p = edge.at(u);
    let along = unit(sub(edge.at((u + e).min(1.0)), edge.at((u - e).max(0.0))));
    let within = sub(told(over(0.03, u)), p);
    let up = unit(cross(within, along));
    let up = if up[1] < 0.0 { mul(up, -1.0) } else { up };
    let fore = unit(cross(up, along));
    [p, up, if dot(fore, within) > 0.0 { mul(fore, -1.0) } else { fore }, along]
}
/// The wing's front edge, rolled under: along it from the hinge to the tip, then round it from its face to its underside.
pub fn wing_roll() -> Over {
    let (edge, over) = (Line::through(&WING_FRONT), wing_fore());
    metres(Box::new(move |u, v| {
        let ([p, up, fore, _], r, a) = (wing_edge_at(&edge, &over, u), roll(u), PI * v);
        add(p, add(mul(up, r * (cos(a) - 1.0)), mul(fore, r * sin(a))))
    }))
}
/// What closes an end of that roll: the hinge's (0) or the tip's (1).
pub fn wing_roll_end(end: f64) -> Over {
    let over = wing_roll();
    Box::new(move |u, v| mix(mix(over(end, 0.0), over(end, 1.0), u), over(end, u), v))
}
/// An edge of the fore half, over all its thickness: along the hinge (0) or along its foot (1).
pub fn wing_edge(end: f64) -> Over {
    let over = wing_fore();
    Box::new(move |u, v| {
        let (e, a, b) = (0.004, u.clamp(0.01, 0.99), end.clamp(0.01, 0.99));
        let n = unit(cross(sub(over(a + e, b), over(a - e, b)), sub(over(a, b + e), over(a, b - e))));
        let n = if n[0] < 0.0 { mul(n, -1.0) } else { n };
        sub(over(u, end), mul(n, thick_fore(u, end) * SCALE * v))
    })
}
/// The dark ring round that roll by the hinge: round it, then along it, in three faces.
pub fn ring() -> Over {
    let [p, up, fore, along] = wing_edge_at(&Line::through(&WING_FRONT), &wing_fore(), 0.045);
    let r = roll(0.045);
    metres(Box::new(move |u, v| {
        let k = ((v * 3.0) as usize).min(2);
        let of = [[0.98, -0.075], [1.16, -0.05], [1.16, 0.05], [0.98, 0.075]];
        let [far, by] = [0, 1].map(|n| of[k][n] + (of[k + 1][n] - of[k][n]) * (v * 3.0 - k as f64));
        let a = 2.0 * PI * u;
        add(add(p, mul(up, r * (far * cos(a) - 1.0))), add(mul(fore, r * far * sin(a)), mul(along, by)))
    }))
}
/// The nose: along it from its tip aft, round it from its top's middle to its foot's.
pub fn nose() -> Over {
    let round = |[z, wide, at, top, foot, over, under]: [f64; 7], v: f64| {
        let (a, far, e) = if v < 0.5 { (v * PI, top, 2.0 / over) } else { (PI - v * PI, foot, 2.0 / under) };
        [wide * power(sin(a).max(0.0), e), at + (far - at) * power(cos(a).max(0.0), e), z]
    };
    // (Its line along the ship at the last few shares round it, kept: a net and a search ask for the same ones again and again.)
    let kept: RefCell<Vec<(f64, Line)>> = RefCell::default();
    metres(Box::new(move |u, v| {
        let mut kept = kept.borrow_mut();
        let k = kept.iter().position(|(at, _)| *at == v).unwrap_or_else(|| {
            if kept.len() == KEPT {
                kept.remove(0);
            }
            kept.push((v, Line::through(&NOSE.map(|s| lain(turned(round(s, v)), NOSE_LOW)))));
            kept.len() - 1
        });
        kept[k].1.at(power(u, TO_TIP))
    }))
}
/// What closes the way in between that roof and the brow, which hangs out over it by its middle: set back under the brow's edge, from within that down into the roof.
pub fn neck() -> [[V3; 4]; 3] {
    let plates = [[ROOF_FORE, ROOF_AFT, ROOF_OUT], [ROOF_AFT, ROOF_OUT_AFT, ROOF_OUT]];
    let roof = |x: f64, z: f64| {
        plates.map(|[a, b, c]| (a, unit(cross(sub(b, a), sub(c, a))))).map(|(a, n)| a[1] - (n[0] * (x - a[0]) + n[2] * (z - a[2])) / n[1]).into_iter().fold(f64::MAX, f64::min)
    };
    [0, 1, 2].map(|k| {
        let [a, b] = [BROW[k], BROW[k + 1]].map(|[x, y, z]| [x, y + 0.02, z - 0.14]);
        [a, b, [b[0], roof(b[0], b[2]) - 0.03, b[2]], [a[0], roof(a[0], a[2]) - 0.03, a[2]]].map(placed)
    })
}
/// A flat face, told as its fore edge's top and foot, then its aft edge's.
fn flat(a: V3, b: V3, c: V3, d: V3) -> Over {
    metres(ruled(straight(a, b), straight(c, d)))
}
/// Its roof, port's half: two flat plates, m, that meet in one line from the windshield's outer corner to the brow's middle; the second goes down to its side under the brow.
pub fn roof() -> [[V3; 3]; 2] {
    [[ROOF_FORE, ROOF_AFT, ROOF_OUT], [ROOF_AFT, ROOF_OUT_AFT, ROOF_OUT]].map(|c| c.map(placed))
}
pub fn shield() -> Over {
    flat(PANE[0], PANE[3], PANE[1], PANE[2])
}
/// The corners of its pane so deep in.
pub fn pane_in(deep: f64) -> [V3; 4] {
    let way = unit(cross(sub(PANE[1], PANE[0]), sub(PANE[3], PANE[0])));
    PANE.map(|p| add(p, mul(way, if way[1] > 0.0 { -deep } else { deep })))
}
/// What frames it, port's half, each by its corners and a place it faces, m: under its roof's edge, the post between its two panes, its frame's side; the slope from its foot to the
/// canopy's point, the strip under that.
pub fn framing() -> [(Vec<V3>, V3); 5] {
    let [head, sill, low, out] = PANE;
    [
        (vec![ROOF_FORE, ROOF_OUT, out, head], [0.3, -2.0, 9.0]),
        (vec![ROOF_FORE, head, sill, PANE_FOOT], [5.0, 0.5, 6.5]),
        (vec![ROOF_OUT, SHIELD_OUT, low, out], [-5.0, 0.3, 6.2]),
        (vec![PANE_FOOT, POINT, SHIELD_OUT, low], [0.5, 5.0, 9.0]),
        (vec![SHIELD_OUT, POINT, SHIELD_LOW], [4.0, 0.5, 9.0]),
    ]
    .map(|(c, to)| (c.into_iter().map(placed).collect(), placed(to)))
}
/// Its side's two plates, each flat, with the window in it: their corners, m, the top's and then the foot's, a window's each beside its plate's. They meet in one line, from
/// the roof's corner down to the nose.
pub fn sides() -> [[[V3; 4]; 2]; 2] {
    [[[SHIELD_OUT, ROOF_OUT, SIDE_LOW, SHIELD_LOW], SIDE_PANE], [[ROOF_OUT, ROOF_OUT_AFT, SIDE_LOW_AFT, SIDE_LOW], SIDE_PANE_AFT]].map(|plate| plate.map(|c| c.map(placed)))
}
/// What goes on from its foot, down into the nose: along each of that foot's three straight lines, from its point aft.
pub fn apron() -> [Over; 3] {
    // (Its aft end's outward, for the pod room is within, and lower, as the nose falls away there.)
    let foot = |p: V3| add(p, if p == SIDE_LOW_AFT { [0.16, -0.2, -0.1] } else { [-0.02 * p[0].min(1.0), -0.12, -0.03] });
    [[POINT, SHIELD_LOW], [SHIELD_LOW, SIDE_LOW], [SIDE_LOW, SIDE_LOW_AFT]].map(|[a, b]| metres(ruled(straight(a, b), straight(foot(a), foot(b)))))
}
/// Where the nose is open under the canopy, for the room: a hand's breadth within its foot, then under the brow, as far aft as the nose goes.
pub const OPEN: [V3; 6] = tips([[0.0, -0.11, 7.45], [0.58, -0.05, 6.62], [1.33, -0.02, 4.35], [1.42, 0.16, 3.2], [1.56, 0.12, 2.58], [2.1, -0.4, 2.44]], WHOLE);
/// And under the side and the hull: from there down the seam with the side before the wing, `LAPS` aft of it, in along its foot, then fore within the pan, over which the cockpit's floor is.
pub const OPEN_LOW: [V3; 11] = tips(
    [
        [2.23, -0.55, 2.31],
        [2.25, -0.63, 2.33],
        [2.25, -0.76, 2.77],
        [2.23, -0.93, 3.25],
        [2.27, -1.20, 3.52],
        [1.52, -1.29, 3.55],
        [1.27, -1.19, 4.4],
        [1.09, -1.08, 5.3],
        [0.82, -1.02, 5.85],
        [0.30, -0.98, 6.4],
        [0.0, -0.98, 6.43],
    ],
    WHOLE,
);
/// The side's windows' corners, in its plates' planes, the top's fore and aft, the foot's aft and fore: the narrow one, the four-cornered one behind it.
const SIDE_PANE: [V3; 4] = tips([[0.711, 0.147, 6.275], [0.973, 0.698, 4.988], [1.278, 0.162, 4.575], [0.761, 0.066, 6.200]], WHOLE);
const SIDE_PANE_AFT: [V3; 4] = tips([[1.012, 0.770, 4.706], [1.187, 0.748, 3.481], [1.494, 0.256, 2.842], [1.356, 0.163, 4.181]], WHOLE);
/// The nose's gold: its upper line, then aft along the seam with the side before the wing; its foot, along the nose's rim.
pub const NOSE_GOLD: [V3; 9] = tips(
    [
        [1.298, -0.642, 6.795],
        [1.387, -0.687, 6.194],
        [1.515, -0.707, 5.598],
        [1.665, -0.708, 5.006],
        [1.828, -0.694, 4.4],
        [1.983, -0.672, 3.801],
        [2.117, -0.647, 3.197],
        [2.171, -0.636, 2.897],
        [2.24, -0.62, 2.36],
    ],
    WHOLE,
);
pub const NOSE_SEAM: [V3; 4] = tips([[2.24, -0.62, 2.36], [2.25, -0.76, 2.82], [2.23, -0.93, 3.30], [2.262, -1.205, 3.57]], WHOLE);
pub const NOSE_FOOT: [V3; 7] =
    tips([[2.262, -1.205, 3.57], [2.041, -1.104, 4.397], [1.87, -1.028, 4.999], [1.69, -0.95, 5.599], [1.499, -0.868, 6.205], [1.401, -0.827, 6.505], [1.336, -0.8, 6.7]], WHOLE);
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
