//! A tab brought back from its window into the editor's by hand (docs/ascended-editor-plan/02-the-program.md §7): the handle in its heading, pressed, puts it
//! back where it was; dragged over the editor's window, shows there where it would land (`Dock::target`), and lands there let go of. Where the windows stand
//! on the screen, so that what one holds is known by the other: the mouse is the window's it was pressed in until its button is let go.
use egui::{CursorIcon, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, ViewportId, pos2, vec2};
use ui::look;

use crate::layout::Layout;
use crate::tabs::Which;

/// The handle's name, and what it does.
pub const NAME: &str = "Back into the editor";
const DOES: &str = "Press it, or drag it over the editor's window: it lands where that shows.";

/// A window's inner corner on the screen, px, and its pixels to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f32; 2],
    pub ppp: f32,
}
impl Default for Stand {
    fn default() -> Stand {
        Stand { at: [0.0; 2], ppp: 1.0 }
    }
}
impl Stand {
    pub fn of(window: &winit::window::Window, ppp: f32) -> Stand {
        let at = window.inner_position().unwrap_or_default();
        Stand { at: [at.x as f32, at.y as f32], ppp }
    }
    /// A place in it, points, on the screen, px.
    pub fn on_screen(self, p: Pos2) -> [f32; 2] {
        [self.at[0] + p.x * self.ppp, self.at[1] + p.y * self.ppp]
    }
    /// A place on the screen, px, in it, points.
    pub fn within(self, [x, y]: [f32; 2]) -> Pos2 {
        egui::pos2((x - self.at[0]) / self.ppp, (y - self.at[1]) / self.ppp)
    }
}

/// The editor's window, and the window out whose pass runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stands {
    pub main: Stand,
    pub out: Stand,
}

/// A heading's row: the handle's place at its right end, and what is left of it.
pub fn placed(row: Rect) -> (Rect, Rect) {
    let wide = 1.9 * look::UNIT;
    let mark = Rect::from_min_size(pos2(row.right() - wide, row.top()), vec2(wide, wide));
    (mark, Rect::from_min_max(row.min, pos2(mark.left() - 0.8 * look::UNIT, row.bottom())))
}
/// The handle: a box, and what comes into it by its corner.
pub fn handle(ui: &Ui, r: Rect) -> Response {
    let seen = ui.interact(r, ui.scope_id().with(NAME), Sense::click_and_drag());
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, NAME));
    let line = Stroke::new(1.6, if seen.hovered() || seen.dragged() { look::CYAN } else { look::SECOND });
    let (p, b) = (ui.painter(), Rect::from_center_size(r.center(), egui::Vec2::splat(0.75 * look::UNIT)));
    let (cut, tip) = (0.45 * b.width(), b.center() - vec2(0.12, -0.12) * b.width());
    p.add(Shape::line(vec![pos2(b.left() + cut, b.top()), b.left_top(), b.left_bottom(), b.right_bottom(), pos2(b.right(), b.bottom() - cut)], line));
    p.line_segment([b.right_top() + vec2(0.12, -0.12) * b.width(), tip], line);
    p.add(Shape::line(vec![tip - vec2(0.0, cut), tip, tip + vec2(cut, 0.0)], line));
    seen.on_hover_cursor(CursorIcon::Grab).on_hover_ui(|ui| {
        ui.set_max_width(20.0 * look::UNIT);
        ui.label(egui::RichText::new(NAME).font(look::strong(0.95)).color(look::TEXT));
        ui.label(egui::RichText::new(DOES).font(look::read(0.95)).color(look::SECOND));
    })
}

impl Layout {
    /// What was done with a window out's handle in its pass. Over its own window it is over nothing: that one lies over the editor's. Esc lets go of it, moved nowhere.
    pub(crate) fn handled(&mut self, which: Which, h: &Response) {
        let ctx = &h.ctx;
        if h.clicked() {
            self.put_back(which);
            return ctx.request_repaint_of(ViewportId::ROOT);
        }
        if !h.dragged() && !h.drag_stopped() {
            return;
        }
        let at = h.interact_pointer_pos().filter(|p| !ctx.content_rect().contains(*p));
        let at = at.map(|p| self.stands.main.within(self.stands.out.on_screen(p)));
        let stopped = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if stopped {
            ctx.stop_dragging();
        }
        self.brought = at.filter(|_| h.dragged() && !stopped).map(|p| (which, p));
        if let Some(t) = at.filter(|_| h.drag_stopped() && !stopped).and_then(|p| self.dock.target(p)) {
            self.out.retain(|o| o.which != which);
            self.dock.put(which, t);
            if which != Which::Helpbook {
                self.front = which;
            }
        }
        ctx.set_cursor_icon(CursorIcon::Grabbing);
        ctx.request_repaint_of(ViewportId::ROOT);
    }
}
