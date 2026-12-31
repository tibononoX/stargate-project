//! The orbit camera: one body held in the middle of the view, gone round it and nearer or farther (the owner, 2026-12-31: "orbit (planet) camera").
use base::sums::{exp, length, log};

use super::{Freed, Goes, LEAVES, Skies, between, least, times3, unit3};
use crate::ship::{V3, add};
use crate::space::Body;

/// So near its ground it comes at the least: over where the camera is tied to the land (`LEAVES`), by so much. Begun lower than so many of its radii over it, it
/// rises to one.
const OVER: f64 = 1.2;
const LOW: f64 = 0.25;
/// A key goes round it by so much a second, radians, and as high again or as low over it e times as far in one over so long; a notch of the wheel, so many times.
const TURNS: f64 = 0.6;
const NEARS: f64 = 0.8;
const NOTCH: f64 = 1.2;
/// The view follows the mouse in about so long, s; comes to its distance; turns to the body, and its up to the system's north, as it begins. It rises or falls by
/// no more than e to so much a second.
const FOLLOWS: f64 = 0.08;
const COMES: f64 = 0.25;
const BEGINS: f64 = 0.3;
const RISES: f64 = 4.0;
/// Looking so near the body's middle, radians, it is looked at.
const SEES: f64 = 1e-4;
/// The system's north: its planets go round square to it.
const NORTH: V3 = [0.0, 1.0, 0.0];

/// Which body, how high over its ground is asked, m, and how far the mouse has it still to turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub of: u32,
    high: f64,
    owes: [f64; 2],
}
fn lowest(b: &Body) -> f64 {
    let tied = OVER * (LEAVES.0 * b.radius).max(LEAVES.1);
    if b.at == [0.0; 3] { tied } else { tied.max(least(b) - b.radius) }
}
impl Round {
    /// Round it from there on, from as far off as one is.
    pub fn new(b: &Body, at: V3) -> Option<Round> {
        let high = length(add(at, b.at, -1.0)) - b.radius;
        Some(Round { of: b.id?, high: if high < LOW * b.radius { b.radius } else { high }.max(lowest(b)), owes: [0.0; 2] })
    }
    /// So many notches of the wheel nearer.
    pub fn wheeled(&mut self, by: f64) {
        self.high *= exp(-by * log(NOTCH));
    }
}
impl Freed {
    /// A beat of it round a body (`goes.times`: how fast its keys go).
    pub(super) fn goes_round(&mut self, r: &mut Round, a: &Goes, sky: &Skies, dt: f64) {
        let Some(b) = sky.bodies.iter().find(|b| b.id == Some(r.of)) else { return };
        let soon = |s: f64| 1.0 - exp(-dt / s);
        (self.p, self.of) = (sky.to_stars(add(self.eye(sky).0, b.at, -1.0)), b.id);
        let (axis, by) = between(self.up, NORTH, self.looks[0]);
        self.up = unit3(super::about(self.up, axis, by * soon(BEGINS)));
        let turn = [0, 1].map(|k| {
            let part = (r.owes[k] + a.turn[k]) * soon(FOLLOWS);
            r.owes[k] += a.turn[k] - part;
            part + a.go[k] * a.times * TURNS * dt
        });
        // (Turned as a view is, the eye goes round with it: the body stays where it was on it, brought to its middle as it begins.)
        let turned = self.turned(turn);
        let mut out = turned(unit3(self.p));
        let (axis, by) = between(self.looks[2], out, self.looks[0]);
        if by < SEES {
            out = self.looks[2];
        } else {
            let part = (by * soon(BEGINS)).max(by.min(SEES));
            self.looks = self.looks.map(|v| super::about(v, axis, part));
        }
        self.levelled(dt);
        r.high = (r.high * exp(-a.go[2] * a.times * NEARS * dt)).max(lowest(b));
        let high = (length(self.p) - b.radius).max(1.0);
        let by = log(r.high / high);
        let high = high * exp((by * soon(COMES)).clamp(-RISES * dt, RISES * dt));
        self.p = times3(unit3(out), b.radius + high);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{R, WAYS, looking, system};
    use super::*;
    use crate::freed::{Camera, Pace};
    use crate::ship::dot;

    const DT: f64 = 1.0 / 120.0;
    fn round(from: V3, to: V3, id: u32) -> (Freed, Camera) {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let b = bodies.iter().find(|b| b.id == Some(id)).unwrap();
        (Freed::new(from, looking(to), &sky), Camera::Round(Round::new(b, from).unwrap()))
    }
    /// Begun looking elsewhere, it comes to look at the body, softly; then it is in the middle however one goes round it, as far off as before, and level.
    #[test]
    fn the_body_stays_in_the_middle() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let (mut f, mut camera) = round([0.0, 0.5 * R, 4.0 * R], [0.4, 0.2, -1.0], 1);
        let (far, mut was, mut most) = (length(f.p), f.looks[2], 0.0f64);
        for k in 0..120 * 12 {
            let go = if k < 360 { [0.0; 3] } else { [1.0, 0.5, 0.0] };
            f.step(&Goes { go, times: 1.0, turn: if k > 700 { [0.004, -0.006] } else { [0.0; 2] } }, &sky, (DT, &mut Pace::default()), &mut camera);
            most = most.max(length(add(f.looks[2], was, -1.0)));
            was = f.looks[2];
            if k > 360 {
                assert!(dot(f.looks[2], unit3(f.p)) > 1.0 - 1e-6 && (length(f.p) / far - 1.0).abs() < 1e-3, "{k}: {:?}", f.looks);
                assert!(dot(f.looks[0], NORTH).abs() < 0.02, "it leans: {:?}", f.looks[0]);
            }
        }
        assert!(most < 0.03, "it leapt by {most} in a beat");
    }
    /// Nearer and farther by the wheel, never lower than where the land would tie it; from the ground it rises over its world, not at once.
    #[test]
    fn it_goes_nearer_and_farther_and_rises_from_the_ground() {
        let bodies = system();
        let sky = Skies { bodies: &bodies, axes: &WAYS };
        let run = |f: &mut Freed, c: &mut Camera, s: f64| {
            (0..(s / DT) as usize).for_each(|_| f.step(&Goes { times: 1.0, ..Goes::default() }, &sky, (DT, &mut Pace::default()), c));
            length(f.p) / R - 1.0
        };
        let (mut f, mut c) = round([0.0, R + 2.0, 0.0], [1.0, 0.0, 0.0], 1);
        let rises = [0.5, 1.0, 6.0].map(|s| run(&mut f, &mut c, s));
        assert!(rises[0] < 1e-3 && rises[1] < 0.1 && (rises[2] - 1.0).abs() < 1e-3, "{rises:?}");
        let Camera::Round(r) = &mut c else { panic!() };
        r.wheeled(3.0);
        assert!((run(&mut f, &mut c, 3.0) - NOTCH.powi(-3)).abs() < 1e-3);
        let Camera::Round(r) = &mut c else { panic!() };
        r.wheeled(200.0);
        let low = run(&mut f, &mut c, 6.0);
        assert!(low > LEAVES.0 && low < 1.3 * LEAVES.0, "{low}");
    }
}
