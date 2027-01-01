//! A window of ours from edge to edge, as the launcher's (the owner, 2026-12-22: "the same style as" Stargate Galaxy Launcher (dev), "without
//! default windows window"): no border nor title bar of Windows'; the gate room's frame at its edge, its corners cut (`OFF`: off the
//! window itself, by the program, else the ground's colour), moved by its heading (twice: the whole screen), sized by its edges, its own three drawn at
//! the top right: put away, the whole screen, close. The frame tiles' (`frames/src/chrome.rs`), made the programs' own with no window
//! library's type: its edges are `Edge`, its pointers egui's; the program turns them into its window's.
use egui::{Align2, CursorIcon, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::look::{self, UNIT};

/// The corners' cut, points (the frame's own, `look::framed`).
pub const CUT: f32 = 1.2 * UNIT;
/// What is outside the frame's line at each corner, points along both sides: cut off the window itself where it can be (`desk::shaped`). (The frame a
/// point in, its line two wide: 2 - sqrt 2 past its cut.)
pub const OFF: f32 = CUT + 0.6;
/// How near its edge the pointer sizes the window, pixels.
const GRIP: f64 = 8.0;

/// What the window's frame was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    Drag,
    Away,
    Full,
    Close,
}

/// An edge or a corner the window is sized by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

/// What is under a pointer on the window's frame: an edge it is sized by; its heading, or one of its three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    Edge(Edge),
    Frame(Asked),
}

/// Which part of the window `inside` is laying out: the heading's row, after the title (its menus); the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Heading,
    Body,
}

/// The window's frame over the whole of `ui`: its `title` in the heading's row, `full` whether it takes the whole screen; `sides`, units
/// between the frame and the body at its left, right and bottom. `inside` lays out the heading's row after the title, then the body.
pub fn window(ui: &mut Ui, (title, full, sides): (&str, bool, f32), mut inside: impl FnMut(&mut Ui, Part)) -> Option<Asked> {
    let screen = ui.max_rect();
    ui.painter().add(egui::epaint::PathShape::convex_polygon(look::cut(screen, CUT), look::GROUND, egui::epaint::PathStroke::NONE));
    look::frame(ui, screen.shrink(1.0), 1.0);
    let row = row(screen);
    // (The heading's row moves the window, as a title bar would: given first, so what lies on it is pointed at before it.)
    let bar = ui.interact(row, ui.scope_id().with("bar"), Sense::click_and_drag());
    let named = ui.painter().text(pos2(row.left(), row.center().y), Align2::LEFT_CENTER, title, look::titled(1.2), look::CYAN);
    let mut asked = None;
    let mut right = row.right();
    for ((r, does), what) in three(row).into_iter().zip(["close", "full", "away"]) {
        right = r.left();
        if corner(ui, r, what, full) {
            asked = Some(does);
        }
    }
    let heading = Rect::from_min_max(pos2(named.right() + 1.5 * UNIT, row.top()), pos2(right - 1.0 * UNIT, row.bottom()));
    ui.scope_builder(UiBuilder::new().max_rect(heading), |ui| inside(ui, Part::Heading));
    if bar.double_clicked() {
        asked = Some(Asked::Full);
    } else if bar.drag_started() && !full {
        asked = Some(Asked::Drag);
    }
    let rest = Rect::from_min_max(pos2(screen.left() + sides * UNIT, row.bottom() + 0.4 * UNIT), pos2(screen.right() - sides * UNIT, screen.bottom() - sides * UNIT));
    ui.scope_builder(UiBuilder::new().max_rect(rest), |ui| inside(ui, Part::Body));
    asked
}

/// The heading's row of a window.
fn row(screen: Rect) -> Rect {
    Rect::from_min_size(pos2(screen.left() + 2.4 * UNIT, screen.top() + 0.8 * UNIT), vec2(screen.width() - 3.4 * UNIT, 2.4 * UNIT))
}
/// Its three at the right of that row, from the right.
fn three(row: Rect) -> [(Rect, Asked); 3] {
    let at = |k: f32| Rect::from_min_size(pos2(row.right() - (k + 1.0) * 2.4 * UNIT, row.top()), vec2(2.4 * UNIT, 1.9 * UNIT));
    [(at(0.0), Asked::Close), (at(1.0), Asked::Full), (at(2.0), Asked::Away)]
}
/// What is under a pointer at `at` on the frame of a window of `size` pixels, `ppp` of them a point, `full` whether it takes the whole screen: for a program that lays out nothing under that
/// pointer (a copy given orders, its owner's hand on it). The whole heading moves the window, its menus with it.
pub fn under(at: (f64, f64), size: (f64, f64), ppp: f32, full: bool) -> Option<Under> {
    if let Some(e) = edge(at, size, f64::from(CUT * ppp)).filter(|_| !full) {
        return Some(Under::Edge(e));
    }
    let [x, y, w, h] = [at.0, at.1, size.0, size.1].map(|v| v as f32 / ppp);
    let row = row(Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h)));
    let on = three(row).into_iter().find(|(r, _)| r.contains(pos2(x, y))).map(|t| t.1);
    on.or((!full && y <= row.bottom()).then_some(Asked::Drag)).map(Under::Frame)
}

