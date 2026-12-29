//! What an eye aboard a ship has on screen: how much of its view is the outside, by the windshield and by what stands open, and how bright the rooms are that fill the rest of it. The eye settles by
//! that, not by where it stands (the owner, 2026-12-28: "It only changes based on where you are, not on where you look, which is an issue").
use base::sums::log;
use rules::vec3::{cross3, dot3, unit3, sub3};

use super::V3;

/// An eye: where; the ways to its right, up and back; the tangents of half its view's width and height.
#[derive(Clone, Copy, Debug)]
pub struct Gaze {
    pub at: V3,
    pub axes: [V3; 3],
    pub half: [f64; 2],
}
impl Gaze {
    /// The same in another frame, its place and its ways told there.
    pub fn told(&self, at: impl Fn(V3) -> V3, way: impl Fn(V3) -> V3) -> Gaze {
        Gaze { at: at(self.at), axes: self.axes.map(way), half: self.half }
    }
}
/// A way looked along alone, a unit long: a view so narrow that it is that way's, whose `out` tells whether a wall is before it.
pub fn along(at: V3, way: V3) -> Gaze {
    let side = if way[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let across = unit3(cross3(way, side));
    Gaze { at, axes: [across, cross3(across, way), way.map(|c| -c)], half: [NARROW; 2] }
}
/// Half as wide as a sun is from a world like the Earth.
const NARROW: f64 = 0.005;
/// A flat way through, by its corners round it (the last one again where it has fewer); how open it is, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub ring: [V3; 6],
    pub open: f64,
}
/// None.
pub const NO_WAY: Way = Way { ring: [[0.0; 3]; 6], open: 0.0 };
/// A ship's two rooms to such an eye, in its own frame: about the box they are in, its least corner and its greatest; how far along it the wall between them is, the way through that; the ways out of each,
/// the one fore of it first.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub holds: [V3; 2],
    pub wall: f64,
    pub door: Way,
    pub outs: [[Way; 3]; 2],
}
/// Its view is looked at along so many ways, across and up.
const WAYS: [u32; 2] = [16, 9];
/// How much less its edges count than its middle.
const EDGE: f64 = 0.8;
/// So little of its view the outside, the eye is not used to it: a windshield seen from its rooms' other end, most of it behind what stands before it.
const LITTLE: f64 = 0.03;

