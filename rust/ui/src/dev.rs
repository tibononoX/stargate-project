//! The developer's panel (F3, in a development build alone): what is tuned or tried while the game is made, out of the players' menus. Its
//! figures come from the game a line each; its buttons are the keys of `desk` that try things.
use egui::{Rect, Ui, UiBuilder, pos2};

use crate::Asked;
use crate::look::{self, SECOND, TEXT, UNIT};

/// What its buttons ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    /// On foot, or flying again (F6).
    Walk,
    /// An hour later, or sooner (PageUp, PageDown).
    Later,
    Sooner,
    /// Edges smoothed the next way (F7).
    Edges,
    /// Waiting for the screen, or not (F10).
    Waits,
    /// What the last frames took, printed (F8).
    Times,
    /// The graphics card lost on purpose (F9).
    Lose,
}

const BUTTONS: [(Do, &str); 7] = [
    (Do::Walk, "On foot / flying (F6)"),
    (Do::Later, "An hour later (PgUp)"),
    (Do::Sooner, "An hour sooner (PgDn)"),
    (Do::Edges, "Next smoothing (F7)"),
    (Do::Waits, "Wait for the screen (F10)"),
    (Do::Times, "Times printed (F8)"),
    (Do::Lose, "Lose the card (F9)"),
];

pub fn panel(ui: &mut Ui, lines: &[String], asked: &mut Asked) {
    // (At the right, under where one is; its frame laid behind once its rows are.)
    let screen = ui.max_rect();
    let left = screen.right() - 23.5 * UNIT;
    let room = Rect::from_min_max(pos2(left, screen.top() + 11.0 * UNIT), pos2(screen.right() - 2.5 * UNIT, screen.bottom() - 4.0 * UNIT));
    let behind = ui.painter().add(egui::Shape::Noop);
    let held = ui.scope_builder(UiBuilder::new().max_rect(room.shrink(1.4 * UNIT)), |ui| {
        ui.label(egui::RichText::new("DEVELOPER").font(look::titled(1.0)).color(look::CYAN));
        ui.label(egui::RichText::new("F3 to close; for who makes the game").font(look::read(0.8)).color(SECOND));
        ui.add_space(0.4 * UNIT);
        for l in lines {
            ui.label(egui::RichText::new(l).font(look::read(0.9)).color(TEXT));
        }
        ui.add_space(0.6 * UNIT);
        for (does, name) in BUTTONS {
            if look::button(ui, name, true, false).clicked() {
                asked.dev.push(does);
            }
        }
    });
    let r = Rect::from_min_max(room.min, pos2(room.right(), held.response.rect.bottom() + 1.4 * UNIT));
    ui.painter().set(behind, egui::Shape::Vec(look::framed(r, 1.0, look::glassed(ui))));
}
