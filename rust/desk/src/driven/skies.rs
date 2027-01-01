//! The bodies of the sky by their names (`commands::skies`), told to whoever drives the game: which way one is, and which it is by.
use base::sums::length;
use sim::space::Body;

use crate::commands::skies::{at_of, flown, named, so_called};
use crate::flown::Flown;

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
