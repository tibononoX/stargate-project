//! What the free camera points at out in space: a thin ring round the body it would go to, its name and how far it is.
use egui::{Rect, Stroke, pos2, vec2};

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
        m if m < 0.1 * AU => format!("{:.1} million km", m / 1e9),
        m => format!("{:.2} AU", m / AU),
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
    p.galley(pos2(left, top), name, look::TEXT);
    p.galley(pos2(left, under), far, look::SECOND);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_far_is_told_in_the_words_that_fit() {
        assert_eq!([4240.0, 3.8e8, 1.79e10, 1.2 * AU].map(words), ["4.2 km".to_string(), far_words(3.8e8), "17.9 million km".into(), "1.20 AU".into()]);
    }
}
