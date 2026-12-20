//! A seat of the puddle jumper's cockpit (today's `ships/seat.ts`): a back like a shield, pale, cupped, a dark field down its middle, a cushion over
//! each shoulder and one at each hip; at its head a dark roll between black brackets; behind it all a black shell; its cushion the same way, its
//! arms on posts. The set's are small: ours are as much bigger as `GROWN`. Sums in today's order, to the bit.
use super::mesh::{Corner, How, Mesh, add, mat, mul, sub, unit};
use super::relief::{Surface, area2, inset, most, sign, triangles};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::{length, power};

const PALE: V3 = [0.46, 0.455, 0.435];
const HIDE: V3 = [0.205, 0.192, 0.19];
const BLACK: V3 = [0.06, 0.06, 0.065];
/// Its back's cushions, the port one of each pair, across it and up it from its seat (m): at its hip, under the shield; over its shoulder.
pub const HIP: [P2; 11] =
    [[0.03, 0.012], [0.17, 0.014], [0.188, 0.045], [0.2, 0.09], [0.198, 0.14], [0.183, 0.18], [0.155, 0.205], [0.132, 0.19], [0.098, 0.163], [0.06, 0.148], [0.03, 0.142]];
pub const SHOULDER: [P2; 16] = [
    [0.03, 0.178],
    [0.067, 0.183],
    [0.105, 0.205],
    [0.14, 0.235],
    [0.163, 0.27],
    [0.174, 0.31],
    [0.175, 0.35],
    [0.168, 0.385],
    [0.145, 0.404],
    [0.108, 0.407],
    [0.097, 0.375],
    [0.096, 0.348],
    [0.072, 0.316],
    [0.064, 0.272],
    [0.041, 0.242],
    [0.024, 0.222],
];
/// How high its cushion is over the floor, its head's top, m; half as wide as it is at its hips: the set's, before `GROWN`.
pub struct Seat {
    pub high: f64,
    pub top: f64,
    pub half: f64,
}
pub const SEAT: Seat = Seat { high: 0.5, top: 0.97, half: 0.215 };
/// How much bigger than the set's it is: across and along from its back's foot, and up from its cushion.
pub const GROWN: f64 = 1.15;

/// An outline, its corners cut: rounder.
fn rounded(shape: &[P2]) -> Vec<P2> {
    (0..shape.len())
        .flat_map(|i| {
            let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
            [0.24, 0.76].map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
        })
        .collect()
}
/// How a cushion stands: from `lo` to `hi` off its surface, its upper edge round by so much; its corners cut, if it is soft; its underside shut
/// (unless it lies all within what it stands on).
#[derive(Clone, Copy)]
struct Pad {
    lo: f64,
    hi: f64,
    round: f64,
    col: V3,
    soft: bool,
    shut: bool,
}
impl Pad {
    fn new(lo: f64, hi: f64, round: f64, col: V3) -> Pad {
        Pad { lo, hi, round, col, soft: true, shut: true }
    }
    fn hard(self) -> Pad {
        Pad { soft: false, ..self }
    }
    fn open(self) -> Pad {
        Pad { shut: false, ..self }
    }
}
/// A cushion standing on a surface: an outline.
fn pad(mesh: &Mesh, surf: &Surface, shape: &[P2], Pad { lo, hi, round, col, soft, shut }: Pad) {
    // (Further away, as from the coarser levels of detail, its corners are not cut and its round edge is in one step.)
    let outline = if soft && mesh.level == 0 { rounded(shape) } else { shape.to_vec() };
    let n = outline.len();
    let turn = if area2(&outline) > 0.0 { 1.0 } else { -1.0 };
    let way = |i: usize| {
        let (a, b) = (outline[i % n], outline[(i + 1) % n]);
        let l = length([b[0] - a[0], b[1] - a[1]]);
        let l = if l == 0.0 { 1.0 } else { l };
        [(turn * (b[1] - a[1])) / l, (-turn * (b[0] - a[0])) / l]
    };
    // (Each corner's way out sideways, as both its edges give it; then rings up it, the last its top's edge.)
    let side: Vec<V3> = (0..n)
        .map(|i| {
            let (p, u, w) = (outline[i], way(i + n - 1), way(i));
            let o = [u[0] + w[0], u[1] + w[1]];
            unit(sub(surf.at(p[0] + o[0] * 1e-3, p[1] + o[1] * 1e-3, 0.0), surf.at(p[0] - o[0] * 1e-3, p[1] - o[1] * 1e-3, 0.0)))
        })
        .collect();
    let up: Vec<V3> = outline.iter().map(|p| surf.out(p[0], p[1])).collect();
    let fine = [[0.0, lo, 0.0], [0.0, hi - round, 0.15], [0.3, hi - 0.3 * round, 0.7], [1.0, hi, 1.0]];
    let steps: Vec<[f64; 3]> = if mesh.level == 0 { fine.to_vec() } else { vec![fine[0], fine[1], fine[3]] };
    let rings: Vec<Vec<Corner>> = steps
        .iter()
        .map(|&[by, h, tilt]| {
            let line = if by != 0.0 { inset(&outline, round * by) } else { outline.clone() };
            (0..n).map(|i| Corner::at(surf.at(line[i][0], line[i][1], h), unit(add(mul(side[i], 1.0 - tilt), mul(up[i], tilt))))).collect()
        })
        .collect();
    for r in 0..rings.len() - 1 {
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [rings[r][i], rings[r][j], rings[r + 1][j], rings[r + 1][i]];
            mesh.poly(&quad, if r == 0 { mul(col, 0.8) } else { col }, mat::SEAT, How::facing(quad.iter().fold([0.0; 3], |m, c| add(m, c.n))));
        }
    }
    let top = inset(&outline, round);
    if shut {
        mesh.laid(surf, &outline, lo, mul(col, 0.6), mat::SEAT, true, None);
    }
    for t in triangles(&top) {
        mesh.poly(&t.map(|i| Corner::at(surf.at(top[i][0], top[i][1], hi), up[i])), col, mat::SEAT, How::facing(up[0]));
    }
}

