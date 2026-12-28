//! What is seen of the jumper's speed (rust/docs/systems/the-feel-of-speed.md), laid each frame from what it feels like (`sim::felt`), in the frame's
//! own eye, from its seats and from outside it alike: in space mode, level lines that come towards it on the floor of a straight tunnel it flies in, out of the
//! point it flies to, and pass under the foot of its windshield (the owner, 2026-12-26, with a sketch; faint grains till then). Nothing in an air: a jumper does not glow as it comes in
//! (the owner, 2026-12-24). Told the scene, which draws them (`draw::sped`); nothing told while there is nothing to see.
use base::sums::{log, smooth};
use draw::scene::Scene;
use draw::sped::{Block, MOST, Mark};
use sim::felt::{Feeling, Mode};
use sim::ship::{matrix_of, out_of};
use sim::space::{CRUISE_LEAST, CRUISE_TOP};

use crate::card::Card;

type V = [f64; 3];
/// The floor they lie on, m under the jumper's own middle; how far behind and ahead of it they lie; how far apart.
const UNDER: f64 = 4.5;
const ALONG: [f64; 2] = [-12.0, 98.0];
const APART: f64 = 5.0;
/// Half as wide as the floor is, m, all along it: how far each is makes it wide or narrow, nothing else, or the floor looks tipped down (the owner, the same day:
/// "imagine the jumper is flying inside a rectangle tunnel"). How far ahead the windshield's foot hides it.
const HALF: f64 = 5.0;
const FOOT: f64 = 14.0;
/// So many go by a second, from so slow, m/s, to the fastest there is: as many times faster, as many times more; never so many that a frame in sixty of them
/// takes one half way to the next, where they would seem to stand or go back.
const PASS: [f64; 2] = [1.3, 14.0];
const FROM: f64 = 2_000.0;
/// They come in between so fast and so fast, m/s.
const COMES: [f64; 2] = [1_000.0, 6_000.0];
/// Half as thick by the windshield's foot, m, thinner the farther as a stripe on a floor is, and more the faster; their light (its last: how much of what is behind it hides, or they were lost over a bright world).
const FINE: f64 = 0.03;
const LIGHT: [f32; 4] = [0.36, 0.78, 1.0, 0.55];
/// The same in a ship whose HUD is of gold.
const GILT: [f32; 4] = [1.0, 0.80, 0.48, 0.55];
const STRONG: f64 = 0.6;

/// What of it is kept from frame to frame: its marks' room, how far the lines have come of the way from one to the next, its clock as it was.
pub struct Sped {
    marks: Vec<Mark>,
    come: f64,
    time: f64,
}
impl Default for Sped {
    fn default() -> Sped {
        Sped { marks: Vec::with_capacity(MOST), come: 0.0, time: 0.0 }
    }
}
/// How fast it cruises, 0 to 1, from the slowest cruise to the fastest there is: as many times faster, as much more.
pub fn cruises(speed: f64) -> f64 {
    (log(speed.max(1.0) / CRUISE_LEAST) / log(CRUISE_TOP / CRUISE_LEAST)).clamp(0.0, 1.0)
}
/// How many lines go by a second.
fn passes(speed: f64) -> f64 {
    PASS[0] * (PASS[1] / PASS[0]).powf((log(speed.max(1.0) / FROM) / log(CRUISE_TOP / FROM)).clamp(0.0, 1.0))
}
/// What they are laid by.
pub struct Told<'a> {
    pub feels: &'a Feeling,
    /// The eye in the jumper's own frame (port, up, nose; m).
    pub eye: V,
    /// The eye is within so far of its middle: in it, m.
    pub inside: f64,
    /// A place of its own frame in the eye's (right, up, ahead; m).
    pub seen: &'a dyn Fn(V) -> V,
}
impl Sped {
    /// A frame's marks: what there is to see now.
    pub fn lay(&mut self, t: &Told<'_>) -> &[Mark] {
        self.marks.clear();
        let dt = (t.feels.time - self.time).clamp(0.0, 0.1);
        self.time = t.feels.time;
        // (In space mode alone, its nose where it goes: in orbit mode it goes any way, and its orbit is drawn.)
        let much = if t.feels.mode == Mode::Space { smooth(COMES[0], COMES[1], t.feels.speed) } else { 0.0 };
        if much > 0.0 {
            self.lines(t, much, dt);
        }
        &self.marks
    }
    fn lines(&mut self, t: &Told<'_>, much: f64, dt: f64) {
        let by = passes(t.feels.speed);
        self.come = (self.come + by * dt).fract();
        // (From a seat, before that seat; from outside, under the jumper.)
        let middle = if t.eye[0].hypot(t.eye[1]).hypot(t.eye[2]) < t.inside { t.eye[0] } else { 0.0 };
        let many = ((ALONG[1] - ALONG[0]) / APART) as usize;
        for k in 0..many {
            let along = ALONG[1] - APART * (k as f64 + self.come);
            let near = ((ALONG[1] - along) / (ALONG[1] - FOOT)).min(1.0);
            let there = smooth(0.0, 0.7, near) * smooth(0.0, 8.0, along - ALONG[0]);
            let [a, b] = [HALF, -HALF].map(|x| (t.seen)([middle + x, -UNDER, along]).map(|v| v as f32));
            let (thick, strong) = (FINE * (1.0 + by / PASS[1]) * (FOOT / along.max(FOOT)).sqrt(), STRONG * much * there);
            if strong > 0.002 {
                self.marks.push([[a[0], a[1], a[2], thick as f32], [b[0], b[1], b[2], strong as f32]]);
            }
        }
    }
}

