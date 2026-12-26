//! The kinds of job, an icon each, beside whose turn it is (the owner, 2026-12-23: "a little icon on the cards to highlight the different task types"):
//! no square round it, what it is said in the words that show where the turn is pointed at (`view::about`).
use egui::{Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};
use ui::look::{self, UNIT};

use super::openers;
use crate::opens::What;
use crate::view::Job;

/// The room an icon takes before the words of two lines, units; and from its middle to its edge.
pub const ROOM: f32 = 2.5;
pub const SIZE: f32 = 0.78;

/// Fainter, and still solid: two shapes of an icon that lie over one another, seen through, show it (the owner, 2026-12-26: "transparency shows overlap of the two shapes").
pub fn dimmed(c: egui::Color32, by: f32) -> egui::Color32 {
    look::GLASS[0].lerp_to_gamma(c, by)
}

/// The icon before words that begin at `at` and are `high` points high; what is over is fainter.
pub fn before(p: &Painter, job: Job, at: Pos2, high: f32, over: bool) {
    icon(p, job, at + vec2(SIZE * UNIT, high / 2.0), SIZE * UNIT, over);
}

/// A padlock, its bow lifted off one side where it is open.
pub fn padlock(p: &Painter, c: Pos2, size: f32, open: bool, colour: egui::Color32) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.rect_filled(Rect::from_min_max(at(-0.78, -0.05), at(0.78, 1.0)), 0.0, colour);
    let lift = if open { -0.3 } else { 0.0 };
    let foot = |y: f32| if open { y - 0.1 } else { y };
    let round = (0..=8).map(|k| std::f32::consts::PI * (1.0 + k as f32 / 8.0)).map(|a| at(0.5 * a.cos(), -0.5 + lift + 0.5 * a.sin()));
    let bow: Vec<Pos2> = std::iter::once(at(-0.5, -0.05)).chain(round).chain([at(0.5, foot(-0.05 + lift))]).collect();
    p.add(Shape::line(bow, Stroke::new(0.26 * size, colour)));
}

/// A weight with its ring: a job that builds, on every thread it may have (the owner, 2026-12-26: "maybe little accent icon, small notice but avoid by text").
pub fn weight(p: &Painter, c: Pos2, size: f32, over: bool) {
    let amber = if over { dimmed(look::AMBER, 0.55) } else { look::AMBER };
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.circle_stroke(at(0.0, -0.55), 0.34 * size, Stroke::new(0.24 * size, amber));
    p.add(Shape::convex_polygon(vec![at(-0.55, -0.25), at(0.55, -0.25), at(0.95, 0.95), at(-0.95, 0.95)], amber, Stroke::NONE));
}

/// One icon, `size` from its middle to its edge.
pub fn icon(p: &Painter, job: Job, c: Pos2, size: f32, over: bool) {
    let faint = |colour| if over { dimmed(colour, 0.6) } else { colour };
    let (pen, amber) = (Stroke::new(1.5, faint(look::CYAN)), faint(look::AMBER));
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    let full = |points: Vec<Pos2>| p.add(Shape::convex_polygon(points, amber, Stroke::NONE));
    let line = |points: Vec<Pos2>| p.add(Shape::line(points, pen));
    let closed = |points: Vec<Pos2>| p.add(Shape::closed_line(points, pen));
    let frame = |from: Pos2, to: Pos2| p.rect_stroke(Rect::from_min_max(from, to), 0.0, pen, StrokeKind::Middle);
    match job {
        // (The heading's own, which opens it.)
        Job::Yours => openers::icon(p, What::Game, c, 0.94 * size, pen),
        // A window, a play arrow in it.
        Job::Copy => {
            frame(at(-1.0, -0.8), at(1.0, 0.8));
            line(vec![at(-1.0, -0.4), at(1.0, -0.4)]);
            full(vec![at(-0.28, -0.2), at(0.42, 0.2), at(-0.28, 0.6)]);
        }
        // A stopwatch.
        Job::Timing => {
            p.circle_stroke(at(0.0, 0.18), 0.76 * size, pen);
            line(vec![at(0.0, -0.58), at(0.0, -0.95)]);
            line(vec![at(-0.3, -0.95), at(0.3, -0.95)]);
            line(vec![at(0.62, -0.5), at(0.8, -0.68)]);
            p.line_segment([at(0.0, 0.18), at(0.3, -0.22)], Stroke::new(2.0, amber));
        }
        // A camera.
        Job::Pictures => {
            closed([[-1.0, -0.5], [-0.5, -0.5], [-0.3, -0.8], [0.3, -0.8], [0.5, -0.5], [1.0, -0.5], [1.0, 0.75], [-1.0, 0.75]].map(|[x, y]| at(x, y)).to_vec());
            p.circle_stroke(at(0.0, 0.1), 0.38 * size, Stroke::new(1.8, amber));
        }
        // A flask, half full.
        Job::Tests => {
            full(vec![at(-0.42, 0.25), at(0.42, 0.25), at(0.68, 0.78), at(-0.68, 0.78)]);
            closed([[-0.28, -0.95], [-0.28, -0.3], [-0.86, 0.92], [0.86, 0.92], [0.28, -0.3], [0.28, -0.95]].map(|[x, y]| at(x, y)).to_vec());
            line(vec![at(-0.45, -0.95), at(0.45, -0.95)]);
        }
        // A hammer, leant.
        Job::Build => {
            let (s, k) = 0.75f32.sin_cos();
            let at = |x: f32, y: f32| at(x * k - y * s, x * s + y * k);
            closed([[-0.13, -0.3], [0.13, -0.3], [0.13, 1.1], [-0.13, 1.1]].map(|[x, y]| at(x, y)).to_vec());
            full([[-0.62, -0.85], [0.62, -0.85], [0.62, -0.3], [-0.62, -0.3]].map(|[x, y]| at(x, y)).to_vec());
        }
        // Two ways that come to one (the owner, 2026-12-25: "Have a special icon for merging").
        Job::Merge => {
            for side in [-1.0, 1.0] {
                p.circle_stroke(at(0.68 * side, -0.7), 0.24 * size, pen);
                let turn = (0..=8).map(|k| k as f32 / 8.0).map(|t| at(0.68 * side * (1.0 - t * t), -0.36 + 0.5 * (2.0 * t - t * t)));
                line(turn.collect());
            }
            line(vec![at(0.0, 0.12), at(0.0, 0.5)]);
            p.circle_filled(at(0.0, 0.68), 0.29 * size, amber);
        }
        // Lines one writes to a computer.
        Job::Other => {
            line(vec![at(-0.8, -0.55), at(-0.2, 0.0), at(-0.8, 0.55)]);
            p.line_segment([at(0.05, 0.6), at(0.85, 0.6)], Stroke::new(2.0, amber));
        }
    }
}
