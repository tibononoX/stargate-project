//! The jumper's orbit on the real planet, in the HUD's orbit mode (rust/docs/systems/the-jumpers-hud-space.md; the owner, 2026-12-26: "Have the orbit lines visualized
//! directly on the real planet as well, projected by the hud"): the orbit itself, out in space till what it goes round hides it, and its trace on the ground it
//! will go over; its highest, its lowest and where it comes into the air marked on it.
use core::f64::consts::{PI, TAU};
use core::fmt::Write;

use crate::hud_dock::Glass;
use crate::hud_in_orbit::{Holds, Orbit};
use crate::hud_painter::{AMBER, Align, CYAN, Ink, PALE, Painter, Pen, WHITE, Words};
use crate::hud_signs::Sign;
use crate::hud_space::{From, beyond};

type V3 = [f64; 3];

/// So many places along it; so near the jumper either way (radians round) half of them are: there it is seen large.
const PLACES: usize = 360;
const NEAR: f64 = 0.5;
/// Its line starts so far ahead of the jumper, radians round: nearer it is all one place.
const BEGINS: f64 = 0.004;
/// Past so many of its world's radii it is followed no farther; a piece shorter than so much of the window is laid with the next, points.
const FARTHEST: f64 = 40.0;
const SHORT: f64 = 4.0;

/// How far round from the jumper its place `k` is, of an orbit followed so far: close by one another near it, ahead and coming round again.
fn round_to(k: usize, ends: f64) -> f64 {
    let near = NEAR.min(ends / 4.0);
    let (n, k) = (PLACES as f64 / 4.0, k as f64);
    if k <= n {
        near * k / n
    } else if k <= 3.0 * n {
        near + (ends - 2.0 * near) * (k - n) / (2.0 * n)
    } else {
        ends - near + near * (k - 3.0 * n) / n
    }
}
/// So many places of a line are laid at once; tried so close by one another whether they are on the glass, points.
const AT_ONCE: usize = 96;
const TRIED: f64 = 12.0;
/// A line laid as it goes on, what of it is on the glass, whole from where it comes on it to where it leaves.
pub(crate) struct Line {
    pen: Pen,
    last: Option<[f64; 2]>,
    points: [[f64; 2]; AT_ONCE],
    bright: [f32; AT_ONCE],
    count: usize,
}
impl Line {
    pub(crate) fn of(pen: Pen) -> Line {
        Line { pen, last: None, points: [[0.0; 2]; AT_ONCE], bright: [0.0; AT_ONCE], count: 0 }
    }
    /// On to its next place on the window (none: it is not seen there), so bright.
    pub(crate) fn to(&mut self, p: &mut Painter, g: &Glass<'_>, next: Option<[f64; 2]>, bright: f32) {
        let Some(b) = next else {
            self.last = None;
            return self.laid(p);
        };
        if let Some(a) = self.last {
            let long = (b[0] - a[0]).hypot(b[1] - a[1]) / p.unit;
            if long < SHORT {
                return;
            }
            // (Well off the window, it crosses none of it: a place seen from so near is that far off.)
            let off = |q: [f64; 2]| (0..2).any(|k| q[k] < -0.5 * g.lens.size[k] || q[k] > 1.5 * g.lens.size[k]);
            if off(a) || off(b) {
                self.laid(p);
            } else {
                let n = (long / TRIED).ceil();
                for k in 0..=n as usize {
                    let q = [0, 1].map(|c| a[c] + (b[c] - a[c]) * k as f64 / n);
                    if !clear(g, q) {
                        self.laid(p);
                    } else if k > 0 || self.count == 0 {
                        self.on(p, q, bright);
                    }
                }
            }
        }
        self.last = next;
    }
    fn on(&mut self, p: &mut Painter, q: [f64; 2], bright: f32) {
        if self.count == AT_ONCE {
            let last = (self.points[AT_ONCE - 1], self.bright[AT_ONCE - 1]);
            self.laid(p);
            (self.points[0], self.bright[0], self.count) = (last.0, last.1, 1);
        }
        (self.points[self.count], self.bright[self.count]) = (q, bright);
        self.count += 1;
    }
    /// What of it is told so far, laid.
    pub(crate) fn laid(&mut self, p: &mut Painter) {
        p.path_faded(&self.points[..self.count], &self.pen, false, &|k| self.bright[k]);
        self.count = 0;
    }
}

