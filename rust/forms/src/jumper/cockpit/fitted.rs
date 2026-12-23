//! What is fitted in the cockpit (today's `ships/cockpit.ts` `fittings`, `desk`): a wall's fittings by the seats in front; a desk across the corner
//! aft of a seat.
use super::{board, lit_panels};
use crate::jumper::mesh::{Mesh, add, colour, cross, mat, mul, sub, unit};
use crate::jumper::relief::{Surface, inset};
use crate::jumper::room::{Side, WALL, outlined, panel, sloped};
use crate::jumper::sheet::holes;
use crate::jumper::{P2, V3};
use base::sums::length;

const DARK: V3 = [0.04, 0.038, 0.034];
const AMBER: V3 = [0.6, 0.24, 0.12];
const CRYSTAL: V3 = [0.8, 0.9, 0.98];
fn rect(a0: f64, a1: f64, b0: f64, b1: f64) -> [P2; 4] {
    [[a0, b0], [a1, b0], [a1, b1], [a0, b1]]
}

/// A wall's fittings by the seats in front, about its first post: a plate the lit panels stand on, over the green one a gauge's housing on plates
/// in steps, a dark shelf between; fore of the post slanting slots over the last panel.
pub(super) fn fittings(mesh: &Mesh, s: &Side, first: f64) {
    let cabin = colour(mat::CABIN);
    // (All off the wall's own plane: how far off it what is so far out from the middle stands.)
    let wall = board(s, WALL[0][0], first);
    let off = |out: f64| WALL[0][0] - out;
    let plate = [[-0.7, 1.215], [-0.5, 1.215], [-0.395, 1.33], [-0.35, 1.215], [-0.12, 1.215], [-0.08, 1.29], [-0.09, 1.4], [-0.15, 1.47], [-0.7, 1.47]];
    mesh.slab(&wall, &plate, 0.0, off(1.022), mul(cabin, 1.0), mat::CABIN, None);
    outlined(mesh, &wall, &plate, 0.0, off(1.022), &|i| i == 7);
    mesh.slab(&wall, &[[-0.3985, 1.378], [-0.3955, 1.378], [-0.369, 1.466], [-0.372, 1.466]], off(1.022), off(1.0212), mul(cabin, 0.45), mat::CABIN, None);
    for l in lit_panels() {
        // (A little smaller a sheet's tile on one side than where it is on the other: the same on both, seen from inside.)
        let base = if l.frame[0][0] > 0.0 { 0.0 } else { off(1.022) };
        let surf = Surface::new(|a, b, o| wall.at(a, b, base + o), |a, b| wall.out(a, b), Vec::new());
        panel(mesh, &surf, l.frame, l.opening, off(0.985) - base, l.skirt, l.light, l.tile);
    }
    // The housing: two plates in steps behind it, its face with a window in it, its fore side sloping back, a shelf in the dark under it.
    let low = [[-0.33, 1.375], [-0.086, 1.375], [-0.1535, 1.472], [-0.173, 1.473], [-0.184, 1.486], [-0.33, 1.486]];
    mesh.slab(&wall, &low, off(1.022), off(1.014), mul(cabin, 1.06), mat::CABIN, None);
    let high = [[-0.33, 1.385], [-0.112, 1.385], [-0.162, 1.46], [-0.18, 1.4615], [-0.191, 1.4745], [-0.33, 1.4745]];
    mesh.slab(&wall, &high, off(1.014), off(1.006), mul(cabin, 1.1), mat::CABIN, None);
    let front = [[-0.343, 1.412], [-0.176, 1.411], [-0.213, 1.477], [-0.279, 1.476]];
    let root = [[-0.36, 1.41], [-0.145, 1.409], [-0.186, 1.48], [-0.29, 1.479]];
    sloped(mesh, &wall, &root, &front, off(1.006), off(0.978), mul(cabin, 1.15));
    mesh.laid(&wall, &front, off(0.978), mul(cabin, 1.02), mat::CABIN, false, None);
    mesh.laid(&wall, &[[-0.303, 1.43], [-0.207, 1.43], [-0.22, 1.459], [-0.277, 1.459]], off(0.978) + 0.0012, DARK, mat::GAP, false, None);
    for a in [-0.287, -0.262, -0.238] {
        let mark = [[a, 1.4325], [a + 0.016, 1.4325], [a + 0.022, 1.4475], [a + 0.026, 1.4565], [a + 0.013, 1.4565], [a + 0.007, 1.4475]];
        mesh.laid(&wall, &mark, off(0.978) + 0.0022, [0.36, 0.35, 0.39], mat::CABIN, false, None);
    }
    mesh.slab(&wall, &[[-0.35, 1.377], [-0.147, 1.377], [-0.15, 1.4095], [-0.35, 1.4095]], off(1.014), off(1.0), mul(cabin, 0.4), mat::CABIN, None);
    // Fore of the post: two dark slots up and fore, the strip between them, the plate they are cut in.
    let over = [[0.004, 1.41], [0.4, 1.41], [0.3, 1.552], [0.004, 1.552]];
    mesh.slab(&wall, &over, 0.0, 0.012, mul(cabin, 1.0), mat::CABIN, None);
    for [a, h] in [[0.006, 1.418], [0.036, 1.418]] {
        let (up, along) = (1.545 - h, 0.118);
        mesh.laid(&wall, &[[a, h], [a + 0.016, h], [a + 0.016 + along, h + up], [a + along, h + up]], 0.0132, DARK, mat::GAP, false, None);
        let strip = [[a + 0.016, h], [a + 0.0185, h], [a + 0.0185 + along, h + up], [a + 0.016 + along, h + up]];
        mesh.laid(&wall, &strip, 0.0136, mul(cabin, 1.5), mat::CABIN, false, None);
    }
}

