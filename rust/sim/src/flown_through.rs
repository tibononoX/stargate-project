//! A ship flown through the gate (the owner, 2026-12-28: "make a quick patch to let the jumper cross the stargate"): when the open event horizon takes it, and how it comes out of the gate
//! there. All on the gate's own chart: x to its side, y up, z before it, m. Pure.
use base::sums::length;

use crate::ship::{Body, V3, add, matrix_of, out_of, round_up, times};

/// The water takes a ship once a place so much of its half length ahead of its middle is through it: about its pilot's eyes, so that they see the water come up to them.
const FORE: f64 = 0.6;
/// It comes out whole, its tail so far before the gate's plane, m.
const CLEAR: f64 = 0.6;
/// It goes on as it went in, but no slower nor faster than this, m/s: clear of the gate by itself, and not into what stands before it.
const GOES: [f64; 2] = [6.0, 40.0];

/// Where the middle of a ship's hull is, its balls' own (`Shape::balls`).
pub fn middle(b: &Body) -> V3 {
    let balls = &b.shape().balls;
    let own = [0, 1, 2].map(|k| balls.iter().map(|p| p[k]).sum::<f64>() / balls.len() as f64);
    add(b.at, out_of(&matrix_of(b.q), own), 1.0)
}
/// The place of it that the water takes it by.
pub fn fore(b: &Body) -> V3 {
    let m = matrix_of(b.q);
    add(middle(b), [m[6], m[7], m[8]], 0.5 * FORE * b.shape().size[2])
}
/// Whether the water has just taken a ship from before the gate: `before`, how far before the gate its fore was at the last beat; the ring's middle so high, its opening's radius.
pub fn takes(before: f64, b: &Body, (centre, opening): (f64, f64)) -> bool {
    let (at, hull) = (fore(b), middle(b));
    let off = |p: V3| (p[0]).hypot(p[1] - centre);
    before > 0.0 && at[2] <= 0.0 && 0.5 * b.shape().size[0] < opening && off(at) < opening && off(hull) < opening
}
/// The ship as it comes out of the gate there, its ring's middle `there` high, having gone into one `here` high: as far to its own side and over the ring's middle, turned to that gate as it
/// was to the first, going on out of it.
pub fn comes_out(b: &Body, here: f64, there: f64) -> Body {
    let half = round_up(core::f64::consts::PI);
    let v = [-b.v[0], b.v[1], -b.v[2]];
    let fast = length(v);
    // (Barely going, or not that way: straight out.)
    let way = if fast > 0.5 && v[2] > 0.5 * fast { v.map(|c| c / fast) } else { [0.0, 0.0, 1.0] };
    let v = way.map(|c| c * fast.clamp(GOES[0], GOES[1]));
    let turned = Body { q: times(half, b.q), at: [-b.at[0], b.at[1] - here + there, 0.0], v, ..*b };
    let z = CLEAR + 0.5 * b.shape().size[2] - (middle(&turned)[2] - turned.at[2]);
    Body { at: [turned.at[0], turned.at[1], z], w: [0.0; 3], felt: None, drove: [0.0; 3], lags: [0.0; 3], floor: None, touching: false, asleep: false, ..turned }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::Craft;
    use crate::struck::{Hard, struck};

    const CENTRE: f64 = 3.1;
    /// The gate's ring as `desk::stops` has it.
    const RING: [f64; 2] = [0.779 * 3.3, 3.3];
    /// One before the gate, its hull's middle so far aside and over the ring's, its nose to it.
    fn before(craft: Craft, [x, y]: [f64; 2], z: f64) -> Body {
        let b = Body { q: round_up(core::f64::consts::PI), on: true, touching: false, asleep: false, ..Body::parked_as(craft, [0.0; 3], 0.0) };
        let m = middle(&b);
        Body { at: [b.at[0] + x - m[0], b.at[1] + CENTRE + y - m[1], b.at[2] + z - m[2]], v: [0.0, 0.0, -10.0], ..b }
    }
    fn hits(b: &Body, was: V3) -> f64 {
        struck(was, b, &[Hard::Ring { middle: [0.0, CENTRE, 0.0], way: [0.0, 0.0, 1.0], radii: RING, thick: 0.6 }]).1
    }
    /// The jumper fits, and is taken once, as its fore goes through the water, half a metre aside too, the ring untouched all the way; beside the ring it is not, nor from behind it.
    #[test]
    fn a_jumper_is_taken_by_the_water() {
        let flown = |off: [f64; 2]| {
            let (mut was, mut taken) = (before(Craft::Jumper, off, 12.0), Vec::new());
            while was.at[2] > -12.0 {
                let b = Body { at: add(was.at, [0.0, 0.0, -0.1], 1.0), ..was };
                if takes(fore(&was)[2], &b, (CENTRE, RING[0])) {
                    taken.push(middle(&b)[2]);
                }
                assert!(off[0].abs() > 1.0 || hits(&b, was.at) == 0.0, "it met the ring {off:?} aside, {:.1} m before it", b.at[2]);
                was = b;
            }
            taken
        };
        for off in [[0.0, 0.0], [0.5, 0.0], [-0.4, 0.3], [0.0, -0.4]] {
            let taken = flown(off);
            assert!(taken.len() == 1 && taken[0] > 1.0 && taken[0] < 5.0, "{off:?}: {taken:?}");
        }
        assert!(flown([4.5, 0.0]).is_empty() && flown([0.0, 6.0]).is_empty());
        let b = before(Craft::Jumper, [0.0; 2], -9.0);
        assert!(!takes(-0.1, &Body { q: round_up(0.0), ..b }, (CENTRE, RING[0])), "from behind it");
    }
    /// The Tel'tak is wider than the ring.
    #[test]
    fn a_wider_ship_is_not() {
        let b = before(Craft::Teltak, [0.0; 2], 0.0);
        assert!(!takes(0.1, &b, (CENTRE, RING[0])));
    }
    /// It comes out of a gate that stands higher, whole before it and clear of its ring, its nose from it, as far to its own right and over the middle as it went in; as fast, within bounds.
    #[test]
    fn it_comes_out_as_it_went_in() {
        for (speed, out) in [(10.0, 10.0), (0.0, GOES[0]), (300.0, GOES[1])] {
            let b = Body { v: [0.0, 0.0, -speed], ..before(Craft::Jumper, [0.4, -0.2], 3.0) };
            let o = comes_out(&b, CENTRE, 8.0);
            let (m, nose) = (middle(&o), crate::views::ways_in(o.q)[2]);
            assert!((m[0] + 0.4).abs() < 1e-9 && (m[1] - 7.8).abs() < 1e-9 && nose[2] > 0.999_999, "{m:?}, its nose {nose:?}");
            assert!((m[2] - 0.5 * o.shape().size[2] - CLEAR).abs() < 1e-9 && (o.v[2] - out).abs() < 1e-9 && !o.touching && !o.asleep && o.on);
        }
    }
}
