//! The window's own edges, since it has none of Windows': where the pointer would size it.
use winit::window::{CursorIcon, ResizeDirection as To};

/// How near an edge the pointer sizes the window, pixels.
const GRIP: f64 = 7.0;

/// The edge or corner the pointer would size the window by, in a window `size` pixels whose corners are cut by `cut` pixels.
pub fn edge((x, y): (f64, f64), (w, h): (f64, f64), cut: f64) -> Option<To> {
    let near = cut + GRIP;
    let corners = [(x + y, To::NorthWest), (w - x + y, To::NorthEast), (x + h - y, To::SouthWest), (w - x + h - y, To::SouthEast)];
    let sides = [(x, To::West), (w - x, To::East), (y, To::North), (h - y, To::South)];
    corners.iter().find(|c| c.0 < near).or_else(|| sides.iter().find(|s| s.0 < GRIP)).map(|e| e.1)
}
pub fn pointer(e: To) -> CursorIcon {
    match e {
        To::East | To::West => CursorIcon::EwResize,
        To::North | To::South => CursorIcon::NsResize,
        To::NorthEast | To::SouthWest => CursorIcon::NeswResize,
        To::NorthWest | To::SouthEast => CursorIcon::NwseResize,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edges_and_the_cut_corners_size_the_window_and_its_middle_does_not() {
        let at = |x, y| edge((x, y), (1600.0, 900.0), 20.0);
        assert_eq!([at(800.0, 450.0), at(800.0, 12.0)], [None, None]);
        assert_eq!([at(3.0, 450.0), at(1597.0, 450.0), at(800.0, 2.0), at(800.0, 899.0)], [Some(To::West), Some(To::East), Some(To::North), Some(To::South)]);
        assert_eq!([at(10.0, 10.0), at(1590.0, 5.0), at(4.0, 880.0), at(1585.0, 890.0)], [Some(To::NorthWest), Some(To::NorthEast), Some(To::SouthWest), Some(To::SouthEast)]);
    }
}
