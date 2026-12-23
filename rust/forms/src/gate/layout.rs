//! The Milky Way gate's measures (today's `gate3d/layout.ts`), in radii of the frame's outer edge: x across and y up as the top chevron has them, z
//! towards the viewer from the middle of its depth.
use std::f64::consts::PI;

use base::sums::{asin, cos, sin};

use super::{V2, V3};

/// Symbols on the ring, chevrons on the frame.
pub const SYMBOLS: usize = 39;
pub const CHEVRONS: usize = 9;
pub const DEG: f64 = PI / 180.0;
/// The frame's outer edge, m.
pub const RADIUS: f64 = 3.3;
/// How much higher than the art's it stands, in gate sizes.
pub const RAISED: f64 = 22.0 / 800.0;

/// How far from the middle each band begins and ends.
pub struct Band {
    pub outer: f64,
    pub leaves: V2,
    pub scales: V2,
    pub lip: f64,
    pub rim: f64,
    pub tiles: V2,
    pub slots: V2,
    pub bricks: V2,
    pub zigzag: V2,
    pub opening: f64,
}
pub const BAND: Band = Band {
    outer: 1.0,
    leaves: [0.944, 0.982],
    scales: [0.9128, 0.9255],
    lip: 0.911,
    rim: 0.8266,
    tiles: [0.82, 0.8257],
    slots: [0.7987, 0.8172],
    bricks: [0.796, 0.7983],
    zigzag: [0.7856, 0.7947],
    opening: 0.779,
};

/// How far each thing stands towards the viewer; a sign and a ridge, over the ring they are on.
pub struct Rise {
    pub inside: f64,
    pub lip: f64,
    pub edge: f64,
    pub wedge: f64,
    pub symbol: f64,
    pub ridge: f64,
}
pub const RISE: Rise = Rise { inside: 0.014, lip: 0.0455, edge: 0.0715, wedge: 0.0765, symbol: 0.004, ridge: 0.0036 };

/// A slope through places (how far out, how high), so far out.
pub fn through(places: &[V2], r: f64) -> f64 {
    let mut i = 1;
    while i < places.len() - 1 && r > places[i][0] {
        i += 1;
    }
    let ([r0, z0], [r1, z1]) = (places[i - 1], places[i]);
    z0 + ((z1 - z0) * (r - r0)) / (r1 - r0)
}
/// How high the gate's face is, so far from the middle: the rim and the slope behind it, the symbol ring, the slope of the scales, the frame's bands.
pub fn rim_at(r: f64) -> f64 {
    through(&[[BAND.opening, RISE.inside], [BAND.tiles[0], 0.034]], r)
}
pub fn tile_at(r: f64) -> f64 {
    through(&[[BAND.tiles[0], 0.034], [BAND.rim, 0.029]], r)
}
pub fn ring_at(r: f64) -> f64 {
    through(&[[BAND.rim, 0.024], [BAND.lip, 0.0373]], r)
}
pub fn slope_at(r: f64) -> f64 {
    through(&[[BAND.lip, RISE.lip], [BAND.scales[1], 0.0552]], r)
}
pub fn frame_at(r: f64) -> f64 {
    through(&[[0.9262, 0.0555], [BAND.outer, RISE.edge]], r)
}
/// The maze beside each chevron, sunk under the frame's face, so far out.
pub fn maze_at(r: f64) -> f64 {
    through(&[[0.908, 0.0415], [0.985, 0.0595]], r)
}

/// The rim of plates right round the gate's edge: how far out its floor is, how high a plate stands on it, how far from the middle it goes; how far
/// along the edge from a chevron's middle it begins, then its plates.
pub struct Collar {
    pub floor: f64,
    pub tall: f64,
    pub wide: f64,
    pub from: f64,
    pub plates: f64,
}
pub const COLLAR: Collar = Collar { floor: 1.0197, tall: 0.0015, wide: 0.0165, from: 0.0425, plates: 0.0555 };

