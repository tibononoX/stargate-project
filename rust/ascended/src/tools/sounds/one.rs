//! The tab's "One sound": a row of the game's table, its figures by their bars (the other way is heard by them), its level against how far it is, saved for
//! the game; and how often one of the place's voices calls, by the hour and the season.
use egui::Ui;
use sound::own::{FIGURES, Figures, figures_of, wide};
use sound::table::{Src, TABLE};
use ui::look;

use super::{between, help, ways};
use crate::families::rows::{buttons, fact, pick, words};
use crate::sounds::Sounds as Heard;
use crate::sounds::curves::{callers, falls};
use crate::sounds::map::said;

/// Which row, which voice; what the last saved said, of which row.
pub(super) struct One {
    row: usize,
    voice: usize,
    note: Option<(usize, bool, String)>,
}
impl Default for One {
    /// On the leaves: whose propositions are heard to begin with.
    fn default() -> One {
        One { row: TABLE.iter().position(|r| r.name == "leaves").unwrap_or(0), voice: 0, note: None }
    }
}
/// A family's volume in the player's settings, by its row's.
fn volume(row: &sound::table::Row) -> usize {
    use sound::table::Family as F;
    match row.family {
        F::Gate => 0,
        F::Wind | F::Water | F::Life | F::Weather => 1,
        F::Jumper => 2,
        F::Steps => 3,
        F::Screens => 4,
    }
}
const VOLUMES: [&str; 5] = ["The gate", "What is round one", "The jumper", "Steps", "The screens"];
fn figure(v: f64, unit: &str) -> String {
    match unit {
        "dB" => format!("{v:.1} dB"),
        "m" => format!("{v:.1} m"),
        _ => format!("{:.0} %", 100.0 * v),
    }
}

impl One {
    pub(super) fn ui(&mut self, ui: &mut Ui, s: &mut Heard, root: &std::path::Path) {
        look::heading(ui, "One sound");
        let names: Vec<String> = TABLE.iter().map(|r| said(r.name)).collect();
        if let Some(k) = pick(ui, ("sounds row", "Which sound"), &names, self.row, help("Which sound")) {
            self.row = k;
        }
        let (k, row) = (self.row, &TABLE[self.row]);
        fact(ui, "From", if matches!(row.src, Src::Clip(_)) { "a recording" } else { "made as it plays" }, look::TEXT);
        let game = s.ways.game.rows[k];
        // (As tried, at once: the hearing has it at its next beat. Else over the proposition's, if it has this one.)
        let tried = s.ways.tried.iter().find(|t| t.0 == k).map(|t| t.1);
        let begun = tried.unwrap_or_else(|| s.hearing_other().map_or(game, |own| own.rows[k]));
        let mut f: Figures = begun;
        let mut moved = false;
        for (n, of) in FIGURES[..figures_of(row)].iter().enumerate() {
            let now = f64::from(f.values()[n]);
            let own = format!("the game's: {}", figure(game.values()[n].into(), of.unit));
            // (What is all round has no metre to be told at; the wind's and the leaves' level is the wind's to make: more of it or less.)
            let (name, ends) = match (wide(row), row.spl == 0.0) {
                (true, true) => ("Louder or softer", [-20.0, 20.0]),
                (true, false) => ("Its level", of.ends),
                _ => (of.name, of.ends),
            };
            if let Some(to) = between(ui, name, (&figure(now, of.unit), &own), (now, ends)) {
                f.set(n, of.snapped(to) as f32);
                moved = true;
            }
        }
        if moved && f != begun {
            s.ways.tried.retain(|t| t.0 != k);
            s.ways.tried.push((k, f));
            (s.look.other, self.note) = (true, None);
        }
        self.kept(ui, s, root);
        let v = volume(row);
        if let Some(to) = between(ui, VOLUMES[v], (&format!("{:.0} %", 100.0 * s.look.kinds[v]), "a player's own setting, all of it to begin with"), (s.look.kinds[v].into(), [0.0, 1.0])) {
            s.look.kinds[v] = (to * 100.0).round() as f32 / 100.0;
        }
        if !wide(row) && row.ways.air > 0.0 {
            look::heading(ui, "Its level by how far it is");
            falls(ui, (&game, &f), &s.air());
        }
        self.voices(ui, s);
    }
    /// Its figures tried: saved, or let go of.
    fn kept(&mut self, ui: &mut Ui, s: &mut Heard, root: &std::path::Path) {
        let k = self.row;
        let tried = s.ways.tried.iter().any(|t| t.0 == k);
        buttons(ui, |ui| {
            if look::button(ui, "Save it for the game", tried, false).on_hover_text(help("For the game")).clicked() {
                let went = ways::saved(s, root, k);
                self.note = Some((k, went.is_ok(), went.unwrap_or_else(|e| e)));
            }
            if look::button(ui, "Back to the game's", tried, false).clicked() {
                s.ways.tried.retain(|t| t.0 != k);
                s.look.other &= s.look.proposed.is_some() || !s.ways.tried.is_empty();
            }
        });
        if let Some((_, well, said)) = self.note.as_ref().filter(|n| n.0 == k) {
            fact(ui, if *well { "Saved" } else { "Not saved" }, said, if *well { look::GREEN } else { look::AMBER });
        }
    }
    /// How often one of the voices of the world heard calls.
    fn voices(&mut self, ui: &mut Ui, s: &Heard) {
        let Some((w, cover)) = s.lives() else { return };
        look::heading(ui, "When a voice calls");
        let all = callers(&w, cover);
        if all.is_empty() {
            fact(ui, "Voices", "nothing calls here", look::SECOND);
            return;
        }
        self.voice = self.voice.min(all.len() - 1);
        let names: Vec<String> = all.iter().map(|c| words(&c.name)).collect();
        if let Some(k) = pick(ui, ("sounds voice", "Voice"), &names, self.voice, help("Voice")) {
            self.voice = k;
        }
        let wind = s.figures.map_or(0.0, |f| f.wind);
        all[self.voice].drawn(ui, s.look.hour, (s.air().celsius, wind));
    }
}
