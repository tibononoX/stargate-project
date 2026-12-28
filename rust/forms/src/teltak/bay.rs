//! The bay the Tel'tak's panels leave open on either side once they have slid aft: in the very plane its hull is cut in, a rim and a wall behind it, two long dark
//! hollows in it, a rail round each, that a panel runs on, round at their fore end, a band of works between them; what hangs on its wall by those; to starboard the hatch's hole. Measured on
//! S03E07, 37:22 and 37:24 (docs/TELTAK_PLAN.md), what is on its wall on the owner's recording of 2026-12-28 (docs/teltak-plan/hull.md).
use super::fit::Fit;
use super::hatch;
use super::line::Line;
use super::marks::Marks;
use super::shape::{CUT, SIDE_SEAM, cut_at, metres, placed, told};
use super::sheet::{Laid, Sheet, Turned};
use super::{laps, low, paint};
use crate::jumper::mesh::{Level, Mesh, mat, mul, unit};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How far from the ship's middle its wall is; how far aft it goes, in under the rear shell.
pub const BACK: f64 = 2.14;
pub const AFT: f64 = -2.4;
/// A little more than it reaches, for the wall's own sheet: fore, up, down.
const FORE: f64 = 3.8;
const TOP: f64 = 0.36;
const FOOT: f64 = -1.9;
/// The two hollows: through these places, the upper one then the lower one, from their aft end over the top and back.
const HOLLOWS: [[&[P2]; 2]; 2] = [
    [
        &[[AFT, -0.05], [-0.4, -0.03], [0.1, 0.03], [1.2, 0.03], [1.72, 0.0], [2.02, -0.08], [2.12, -0.17]],
        &[[2.12, -0.17], [1.9, -0.22], [1.2, -0.23], [0.34, -0.22], [AFT, -0.22]],
    ],
    [
        &[[AFT, -0.72], [0.8, -0.73], [1.9, -0.75], [2.25, -0.79], [2.38, -0.87], [2.42, -0.94]],
        &[[2.42, -0.94], [2.36, -0.99], [2.2, -1.03], [1.9, -1.04], [1.1, -1.04], [AFT, -1.03]],
    ],
];
/// To port, where no hatch is, they end further aft: from here on they are so much shorter.
const SHORTER: P2 = [1.4, 0.6];
fn hollows(hatch: bool) -> [[Vec<P2>; 2]; 2] {
    let at = |[z, y]: P2| [if hatch { z } else { z.min(SHORTER[0]) + (z - SHORTER[0]).max(0.0) * SHORTER[1] }, y];
    HOLLOWS.map(|lines| lines.map(|line| line.iter().map(|q| at(*q)).collect()))
}
/// The band of works between them, anticlockwise as its sheet lies.
const WORKS: [P2; 5] = [[AFT, -0.30], [AFT, -0.64], [2.15, -0.64], [2.5, -0.52], [2.2, -0.30]];
/// Where they stop by the hatch, to either side of its middle: the upper one, the lower one.
const BY_HATCH: P2 = [0.90, 1.06];
/// How much higher than the hull's cut its rim is by its foot, and its wall: over the belly, that goes up from there.
const OVER: P2 = [0.016, 0.026];
/// How deep they are, the upper one with what is in the pod room right behind it; how wide and how proud the rail round each is, and the rim round it all.
const DEEP: P2 = [0.004, 0.05];
const RAIL: P2 = [0.075, 0.045];
const EDGE: P2 = [0.04, 0.03];
/// How far under the brow's face its rim is, so that it never comes out through that.
const UNDER: f64 = 0.03;
/// From where along its own way to where the brow's gold is there, how deep.
const GOLD: [f64; 3] = [0.573, 0.977, 0.075];
/// From how far fore its rim's top goes down to its underside, and in how much.
const LOWERS: P2 = [1.9, 0.25];
pub fn lowers(z: f64) -> f64 {
    ((z - LOWERS[0]) / LOWERS[1]).clamp(0.0, 1.0)
}
/// How far aft its wall goes on, dark; how high and how low, there and at its end.
const FAR: f64 = -4.6;
const WAY_IN: [P2; 3] = [[TOP; 2], [BENT[0]; 2], [-1.86, -1.84]];
/// How low that round goes at its fore end: over the ground.
const LOWEST: f64 = -1.885;
/// What hangs on its wall, each a line of places along the ship and up with how thick it is there: the rod between the hollows, a coupling and two sleeves on it; the pipe into the upper one's
/// end; the two into the lower one's, a cylinder on each; the short uprights under that one, then two over the upper one's aft end, by how far along.
const ROD: [[f64; 3]; 14] = [
    [2.05, -0.40, 0.022],
    [1.82, -0.41, 0.022],
    [1.80, -0.41, 0.05],
    [1.67, -0.415, 0.05],
    [1.65, -0.415, 0.022],
    [1.36, -0.42, 0.022],
    [1.35, -0.42, 0.07],
    [1.31, -0.42, 0.07],
    [1.30, -0.42, 0.022],
    [1.24, -0.42, 0.022],
    [1.22, -0.42, 0.075],
    [0.82, -0.43, 0.075],
    [0.80, -0.43, 0.026],
    [AFT, -0.44, 0.03],
];
const PIPES: [[[f64; 3]; 6]; 3] = [
    [[2.02, -0.19, 0.02], [1.99, -0.19, 0.02], [1.98, -0.19, 0.04], [1.90, -0.185, 0.04], [1.89, -0.18, 0.025], [1.80, -0.175, 0.025]],
    [[2.56, -0.86, 0.02], [2.45, -0.86, 0.02], [2.43, -0.86, 0.065], [2.24, -0.865, 0.065], [2.22, -0.865, 0.025], [1.99, -0.87, 0.025]],
    [[2.74, -1.01, 0.02], [2.48, -1.005, 0.02], [2.46, -1.005, 0.07], [2.20, -1.00, 0.07], [2.18, -1.00, 0.035], [1.96, -0.985, 0.035]],
];
const UPRIGHTS: [f64; 6] = [1.82, 1.46, 1.35, 0.97, 0.86, 0.38];
const OVER_IT: [f64; 2] = [-0.55, -0.67];