/// One of the window's three, lit where pointed at; whether it was clicked.
fn corner(ui: &mut Ui, r: Rect, what: &str, full: bool) -> bool {
    let seen = ui.interact(r, ui.scope_id().with(what), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let lit = seen.hovered();
    let p = ui.painter();
    if lit {
        p.rect_filled(r, 0.0, look::GLASS[1]);
    }
    let pen = Stroke::new(1.6, if lit { look::CYAN } else { look::SECOND });
    let d = 0.75 * UNIT;
    let g = Rect::from_center_size(r.center(), vec2(d, d));
    match what {
        "away" => {
            p.line_segment([g.left_bottom(), g.right_bottom()], pen);
        }
        "full" if full => {
            // (Two squares, one behind: back to the window's own size.)
            let s = 0.25 * d;
            p.rect_stroke(Rect::from_min_max(pos2(g.left(), g.top() + s), pos2(g.right() - s, g.bottom())), 0.0, pen, egui::StrokeKind::Middle);
            p.line_segment([pos2(g.left() + s, g.top() + s), pos2(g.left() + s, g.top())], pen);
            p.line_segment([pos2(g.left() + s, g.top()), g.right_top()], pen);
            p.line_segment([g.right_top(), pos2(g.right(), g.bottom() - s)], pen);
            p.line_segment([pos2(g.right(), g.bottom() - s), pos2(g.right() - s, g.bottom() - s)], pen);
        }
        "full" => {
            p.rect_stroke(g, 0.0, pen, egui::StrokeKind::Middle);
        }
        _ => {
            p.line_segment([g.left_top(), g.right_bottom()], pen);
            p.line_segment([g.right_top(), g.left_bottom()], pen);
        }
    }
    seen.clicked()
}

/// The edge or corner the pointer would size the window by, at `at` of a window `size` pixels whose corners are cut by `cut` pixels.
pub fn edge(at: (f64, f64), size: (f64, f64), cut: f64) -> Option<Edge> {
    let (x, y, w, h) = (at.0, at.1, size.0, size.1);
    let near = cut + GRIP;
    // (A cut corner sizes by both its sides, from its slant out.)
    if x + y < near {
        return Some(Edge::NorthWest);
    }
    if (w - x) + y < near {
        return Some(Edge::NorthEast);
    }
    if x + (h - y) < near {
        return Some(Edge::SouthWest);
    }
    if (w - x) + (h - y) < near {
        return Some(Edge::SouthEast);
    }
    Some(match (x < GRIP, x >= w - GRIP, y < GRIP, y >= h - GRIP) {
        (true, ..) => Edge::West,
        (_, true, ..) => Edge::East,
        (_, _, true, _) => Edge::North,
        (_, _, _, true) => Edge::South,
        _ => return None,
    })
}

/// The pointer shown over an edge.
pub fn sizing(e: Edge) -> CursorIcon {
    match e {
        Edge::East | Edge::West => CursorIcon::ResizeHorizontal,
        Edge::North | Edge::South => CursorIcon::ResizeVertical,
        Edge::NorthEast | Edge::SouthWest => CursorIcon::ResizeNeSw,
        Edge::NorthWest | Edge::SouthEast => CursorIcon::ResizeNwSe,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_frame_s_edges_size_the_window_and_its_middle_does_not() {
        let (size, cut) = ((1600.0, 900.0), 20.0);
        assert_eq!(edge((800.0, 450.0), size, cut), None);
        assert_eq!(edge((3.0, 450.0), size, cut), Some(Edge::West));
        assert_eq!(edge((1597.0, 450.0), size, cut), Some(Edge::East));
        assert_eq!(edge((800.0, 2.0), size, cut), Some(Edge::North));
        assert_eq!(edge((800.0, 899.0), size, cut), Some(Edge::South));
        assert_eq!(edge((800.0, 12.0), size, cut), None);
    }

    #[test]
    fn our_frame_s_cut_corner_sizes_by_both_its_sides() {
        let (size, cut) = ((1600.0, 900.0), 20.0);
        assert_eq!(edge((10.0, 10.0), size, cut), Some(Edge::NorthWest));
        assert_eq!(edge((1590.0, 5.0), size, cut), Some(Edge::NorthEast));
        assert_eq!(edge((4.0, 880.0), size, cut), Some(Edge::SouthWest));
        assert_eq!(edge((1585.0, 890.0), size, cut), Some(Edge::SouthEast));
        assert_eq!(sizing(Edge::SouthEast), CursorIcon::ResizeNwSe);
    }

    #[test]
    fn a_hand_on_our_frame_is_told_what_it_holds() {
        let on = |x: f64, y: f64, ppp: f32, full: bool| under((x, y), (1600.0, 900.0), ppp, full);
        assert_eq!(on(700.0, 30.0, 1.0, false), Some(Under::Frame(Asked::Drag)));
        assert_eq!(on(700.0, 450.0, 1.0, false), None);
        assert_eq!(on(3.0, 450.0, 1.0, false), Some(Under::Edge(Edge::West)));
        // (Its three, from the right; at twice the pixels a point, twice as far in.)
        let three = |ppp: f32| [0.5_f32, 1.5, 2.5].map(|k| on(f64::from(1600.0 - (1.0 + k * 2.4) * UNIT * ppp), f64::from(1.7 * UNIT * ppp), ppp, false));
        let held = [Asked::Close, Asked::Full, Asked::Away].map(|a| Some(Under::Frame(a)));
        assert_eq!([three(1.0), three(2.0)], [held, held]);
        // (The whole screen taken, it is neither moved nor sized.)
        assert_eq!([on(700.0, 30.0, 1.0, true), on(3.0, 450.0, 1.0, true)], [None, None]);
    }
}
