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
pub const SCALE: f64 = 1.32;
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
/// How far under that side's fore edge the nose goes on.
pub(super) const LAPS: f64 = 0.10;
const SIDE_FOOT: [V3; 6] = [[2.28, -1.21, 3.59], [2.54, -1.32, 2.97], [2.94, -1.47, 2.5], [3.32, -1.63, 2.12], [3.6, -1.76, 1.83], [3.86, -1.83, 1.57]];
const SIDE_IN: [V3; 4] = [[2.28, -0.3, 1.9], [2.85, -0.97, 1.5], [3.3, -1.5, 1.0], [3.62, -1.76, 0.8]];
/// The nose, a section every so far from its tip aft: how far along, its half width at its rim, how high that is, its top, its foot, how square it is over its rim and
/// under it (1: straight from one to the other, 2: an ellipse). Its sides go straight down from its canopy to a rim low on it, flat underneath; under its canopy its top is not there.
const NOSE: [[f64; 7]; 13] = [
    [8.0, 0.0, -0.485, -0.485, -0.485, 2.0, 2.0],
    [7.97, 0.42, -0.50, -0.39, -0.575, 2.0, 2.0],
    [7.86, 0.79, -0.625, -0.275, -0.70, 2.0, 2.3],
    [7.6, 0.95, -0.715, -0.165, -0.828, 2.0, 2.4],
    [7.1, 1.185, -0.76, -0.048, -0.912, 2.0, 2.4],
    [6.7, 1.32, -0.80, 0.03, -0.955, 2.0, 2.6],
    [6.2, 1.474, -0.895, 0.21, -0.989, 1.596, 3.0],
    [5.6, 1.691, -0.96, 0.747, -1.04, 1.154, 3.4],
    [5.0, 1.878, -1.033, 1.447, -1.113, 1.015, 3.4],
    [4.4, 2.054, -1.113, 1.282, -1.193, 1.175, 3.4],
    [3.7, 2.253, -1.213, 1.342, -1.293, 1.257, 3.4],
    [2.7, 2.47, -1.32, 1.105, -1.40, 1.541, 3.4],
    [1.4, 2.47, -1.32, 1.105, -1.40, 1.541, 3.4],
];
/// How much closer its net is towards its tip, where it bends the most.
pub const TO_TIP: f64 = 1.5;
/// How many of its lines along the ship are kept.
const KEPT: usize = 12;
/// The canopy's corners: its roof's fore end and aft end on the middle, its outer ones; the point it ends in, far down the nose; its frame's lower corner beside the
/// windshield, and that corner's foot on the nose; its side's lower ones, on the nose too, where its two faces part and well under the brow.
const ROOF_FORE: V3 = [0.0, 0.852, 6.07];
const ROOF_AFT: V3 = [0.0, 1.886, 2.94];
const ROOF_OUT: V3 = [0.738, 0.803, 5.13];
const ROOF_OUT_AFT: V3 = [0.936, 1.244, 2.7];
const POINT: V3 = [0.0, -0.148, 7.667];
const SHIELD_OUT: V3 = [0.517, 0.077, 6.813];
const SHIELD_LOW: V3 = [0.579, -0.038, 6.693];
const SIDE_LOW: V3 = [1.299, 0.032, 4.405];
const SIDE_LOW_AFT: V3 = [1.835, 0.24, 1.91];
/// Port's half of the windshield, set back under its roof's edge: its top and its foot by the post, its foot and its top outward, all in one plane; its foot's middle.
const PANE: [V3; 4] = [[0.039, 0.555, 6.037], [0.078, 0.29, 6.683], [0.457, 0.20, 6.579], [0.527, 0.608, 5.476]];
const PANE_FOOT: V3 = [0.0, 0.308, 6.704];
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
            kept.push((v, Line::through(&NOSE.map(|s| round(s, v)))));
            kept.len() - 1
        });
        kept[k].1.at(power(u, TO_TIP))
    }))
}
/// The canopy's flat faces, each told as its fore edge's top and foot, then its aft edge's: its roof, its windshield, its side's two; the apron from its foot down
/// into the nose.
fn flat(a: V3, b: V3, c: V3, d: V3) -> Over {
    metres(ruled(straight(a, b), straight(c, d)))
}
pub fn roof() -> Over {
    flat(ROOF_FORE, ROOF_AFT, ROOF_OUT, ROOF_OUT_AFT)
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
pub fn side_fore() -> Over {
    flat(SHIELD_OUT, ROOF_OUT, SHIELD_LOW, SIDE_LOW)
}
pub fn side_aft() -> Over {
    flat(ROOF_OUT, ROOF_OUT_AFT, SIDE_LOW, SIDE_LOW_AFT)
}
pub fn apron() -> Over {
    // (Its aft end's outward, for the pod room is within, and lower, as the nose falls away there.)
    let foot = |p: V3| add(p, if p == SIDE_LOW_AFT { [0.14, -0.5, -0.1] } else { [-0.05 * p[0].min(1.0), -0.12, -0.03] });
    metres(Box::new(move |u, v| {
        let line = [POINT, SHIELD_LOW, SIDE_LOW, SIDE_LOW_AFT];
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
pub const OPEN: [V3; 6] = [[0.0, -0.11, 7.45], [0.44, 0.0, 6.70], [1.2, 0.13, 4.43], [1.46, 0.24, 3.2], [1.60, 0.12, 2.58], [2.1, -0.4, 2.44]];
/// And under the side and the hull: from there down the seam with the side before the wing, `LAPS` aft of it, in along its foot, then fore within the pan, over which the cockpit's floor is.
pub const OPEN_LOW: [V3; 11] = [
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
];
/// The side's windows' corners: the narrow one, the four-cornered one behind it.
pub const SIDE_PANE: [V3; 4] = [[0.59, 0.143, 6.355], [0.78, 0.663, 5.16], [1.137, 0.188, 4.679], [0.732, 0.097, 6.299]];
pub const SIDE_PANE_AFT: [V3; 4] = [[0.813, 0.764, 4.879], [1.25, 0.196, 4.278], [1.454, 0.278, 2.872], [0.813, 1.028, 3.543]];
/// The nose's gold: its upper line, then aft along the seam with the side before the wing; its foot, along the nose's rim.
pub const NOSE_GOLD: [V3; 9] = [
    [1.298, -0.642, 6.795],
    [1.413, -0.682, 6.2],
    [1.526, -0.708, 5.6],
    [1.639, -0.712, 5.0],
    [1.823, -0.693, 4.4],
    [1.974, -0.673, 3.8],
    [2.131, -0.646, 3.2],
    [2.19, -0.635, 2.9],
    [2.24, -0.62, 2.36],
];
pub const NOSE_SEAM: [V3; 4] = [[2.24, -0.62, 2.36], [2.25, -0.76, 2.82], [2.23, -0.93, 3.30], [2.262, -1.205, 3.57]];
pub const NOSE_FOOT: [V3; 7] =
    [[2.262, -1.205, 3.57], [2.054, -1.10, 4.4], [1.878, -1.02, 5.0], [1.691, -0.95, 5.6], [1.474, -0.885, 6.2], [1.38, -0.835, 6.5], [1.336, -0.80, 6.70]];
/// Where its blue tip ends: from its top's middle out and aft to its rim, then under it.
pub const NOSE_BLUE: [V3; 13] = [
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
];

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
