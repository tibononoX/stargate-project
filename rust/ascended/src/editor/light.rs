//! The Light and layers tab, in A1 the hour and the day where one is (docs/ascended-editor-plan/02-the-program.md §6); its layers and lamp
//! come in A4.
use egui::{Align2, Sense, Stroke, pos2, vec2};
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::tab::{Group, Host, Tab};

pub struct Light;

impl Tab for Light {
    const NAME: &'static str = "Light and layers";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "The world lit as the game lights it: its hour and its day, set here.",
        parts: &[
            Part { name: "Hour", does: "The hour where one is, 0 to 24, as the game's clock shows it; dragged, the world's clock moves to it." },
            Part { name: "Day", does: "A day of the world's own sooner or later, the hour kept." },
        ],
        keys: &[Key { key: "PageUp", verb: Verb::Press, does: "An hour later, in the view; PageDown sooner" }],
    };

    fn opened(_: &mut Host<'_>, _: Option<&serde_json::Value>) -> Light {
        Light
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let here = host.view.here();
        look::heading(ui, "Hour");
        let hour = here.hour;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Hour").font(look::read(1.0)).color(look::TEXT));
            look::help(ui, Light::HELP.part("Hour").map_or("", |p| p.does));
        });
        if let Some(to) = bar(ui, hour.map(|h| h / 24.0)) {
            host.view.set_hour(to * 24.0);
        }
        let told = hour.map_or_else(|| "–".to_string(), |h| format!("{:02}:{:02}", h.floor() as u32 % 24, ((h.fract() * 60.0).floor() as u32).min(59)));
        ui.label(egui::RichText::new(told).font(look::strong(1.2)).color(look::CYAN));
        ui.add_space(look::UNIT);
        look::heading(ui, "Day");
        ui.horizontal(|ui| {
            if look::button(ui, "‹ A day sooner", true, false).clicked() {
                host.view.flown.later(-24.0);
            }
            if look::button(ui, "A day later ›", true, false).clicked() {
                host.view.flown.later(24.0);
            }
            look::help(ui, Light::HELP.part("Day").map_or("", |p| p.does));
        });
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
