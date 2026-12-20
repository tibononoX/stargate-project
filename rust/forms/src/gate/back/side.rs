//! The gate's outer side (today's `gateBack.ts` `sideMesh`, `edgeCut`, `block`, `rail`): its edge with its straight cuts, the shoulder blocks, the
//! wedge's rails, the two chevrons' tops; the collar's maze between (`collar`).
use base::sums::{length, round, tan};

use super::super::build::Build;
use super::super::layout::{BAND, COLLAR, CORNER_CUT_TO, DEG, RISE, SHOULDER, WEDGE, polar, through};
use super::super::{Mesh, V2, V3, mix, part, stone};
use super::collar::collar;
use super::{BLOCK, CORE, DEEP, HALF, RAIL, SIDES, own};

/// Its straight cuts, as the symbol ring's: each right across from the front's edge to the back's, under the maze, all of it over shoulder blocks or
/// all of it over plain stone; they begin and end where cuts of the two faces do. Degrees from a chevron, at the front's edge, at the back's.
pub const EDGE_CUTS: [V2; 6] = [[4.07, 11.26], [9.97, 6.16], [16.17, 23.83], [23.69, 16.31], [28.74, 35.93], [33.84, 30.03]];
/// How far out the plain edge is, so far from the middle of the gate's depth: rounded at its sides.
fn edge_at(deep: f64) -> f64 {
    through(&[[DEEP, CORE], [RISE.edge - 0.003, BAND.outer + 0.002]], deep)
}

/// A shoulder block's top, from the wedge to its tip.
const RIDGE: [V3; 5] = [SHOULDER.corner, SHOULDER.top, SHOULDER.back[1], SHOULDER.back[0], SHOULDER.tip];
/// How far out a shoulder block's top is, so far round from its chevron (degrees), and how far from the middle of the gate's depth its outer edge;
/// none: there is none there.
fn block_at(a: f64) -> Option<V2> {
    let t = tan(a * DEG);
    for i in 1..RIDGE.len() {
        let (p, q) = (RIDGE[i - 1], RIDGE[i]);
        let k = (t * p[1] - p[0]) / (q[0] - p[0] - t * (q[1] - p[1]));
        if (0.0..=1.0).contains(&k) {
            return Some([length([mix(p[0], q[0], k), mix(p[1], q[1], k)]), mix(p[2], q[2], k)]);
        }
    }
    None
}

/// What a place of a cut is on: nothing that shows it, the plain stone, a shoulder block.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Nothing,
    Edge,
    Block,
}
/// What shows of one of them, piece by piece: on the plain stone, on a shoulder block.
pub fn edge_cut(from: f64, to: f64) -> Vec<Vec<V3>> {
    let mut pieces: Vec<Vec<V3>> = Vec::new();
    let many = 1600;
    let (mut on, mut last): (On, Option<V3>) = (On::Nothing, None);
    for i in 0..=many {
        let share = f64::from(i) / f64::from(many);
        let (a, z) = (mix(from, to, share), mix(1.0, -1.0, share) * (RISE.edge - 0.003));
        let deep = z.abs();
        let block = block_at((a - 2.0 * HALF * round(a / (2.0 * HALF))).abs());
        let there = match block {
            Some([_, high]) if deep < high && deep > BLOCK => On::Block,
            None if deep > COLLAR.wide => On::Edge,
            _ => On::Nothing,
        };
        let [x, y] = polar(block.map_or_else(|| CORE.min(edge_at(deep)), |[r, _]| r) + 0.0004, a * DEG);
        let at = [x, y, z];
        if there != on {
            if let (true, Some(last), Some(piece)) = (on != On::Nothing, last, pieces.last_mut()) {
                piece.push(last);
            }
            if there != On::Nothing {
                pieces.push(vec![at]);
            }
        } else if let (true, Some(piece)) = (there != On::Nothing && i % 40 == 0, pieces.last_mut()) {
            piece.push(at);
        }
        (on, last) = (there, Some(at));
    }
    pieces
}

/// Its outer side.
pub fn side_mesh() -> Mesh {
    let mut b = Build::default();
    // The edge itself, under the rest. (Cut where the frame's own edge is, or a crack shows between the two.)
    let steps = |from: f64, to: f64, many: u32| (0..many).map(move |i| mix(from, to, f64::from(i) / f64::from(many)));
    let cut = CORNER_CUT_TO;
    let ends: Vec<V2> = steps(-HALF, -cut, 6).chain(steps(-cut, cut, 10)).chain(steps(cut, HALF, 6)).chain([HALF]).map(|a| polar(1.0, a * DEG)).collect();
    for pair in ends.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let at = |[x, y]: V2, z: f64| -> V3 { [x * CORE, y * CORE, z] };
        let round = [[p[0], p[1], 0.0], [q[0], q[1], 0.0], [q[0], q[1], 0.0], [p[0], p[1], 0.0]];
        for way in SIDES {
            b.plate_each(&[at(p, 0.0), at(q, 0.0), at(q, way * DEEP), at(p, way * DEEP)], &round, own(stone::EDGE, way), part::STONE, 0.0);
        }
    }
    for [from, to] in EDGE_CUTS {
        for piece in edge_cut(from, to) {
            b.line(&piece, -0.00036, 0.66, 0.3);
        }
    }
    for side in SIDES {
        for way in SIDES {
            block(&mut b, side, way);
            rail(&mut b, side, way);
        }
        collar(&mut b, side);
    }
    tops(&mut b);
    b.done()
}

