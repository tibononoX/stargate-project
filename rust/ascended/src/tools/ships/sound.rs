//! Its Sound page: what one hears of it, from inside or from outside; its bars, by what each changes in the ear; saved for the game.
use egui::Ui;
use sim::craft::Craft;
use sound::craft::tried::State;
use sound::craft::voice::CONTROLS;
use ui::look;

use crate::families::rows::{buttons, fact, lasting, number, offered, pick};
use crate::ships::heard::{Heard, PARTS, Plays, does, told, voiced};

/// Doing what it is heard, from where; what the last saved said, of which ship.
#[derive(Default)]
pub(super) struct Page {
    state: usize,
    outside: bool,
    note: Option<(Craft, Result<(), String>)>,
}

impl Page {
    pub(super) fn ui(&mut self, ui: &mut Ui, s: &mut Heard, of: Craft, root: &std::path::Path) {
        s.begins(root);
        look::heading(ui, "To hear it");
        buttons(ui, |ui| {
            for (name, outside) in [("From inside", false), ("From outside", true)] {
                if look::button(ui, name, true, self.outside == outside).clicked() {
                    self.outside = outside;
                }
            }
        });
        // (Flying by, and faster than sound, it is heard by nobody aboard; a screen's keys by nobody outside.)
        let states: Vec<State> = State::ALL.into_iter().filter(|s| if self.outside { s.from_outside(voiced(of)) } else { s.from_within() }).collect();
        self.state = self.state.min(states.len() - 1);
        let names: Vec<String> = states.iter().map(|s| s.called(voiced(of)).to_string()).collect();
        if let Some(k) = pick(ui, ("ships state", "Doing"), &names, self.state, "What the ship does while you listen.") {
            self.state = k;
        }
        let on = s.plays.is_some();
        let mut turned = false;
        buttons(ui, |ui| turned = look::button(ui, if on { "Silence it" } else { "Hear it" }, on, false).clicked());
        if on && s.aloud().is_some_and(|a| !a.played()) {
            fact(ui, "Played", "by no device", look::AMBER);
        }
        s.plays = (on != turned).then_some(Plays { ship: voiced(of), state: states[self.state], aboard: !self.outside });
        self.bars(ui, s, of);
        self.saved(ui, s, of, root);
    }
    fn bars(&mut self, ui: &mut Ui, s: &mut Heard, of: Craft) {
        let ship = voiced(of);
        let [now, saved, code] = [s.own.ship(ship), s.saved.ship(ship), ship.voice()].map(|v| v.values().map(f64::from));
        for (part, keys) in PARTS {
            if part == if self.outside { "From inside" } else { "From outside" } {
                continue;
            }
            look::heading(ui, part);
            for k in keys.iter().filter_map(|key| CONTROLS.iter().position(|c| c.key == *key)).filter(|k| ship.has(*k)) {
                let c = &CONTROLS[k];
                let [low, high] = c.ends;
                let colour = if (now[k] - saved[k]).abs() > 1e-4 { look::AMBER } else { look::TEXT };
                let note = format!("{}\nsaved {}, its own {}", does(k), told(k, saved[k]), told(k, code[k]));
                if let Some(to) = lasting(ui, ship.called(k), |ui| number(ui, ship.called(k), (&told(k, now[k]), &note, colour), (now[k] - low) / (high - low))) {
                    let to = low + ((to * (high - low)) / c.step).round() * c.step;
                    s.set(ship, k, to as f32);
                    self.note = None;
                }
            }
        }
        s.held = ui.input(|i| i.pointer.any_down());
    }
    fn saved(&mut self, ui: &mut Ui, s: &mut Heard, of: Craft, root: &std::path::Path) {
        let ship = voiced(of);
        let (now, saved, code) = (s.own.ship(ship), s.saved.ship(ship), ship.voice());
        look::heading(ui, "For the game");
        buttons(ui, |ui| {
            if offered(ui, "Save it for the game", now != saved).clicked() {
                self.note = Some((of, s.save(root, ship)));
            }
            look::help(ui, "Its sound as its bars have it, written for the game: heard there once the game is built again.");
        });
        buttons(ui, |ui| {
            for (name, to) in [("Back to saved", saved), ("Back to its own", code)] {
                if offered(ui, name, now != to).clicked() {
                    s.set_all(ship, to);
                    self.note = None;
                }
            }
        });
        for r in &s.refused {
            fact(ui, "Left out", r, look::AMBER);
        }
        if let Some((_, went)) = self.note.as_ref().filter(|n| n.0 == of) {
            match went {
                Ok(()) => fact(ui, "Saved", "heard in the game once it is built again", look::GREEN),
                Err(e) => fact(ui, "Not saved", e, look::AMBER),
            }
        }
    }
}
