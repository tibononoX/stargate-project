//! The pitch ladder of the HUD's flight mode (rust/docs/systems/the-jumpers-hud.md; the owner, 2026-12-26: "I want pitch lines like this, to have better spatial
//! awareness when flying up"): rungs over and under the horizon, each where that angle truly is, so that what lies behind one stands so high in the sky; they go
//! up over the way it goes, a long one every 10° with its figure in its middle, a short one between, dashed under the level; up to 90, straight up
//! and straight down, each in a ring, and on down the other side, so that nothing changes as one flies over the top.
use core::fmt::Write;

use crate::hud_dock::Glass;
use crate::hud_lens::Lens;
use crate::hud_painter::{Align, CYAN, Ink, PALE, Painter, Pen, Words};

/// Half a long rung and half a short one, half the room of its figure, points; the ends of a long one turned so far to the horizon.
const LONG: f64 = 92.0;
const SHORT: f64 = 24.0;
const ROOM: f64 = 20.0;
const ENDS: f64 = 7.0;
/// A rung is laid in pieces so long at the most, each on the glass or left out; dashed, every other one.
const PIECE: f64 = 12.0;
/// So many rungs each way, 5° apart: past straight up, as far on its other side as is seen from there. The ring round straight up's and straight down's figure, points.
const RUNGS: i32 = 25;
const RING: f64 = 15.0;
/// So far round where it goes no figure is laid, points: its mark is there.
const GOES: f64 = 24.0;
const FIGURES: usize = 3;

/// One rung: its middle on the window (px), its way along (a unit, to the right as one stands level), its way to the horizon.
#[derive(Clone, Copy, Debug)]
pub struct Rung {
    pub at: [f64; 2],
    pub along: [f64; 2],
    pub level: [f64; 2],
}
/// The rung so many degrees over the level (more than 90: on the other side of straight up), over the level way `ahead` (the chart's axes at the eye): none, not in
/// front of the eye.
pub fn rung(lens: &Lens, ahead: [f64; 3], degrees: f64) -> Option<Rung> {
    let l = ahead[0].hypot(ahead[2]);
    let (x, z) = (ahead[0] / l, ahead[2] / l);
    let way = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        [c * x, s, c * z]
    };
    let at = lens.on_window(lens.turned(way(degrees)))?;
    let e = lens.laid(lens.turned(way(degrees)));
    let long = e[0].hypot(e[1]).hypot(e[2]).max(1e-12);
    let e = e.map(|v| v / long);
    if e[2] < 0.2 {
        return None;
    }
    // (Its way: as the window has the way square to where it is and to the up.)
    let side = lens.laid(lens.turned([-z, 0.0, x]));
    let on = [side[0] * e[2] - e[0] * side[2], -(side[1] * e[2] - e[1] * side[2])];
    let n = on[0].hypot(on[1]);
    if n < 1e-9 {
        return None;
    }
    let along = [on[0] / n, on[1] / n];
    // (Square to it, on the side a lower one is of one over the level, a higher one of one under it.)
    let near = lens.on_window(lens.turned(way(degrees - degrees.signum() * if degrees.abs() > 90.0 { -1.0 } else { 1.0 })))?;
    let square = [-along[1], along[0]];
    let toward = if (near[0] - at[0]) * square[0] + (near[1] - at[1]) * square[1] < 0.0 { -1.0 } else { 1.0 };
    Some(Rung { at, along, level: square.map(|v| v * toward) })
}

