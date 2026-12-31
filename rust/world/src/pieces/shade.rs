//! The land's own shadow: when it is to be drawn again, of which pieces, how the sun sees them; from the eye to its picture, each beat.
use base::sums::{atan2, length, smooth};
use rules::vec3::{cross3, dot3};

use super::nodes::{Choice, Held, Hiding, Node, Ranges};
use super::round::{Land, Quarter, ROOM, Seen};
use crate::map::ways::V3;
use crate::patch::Globe;
use crate::worlds::Placed;

/// Its picture's side, points; how far round the ground under the eye it goes, m, at least; so many times as far as the eye is high, at the most; its pieces no
/// finer than this (some 30 m between their points).
pub const SIDE: usize = 2048;
const REACH: f64 = 40_000.0;
const WIDE: f64 = 1.4;
const MOST: f64 = 2_600_000.0;
pub(super) const FINEST: usize = 12;
/// Drawn again once it should reach so many times less far than it does, or more.
const OTHER: [f64; 2] = [0.8, 1.15];
/// Wholly there from so high, m, and none of it past the second: the land's hidden forms shade it by then (`hiddenShade`).
pub(super) const SHOWS: [f64; 2] = [1_000_000.0, 2_500_000.0];
/// Drawn again once the eye has gone so far, any way, of its height, or of this one, m: its pieces turn into their parents by how near the eye is, and a ridge a
/// little higher moves its shade's edge far under a low sun.
const GONE: f64 = 0.02;
const LOW: f64 = 2000.0;
/// Not twice in so long, s: while pieces are waited for; else.
pub const WAITS: [f64; 2] = [0.25, 0.03];
/// How tall are the mountains whose shadows follow the sun, m.
const TALL: f64 = 2000.0;
/// So dim a light throws none.
const DIM: f64 = 0.004;

pub(super) type Matrix = [f64; 16];

/// It asks for less out of sight where there is no room for all it lacks, by so much at the least each time it is drawn, for nothing under so little; for
/// more again once all that is asked for takes less than so much of the room.
const LESS: [f64; 2] = [0.8, 0.1];
const MORE: [f64; 2] = [1.1, 0.75];
/// To what share of the distances near the ground it asks for pieces out of sight, after `share`: `used` pieces the eye goes through, `aside` its own past those or
/// lacked; whether it lacked some with no room left, whether all in sight is made. Coarser ones stand in past that (drawn again for what never came, four
/// times a second for ever, at some gates: ticket 130).
pub(super) fn asks(share: f64, [used, aside]: [usize; 2], (short, seen): (bool, bool)) -> f64 {
    let (used, aside, room) = (used as f64, aside as f64, ROOM as f64);
    if short {
        // (About as many as there is room for: they go as the square of how far.)
        let less = share * ((room - used).max(0.0) / aside.max(1.0)).sqrt().min(LESS[0]);
        if less < LESS[1] { 0.0 } else { less }
    } else if share < 1.0 && seen && used + aside < MORE[1] * room {
        (share.max(LESS[1]) * MORE[0]).min(1.0)
    } else {
        share
    }
}
/// Its box, in the planet's own frame: its ways right, up and away from the light, how far it reaches, where its middle is along them, of its reach. (Not on the
/// chart, which is flat and laid anew as one goes: its turn moves what is 400 km off by a kilometre.)
#[derive(Clone, Copy, Debug)]
pub(super) struct Sees {
    ways: [V3; 3],
    pub reach: f64,
    middle: V3,
}
/// What it was drawn for.
struct Drawn {
    eye: V3,
    sun: V3,
    at: f64,
    shines: bool,
    whole: bool,
    /// Whether some of its pieces were still coming from their parents' shape.
    coming: bool,
    of: u32,
    sees: Sees,
}
#[derive(Default)]
pub struct Shade {
    /// How long it waits at the least before it is drawn again as the eye goes on, s, where the card cannot follow (else `WAITS`).
    pub waits: f64,
    last: Option<Drawn>,
    /// Its pieces, if it is to be drawn this beat, and how the sun sees them from the eye.
    pub quarters: Vec<Quarter>,
    pub see: [f32; 16],
    pub draws: bool,
    /// Whether what is there is yet to be drawn again: its pieces not all there, or the eye gone on since, too soon after the last.
    pub owes: bool,
}
/// The light it is thrown by: the way to it as the land lies under the eye, how bright; a pixel's width straight below, m; the time, s.
pub struct By {
    pub sun: V3,
    pub bright: f64,
    pub pixel: f64,
    pub now: f64,
}

