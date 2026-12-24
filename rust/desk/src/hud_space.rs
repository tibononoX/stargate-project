//! Where a place of the land or the sky is seen from the jumper's seat, for its HUD (rust/docs/systems/the-jumpers-hud-space.md):
//! what is behind the planet, where it goes docked on the glass's edge, how a time is said. (Its path ahead as a line on the glass, and its track on the
//! land, were here and in `hud_track.rs` till the owner had them taken off, 2026-12-23.)
use core::fmt::Write;

use world::moment::{At, Chart};

pub use crate::arriving::Soon;
use crate::hud_dock::{Glass, Marked, dock};
use crate::hud_painter::{GOLD, Painter, Words};

/// Where the eye sees a place from: its place on the chart, the planet's radius (m), its sea's top (m over the gate's ground).
pub struct From<'a> {
    pub at: &'a At,
    pub chart: &'a Chart,
    pub radius: f64,
    pub sea: Option<f64>,
}
impl From<'_> {
    /// A place (m from the planet's middle, the land's frame) as the eye sees it (on the chart's axes at the eye: a way as `Lens::turned` takes it);
    /// none behind the planet.
    pub(crate) fn seen(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        let e = scale(self.at.up, self.radius + self.at.y);
        let low = self.radius + self.sea.unwrap_or(0.0).min(self.at.y) - 1.0;
        (!beyond(e, p, low)).then(|| self.way(p))
    }
    /// The same, behind the planet or not.
    pub(crate) fn way(&self, p: [f64; 3]) -> [f64; 3] {
        let f = self.chart.frame(self.at.up);
        let d = sub(p, scale(self.at.up, self.radius + self.at.y));
        [dot(f[0], d), dot(f[1], d), dot(f[2], d)]
    }
}

/// Where it goes (a way on the chart), docked on the glass's edge where it is not seen through the glass.
pub fn going(p: &mut Painter, g: &Glass<'_>, way: Option<[f64; 3]>) {
    let Some(way) = way else { return };
    if let Some(Marked::Docked(at, dir)) = g.marked(g.lens.turned(way)) {
        dock(p, g, (at, dir), GOLD, ("going", None));
    }
}

/// So many seconds, as the HUD says a time: "42 s", "4 min 10 s", "2 h 05 min".
pub fn time(t: f64, w: &mut Words) {
    let s = t.max(0.0).round() as u64;
    let _ = if s < 60 {
        write!(w, "{s} s")
    } else if s < 3600 {
        write!(w, "{} min {:02} s", s / 60, s % 60)
    } else {
        write!(w, "{} h {:02} min", s / 3600, (s % 3600) / 60)
    };
}

/// The same as one figure, and its unit: "42" s, "4:10" min, "2:05" h.
pub fn clock(t: f64, w: &mut Words) -> &'static str {
    w.clear();
    let s = t.max(0.0).round() as u64;
    let (figure, unit) = match s {
        ..60 => (write!(w, "{s}"), "s"),
        ..3600 => (write!(w, "{}:{:02}", s / 60, s % 60), "min"),
        _ => (write!(w, "{}:{:02}", s / 3600, (s % 3600) / 60), "h"),
    };
    let _ = figure;
    unit
}

/// Whether a place `p` is behind the planet's edge from the eye at `e` (both from the planet's middle, m): the line between them dips under `low`.
pub(crate) fn beyond(e: [f64; 3], p: [f64; 3], low: f64) -> bool {
    let w = sub(p, e);
    let t = -dot(e, w) / dot(w, w).max(1e-9);
    (0.0..1.0).contains(&t) && dot(add(e, scale(w, t)), add(e, scale(w, t))) < low * low
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Behind the planet's edge: a place on the far side of a ball of 1,000 km from an eye 100 m over it, one 30 km off (its horizon is 14 km off) and one
    /// 5 km off.
    #[test]
    fn what_is_past_the_planet_s_edge_is_hidden() {
        let r = 1.0e6;
        let e = [0.0, r + 100.0, 0.0];
        let on = |s: f64| scale([(s / r).sin(), (s / r).cos(), 0.0], r);
        assert!(beyond(e, scale([0.0, -1.0, 0.0], r), r - 1.0), "the far side");
        assert!(beyond(e, on(30_000.0), r - 1.0), "30 km off");
        assert!(!beyond(e, on(5_000.0), r - 1.0), "5 km off");
    }

    /// A time as it is said, in seconds, minutes and hours.
    #[test]
    fn a_time_is_said_in_its_units() {
        let said = |t: f64| {
            let mut w = Words::default();
            time(t, &mut w);
            w.as_str().to_string()
        };
        assert_eq!([said(42.2), said(250.0), said(7_500.0)], ["42 s", "4 min 10 s", "2 h 05 min"]);
    }
}
