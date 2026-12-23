//! The numbers behind what grows, under the Nature Viewer's pages (docs/ascended-editor-plan/03-tabs.md §3; the owner, 2026-12-22, on the pages
//! and the families' tabs: "Aren't they redundant?", then "Yes, one place"): each family's things (a form of grass, a rock) as saved and as
//! tried, the rows of the one a page shows as bars, a changed one amber, "Back to saved", "Back to its own" and its Saved, a thing at a time (§4,
//! `crate::saved`). One for every page, so that what was tried on one is still there on the next. The trees have none (W12).
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use ui::help::Page;
use ui::look;
use world::numbers::family_rows::moot;
use world::saved::{CODE, FAMILIES, Row, Saved, rows_of};

use crate::families::rows::{buttons, fact, number};
use crate::tab::Host;

/// A change is told to the pages once it has rested so long.
const REST: Duration = Duration::from_millis(180);

/// Every family's things as saved (read from `rust/saved/`) and as tried.
pub struct Recipes {
    saved: Saved,
    tried: Saved,
    changed: Option<Instant>,
    /// What its last Saved did, of which thing, or what of `rust/saved/` could not be read; its colour.
    said: Option<(Option<Thing>, String, egui::Color32)>,
    open: bool,
}
/// A thing: its family as `world::saved::FAMILIES` names it, its place among its things.
pub type Thing = (&'static str, usize);

/// A family's things by name.
pub fn things_of(family: &str) -> &'static [&'static str] {
    FAMILIES.iter().find(|f| f.0 == family).map_or(&[], |f| f.1)
}
fn name_of((family, k): Thing) -> &'static str {
    things_of(family).get(k).copied().unwrap_or_default()
}
/// A thing's numbers, a row each, in `s`.
fn numbers_in(s: &Saved, thing: Thing) -> Vec<Vec<f64>> {
    s.of(thing.0, name_of(thing)).map(|v| v.into_iter().map(|(_, n)| n).collect()).unwrap_or_default()
}
/// A thing's numbers laid in `to` as `from` has them.
fn laid(to: &mut Saved, thing: Thing, from: &Saved) {
    let numbers: Vec<(String, Vec<f64>)> = rows_of(thing.0).iter().zip(numbers_in(from, thing)).map(|(r, v)| (r.key.to_string(), v)).collect();
    to.lay(thing.0, name_of(thing), &numbers);
}

