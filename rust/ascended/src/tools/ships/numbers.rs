//! Its Flight page and its From outside page: a bar for each figure that may be moved, the ship flown by them in the World's view, saved for the game.
use egui::Ui;
use sim::craft::Craft;
use ui::look;

use crate::families::rows::{Moves, buttons, fact, lasting, moved, offered};
use crate::ships::bars::{Bar, Part};
use crate::ships::tried::Tried;
use crate::tab::Host;
use crate::views::Shown as View;

/// What the last saved said, of which ship.
#[derive(Default)]
pub(super) struct Page {
    note: Option<(Craft, Result<(), String>)>,
}
impl Page {
    /// The ship flown in the World's view: its button, and what kept one from it.
    pub(super) fn flies(ui: &mut Ui, host: &mut Host<'_>, of: Craft, outside: bool) {
        let boards = host.views.ship_tried.boarding();
        buttons(ui, |ui| {
            if offered(
                ui,
                if boards {
                    "Getting in\u{2026}"
                } else if outside {
                    "See it as you fly"
                } else {
                    "Fly it"
                },
                !boards,
            )
            .clicked()
            {
                host.views.shown = View::World;
                host.views.ship_tried.boards(of, outside);
            }
            look::help(
                ui,
                "Puts you in its pilot's seat in the World's view, its power up. What you move here changes how it flies there at once, as the bar is let go of. Click in that view to have its keys.",
            );
        });
        if let Some(why) = &host.views.ship_tried.went {
            fact(ui, "Not in it", why, look::AMBER);
        }
    }
    /// The bars of a page; then what is done of the ship's figures, both pages' together.
    pub(super) fn ui(&mut self, ui: &mut Ui, s: &mut Tried, of: Craft, (parts, root): (&[Part], &std::path::Path)) {
        for (part, bars) in parts {
            look::heading(ui, part);
            for bar in *bars {
                self.bar(ui, s, of, (part, bar));
            }
        }
        s.held = ui.input(|i| i.pointer.any_down());
        self.saved(ui, s, of, root);
    }
    fn bar(&mut self, ui: &mut Ui, s: &mut Tried, of: Craft, (part, bar): (&str, &Bar)) {
        let f = bar.figure();
        let [now, saved, own] = [s.of(of), s.saved_of(of), of.numbers()].map(|n| f.get(*n));
        let other = now != saved;
        let back = if other { "\nClick: back to what is saved" } else { "" };
        let note = format!("{}\nsaved {}, its own {}{back}", bar.does, bar.words(saved), bar.words(own));
        let colour = if other { look::AMBER } else { look::TEXT };
        let to = match lasting(ui, &format!("{part} {}", bar.name), |ui| moved(ui, bar.name, (&bar.words(now), &note, colour), bar.share(now), other)) {
            Some(Moves::To(share)) => bar.at(share, own),
            Some(Moves::Back) => saved,
            None => return,
        };
        s.set(of, f, to);
        self.note = None;
    }
    fn saved(&mut self, ui: &mut Ui, s: &mut Tried, of: Craft, root: &std::path::Path) {
        let (now, saved, own) = (*s.of(of), s.saved_of(of), of.numbers());
        let wrong = now.wrong();
        look::heading(ui, "For the game");
        buttons(ui, |ui| {
            if offered(ui, "Save it for the game", now != *saved && wrong.is_empty()).clicked() {
                self.note = Some((of, s.save(root, of)));
            }
            look::help(ui, "Its flight and how it is seen from outside, as the bars have them, written for the game: it flies so there once the game is built again.");
        });
        buttons(ui, |ui| {
            for (name, to) in [("Back to saved", saved), ("Back to its own", own)] {
                if offered(ui, name, now != *to).clicked() {
                    s.set_all(of, to);
                    self.note = None;
                }
            }
        });
        for what in wrong {
            fact(ui, "Not flown so", what, look::AMBER);
        }
        for r in &s.refused {
            fact(ui, "Left out", r, look::AMBER);
        }
        if let Some((_, went)) = self.note.as_ref().filter(|n| n.0 == of) {
            match went {
                Ok(()) => fact(ui, "Saved", "in the game once it is built again", look::GREEN),
                Err(e) => fact(ui, "Not saved", e, look::AMBER),
            }
        }
    }
}