/// How far a way goes from there to a flat ring round `n`, in its own lengths; none: past it, or away from it.
fn met(ring: &[V3; 6], n: V3, at: V3, way: V3) -> Option<f64> {
    let far = dot3(sub3(ring[0], at), n) / dot3(way, n);
    let hit: V3 = core::array::from_fn(|k| at[k] + way[k] * far);
    let within = |k: usize| dot3(cross3(sub3(ring[(k + 1) % 6], ring[k]), sub3(hit, ring[k])), n) >= -1e-9;
    (far > 0.0 && far.is_finite() && (0..6).all(within)).then_some(far)
}
/// The way it faces, by the most it turns at a corner, so that it goes round that.
fn faces(ring: &[V3; 6]) -> V3 {
    (1..5).fold([0.0; 3], |sum, k| {
        let n = cross3(sub3(ring[k], ring[0]), sub3(ring[k + 1], ring[0]));
        core::array::from_fn(|i| sum[i] + n[i])
    })
}
/// How much of its view is the outside, 0 to 1, its middle counting most; the light of the rooms in the rest of it, on the whole, by `lit` at a place of one
/// of the two: its lamps', lux, and the day's share.
pub fn in_view(g: &Gaze, s: &Shell, lit: impl Fn(usize, V3) -> [f64; 2]) -> (f64, [f64; 2]) {
    let (outs, door) = (s.outs.map(|o| o.map(|w| (w, faces(&w.ring)))), faces(&s.door.ring));
    let here = usize::from(g.at[2] <= s.wall);
    let (mut out, mut all, mut rooms, mut light) = (0.0, 0.0, 0.0, [0.0; 2]);
    for k in 0..WAYS[0] * WAYS[1] {
        let [u, v] = [(k % WAYS[0], WAYS[0]), (k / WAYS[0], WAYS[1])].map(|(i, n)| (2.0 * f64::from(i) + 1.0) / f64::from(n) - 1.0);
        let weight = (1.0 - EDGE * u * u) * (1.0 - EDGE * v * v);
        let way: V3 = core::array::from_fn(|k| g.axes[0][k] * u * g.half[0] + g.axes[1][k] * v * g.half[1] - g.axes[2][k]);
        // (To the box's end, held to have the eye in it.)
        let end = |k: usize| {
            let to = if way[k] > 0.0 { s.holds[1][k].max(g.at[k]) } else { s.holds[0][k].min(g.at[k]) };
            if way[k].abs() > 1e-12 { (to - g.at[k]) / way[k] } else { f64::INFINITY }
        };
        let far = end(0).min(end(1)).min(end(2));
        let wall = (s.wall - g.at[2]) / way[2];
        let between = wall > 0.0 && wall < far;
        let mut left = weight;
        all += weight;
        for (room, to) in [(here, if between { wall } else { far }), (1 - here, far)] {
            for (w, _) in outs[room].iter().filter(|(w, n)| w.open > 0.0 && met(&w.ring, *n, g.at, way).is_some()) {
                out += left * w.open;
                left *= 1.0 - w.open;
            }
            let on = if between && room == here && s.door.open > 0.0 && met(&s.door.ring, door, g.at, way).is_some() { left * s.door.open } else { 0.0 };
            let there = lit(room, core::array::from_fn(|k| g.at[k] + way[k] * to));
            rooms += left - on;
            light = [0, 1].map(|k| light[k] + (left - on) * there[k]);
            left = on;
            if left <= 0.0 {
                break;
            }
        }
    }
    // (All of it the outside: as the place the eye is at.)
    (out / all, if rooms > 0.0 { light.map(|l| l / rooms) } else { lit(here, g.at) })
}
/// How much the eye opens for its rooms' dark, 0 to 1, with so much of its view the outside and the rest rooms so much darker than that (`day`): as to the light of all of it on the whole, laid between
/// what it would open to by the outside alone and by the rooms alone.
pub fn dark_of(out: f64, day: f64) -> f64 {
    let (out, day) = (((out - LITTLE) / (1.0 - LITTLE)).max(0.0), day.clamp(1e-6, 0.99));
    (log(out + (1.0 - out) * day) / log(day)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aboard::lamps::{CABIN, InCabin, cabin_for};
    use crate::craft::Craft;
    use forms::jumper::cabin::{bulkhead_at, floor};
    use forms::jumper::told::Parked;

    /// An eye there turned so far from the ship's nose to starboard, and up, degrees, on a window of 16 to 9.
    fn turned(at: V3, yaw: f64, pitch: f64) -> Gaze {
        let ([s, c], [sp, cp]) = ([yaw.to_radians().sin(), yaw.to_radians().cos()], [pitch.to_radians().sin(), pitch.to_radians().cos()]);
        let half = 37.5_f64.to_radians().tan();
        Gaze { at, axes: [[-c, 0.0, -s], [s * sp, cp, -c * sp], [s * cp, -sp, -c * cp]], half: [half, half * 9.0 / 16.0] }
    }
    fn jumper(at: V3, [yaw, pitch]: [f64; 2], (power, panels, flown): (f64, f64, f64), open: [f64; 2]) -> InCabin {
        let p = Parked { at: [0.0; 3], turn: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
        let g = turned([at[0], at[1] + crate::ship::STANDS, at[2]], yaw, pitch);
        cabin_for(&p, [power; 2], &g, Some(panels), flown, open)
    }
    fn teltak(at: V3, [yaw, pitch]: [f64; 2], open: [f64; 2]) -> InCabin {
        let rooms = Craft::Teltak.spec().rooms.as_ref().expect("its rooms");
        (rooms.seen)(open, &[1.0; 6], &turned(at, yaw, pitch)).expect("in them")
    }
    /// In a ship's seat: from the same place the eye is used to the day outside as it looks out at it, by the same little whatever its lamps, its panels and its mode are (the owner, 2026-12-28:
    /// "Jumper's windshield or eye exposure seems to change depending on the HUD"), and opens for all of its rooms' dark once turned from it.
    #[test]
    fn the_eye_goes_by_what_is_on_screen_not_by_where_it_is() {
        let seat = [-0.5, floor() + 1.2, bulkhead_at() + 0.8];
        let ahead = jumper(seat, [0.0, 0.0], (0.0, 0.0, 0.0), [0.0, 1.0]);
        for set in [(0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (1.0, 1.0, 0.0), (1.0, 1.0, 0.5), (1.0, 1.0, 1.0)] {
            let (out, aft) = (jumper(seat, [0.0, 0.0], set, [0.0, 1.0]), jumper(seat, [180.0, 0.0], set, [0.0, 1.0]));
            assert!((CABIN.flown..0.3).contains(&out.opens) && out.opens == ahead.opens && out.day == ahead.day, "{set:?}: {out:?}");
            assert!((aft.opens - 1.0).abs() < 1e-9 && (aft.share - 1.0).abs() < 1e-9 && aft.day < 0.5 * out.day, "{set:?}, turned aft: {aft:?} for {out:?}");
        }
        let eyes = Craft::Teltak.numbers().eyes;
        let pilot = [eyes[0], eyes[1] - crate::ship::STANDS, eyes[2]];
        let console = [0.9, pilot[1] + 0.3, 7.6];
        for (at, name, most) in [(pilot, "seat", CABIN.flown + 1e-9), (console, "console", 0.6)] {
            let (out, aft) = (teltak(at, [0.0, 0.0], [0.0; 2]), teltak(at, [180.0, 0.0], [0.0; 2]));
            assert!(out.opens < most, "from its {name}: {out:?}");
            assert!((aft.opens - 1.0).abs() < 1e-9 && aft.day < 0.6 * out.day, "from its {name}, turned aft: {aft:?} for {out:?}");
        }
    }
    /// A sun ahead of a windshield is seen through it, and one behind its walls is not, whichever way the eye looks.
    #[test]
    fn a_way_goes_out_by_a_window_and_not_through_a_wall() {
        let rooms = Craft::Teltak.spec().rooms.as_ref().expect("its rooms");
        let eyes = Craft::Teltak.numbers().eyes;
        let pilot = [eyes[0], eyes[1] - crate::ship::STANDS, eyes[2]];
        let out = |way: V3| (rooms.seen)([0.0; 2], &[1.0; 6], &along(pilot, unit3(way))).expect("in them").out;
        assert_eq!([out([0.0, 0.1, 1.0]), out([0.0, 0.0, -1.0]), out([0.0, -1.0, 0.1])], [1.0, 0.0, 0.0]);
        let p = Parked { at: [0.0; 3], turn: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
        let seat = [-0.5, floor() + 1.2 + crate::ship::STANDS, bulkhead_at() + 0.8];
        let out = |way: V3| cabin_for(&p, [1.0; 2], &along(seat, unit3(way)), Some(1.0), 0.0, [0.0, 1.0]).out;
        assert_eq!([out([0.0, 0.1, 1.0]), out([0.0, 0.0, -1.0]), out([1.0, 0.0, 0.0])], [1.0, 0.0, 0.0]);
    }
    /// What stands open is the outside too, as much as it is seen; shut, or behind one's back, it is not. A door between two rooms shows the other.
    #[test]
    fn an_open_hatch_is_the_outside_as_one_looks_at_it() {
        let by = [0.4, 3.75, 2.9];
        let [shut, open, back] = [([90.0, -10.0], [0.0; 2]), ([90.0, -10.0], [1.0, 0.0]), ([-90.0, -10.0], [1.0, 0.0])].map(|(way, doors)| teltak(by, way, doors));
        assert!(shut.opens == 1.0 && back.opens == 1.0 && (0.2..0.7).contains(&open.opens), "{shut:?} {open:?} {back:?}");
        let hold = [0.0, 3.6, -3.0];
        let [shut, open] = [0.0, 1.0].map(|door| teltak(hold, [0.0, 0.0], [0.0, door]));
        assert!(shut.day < 0.013 && open.day > shut.day && open.opens > 0.9, "from its hold: {shut:?} {open:?}");
        let aft = [0.0, floor() + 1.6, bulkhead_at() - 1.0];
        let [shut, open] = [0.0, 1.0].map(|ramp| jumper(aft, [180.0, -10.0], (1.0, 1.0, 0.0), [ramp, 1.0]));
        assert!(shut.opens == 1.0 && open.opens < 0.5, "{shut:?} {open:?}");
    }
    /// From the middle of its rooms they are as they were, looking to its windshield too (the owner, 2026-12-28: "it's looking good when you're in the back").
    #[test]
    fn its_rooms_from_their_middle_are_seen_by_their_own_light() {
        for yaw in [0.0, 60.0, 120.0, 180.0, 240.0, 300.0] {
            let c = teltak([0.0, 3.75, 2.9], [yaw, 0.0], [0.0; 2]);
            assert!(c.opens > 0.75 && (c.day - 0.02).abs() < 1e-9, "turned {yaw}: {c:?}");
        }
    }
    /// Turned slowly round, nothing jumps: the eye settles by it from one frame to the next.
    #[test]
    fn it_goes_smoothly_as_one_turns() {
        let eyes = Craft::Teltak.numbers().eyes;
        let all: Vec<f64> = (0..=360).map(|d| teltak([eyes[0], eyes[1] - crate::ship::STANDS, eyes[2]], [f64::from(d), 0.0], [0.0; 2]).opens).collect();
        let most = all.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max);
        assert!(most < 0.2, "{most:.2} in a degree");
    }
}
