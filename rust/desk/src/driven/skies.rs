//! The bodies of the sky by their names, for the free camera out in space: which way one is, and which it is by.
use std::task::Poll;

use base::sums::length;
use sim::aloft::quat_of;
use sim::space::{Body, Which};

use crate::flown::Flown;
use crate::freed::eye_of;
use crate::views::put_flown;

/// (From a ship's seat, its own.)
fn named(f: &Flown) -> impl Iterator<Item = (String, &Body)> {
    f.ship.as_ref().filter(|_| f.seated).map(|p| p.bodies()).or(f.freed.bodies()).unwrap_or(&[]).iter().filter_map(|b| Some((f.called(b.id?)?, b)))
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
/// Where a body was, m, and the worlds' clock then, ms.
pub type Was = Option<([f64; 3], f64)>;
/// It is watched so long before a ship is put by it, to go as it goes: s of play, and frames at the most (the clock may stand).
const WATCHED: (f64, u32) = (0.5, 120);
/// `near`, a frame of it: a ship waits till it is known how fast that body goes in this world's frame, so as to be at rest by it.
pub fn nears(f: &mut Flown, (name, radii): (&str, f64), was: &mut Was, frames: u32) -> Poll<Result<String, String>> {
    if frames == 0 {
        *was = None;
    }
    let mut goes = [0.0; 3];
    if f.seated && f.loading().is_none() && !f.trip.covers() {
        let time = f.over.light.hour.time;
        if let Some(at) = so_called(f, name).map(|(_, b)| b.at) {
            let (from, then) = *was.get_or_insert((at, time));
            let s = (time - then) / 1000.0 / sim::clock::REAL;
            if s < WATCHED.0 && frames < WATCHED.1 {
                return Poll::Pending;
            }
            if s > 0.0 {
                goes = [0, 1, 2].map(|k| (at[k] - from[k]) / s);
            }
        }
    }
    Poll::Ready(near(f, name, radii, goes))
}
/// The eye, flying freely, or the ship one sits in, going as that body does (`goes`, m/s, this world's frame), put so many of a body's radii from its middle, on its lit side, looking at it.
fn near(f: &mut Flown, name: &str, radii: f64, goes: [f64; 3]) -> Result<String, String> {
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
        let Some(ship) = f.ship.as_mut().map(|p| &mut p.flying.ship) else { return Err("no ship at hand".into()) };
        // (Its own axes: its left, its up, its nose.)
        (ship.q, ship.v) = (quat_of([right.map(|c| -c), up, back.map(|c| -c)].map(on)), on(goes));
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
    if !f.is_out() {
        // (Tied to its world, it is turned round by the land and up from it.)
        let (far, right) = super::by_gate::aside([0.0; 2], f.at.yaw, [to[0], to[2]]);
        return Some([right, (to[1].atan2(far) + f.at.pitch).to_degrees()]);
    }
    let [x, y, z] = crate::dhd_hand::view_axes(&f.at).map(|w| dot(w, to));
    Some([x.atan2(-z).to_degrees(), y.atan2(x.hypot(z)).to_degrees()])
}
/// What `here` tells out there: the nearest of them, by how many of their own radii, and what they are called.
pub fn told(f: &Flown) -> String {
    let eye = at_of(f);
    let over = |b: &Body| length([0, 1, 2].map(|k| b.at[k] - eye[k])) - b.radius;
    let mut all: Vec<_> = named(f).map(|(n, b)| (over(b) / b.radius, format!("{n} {:.0} km", over(b) / 1000.0))).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.truncate(6);
    format!("\nout in space, untied, over: {}", all.into_iter().map(|a| a.1).collect::<Vec<_>>().join(", "))
}
