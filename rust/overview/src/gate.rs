//! The gate, a chevron a phase of the plan: drawn from our own gate's measures (`web/src/lib/gate3d/layout.ts`, as docs/ui-style/terminal.html has
//! them), in radii of its outer edge. Its chevrons lock 1 to 3 down the right, 4 to 6 up the left, 7 and 8 at the bottom, 9, the last, at the top.
use std::f32::consts::TAU;

use egui::epaint::{PathShape, PathStroke, TextShape};
use egui::{Align2, Color32, Painter, Pos2, Stroke, Vec2, vec2};
use ui::look;

use crate::read::record::At;

type Side = [[f32; 2]];
const ARM_OUT: [[f32; 2]; 2] = [[0.0934, 0.994], [0.02, 0.8726]];
const ARM_IN: [[f32; 2]; 2] = [[0.046, 0.994], [0.0137, 0.8975]];
const WEDGE: [[f32; 2]; 3] = [[0.0502, 1.0265], [0.0402, 1.0008], [0.0123, 0.9102]];
const LAMP: [[f32; 2]; 3] = [[0.0389, 1.0225], [0.031, 1.0005], [0.011, 0.9397]];
const SHOULDER: [[f32; 2]; 7] = [[0.0671, 0.9955], [0.243, 0.9868], [0.205, 0.9952], [0.118, 1.0122], [0.0719, 1.0169], [0.0645, 1.0179], [0.0555, 1.0016]];
/// Where each phase's chevron is, ninths of a turn from the top.
const TURNS: [f32; 9] = [1.0, 2.0, 3.0, 6.0, 7.0, 8.0, 4.0, 5.0, 0.0];
const SIGNS: usize = 39;
const SIGN_AT: f32 = 0.8683;
/// The orange a locked chevron is lit (docs/UI_STYLE.md), and the deep blues of its metal.
const LOCKED: Color32 = Color32::from_rgb(0xff, 0x6a, 0x2a);
const METAL: Color32 = Color32::from_rgb(0x06, 0x23, 0x41);
const PLATE: Color32 = Color32::from_rgb(0x0a, 0x2f, 0x55);

struct Round {
    middle: Pos2,
    radius: f32,
}
impl Round {
    /// A point of a chevron's own drawing (across, out), turned to its place.
    fn at(&self, [x, y]: [f32; 2], turn: f32) -> Pos2 {
        let (s, c) = turn.sin_cos();
        self.middle + vec2(x * c + y * s, x * s - y * c) * self.radius
    }
    fn mirrored(&self, side: &Side, turn: f32) -> Vec<Pos2> {
        side.iter().map(|q| self.at(*q, turn)).chain(side.iter().rev().map(|[x, y]| self.at([-x, *y], turn))).collect()
    }
    fn ticks(&self, p: &Painter, n: usize, (from, to): (f32, f32), stroke: Stroke) {
        for k in 0..n {
            let turn = k as f32 * TAU / n as f32;
            p.line_segment([self.at([0.0, from], turn), self.at([0.0, to], turn)], stroke);
        }
    }
}

/// Drawn in a circle; `phases`, where each stands, from the first; `named`, the one lit up round its number.
pub fn draw(p: &Painter, middle: Pos2, radius: f32, phases: &[At], named: Option<usize>) {
    let g = Round { middle, radius: radius / 1.03 };
    // (egui strokes a circle outside of it: from the line's inner edge, then.)
    let ring = |r: f32, w: f32, c: Color32| {
        p.circle_stroke(middle, r * g.radius - w / 2.0, Stroke::new(w, c));
    };
    ring(0.89, 0.221 * g.radius, METAL);
    ring(0.8688, 0.084 * g.radius, Color32::from_rgb(0x03, 0x18, 0x0d));
    g.ticks(p, 112, (0.944, 0.982), Stroke::new(1.0, Color32::from_rgb(0x1c, 0x62, 0xd6)));
    g.ticks(p, 83, (0.9128, 0.9255), Stroke::new(1.2, look::BLUE));
    g.ticks(p, 108, (0.7987, 0.8172), Stroke::new(1.2, look::BLUE));
    for (r, w, c) in [
        (1.0, 1.6, look::CYAN),
        (0.982, 1.0, look::BLUE),
        (0.944, 1.2, look::BLUE),
        (0.911, 1.5, look::CYAN),
        (0.8266, 1.5, look::CYAN),
        (0.7947, 1.0, look::BLUE),
        (0.779, 1.6, look::CYAN),
    ] {
        ring(r, w, c);
    }
    signs(p, &g);
    for (k, turn) in TURNS.iter().enumerate() {
        let turn = turn * TAU / 9.0;
        let at = phases.get(k).copied().unwrap_or(At::Ahead);
        let (edge, lamp) = match at {
            At::Done => (look::faded(LOCKED, 0.9), LOCKED),
            At::Now => (look::AMBER, look::AMBER),
            At::Ahead => (look::CYAN, PLATE),
        };
        let line = PathStroke::new(1.4, edge);
        for side in [1.0, -1.0] {
            let q: Vec<Pos2> = SHOULDER.iter().map(|[x, y]| g.at([side * x, *y], turn)).collect();
            p.add(PathShape { points: q, closed: true, fill: Color32::TRANSPARENT, stroke: PathStroke::new(1.0, look::BLUE) });
            // (An arm: a side of the V, filled by itself, since the V whole is no convex shape.)
            let arm = [ARM_OUT[0], ARM_OUT[1], ARM_IN[1], ARM_IN[0]].map(|[x, y]| g.at([side * x, y], turn));
            p.add(PathShape::convex_polygon(arm.to_vec(), PLATE, line.clone()));
        }
        p.add(PathShape::convex_polygon(g.mirrored(&WEDGE, turn), METAL, line.clone()));
        p.add(PathShape::convex_polygon(g.mirrored(&LAMP, turn), lamp, PathStroke::new(1.0, edge)));
        let number = g.at([0.0, 0.725], turn);
        let colour = if named == Some(k) || at == At::Now {
            look::AMBER
        } else if at == At::Done {
            look::WHITE
        } else {
            look::SECOND
        };
        p.text(number, Align2::CENTER_CENTER, k + 1, look::titled(0.0034 * g.radius), colour);
    }
}

/// Its 39 signs round the ring, green, each turned to its place; the lines between them.
fn signs(p: &Painter, g: &Round) {
    let half = 0.5 * TAU / SIGNS as f32;
    for (k, letter) in ('A'..='Z').chain('a'..='m').enumerate() {
        let turn = k as f32 * TAU / SIGNS as f32;
        p.line_segment([g.at([0.0, 0.8296], turn + half), g.at([0.0, 0.908], turn + half)], Stroke::new(1.0, Color32::from_rgb(0x2a, 0x9a, 0x63)));
        let sign = p.layout_no_wrap(letter.to_string(), look::glyphs(0.0036 * g.radius), look::GREEN);
        let ink = sign.mesh_bounds;
        let corner: Vec2 = ink.center().to_vec2();
        let (s, c) = turn.sin_cos();
        let at = g.at([0.0, SIGN_AT], turn) - vec2(corner.x * c - corner.y * s, corner.x * s + corner.y * c);
        p.add(TextShape { angle: turn, ..TextShape::new(at, sign, look::GREEN) });
    }
}
