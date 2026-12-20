//! What holds a pod's panel to the hull (today's `ships/engine.ts` `stage`, `rails`, `strut`): a broad flat piston, rails pinned under the cabin's
//! bench and so many lengths, one in another, each a little thinner and narrower than the one before, a collar round each one's outer end; the bars
//! the engine swings up on. Each made along its own x from the hull's pin (y square to it, z along the ship).
use super::{DARK, METAL, PALE, STEEL, WHITE};
use crate::jumper::mesh::{Mesh, colour, mat, mul};
use crate::jumper::relief::Surface;
use crate::jumper::{P2, V3};

/// A bar between two pins, so long: along its own z from the first, flat, its edges cut.
pub fn strut(mesh: &Mesh, long: f64) {
    let line = Surface::new(|z, y, o| [o, y, z], |_, _| [1.0, 0.0, 0.0], Vec::new());
    let shape: [P2; 8] =
        [[-0.03, -0.018], [-0.018, -0.032], [long + 0.018, -0.032], [long + 0.03, -0.018], [long + 0.03, 0.018], [long + 0.018, 0.032], [-0.018, 0.032], [-0.03, 0.018]];
    mesh.slab(&line, &shape, -0.011, 0.011, PALE, METAL, None);
    mesh.laid(&line, &shape, -0.011, PALE, METAL, true, None);
}