/// How many degrees an arch and a scale of the frame take; how many small scales and slots go round a ninth of the rim.
pub const STEP_ARCHES: f64 = 1.07;
pub const STEP_SCALES: f64 = 2.171;
pub const COUNT_TILES: usize = 27;
pub const COUNT_SLOTS: usize = 75;
/// The rim's slots in runs from the seam under the chevron, anticlockwise: slots, then gaps.
pub const RUNS: [[usize; 2]; 8] = [[2, 1], [14, 2], [11, 1], [2, 1], [13, 1], [2, 1], [19, 1], [4, 0]];
/// The rim's zigzag, anticlockwise from that seam: where each corner is (of `ZIGZAG_ROUND`), whether it is out or in; the triangles over its long flats.
pub const ZIGZAG_ROUND: f64 = 37.5;
#[rustfmt::skip]
pub const ZIGZAG_CORNERS: [V2; 33] = [
    [0.0, 0.5], [0.5, 1.0], [1.5, 0.0], [2.5, 1.0], [3.5, 0.0], [5.5, 0.0], [6.5, 1.0], [7.5, 0.0], [8.5, 1.0], [9.5, 0.0], [11.5, 0.0], [12.5, 1.0], [13.5, 0.0], [14.5, 1.0], [15.5, 0.0], [16.5, 1.0], [17.5, 0.0], [19.5, 0.0],
    [20.5, 1.0], [21.5, 0.0], [22.6, 1.0], [23.6, 0.0], [24.7, 1.0], [25.7, 0.0], [26.7, 1.0], [27.7, 0.0], [28.7, 1.0], [29.7, 0.0], [30.7, 1.0], [31.7, 0.0], [35.7, 0.0], [36.7, 1.0], [37.5, 0.5],
];
pub const ZIGZAG_TRIANGLES: [f64; 5] = [4.5, 10.5, 18.5, 33.0, 34.5];
/// The screws in the frame's plain edge, degrees from the chevron: after it (clockwise), before it; how far out.
pub const SCREWS_AFTER: [f64; 3] = [11.13, 13.22, 20.0];
pub const SCREWS_BEFORE: [f64; 3] = [9.21, 10.32, 12.48];
pub const SCREWS_AT: f64 = 0.9915;

/// The opening's inner side: between two lips a sunken channel; down its middle a rail, in bars of uneven lengths (degrees, once round a ninth), a
/// block across between two (`gap`, the block's own length); a notch in one lip or the other beside the long ones.
pub struct Inside {
    pub lip: f64,
    pub channel: f64,
    pub rail: f64,
    pub block: f64,
    pub deep: f64,
    pub bars: [f64; 7],
    pub gap: V2,
    pub notch: f64,
}
pub const INSIDE: Inside =
    Inside { lip: 0.0108, channel: 0.0101, rail: 0.0029, block: 0.0079, deep: 0.0012, bars: [5.2, 2.9, 6.6, 2.9, 4.1, 2.9, 7.7], gap: [1.1, 0.5], notch: 1.1 };