pub(super) fn apart(a: V3, b: V3) -> f64 {
    atan2(length(cross3(a, b)), dot3(a, b))
}
/// How far the sun turns before its shadows have moved by a point of the picture, or a pixel.
pub(super) fn turn(sine: f64, point: f64) -> f64 {
    (point * sine * sine / TALL).min(1.0 / 400.0)
}
/// Where the eye is and the ground under it, from the planet's middle; a way told as the land lies there, in the planet's own frame.
pub(super) fn places(g: &Globe, seen: &Seen, way: V3) -> (V3, V3, V3) {
    let (at, under) = (seen.up.map(|v| v * (g.radius + seen.high)), seen.up.map(|v| v * (g.radius + seen.ground)));
    (at, under, core::array::from_fn(|i| (0..3).map(|k| way[k] * seen.axes[k][i]).sum()))
}
/// How far it should reach from so high.
fn reach_of(high: f64) -> f64 {
    (WIDE * high).clamp(REACH, MOST)
}

impl Sees {
    /// The light's box round a place of the planet, `back` the way to the light, `pole` the planet's axis, held to its picture's points, so that its edges stay
    /// where they are as one goes (`side`: how many it has).
    pub fn new(back: V3, pole: V3, under: V3, (reach, side): (f64, usize)) -> Sees {
        let across = cross3(pole, back);
        let long = length(across);
        let right = if long > 1e-3 { across.map(|v| v / long) } else { [1.0, 0.0, 0.0] };
        let top = cross3(back, right);
        let point = 2.0 * reach / side as f64;
        let held = |a: V3| (dot3(a, under) / point).round() * point / reach;
        let away = back.map(|v| -v);
        Sees { ways: [right, top, away], reach, middle: [held(right), held(top), dot3(away, under) / reach] }
    }
    /// From an eye, by its own axes, to the picture: `at`, where it is on the planet; `axes`, its axes there.
    pub fn from(&self, at: V3, axes: &[V3; 3]) -> Matrix {
        let mut m = [0.0; 16];
        for (r, way) in self.ways.iter().enumerate() {
            for (c, axis) in axes.iter().enumerate() {
                m[4 * c + r] = dot3(*way, *axis) / self.reach;
            }
            m[12 + r] = dot3(*way, at) / self.reach - self.middle[r];
        }
        m[15] = 1.0;
        m
    }
}

impl Shade {
    /// A beat of it: from the eye to its picture, and how much of it shows (0: none).
    pub fn beat(&mut self, land: &mut Land, p: &Placed, seen: &Seen, by: &By) -> ([f32; 16], f32) {
        let g = &p.globe;
        let (at, under, sun) = places(g, seen, by.sun);
        let high = (seen.high - seen.ground).max(0.0);
        let shines = by.bright > DIM && by.sun[1] > 0.0;
        let reach = reach_of(high);
        let whole = land.broad_whole();
        (self.draws, self.owes) = match &self.last {
            None => (true, !whole),
            Some(l) => {
                let far = length(core::array::from_fn::<f64, 3, _>(|k| at[k] - l.eye[k])) > GONE * high.max(LOW);
                let other = reach < OTHER[0] * l.sees.reach || reach > OTHER[1] * l.sees.reach;
                let moved = far || other || l.coming || l.of != land.broad || l.shines != shines;
                let turned = apart(l.sun, sun) > turn(by.sun[1], (2.0 * l.sees.reach / SIDE as f64).max(by.pixel));
                let since = by.now - l.at;
                let draws = (!l.whole && since > WAITS[0]) || ((moved || turned) && since > WAITS[1].max(self.waits));
                (draws, if draws { !whole } else { !l.whole || moved })
            }
        };
        // (What draws it is not there yet, nor its land: owed till then.)
        if land.lacks {
            (self.draws, self.owes) = (false, true);
        }
        self.quarters.clear();
        if self.draws {
            let sees = Sees::new(sun, g.pole(), under, (reach, SIDE));
            let from_eye = sees.from(at, &seen.axes);
            self.see = from_eye.map(|v| v as f32);
            let coming = shines && land.in_box(p, seen, &from_eye, &mut self.quarters);
            // (By what this drawing found it lacks too: what it asked for just now and had no room for was never told, nor asked for less. Ticket 130.)
            let whole = whole && land.broad_whole();
            self.owes |= coming || !whole;
            self.last = Some(Drawn { eye: at, sun, at: by.now, shines, whole, coming, of: land.broad, sees });
        }
        let shows = 1.0 - smooth(SHOWS[0], SHOWS[1], high);
        match &self.last {
            Some(l) if l.shines => (l.sees.from(at, &seen.axes).map(|v| v as f32), shows as f32),
            _ => ([0.0; 16], 0.0),
        }
    }
}

