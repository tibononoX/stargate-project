//! The way ahead on the HUD that stands in a cockpit as a sheet of light (docs/teltak-plan/hud.md): in flight two brackets either side of the way the nose points, how far over or
//! under the level it is told by rungs on their inner edges, each where that angle truly is, the horizon between them, the heading and the pitch over them; where it goes; in
//! space the nose with it. All at infinity, about the nose: laid on a sheet of its own (`Sheet::ahead`), before all that stands in the cockpit.
use core::fmt::Write;

use super::super::hand::{Hand, Look, P2, Say, mix, soft};
use super::super::light::POINTS;
use super::super::plates::{BROWN, CORAL, CREAM, GOLD, IVORY, WINE, cut};
use super::super::sheet::{AHEAD, Sheet};
use crate::hud_edge::Mode;
use crate::hud_flight::degrees;
use crate::hud_lens::Lens;
use crate::hud_painter::{Align, Painter, Words};

type V3 = [f64; 3];
/// It is as far off as the sky, but drawn so far before the eye, m: past all of the cockpit, which hides it.
pub const FAR: f64 = 8.0;
/// The brackets: how far from the middle, how wide; half as tall as they are, alone and with screens out, and how much higher they are then.
const HALF: f64 = 144.0;
const WIDE: f64 = 26.0;
const TALL: P2 = [118.0, 90.0];
const RISES: f64 = 68.0;
/// The horizon, from and to on either side; the rungs' step, degrees.
const LEVEL: P2 = [44.0, 106.0];
const EACH: f64 = 5.0;
/// How far from the middle the nose has its own mark, points; what is no longer marked, so far up or down.
const APART: f64 = 26.0;
const MOST: P2 = [40.0, 660.0];

