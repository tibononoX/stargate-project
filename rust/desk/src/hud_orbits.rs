//! The bodies' own orbits on the glass, in space (rust/docs/systems/the-jumpers-hud-space.md; the owner, 2026-12-27: "see projected bodies orbit lines (lines needs to be
//! discreet) outside, the real trajectory the bodies follows … For moons, stars too when appropriate"): each planet's way round its star, each moon's round its
//! planet, each star's round the others', by the sums that move them (`rules::heavens::SkySystem::way_round`): thin and faint, none behind what hides it, none so small that
//! it is a dot. An option of the jumper's (`hud_options.rs`).
use core::f64::consts::PI;

use rules::heavens::{Heavens, SkySystem, WayRound};
use sim::space::Body;

use crate::hud_dock::Glass;
use crate::hud_painter::{PALE, Painter, Pen};
use crate::hud_round::Line;
use crate::hud_space::{From, beyond};

type V3 = [f64; 3];

/// So many places of one either way round from where it is nearest the eye, closer and closer by one another there.
const PLACES: i32 = 56;
/// Seen smaller than the first across, points, it is not drawn; whole from the second.
const SEEN: [f64; 2] = [16.0, 60.0];
/// How strong a line is, and how wide, points.
const STRONG: f32 = 0.34;
const WIDE: f64 = 1.2;
/// The same of the one gone to (the owner, 2027-01-01: "stand out a bit more (just a bit thicker/brighter) than the other ones").
const PICKED: (f32, f64) = (0.68, 2.0);
/// Only what is seen so wide, of its distance, hides any of them: what hides less than a line is wide costs as much to ask.
const HIDES: f64 = 0.002;
/// So many of those at the most, the widest.
const HIDERS: usize = 12;

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn off(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// How its place `k` is off the way to the eye, radians round.
fn round_to(k: f64) -> f64 {
    let s = k / f64::from(PLACES);
    PI * s * s * s
}
/// The last place seen between two, one of them seen, the other not.
fn edge(place: &dyn Fn(f64) -> Option<[f64; 2]>, [a, b]: [f64; 2]) -> Option<[f64; 2]> {
    let [mut seen, mut not] = if place(a).is_some() { [a, b] } else { [b, a] };
    for _ in 0..7 {
        let mid = 0.5 * (seen + not);
        if place(mid).is_some() { seen = mid } else { not = mid }
    }
    place(seen)
}
/// How much of a way is drawn: none of one that is all but a dot from there (`focal`, points).
fn shown(way: &WayRound, eye: V3, focal: f64) -> f64 {
    let far = dot(off(eye, way.mid), off(eye, way.mid)).sqrt().max(1.0);
    ((2.0 * way.long / far * focal - SEEN[0]) / (SEEN[1] - SEEN[0])).clamp(0.0, 1.0)
}
/// Which way round it the eye is.
fn toward(way: &WayRound, eye: V3) -> f64 {
    let e = off(eye, way.mid);
    dot(e, way.q).atan2(dot(e, way.p))
}

/// All of them laid; `picked`: the body gone to, if one is.
pub fn orbits(p: &mut Painter, g: &Glass<'_>, from: &From<'_>, (bodies, picked): (&[Body], Option<u32>), (sky, h, now): (&SkySystem, &Heavens, f64)) {
    let eye = from.at.up.map(|c| c * (from.radius + from.at.y));
    let (mut hides, mut n) = ([([0.0; 3], 0.0); HIDERS], 0);
    // (The world it is by has its sea to hide it: `From::seen`.)
    for b in bodies.iter().filter(|b| b.key != sim::space::Which::Home) {
        let wide = b.radius / dot(off(eye, b.at), off(eye, b.at)).sqrt().max(1.0);
        if wide > HIDES && n < HIDERS {
            (hides[n], n) = ((b.at, b.radius), n + 1);
        }
    }
    let hidden = |q: V3| hides[..n].iter().any(|(at, radius)| beyond(off(eye, *at), off(q, *at), *radius));
    for b in bodies {
        let Some(way) = b.id.and_then(|id| sky.way_round(id as usize, b.at, h, now)) else { continue };
        let much = shown(&way, eye, g.lens.focal / p.unit) as f32;
        if much <= 0.0 {
            continue;
        }
        let (strong, wide) = if b.id == picked { PICKED } else { (STRONG, WIDE) };
        let mut line = Line::of(Pen::of(PALE, strong * much, wide));
        let toward = toward(&way, eye);
        let place = |k: f64| {
            let q = way.at(toward + round_to(k));
            if hidden(q) { None } else { from.seen(q).and_then(|w| g.lens.way(w)) }
        };
        let mut was = None;
        for k in -PLACES..=PLACES {
            let (k, at) = (f64::from(k), place(f64::from(k)));
            // (Up to what hides it, and on from there: not from its last place before to its next after.)
            if k > f64::from(-PLACES) && at.is_some() != was.is_some() {
                line.to(p, g, edge(&place, [k - 1.0, k]), 1.0);
            }
            line.to(p, g, at, 1.0);
            was = at;
        }
        line.laid(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its places are closest by one another where the eye is, all the way round; one seen from far off is not drawn.
    #[test]
    fn its_places_are_closest_where_the_eye_is() {
        let way = WayRound { mid: [1.0e9, 0.0, 0.0], p: [0.0, 1.0, 0.0], q: [0.0, 0.0, 1.0], long: 4.0e8, e: 0.1 };
        let eye = way.at(2.0);
        assert!((toward(&way, eye) - 2.0).abs() < 1e-9);
        assert!((1..=PLACES).map(f64::from).all(|k| round_to(k) > round_to(k - 1.0)) && round_to(1.0) < 1e-4 && (round_to(f64::from(PLACES)) - PI).abs() < 1e-12);
        assert!(shown(&way, eye, 700.0) == 1.0 && shown(&way, eye.map(|c| c + 1e4 * way.long), 700.0) == 0.0);
        // (Seen from its fourth place and a third on: to within a hundredth of one, whichever way it is come to.)
        let place = |k: f64| (k > 4.33).then_some([k, 0.0]);
        assert!([[4.0, 5.0], [5.0, 4.0]].iter().all(|w| edge(&place, *w).is_some_and(|q| (q[0] - 4.33).abs() < 0.01)));
    }
}