/// Its orbit laid on what is seen through the glass, so much of it (0 to 1).
pub fn round(p: &mut Painter, g: &Glass<'_>, from: &From<'_>, o: &Orbit, much: f64) {
    if much <= 0.01 {
        return;
    }
    let (all, u, holds, ends) = (p.marks.len(), p.unit, o.holds(), o.ends());
    let eye = [0, 1, 2].map(|k| from.at.up[k] * (from.radius + from.at.y) - o.mid[k]);
    // (Where a place about its world's middle is on the window; none behind that world.)
    let seen = |q: V3| (!beyond(eye, q, o.ground - 50.0)).then(|| g.lens.way(from.way([0, 1, 2].map(|k| q[k] + o.mid[k])))).flatten();
    let colour = if holds == Holds::Stays { CYAN } else { AMBER };
    let (mut on_ground, mut out) = (Line::of(Pen::of(colour, 0.9, 2.0)), Line::of(Pen::of(colour, 1.0, 2.4)));
    let (mut after, mut was) = (0.0, 0.0);
    for k in 0..=PLACES {
        let on = round_to(k, ends);
        let angle = o.angle + on;
        let Some(r) = o.at(angle).filter(|r| *r < FARTHEST * o.ground) else { break };
        after += r * r / o.turns * (on - was);
        was = on;
        let bright = 1.0 - 0.55 * (on / ends.max(1e-9)) as f32;
        // (In the ways of the land, which turns meanwhile: so it goes as the jumper is seen to, from where its mark says it goes, over the ground it will be over.)
        let way = turned_back(o.way(angle), o.spin, after);
        out.to(p, g, (on > BEGINS && on < TAU - BEGINS).then(|| seen(way.map(|c| c * r))).flatten(), bright);
        on_ground.to(p, g, seen(way.map(|c| c * o.ground)), bright);
    }
    out.laid(p);
    on_ground.laid(p);
    let mut mark = |angle: f64, name: Sign, told: &dyn Fn(&mut Words)| {
        let Some(q) = o.at(angle).and_then(|r| seen(turned_back(o.way(angle), o.spin, o.till(angle)).map(|c| c * r))) else { return };
        if !clear(g, q) {
            return;
        }
        p.diamond(q, 4.0, &Pen::of(WHITE, 1.0, 1.4));
        let mut w = Words::default();
        told(&mut w);
        let ink = Ink { size: 3, colour, alpha: 1.0, spacing: 0.8 };
        if [[12.0, -14.0], [110.0, -14.0], [12.0, 14.0], [110.0, 14.0]].iter().all(|d| clear(g, [q[0] + d[0] * u, q[1] + d[1] * u])) {
            crate::hud_signs::laid(p, [q[0] + 18.0 * u, q[1]], name, &Pen::of(colour, 1.0, 1.4), 0.95);
            p.word([q[0] + 30.0 * u, q[1] + 5.0 * u], w.as_str(), &Ink { colour: PALE, spacing: 0.0, ..ink }, Align::Start);
        }
    };
    let high = |angle: f64, w: &mut Words| {
        let unit = crate::hud_painter::height(o.at(angle).unwrap_or(o.ground) - o.ground, w);
        let _ = write!(w, " {unit}");
    };
    if let Holds::Falls(t) = holds {
        mark(o.angle + ends, if o.airs { Sign::Air } else { Sign::Falls }, &|w| {
            crate::hud_in_orbit::soon(t, w);
        });
    }
    if holds != Holds::Leaves && (PI - o.angle).rem_euclid(TAU) < ends {
        mark(PI, Sign::Peak, &|w| high(PI, w));
    }
    if holds == Holds::Stays {
        mark(0.0, Sign::Low, &|w| high(0.0, w));
    }
    p.dimmed(all, much as f32);
}
/// Whether a place of the window is free for it: on the glass, on nothing told already.
fn clear(g: &Glass<'_>, q: [f64; 2]) -> bool {
    g.through(q) && !g.kept([q[0], q[1], q[0], q[1]], 6.0 * g.unit)
}
/// A way as the stars see it, `t` s on, in the ways of a ground that turns.
fn turned_back(way: V3, spin: V3, t: f64) -> V3 {
    let rate = (spin[0] * spin[0] + spin[1] * spin[1] + spin[2] * spin[2]).sqrt();
    if rate < 1e-15 {
        return way;
    }
    let (s, c) = (-rate * t).sin_cos();
    let n = spin.map(|v| v / rate);
    let along = n[0] * way[0] + n[1] * way[1] + n[2] * way[2];
    let aside = [n[1] * way[2] - n[2] * way[1], n[2] * way[0] - n[0] * way[2], n[0] * way[1] - n[1] * way[0]];
    [0, 1, 2].map(|k| way[k] * c + aside[k] * s + n[k] * along * (1.0 - c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its places go on ahead without a jump, close by one another near the jumper, to where it is followed.
    #[test]
    fn its_places_go_all_the_way() {
        for ends in [0.3, 2.0, TAU] {
            let all: Vec<f64> = (0..=PLACES).map(|k| round_to(k, ends)).collect();
            assert!(all[0] == 0.0 && (all[PLACES] - ends).abs() < 1e-9);
            assert!(all.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 0.04), "{ends}");
            assert!(all[1] - all[0] < 0.006);
        }
    }
    /// Its ways are its own: where the jumper is now and the way it goes; the trace is on the ground it will be over, which has turned.
    #[test]
    fn it_lies_as_it_goes() {
        let (r, v) = (6.8e6, [0.0, 1_000.0, 7_900.0]);
        let o = Orbit::of([0.0, r, 0.0], v, 3.986e14, [6.371e6, 6.471e6]).unwrap();
        let here = o.way(o.angle).map(|c| c * o.at(o.angle).unwrap());
        assert!((here[1] - r).abs() < 1.0 && here[0].abs() < 1.0 && here[2].abs() < 1.0, "{here:?}");
        let on = o.way(o.angle + 1e-4).map(|c| c * o.at(o.angle + 1e-4).unwrap());
        let went = [0, 1, 2].map(|k| on[k] - here[k]);
        assert!((went[1] / went[2] - v[1] / v[2]).abs() < 1e-3 && went[2] > 0.0, "{went:?}");
        // (Ground that turns to the east about its up, a quarter turn on: what was ahead there lies a quarter turn west in it.)
        let back = turned_back([1.0, 0.0, 0.0], [0.0, 1e-4, 0.0], PI / 2.0 / 1e-4);
        assert!((back[2] - 1.0).abs() < 1e-9 && back[0].abs() < 1e-9, "{back:?}");
    }
}
