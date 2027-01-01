//! What the free camera points at out in space: a thin ring round the body, its name and how far it is. And how fast it goes, and which camera it is.
use std::sync::Arc;

use egui::{Color32, Galley, Pos2, Rect, Stroke, pos2, vec2};

use crate::look;
use crate::map::ground::far_words;

/// A body pointed at: its place on the system's map, its name, how far its ground is, m; where it is off the middle of the view, right and up, and how
/// large, 1 to the view's side.
#[derive(Clone, Debug, PartialEq)]
pub struct Pointed {
    pub id: u32,
    pub name: String,
    pub far: f64,
    pub on: [f32; 2],
    pub large: f32,
}

/// An astronomical unit, m.
const AU: f64 = 1.495_978_707e11;
/// Its ring is no smaller than so many units round, nor drawn round one that is seen larger than the second.
const RING: [f32; 2] = [0.7, 3.0];

/// How far in words: km to a million, then millions of them, then AU.
fn words(m: f64) -> String {
    match m {
        m if m < 1e9 => far_words(m),
        m if m < 0.5 * AU => format!("{:.1} million km", m / 1e9),
        m => format!("{:.2} AU", m / AU),
    }
}
/// How fast, in words: m/s, km/s, then millions of them.
fn fast(v: f64) -> String {
    match v {
        v if v < 1e9 => format!("{}/s", far_words(v)),
        v => format!("{:.1} million km/s", v / 1e9),
    }
}
/// Words over the world itself, a thin dark edge round them: read over a white cloud too.
pub(crate) fn edged(p: &egui::Painter, at: Pos2, words: Arc<Galley>) {
    edged_in(p, at, words, look::TEXT);
}
/// The same, its words in that colour where they have none of their own.
pub(crate) fn edged_in(p: &egui::Painter, at: Pos2, words: Arc<Galley>, colour: Color32) {
    for by in [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]] {
        p.galley_with_override_text_color(at + by.into(), words.clone(), Color32::from_black_alpha(190));
    }
    p.galley(at, words, colour);
}
/// Low in the middle of the view: which camera, by which body and how far off its ground.
pub fn camera(p: &egui::Painter, screen: Rect, (camera, by): (&str, Option<&(String, f64)>)) {
    let said = by.map_or_else(|| camera.to_string(), |(name, far)| format!("{camera}: {name}, {}", words(*far)));
    let said = p.layout_no_wrap(said, look::read(0.9), look::faded(look::TEXT, 0.9));
    edged(p, pos2(screen.center().x - said.size().x / 2.0, screen.bottom() - 3.9 * look::UNIT - said.size().y), said);
}
/// Under it, how fast; and, once the wheel has changed it, how many times as fast as a ship.
pub fn speed(p: &egui::Painter, screen: Rect, (v, times): (f64, f64)) {
    let at = pos2(screen.center().x, screen.bottom() - 2.0 * look::UNIT);
    let said = p.layout_no_wrap(fast(v), look::read(1.0), look::faded(look::TEXT, 0.9));
    let (left, top) = (at.x - said.size().x / 2.0, at.y - said.size().y);
    let right = left + said.size().x + 0.6 * look::UNIT;
    edged(p, pos2(left, top), said);
    if (times - 1.0).abs() > 0.05 {
        let by = p.layout_no_wrap(if times < 0.95 { format!("×{times:.2}") } else { format!("×{times:.1}") }, look::read(0.9), look::faded(look::SECOND, 0.9));
        edged(p, pos2(right, top), by);
    }
}
pub fn drawn(p: &egui::Painter, screen: Rect, at: &Pointed) {
    let half = screen.width() / 2.0;
    let large = at.large * half;
    let near = large > RING[1] * look::UNIT;
    // (Seen large, its name is under the middle of the view.)
    let middle = if near { screen.center() } else { screen.center() + vec2(at.on[0], -at.on[1]) * half };
    let ring = (large + 0.4 * look::UNIT).max(RING[0] * look::UNIT);
    let edge = look::faded(look::CYAN, 0.7);
    if near {
        p.circle_filled(middle, 1.7, edge);
    } else {
        p.circle_stroke(middle, ring, Stroke::new(1.0, edge));
    }
    let left = middle.x + if near { 0.8 * look::UNIT } else { ring + 0.6 * look::UNIT };
    let name = p.layout_no_wrap(at.name.clone(), look::read(1.0), look::faded(look::TEXT, 0.9));
    let far = p.layout_no_wrap(words(at.far), look::read(0.9), look::faded(look::SECOND, 0.9));
    let top = middle.y - (name.size().y + far.size().y) / 2.0;
    let under = top + name.size().y;
    edged(p, pos2(left, top), name);
    edged(p, pos2(left, under), far);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_fast_is_told_in_the_words_that_fit() {
        assert_eq!([12.4, 4240.0, 3.0e8, 2.5e9].map(fast), ["12 m/s", "4.2 km/s", "300,000 km/s", "2.5 million km/s"].map(String::from));
    }
    #[test]
    fn how_far_is_told_in_the_words_that_fit() {
        assert_eq!([4240.0, 3.8e8, 1.79e10, 1.2 * AU].map(words), ["4.2 km".to_string(), far_words(3.8e8), "17.9 million km".into(), "1.20 AU".into()]);
    }
}
