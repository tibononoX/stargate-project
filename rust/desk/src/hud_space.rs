//! The HUD in space mode (rust/docs/systems/the-jumpers-hud.md, phase 4; the second round's `trajectory` in docs/jumper-plan/14-hud/edge.html): its
//! path ahead as Kepler has it (`hud_orbit.rs`), gold, chevrons along it, fading as it goes; its highest and lowest on it where it comes there; an
//! amber X where it meets the ground, said with how soon and how low its orbit would go, rings round it as it comes near; each docked on the glass's
//! edge when not seen through it. Where it goes docked the same way, in every mode (`going`).
use core::fmt::Write;

use world::moment::{At, Chart};

use crate::hud_dock::{Glass, Marked, dock};
use crate::hud_orbit::{Path, Point};
use crate::hud_painter::{AMBER, Align, GOLD, Ink, PALE, Painter, Pen, Words, height};

/// A chevron every so many points of the path; none nearer than this (points) to the one before it, to the mark of where it goes or to the X: seen
/// along its length, the path would pile them on one another.
const CHEVRONS: usize = 8;
const APART: f64 = 30.0;
/// So far short of the glass's edge (points) its line ends: at the rail, not over the frame.
const EDGE: f64 = 8.0;
/// Nearer than this, s, the X has rings round it.
const NEAR: f64 = 180.0;
/// Nearer the eye than this, m, the path is not drawn: it begins at the jumper.
const NOT_NEAR: f64 = 200.0;

/// Where the eye sees the path from: its place on the chart, the planet's radius (m), its sea's top (m over the gate's ground).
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
        (!crate::hud_track::beyond(e, p, low)).then(|| self.way(p))
    }
    /// The same, behind the planet or not.
    pub(crate) fn way(&self, p: [f64; 3]) -> [f64; 3] {
        let f = self.chart.frame(self.at.up);
        let d = sub(p, scale(self.at.up, self.radius + self.at.y));
        [dot(f[0], d), dot(f[1], d), dot(f[2], d)]
    }
}

/// The part of a line from `a` to `b` (px) that is `clear`: whole where both its ends are, else cut where it stops being so, to a hundredth of a pixel or
/// so; one whose ends are neither is looked at every `step` of it (none: nowhere clear).
fn part(a: [f64; 2], b: [f64; 2], clear: &dyn Fn([f64; 2]) -> bool, step: f64) -> Option<([f64; 2], [f64; 2])> {
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let (begins, ends) = (clear(a), clear(b));
    if begins && ends {
        return Some((a, b));
    }
    let inside = if begins {
        0.0
    } else if ends {
        1.0
    } else {
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / step).min(64.0).ceil();
        (1..n as usize).map(|k| k as f64 / n).find(|t| clear(at(*t)))?
    };
    let edge = |mut out: f64| {
        let mut held = inside;
        for _ in 0..16 {
            let half = 0.5 * (held + out);
            if clear(at(half)) { held = half } else { out = half }
        }
        at(held)
    };
    Some((if begins { a } else { edge(0.0) }, if ends { b } else { edge(1.0) }))
}

