//! The land's own shadow: when it is to be drawn again, of which pieces, how the sun sees them; from the eye to its picture, each beat.
use base::sums::{atan2, length, smooth};
use rules::vec3::{cross3, dot3};

use super::nodes::{Choice, Held, Hiding, Node, Ranges};
use super::round::{Land, Quarter, Seen};
use crate::map::ways::V3;
use crate::worlds::Placed;

/// Its picture's side, points; how far round the ground under the eye it goes, m; its pieces no finer than this (some 30 m between their points).
pub const SIDE: usize = 2048;
const REACH: f64 = 40_000.0;
pub(super) const FINEST: usize = 12;
/// Wholly there from so many times as high as it reaches, and none of it past the second.
const SHOWS: [f64; 2] = [2.0, 5.0];
/// Drawn again once the eye has gone so far, m; not twice in so long, s, the sun's turning apart.
const GONE: f64 = 1500.0;
const WAITS: [f64; 2] = [0.25, 0.03];
/// How tall are the mountains whose shadows follow the sun, m.
const TALL: f64 = 2000.0;
/// So dim a light throws none.
const DIM: f64 = 0.004;

type Matrix = [f64; 16];
/// What it was drawn for.
struct Drawn {
    under: V3,
    sun: V3,
    at: f64,
    shines: bool,
    whole: bool,
    of: u32,
    /// From the chart to its picture.
    see: Matrix,
}
#[derive(Default)]
pub struct Shade {
    last: Option<Drawn>,
    /// Its pieces, if it is to be drawn this beat, and how the sun sees them from the eye.
    pub quarters: Vec<Quarter>,
    pub see: [f32; 16],
    pub draws: bool,
}
/// The light it is thrown by: the way to it as the land lies under the eye, how bright; the eye on the chart, the ground under it; a pixel's width straight
/// below, m; the time, s.
pub struct By {
    pub sun: V3,
    pub bright: f64,
    pub eye: V3,
    pub ground: f64,
    pub pixel: f64,
    pub now: f64,
}

/// `m` after a step by `v`.
fn stepped(m: &Matrix, v: V3) -> Matrix {
    let mut out = *m;
    for r in 0..4 {
        out[12 + r] += m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2];
    }
    out
}
fn apart(a: V3, b: V3) -> f64 {
    atan2(length(cross3(a, b)), dot3(a, b))
}
/// How far the sun turns before its shadows have moved by a point of the picture, or a pixel.
fn turn(sine: f64, point: f64) -> f64 {
    (point * sine * sine / TALL).min(1.0 / 400.0)
}

impl Shade {
    /// The chart laid anew: what was drawn lies nowhere on it.
    pub fn moved(&mut self) {
        self.last = None;
    }
    /// A beat of it: from the eye to its picture, and how much of it shows (0: none).
    pub fn beat(&mut self, land: &mut Land, p: &Placed, seen: &Seen, by: &By) -> ([f32; 16], f32) {
        let under = [by.eye[0], by.ground, by.eye[2]];
        let shines = by.bright > DIM && by.sun[1] > 0.0;
        let point = 2.0 * REACH / SIDE as f64;
        let whole = land.broad_waiting() == 0 && !land.quarters.is_empty();
        self.draws = match &self.last {
            None => true,
            Some(l) => {
                let old = !l.whole || (l.of != land.broad && whole) || length(core::array::from_fn::<f64, 3, _>(|k| under[k] - l.under[k])) > GONE || l.shines != shines;
                let turned = apart(l.sun, by.sun) > turn(by.sun[1], point.max(by.pixel));
                let since = by.now - l.at;
                (old && since > WAITS[0]) || (turned && l.whole && since > WAITS[1])
            }
        };
        self.quarters.clear();
        if self.draws {
            let see = sun_s(by.sun, under);
            let from_eye = stepped(&see, by.eye);
            self.see = from_eye.map(|v| v as f32);
            if shines {
                land.in_box(p, seen, &from_eye, &mut self.quarters);
            }
            self.last = Some(Drawn { under, sun: by.sun, at: by.now, shines, whole, of: land.broad, see });
        }
        let shows = 1.0 - smooth(SHOWS[0] * REACH, SHOWS[1] * REACH, (by.eye[1] - by.ground).max(0.0));
        match &self.last {
            Some(l) if l.shines => (stepped(&l.see, by.eye).map(|v| v as f32), shows as f32),
            _ => ([0.0; 16], 0.0),
        }
    }
}
/// The sun's box round a place of the chart, held to its picture's points, so that its edges stay where they are as one goes.
fn sun_s(back: V3, under: V3) -> Matrix {
    let flat = length([back[0], back[2]]);
    let right = if flat > 1e-3 { [back[2] / flat, 0.0, -back[0] / flat] } else { [1.0, 0.0, 0.0] };
    let top = cross3(back, right);
    let point = 2.0 * REACH / SIDE as f64;
    let held = |a: V3| (dot3(a, under) / point).round() * point / REACH;
    let mut m = [0.0; 16];
    for i in 0..3 {
        (m[4 * i], m[4 * i + 1], m[4 * i + 2]) = (right[i] / REACH, top[i] / REACH, -back[i] / REACH);
    }
    (m[12], m[13], m[14], m[15]) = (-held(right), -held(top), dot3(back, under) / REACH, 1.0);
    m
}

struct There<'a>(&'a mut dyn FnMut(Node) -> bool);
impl Held for There<'_> {
    fn ready(&mut self, n: Node, _: f64) -> bool {
        (self.0)(n)
    }
}
/// The pieces in a box, as an eye there has them, whatever it sees of them itself.
pub(super) fn chosen(choice: (V3, f64, f64, &Ranges), hiding: &Hiding<'_>, there: &mut dyn FnMut(Node) -> bool, out: &mut Vec<super::nodes::Drawn>) {
    let (eye, radius, ground, ranges) = choice;
    Choice { eye, radius, ground, ranges, finest: FINEST, hiding: Some(hiding) }.choose(&mut There(there), out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_under_the_eye_is_in_its_middle() {
        let sun = [0.6, 0.48, 0.64];
        let (under, eye) = ([1234.5, 20.0, -987.0], [1234.5, 900.0, -987.0]);
        let m = stepped(&sun_s(sun, under), eye);
        // (From the eye, the ground under it: within a point of the middle, and as deep as the middle.)
        let to = [0.0, -880.0, 0.0];
        let at: Vec<f64> = (0..3).map(|r| m[r] * to[0] + m[4 + r] * to[1] + m[8 + r] * to[2] + m[12 + r]).collect();
        assert!(at[0].abs() < 1e-3 && at[1].abs() < 1e-3 && at[2].abs() < 1e-9, "{at:?}");
        // (Towards the sun, nearer it.)
        let higher: f64 = (0..3).map(|k| m[4 * k + 2] * sun[k] * 100.0).sum();
        assert!(higher < 0.0);
    }
}
