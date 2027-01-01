//! A ship flown through the gate (the owner, 2026-12-28: "make a quick patch to let the jumper cross the stargate"): how far it is in the
//! water of the open event horizon, nose first, when the wormhole takes it, all of it through (the owner, the same day: "the actual wormhole trip should start once the jumper is fully passed
//! through the event horizon / Same as it comes out on the arrival gate, it should go out nose first"), and how it comes out of the gate there. All on the gate's own chart: x to its side, y up, z before it, m. Pure.
use base::sums::length;

use crate::ship::{Body, V3, add, matrix_of, out_of, round_up, times};

/// The wormhole takes it once its tail is so far past the gate's plane, m; it comes out from there.
const PAST: f64 = 0.3;
/// It is out, its pilot's again, once its tail is so far before that plane, m.
const CLEAR: f64 = 0.6;
/// It comes out as fast as it went in, but no slower nor faster than this, m/s: clear of the gate by itself, slow enough that one sees it come out.
const GOES: [f64; 2] = [6.0, 14.0];

/// Where the middle of a ship's hull is, its balls' own (`Shape::balls`).
pub fn middle(b: &Body) -> V3 {
    let balls = &b.shape().balls;
    let own = [0, 1, 2].map(|k| balls.iter().map(|p| p[k]).sum::<f64>() / balls.len() as f64);
    add(b.at, out_of(&matrix_of(b.q), own), 1.0)
}
/// How far before the gate's plane its nearest end is, and its farthest, m.
pub fn ends(b: &Body) -> [f64; 2] {
    let (m, size, at) = (matrix_of(b.q), b.shape().size, middle(b)[2]);
    let half = (0..3).map(|k| 0.5 * size[k] * m[3 * k + 2].abs()).sum::<f64>();
    [at - half, at + half]
}
/// Whether its first end has just gone into the water from before the gate: `before`, how far before it that end was at the last frame; the ring's middle so high, its opening's radius.
pub fn goes_in(before: f64, b: &Body, (centre, opening): (f64, f64)) -> bool {
    let (m, hull) = (matrix_of(b.q), middle(b));
    let first = add(hull, [m[6], m[7], m[8]], -0.5 * b.shape().size[2] * m[8].signum());
    let off = |p: V3| (p[0]).hypot(p[1] - centre);
    before > 0.0 && ends(b)[0] <= 0.0 && 0.5 * b.shape().size[0] < opening && off(first) < opening && off(hull) < opening
}
/// Whether it lies across the gate's plane, its nose through and its tail before it, within a ring as in `goes_in`.
pub fn lies_across(b: &Body, (centre, opening): (f64, f64)) -> bool {
    let ([near, far], hull) = (ends(b), middle(b));
    near <= 0.0 && far > 0.0 && matrix_of(b.q)[8] < 0.0 && 0.5 * b.shape().size[0] < opening && hull[0].hypot(hull[1] - centre) < opening
}
/// Whether a craft goes through a ring so wide open at all.
pub fn fits(craft: crate::craft::Craft, opening: f64) -> bool {
    0.5 * craft.shape().size[0] < opening
}
/// Whether all of it is through, for the wormhole to take it.
pub fn is_through(b: &Body) -> bool {
    ends(b)[1] <= -PAST
}
/// Whether all of it is out before the gate.
pub fn is_out(b: &Body) -> bool {
    ends(b)[0] >= CLEAR
}
/// The ship as it comes out of the gate there, its ring's middle `there` high, having gone into one `here` high: as far to its own side and over the ring's middle, turned to that gate as it
/// was to the first, all of it in the water still, going out of it.
pub fn comes_out(b: &Body, here: f64, there: f64) -> Body {
    let half = round_up(core::f64::consts::PI);
    let v = [-b.v[0], b.v[1], -b.v[2]];
    let fast = length(v);
    // (Barely going, or not that way: straight out.)
    let way = if fast > 0.5 && v[2] > 0.5 * fast { v.map(|c| c / fast) } else { [0.0, 0.0, 1.0] };
    let v = way.map(|c| c * fast.clamp(GOES[0], GOES[1]));
    let turned = Body { q: times(half, b.q), at: [-b.at[0], b.at[1] - here + there, 0.0], v, ..*b };
    let z = -PAST - ends(&turned)[1];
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
    /// The jumper fits, and goes in once, its nose first, half a metre aside too, the ring untouched all the way; the wormhole takes it once its tail is
    /// through, a whole length on; beside the ring it does not go in, nor from behind it.
    #[test]
    fn a_jumper_is_taken_by_the_water() {
        let flown = |off: [f64; 2]| {
            let (mut was, mut taken) = (before(Craft::Jumper, off, 12.0), (Vec::new(), None));
            while was.at[2] > -12.0 {
                let b = Body { at: add(was.at, [0.0, 0.0, -0.1], 1.0), ..was };
                if goes_in(ends(&was)[0], &b, (CENTRE, RING[0])) {
                    taken.0.push(middle(&b)[2]);
                }
                if taken.1.is_none() && is_through(&b) {
                    taken.1 = Some(middle(&b)[2]);
                }
                assert!(off[0].abs() > 1.0 || hits(&b, was.at) == 0.0, "it met the ring {off:?} aside, {:.1} m before it", b.at[2]);
                was = b;
            }
            taken
        };
        for off in [[0.0, 0.0], [0.5, 0.0], [-0.4, 0.3], [0.0, -0.4]] {
            let (long, (went, through)) = (Craft::Jumper.shape().size[2], flown(off));
            assert!(went.len() == 1 && (went[0] - 0.5 * long).abs() < 0.11, "{off:?}: {went:?}");
            assert!(through.is_some_and(|z| (z + 0.5 * long + PAST).abs() < 0.11), "{off:?}: {through:?}");
        }
        assert!(flown([4.5, 0.0]).0.is_empty() && flown([0.0, 6.0]).0.is_empty());
        // Left half through, it lies there; not before it, past it, beside the ring, nor come from behind it.
        let lies = |off, z| lies_across(&before(Craft::Jumper, off, z), (CENTRE, RING[0]));
        assert!(lies([0.0; 2], 1.0) && lies([0.4, 0.0], -2.0));
        assert!(!lies([0.0; 2], 9.0) && !lies([0.0; 2], -9.0) && !lies([4.5, 0.0], 0.0));
        assert!(!lies_across(&Body { q: round_up(0.0), ..before(Craft::Jumper, [0.0; 2], 0.0) }, (CENTRE, RING[0])));
        let b = before(Craft::Jumper, [0.0; 2], -9.0);
        assert!(!goes_in(-0.1, &Body { q: round_up(0.0), ..b }, (CENTRE, RING[0])), "from behind it");
    }
    /// The Tel'tak is wider than the ring.
    #[test]
    fn a_wider_ship_is_not() {
        let b = before(Craft::Teltak, [0.0; 2], 0.0);
        assert!(!goes_in(0.1, &b, (CENTRE, RING[0])));
    }
    /// It begins in the water of a gate that stands higher, all of it, its nose to come out first and its tail last, as far to its own right and over the middle as it went in; as fast, within bounds.
    #[test]
    fn it_comes_out_as_it_went_in() {
        for (speed, out) in [(10.0, 10.0), (0.0, GOES[0]), (300.0, GOES[1])] {
            let b = Body { v: [0.0, 0.0, -speed], ..before(Craft::Jumper, [0.4, -0.2], 3.0) };
            let o = comes_out(&b, CENTRE, 8.0);
            let (m, nose) = (middle(&o), crate::views::ways_in(o.q)[2]);
            assert!((m[0] + 0.4).abs() < 1e-9 && (m[1] - 7.8).abs() < 1e-9 && nose[2] > 0.999_999, "{m:?}, its nose {nose:?}");
            assert!((ends(&o)[1] + PAST).abs() < 1e-9 && !is_out(&o) && is_out(&Body { at: add(o.at, [0.0, 0.0, 1.0], o.shape().size[2] + PAST + CLEAR + 1e-6), ..o }));
            assert!((o.v[2] - out).abs() < 1e-9 && !o.touching && !o.asleep && o.on);
        }
    }
}
