//! The galaxy from above, Earth at its top as in the star map: the canon worlds, the way an address draws, the tube along it, where one is on it. As near as the
//! way needs, the whole galaxy at most (the web's page has the same).
use egui::{Color32, Pos2, Rect, Sense, Stroke, pos2, vec2};
use rules::galaxy::SUN;
use sim::trip::tunnel::PLACES;
use ui::look;

use super::Wormhole;

/// The galaxy's own radius, light years (`galaxy/system.ts` `GALAXY_RADIUS`).
const RADIUS: f64 = 52_000.0;
/// The least it shows across, light years.
const LEAST: f64 = 2_000.0;
/// How high the map is, units.
const HIGH: f32 = 13.0;

/// Which part of the galaxy is shown: its middle, how far across.
fn part_of(points: &[[f64; 3]]) -> ([f64; 2], f64) {
    let ends = [0, 1].map(|k| points.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]));
    let across = (ends[0][1] - ends[0][0]).max(ends[1][1] - ends[1][0]).max(LEAST) * 1.5;
    if across >= 1.6 * RADIUS { ([0.0; 2], 2.1 * RADIUS) } else { (ends.map(|[a, b]| 0.5 * (a + b)), across) }
}

pub fn ui(ui: &mut egui::Ui, w: &mut Wormhole) {
    let u = look::UNIT;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH * u), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 0.0, look::DEEP);
    let points = w.way().points.clone();
    let ([cx, cy], across) = part_of(&points);
    let k = f64::from(r.width().min(r.height())) / across;
    let at = |x: f64, y: f64| -> Pos2 { r.center() + vec2(((y - cy) * k) as f32, ((x - cx) * k) as f32) };
    let faint = Stroke::new(1.0, look::faded(look::LINE, 0.5));
    for far in [SUN[0].abs(), RADIUS] {
        p.circle_stroke(at(0.0, 0.0), (far * k) as f32, faint);
    }
    for (_, place) in &w.worlds {
        p.circle_filled(at(place[0], place[1]), 1.0, look::faded(look::AMBER, 0.6));
    }
    p.add(egui::Shape::line(points.iter().map(|q| at(q[0], q[1])).collect(), Stroke::new(1.0, look::faded(look::TEXT, 0.75))));
    if let Some(t) = w.trip() {
        // (Where on the way each place of the tube is: the way, its sharpest corners eased.)
        let on = |n: usize| t.tunnel.on.get(3 * n..3 * n + 2).map(|q| at(q[0].into(), q[1].into()));
        p.add(egui::Shape::line((0..=PLACES).filter_map(on).collect(), Stroke::new(2.0, look::CYAN)));
        if let Some(one) = on((t.along.clamp(0.0, 1.0) * PLACES as f64).round() as usize) {
            p.circle_filled(one, 0.28 * u, Color32::WHITE);
        }
    }
    // (Each name on the side its way does not go.)
    if let ([one, next, ..], [.., before, last]) = (&points[..], &points[..]) {
        for (name, [q, by]) in w.names().into_iter().zip([[one, next], [last, before]]) {
            named(&p, r, (at(q[0], q[1]), by[1] > q[1]), name);
        }
    }
}

/// A world's dot, its name by it, at its left where asked and there is room, inside the map.
fn named(p: &egui::Painter, r: Rect, (at, left): (Pos2, bool), name: &str) {
    let u = look::UNIT;
    p.circle_filled(at, 0.18 * u, look::WHITE);
    let g = p.layout_no_wrap(name.into(), look::strong(0.8), look::TEXT);
    let wide = 0.5 * u + g.size().x;
    let right = at.x + wide < r.right() && !(left && at.x - wide > r.left());
    let x = if right { at.x + 0.5 * u } else { at.x - 0.5 * u - g.size().x };
    p.galley(pos2(x, (at.y - 0.5 * g.size().y).clamp(r.top(), r.bottom() - g.size().y)), g, look::TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_near_as_the_way_needs() {
        let (middle, across) = part_of(&[[-26_700.0, 0.0, 0.0], [-25_700.0, 4_000.0, 0.0]]);
        assert_eq!((middle, across), ([-26_200.0, 2_000.0], 6_000.0));
        assert_eq!(part_of(&[[-26_700.0, 0.0, 0.0], [30_000.0, 0.0, 0.0]]), ([0.0; 2], 2.1 * RADIUS), "far: the whole galaxy");
        assert_eq!(part_of(&[[0.0; 3], [10.0, 0.0, 0.0]]).1, 3_000.0, "near: no nearer than this");
    }
}
