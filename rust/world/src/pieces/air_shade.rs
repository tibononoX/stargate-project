//! The land's shadow as the far air asks for it (docs/rust-plan/15-the-new-light, L4a): a valley's air dark under its lit ridges, a range's shade lying in the air
//! behind it. A picture of its own beside the one the land reads (`shade`): wider and coarser, made of the pieces that are there and none asked for; by the star alone,
//! whatever lights the ground, and for as long as it lights the air before the eye: from a height, some degrees after it has set below. Only in flight, only with
//! the new light.
use base::sums::smooth;

use super::nodes;
use super::round::{Land, Quarter, Seen};
use super::shade::{SHOWS, Sees, apart, places, turn};
use crate::map::ways::V3;
use crate::worlds::Placed;

/// Its picture's side, points; how far round the eye it goes, m, at least and at most, and so many times as far as the eye is high between; its pieces no finer
/// than this (some 150 m between their points).
pub const SIDE: usize = 2048;
const REACH: [f64; 2] = [100_000.0, 1_000_000.0];
const WIDE: f64 = 12.0;
pub(super) const FINEST: usize = 10;
/// Drawn again once it should reach so many times less far than it does, or more; once the eye has gone so far, of its reach; not twice in so long, s.
const OTHER: [f64; 2] = [0.8, 1.25];
const GONE: f64 = 0.04;
const WAITS: f64 = 0.25;
/// The least sine a sun's height is taken for as it turns: grazing the ground, its shade's edges move without end.
const LOW: f64 = 0.06;
/// How far under the edge of the planet the star is gone for all the air the eye sees, by the sine.
const UNDER: f64 = 0.03;
/// From which height of the star to which, by the sine, it goes: hills shade little air by then, and the far air's ways, some 4 degrees apart, run into the hill
/// beside what they are for, whose inside is all shade.
const HIGH: [f64; 2] = [0.35, 0.7];

struct Drawn {
    eye: V3,
    star: V3,
    at: f64,
    /// How many pieces such as its own had been made; whether some of them were still to come.
    of: u32,
    coming: bool,
    sees: Sees,
}
#[derive(Default)]
pub struct AirShade {
    /// Whether it is wanted at all: the scene has a picture for it.
    pub on: bool,
    last: Option<Drawn>,
    boxed: Vec<nodes::Drawn>,
    /// Its pieces, if it is to be drawn this beat, and how the star sees them from the eye.
    pub quarters: Vec<Quarter>,
    pub see: [f32; 16],
    pub draws: bool,
    /// Whether some of its pieces were still to come as it was drawn: again, soon.
    pub owes: bool,
}
impl AirShade {
    /// To be drawn again, its picture another.
    pub fn anew(&mut self) {
        self.last = None;
    }
    /// A beat of it: from the eye to its picture, and how much of it shows (0: none). `star`: the way to it as the land lies under the eye; `flies`: whether the far
    /// air is seen; the time, s.
    pub fn beat(&mut self, land: &mut Land, p: &Placed, seen: &Seen, (star, flies, now): (V3, bool, f64)) -> ([f32; 16], f32) {
        (self.draws, self.owes) = (false, false);
        self.quarters.clear();
        let g = &p.globe;
        let high = (seen.high - seen.ground).max(0.0);
        // (The planet's edge under the eye's level, by the sine.)
        let edge = -(2.0 * high / g.radius).min(1.0).sqrt();
        let shows = (1.0 - smooth(SHOWS[0], SHOWS[1], high)) * smooth(edge - UNDER, edge, star[1]) * (1.0 - smooth(HIGH[0], HIGH[1], star[1]));
        if !self.on {
            // (Its scene has no picture, or another's by the time it has one again.)
            self.last = None;
        }
        if !self.on || !flies || shows <= 0.0 {
            return ([0.0; 16], 0.0);
        }
        let (at, under, sun) = places(g, seen, star);
        let reach = (WIDE * high).clamp(REACH[0], REACH[1]);
        let draws = !land.lacks
            && self.last.as_ref().is_none_or(|l| {
                let far = base::sums::length(core::array::from_fn::<f64, 3, _>(|k| at[k] - l.eye[k])) > GONE * l.sees.reach;
                let other = reach < OTHER[0] * l.sees.reach || reach > OTHER[1] * l.sees.reach;
                let turned = apart(l.star, sun) > turn(star[1].abs().max(LOW), 2.0 * l.sees.reach / SIDE as f64);
                (far || other || turned || l.coming || l.of != land.wide) && (now - l.at).abs() > WAITS
            });
        if draws {
            let sees = Sees::new(sun, g.pole(), under, (reach, SIDE));
            let from_eye = sees.from(at, &seen.axes);
            self.see = from_eye.map(|v| v as f32);
            let coming = land.in_wide_box(p, seen, &from_eye, (FINEST, &mut self.boxed), &mut self.quarters);
            self.draws = true;
            self.last = Some(Drawn { eye: at, star: sun, at: now, of: land.wide, coming, sees });
        }
        self.owes = self.last.as_ref().is_some_and(|l| l.coming || l.of != land.wide);
        self.last.as_ref().map_or(([0.0; 16], 0.0), |l| (l.sees.from(at, &seen.axes).map(|v| v as f32), shows as f32))
    }
}