/// The ladder this frame, over the way it goes (`going`; not known, over the middle of the view): on the glass alone, off what is told there already.
pub fn ladder(p: &mut Painter, g: &Glass<'_>, going: Option<[f64; 3]>) {
    let (lens, u, [x0, y0, x1, y1]) = (g.lens, p.unit, g.lens.bounds());
    let flat = |v: [f64; 3]| (v[0].hypot(v[2]) > 1e-3).then_some([v[0], 0.0, v[2]]);
    let Some(ahead) = going.and_then(flat).or_else(|| flat(lens.ahead())) else { return };
    let goes = going.and_then(|w| lens.way(w));
    for k in (-RUNGS..=RUNGS).filter(|k| *k != 0) {
        let degrees = 5.0 * f64::from(k);
        let Some(r) = rung(lens, ahead, degrees) else { continue };
        if r.at[0] < x0 - LONG * u || r.at[1] < y0 - LONG * u || r.at[0] > x1 + LONG * u || r.at[1] > y1 + LONG * u {
            continue;
        }
        let long = k % 2 == 0;
        let pen = Pen::of(CYAN, if long { 0.72 } else { 0.5 }, if long { 1.5 } else { 1.2 });
        let place = |s: f64, off: f64| [0, 1].map(|c| r.at[c] + (r.along[c] * s + r.level[c] * off) * u);
        if !long {
            arm(p, g, &|s| place(s, 0.0), (-SHORT, SHORT), (k < 0, &pen));
            continue;
        }
        for side in [-1.0, 1.0] {
            arm(p, g, &|s| place(side * s, 0.0), (ROOM, LONG), (k < 0, &pen));
            let (end, turned) = (place(side * LONG, 0.0), place(side * LONG, ENDS));
            if k.abs() != 18 && clear(g, end) && clear(g, turned) {
                p.line(end, turned, &pen);
            }
        }
        let mut w = Words::default();
        let _ = write!(w, "{}", 90 - (90 - 5 * k.abs()).abs());
        let [x, y] = r.at;
        if k.abs() == 18 && [[-RING, 0.0], [RING, 0.0], [0.0, -RING], [0.0, RING]].iter().all(|d| clear(g, [x + d[0] * u, y + d[1] * u])) {
            p.ring(r.at, RING, &pen);
        }
        let corners = [[x - 9.0 * u, y - 7.0 * u], [x + 9.0 * u, y - 7.0 * u], [x - 9.0 * u, y + 7.0 * u], [x + 9.0 * u, y + 7.0 * u]];
        if corners.iter().all(|c| clear(g, *c)) && goes.is_none_or(|w| (w[0] - x).hypot(w[1] - y) > GOES * u) {
            p.word([x, y + 4.5 * u], w.as_str(), &Ink { size: FIGURES, colour: PALE, alpha: 0.9, spacing: 0.0 }, Align::Middle);
        }
    }
}
/// Whether a place of the window is free for it: on the glass, on nothing told already.
fn clear(g: &Glass<'_>, q: [f64; 2]) -> bool {
    g.through(q) && !g.kept([q[0], q[1], q[0], q[1]], 6.0 * g.unit)
}
/// A piece of a rung, from and to so far along it (points); dashed or whole.
fn arm(p: &mut Painter, g: &Glass<'_>, place: &dyn Fn(f64) -> [f64; 2], (from, to): (f64, f64), (dashed, pen): (bool, &Pen)) {
    // (An odd number of them, so that a dashed one has both its ends.)
    let n = (((to - from) / PIECE).ceil() as i32) | 1;
    let at = |k: i32| place(from + (to - from) * f64::from(k) / f64::from(n));
    let mut begun: Option<i32> = None;
    for k in 0..=n {
        let on = k < n && !(dashed && k % 2 == 1) && clear(g, at(k)) && clear(g, at(k + 1));
        match (begun, on) {
            (None, true) => begun = Some(k),
            (Some(b), false) => {
                p.line(at(b), at(k), pen);
                begun = None;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::moment::At;

    /// Each rung is where its angle truly is, whatever the pitch and the bank: over the way it goes, level along, its ends turned to the horizon.
    #[test]
    fn each_rung_is_where_its_angle_is() {
        let mut seen = 0;
        for (yaw, pitch, roll) in [(0.0, 0.0, 0.0), (0.7, -0.3, 0.5), (-2.0, -1.2, -0.6), (3.0, 0.9, 1.4), (1.0, -1.5, 3.0)] {
            let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
            let lens = Lens { eye: [0.0; 3], axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [1584.0, 861.0], still: None };
            let back = |w: [f64; 2]| {
                let e = [(w[0] - 792.0) / 771.0, (430.5 - w[1]) / 771.0, 1.0];
                let l = (e[0] * e[0] + e[1] * e[1] + 1.0f64).sqrt();
                let [r, u, b] = lens.axes;
                [0, 1, 2].map(|k| (r[k] * e[0] + u[k] * e[1] - b[k] * e[2]) / l)
            };
            let [_, _, b] = lens.axes;
            let ahead = [-b[0], 0.0, -b[2]];
            for k in (-RUNGS..=RUNGS).filter(|k| *k != 0) {
                let deg = 5.0 * f64::from(k);
                // (Past straight up, as high on the other side.)
                let (told, over) = (deg.signum() * (90.0 - (90.0 - deg.abs()).abs()), 90.0 - deg.abs());
                let Some(r) = rung(&lens, ahead, deg) else { continue };
                seen += 1;
                let high = |w: [f64; 2]| back(w)[1].asin().to_degrees();
                assert!((high(r.at) - told).abs() < 1e-5, "{deg}: at {}", high(r.at));
                let to = |s: f64, off: f64| [0, 1].map(|c| r.at[c] + r.along[c] * s + r.level[c] * off);
                assert!((high(to(4.0, 0.0)) - high(to(-4.0, 0.0))).abs() < 0.02, "{deg}: it is not level");
                assert!(high(to(0.0, 4.0)).abs() < told.abs(), "{deg}: its ends point off the horizon");
                let way = back(r.at);
                assert!((way[0] * ahead[0] + way[2] * ahead[2]) * over > -1e-9 && (way[0] * ahead[2] - way[2] * ahead[0]).abs() < 1e-6, "{deg}: not over the way it goes");
            }
        }
        assert!(seen > 70, "{seen}");
    }

    /// Climbing steeply, the horizon long gone, there is a ladder on the glass; none of it off the glass, on the sill's tabs, nor on a display.
    #[test]
    fn it_is_on_the_glass_and_off_what_is_told() {
        let (_, rim, outline) = crate::hud::seated();
        let mut p = Painter::default();
        for pitch in [-0.8f64, 0.0, 0.8, 1.45] {
            // (The eye turned up with the jumper, so that the glass stays before it: the chart turned instead.)
            let (lens, ..) = crate::hud::seated();
            let (s, c) = pitch.sin_cos();
            let turned = Lens { axes: lens.axes.map(|a| [a[0], a[1] * c - a[2] * s, a[1] * s + a[2] * c]), ..lens };
            let glass = Glass::new(&turned, &rim, &outline, 1.0);
            let kept = [100.0, 180.0, 700.0, 330.0];
            glass.keep(kept);
            p.begin(1.0);
            ladder(&mut p, &glass, None);
            assert!(p.marks.len() > 8, "pitch {pitch}: {}", p.marks.len());
            for m in p.marks.iter().filter(|m| m[3][0] == 0.0) {
                for q in [[m[0][0], m[0][1]], [m[0][2], m[0][3]]].map(|q| q.map(f64::from)) {
                    assert!(
                        [[0.0, 0.0], [2.0, 0.0], [-2.0, 0.0], [0.0, 2.0], [0.0, -2.0]].iter().any(|d| glass.through([q[0] + d[0], q[1] + d[1]])),
                        "{pitch}: {q:?} off the glass"
                    );
                    assert!(q[0] < kept[0] || q[0] > kept[2] || q[1] < kept[1] || q[1] > kept[3], "{pitch}: {q:?} on what is told");
                }
            }
        }
    }
}