impl crate::flown::Flown {
    /// What is seen of the jumper's speed this frame, from the frame's own eye (its HUD laid already: `asked.rs`), told the scene.
    pub(crate) fn sped_laid(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let Some(p) = self.ship.as_ref().filter(|_| self.seated && !self.bare) else {
            scene.sped_told(&card.queue, &Block::default(), &[]);
            return Ok(());
        };
        if !scene.sped_has() {
            scene.sped_put(&card.device)?;
        }
        let size = scene.size();
        let lens = self.lens(size);
        let (b, turn) = (&p.flying.ship, matrix_of(p.flying.ship.q));
        let seen = |v: V| {
            let c = out_of(&turn, v);
            lens.turned([0, 1, 2].map(|k| b.at[k] + c[k] - lens.eye[k]))
        };
        // (Where the eye is in its own frame.)
        let off = [0, 1, 2].map(|k| lens.eye[k] - b.at[k]);
        let eye = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|own| {
            let c = out_of(&turn, own);
            c[0] * off[0] + c[1] * off[1] + c[2] * off[2]
        });
        let marks = self.hud.sped.lay(&Told { feels: &p.feeling, eye, inside: b.shape().hull + 0.8, seen: &seen });
        let block = Block { window: size.map(|s| s as f32), per_px: (1.0 / lens.focal) as f32, pad: 0.0, light: if b.craft.spec().hud == sim::craft::Hud::Tablet { GILT } else { LIGHT } };
        scene.sped_told(&card.queue, &block, marks);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: f64 = sim::space::LIGHT;
    const EYE: V = [0.56, 1.5, 1.6];
    /// The eye in the pilot's seat, looking along the nose.
    fn seen(p: V) -> V {
        [EYE[0] - p[0], p[1] - EYE[1], p[2] - EYE[2]]
    }
    fn of(speed: f64, mode: Mode, time: f64) -> Feeling {
        Feeling { mode, speed, time, ..Feeling::default() }
    }
    fn laid(s: &mut Sped, f: &Feeling) -> Vec<Mark> {
        s.lay(&Told { feels: f, eye: EYE, inside: 6.0, seen: &seen }).to_vec()
    }

    /// Nothing while it hovers, flies, comes down fast into an air, goes round a world in orbit mode, or stands in space: no mark told.
    #[test]
    fn nothing_is_drawn_where_there_is_nothing_to_see() {
        let mut s = Sped::default();
        for f in [of(0.0, Mode::Hover, 1.0), of(500.0, Mode::Flight, 2.0), of(2500.0, Mode::Flight, 3.0), of(8000.0, Mode::Orbit, 4.0), of(500.0, Mode::Space, 5.0)] {
            assert_eq!(laid(&mut s, &f).len(), 0);
        }
    }
    /// The lines lie level before the pilot, all well under the middle of the view, each nearer one wider and stronger, their ends on two straight
    /// lines out of the point it flies to, as a tunnel's floor has them.
    #[test]
    fn the_lines_lie_under_and_widen_as_they_come() {
        let mut s = Sped::default();
        for k in 0..240 {
            let marks = laid(&mut s, &of(30.0 * C, Mode::Space, 1.0 + f64::from(k) / 60.0));
            // (As the window has them: how far each side, how far under the middle, of how far it is.)
            let told: Vec<[f32; 3]> = marks
                .iter()
                .filter(|m| m[0][2] > 6.0)
                .map(|[a, b]| {
                    assert!(a[1] == b[1] && a[2] == b[2] && (a[0] + b[0]).abs() < 1e-5, "{a:?} {b:?}");
                    [b[0] / b[2], -b[1] / b[2], b[3]]
                })
                .collect();
            assert!(told.len() >= 7 && told.windows(2).all(|w| w[1][0] > w[0][0] && w[1][1] > w[0][1] && w[1][2] >= w[0][2]), "{told:?}");
            assert!(told.iter().all(|t| (t[0] / t[1] - told[0][0] / told[0][1]).abs() < 1e-3 && t[1] > 0.055) && told[0][1] < 0.08, "{told:?}");
            assert!(told.iter().any(|t| t[1] > 0.4 && t[0] < 0.9), "{told:?}");
            assert!(s.marks.capacity() == MOST);
        }
    }
    /// More go by the faster it goes, each time so many times faster; never a third of the way to the next in a frame.
    #[test]
    fn a_cruise_at_1_c_and_at_50_c_are_told_apart() {
        let told = [3_000.0, 30_000.0, C, 50.0 * C, 2_001.0 * C].map(passes);
        println!("so many lines a second at 3 km/s, 30 km/s, 1 c, 50 c, the most: {told:.1?}");
        assert!(told.windows(2).all(|w| w[1] > 1.2 * w[0]) && told[4] / 60.0 < 1.0 / 3.0);
        let mut s = Sped::default();
        let f = |k: u32| of(C, Mode::Space, 1.0 + f64::from(k) / 60.0);
        let (a, b) = (laid(&mut s, &f(0)), laid(&mut s, &f(1)));
        assert!(((a[3][0][2] - b[3][0][2]) as f64 - APART * told[2] / 60.0).abs() < 1e-4, "it comes nearer");
    }
}
