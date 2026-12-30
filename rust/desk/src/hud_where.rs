//! Where on the planet the jumper is, on its HUD (rust/docs/systems/the-jumpers-hud.md; the owner, 2026-12-27: "somewhere on the hud, discreetly, your current planet
//! coordinates should be displayed"): its latitude and longitude as the planet's map has them, small and pale over the end of the speed and height's tab.
use core::fmt::Write;

use world::other_world::lat_lon_on_planet;
use world::worlds::Placed;

use crate::hud_dock::Glass;
use crate::hud_painter::{Align, Ink, PALE, Painter, Words};

/// How far over that tab's figures, points; the letters' size, by its place in `hud::SIZES`; how strong.
const OVER: f64 = 10.0;
const SMALL: usize = 3;
const STRONG: f32 = 0.82;
/// The room they take at the most, points.
const WIDE: f64 = 124.0;

/// Those degrees as they are said, two decimals of each: a kilometre.
fn said([latitude, longitude]: [f64; 2], w: &mut Words) {
    w.clear();
    let (north, east) = (if latitude < 0.0 { "S" } else { "N" }, if longitude < 0.0 { "W" } else { "E" });
    let _ = write!(w, "{:.2}° {north}  {:.2}° {east}", latitude.abs(), longitude.abs());
}
/// Where they end over the box of the figures' tab (px).
fn end(tab: [f64; 4], u: f64) -> [f64; 2] {
    [tab[2] - 6.0 * u, tab[1] - OVER * u]
}
/// Their room kept clear, before anything is laid.
pub fn kept(p: &Painter, g: &Glass<'_>, tab: [f64; 4]) {
    let end = end(tab, p.unit);
    g.keep([end[0] - WIDE * p.unit, end[1] - p.cap(SMALL), end[0], end[1]]);
}
/// Those of the place up from its middle that way.
pub fn at((place, up): (&Placed, [f64; 3])) -> Words {
    let mut w = Words::default();
    said(lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(up)).map(f64::to_degrees), &mut w);
    w
}
/// Over that place, up from it that way, laid over that tab: after the displays, whose pane dimmed them to nothing.
pub fn coordinates(p: &mut Painter, tab: [f64; 4], of: (&Placed, [f64; 3])) {
    p.word(end(tab, p.unit), at(of).as_str(), &Ink { size: SMALL, colour: PALE, alpha: STRONG, spacing: 0.4 }, Align::End);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Said as the star map says them, its half of the world by its letter; the longest fits.
    #[test]
    fn they_are_said_by_their_halves() {
        let of = |at: [f64; 2]| {
            let mut w = Words::default();
            said(at, &mut w);
            w.as_str().to_string()
        };
        assert_eq!(of([25.871, 41.296]), "25.87° N  41.30° E");
        assert_eq!(of([-89.999, -179.994]), "90.00° S  179.99° W");
    }
}