/// A desk across the corner aft of a seat: a cabinet, its screen facing fore and inboard, a hood of light along its head, under that a field cut
/// like the panels' sheets, its holes raised; before it a top lit amber.
pub(super) fn desk(mesh: &Mesh, s: &Side, from: f64) {
    let cabin = colour(mat::CABIN);
    let (high, top) = (0.76, 0.99);
    // (Its corners, out from the middle and forward of the bulkhead: its screen's inner and outer ends, its back; its top's edge.)
    let deep = WALL[0][0] - 0.004;
    let (a, b, c) = ([0.737, 0.6], [deep, 0.812], [deep, 0.6]);
    let edge = [[0.775, 0.86], [deep, 1.005]];
    let (side, floor) = (s.side, s.floor);
    let on = move |[x, d]: P2, h: f64| [side * x, floor + h, from + d];
    let level = |h: f64| Surface::new(move |x, d, o| [side * x, floor + h + o, from + d], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let along = unit(sub(on(b, 0.0), on(a, 0.0)));
    let way = unit(cross(along, [0.0, 1.0, 0.0]));
    let out = if way[2] > 0.0 { way } else { mul(way, -1.0) };
    let long = length([b[0] - a[0], b[1] - a[1]]);
    let screen = Surface::new(move |u, h, o| add(add(on(a, h), mul(along, u)), mul(out, o)), move |_, _| out, Vec::new());
    // The cabinet: its screen, its back, its hollow head.
    mesh.laid(&screen, &rect(0.0, long, 0.0, top), 0.0, mul(cabin, 0.95), mat::CABIN, false, None);
    let behind = unit(sub(on(a, 0.0), on(c, 0.0)));
    let rear = Surface::new(move |u, h, o| add(add(on(c, h), mul(behind, u)), [0.0, 0.0, -o]), |_, _| [0.0, 0.0, -1.0], Vec::new());
    mesh.laid(&rear, &rect(0.0, c[0] - a[0], 0.0, top), 0.0, mul(cabin, 0.7), mat::CABIN, false, None);
    let rim = [a, b, c];
    mesh.laid(&level(top), &rim, 0.0, mul(cabin, 0.3), mat::CABIN, false, None);
    let within = inset(&rim, 0.016);
    for i in 0..3 {
        let j = (i + 1) % 3;
        mesh.slab(&level(top), &[rim[i], rim[j], within[j], within[i]], 0.0, 0.006, mul(cabin, 1.1), mat::CABIN, None);
    }
    // (The hood: a strip of light set back under it, the field under that in a frame.)
    mesh.slab(&screen, &rect(0.0, long, top - 0.016, top), 0.0, 0.022, mul(cabin, 0.9), mat::CABIN, None);
    let strip = [[0.012, top - 0.07], [long - 0.004, top - 0.07], [long - 0.004, top - 0.02], [0.026, top - 0.02]];
    mesh.laid(&screen, &strip, 0.004, [0.86, 0.83, 0.7], mat::LAMP, false, None);
    let field = rect(0.022, long - 0.012, high + 0.028, top - 0.084);
    mesh.slab(&screen, &inset(&field, -0.006), 0.0, 0.005, mul(cabin, 1.05), mat::CABIN, None);
    mesh.laid(&screen, &field, 0.0058, mul(cabin, 0.8), mat::CABIN, false, None);
    for hole in holes(&inset(&field, 0.004), [0.14, high + 0.09]) {
        mesh.slab(&screen, &hole, 0.0058, 0.0078, mul(cabin, 0.9), mat::CABIN, None);
    }
    // Its top, lit amber, things of crystal on it; the box under it.
    let flat = [a, edge[0], edge[1], b];
    mesh.slab(&level(0.0), &flat, high - 0.045, high, mul(cabin, 1.05), mat::CABIN, None);
    mesh.laid(&level(high - 0.045), &flat, 0.0, mul(cabin, 0.5), mat::CABIN, true, None);
    mesh.laid(&level(high), &inset(&flat, 0.016), 0.002, AMBER, mat::LAMP, false, None);
    for [x, d, w, l] in [[0.86, 0.76, 0.03, 0.09], [0.94, 0.83, 0.07, 0.05], [0.82, 0.8, 0.02, 0.03]] {
        mesh.slab(&level(high), &rect(x, x + w, d, d + l), 0.002, 0.018, CRYSTAL, mat::LAMP, None);
    }
    mesh.slab(&level(0.0), &[a, [0.79, 0.74], [deep, 0.9], b], 0.0, high - 0.045, mul(cabin, 0.55), mat::CABIN, None);
}
