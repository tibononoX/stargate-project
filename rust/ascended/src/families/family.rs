//! A family's tab, the frame every family shares (docs/ascended-editor-plan/03-tabs.md §3, phase A5): its things in a dropdown, each with what the
//! world makes of it; the thing's rows as bars, a changed one amber, "Back to saved" and "Back to its own"; its Saved, a thing at a time (§4,
//! `crate::saved`). The family gives its name, its "?", what the world makes of its things, its facts and how they reach the view. The Nature
//! Viewer stays a viewer apart (W12: nothing saved from it).
use std::time::{Duration, Instant};

use ui::help::Page;
use ui::look;
use world::saved::{FAMILIES, Row, Saved};

use crate::families::rows::{buttons, fact, number, pick};
use crate::tab::{Group, Host, Tab};

/// A change is told to the family once it has rested so long.
const REST: Duration = Duration::from_millis(180);

/// What a family gives the frame.
pub trait Family: Sized {
    /// Its tab's title.
    const NAME: &'static str;
    /// Its things' family, as `world::saved::FAMILIES` names it (its folder under `rust/saved/`).
    const FAMILY: &'static str;
    const HELP: Page;
    /// Its things' rows, each number of them in order (`world::saved::rows_of` of its family).
    const ROWS: &'static [Row];
    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Self;
    /// Each frame its tab is seen: answers taken, the view told. `tried`: all its things as tried, once they changed and rested (and at first);
    /// `thing`: the one chosen.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&Saved>, thing: usize);
    /// What the world makes of a thing, after its name in the list ("2 kinds here"); none, nothing.
    fn here(&self, thing: usize) -> Option<String>;
    /// Its facts and its view's choices, over the thing's rows.
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, thing: usize);
    fn kept(&self) -> serde_json::Value;
}

/// A family's tab: its things as saved (read from `rust/saved/`), as tried, the one chosen.
pub struct Of<F: Family> {
    family: F,
    thing: usize,
    saved: Saved,
    tried: Saved,
    changed: Option<Instant>,
    /// What its last Saved did, or what of `rust/saved/` could not be read; its colour.
    said: Option<(String, egui::Color32)>,
    open: bool,
}

/// A family's things by name.
pub fn things_of(family: &str) -> &'static [&'static str] {
    FAMILIES.iter().find(|f| f.0 == family).map_or(&[], |f| f.1)
}

impl<F: Family> Of<F> {
    fn things() -> &'static [&'static str] {
        things_of(F::FAMILY)
    }
    /// The thing's numbers by row: as tried, as saved, the code's.
    fn numbers(&self, thing: usize) -> [Vec<Vec<f64>>; 3] {
        let name = Of::<F>::things().get(thing).copied().unwrap_or_default();
        let of = |s: &Saved| s.of(F::FAMILY, name).map(|v| v.into_iter().map(|(_, n)| n).collect()).unwrap_or_default();
        [of(&self.tried), of(&self.saved), of(&world::saved::CODE)]
    }
    /// Things tried and not saved.
    fn unsaved_count(&self) -> usize {
        (0..Of::<F>::things().len()).filter(|k| self.numbers(*k)[0] != self.numbers(*k)[1]).count()
    }
    /// The thing's numbers laid in `to` from `from` (all of them: back to saved, or to its own).
    fn back(&mut self, thing: usize, from: usize) {
        let name = Of::<F>::things()[thing];
        let numbers = self.numbers(thing)[from].clone();
        let laid: Vec<(String, Vec<f64>)> = F::ROWS.iter().zip(numbers).map(|(r, v)| (r.key.to_string(), v)).collect();
        self.tried.lay(F::FAMILY, name, &laid);
        self.changed = Some(Instant::now());
    }
}

/// A bar of a row moved to `share` of its ends: the thing's number (`end` 0 or 1 of a range, else 0) on its row's step, a range's other end
/// pushed along to stay the right way up. The numbers as they are then.
pub fn moved(row: &Row, numbers: &[f64], end: usize, share: f64) -> Vec<f64> {
    let mut v = numbers.to_vec();
    let to = row.snapped(row.ends[0] + share.clamp(0.0, 1.0) * (row.ends[1] - row.ends[0]));
    if let Some(x) = v.get_mut(end) {
        *x = to;
    }
    if row.range && v.len() == 2 {
        if end == 0 {
            v[1] = v[1].max(to);
        } else {
            v[0] = v[0].min(to);
        }
    }
    v
}

