//! The dashboard's aft side (today's `ships/dash.ts` `dash`, its second half): before each seat a lit panel sloping down from the dashboard's edge,
//! the box under it; the console between the seats, its cream top up to the hump; the dialling board, narrower to its end.
use super::{CREAM, DASH, PAINT, face, prism, rect};
use crate::jumper::controls::{middle_desk, port_desk, starboard_desk};
use crate::jumper::mesh::{Mesh, colour, mat, mul};
use crate::jumper::relief::{Surface, inset};
use crate::jumper::{P2, V3};

const AMBER: V3 = [0.42, 0.2, 0.1];
const CRYSTAL: V3 = [0.62, 0.71, 0.8];
const LIGHT: V3 = [0.72, 0.84, 0.88];
const BLACK: V3 = [0.07, 0.07, 0.07];

pub(super) fn aft(mesh: &Mesh, floor: f64, from: f64) {
    let cabin = colour(mat::CABIN);
    let z = |d: f64| from + d;
    for side in [1.0, -1.0] {
        let (near, far) = ([z(2.23), 0.8], [z(DASH.aft), 0.935]);
        let top = face(floor, near, far);
        let x_ = |x: f64| side * x;
        let (x0, x1) = (0.25, 1.0);
        prism(mesh, floor, &[[z(2.235), 0.64], [z(2.22), 0.78], near, far, [z(DASH.aft), 0.64]], x_(0.21), x_(1.17), mul(cabin, 0.75), mat::CABIN, None);
        mesh.slab(&top.surf, &rect(x_(x0), x_(x1), 0.012, top.long - 0.008), 0.0, 0.006, mul(PAINT, 0.8), mat::CABIN, None);
        mesh.laid(&top.surf, &rect(x_(x0 + 0.01), x_(x1 - 0.01), 0.02, top.long - 0.016), 0.0072, LIGHT, mat::LAMP, false, None);
        let put = |[a, b]: P2| [x_(x0 + 0.005 + a * 0.985), 0.012 + b * (top.long - 0.02) / 0.29];
        if side > 0.0 {
            port_desk(mesh, &top.surf, &put, 0.0074);
        } else {
            starboard_desk(mesh, &top.surf, &put, 0.0074);
        }
    }
    // The console between the seats: its cream top up to the hump; its foot.
    let top = [[z(DASH.cream), 0.915], [z(DASH.crest), 0.988]];
    let w = 0.19;
    let foot = [[z(DASH.top), 0.0], [z(DASH.top), 0.72], [z(DASH.cream) - 0.01, 0.885], top[0], top[1], [z(DASH.crest), 0.0]];
    prism(mesh, floor, &foot, -w - 0.01, w + 0.01, mul(cabin, 0.72), mat::CABIN, None);
    let cream = face(floor, top[0], top[1]);
    mesh.laid(&cream.surf, &rect(-w + 0.008, w - 0.008, 0.006, cream.long - 0.004), 0.002, mul(CREAM, 0.98), mat::LAMP, false, None);
    middle_desk(mesh, &cream.surf, &|[a, b]| [-a, 0.008 + (b * (cream.long - 0.014)) / 0.26], 0.0022);
    board(mesh, floor, from);
}
/// The dialling board, narrower to its end: keys of amber crystal in rows, each split in two, one blue at the end.
fn board(mesh: &Mesh, floor: f64, from: f64) {
    let cabin = colour(mat::CABIN);
    let z = |d: f64| from + d;
    let wide = |d: f64| 0.085 + (0.235 - 0.085) * ((d - DASH.board) / (DASH.top - DASH.board));
    let plan = |d: f64, by: f64| [[-wide(d) + by, z(d)], [wide(d) - by, z(d)]];
    let flat = Surface::new(move |x, along, o| [x, floor + o, along], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let board = |a: f64, b: f64, by: f64| [plan(a, by)[0], plan(a, by)[1], plan(b, by)[1], plan(b, by)[0]];
    mesh.slab(&flat, &board(DASH.board, DASH.top + 0.06, 0.0), DASH.keys - 0.05, DASH.keys, mul(PAINT, 0.9), mat::CABIN, None);
    mesh.laid(&flat, &board(DASH.board, DASH.top + 0.06, 0.0), DASH.keys - 0.05, mul(PAINT, 0.5), mat::CABIN, true, None);
    mesh.slab(&flat, &board(DASH.board + 0.04, DASH.top + 0.06, 0.035), 0.0, DASH.keys - 0.05, mul(cabin, 0.7), mat::CABIN, None);
    mesh.laid(&flat, &board(DASH.board + 0.012, DASH.top - 0.002, 0.014), DASH.keys + 0.002, mul(BLACK, 1.3), mat::CABIN, false, None);
    let (rows, across) = (4, 3);
    let on = |r: usize, q: usize| {
        let d = DASH.board + 0.018 + ((DASH.top - DASH.board - 0.026) * r as f64) / rows as f64;
        let w = wide(d) - 0.018;
        [-w + (2.0 * w * q as f64) / across as f64, z(d)]
    };
    // (Each of clear glass, its colour in it.)
    let key = |shape: &[P2], col: V3| {
        mesh.slab(&flat, &inset(shape, 0.003), DASH.keys + 0.002, DASH.keys + 0.016, mul(CRYSTAL, 0.8), mat::LAMP, None);
        mesh.laid(&flat, &inset(shape, 0.0055), DASH.keys + 0.0166, col, mat::LAMP, false, None);
    };
    for r in 0..rows {
        for q in 0..across {
            let cell = [on(r, q), on(r, q + 1), on(r + 1, q + 1), on(r + 1, q)];
            if r == 0 && q == 1 {
                key(&cell, [0.08, 0.33, 0.62]);
            } else {
                for t in [[0, 1, 2], [0, 2, 3]] {
                    key(&t.map(|k| cell[k]), AMBER);
                }
            }
        }
    }
}
