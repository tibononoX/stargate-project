//! The bodies of the sky by their names, for the free camera out in space and from a ship's controls there: which way one is, and which it is by.
use base::sums::length;
use sim::space::{Body, Which};

use crate::flown::Flown;

fn named(f: &Flown) -> impl Iterator<Item = (String, &Body)> {
    let ship = f.ship.as_ref().filter(|_| flown(f)).map(|s| s.bodies());
    ship.or(f.freed.bodies()).unwrap_or(&[]).iter().filter_map(|b| Some((f.called(b.id?)?, b)))
}
/// Whether one sits at the controls of a ship out in space.
pub(super) fn flown(f: &Flown) -> bool {
    f.pilots() && f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some())
}
fn at_of(f: &Flown) -> [f64; 3] {
    f.at.up.map(|c| c * (f.over.radius() + f.at.y))
}
/// How far right and up of the middle of the view, degrees, the body so called is: its whole name, or its end ("4b"). None: no body is.
pub fn toward(f: &Flown, name: &str) -> Option<[f64; 2]> {
    let (want, eye) = (name.to_lowercase(), at_of(f));
    let called = |whole: bool| named(f).find(|(n, _)| if whole { n.to_lowercase() == want } else { n.to_lowercase().ends_with(&format!(" {want}")) });
    let sun = || named(f).find(|(_, b)| want == "the sun" && b.key == Which::Sun);
    let (_, b) = called(true).or_else(|| called(false)).or_else(sun)?;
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
