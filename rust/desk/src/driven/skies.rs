//! The bodies of the sky by their names, for the free camera out in space and from a ship's controls there: which way one is, and which it is by.
use base::sums::length;
use sim::aloft::{aloft_of, quat_of};
use sim::drive::far_of;
use sim::flying::Flying;
use sim::space::{Body, Which};

use crate::flown::Flown;
use crate::freed::eye_of;
use crate::views::put_flown;

/// (From a ship's seat, its own.)
fn named(f: &Flown) -> impl Iterator<Item = (String, &Body)> {
    f.ship.as_ref().filter(|_| f.seated).map(|p| p.bodies()).or(f.freed.bodies()).unwrap_or(&[]).iter().filter_map(|b| Some((f.called(b.id?)?, b)))
}
/// Whether one sits in a ship out in space.
pub(super) fn flown(f: &Flown) -> bool {
    f.seated && f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some())
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn at_of(f: &Flown) -> [f64; 3] {
    f.at.up.map(|c| c * (f.over.radius() + f.at.y))
}
fn so_called<'a>(f: &'a Flown, name: &str) -> Option<(String, &'a Body)> {
    let want = name.to_lowercase();
    let called = |whole: bool| named(f).find(|(n, _)| if whole { n.to_lowercase() == want } else { n.to_lowercase().ends_with(&format!(" {want}")) });
    called(true).or_else(|| called(false)).or_else(|| named(f).find(|(_, b)| want == "the sun" && b.key == Which::Sun))
}
/// A ship put out in space, at rest as whoever carries it there sees it (`ship`: it on the chart, `up`, `frame`: the way there and its level frame; `r`: its world's
/// radius; `axes`: its sky's): kept still among the stars, as one that flew there is. Left in its land's frame, that one's turning was its own speed, kilometres a second
/// of it, as soon as the moon it was by took it over. (By a near moon too, where the flight itself keeps one in the land's frame.)
fn out_there(flying: &mut Flying, up: [f64; 3], frame: &[[f64; 3]; 3], r: f64, axes: &[[f64; 3]; 3]) {
    flying.ship.v = [0.0; 3];
    let a = aloft_of(&flying.ship, up, frame, r);
    (flying.aloft, flying.far) = (Some(a), Some(far_of(&a, axes, [0.0; 3])));
}
/// The eye, flying freely, or the ship one sits in, going as that body does, put so many of a body's radii from its middle, on its lit side, looking at it.
pub fn near(f: &mut Flown, name: &str, radii: f64) -> Result<String, String> {
    if f.loading().is_some() || f.trip.covers() {
        return Err("a world is being loaded, or one is in the wormhole: wait settled".into());
    }
    if radii <= 1.0 {
        return Err("that is within it: more than one of its radii from its middle".into());
    }
    f.freed_told();
    let Some((called, b)) = so_called(f, name).map(|(n, b)| (n, *b)) else {
        return Err(format!("no body of this sky is called so; there are: {}", named(f).map(|(n, _)| n).collect::<Vec<_>>().join(", ")));
    };
    let unit = |v: [f64; 3]| v.map(|c| c / length(v).max(1e-12));
    let sun = named(f).find(|(_, b)| b.key == Which::Sun).map_or([1.0, 0.0, 0.0], |(_, s)| s.at);
    // (Some 40 degrees aside of its sun, so that its relief shows; of the sun itself, on this world's side.)
    let lit = unit(if b.key == Which::Sun { b.at.map(|c| -c) } else { [0, 1, 2].map(|k| sun[k] - b.at[k]) });
    let aside = unit(cross(lit, [0.0, 1.0, 0.0]));
    let back = unit([0, 1, 2].map(|k| lit[k] + 0.84 * aside[k]));
    let (p, r) = ([0, 1, 2].map(|k| b.at[k] + back[k] * radii * b.radius), f.over.radius());
    if length(p) <= r {
        return Err("that is within the world one is on: fewer of its radii".into());
    }
    let right = unit(cross([0.0, 1.0, 0.0], back));
    let up = cross(back, right);
    if f.seated {
        put_flown(f, unit(p), length(p) - r);
        let frame = f.over.under.chart.frame(unit(p));
        let on = |v: [f64; 3]| frame.map(|w| w[0] * v[0] + w[1] * v[1] + w[2] * v[2]);
        let axes = f.over.light.hour.heavens.axes;
        let Some(flying) = f.ship.as_mut().map(|p| &mut p.flying) else { return Err("no ship at hand".into()) };
        // (Its own axes: its left, its up, its nose.)
        flying.ship.q = quat_of([right.map(|c| -c), up, back.map(|c| -c)].map(on));
        if b.key == Which::Home {
            flying.ship.v = [0.0; 3];
        } else {
            out_there(flying, unit(p), &frame, r, &axes);
        }
    } else {
        if f.walks {
            f.walk();
        }
        f.at = eye_of(p, [right, up, back], &f.over.under.chart, r);
        f.landing = None;
        f.over.follow(&mut f.at);
    }
    Ok(format!("{:.0} km over the ground of {called}, put there at once, as no player gets there", (radii - 1.0) * b.radius / 1000.0))
}
/// How far right and up of the middle of the view, degrees, the body so called is: its whole name, or its end ("4b"). None: no body is.
pub fn toward(f: &Flown, name: &str) -> Option<[f64; 2]> {
    let (b, eye) = (so_called(f, name)?.1, at_of(f));
    let frame = f.over.under.chart.frame(f.at.up);
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let to = frame.map(|w| dot(w, [0, 1, 2].map(|k| b.at[k] - eye[k])));
    if !f.is_out() && !flown(f) {
        // (Tied to its world, it is turned round by the land and up from it.)
        let (far, right) = super::by_gate::aside([0.0; 2], f.at.yaw, [to[0], to[2]]);
        return Some([right, (to[1].atan2(far) + f.at.pitch).to_degrees()]);
    }
    let [x, y, z] = crate::dhd_hand::view_axes(&super::sat::eye(f)).map(|w| dot(w, to));
    Some([x.atan2(-z).to_degrees(), y.atan2(x.hypot(z)).to_degrees()])
}
/// What `here` tells out there: the nearest of them, by how many of their own radii, and what they are called; which is gone to, its world made first.
pub fn told(f: &Flown) -> String {
    let eye = at_of(f);
    let over = |b: &Body| length([0, 1, 2].map(|k| b.at[k] - eye[k])) - b.radius;
    let mut all: Vec<_> = named(f).map(|(n, b)| (over(b) / b.radius, format!("{n} {:.0} km", over(b) / 1000.0))).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.truncate(6);
    let to = f.goes_to().and_then(|b| f.called(b)).map_or(String::new(), |n| format!("; to {n}"));
    format!("\nout in space{}, over: {}{to}", if f.is_out() { ", untied" } else { "" }, all.into_iter().map(|a| a.1).collect::<Vec<_>>().join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::flying::{Here, Sky};

    /// Taken over by a moon's world, a near one too, it is at rest by it, not going as the land it was put from turns.
    #[test]
    fn a_ship_put_by_a_moon_is_at_rest_by_it() {
        let (r, axes, frame) = (6.0e6, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        let here = Here { gravity: 9.8, radius: r, sea: 0.0, air: None, highest: 0.0, spin: [0.0, 5.0e-5, 0.0] };
        let moon = Body { key: Which::Moon(0), id: Some(1), at: [1.0e8, 0.0, 0.0], radius: 1.8e6, mass: 0.01, sphere: 2.0e7 };
        let mut f = Flying::new(sim::ship::Body::parked([0.0, 1.05e8 - r, 0.0], 0.3));
        (f.ship.at[1], f.ship.v) = (1.05e8 - r, [40.0, 0.0, 3.0]);
        out_there(&mut f, [1.0, 0.0, 0.0], &frame, r, &axes);
        let by = f.seen_from(&moon, &Sky { bodies: &[moon], axes, grounds: &[] }, &here).unwrap();
        assert!(length(by.v) < 1e-9 && length([by.p[0] - 5.0e6, by.p[1], by.p[2]]) < 1e-3, "{by:?}");
    }
}