/// How many lengths.
pub const STAGES: usize = 3;
/// The rams on the second length: so far either way of its middle, how thick, along it from where to where, a dark band round the middle of each,
/// a white clamp in that.
pub struct Rams {
    pub at: f64,
    pub r: f64,
    pub from: f64,
    pub to: f64,
    pub band: f64,
    pub clamp: f64,
}
pub const RAMS: Rams = Rams { at: 0.36, r: 0.028, from: 0.365, to: 0.705, band: 0.055, clamp: 0.01 };
/// The slots in the first length's top they lie in shut: so wide either way of them, from so far along it.
const SLOT: [f64; 2] = [0.035, 0.345];
/// The box round the first length's end: from where to where along it, how far beyond its sides and under its foot.
pub const HEAD: [f64; 4] = [0.5, 0.715, 0.032, 0.03];
/// Across the first length's top, from one side to the other: what is left of it either side of its slots.
fn slotted(w: f64) -> [P2; 3] {
    [[-w, -RAMS.at - SLOT[0]], [SLOT[0] - RAMS.at, RAMS.at - SLOT[0]], [RAMS.at + SLOT[0], w]]
}
/// The first length's half thickness and half width; how much less each next one's are; where its body starts and stops short of either pin (the
/// last's further); its collar; how thick its top and its foot are, and how far its side is sunk between them.
struct Plate {
    thick: f64,
    thinner: f64,
    wide: f64,
    narrower: f64,
    from: f64,
    short: f64,
    last: f64,
    collar: f64,
    lip: f64,
    sunk: f64,
}
const PLATE: Plate = Plate { thick: 0.046, thinner: 0.005, wide: 0.45, narrower: 0.055, from: 0.025, short: 0.03, last: 0.085, collar: 0.045, lip: 0.013, sunk: 0.012 };
/// A length's half thickness and half width, and where its body starts and stops along it, so long between the pins (`k` from 1, by the hull).
pub fn plate_of(k: usize, long: f64) -> [f64; 4] {
    let less = (k - 1) as f64;
    [PLATE.thick - PLATE.thinner * less, PLATE.wide - PLATE.narrower * less, PLATE.from, long - if k == STAGES { PLATE.last } else { PLATE.short }]
}
/// A box so far along the ship from a middle.
#[allow(clippy::too_many_arguments)]
fn block(mesh: &Mesh, z: f64, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2, c: V3, mat: f64) {
    mesh.block([x0, y0, z + z0], [x1, y1, z + z1], c, mat);
}
/// A rib across the channel down a length's side, its face at `side` along the ship, so high either way of the middle: its face and its sides only.
fn rib(mesh: &Mesh, side: f64, x: f64, high: f64, way: f64, c: V3) {
    let (face, foot, wide) = (side, side - way * (PLATE.sunk + 0.002), 0.016);
    mesh.flat(&[[x, -high, face], [x + wide, -high, face], [x + wide, high, face], [x, high, face]], [0.0, 0.0, way], c, mat::HULL);
    for (at, n) in [(x, -1.0), (x + wide, 1.0)] {
        mesh.flat(&[[at, -high, foot], [at, -high, face], [at, high, face], [at, high, foot]], [n, 0.0, 0.0], mul(c, 0.86), mat::HULL);
    }
}
/// The first length's end: its top and band open over the rams' slots; the box round it, a cheek beyond each side, a plate under its foot, paler.
fn first(mesh: &Mesh, z: f64, [t, w, to, open]: [f64; 4], col: V3, band: V3) {
    let hull = mat::HULL;
    for [z0, z1] in slotted(w) {
        block(mesh, z, [open, to], [t - PLATE.lip, t], [z0, z1], col, hull);
    }
    for [z0, z1] in slotted(w + 0.01) {
        block(mesh, z, [to - PLATE.collar, to], [-t - 0.006, t + 0.006], [z0, z1], band, hull);
    }
    for way in [-1.0, 1.0] {
        block(mesh, z, [to - PLATE.collar, to], [-t - 0.006, t - PLATE.lip], [way * RAMS.at - SLOT[0], way * RAMS.at + SLOT[0]], band, hull);
    }
    let pale = mul(colour(hull), 1.45);
    let [from, till, side, under] = HEAD;
    for way in [-1.0, 1.0] {
        let across = [if way > 0.0 { w + 0.002 } else { -w - side }, if way > 0.0 { w + side } else { -w - 0.002 }];
        block(mesh, z, [from, till], [-t - under, t + 0.004], across, pale, hull);
    }
    block(mesh, z, [from, till], [-t - under, -t - 0.002], [-w - 0.002, w + 0.002], pale, hull);
}
/// The rams lying on the second length, sunk a little in it, each a dark band round its middle and a white clamp in that, the clamp's foot on it.
fn rams(mesh: &Mesh, z: f64, t: f64) {
    let middle = (RAMS.from + RAMS.to) / 2.0;
    for way in [-1.0, 1.0] {
        let (at, y) = (z + way * RAMS.at, t + RAMS.r - 0.003);
        mesh.rod([RAMS.from, y, at], [RAMS.to, y, at], RAMS.r, WHITE, METAL);
        mesh.rod([middle - RAMS.band, y, at], [middle + RAMS.band, y, at], RAMS.r + 0.0015, mul(DARK, 1.6), METAL);
        mesh.rod([middle - RAMS.clamp, y, at], [middle + RAMS.clamp, y, at], RAMS.r + 0.003, WHITE, METAL);
        block(mesh, z, [middle - RAMS.clamp, middle + RAMS.clamp], [t - 0.002, y], [way * RAMS.at - RAMS.r - 0.003, way * RAMS.at + RAMS.r + 0.003], mul(WHITE, 0.9), METAL);
    }
}
/// A length of the piston, `k` from 1, by the hull: as long as the way between the pins is shut (`long`), its middle so far along (`z`).
pub fn stage(mesh: &Mesh, k: usize, z: f64, long: f64) {
    let [t, w, from, to] = plate_of(k, long);
    let (hull, kf) = (colour(mat::HULL), k as f64);
    let col = mul(hull, 1.12 - 0.025 * kf);
    // (A beam: its top and its foot full width, its sides sunk between them, a rib across each every so far; a band round its outer end.)
    let (is_first, band) = (k == 1, mul(hull, 1.3 - 0.025 * kf));
    let open = if is_first { SLOT[1] } else { to };
    block(mesh, z, [from, to], [-t, t - PLATE.lip], [PLATE.sunk - w, w - PLATE.sunk], col, mat::HULL);
    block(mesh, z, [from, to], [-t, PLATE.lip - t], [-w, w], col, mat::HULL);
    block(mesh, z, [from, open], [t - PLATE.lip, t], [-w, w], col, mat::HULL);
    let mut x = from + 0.07;
    while x < to - PLATE.collar - 0.03 {
        if !(is_first && x + 0.016 > HEAD[0]) {
            for way in [-1.0, 1.0] {
                rib(mesh, z + way * w, x, t - PLATE.lip, way, mul(col, 0.9));
            }
        }
        x += 0.14;
    }
    if is_first {
        first(mesh, z, [t, w, to, open], col, band);
    } else {
        block(mesh, z, [to - PLATE.collar, to], [-t - 0.006, t + 0.006], [-w - 0.01, w + 0.01], band, mat::HULL);
    }
    if k == 2 {
        rams(mesh, z, t);
    }
    // (The last one's eye round the panel's pin, a web to it.)
    if k == STAGES {
        block(mesh, z, [to - 0.02, long - 0.018], [-0.02, 0.02], [-0.19, 0.19], mul(STEEL, 0.9), METAL);
        mesh.rod([long, 0.0, z - 0.19], [long, 0.0, z + 0.19], 0.024, mul(STEEL, 0.9), METAL);
    }
}
/// How far short of the panel's pin the rails stop.
pub const RAILS_SHORT: f64 = 0.3;
/// Its rails: a wall either side of the first length, a flange under each of its edges, their eye round the hull's pin.
pub fn rails(mesh: &Mesh, z: f64, long: f64) {
    let [t, w, _, _] = plate_of(1, long);
    let to = long - RAILS_SHORT;
    let col = mul(colour(mat::HULL), 0.9);
    for way in [-1.0, 1.0] {
        block(mesh, z, [0.0, to], [-t - 0.006, t + 0.001], [way * (w + 0.003), way * (w + 0.02)], col, mat::HULL);
        block(mesh, z, [0.03, to], [-t - 0.006, -t - 0.001], [way * (w - 0.025), way * (w + 0.003)], col, mat::HULL);
    }
    mesh.rod([0.0, 0.0, z - w - 0.02], [0.0, 0.0, z + w + 0.02], 0.026, mul(STEEL, 0.9), METAL);
}