struct There<'a>(&'a mut dyn FnMut(Node, f64) -> bool);
impl Held for There<'_> {
    fn ready(&mut self, n: Node, near: f64) -> bool {
        (self.0)(n, near)
    }
}
/// The pieces in a box, as an eye there has them, whatever it sees of them itself.
pub(super) fn chosen(choice: (V3, f64, f64, &Ranges, usize), hiding: &Hiding<'_>, there: &mut dyn FnMut(Node, f64) -> bool, out: &mut Vec<super::nodes::Drawn>) {
    let (eye, radius, ground, ranges, finest) = choice;
    Choice { eye, radius, ground, ranges, finest, hiding: Some(hiding) }.choose(&mut Default::default(), &mut There(there), out);
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_000_000.0;
    const SUN: V3 = [0.6, 0.48, 0.64];
    const POLE: V3 = [0.0, 0.6, 0.8];
    fn seen(m: &Matrix, to: V3) -> V3 {
        core::array::from_fn(|r| m[r] * to[0] + m[4 + r] * to[1] + m[8 + r] * to[2] + m[12 + r])
    }

    #[test]
    fn a_place_under_the_eye_is_in_its_middle() {
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let sees = Sees::new(SUN, POLE, [0.0, R, 0.0], (REACH, SIDE));
        let m = sees.from([0.0, R + 880.0, 0.0], &axes);
        // (From the eye, the ground under it: within a point of the middle, and as deep as the middle.)
        let at = seen(&m, [0.0, -880.0, 0.0]);
        assert!(at[0].abs() < 1e-3 && at[1].abs() < 1e-3 && at[2].abs() < 1e-9, "{at:?}");
        // (Towards the sun, nearer it.)
        assert!(seen(&m, core::array::from_fn(|k| SUN[k] * 100.0 - [0.0, 880.0, 0.0][k]))[2] < at[2]);
    }
    /// A place of the land is at one place of the picture, whatever eye it is told from, its own axes turned as they are there; drawn again round another
    /// eye by the same light, its points are where they were.
    #[test]
    fn a_place_keeps_its_point_from_any_eye() {
        let place = [40_000.0, R - 100.0, 25_000.0];
        let told = |sees: &Sees, turn: f64, high: f64| {
            let up = [turn.sin(), turn.cos(), 0.0];
            let axes = [[turn.cos(), -turn.sin(), 0.0], up, [0.0, 0.0, 1.0]];
            let eye = up.map(|v| v * (R + high));
            let to: V3 = core::array::from_fn(|k| place[k] - eye[k]);
            seen(&sees.from(eye, &axes), axes.map(|a| dot3(a, to)))
        };
        let first = Sees::new(SUN, POLE, [0.0, R, 0.0], (400_000.0, SIDE));
        let (a, b) = (told(&first, 0.0, 180_000.0), told(&first, 0.02, 250_000.0));
        assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-9), "{a:?} {b:?}");
        let again = Sees::new(SUN, POLE, [9_000.0, R, -3_000.0], (400_000.0, SIDE));
        let c = told(&again, 0.0, 180_000.0);
        for k in 0..2 {
            let points = (a[k] - c[k]) * SIDE as f64 / 2.0;
            assert!((points - points.round()).abs() < 1e-6, "{points}");
        }
    }
    #[test]
    fn it_reaches_as_far_as_one_sees_from_so_high() {
        assert_eq!([0.0, 18_000.0].map(reach_of), [REACH; 2]);
        assert!((reach_of(400_000.0) - WIDE * 400_000.0).abs() < 1e-6);
    }
}
