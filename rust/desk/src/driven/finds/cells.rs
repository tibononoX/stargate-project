//! The map's cells looked at one after another, as a place is sought (`finds`): those that may have it, the likeliest or the nearest first; places over each; and how a
//! place is told.
use world::map::ways::{angle, face_way, unit};
use world::other_world::lat_lon_on_planet;
use world::worlds::Placed;

use super::{Looks, Sought, V3};

/// Its latitude and longitude, as an order takes them back.
pub fn told(p: &Placed, at: V3) -> String {
    let [lat, lon] = lat_lon_on_planet(p.mapped.facts.seed, p.globe.to_map(at)).map(f64::to_degrees);
    format!("{:.6}{} {:.6}{}", lat.abs(), if lat < 0.0 { 'S' } else { 'N' }, lon.abs(), if lon < 0.0 { 'W' } else { 'E' })
}
pub(super) fn size(m: f64) -> String {
    if m < 1000.0 { format!("{m:.0} m") } else { format!("{:.0} km", m / 1000.0) }
}

/// There is none, or only so many.
pub(super) fn none(s: &Sought, many: usize) -> String {
    match many {
        0 => format!("no \"{}\" on this world", s.name),
        n => format!("only {n} \"{}\" on this world", s.name),
    }
}

/// The map's cells that `may` have it, the best by `how` first (or the nearest): each its middle, and its number.
pub(super) fn cells(l: &Looks, nearest: bool, may: impl Fn(usize) -> Option<f64>) -> Vec<(V3, usize)> {
    let n = l.place.mapped.map.size;
    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
    // (Of two as good, no two neighbours one after the other.)
    let chance = |c: usize| f64::from((c as u32).wrapping_mul(2_654_435_761) >> 8) / f64::from(1 << 24);
    let mut all: Vec<(f64, V3, usize)> = (0..6 * n * n)
        .filter_map(|c| {
            let how = may(c)?;
            let way = l.place.globe.from_map(face_way(c / n / n, mid(c % n), mid(c / n % n)));
            Some((if nearest { angle(way, l.from) } else { 0.01 * chance(c) - how }, way, c))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|a| (a.1, a.2)).collect()
}
/// A cell's four neighbours on its face (at its edge, itself).
pub(super) fn next_to(c: usize, n: usize) -> [usize; 4] {
    let (i, j) = (c % n, c / n % n);
    [if i > 0 { c - 1 } else { c }, if i + 1 < n { c + 1 } else { c }, if j > 0 { c - n } else { c }, if j + 1 < n { c + n } else { c }]
}
/// How wide a cell is, m.
pub(super) fn across(l: &Looks) -> f64 {
    l.place.globe.radius * core::f64::consts::FRAC_PI_2 / l.place.mapped.map.size as f64
}
/// So far aside along two ways square to each other, m.
pub(super) fn aside(l: &Looks, d: V3, [a, b]: [f64; 2]) -> V3 {
    let [x, z] = crate::displays::heights::level(d);
    unit(core::array::from_fn(|k| d[k] + (a * x[k] + b * z[k]) / l.place.globe.radius))
}
/// Places over a cell, its middle first, then farther and farther round it.
pub(super) fn over(k: usize, of: usize, half: f64) -> [f64; 2] {
    let (r, a) = (half * (k as f64 / of as f64).sqrt(), k as f64 * 2.399_963_229_728_653);
    [r * a.cos(), r * a.sin()]
}
/// Places of the land to look at one after another, a few over each cell `may` has it in: the middles of all first.
pub(super) fn places(l: &Looks, nearest: bool, may: impl Fn(usize) -> Option<f64>) -> Vec<V3> {
    const EACH: usize = 4;
    let (all, half) = (cells(l, nearest, may), 0.45 * across(l));
    (0..EACH).flat_map(|k| all.iter().map(move |(d, _)| (*d, k))).map(|(d, k)| aside(l, d, over(k, EACH, half))).collect()
}
