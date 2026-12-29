//! The puddle jumper's windshield (today's `ships/windshield.ts`): its glass, its frame standing out of the face, the glyphs raised on that all round
//! (drawn as a picture: their outlines are here, `glyph_outlines`; the picture of them is the drawing's to make). On the face's plane, across (m, its
//! port side +) and up it (m). Sums in today's order.
pub mod glyphs;

use super::laid::{Worn, every};
use super::mesh::{Corner, How, Mesh, colour, cross, dot, mat, mul, sub, unit, with_hole};
use super::relief::Surface;
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use glyphs::{GLYPHS, SCREWS, STEM};
use std::f64::consts::PI;

/// A smooth line through points (Catmull and Rom's), each stretch of it in so many pieces (today's: 4 unless said).
pub fn smooth(pts: &[P2], n: usize) -> Vec<P2> {
    let at = |i: i64| pts[i.clamp(0, pts.len() as i64 - 1) as usize];
    let mut out = vec![pts[0]];
    for i in 0..pts.len() as i64 - 1 {
        for k in 1..=n {
            let t = k as f64 / n as f64;
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let on =
                |j: usize| 0.5 * (2.0 * b[j] + (c[j] - a[j]) * t + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t);
            out.push([on(0), on(1)]);
        }
    }
    out
}

/// The opening, from its starboard lower corner round by its foot: its foot stepped twice, its head too, its upper corners round (today's `GLASS`).
pub fn glass() -> Vec<P2> {
    let mut out: Vec<P2> =
        vec![[-1.11, 1.975], [-0.985, 1.875], [-0.76, 1.88], [-0.7, 1.945], [-0.245, 1.945], [-0.065, 1.79], [0.17, 1.785], [0.27, 1.895], [0.955, 1.895], [1.1, 2.03]];
    out.extend(smooth(&[[1.1, 2.45], [1.085, 2.7], [1.04, 2.92], [0.96, 3.13], [0.83, 3.32], [0.69, 3.46], [0.555, 3.55]], 4));
    out.extend([[0.29, 3.55], [0.237, 3.59], [-0.11, 3.59], [-0.235, 3.485], [-0.43, 3.485]]);
    out.extend(smooth(&[[-0.55, 3.575], [-0.7, 3.485], [-0.85, 3.34], [-0.97, 3.16], [-1.06, 2.95], [-1.1, 2.73], [-1.11, 2.45]], 4));
    out
}
/// Its frame's outer edge, the same way round (today's `FRAME`).
pub fn frame() -> Vec<P2> {
    let mut out: Vec<P2> =
        vec![[-1.245, 1.9], [-1.03, 1.72], [-0.685, 1.725], [-0.63, 1.785], [-0.265, 1.775], [-0.04, 1.62], [0.245, 1.625], [0.34, 1.74], [0.99, 1.755], [1.245, 1.985]];
    out.extend(smooth(&[[1.245, 2.55], [1.23, 2.78], [1.175, 3.02], [1.07, 3.25], [0.92, 3.45], [0.72, 3.62], [0.46, 3.735]], 4));
    out.extend([[-0.1, 3.735], [-0.2, 3.645], [-0.465, 3.645]]);
    out.extend(smooth(&[[-0.55, 3.72], [-0.72, 3.65], [-0.9, 3.51], [-1.06, 3.33], [-1.18, 3.08], [-1.235, 2.82], [-1.245, 2.55]], 4));
    out
}
/// How far out of the face the frame stands; how far the glyphs stand out of it.
const UP: f64 = 0.03;
pub const GLYPH_UP: f64 = 0.006;
/// Four rings among the glyphs, six-sided, each with a blob in it: where, how big, how far turned (degrees).
const RINGS: [(P2, f64, f64); 4] = [([-1.162, 2.352], 0.054, 90.0), ([1.169, 2.692], 0.052, 90.0), ([-0.745, 3.552], 0.05, 35.0), ([0.735, 3.502], 0.05, -40.0)];
const RING_WIDE: f64 = 0.013;
/// Its pane, 6 cm thick (the owner, 2026-12-29: "the jumper's windshield lacks thickness"): how far behind the plate its inner face is, that the HUD is drawn on; its outer one, two centimetres
/// under its frame's face, as the show's; how far back its opening goes in the plate, past the seal, inside of which it is the cabin's.
pub const PANE: f64 = 0.05;
const OUTER: f64 = -0.01;
pub const BEHIND: f64 = PANE + 0.012;