/// What is told: the eye; the ship's right, up and nose as it has them; its nose's way and where it goes on the chart, the ways north and east there; the mode; how much of the
/// way ahead its screens cover, whether its engine runs.
pub struct Way<'a> {
    pub lens: &'a Lens,
    pub ship: [V3; 3],
    pub nose: V3,
    pub going: Option<V3>,
    pub north: V3,
    pub east: V3,
    pub mode: Mode,
    pub covered: f64,
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// How high over the level each place of its sheet is: the world's up by the sheet's own ways.
struct Level([f64; 3]);
impl Level {
    /// Degrees over it.
    fn over(&self, [x, y]: P2) -> f64 {
        let d = [(x - AHEAD[0]) / POINTS, (AHEAD[1] - y) / POINTS, 1.0];
        (dot(d, self.0) / dot(d, d).sqrt()).clamp(-1.0, 1.0).asin().to_degrees()
    }
    /// How far down the sheet the level is so far across it; none, it runs up and down there.
    fn at(&self, x: f64) -> Option<f64> {
        let [a, b, c] = self.0;
        (b.abs() > 0.15).then(|| AHEAD[1] + POINTS * (a * (x - AHEAD[0]) / POINTS + c) / b)
    }
}
/// How high its brackets' middle is, half as tall as they are: with screens out, over them.
fn stands(covered: f64) -> P2 {
    let up = soft(covered);
    [AHEAD[1] - RISES * up, mix(TALL[0], TALL[1], up)]
}
/// The room it takes on the window, px: no name is laid there.
pub fn room(sheet: &Sheet<'_>, w: &Way<'_>) -> Option<[f64; 4]> {
    let [y, tall] = stands(w.covered);
    let far = HALF + WIDE + 14.0;
    let ends = [[-far, -tall - 28.0], [far, -tall - 28.0], [far, tall], [-far, tall]].map(|[a, b]| sheet.on([AHEAD[0] + a, y + b]));
    (w.mode == Mode::Flight).then_some(())?;
    ends.into_iter().try_fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| p.map(|[x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]))
}
/// All of it.
pub fn ahead(painter: &mut Painter, sheet: &Sheet<'_>, w: &Way<'_>) {
    let up = w.lens.turned([0.0, 1.0, 0.0]);
    let level = Level(w.ship.map(|s| dot(s, up)));
    let h = &mut Hand::new(painter, sheet);
    if w.mode == Mode::Flight {
        brackets(h, w, &level);
    }
    if w.mode != Mode::Hover {
        aim(h, w);
    }
}
fn brackets(h: &mut Hand<'_>, w: &Way<'_>, level: &Level) {
    let ([y, tall], x) = (stands(w.covered), AHEAD[0]);
    for s in [-1.0, 1.0] {
        let q = |a: f64, b: f64| [x + s * (HALF + a), y + b];
        let inner = [q(12.0, -tall), q(0.0, -tall + 26.0), q(0.0, -34.0), q(0.0, -22.0), q(0.0, 22.0), q(0.0, 34.0), q(0.0, tall - 26.0), q(12.0, tall)];
        let outer = [q(20.0, -tall), q(WIDE, -tall + 10.0), q(WIDE, -34.0), q(19.0, -22.0), q(19.0, 22.0), q(WIDE, 34.0), q(WIDE, tall - 10.0), q(20.0, tall)];
        h.plate_between(&inner, &outer, &BROWN, 0.8);
        let mut round = [[0.0; 2]; 16];
        for k in 0..8 {
            (round[k], round[15 - k]) = (outer[k], inner[k]);
        }
        h.round(&round, &Look::of(GOLD, 1.1).op(0.7).glow(2.0));
        rungs(h, level, (x + s * HALF, s), [y, tall]);
        // (The heading over one, the pitch over the other.)
        let (a, b) = (x + s * (HALF - 12.0), x + s * (HALF + WIDE + 12.0));
        let box_ = cut([a.min(b), y - tall - 26.0, a.max(b), y - tall - 4.0], [6.0; 4]);
        h.tag(&box_, &WINE, CREAM, 0.85);
        let mut said = Words::default();
        let _ = if s < 0.0 {
            write!(said, "{:03}°", degrees(w.nose, w.north, w.east))
        } else {
            let pitch = w.nose[1].clamp(-1.0, 1.0).asin().to_degrees().round();
            write!(said, "{}{:.0}°", if pitch > 0.0 { "+" } else { "" }, pitch + 0.0)
        };
        h.word([0.5 * (a + b), y - tall - 10.0], said.as_str(), &Say::of(13.0, IVORY).to(Align::Middle));
    }
    // (The horizon, broken round where it goes.)
    for s in [-1.0, 1.0] {
        let ends = LEVEL.map(|a| x + s * a);
        if let [Some(a), Some(b)] = ends.map(|a| level.at(a))
            && [a, b].iter().all(|v| (v - y).abs() < tall)
        {
            h.line(&[[ends[0], a], [ends[1], b]], &Look::of(GOLD, 1.3).op(0.6).glow(3.0));
        }
    }
}
/// The rungs along a bracket's inner edge: where the level is a long one in gold, every ten degrees one with its figure on the bracket, a short one between, those under it dashed.
fn rungs(h: &mut Hand<'_>, level: &Level, (x, s): (f64, f64), [y, tall]: P2) {
    const PLACES: usize = 48;
    let at = |k: usize| y - tall + 2.0 * tall * k as f64 / PLACES as f64;
    let mut last = level.over([x, at(0)]);
    for k in 1..=PLACES {
        let now = level.over([x, at(k)]);
        let (low, high) = (last.min(now), last.max(now));
        let n = (low / EACH).ceil() * EACH;
        if n < high && high - low < EACH {
            let v = mix(at(k - 1), at(k), (n - last) / (now - last));
            let near = ((tall - 16.0 - (v - y).abs()) / 20.0).clamp(0.0, 1.0);
            let nth = (n / EACH).round() as i32;
            let long = if nth == 0 {
                34.0
            } else if nth % 2 == 0 {
                18.0
            } else {
                9.0
            };
            // (As it leans: as the level does there.)
            let lean = level.at(x + 1.0).zip(level.at(x)).map_or(0.0, |(a, b)| (a - b).clamp(-1.5, 1.5));
            h.alpha(near, |h| {
                let look = if nth == 0 { Look::of(GOLD, 2.4) } else { Look::of(CREAM, 1.5) };
                let end = [x - s * long, v - s * long * lean];
                h.line(&[[x - s * 2.0, v - s * 2.0 * lean], end], &if nth < 0 { look.dashed([5.0, 4.0], 0.0) } else { look });
                if nth != 0 && nth % 2 == 0 {
                    let mut w = Words::default();
                    let _ = write!(w, "{}", 5 * nth.abs());
                    h.word([x + s * 12.5, v + 4.0], w.as_str(), &Say::of(11.0, if nth < 0 { CORAL } else { CREAM }).to(Align::Middle));
                }
            });
        }
        last = now;
    }
}
/// Where it goes: a small roof of gold with a point in it; in space, or going aside, the nose too.
fn aim(h: &mut Hand<'_>, w: &Way<'_>) {
    let goes = w.going.and_then(|g| w.lens.way(g)).and_then(|p| h.point(p)).filter(|p| p[1] > MOST[0] && p[1] < MOST[1]);
    let nose = AHEAD;
    if let Some([x, y]) = goes {
        h.round(&[[x - 11.0, y + 7.0], [x, y - 11.0], [x + 11.0, y + 7.0]], &Look::of(GOLD, 1.8).glow(5.0));
        h.ring([x, y + 1.0], 1.6, &Look::of(IVORY, 0.0).glow(3.0), 1.0);
    }
    if goes.is_none_or(|[x, y]| (x - nose[0]).hypot(y - nose[1]) > APART) {
        let [a, b] = nose;
        h.line(&[[a - 9.0, b], [a - 3.5, b], [a, b - 4.0], [a + 3.5, b], [a + 9.0, b]], &Look::of(CREAM, 1.4).op(0.8).glow(3.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Level, the horizon is through the nose; its nose up, under it by that angle; rolled, it leans the other way.
    #[test]
    fn the_level_is_where_it_truly_is() {
        let of = |pitch: f64, roll: f64| {
            let ((sp, cp), (sr, cr)) = (pitch.to_radians().sin_cos(), roll.to_radians().sin_cos());
            // (The world's up by the ship's right, its up, its nose.)
            Level([-sr * cp, cr * cp, sp])
        };
        let l = of(0.0, 0.0);
        assert!((l.at(700.0).unwrap_or(0.0) - AHEAD[1]).abs() < 1e-9 && l.over([AHEAD[0], AHEAD[1] - 0.1 * POINTS]) > 5.0);
        let up = of(10.0, 0.0);
        assert!((up.over(AHEAD) - 10.0).abs() < 1e-9 && up.at(AHEAD[0]).is_some_and(|y| y > AHEAD[1] + 100.0));
        let right = of(0.0, 20.0);
        assert!(right.at(AHEAD[0] + 100.0).zip(right.at(AHEAD[0] - 100.0)).is_some_and(|(a, b)| a < b), "rolled right, the level's right end is up");
        assert!(of(0.0, 90.0).at(700.0).is_none());
    }
}
