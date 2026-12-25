//! The inner rim and the opening's inner side (today's `gate3d/mesh.ts` `rim`, `inside`): the small scales on its outer slope, its slots, a row of
//! bricks, the zigzag, its edge; then the channel between two lips that looks at the gate's middle.
use std::f64::consts::PI;

use base::sums::{cos, sin};

use super::build::Build;
use super::frame::{HALF, laid, raised, ring, scale};
use super::layout::{BAND, COUNT_SLOTS, COUNT_TILES, DEG, INSIDE, RISE, RUNS, ZIGZAG_CORNERS, ZIGZAG_ROUND, ZIGZAG_TRIANGLES, polar, ring_at, tile_at};
use super::{V2, V3, mix, part, stone};

const ROUND: V2 = [-HALF, HALF];

/// The rim's outer slope, down to the symbols: small scales, a groove between two.
fn tiles(b: &mut Build) {
    let ([a0, _], [t0, t1]) = (ROUND, BAND.tiles);
    let tile = (2.0 * HALF) / COUNT_TILES as f64;
    for i in 0..COUNT_TILES {
        let a = a0 + (i as f64 + 0.5) * tile;
        let own = |r: f64, way: f64| laid(polar(r, a + way * 0.45 * tile), &tile_at, 0.0);
        scale(b, [own(t1, -1.0), own(t1, 1.0), own(t0 + 0.0004, 1.0), own(t0 + 0.0004, -1.0)], 0.0026, stone::RIM, [8, 2]);
        b.line(&[laid(polar(t0, a + tile / 2.0), &tile_at, 0.0), laid(polar(t1, a + tile / 2.0), &tile_at, 0.0)], 0.0008, 0.35, 0.0);
    }
}

/// The slots, hollow, each in its outline, its foot catching the light; the screws between two runs. From the seam under the chevron, anticlockwise.
fn slots(b: &mut Build, at: &dyn Fn(f64) -> f64) {
    let [s0, s1] = BAND.slots;
    let pitch = (2.0 * HALF) / COUNT_SLOTS as f64;
    let mut n = 0.0;
    for [slots, gaps] in RUNS {
        for _ in 0..slots {
            let a = -(n + 0.5) * pitch;
            let on = |across: f64, r: f64| laid(polar(r, a + across * pitch), at, 0.0);
            let end = 0.0034;
            let cap = |r: f64, way: f64| [0.0, 1.0, 2.0, 3.0, 4.0].map(|k| on(-way * 0.44 * cos((k * PI) / 4.0), r + way * end * sin((k * PI) / 4.0)));
            let outline: Vec<V3> = cap(s1 - end, 1.0).into_iter().chain(cap(s0 + end, -1.0)).chain([on(-0.44, s1 - end)]).collect();
            b.line(&outline, -0.00035, 0.5, 0.8);
            b.line(&[on(0.0, s0 + 0.0032), on(0.0, s1 - 0.0034)], 0.0017, 0.4, 0.0);
            b.line(&[on(0.14, s0 + 0.003), on(0.14, s1 - 0.005)], 0.0004, 1.22, 1.0);
            b.line(&[on(-0.14, s0 + 0.0022), on(0.14, s0 + 0.0022)], 0.0005, 1.45, 0.3);
            n += 1.0;
        }
        for _ in 0..gaps {
            let c = polar((s0 + s1) / 2.0 + 0.0015, -(n + 0.5) * pitch);
            for (r, steps, half, light, fine) in [(0.0026, 10, 0.0005, 0.42, 0.5), (0.0009, 6, 0.0006, 0.4, 0.8)] {
                let round: Vec<V3> = ring(c, r, steps).into_iter().map(|q| laid(q, at, 0.0)).collect();
                b.line(&round, -half, light, fine);
            }
            n += 1.0;
        }
    }
}