/// Over the hatch's shoulders it leans in, as the hatch does and its rooms' walls behind it: from how high, how much a step up; its sheet's squares from its top down, one ending there.
const BENT: P2 = [-0.51, 0.40];
const DOWN: usize = 13;
/// How far from the ship's middle it is, so high up.
pub fn back_at(y: f64) -> f64 {
    BACK - BENT[1] * (y - BENT[0]).max(0.0)
}
/// Where a sheet crosses the plane the hull is cut in, or one so far within that, `v` along it from one number to another: along the ship and up.
fn crossing(over: impl Fn(f64) -> V3, [a, b]: [f64; 2], within: f64) -> P2 {
    let (mut lo, mut hi) = (a, b);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        let p = told(over(mid));
        if p[0] < cut_at([p[2], p[1]]) - within { lo = mid } else { hi = mid }
    }
    let p = told(over(lo));
    [p[2], p[1]]
}
/// Its outline, along the ship and up, as the hull is cut there (the owner, 2026-12-28, their line round the show's: "a very good transversal cut of the shape at the base of the shells and
/// sliding parts"): the brow, its face, its underside and its face a little further in, from aft to fore, round between the first two at its end; the edge of the side before the wing, that is
/// over the nose's end, and that one, from under the brow down to its round foot; the belly, on aft from there.
struct Outline {
    brow: Vec<[P2; 3]>,
    round: Vec<P2>,
    side: Vec<P2>,
    nose: Vec<P2>,
    belly: Vec<P2>,
}
impl Outline {
    fn new() -> Outline {
        let (brow, lining, edge, fore, along) = (laps::brow(), laps::brow_under(), laps::brow_edge(), low::fore(), low::along());
        // (Below its gold too, that is sunk in its face: the rim gently, what goes up from there to the face right where that gold begins, that is further aft further in.)
        let lower = |v: f64| {
            let t = ((v - GOLD[0] + 0.24) / 0.24).clamp(0.0, 1.0);
            GOLD[2] * t * t * (3.0 - 2.0 * t)
        };
        let sunk = |v: f64| if v > GOLD[0] - 0.045 && v < GOLD[1] { GOLD[2] } else { 0.0 };
        let at = |v: f64| {
            let [[z, y], [a, b]] = [0.0, 0.08].map(|within| crossing(|u| brow(u, v), [0.2, 0.9], within));
            [[z, y - UNDER - lower(v)], crossing(|u| lining(u, v), [0.2, 0.9], 0.0), [a, b - 0.012 - sunk(v)]]
        };
        let ways = (0..=12).map(|k| f64::from(k) / 24.0).chain([0.522, 0.532]).chain((14..=23).map(|k| f64::from(k) / 24.0)).chain([0.967, 0.978, 1.0]);
        let brow: Vec<[P2; 3]> = ways.map(at).filter(|q| q[0][0] > AFT).collect();
        let round = (1..16).map(|k| crossing(|u| edge(u, f64::from(k) / 16.0), [0.2, 0.9], 0.0)).collect();
        // (The side over it begins higher, in under the brow.)
        let seam = Line::through(&SIDE_SEAM);
        let side: Vec<P2> = (0..=36).map(|k| seam.at(f64::from(k) / 36.0)).map(|p| [p[2], p[1]]).skip_while(|q| q[1] > under(&brow, laps::nose_end(*q)[0]) + 0.05).collect();
        let nose = side.iter().map(|q| laps::nose_end(*q)).collect();
        let mut belly: Vec<P2> = (0..=24).map(|k| crossing(|v| fore(0.05 + 0.95 * f64::from(k) / 24.0, v), [0.0, 1.0], 0.0)).filter(|q| q[0] < SIDE_SEAM[8][2] - 0.02).collect();
        belly.extend((0..=20).map(|k| crossing(|v| along(f64::from(k) / 20.0, v), [0.0, 1.0], 0.0)).take_while(|q| q[0] > AFT));
        belly.push([AFT, belly[belly.len() - 1][1]]);
        Outline { brow, round, side, nose, belly }
    }
    /// What its wall is within, but its belly, from aft: along the brow, to where the nose's own plate stands before it, down the side's edge. (So it goes on behind the nose's end.)
    fn top(&self) -> Vec<P2> {
        let aft = std::iter::once([AFT, self.brow[0][0][1]]);
        let end = self.side[0][0] + 0.06;
        let brow: Vec<P2> = self.brow.iter().map(|q| q[0]).take_while(|q| q[0] < end).collect();
        aft.chain(brow).chain([[end, self.side[0][1] + 0.02]]).chain(self.side.iter().copied()).collect()
    }
}
fn mid(a: P2, b: P2, t: f64) -> P2 {
    [0, 1].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// How low the brow's underside is there, so far along the ship.
fn under(brow: &[[P2; 3]], z: f64) -> f64 {
    let k = brow.iter().position(|q| q[1][0] > z).unwrap_or(brow.len() - 1).max(1);
    let [a, b] = [brow[k - 1][1], brow[k][1]];
    a[1] + (b[1] - a[1]) * (z - a[0]) / (b[0] - a[0])
}
/// All of it, on the side its mesh is made on: the one its hatch is on, or the other, whose rails run on through.
pub fn bay(to: &Mesh, level: Level, hatch: bool) {
    let f = Fit { to, level };
    let line = Outline::new();
    let top = line.top();
    // Its rim, from the hull's cut in to its wall.
    let foot: Vec<P2> = line.belly.iter().map(|q| [q[0], q[1] + OVER[1]]).collect();
    // (At the brow's underside by its end: from under one would see up into it there.)
    let head: Vec<[P2; 2]> = line.brow.iter().map(|[a, b, _]| [mid(*a, *b, lowers(a[0])); 2]).collect();
    let low: Vec<[P2; 2]> = line.nose.iter().map(|q| [*q; 2]).chain(line.belly.iter().zip(&foot).map(|(q, up)| [[q[0], q[1] + OVER[0]], *up])).collect();
    let heart = placed([CUT, -0.6, 0.8]);
    for w in head.windows(2).chain(low.windows(2)) {
        let [edge, back] = [cut_at, |q: P2| back_at(q[1])];
        let c = [(edge(w[0][0]), w[0][0]), (edge(w[1][0]), w[1][0]), (back(w[1][1]), w[1][1]), (back(w[0][1]), w[0][1])].map(|(x, q)| placed([x, q[1], q[0]]));
        f.piece(&[c[0], c[1], c[2]], heart, (paint::FRAME, mat::STONE));
        f.piece(&[c[0], c[2], c[3]], heart, (paint::FRAME, mat::STONE));
    }
    // (On up from its outer edge to under the brow's face, further in: nothing is open between the two.)
    let far = placed([CUT + 1.0, 0.0, 0.8]);
    for w in line.brow.windows(2) {
        let low = |[a, b, _]: [P2; 3]| {
            let [z, y] = mid(a, b, 0.06 / (a[0] - b[0]).hypot(a[1] - b[1]));
            placed([cut_at([z, y]), y, z])
        };
        let high = |[z, y]: P2| placed([cut_at([z, y]) - 0.08, y, z]);
        let c = [low(w[0]), low(w[1]), high(w[1][2]), high(w[0][2])];
        f.piece(&[c[0], c[1], c[2]], far, (paint::FRAME, mat::STONE));
        f.piece(&[c[0], c[2], c[3]], far, (paint::FRAME, mat::STONE));
    }
    // (Its wall goes on aft, dark, behind the panels that go in there: its rooms are never seen past them.)
    for w in WAY_IN.windows(2) {
        let [a, b] = [w[0], w[1]].map(|y| [[AFT, y[0]], [FAR, y[1]]].map(|[z, y]| placed([back_at(y), y, z])));
        f.piece(&[a[0], a[1], b[1], b[0]], far, (paint::FRAME, mat::GAP));
    }
    wall(to, level, [&top, &foot], hatch);
    if level < 2 {
        fitted(to, level, &line, hatch);
    }
}
/// The rim round it all, the rails round its hollows, the works on its wall: near by alone.
fn fitted(to: &Mesh, level: Level, line: &Outline, hatch: bool) {
    let (pale, steel) = ((mul(paint::HULL, 0.62), mat::STONE), (mul(paint::STEEL, 0.55), mat::STONE));
    let rail = |line: &[P2]| tube(to, level, &line.iter().map(|q| [q[0], q[1], RAIL[0] / 2.0]).collect::<Vec<_>>(), |q| back_at(q[1]), RAIL[1], pale);
    // (The hull's own edge, that is what one sees of how thick it is: all of the brow's, to its round end; then the nose's, from in under that.)
    // (Round its end: across it from its face to its underside.)
    let many = line.round.len();
    let end = (0..many.div_ceil(2)).map(|k| [line.round[k], line.round[many - 1 - k]]);
    let brow = line.brow.iter().map(|[a, b, _]| [[a[0], a[1] + UNDER], *b]);
    let edge = |q: P2| cut_at(q) - 1.4 * EDGE[1];
    let round = brow.chain(end).map(|[a, b]| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.48 * (a[0] - b[0]).hypot(a[1] - b[1])]);
    tube(to, level, &round.collect::<Vec<_>>(), edge, EDGE[1], pale);
    let nose = evened(&line.nose);
    let nose: Vec<[f64; 3]> = (0..nose.len())
        .map(|k| {
            let [a, b] = [nose[k.saturating_sub(1)], nose[(k + 1).min(nose.len() - 1)]];
            let off = unit([a[1] - b[1], b[0] - a[0], 0.0]);
            [nose[k][0] + off[0] * EDGE[0], (nose[k][1] + off[1] * EDGE[0]).max(LOWEST), EDGE[0]]
        })
        .collect();
    tube(to, level, &nose, edge, EDGE[1], pale);
    // (Clear of the hatch's own frame.)
    let by = |k: usize| if hatch { vec![[AFT, hatch::MIDDLE - BY_HATCH[k]], [hatch::MIDDLE + BY_HATCH[k], FORE]] } else { vec![[AFT, FORE]] };
    for (k, [over, under]) in hollows(hatch).into_iter().enumerate() {
        for way in by(k).iter().take(k + 1) {
            for line in [&over, &under] {
                rail(&evened(&within(&smoothed(line), *way)));
            }
        }
    }
    let clear = |z: f64| !hatch || (z - hatch::MIDDLE).abs() > BY_HATCH[1] + 0.05;
    // (Before the hatch those end too near the nose for the pipes.)
    for line in std::iter::once(&ROD[..]).chain(PIPES.iter().map(|p| &p[..]).filter(|_| !hatch)) {
        let all: Vec<[f64; 3]> = line.iter().copied().filter(|q| clear(q[0])).collect();
        if all.len() > 1 {
            tube(to, level, &all, |q| back_at(q[1]), 1.0, steel);
        }
    }
    let up = UPRIGHTS.map(|z| (z, -1.07, -1.0)).into_iter().chain(OVER_IT.map(|z| (z, 0.02, 1.0)));
    for (z, y, way) in up.filter(|(z, ..)| clear(*z)) {
        let line = [[0.0, 0.026], [0.04, 0.026], [0.05, 0.04], [0.12, 0.04], [0.13, 0.024], [0.17, 0.024], [0.2, 0.012]].map(|[far, wide]| [z, y + way * far, wide]);
        tube(to, level, &line, |q| back_at(q[1]), 1.0, steel);
    }
}
/// Half a tube along the wall, or what else `on` tells the place of, through places along the ship and up, each with how thick it is there, `proud` out of the wall for one across.
fn tube(to: &Mesh, level: Level, line: &[[f64; 3]], on: impl Fn(P2) -> f64 + 'static, proud: f64, col: (V3, f64)) {
    let line: Vec<[f64; 3]> = line.to_vec();
    let last = line.len() - 1;
    let proud = if proud < 1.0 { [0.0, proud] } else { [1.0, 0.0] };
    let over = metres(Box::new(move |u, v| {
        let at = (u * last as f64).clamp(0.0, last as f64 - 1e-9);
        let (k, t) = (at as usize, at.fract());
        let [a, b] = [line[k], line[k + 1]];
        let q: [f64; 3] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        // (Across it: by the way from the place before to the one after, that its sides meet round a bend.)
        let way = |k: usize| {
            let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(last)]);
            let far = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            [(b[0] - a[0]) / far, (b[1] - a[1]) / far]
        };
        let (c, d) = (way(k), way(k + 1));
        let along = [0, 1].map(|i| c[i] + (d[i] - c[i]) * t);
        let (s, c) = ((PI * v).sin(), (PI * v).cos());
        let [z, y] = [q[0] - along[1] * q[2] * c, q[1] + along[0] * q[2] * c];
        [on([z, y]) - 0.004 + (proud[0] * q[2] * 1.6 + proud[1]) * s, y, z]
    }));
    let sheet = Sheet::new(&over, [last, if level == 0 { 5 } else { 3 }], [1.0, 0.0, 0.0], false);
    sheet.put((to, &Mesh::new(level)), col, &[], Turned::default());
}
/// A line round through some places; one with its places evenly far apart, but closer where it bends.
fn smoothed(line: &[P2]) -> Vec<P2> {
    let line = Line::through(&line.iter().map(|q| [q[0], q[1], 0.0]).collect::<Vec<V3>>());
    (0..=48).map(|k| line.at(f64::from(k) / 48.0)).map(|p| [p[0], p[1]]).collect()
}
fn evened(line: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::new();
    for (k, q) in line.iter().enumerate() {
        let bends = |o: &P2| (q[1] - o[1]).abs() > 0.018 || (q[0] - o[0]).abs() > 0.5;
        if k == 0 || k == line.len() - 1 || out.last().is_none_or(bends) {
            out.push(*q);
        }
    }
    out
}
/// What of a line is from one place along the ship to another.
fn within(line: &[P2], [a, b]: P2) -> Vec<P2> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let at = |z: f64| [z, w[0][1] + (w[1][1] - w[0][1]) * (z - w[0][0]) / (w[1][0] - w[0][0])];
        let ends = [w[0], w[1]].map(|q| at(q[0].clamp(a, b)));
        if w[0][0].max(w[1][0]) > a && w[0][0].min(w[1][0]) < b {
            out.extend(ends.into_iter().filter(|q| out.last() != Some(q)).collect::<Vec<_>>());
        }
    }
    out
}
fn wall(to: &Mesh, level: Level, [top, foot]: [&[P2]; 2], hatch: bool) {
    let over = metres(Box::new(|u, v| {
        let y = TOP + (FOOT - TOP) * v;
        [back_at(y), y, AFT - 0.05 + (FORE - AFT + 0.05) * u]
    }));
    let sheet = Sheet::new(&over, [1, DOWN], [1.0, 0.0, 0.0], false);
    let share = |[z, y]: P2| [(z - AFT + 0.05) / (FORE - AFT + 0.05), (TOP - y) / (TOP - FOOT)];
    let mut m = Marks::of(&sheet, level);
    if hatch {
        m.all.push(sheet.filled(&hatch::opening().map(share), Laid::Hole));
    }
    // (What of it would stand out of the hull: over its outline, and under it.)
    let end = top[top.len() - 1];
    let over: Vec<P2> = top.iter().copied().chain([[FORE, end[1]], [FORE, TOP], [AFT - 0.05, TOP], [AFT - 0.05, top[0][1]]]).map(share).collect();
    let under: Vec<P2> = [end].iter().chain(foot).copied().chain([[AFT - 0.05, foot[foot.len() - 1][1]], [AFT - 0.05, FOOT], [FORE, FOOT], [FORE, end[1]]]).map(share).collect();
    for off in [over, under] {
        m.all.push(sheet.filled(&off, Laid::Hole));
    }
    // (Of the upper one nothing is fore of the hatch: the brow is there.)
    for (k, (hollow, by)) in hollows(hatch).into_iter().zip(BY_HATCH).enumerate() {
        let ways = if hatch { vec![[AFT, hatch::MIDDLE - by], [hatch::MIDDLE + by, FORE]] } else { vec![[AFT, FORE]] };
        for way in ways.iter().take(k + 1) {
            m.hollow(&hollow.each_ref().map(|line| within(line, *way).into_iter().map(share).collect::<Vec<P2>>()), DEEP[k]);
        }
    }
    m.all.push(sheet.filled(&WORKS.map(share), Laid::Painted(mul(paint::SIGNS, 0.4), mat::SIGNS)));
    let glass = Mesh::new(level);
    sheet.put((to, &glass), (mul(paint::FRAME, 0.5), mat::STONE), &m.all, Turned::default());
}
