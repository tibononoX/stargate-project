//! What a page of the Spaceship editor tells of its ship, drawn over it in its view: its length, its width and its height along it; its seats and its pilot's eye; its headlight. In the
//! frame its model is made in, turned with it.
use egui::{Align2, Color32, Pos2, Rect, Stroke, pos2, vec2};
use sim::craft::Craft;
use ui::look;

use super::{Page, eye_of};
use crate::models::shown::Stands;
use crate::view::View;

type V3 = [f64; 3];

/// A line between two places of the ship; barred at its ends, if it measures.
#[derive(Clone, Copy, Debug)]
struct Line {
    from: V3,
    to: V3,
    colour: Color32,
    barred: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    stands: Option<Stands>,
    lines: Vec<Line>,
    dots: Vec<(V3, Color32)>,
    words: Vec<(V3, String)>,
}
impl Drawn {
    /// Its page's, as it stands; `holds`: the box round what is seen of it, its least corner and its greatest.
    pub fn of(page: Page, of: Craft, stands: Stands, holds: Option<[V3; 2]>) -> Drawn {
        let mut d = Drawn { stands: Some(stands), ..Drawn::default() };
        match page {
            Page::Specs => holds.into_iter().for_each(|h| d.sized(h)),
            Page::Seats => d.seats(of),
            Page::Outside => d.headlight(of),
            Page::Flight => {}
        }
        d
    }
    /// Its length under its port side, its width under its nose, its height behind it.
    fn sized(&mut self, [lo, hi]: [V3; 2]) {
        let off = 0.04 * (hi[2] - lo[2]);
        let (y, x, z, aft) = (lo[1] - off, hi[0] + off, hi[2] + off, lo[2] - off);
        for (from, to) in [([x, y, lo[2]], [x, y, hi[2]]), ([lo[0], y, z], [hi[0], y, z]), ([0.0, lo[1], aft], [0.0, hi[1], aft])] {
            let long = (0..3).map(|k| to[k] - from[k]).sum::<f64>();
            self.lines.push(Line { from, to, colour: look::CYAN, barred: true });
            self.words.push((core::array::from_fn(|k| 0.5 * (from[k] + to[k])), format!("{long:.1} m")));
        }
    }
    fn seats(&mut self, of: Craft) {
        for p in of.seats() {
            self.dots.push((p.hips, look::CYAN));
        }
        let e @ [x, y, z] = eye_of(of);
        self.dots.push((e, look::AMBER));
        for up in [0.6, -0.6] {
            self.lines.push(Line { from: e, to: [x, y + up, z + 4.0], colour: look::AMBER, barred: false });
        }
        self.words.push(([x, y + 0.5, z], "The pilot's eye".into()));
    }
    fn headlight(&mut self, of: Craft) {
        let [at, way] = (of.spec().headlight)();
        self.dots.push((at, look::AMBER));
        self.lines.push(Line { from: at, to: core::array::from_fn(|k| at[k] + 5.0 * way[k]), colour: look::AMBER, barred: false });
        self.words.push((core::array::from_fn(|k| at[k] + 5.0 * way[k]), "Its headlight".into()));
    }
    /// Where a place of the ship is seen in a view drawn over `r`.
    pub fn at(&self, p: V3, r: Rect, view: &View) -> Option<Pos2> {
        let (s, o) = (self.stands?, view.orbit.as_ref()?);
        let (sin, cos) = s.turn.sin_cos();
        let there = [s.at[0] + cos * p[0] + sin * p[2], s.foot + s.up + p[1], s.at[1] - sin * p[0] + cos * p[2]];
        let k = 0.5 * r.width() / view.flown.wide();
        o.seen(there).map(|[x, y]| r.center() + vec2(k * x as f32, -k * y as f32))
    }
    pub fn ui(&self, p: &egui::Painter, r: Rect, view: &View) {
        let at = |q: V3| self.at(q, r, view);
        for l in &self.lines {
            let Some((a, b)) = at(l.from).zip(at(l.to)) else { continue };
            let stroke = Stroke::new(1.5, l.colour);
            p.line_segment([a, b], stroke);
            // (Seen end on, a length measures nothing: no bars.)
            if l.barred && a.distance(b) > look::UNIT {
                let side = 0.4 * look::UNIT * (b - a).normalized().rot90();
                [a, b].iter().for_each(|e| _ = p.line_segment([*e - side, *e + side], stroke));
            }
        }
        for (q, colour) in &self.dots {
            at(*q).iter().for_each(|c| _ = p.circle_filled(*c, 0.25 * look::UNIT, *colour));
        }
        for (q, words) in &self.words {
            let Some(c) = at(*q) else { continue };
            let text = p.layout_no_wrap(words.clone(), look::strong(0.85), look::CYAN);
            let plate = Align2::CENTER_CENTER.anchor_size(pos2(c.x, c.y), text.size()).expand(0.2 * look::UNIT);
            p.rect_filled(plate, 0.0, Color32::from_black_alpha(190));
            p.galley(plate.shrink(0.2 * look::UNIT).min, text, look::CYAN);
        }
    }
}