impl Recipes {
    /// As saved on disk, and what was tried and not saved when the editor was last shut, tried again.
    pub fn opened(root: &std::path::Path, kept: Option<&Value>) -> Recipes {
        let (saved, refused) = crate::saved::on_disk(root);
        let mut tried = saved.clone();
        for (family, things) in kept.and_then(|v| v.get("tried")?.as_object()).into_iter().flatten() {
            for (name, numbers) in things.as_object().into_iter().flatten() {
                let figures = |v: &Value| Some(v.as_array()?.iter().filter_map(Value::as_f64).collect());
                let laid: Vec<(String, Vec<f64>)> = numbers.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), figures(v)?))).collect();
                tried.lay(family, name, &laid);
            }
        }
        let said = (!refused.is_empty()).then(|| (None, format!("Left out of rust/saved/:\n{}", refused.join("\n")), look::AMBER));
        Recipes { saved, tried, changed: None, said, open: kept.and_then(|v| v.get("open")?.as_bool()).unwrap_or(true) }
    }
    /// What is tried and not saved, by family and thing.
    pub fn kept(&self) -> Value {
        let mut tried = Map::new();
        for thing in self.unsaved_things() {
            let numbers: Map<String, Value> = rows_of(thing.0).iter().zip(numbers_in(&self.tried, thing)).map(|(r, v)| (r.key.to_string(), json!(v))).collect();
            if let Some(of) = tried.entry(thing.0).or_insert_with(|| json!({})).as_object_mut() {
                of.insert(name_of(thing).to_string(), Value::Object(numbers));
            }
        }
        json!({ "tried": tried, "open": self.open })
    }
    fn unsaved_things(&self) -> impl Iterator<Item = Thing> + '_ {
        FAMILIES.iter().flat_map(|(family, things)| (0..things.len()).map(move |k| (*family, k))).filter(|t| self.is_tried(*t))
    }
    pub fn unsaved(&self) -> usize {
        self.unsaved_things().count()
    }
    pub fn is_tried(&self, thing: Thing) -> bool {
        numbers_in(&self.tried, thing) != numbers_in(&self.saved, thing)
    }
    /// Every thing as tried, for a page to make its plants from; none while a bar is still moving.
    pub fn rested(&self) -> Option<&Saved> {
        self.changed.is_none_or(|t| t.elapsed() >= REST).then_some(&self.tried)
    }
    /// A number of a thing tried.
    pub fn tried(&mut self, thing: Thing, row: &Row, v: Vec<f64>) {
        self.tried.lay(thing.0, name_of(thing), &[(row.key.to_string(), v)]);
        self.changed = Some(Instant::now());
    }

    /// Under a page: its thing's rows as bars, its buttons: back to saved, back to its own, Saved.
    pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, thing: Thing, help: &Page) {
        if self.rested().is_none() {
            ui.ctx().request_repaint_after(REST);
        }
        if !look::section(ui, "The form's numbers", &mut self.open) {
            return;
        }
        fact(ui, "Of", &format!("{}, on every world", name_of(thing)), look::TEXT);
        let [tried, saved, code] = [&self.tried, &self.saved, &CODE].map(|s| numbers_in(s, thing));
        let (mut to_saved, mut to_own, mut save) = (false, false, false);
        // (Its Saved on a line of its own: the three together are wider than a narrow column, and stretched the rows under them past its edge.)
        buttons(ui, |ui| {
            save = ui.add_enabled_ui(tried != saved, |ui| look::button(ui, "Saved", false, false)).inner.clicked();
            look::help(ui, help.part("The form's numbers"));
        });
        buttons(ui, |ui| {
            to_saved = ui.add_enabled_ui(tried != saved, |ui| look::button(ui, "Back to saved", true, false)).inner.clicked();
            to_own = ui.add_enabled_ui(tried != code, |ui| look::button(ui, "Back to its own", true, false)).inner.clicked();
        });
        if to_saved || to_own {
            let from = if to_saved { self.saved.clone() } else { CODE.clone() };
            laid(&mut self.tried, thing, &from);
            self.changed = Some(Instant::now());
        }
        if save {
            self.save(host, thing);
        }
        if let Some((_, s, colour)) = self.said.as_ref().filter(|s| s.0.is_none_or(|t| t == thing)) {
            fact(ui, "Saved", s, *colour);
        }
        for (r, row) in rows_of(thing.0).iter().enumerate() {
            // (What the form has no part for is left out: a fern's flowers, a beard's stem.)
            let (Some(t), Some(s), Some(c), false) = (tried.get(r), saved.get(r), code.get(r), moot(thing.0, thing.1, row.key)) else { continue };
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
                    self.tried(thing, row, moved(row, t, end, to));
                }
            }
        }
    }
    /// The thing written to `rust/saved/`, what is saved now with it; the World view's world given it at once, as a running copy reads it.
    fn save(&mut self, host: &mut Host<'_>, thing: Thing) {
        let name = name_of(thing);
        let (said, colour) = match crate::saved::write(host.root, thing.0, name, &self.tried) {
            Ok(to) => {
                laid(&mut self.saved, thing, &self.tried);
                host.views.world.flown.saved_anew(std::sync::Arc::new(self.saved.clone()), host.pool);
                let file = to.strip_prefix(host.root).unwrap_or(&to).display().to_string().replace('\\', "/");
                (format!("{name}: rust/{file}, the game's at its next build"), look::GREEN)
            }
            Err(e) => (format!("{name}: not saved, {e}"), look::AMBER),
        };
        self.said = Some((Some(thing), said, colour));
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

/// A figure as short as it is exact: 0.25, 1.3, 2.
fn trimmed(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
