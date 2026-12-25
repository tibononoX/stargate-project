//! Where the tuner's map is drawn: over the View, as a view of its own; or, so that the world is seen beside it (the owner, 2026-12-25: "It'd be great to be able
//! to pop out the sound time, or at least have it side by side the world's view in real time"), in a tab of its own, the Sound Map, docked by the View or in a
//! window. Two bare icons by its "?" ask for these, their names shown on hover.
use egui::{Color32, Rect, Sense, Shape, Stroke, pos2, vec2};
use sound::layers::Layers;
use ui::look;

use super::Sounds;
use super::look::Look;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    /// Docked by the View, half of its width each.
    Beside,
    /// In a window of its own.
    Window,
}
impl Where {
    pub fn name(self) -> &'static str {
        match self {
            Where::Beside => "Beside the world",
            Where::Window => "In a window of its own",
        }
    }
    /// Half as large as `s` round `r`'s middle: two panes, the right one filled; a box one leaves by its corner.
    fn drawn(self, p: &egui::Painter, r: Rect, ink: Color32) {
        let (line, r) = (Stroke::new(1.5, ink), r.shrink(0.28 * r.width()));
        match self {
            Where::Beside => {
                p.rect_stroke(r, 0.0, line, egui::StrokeKind::Middle);
                p.rect_filled(Rect::from_min_max(r.center_top(), r.max), 0.0, ink);
            }
            Where::Window => {
                let (cut, tip) = (0.45 * r.width(), r.right_top() + vec2(0.12, -0.12) * r.width());
                p.add(Shape::line(vec![pos2(r.left() + cut, r.top()), r.left_top(), r.left_bottom(), r.right_bottom(), pos2(r.right(), r.bottom() - cut)], line));
                p.line_segment([r.center(), tip], line);
                p.add(Shape::line(vec![tip - vec2(cut, 0.0), tip, tip + vec2(0.0, cut)], line));
            }
        }
    }
}

impl Sounds {
    /// Beside the world's view, it is the world itself that is heard and drawn, as one flies it.
    pub fn lives(&self) -> bool {
        self.aside && self.look.cover.is_none()
    }
    /// In a tab of its own from now on: on the world as one flies it, all of it, as loud and by the ears the player has set the game's.
    pub fn goes_aside(&mut self, set: &ui::settings::Sound) {
        if !std::mem::replace(&mut self.aside, true) {
            self.look = Look { cover: None, alone: None, layers: Layers::ALL, ..self.look };
            self.look.as_set(set);
        }
    }
    /// The places it may go to from where it is, at the left of its "?" (`mark`); the one clicked asked for. Where they are drawn, with it.
    pub fn moves(&mut self, ui: &egui::Ui, mark: Rect) -> Rect {
        let own = ui.ctx().viewport_id() != egui::ViewportId::ROOT;
        let to: &[Where] = if own {
            &[Where::Beside]
        } else if self.aside {
            &[Where::Window]
        } else {
            &[Where::Window, Where::Beside]
        };
        let wide = 1.6 * look::UNIT;
        let mut r = Rect::from_min_size(pos2(mark.right() - wide, mark.bottom() - wide), vec2(wide, wide));
        for w in to {
            r = r.translate(vec2(-1.15 * wide, 0.0));
            let response = ui.interact(r, ui.scope_id().with(w.name()), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, w.name()));
            let p = ui.painter();
            p.circle_filled(r.center(), 0.45 * wide, Color32::from_black_alpha(150));
            w.drawn(p, r, if response.hovered() { look::CYAN } else { look::SECOND });
            if response.clicked() {
                self.wants = Some(*w);
            }
            response.on_hover_text(w.name());
        }
        r.union(mark)
    }
}