/// A six-sided ring's outline, about a place, so big, so far turned (degrees), squashed across so much.
fn six([x, v]: P2, r: f64, turn: f64, flat: f64) -> Vec<P2> {
    let (c, s) = (cos((turn * PI) / 180.0), sin((turn * PI) / 180.0));
    (0..6)
        .map(|k| {
            let (a, b) = (r * cos((f64::from(k) * PI) / 3.0), r * flat * sin((f64::from(k) * PI) / 3.0));
            [x + a * c - b * s, v + a * s + b * c]
        })
        .collect()
}
/// A glyph raised on the frame: its outline, and the hole in it, for a ring.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub outline: Vec<P2>,
    pub hole: Option<Vec<P2>>,
}
/// Every glyph raised on the frame: the shapes, the stems, the rings and the blobs in them.
pub fn glyph_outlines() -> Vec<Glyph> {
    let mut all: Vec<Glyph> = GLYPHS.iter().chain(STEM).map(|o| Glyph { outline: o.to_vec(), hole: None }).collect();
    for (at, r, turn) in RINGS {
        let (c, s) = (cos((turn * PI) / 180.0), sin((turn * PI) / 180.0));
        all.push(Glyph { outline: six(at, r, turn, 1.0), hole: Some(six(at, r - RING_WIDE, turn, 1.0)) });
        all.push(Glyph { outline: six([at[0] - 0.02 * c, at[1] - 0.02 * s], 0.013, turn + 90.0, 0.5), hole: None });
    }
    all
}
/// The edge of a thick pane as one sees it in the glass itself, from the corners of its inner face to those of its outer one, facing `middle`; it tells how far in from the outer face each place of
/// it is, and how thick the pane is, m: what is further in is the seal it is set in.
pub fn edge(mesh: &Mesh, [inner, outer]: [&[V3]; 2], thick: f64, middle: V3) {
    const GREEN: V3 = [0.16, 0.21, 0.19];
    for (k, &a) in inner.iter().enumerate() {
        let j = (k + 1) % inner.len();
        let c = [a, inner[j], outer[j], outer[k]];
        let across = unit(cross(sub(c[1], a), sub(c[3], a)));
        let n = if dot(across, sub(middle, a)) < 0.0 { mul(across, -1.0) } else { across };
        let deep = length(sub(c[3], a));
        let corners: Vec<Corner> = c.iter().zip([deep, deep, 0.0, 0.0]).map(|(p, d)| Corner { p: *p, n, l: Some([d, thick]), lit: None }).collect();
        mesh.poly(&corners, GREEN, mat::PANE_EDGE, How::facing(n));
    }
}
/// The windshield on the face, set back `sunk` from the nose's plane; its frame's face says where each place of it is on the face (for its glyphs).
pub fn windshield(solid: &Mesh, pane: &Mesh, surf: &Surface, sunk: f64) {
    let plate = colour(mat::BEZEL);
    let top = UP - sunk;
    let (frame, glass) = (frame(), glass());
    solid.laid(surf, &with_hole(&frame, &glass), top, plate, mat::BEZEL, false, Some(&|x, v| [x, v]));
    solid.worn(surf, &frame, top, plate, Worn::default());
    solid.worn(surf, &glass, top, plate, Worn { hole: true, ..Worn::default() });
    // (Lit round where they bend round: the opening's is seen from the seats. From far off its pane's edge is the plate's as well.)
    let near = solid.level < 2;
    let [out, deep] = [-sunk - OUTER, -sunk - BEHIND];
    solid.rounded(25.0, || {
        solid.wall(surf, &frame, [-sunk, top], mul(plate, 0.86), mat::BEZEL, false, &every);
        solid.wall(surf, &glass, [if near { out } else { deep }, top], mul(plate, 0.7), mat::BEZEL, true, &every);
        if near {
            let [inner, outer] = [deep, out].map(|h| glass.iter().map(|p| surf.at(p[0], p[1], h)).collect::<Vec<V3>>());
            edge(solid, [&inner, &outer], PANE - OUTER, surf.at(0.0, 2.73, deep));
        }
    });
    pane.laid(surf, &glass, out, colour(mat::GLASS), mat::GLASS, false, None);
    for &[x, v] in SCREWS {
        let round: Vec<P2> = (0..8).map(|k| [x + 0.007 * cos((f64::from(k) * PI) / 4.0), v + 0.007 * sin((f64::from(k) * PI) / 4.0)]).collect();
        solid.laid(surf, &round, top + 0.002, colour(mat::GAP), mat::GAP, false, None);
    }
}