/// The inner rim (`at`: how high it is, so far out), the small scales on its outer slope but on the gate's back (`back`).
pub fn rim(b: &mut Build, at: &dyn Fn(f64) -> f64, back: bool) {
    let ([a0, _], [t0, t1]) = (ROUND, BAND.tiles);
    let place = |r: f64, a: f64| laid(polar(r, a), at, 0.0);
    b.band([BAND.opening, at(BAND.opening)], [t0, at(t0)], ROUND, stone::RIM);
    b.arc(BAND.opening + 0.0006, ROUND, at(BAND.opening), 0.0005, 1.35, 0.2);
    // Its outer slope, down to the symbols: small scales, a groove between two.
    if !back {
        b.band([t0, tile_at(t0) - 0.0006], [BAND.rim, tile_at(BAND.rim) - 0.0006], ROUND, stone::DARK);
        b.band([t1, tile_at(t1)], [BAND.rim, tile_at(BAND.rim)], ROUND, stone::RIDGE);
        b.arc(BAND.rim + 0.0004, ROUND, ring_at(BAND.rim), 0.0005, 0.5, 0.0);
        tiles(b);
    }
    b.arc(t0, ROUND, at(t0), 0.0006, 0.5, 0.0);
    b.arc(t0 - 0.0012, ROUND, at(t0), 0.0004, 1.35, 0.4);
    slots(b, at);
    // The seam; the row of bricks, one to a slot.
    let pitch = (2.0 * HALF) / COUNT_SLOTS as f64;
    b.line(&[place(BAND.opening, 0.0), place(t0, 0.0)], 0.0005, 0.35, 0.0);
    let [k0, k1] = BAND.bricks;
    for r in [k0, k1] {
        b.arc(r, ROUND, at(r), 0.00035, 0.5, 0.6);
    }
    for i in 0..COUNT_SLOTS {
        b.line(&[place(k0, a0 + i as f64 * pitch), place(k1, a0 + i as f64 * pitch)], 0.00045, 0.45, 0.7);
    }
    // The zigzag, two grooves with a worn edge between; the triangles over its flats, one in the other.
    let [g0, g1] = BAND.zigzag;
    let zig = |t: f64, r: f64| place(r, (-t / ZIGZAG_ROUND) * 2.0 * HALF);
    for (down, half, light, fine) in [(0.0, 0.0007, 0.4, 0.0), (0.0033, 0.0006, 0.45, 0.2), (0.00165, 0.0005, 1.3, 0.3)] {
        b.line(&ZIGZAG_CORNERS.map(|[t, up]| zig(t, mix(g0, g1, up) - down)), half, light, fine);
    }
    for t in ZIGZAG_TRIANGLES {
        for (k, half, light, fine) in [(1.0, 0.0005, 0.42, 0.2), (0.42, 0.0004, 0.45, 0.7)] {
            let mid = g1 - 0.003;
            let (l, r, d) = (zig(t - 0.52 * k, mid + 0.0024 * k), zig(t + 0.52 * k, mid + 0.0024 * k), zig(t, mid - 0.005 * k));
            b.line(&[l, r, d, l], half, light, fine);
        }
    }
}

/// A piece of the opening's inner side: how far round, in degrees; how far back or forward, how deep, from one to the other.
fn piece(b: &mut Build, [a0, a1]: V2, [z0, d0]: V2, [z1, d1]: V2, stone: f64) {
    let steps = ((a1 - a0) / 2.6).ceil();
    for i in 0..steps.max(0.0) as usize {
        let (u, v) = (mix(a0, a1, i as f64 / steps) * DEG, mix(a0, a1, (i as f64 + 1.0) / steps) * DEG);
        let at = |a: f64, z: f64, d: f64| raised(BAND.opening + d, a, z);
        b.face_as(&[at(u, z0, d0), at(v, z0, d0), at(v, z1, d1), at(u, z1, d1)], stone, part::WALL, 1.0, [-sin(u), -cos(u), 0.0]);
    }
}
/// The opening's inner side, looking at the gate's middle (`part::WALL`, 1: what of it is behind the event horizon goes while the gate is open).
pub fn inside(b: &mut Build) {
    let (lip, channel, rail, block, deep, [gap, block_long], notch) = (INSIDE.lip, INSIDE.channel, INSIDE.rail, INSIDE.block, INSIDE.deep, INSIDE.gap, INSIDE.notch);
    piece(b, [-20.0, 20.0], [-channel, deep], [channel, deep], stone::DARK);
    for s in [-1.0, 1.0] {
        piece(b, [-20.0, 20.0], [s * lip, 0.0], [s * RISE.inside, 0.0], stone::RIDGE);
        piece(b, [-20.0, 20.0], [s * channel, deep], [s * lip, 0.0], stone::WALL);
    }
    let mut a = -20.0;
    for (i, long) in INSIDE.bars.into_iter().enumerate() {
        piece(b, [a, a + long], [-rail, deep * 0.3], [rail, deep * 0.3], stone::RIM);
        for s in [-1.0, 1.0] {
            piece(b, [a, a + long], [s * rail, deep * 0.3], [s * (rail + 0.0007), deep], stone::WALL);
        }
        // (A notch in the front lip, or the back one.)
        let s = if i % 4 == 0 { 1.0 } else { -1.0 };
        if long > 4.0 {
            piece(b, [a + long / 2.0 - notch / 2.0, a + long / 2.0 + notch / 2.0], [s * (lip + 0.0004), -0.0001], [s * (RISE.inside - 0.0009), -0.0001], stone::DEEP);
        }
        a += long;
        let middle = a + gap / 2.0;
        piece(b, [middle - block_long / 2.0, middle + block_long / 2.0], [-block, deep * 0.15], [block, deep * 0.15], stone::RIDGE);
        a += gap;
    }
}