fn both(poly: &[P2]) -> [Vec<P2>; 2] {
    [poly.to_vec(), poly.iter().map(|&[a, b]| [-a, b]).collect()]
}
fn whole(half: &[P2]) -> Vec<P2> {
    half.iter().copied().chain(half.iter().rev().map(|&[a, b]| [-a, b])).collect()
}
/// A surface made `GROWN` times as big.
fn grown<'a>(f: Surface<'a>, big: impl Fn(V3) -> V3 + 'a) -> Surface<'a> {
    let Surface { at, out, bends } = f;
    Surface { at: Box::new(move |a, b, h| big(at(a, b, h))), out, bends }
}

/// One, its back's foot at `x`, `z` on a floor so high, facing fore.
pub fn seat(mesh: &Mesh, floor: f64, x: f64, z: f64) {
    let lean: f64 = 0.2;
    let (c, s) = (cos(lean), sin(lean));
    let foot = floor + SEAT.high;
    // (All of it as drawn for the set's size, then made `GROWN` times as big: across and along from its back's foot, up from its cushion.)
    let big = move |[px, py, pz]: V3| [x + (px - x) * GROWN, if py > foot { foot + (py - foot) * GROWN } else { py }, z + (pz - z) * GROWN];
    // (Its back's plane, up it from the cushion; the same cupped: its sides come fore; its shell behind.)
    let plane = move |a: f64, b: f64, h: f64| [x + a, foot + b * c + h * s, z + h * c - b * s];
    let flat = grown(Surface::new(plane, move |_, _| [0.0, s, c], Vec::new()), big);
    let past = |a: f64| most([0.0, a.abs() - 0.07]);
    let back = grown(Surface::new(move |a, b, h| plane(a, b, h + 2.0 * power(past(a), 2.0)), move |a, _| unit([-sign(a) * 4.0 * past(a), s, c]), Vec::new()), big);
    let behind = grown(Surface::new(move |a, b, h| plane(a, b, -0.045 - h), move |_, _| [0.0, -s, -c], Vec::new()), big);
    let cushion = grown(Surface::new(move |a, b, h| [x + a, foot - 0.07 + b * 0.08 + h, z + b], |_, _| unit([0.0, 1.0, -0.08]), Vec::new()), big);
    let block = |lo: V3, hi: V3, col: V3| mesh.block(big(lo), big(hi), col, mat::SEAT);
    let twice = |poly: &[P2], surf: &Surface, how: Pad| both(poly).iter().for_each(|p| pad(mesh, surf, p, how));

    // Its shell behind, what it stands on.
    let shield = whole(&[[0.02, 0.158], [0.06, 0.166], [0.1, 0.183], [0.137, 0.211], [0.167, 0.25], [0.184, 0.295], [0.188, 0.342], [0.18, 0.388], [0.15, 0.414], [0.06, 0.42]]);
    let hips = whole(&[[0.06, 0.168], [0.1, 0.195], [0.138, 0.22], [0.165, 0.219], [0.195, 0.187], [0.211, 0.142], [0.213, 0.09], [0.2, 0.04], [0.18, 0.0], [0.05, -0.02]]);
    pad(mesh, &behind, &inset(&shield, -0.006), Pad::new(0.0, 0.045, 0.035, mul(BLACK, 1.5)));
    pad(mesh, &behind, &inset(&hips, -0.004), Pad::new(-0.005, 0.04, 0.03, mul(BLACK, 1.5)));
    block([x - 0.15, foot - 0.13, z - 0.02], [x + 0.15, foot - 0.07, z + 0.37], mul(BLACK, 1.5));
    block([x - 0.07, floor + 0.03, z + 0.1], [x + 0.07, foot - 0.13, z + 0.26], mul(BLACK, 1.5));
    block([x - 0.17, floor, z + 0.02], [x + 0.17, floor + 0.03, z + 0.36], mul(BLACK, 1.8));
    // The hips, the shield over them, the dark field down both; a cushion at each hip, under the shield, and one over each shoulder, along the dark
    // field. (These four on them, all within them: their undersides never seen.)
    pad(mesh, &back, &hips, Pad::new(-0.05, 0.004, 0.012, PALE));
    pad(mesh, &back, &whole(&[[0.016, -0.02], [0.016, 0.17]]), Pad::new(-0.035, 0.0075, 0.003, HIDE).hard().open());
    twice(&HIP, &back, Pad::new(-0.035, 0.042, 0.016, PALE).open());
    pad(mesh, &back, &shield, Pad::new(-0.05, 0.016, 0.014, PALE));
    let field = whole(&[[0.014, 0.15], [0.0155, 0.221], [0.0515, 0.266], [0.061, 0.315], [0.088, 0.35], [0.086, 0.372]]);
    pad(mesh, &back, &field, Pad::new(-0.03, 0.0205, 0.004, HIDE).hard().open());
    twice(&SHOULDER, &back, Pad::new(-0.035, 0.05, 0.02, PALE).open());
    // Its head: a roll, its ears up, the notch between them; the brackets that hold it.
    let roll = whole(&[[0.095, 0.362], [0.103, 0.39], [0.103, 0.45], [0.088, 0.474], [0.06, 0.475], [0.05, 0.458], [0.036, 0.441]]);
    pad(mesh, &flat, &roll, Pad::new(-0.03, 0.075, 0.032, HIDE));
    twice(&[[0.095, 0.398], [0.148, 0.404], [0.148, 0.437], [0.095, 0.437]], &flat, Pad::new(-0.035, 0.03, 0.006, BLACK).hard());
    twice(&[[0.066, 0.452], [0.116, 0.448], [0.116, 0.484], [0.08, 0.494]], &flat, Pad::new(-0.05, -0.002, 0.006, BLACK).hard());
    // Its cushion the same way, its arms on their posts.
    pad(mesh, &cushion, &[[-0.04, 0.005], [0.04, 0.005], [0.075, 0.3], [0.07, 0.4], [-0.07, 0.4], [-0.075, 0.3]], Pad::new(-0.03, 0.05, 0.015, HIDE));
    let wing = [[0.048, 0.006], [0.15, 0.02], [0.182, 0.1], [0.185, 0.27], [0.165, 0.38], [0.12, 0.42], [0.078, 0.41], [0.083, 0.3]];
    twice(&wing, &cushion, Pad::new(-0.03, 0.066, 0.03, PALE));
    let arm = grown(Surface::new(move |a, b, h| [x + a, foot + 0.155 + h, z + b], |_, _| [0.0, 1.0, 0.0], Vec::new()), big);
    twice(&[[0.212, 0.0], [0.252, 0.0], [0.277, 0.08], [0.272, 0.2], [0.247, 0.25], [0.217, 0.235], [0.205, 0.12]], &arm, Pad::new(0.0, 0.026, 0.01, BLACK));
    twice(&[[0.205, 0.17], [0.235, 0.16], [0.245, 0.2], [0.23, 0.245], [0.205, 0.235]], &arm, Pad::new(-0.028, 0.004, 0.008, mul(BLACK, 1.3)));
    for side in [1.0, -1.0] {
        block([x + side * 0.225, foot - 0.1, z + 0.07], [x + side * 0.25, foot + 0.16, z + 0.13], BLACK);
    }
    for side in [1.0, -1.0] {
        block([x + side * 0.14, foot - 0.12, z + 0.07], [x + side * 0.25, foot - 0.09, z + 0.13], BLACK);
    }
}
