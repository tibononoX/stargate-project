//! The Nature Viewer (docs/ascended-editor-plan/01-the-tree-viewer.md, 03-tabs.md §3): one tab for all that grows, a page for each family (the
//! owner, 2026-12-22, on its pages and the families' tabs there were beside it: "What's the difference between the pages and the tab for
//! vegetation? Aren't they redundant?", then "Yes, one place"). A page shows what the world has in the viewer's own view, and under it the
//! numbers of the form chosen with their Saved (`recipes`); the trees' only shows (W12: "the tree viewer should only be a viewer").
use serde_json::{Map, Value, json};
use ui::help::Page;
use world::saved::rows_of;

use crate::families::cacti::Cacti;
use crate::families::grass::Grasses;
use crate::families::nature_help::HELP;
use crate::families::recipes::Recipes;
use crate::families::rows::{buttons, pick};
use crate::families::trees::Trees;
use crate::tab::{Group, Host, Tab};

/// The pages, one a family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Trees,
    Grass,
    Cacti,
}
impl Side {
    pub const ALL: [Side; 3] = [Side::Trees, Side::Grass, Side::Cacti];
    pub fn name(self) -> &'static str {
        match self {
            Side::Trees => "Trees",
            Side::Grass => "Grass",
            Side::Cacti => "Cacti",
        }
    }
}

/// The families' tabs there were till 2026-12-22, each its things' family: what was tried in them is the recipes' now.
const TABS: [(&str, &str); 3] = [("Grass", "grass"), ("Column cacti", "column-cacti"), ("Low cacti", "low-cacti")];

pub struct Nature {
    page: Side,
    trees: Trees,
    /// Its other pages, each made the first time it is shown, from what it kept.
    grass: Result<Grasses, Option<Value>>,
    cacti: Result<Cacti, Option<Value>>,
    recipes: Recipes,
}

/// What the families' tabs kept, taken into the Nature Viewer's (`tabs`, the state file's): what was tried in them and not saved.
pub fn taken_in(tabs: &mut Map<String, Value>) {
    for (tab, family) in TABS {
        let Some(tried) = tabs.remove(tab).and_then(|v| v.get("tried").cloned()).filter(|t| t.as_object().is_some_and(|t| !t.is_empty())) else { continue };
        let nature = tabs.entry(Nature::NAME).or_insert_with(|| json!({}));
        if nature.pointer("/recipes/tried").is_none_or(|t| !t.is_object())
            && let Some(n) = nature.as_object_mut()
        {
            n.insert("recipes".into(), json!({ "tried": {} }));
        }
        if let Some(all) = nature.pointer_mut("/recipes/tried").and_then(Value::as_object_mut) {
            all.entry(family).or_insert(tried);
        }
    }
}

impl Tab for Nature {
    const NAME: &'static str = "Nature Viewer";
    const WAS: &'static [&'static str] = &["Tree viewer", TABS[0].0, TABS[1].0, TABS[2].0];
    const GROUP: Group = Group::Families;
    const HELP: Page = HELP;

    fn rows() -> Vec<(&'static str, &'static [world::saved::Row])> {
        TABS.iter().map(|(name, family)| (*name, rows_of(family))).collect()
    }

    fn opened(host: &mut Host<'_>, kept: Option<&Value>) -> Nature {
        host.views.want_trees();
        let of = |k: &str| kept.and_then(|v| v.get(k)).cloned();
        let page = of("page");
        Nature {
            page: Side::ALL.into_iter().find(|p| page.as_ref().and_then(Value::as_str) == Some(p.name())).unwrap_or(Side::Trees),
            trees: Trees::opened(host, kept),
            grass: Err(of("grass")),
            cacti: Err(of("cacti")),
            recipes: Recipes::opened(host.root, of("recipes").as_ref()),
        }
    }

    fn kept(&self) -> Option<Value> {
        let mut kept = self.trees.kept();
        if let Some(k) = kept.as_object_mut() {
            k.insert("page".into(), json!(self.page.name()));
            k.insert("grass".into(), self.grass.as_ref().map_or_else(|k| json!(k), Grasses::kept));
            k.insert("cacti".into(), self.cacti.as_ref().map_or_else(|k| json!(k), Cacti::kept));
            k.insert("recipes".into(), self.recipes.kept());
        }
        Some(kept)
    }

    fn unsaved(&self) -> usize {
        self.recipes.unsaved()
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.trees.followed(host);
        let pages: Vec<String> = Side::ALL.iter().map(|p| p.name().to_string()).collect();
        let at = Side::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        if let Some(k) = pick(ui, ("nature page", "Page"), &pages, at, HELP.part("Page")) {
            self.turned(host, Side::ALL[k]);
        }
        if host.views.shown != crate::views::Shown::Nature {
            buttons(ui, |ui| {
                if ui::look::button(ui, "Show its view", true, false).clicked() {
                    host.views.want_trees();
                }
            });
        }
        match self.page {
            Side::Trees => self.trees.ui(ui, host),
            Side::Grass => {
                if let Err(kept) = &self.grass {
                    self.grass = Ok(Grasses::opened(host, kept.as_ref()));
                }
                if let Ok(g) = &mut self.grass {
                    g.ui(ui, host, &mut self.recipes);
                }
            }
            Side::Cacti => {
                if let Err(kept) = &self.cacti {
                    self.cacti = Ok(Cacti::opened(host, kept.as_ref()));
                }
                if let Ok(c) = &mut self.cacti {
                    c.ui(ui, host, &mut self.recipes);
                }
            }
        }
    }
}

impl Nature {
    /// Another page: what the last one stood in the view let go of, the new one's stood again, the eye with it.
    pub fn turned(&mut self, host: &mut Host<'_>, to: Side) {
        self.page = to;
        if let Some(view) = &mut host.views.trees {
            view.cleared();
        }
        match (to, &mut self.grass, &mut self.cacti) {
            (Side::Trees, ..) => self.trees.moved(),
            (Side::Grass, Ok(g), _) => g.come(host),
            (Side::Cacti, _, Ok(c)) => c.moved(),
            _ => {}
        }
    }
}
