//! What the star map asks to be drawn in the game's view (`ui` fills it, `draw::map` draws it, under the screens): today's map on the graphics card
//! (glMap.ts), its programs as it has them, each draw told its numbers by their names. Everything in the screens' points (px a CSS pixel),
//! as today's in CSS pixels; `scale`, the window's pixels a point.
use std::sync::Arc;

/// Today's programs: the space behind, the far stars, the lines, a star, a black hole, a world; the galaxy's disc, its stars, the systems on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Program {
    Space,
    Points,
    Line,
    Star,
    Hole,
    World,
    Disc,
    Stars,
    Marks,
}
impl Program {
    /// A point's floats, for those drawn as points: a far star's, a galaxy's star's (place, size, colour, how bright), a system's mark (where, px,
    /// its sun's radius and its light's, its colour, how opaque, hollow or not).
    pub fn floats(self) -> usize {
        if self == Program::Marks { 9 } else { 8 }
    }
}

/// A number a program is told: its floats (a vector, a matrix by columns, a list one after the other), or a whole number.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    F(Vec<f32>),
    I(i32),
}
/// A draw's numbers, by their names in today's programs (`u_lens`, `u_show`, ...).
pub type Told = Vec<(&'static str, Value)>;

/// How a draw meets what is drawn before it: over all; a body's colours, keeping no depth; a body's depth alone; a line hidden by what stands in
/// front of it (by depth).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Meets {
    Over,
    Body,
    Solid,
    Hidden,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    /// A quad: the whole map (space), or round a body (its `u_quad`).
    Quad { program: Program, meets: Meets, told: Told },
    /// Points (`Points`, `Stars`, `Marks`), so many floats each (`Program::floats`), `count` of them drawn: kept by `id` once sent, or sent anew
    /// each frame (none).
    Points { program: Program, told: Told, id: Option<u64>, points: Arc<Vec<f32>>, count: u32 },
    /// Ribbons along lines (glMap.ts `Ribbons`): each corner x, y (px), its depth, how far from the line's middle (px); its colour and how
    /// opaque; its half width (px), soft or not.
    Lines { meets: Meets, told: Told, corners: Vec<[f32; 10]> },
}

/// A frame of the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    /// The part of the window it fills, points: left, top, width, height.
    pub cut: [f32; 4],
    pub scale: f32,
    pub draws: Vec<Draw>,
}
impl Map {
    /// Whether it hides a window of so many pixels from edge to edge, by the space it lays first, which lets nothing through: what is under it need not be drawn.
    pub fn fills(&self, size: [u32; 2]) -> bool {
        let [x, y, w, h] = self.cut.map(|v| (v * self.scale).round());
        let space = matches!(self.draws.first(), Some(Draw::Quad { program: Program::Space, .. }));
        space && x <= 0.0 && y <= 0.0 && x + w >= size[0] as f32 && y + h >= size[1] as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_space_from_edge_to_edge_hides_the_window() {
        let quad = |program| Draw::Quad { program, meets: Meets::Over, told: Vec::new() };
        let map = |cut, scale, draws| Map { cut, scale, draws };
        let whole = [0.0, 0.0, 1280.0, 720.0];
        assert!(map(whole, 1.5, vec![quad(Program::Space), quad(Program::World)]).fills([1920, 1080]));
        assert!(!map(whole, 1.0, vec![quad(Program::Space)]).fills([1920, 1080]), "a part of the window");
        assert!(!map([10.0, 0.0, 1270.0, 720.0], 1.5, vec![quad(Program::Space)]).fills([1920, 1080]), "a strip left at its side");
        assert!(!map(whole, 1.5, vec![quad(Program::World)]).fills([1920, 1080]), "no space behind it");
        assert!(!Map::default().fills([1920, 1080]));
    }
}