/// A chevron's right half, (x, y, how high). The V: its outer edge, the ridge along it, its inner edge, each from its head to its foot; where its
/// lamps end (y), how many.
pub struct Arm {
    pub outer: [V3; 2],
    pub ridge: [V3; 2],
    pub inner: [V3; 2],
    pub lamps: f64,
    pub slats: usize,
}
pub const ARM: Arm = Arm {
    outer: [[0.0934, 0.994, 0.069], [0.02, 0.8726, 0.0395]],
    ridge: [[0.0543, 0.994, 0.0712], [0.0187, 0.8907, 0.0475]],
    inner: [[0.046, 0.994, 0.0675], [0.0137, 0.8975, 0.0465]],
    lamps: 0.9285,
    slats: 6,
};
/// The frame's end beside it; the frame's corner there is cut straight, at this height, as far round as this (degrees).
pub const CUT: [V2; 2] = [[0.1181, 0.9851], [0.0716, 0.908]];
pub const CORNER_CUT_Y: f64 = 0.9851;
pub const CORNER_CUT_TO: f64 = 9.85;
/// The wedge between its arms, from its top, over its fold, to its foot: its outer edge, its lamp's; the corner of the hollow at its crook; where its
/// lamp shines from (y).
pub struct Wedge {
    pub outer: [V3; 3],
    pub lamp: [V3; 3],
    pub hollow: V3,
    pub hot: f64,
}
pub const WEDGE: Wedge = Wedge {
    outer: [[0.0502, 1.0265, 0.0645], [0.0402, 1.0008, RISE.wedge], [0.0123, 0.9102, 0.0557]],
    lamp: [[0.0389, 1.0225, 0.0635], [0.031, 1.0005, 0.0745], [0.011, 0.9397, 0.0606]],
    hollow: [0.0078, 0.92, 0.0582],
    hot: 0.981,
};
/// The shoulder beside it: its front edge straight, from `low` to its tip; its back edge, curved, from its tip to `top`; the corner cut off it towards
/// the wedge, from `end` to `corner`; `under`: where its tip, cut back, comes down to the gate's edge.
pub struct Shoulder {
    pub low: V3,
    pub tip: V3,
    pub back: [V3; 2],
    pub top: V3,
    pub corner: V3,
    pub end: V3,
    pub under: V3,
}
pub const SHOULDER: Shoulder = Shoulder {
    low: [0.0671, 0.9955, 0.067],
    tip: [0.243, 0.9868, 0.064],
    back: [[0.205, 0.9952, 0.065], [0.118, 1.0122, 0.0665]],
    top: [0.0719, 1.0169, 0.067],
    corner: [0.0645, 1.0179, 0.0635],
    end: [0.0555, 1.0016, 0.0606],
    under: [0.219, 0.9797, 0.047],
};

/// The iris: twenty blades, each an arc of the ring behind its rim, `inner` to `outer` from the middle, held at its first end (`pivot` from the
/// middle), going anticlockwise for `sweep` degrees, from `taper` on narrowing to a long point; from `low` at its held end to `high` at its point.
pub struct Blades {
    pub count: usize,
    pub pivot: f64,
    pub inner: f64,
    pub outer: f64,
    pub sweep: f64,
    pub taper: f64,
    pub low: f64,
    pub high: f64,
}
pub const BLADES: Blades = Blades { count: 20, pivot: 0.8847, inner: 0.785, outer: 0.9884, sweep: 86.5, taper: 46.0, low: 0.002, high: 0.0113 };

/// How open the hole is through the time it takes to shut: how much of the time; how much of the opening.
// (0.318 is a measure read off the clip, not 1 / pi.)
#[allow(clippy::approx_constant)]
#[rustfmt::skip]
pub const SHUTTING: [V2; 23] = [
    [0.0, 1.02], [0.049, 0.89], [0.082, 0.79], [0.115, 0.7], [0.148, 0.63], [0.18, 0.57], [0.213, 0.52], [0.246, 0.475], [0.279, 0.43], [0.311, 0.387], [0.344, 0.348], [0.377, 0.318],
    [0.41, 0.297], [0.475, 0.27], [0.54, 0.251], [0.607, 0.234], [0.672, 0.215], [0.705, 0.203], [0.738, 0.185], [0.803, 0.139], [0.869, 0.084], [0.934, 0.036], [1.0, -0.005],
];

/// How far the blades have swung in, radians, for a hole so wide (of the opening).
pub fn swing_for(hole: f64) -> f64 {
    let moved = (BLADES.inner - hole * BAND.opening).max(0.0);
    2.0 * asin((moved / (2.0 * BLADES.pivot)).min(1.0))
}

/// A place `r` from the middle, turned `a` radians clockwise from the top.
pub fn polar(r: f64, a: f64) -> V2 {
    [r * sin(a), r * cos(a)]
}
