//! What lies sunk beside a chevron's V, between it and the frame's cut (today's `gate3d/mesh.ts` `maze`, `plates`): the maze's floor and its plates.
use std::f64::consts::PI;

use base::sums::sin;

use super::build::Build;
use super::carving::{PLATES_LEFT, PLATES_RIGHT};
use super::frame::{cut_angle, edge_at, raised};
use super::layout::{ARM, BAND, CUT, SHOULDER, frame_at, maze_at, slope_at};
use super::ring::{Relief, raise};
use super::signs::Edge;
use super::{V2, V3, part, stone};

/// The maze beside the V, on one side of it.
pub fn maze(b: &mut Build, side: f64) {
    let p = |x: f64, y: f64, up: f64| -> V3 { [x * side, y, maze_at(y) + up] };
    let [[cx, cy], [dx, dy]] = CUT;
    let flat = |v: V3| -> V2 { [v[0], v[1]] };
    // (It goes on a little under the V, up to the shoulder; what is further under them is dark.)
    let under = 0.007;
    let (vx, wx) = (edge_at(flat(ARM.outer[0]), flat(ARM.outer[1]), cy) - under, edge_at(flat(ARM.outer[0]), flat(ARM.outer[1]), dy) - under);
    let end = dy + 0.004;
    b.face(&[[0.0, 1.002, 0.048], [0.054 * side, 1.0005, 0.048], p(vx + 0.002, cy, -0.003), p(wx + 0.001, dy, -0.001), p(0.0, end, -0.001)], stone::DEEP);
    b.face(&[p(vx, cy, 0.0), p(vx, SHOULDER.low[1], 0.0), p(cx + 0.003, SHOULDER.low[1], 0.0), p(cx, cy, 0.0), p(dx, dy, 0.0), p(wx, dy, 0.0)], stone::FLOOR);
    // The frame's end over it; its own, over the symbols.
    let profile: [(f64, fn(f64) -> f64); 7] = [
        (BAND.outer - 0.006, frame_at),
        (BAND.leaves[1], frame_at),
        (0.963, frame_at),
        (BAND.leaves[0], frame_at),
        (BAND.scales[1] + 0.0006, frame_at),
        (BAND.scales[1], slope_at),
        (BAND.lip, slope_at),
    ];
    let edge = profile.map(|(r, slope)| raised(r, side * cut_angle(r), slope(r)));
    // (The wall between leans, most of all halfway down, left of the chevron more than right of it.)
    let foot = edge.map(|[x, y, _]| p(side * x - 0.001 - (if side > 0.0 { 0.0015 } else { 0.0055 }) * sin((PI * (cy - y)) / (cy - dy)), y, 0.0));
    for i in 0..edge.len() - 1 {
        b.face_as(&[edge[i], edge[i + 1], foot[i + 1], foot[i]], stone::DARK, part::STONE, 0.0, [-side, 0.0, 0.0]);
    }
    b.face_as(&[p(0.0, end, 0.0), p(dx, dy, 0.0), [dx * side, dy, 0.028], [0.0, end, 0.028]], stone::DEEP, part::STONE, 0.0, [0.0, -1.0, 0.0]);
    b.line(&edge, 0.0005, 1.4, 0.2);
    plates(b, if side > 0.0 { PLATES_RIGHT } else { PLATES_LEFT }, &maze_at, 1.0);
}

/// How high a plate stands over what it is on: 3 mm.
const PLATE: f64 = 0.0009;
/// Flat plates standing out of a floor (`carving`): one high, or two. `flip`: the other way round (-1).
pub fn plates(b: &mut Build, list: &[&[i16]], floor: &dyn Fn(f64) -> f64, flip: f64) {
    for plate in list {
        let (level, xy) = (f64::from(plate[0]), &plate[1..]);
        let edge = Edge { hole: false, at: xy.chunks_exact(2).map(|q| [(flip * f64::from(q[0])) / 10000.0, f64::from(q[1]) / 10000.0]).collect() };
        let relief = Relief { low: (level - 1.0) * PLATE, high: level * PLATE, fine: 0.0003, bevel: 0.0001, edge: 0.0002 };
        raise(b, &[edge], &|[x, y]: V2, up: f64| [x, y, floor(y) + up], &relief, stone::PLATE, [0.0, 0.0, 1.0], stone::PLATE);
    }
}
