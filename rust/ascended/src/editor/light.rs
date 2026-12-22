//! The Light and layers tab (docs/ascended-editor-plan/02-the-program.md §6): its layers and its lamp come in A4. Its hour and its day were
//! here till the owner, 2026-12-22, had them on the view ("a draggable day length timebar ... instead of using light & layers tab"):
//! `editor::day`.
use egui::{Align2, Sense, Stroke, pos2, vec2};
use ui::help::{Key, Page, Verb};
use ui::look;

use crate::tab::{Group, Host, Tab};

pub struct Light;

impl Tab for Light {
    const NAME: &'static str = "Light and layers";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "The world's layers and its lamp (A4, not built yet). Its hour and its day are set on the view's day bar, under its picture.",
        parts: &[],
        keys: &[Key { key: "PageUp", verb: Verb::Press, does: "An hour later, in the view; PageDown sooner" }],
    };

    fn opened(_: &mut Host<'_>, _: Option<&serde_json::Value>) -> Light {
        Light
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut Host<'_>) {
        look::heading(ui, "Layers and the lamp");
        ui.label(egui::RichText::new("Not built yet (A4). The hour and the day: the bar under the view.").font(look::read(0.9)).color(look::SECOND));
    }
}

/// A bar of the gate room's look, 0 to 1: its share filled cyan, dragged or clicked to a new one; none while unknown.
pub fn bar(ui: &mut egui::Ui, share: Option<f64>) -> Option<f64> {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 1.2 * look::UNIT), Sense::click_and_drag());
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::DEEP);
    p.rect_stroke(r, 0.0, Stroke::new(1.0, if response.hovered() { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
    match share {
        Some(s) => {
            let x = r.left() + r.width() * s.clamp(0.0, 1.0) as f32;
            p.rect_filled(egui::Rect::from_min_max(r.min, pos2(x, r.bottom())), 0.0, look::faded(look::CYAN, 0.55));
            p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(2.0, look::WHITE));
        }
        None => {
            p.text(r.center(), Align2::CENTER_CENTER, "–", look::read(0.9), look::SECOND);
        }
    }
    let to = response.interact_pointer_pos().filter(|_| response.dragged() || response.clicked())?;
    share.map(|_| f64::from(((to.x - r.left()) / r.width()).clamp(0.0, 0.999)))
}