/// Its path this frame, as the eye `from` sees it, through the glass `g`; where it goes (a way on the chart), whose mark it keeps clear of.
pub fn space(p: &mut Painter, g: &Glass<'_>, (from, going): (&From<'_>, Option<[f64; 3]>), path: &Path, line: &mut Vec<[f64; 2]>) {
    let (u, lens) = (p.unit, g.lens);
    let n = path.count.max(1);
    // (None of it within so far of the eye, where it begins: the jumper itself.)
    let on = |q: &Point| from.seen(q.at).filter(|e| dot(*e, *e) > NOT_NEAR * NOT_NEAR).and_then(|e| lens.on_window(lens.turned(e)).map(|w| (w, e)));
    // (Its line, in runs where it is seen through the glass, each ended at its edge; fading from whole to half as it goes.)
    let pen = Pen::of(GOLD, 0.9, 2.4).glowing(2.0);
    let fade = |k: usize| (1.0 - 0.5 * k as f64 / n as f64) as f32;
    let clear = |w: [f64; 2]| g.within(w, EDGE * u);
    let points = path.points();
    line.clear();
    let (mut first, mut last) = (0, None);
    for (k, q) in points.iter().enumerate() {
        let w = on(q).map(|(w, _)| w).filter(|w| w[0].abs() < 1e5 && w[1].abs() < 1e5);
        let piece = last.zip(w).and_then(|(a, b)| part(a, b, &clear, 24.0 * u));
        if piece.is_none_or(|(a, _)| line.last() != Some(&a)) {
            p.path_faded(line, &pen, false, &|i| fade(first + i));
            line.clear();
        }
        if let Some((a, b)) = piece {
            if line.is_empty() {
                first = k - 1;
                line.push(a);
            }
            line.push(b);
        }
        last = w;
    }
    p.path_faded(line, &pen, false, &|i| fade(first + i));
    // (Chevrons along it, pointing the way it goes, each clear of the last and of the marks at its two ends.)
    let ends = [going.and_then(|v| lens.way(v)), path.meets.as_ref().and_then(on).map(|(w, _)| w)];
    let mut before: Option<[f64; 2]> = None;
    for k in (CHEVRONS..points.len().saturating_sub(1)).step_by(CHEVRONS) {
        let (Some((a, _)), Some((b, _))) = (on(&points[k]), on(&points[k + 1])) else { continue };
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        if l < 1e-6 || !clear(a) || ends.iter().chain([&before]).flatten().any(|c| (c[0] - a[0]).hypot(c[1] - a[1]) < APART * u) {
            continue;
        }
        before = Some(a);
        let (dx, dy) = (dx / l, dy / l);
        let (s, b) = ([-dy * 7.0 * u, dx * 7.0 * u], [a[0] - dx * 7.0 * u, a[1] - dy * 7.0 * u]);
        p.path(&[[b[0] + s[0], b[1] + s[1]], a, [b[0] - s[0], b[1] - s[1]]], &Pen::of(GOLD, fade(k), 2.0), false);
    }
    let mut w = Words::default();
    // (Its highest and lowest, where it comes there.)
    for (q, what, v) in [(path.highest, "AP", path.apses[0]), (path.lowest, "PE", path.apses[1])] {
        let Some((at, _)) = q.as_ref().and_then(on).filter(|(w, _)| g.through(*w)) else { continue };
        p.diamond(at, 4.0, &Pen::of(GOLD, 1.0, 1.0));
        let unit = height(v, &mut w);
        let ink = Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.0 };
        let mut x = at[0] + 9.0 * u;
        x += p.word([x, at[1] - 6.0 * u], what, &ink, Align::Start) + 5.0 * u;
        x += p.word([x, at[1] - 6.0 * u], w.as_str(), &Ink { colour: GOLD, ..ink }, Align::Start) + 4.0 * u;
        p.word([x, at[1] - 6.0 * u], unit, &ink, Align::Start);
    }
    // (Where it meets the ground: an X, how soon; how low its orbit would go, under the ground.)
    let Some(m) = path.meets else { return };
    let mut soon = Words::default();
    let _ = write!(soon, "in ");
    time(m.after, &mut soon);
    match g.marked(lens.turned(from.way(m.at))) {
        // (Behind the planet it is not drawn, as its path there is not.)
        Some(Marked::Seen(at)) if on(&m).is_some() => {
            let pen = Pen::of(AMBER, 1.0, 2.6);
            let d = 9.0 * u;
            p.line([at[0] - d, at[1] - d], [at[0] + d, at[1] + d], &pen);
            p.line([at[0] + d, at[1] - d], [at[0] - d, at[1] + d], &pen);
            if m.after < NEAR {
                p.ring(at, 17.0, &Pen::of(AMBER, 0.5, 1.2));
                p.ring(at, 25.0, &Pen::of(AMBER, 0.25, 1.0));
            }
            let ink = Ink { size: 2, colour: AMBER, alpha: 1.0, spacing: 0.0 };
            let x = at[0] + 20.0 * u;
            p.word([x, at[1] + 4.0 * u], "meets the ground", &Ink { size: 1, ..ink }, Align::Start);
            p.word([x, at[1] + 22.0 * u], soon.as_str(), &ink, Align::Start);
            if path.apses[1] < 0.0 {
                let unit = height(path.apses[1], &mut w);
                let x = x + p.word([x, at[1] + 40.0 * u], "PE ", &ink, Align::Start);
                let x = x + p.word([x, at[1] + 40.0 * u], w.as_str(), &ink, Align::Start) + 4.0 * u;
                p.word([x, at[1] + 40.0 * u], unit, &ink, Align::Start);
            }
        }
        // (Not seen through the glass: docked on its edge, the way it lies.)
        Some(Marked::Docked(at, dir)) => dock(p, g, (at, dir), AMBER, ("meets the ground", Some(soon.as_str()))),
        _ => {}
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

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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

    /// A line's part through the glass: whole inside it; cut at its edge, whichever end is out; through it from side to side, cut at both; none past it.
    #[test]
    fn a_line_ends_at_the_glass_s_edge() {
        let clear = |w: [f64; 2]| w[0] > 100.0 && w[0] < 300.0 && w[1] > 0.0 && w[1] < 200.0;
        let cut = |a: f64, b: f64| part([a, 50.0], [b, 50.0], &clear, 24.0).map(|(a, b)| [a[0].round(), b[0].round()]);
        assert_eq!(
            [cut(120.0, 280.0), cut(120.0, 900.0), cut(20.0, 280.0), cut(-500.0, 900.0), cut(400.0, 900.0)],
            [Some([120.0, 280.0]), Some([120.0, 300.0]), Some([100.0, 280.0]), Some([100.0, 300.0]), None]
        );
    }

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