/// The two chevrons' tops: the front one's glass, lit with its lamps; the back one's slab, a little higher, its end showing over the seam; their
/// sides, between the rails.
fn tops(b: &mut Build) {
    let ([gx, gy, gz], [fx, fy, _]) = (WEDGE.lamp[0], WEDGE.lamp[1]);
    let high = gy + 0.0013;
    b.face_as(&[[-gx, gy, 0.0], [gx, gy, 0.0], [gx, gy, gz], [-gx, gy, gz]], stone::GLASS, part::LAMP, 0.0, [0.0, 1.0, 0.0]);
    b.face_as(&[[-gx, high, 0.0], [gx, high, 0.0], [gx, gy, -gz], [-gx, gy, -gz]], own(stone::SLAB, -1.0), part::STONE, 0.0, [0.0, 1.0, 0.0]);
    b.face(&[[-gx, gy, 0.0001], [gx, gy, 0.0001], [gx, high, 0.0001], [-gx, high, 0.0001]], own(stone::DARK, -1.0));
    for side in SIDES {
        for way in SIDES {
            let at = |x: f64, y: f64, z: f64| -> V3 { [x * side, y, z * way] };
            // (The slab's, as high as it is.)
            let up = |z: f64| if way > 0.0 { gy } else { mix(high, gy, z / gz) };
            let of = if way > 0.0 { stone::GLASS } else { own(stone::SLAB, -1.0) };
            b.face_as(&[at(gx, up(0.0), 0.0), at(gx, up(RAIL + 0.002), RAIL + 0.002), at(fx, fy, RAIL + 0.002), at(fx, fy, 0.0)], of, part::STONE, 0.0, [side, 0.0, 0.0]);
        }
    }
}

/// A shoulder block's top, its end sloping down to the chevron, its wall towards the collar, its tip cut back under it. `way`: the gate's front, 1,
/// or its back.
fn block(b: &mut Build, side: f64, way: f64) {
    let outer = |[x, y, z]: V3| -> V3 { [x * side, y, z * way] };
    let inner = |[x, y, _]: V3| -> V3 { [x * side, y, BLOCK * way] };
    let low = |[x, y, _]: V3| -> V3 { [(x * side * CORE) / length([x, y]), (y * CORE) / length([x, y]), BLOCK * way] };
    let (tip, corner, end, under) = (SHOULDER.tip, SHOULDER.corner, SHOULDER.end, SHOULDER.under);
    // (Its end is not just over the shoulder's own, which the front draws.)
    let nearer = |[x, y, z]: V3| -> V3 { [x - side * 0.0003, y + 0.0002, z] };
    for i in 1..RIDGE.len() {
        let (p, q) = (RIDGE[i - 1], RIDGE[i]);
        let (first, last) = (i == 1, i == RIDGE.len() - 1);
        let top = [if first { nearer(outer(p)) } else { outer(p) }, outer(q), inner(q), if first { nearer(inner(p)) } else { inner(p) }];
        b.face_as(&top, own(stone::EDGE, way), part::STONE, 0.0, [0.0, 1.0, 0.0]);
        b.face_as(&[inner(p), inner(q), if last { inner(under) } else { low(q) }, low(p)], own(stone::DARK, way), part::STONE, 0.0, [0.0, 0.0, -way]);
    }
    b.face_as(&[outer(corner), outer(end), inner(end), inner(corner)].map(nearer), own(stone::WALL, way), part::STONE, 0.0, [-side, 0.5, 0.0]);
    b.face_as(&[inner(corner), inner(end), low(end), low(corner)], own(stone::DARK, way), part::STONE, 0.0, [0.0, 0.0, -way]);
    b.face_as(&[outer(tip), inner(tip), inner(under), outer(under)], own(stone::DARK, way), part::STONE, 0.0, [side, 0.0, 0.0]);
}

/// A rail of the wedge's, over the gate's edge, as far as the gap between the two chevrons.
fn rail(b: &mut Build, side: f64, way: f64) {
    let ([ox, oy, oz], [fx, fy, _]) = (WEDGE.outer[0], WEDGE.outer[1]);
    let ([gx, gy, gz], [hx, hy, _]) = (WEDGE.lamp[0], WEDGE.lamp[1]);
    let at = |x: f64, y: f64, z: f64| -> V3 { [x * side, y, z * way] };
    b.face_as(&[at(ox, oy, oz), at(gx, gy, gz), at(gx, gy, RAIL), at(ox, oy, RAIL)], own(stone::STEEL, way), part::STONE, 0.0, [0.0, 1.0, 0.0]);
    b.face_as(&[at(ox, oy, oz), at(ox, oy, RAIL), at(fx, fy, RAIL), at(fx, fy, oz)], own(stone::DARK, way), part::STONE, 0.0, [side, 0.0, 0.0]);
    b.face_as(&[at(ox, oy, RAIL), at(gx, gy, RAIL), at(hx, hy, RAIL), at(fx, fy, RAIL)], own(stone::WALL, way), part::STONE, 0.0, [0.0, 0.0, -way]);
}
