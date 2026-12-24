//! The tab's "Today's against another": whose proposition, which, at one loudness or each at its own; the one let out; the one chosen for the game.
use egui::Ui;
use ui::look;

use super::help;
use crate::families::rows::{buttons, fact, pick, ticks, words};
use crate::sounds::Sounds as Heard;
use crate::sounds::file::brought;
use crate::sounds::look::LAYERS;
use crate::sounds::proposed::folder;

/// `note`: what the last saved said.
pub(super) fn beside(ui: &mut Ui, s: &mut Heard, root: &std::path::Path, note: &mut Option<(bool, String)>) {
    look::heading(ui, "Today's against another");
    let layers: Vec<String> = LAYERS.iter().map(|o| words(&format!("{o:?}"))).collect();
    let at = LAYERS.iter().position(|o| *o == s.look.family).unwrap_or(0);
    if let Some(k) = pick(ui, ("sounds family", "Whose"), &layers, at, help("Whose")) {
        (s.look.family, s.look.proposed, *note) = (LAYERS[k], None, None);
    }
    let letters: Vec<char> = s.ways.proposed.iter().map(|p| p.letter).collect();
    let mut names = vec![if letters.is_empty() { "None yet".to_string() } else { "None".into() }];
    names.extend(s.ways.proposed.iter().map(|p| match &p.read {
        Some(r) => format!("{}: {}", p.letter, r.about),
        None => p.letter.to_string(),
    }));
    let at = letters.iter().position(|c| Some(*c) == s.look.proposed).map_or(0, |k| k + 1);
    if let Some(k) = pick(ui, ("sounds proposition", "Proposition"), &names, at, help("Proposition")) {
        (s.look.proposed, *note) = (k.checked_sub(1).map(|k| letters[k]), None);
        s.look.other = s.look.proposed.is_some() || !s.ways.tried.is_empty();
    }
    if s.look.proposed.is_none() && s.ways.tried.is_empty() {
        return;
    }
    let name = s.look.proposed.map_or("What is tried".to_string(), String::from);
    buttons(ui, |ui| {
        if look::button(ui, "Today's", true, !s.look.other).clicked() {
            s.look.other = false;
        }
        if look::button(ui, &name, true, s.look.other).clicked() {
            s.look.other = true;
        }
    });
    let Some(c) = s.look.proposed else { return };
    ticks(ui, "Loudness", &mut [("Brought to one", Some(&mut s.look.matched))], help("Loudness"));
    if s.look.matched {
        let (said, ink) = match s.ways.matched(&s.look) {
            Some(m) => (brought(&c.to_string(), m), look::TEXT),
            None => ("being measured".into(), look::SECOND),
        };
        fact(ui, "Measured", &said, ink);
    }
    let Some(p) = s.ways.proposed.iter().find(|p| p.letter == c) else { return };
    if let Some(wrong) = &p.wrong {
        fact(ui, "Wrong in it", wrong, look::AMBER);
    }
    let read = p.read.clone();
    let mut chosen = false;
    buttons(ui, |ui| {
        let there = read.as_ref().is_some_and(|r| r.recorded.is_empty());
        chosen = look::button(ui, &format!("{c} for the game"), there, false).on_hover_text(help("For the game")).clicked();
    });
    if let Some(r) = read.filter(|_| chosen) {
        let mut own = s.ways.game;
        r.over(&mut own, &sound::clips::Clips::default(), "");
        let went: Result<Vec<_>, String> = r.laid.iter().map(|(family, thing, _)| crate::saved::write_heard(root, &own, family, thing)).collect();
        *note = Some(match went {
            Ok(all) => (true, format!("{c} of the {}, {} files; heard in the game once it is built again", folder(s.look.family), all.len())),
            Err(e) => (false, e),
        });
        s.ways.saved(root);
    }
    if let Some((well, said)) = note {
        fact(ui, if *well { "Saved" } else { "Not saved" }, said, if *well { look::GREEN } else { look::AMBER });
    }
}

/// One sound's row written for the game as it is tried.
pub(super) fn saved(s: &mut Heard, root: &std::path::Path, k: usize) -> Result<String, String> {
    let mut own = s.ways.game;
    if let Some((_, f)) = s.ways.tried.iter().find(|t| t.0 == k) {
        own.rows[k] = *f;
    }
    crate::saved::write_heard(root, &own, sound::own::SOUNDS, sound::table::TABLE[k].name)?;
    s.ways.tried.retain(|t| t.0 != k);
    s.ways.saved(root);
    Ok("heard in the game once it is built again".into())
}
