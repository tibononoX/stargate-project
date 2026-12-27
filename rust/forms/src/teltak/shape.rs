//! The Tel'tak's measures, its port half: the lines its sheets are stretched between, as five of the owner's pictures give them, their cameras worked out
//! from 43 points of the ship seen in several of them (docs/TELTAK_PLAN.md, "Measured"). In the pictures' own unit; `placed` makes metres of it.
use super::line::{Along, Line, Over, between, mix, ruled, smooth, straight};
use crate::jumper::V3;
use crate::jumper::mesh::{add, cross, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use base::sums::power;
use std::cell::RefCell;
use std::f64::consts::PI;

/// Metres in the pictures' unit: 18 m from its nose to its back, by the people and the hatch in the show's stills. Its size is this number alone.
pub const SCALE: f64 = 0.97;
/// What is at the middle of its own frame, its foot (its wings' lowest) at 0, in that unit.
const FOOT: f64 = -3.3;
const MIDDLE: f64 = -1.15;
pub fn placed(p: V3) -> V3 {
    [p[0] * SCALE, (p[1] - FOOT) * SCALE, (p[2] - MIDDLE) * SCALE]
}
/// A place told in m, back in the pictures' unit.
pub(super) fn told(p: V3) -> V3 {
    [p[0] / SCALE, p[1] / SCALE + FOOT, p[2] / SCALE + MIDDLE]
}
pub(super) fn metres(over: Over) -> Over {
    Box::new(move |u, v| placed(over(u, v)))
}

/// The rear shell's front edge, from the ridge down to the band.
const FRONT: [V3; 15] = [
    [0.0, 2.9, 1.98],
    [0.23, 2.87, 1.66],
    [0.46, 2.77, 1.33],
    [0.66, 2.62, 1.06],
    [0.87, 2.4, 0.83],
    [1.09, 2.12, 0.62],
    [1.31, 1.77, 0.43],
    [1.52, 1.43, 0.27],
    [1.75, 1.02, 0.09],
    [2.0, 0.62, -0.13],
    [2.28, 0.26, -0.39],
    [2.56, -0.05, -0.68],
    [2.86, -0.34, -0.99],
    [3.22, -0.68, -1.34],
    [3.58, -1.03, -1.7],
];
/// The gold band's upper edge, from there aft; the lip under it; the ridge from the top down to the back corner.
const BAND: [V3; 7] = [[3.58, -1.03, -1.7], [3.86, -1.04, -2.62], [4.19, -1.04, -3.61], [4.45, -1.04, -4.68], [4.6, -1.04, -5.7], [4.65, -1.03, -6.7], [4.63, -1.03, -7.66]];
pub(super) const LIP: [V3; 7] = [[4.1, -1.6, -2.07], [4.35, -1.62, -3.0], [4.6, -1.63, -4.03], [4.86, -1.63, -5.07], [5.0, -1.62, -6.1], [5.02, -1.62, -7.1], [4.92, -1.62, -8.03]];
const RIDGE: [V3; 8] =
    [[0.0, 5.6, -3.88], [0.8, 4.46, -4.57], [1.5, 3.5, -5.13], [2.07, 2.78, -5.52], [2.85, 1.72, -6.1], [3.6, 0.62, -6.72], [4.2, -0.32, -7.26], [4.63, -1.03, -7.66]];
/// The brow's front edge, from its middle down to the hinge; its middle, from under the shell to that edge.
const BROW: [V3; 13] = [
    [0.0, 1.72, 4.5],
    [0.2, 1.66, 4.42],
    [0.45, 1.5, 4.17],
    [0.75, 1.22, 3.8],
    [1.05, 0.93, 3.5],
    [1.35, 0.65, 3.23],
    [1.65, 0.32, 3.0],
    [1.95, 0.03, 2.76],
    [2.28, -0.3, 2.45],
    [2.68, -0.65, 2.19],
    [3.15, -1.03, 1.86],
    [3.5, -1.35, 1.54],
    [3.83, -1.57, 1.3],
];
const BROW_MIDDLE: [V3; 6] = [[0.0, 2.6, 1.98], [0.0, 2.54, 2.48], [0.0, 2.39, 3.16], [0.0, 2.17, 3.71], [0.0, 1.92, 4.2], [0.0, 1.72, 4.5]];
const BROW_FOOT: V3 = [4.05, -1.6, -2.1];
/// The wing: its front edge out from the hinge, its lower edge aft, the seam between its two leaves, its aft edge back to the corner.
const WING_FRONT: [V3; 7] = [[3.86, -1.83, 1.57], [4.25, -2.03, 1.29], [4.71, -2.28, 1.0], [5.1, -2.48, 0.84], [5.42, -2.68, 0.83], [5.64, -2.86, 0.98], [5.8, -3.05, 1.07]];
const WING_FOOT: [V3; 5] = [[5.8, -3.05, 1.07], [5.83, -3.17, 0.5], [5.8, -3.25, -0.8], [5.82, -3.27, -2.0], [5.85, -3.28, -2.98]];
const WING_SEAM: [V3; 6] = [[4.1, -1.62, -2.1], [4.5, -1.83, -2.38], [4.99, -2.19, -2.68], [5.43, -2.56, -2.91], [5.7, -2.93, -2.98], [5.85, -3.28, -2.98]];
const WING_AFT: [V3; 6] = [[5.85, -3.28, -3.04], [5.88, -3.05, -3.9], [5.66, -2.8, -5.2], [5.46, -2.42, -6.26], [5.28, -2.06, -7.0], [4.95, -1.7, -7.85]];
/// The side before the wing, under the brow: its seam with the nose, its lower edge back to the hinge, where it goes in under the brow.
pub(super) const SIDE_SEAM: [V3; 5] = [[2.28, -0.3, 1.9], [2.28, -0.63, 2.41], [2.28, -0.76, 2.85], [2.28, -0.93, 3.34], [2.28, -1.21, 3.59]];
const SIDE_FOOT: [V3; 6] = [[2.28, -1.21, 3.59], [2.54, -1.32, 2.97], [2.94, -1.47, 2.5], [3.32, -1.63, 2.12], [3.6, -1.76, 1.83], [3.86, -1.83, 1.57]];
const SIDE_IN: [V3; 4] = [[2.28, -0.3, 1.9], [2.85, -0.97, 1.5], [3.3, -1.5, 1.0], [3.62, -1.76, 0.8]];
/// The nose, a section every so far from its tip aft: how far along, its half width, how high that is, its top, its foot.
const NOSE: [[f64; 5]; 11] = [
    [7.98, 0.0, -0.6, -0.6, -0.6],
    [7.95, 0.45, -0.6, -0.46, -0.73],
    [7.83, 0.78, -0.61, -0.35, -0.81],
    [7.55, 1.0, -0.64, -0.22, -0.9],
    [7.1, 1.18, -0.7, -0.1, -1.0],
    [6.5, 1.38, -0.78, -0.03, -1.09],
    [5.6, 1.68, -0.88, 0.0, -1.18],
    [4.6, 1.97, -0.95, 0.02, -1.2],
    [3.6, 2.28, -0.95, 0.05, -1.12],
    [2.4, 2.28, -0.75, 0.1, -1.05],
    [1.4, 2.28, -0.65, 0.1, -1.05],
];
/// How much closer its net is towards its tip, where it bends the most.
pub const TO_TIP: f64 = 1.5;
/// How many of its lines along the ship are kept.
const KEPT: usize = 12;
/// How square its section is (2: an ellipse).
const SQUARE: f64 = 2.6;
/// The canopy's corners: its roof's fore end and aft end on the middle, the windshield's foot there, the point of the facet under it; the windshield's lower
/// outer corner, the roof's two outer corners, the side's lower corners where its two faces part and well under the brow.
const ROOF_FORE: V3 = [0.0, 0.86, 6.07];
const ROOF_AFT: V3 = [0.0, 1.886, 2.94];
const SHIELD_FOOT: V3 = [0.0, 0.29, 6.7];
const FACET: V3 = [0.0, -0.2, 7.42];
const SHIELD_OUT: V3 = [0.53, 0.0, 6.8];
const ROOF_OUT: V3 = [0.74, 0.81, 5.15];
const ROOF_OUT_AFT: V3 = [0.936, 1.244, 2.7];
/// The corner of its foot under the windshield's outer one: let into the nose, as all its foot is.
const SHIELD_LOW: V3 = [0.57, -0.13, 6.82];
const SIDE_LOW: V3 = [1.31, 0.03, 4.43];
const SIDE_LOW_AFT: V3 = [1.835, 0.24, 1.91];
/// How much further aft the back's middle is than its corners, and how squarely it bends round to them.
const BULGE: f64 = 1.72;
const BENDS: f64 = 3.6;
/// The plane the hull is cut in either side: the brow's seam, the nose's.
pub const CUT: f64 = 2.28;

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
pub fn side() -> Over {
    metres(between(smooth(&SIDE_IN), smooth(&SIDE_FOOT), smooth(&SIDE_SEAM), straight(SIDE_IN[3], SIDE_FOOT[5])))
}
/// The nose: along it from its tip aft, round it from its top's middle to its foot's.
pub fn nose() -> Over {
    let round = |[z, wide, at, top, foot]: [f64; 5], v: f64| {
        let e = 2.0 / SQUARE;
        let (a, far) = if v < 0.5 { (v * PI, top) } else { (PI - v * PI, foot) };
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
            kept.push((v, Line::through(&NOSE.map(|s| round(s, v)))));
            kept.len() - 1
        });
        kept[k].1.at(power(u, TO_TIP))
    }))
}
/// The canopy's flat faces, each told as its fore edge's top and foot, then its aft edge's: its roof, its windshield, the facet under it, its side's two; the
/// apron from its foot down into the nose.
fn flat(a: V3, b: V3, c: V3, d: V3) -> Over {
    metres(ruled(straight(a, b), straight(c, d)))
}
pub fn roof() -> Over {
    flat(ROOF_FORE, ROOF_AFT, ROOF_OUT, ROOF_OUT_AFT)
}
pub fn shield() -> Over {
    flat(ROOF_FORE, ROOF_OUT, SHIELD_FOOT, SHIELD_OUT)
}
/// The corners of its frame's inner side, port, in the unit: its top on the middle, its top and its foot outward.
pub fn shield_in(deep: f64) -> [V3; 3] {
    let n = unit(cross(sub(SHIELD_OUT, ROOF_FORE), sub(ROOF_OUT, ROOF_FORE)));
    [ROOF_FORE, ROOF_OUT, SHIELD_OUT].map(|p| sub(p, mul(n, deep / SCALE)))
}
pub fn facet() -> Over {
    flat(SHIELD_FOOT, SHIELD_OUT, FACET, SHIELD_LOW)
}
pub fn side_fore() -> Over {
    flat(SHIELD_OUT, ROOF_OUT, SHIELD_LOW, SIDE_LOW)
}
pub fn side_aft() -> Over {
    flat(ROOF_OUT, ROOF_OUT_AFT, SIDE_LOW, SIDE_LOW_AFT)
}
pub fn apron() -> Over {
    // (Its aft end's outward: the pod room is within.)
    let foot = |p: V3| add(p, if p == SIDE_LOW_AFT { [0.14, -0.25, -0.1] } else { [-0.03, -0.25, -0.1] });
    metres(Box::new(move |u, v| {
        let line = [FACET, SHIELD_LOW, SIDE_LOW, SIDE_LOW_AFT];
        let k = if u < 0.2 {
            0
        } else if u < 0.6 {
            1
        } else {
            2
        };
        let t = (u - [0.0, 0.2, 0.6][k]) / [0.2, 0.4, 0.4][k];
        mix(mix(line[k], line[k + 1], t), mix(foot(line[k]), foot(line[k + 1]), t), v)
    }))
}
/// Where the nose is open under the canopy, for the room: a hand's breadth within its foot, then under the brow, as far aft as the nose goes.
pub const OPEN: [V3; 6] = [[0.0, -0.13, 7.2], [0.46, -0.06, 6.72], [1.2, 0.0, 4.43], [1.55, 0.0, 3.0], [1.95, -0.1, 2.55], [2.2, -0.3, 2.44]];
/// And under the side and the hull, where the hold's corner is: from there down the seam with the side before the wing, then in along its foot.
pub const OPEN_LOW: [V3; 6] = [[2.28, -0.45, 2.41], [2.28, -0.63, 2.43], [2.28, -0.76, 2.88], [2.28, -0.93, 3.37], [2.15, -1.06, 3.55], [0.0, -1.11, 3.57]];
/// The windows' corners, as seen in the pictures: port's half of the windshield, the side's three-cornered one, the four-cornered one behind it.
pub const SHIELD_PANE: [V3; 4] = [[0.05, 0.56, 6.02], [0.06, 0.33, 6.63], [0.43, 0.15, 6.55], [0.55, 0.62, 5.54]];
pub const SIDE_PANE: [V3; 3] = [[0.56, 0.10, 6.32], [0.77, 0.65, 5.14], [1.14, 0.18, 4.70]];
pub const SIDE_PANE_AFT: [V3; 4] = [[0.80, 0.76, 4.86], [1.19, 0.18, 4.28], [1.48, 0.26, 2.91], [0.84, 1.04, 3.58]];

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