impl<F: Family> Tab for Of<F> {
    const NAME: &'static str = F::NAME;
    const GROUP: Group = Group::Families;
    const HELP: Page = F::HELP;
    const ROWS: &'static [Row] = F::ROWS;

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Of<F> {
        let (saved, refused) = crate::saved::on_disk(host.root);
        let mut tried = saved.clone();
        // (What was tried and not saved when it was last shut, tried again.)
        for (name, numbers) in kept.and_then(|v| v.get("tried")?.as_object()).into_iter().flatten() {
            let laid: Vec<(String, Vec<f64>)> =
                numbers.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_array()?.iter().filter_map(serde_json::Value::as_f64).collect()))).collect();
            tried.lay(F::FAMILY, name, &laid);
        }
        let named = kept.and_then(|v| v.get("thing")?.as_str());
        let thing = Of::<F>::things().iter().position(|t| Some(*t) == named).unwrap_or(0);
        let said = (!refused.is_empty()).then(|| (format!("Left out of rust/saved/:\n{}", refused.join("\n")), look::AMBER));
        let family = F::opened(host, kept.and_then(|v| v.get("family")));
        let open = kept.and_then(|v| v.get("open")?.as_bool()).unwrap_or(true);
        Of { family, thing, saved, tried, changed: Some(Instant::now() - REST), said, open }
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let rested = self.changed.filter(|t| t.elapsed() >= REST).map(|_| ());
        if rested.is_some() {
            self.changed = None;
        }
        self.family.beat(host, rested.map(|_| &self.tried), self.thing);
        if self.changed.is_some() {
            ui.ctx().request_repaint_after(REST);
        }
        let things = Of::<F>::things();
        let names: Vec<String> = (0..things.len())
            .map(|k| {
                let here = self.family.here(k).map_or(String::new(), |h| format!(" · {h}"));
                let tried = if self.numbers(k)[0] != self.numbers(k)[1] { " · tried" } else { "" };
                format!("{}{here}{tried}", things[k])
            })
            .collect();
        look::heading(ui, F::NAME);
        if let Some(k) = pick(ui, ("family thing", "Thing"), &names, self.thing, F::HELP.part("Thing")) {
            self.thing = k;
        }
        self.family.ui(ui, host, self.thing);
        self.rows(ui, host);
    }

    fn kept(&self) -> Option<serde_json::Value> {
        let rows = F::ROWS;
        let tried: serde_json::Map<String, serde_json::Value> = (0..Of::<F>::things().len())
            .filter(|k| self.numbers(*k)[0] != self.numbers(*k)[1])
            .map(|k| {
                let numbers = rows.iter().zip(&self.numbers(k)[0]).map(|(r, v)| (r.key.to_string(), serde_json::json!(v))).collect();
                (Of::<F>::things()[k].to_string(), serde_json::Value::Object(numbers))
            })
            .collect();
        Some(serde_json::json!({ "thing": Of::<F>::things().get(self.thing), "open": self.open, "tried": tried, "family": self.family.kept() }))
    }

    fn unsaved(&self) -> usize {
        self.unsaved_count()
    }
}

impl<F: Family> Of<F> {
    /// The thing's rows as bars, its buttons: back to saved, back to its own, Saved.
    fn rows(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        if !look::section(ui, "Its numbers", &mut self.open) {
            return;
        }
        let [tried, saved, code] = self.numbers(self.thing);
        let (mut to_saved, mut to_own, mut save) = (false, false, false);
        buttons(ui, |ui| {
            look::help(ui, F::HELP.part("Its numbers"));
            to_saved = ui.add_enabled_ui(tried != saved, |ui| look::button(ui, "Back to saved", true, false)).inner.clicked();
            to_own = ui.add_enabled_ui(tried != code, |ui| look::button(ui, "Back to its own", true, false)).inner.clicked();
            save = ui.add_enabled_ui(tried != saved, |ui| look::button(ui, "Saved", false, false)).inner.clicked();
        });
        if to_saved || to_own {
            self.back(self.thing, if to_saved { 1 } else { 2 });
        }
        if save {
            self.save(host);
        }
        if let Some((s, colour)) = &self.said {
            fact(ui, "Saved", s, *colour);
        }
        let name = Of::<F>::things()[self.thing];
        for (r, row) in F::ROWS.iter().enumerate() {
            let (Some(t), Some(s), Some(c)) = (tried.get(r), saved.get(r), code.get(r)) else { continue };
            for end in 0..t.len() {
                let label = match (row.range, end) {
                    (false, _) => row.name.to_string(),
                    (true, 0) => format!("{}, least", row.name),
                    (true, _) => format!("{}, most", row.name),
                };
                let colour = if (t[end] - s[end]).abs() > 1e-9 { look::AMBER } else { look::TEXT };
                let figure = format!("{} {}", trimmed(t[end]), row.unit);
                let note = format!("{}\nsaved {}, its own {}", row.help, trimmed(s[end]), trimmed(c[end]));
                let share = (t[end] - row.ends[0]) / (row.ends[1] - row.ends[0]).max(1e-9);
                if let Some(to) = number(ui, &label, (figure.trim_end(), &note, colour), share) {
                    let v = moved(row, t, end, to);
                    self.tried.lay(F::FAMILY, name, &[(row.key.to_string(), v)]);
                    self.changed = Some(Instant::now());
                }
            }
        }
    }
    /// The thing written to `rust/saved/`, what is saved now with it; the World view's world given it at once, as a running copy reads it.
    fn save(&mut self, host: &mut Host<'_>) {
        let name = Of::<F>::things()[self.thing];
        self.said = Some(match crate::saved::write(host.root, F::FAMILY, name, &self.tried) {
            Ok(to) => {
                let numbers = self.numbers(self.thing)[0].clone();
                let laid: Vec<(String, Vec<f64>)> = F::ROWS.iter().zip(numbers).map(|(r, v)| (r.key.to_string(), v)).collect();
                self.saved.lay(F::FAMILY, name, &laid);
                host.views.world.flown.saved_anew(std::sync::Arc::new(self.saved.clone()), host.pool);
                let file = to.strip_prefix(host.root).unwrap_or(&to).display().to_string().replace('\\', "/");
                (format!("{name}: rust/{file}, the game's at its next build"), look::GREEN)
            }
            Err(e) => (format!("{name}: not saved, {e}"), look::AMBER),
        });
    }
}

/// A figure as short as it is exact: 0.25, 1.3, 2.
fn trimmed(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
