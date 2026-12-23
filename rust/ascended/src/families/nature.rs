//! The Nature Viewer (docs/ascended-editor-plan/01-the-tree-viewer.md, 03-tabs.md §3): one tab for all that grows, a page for each family (the
//! owner, 2026-12-22, on its pages and the families' tabs there were beside it: "What's the difference between the pages and the tab for
//! vegetation? Aren't they redundant?", then "Yes, one place"). A page shows what the world has in the viewer's own view, and under it the
//! numbers of the form chosen with their Saved (`recipes`); the trees' only shows (W12: "the tree viewer should only be a viewer").
use serde_json::{Map, Value, json};
use ui::help;
use world::saved::rows_of;

use crate::families::bamboo::Bamboo;
use crate::families::bushes::Bushes;
use crate::families::cacti::Cacti;
use crate::families::climbers::Climbing;
use crate::families::grass::Grasses;
use crate::families::herbs::SmallPlants;
use crate::families::mushrooms::Mushrooms;
use crate::families::nature_help::HELP;
use crate::families::recipes::Recipes;
use crate::families::rows::{buttons, pick};
use crate::families::small::Small;
use crate::families::stones::Stones;
use crate::families::trees::Trees;
use crate::tab::{Group, Host, Tab};

/// A family's page.
pub trait Page: Sized {
    /// The first time it is shown, from what it kept.
    fn opened(host: &Host<'_>, kept: Option<&Value>) -> Self;
    fn kept(&self) -> Value;
    /// Come back to from another page: what it stood is stood again, the eye with it.
    fn come(&mut self, host: &mut Host<'_>);
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, recipes: &mut Recipes);
}

/// The pages but the trees', a line each: which one, its name, where it is kept (its key in the state file), what it is.
macro_rules! pages {
    ($($side:ident $name:literal $at:ident $of:ty;)+) => {
        /// The pages, one a family.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Side {
            Trees,
            $($side,)+
        }
        impl Side {
            pub const ALL: &[Side] = &[Side::Trees, $(Side::$side),+];
            pub fn name(self) -> &'static str {
                match self {
                    Side::Trees => "Trees",
                    $(Side::$side => $name,)+
                }
            }
        }
        /// Each made the first time it is shown, from what it kept.
        struct Pages {
            $($at: Result<$of, Option<Value>>,)+
        }
        impl Pages {
            fn opened(kept: Option<&Value>) -> Pages {
                Pages { $($at: Err(kept.and_then(|v| v.get(stringify!($at))).cloned()),)+ }
            }
            fn kept(&self, all: &mut Map<String, Value>) {
                $(all.insert(stringify!($at).into(), self.$at.as_ref().map_or_else(|k| json!(k), Page::kept));)+
            }
            /// Turned to: one not shown yet frames its own once it is made.
            fn come(&mut self, side: Side, host: &mut Host<'_>) {
                match side {
                    Side::Trees => {}
                    $(Side::$side => if let Ok(p) = &mut self.$at { p.come(host) },)+
                }
            }
            fn ui(&mut self, side: Side, ui: &mut egui::Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
                match side {
                    Side::Trees => {}
                    $(Side::$side => {
                        if let Err(kept) = &self.$at {
                            self.$at = Ok(Page::opened(host, kept.as_ref()));
                        }
                        if let Ok(p) = &mut self.$at {
                            p.ui(ui, host, recipes);
                        }
                    })+
                }
            }
        }
    };
}
pages! {
    Grass "Grass" grass Grasses;
    Cacti "Cacti" cacti Cacti;
    Bamboo "Bamboo" bamboo Bamboo;
    Bushes "Bushes" bushes Small<Bushes>;
    Herbs "Small plants" herbs Small<SmallPlants>;
    Mushrooms "Mushrooms" mushrooms Small<Mushrooms>;
    Climbers "Climbers" climbers Climbing;
    Stones "Stones" stones Small<Stones>;
}

/// The families by name, in `world::saved::FAMILIES`' order.
const ROWS: [(&str, &str); 9] = [
    ("Grass", "grass"),
    ("Column cacti", "column-cacti"),
    ("Low cacti", "low-cacti"),
    ("Bamboo", "bamboo"),
    ("Mushrooms", "mushrooms"),
    ("Small plants", "small-plants"),
    ("Stones", "stones"),
    ("Climbers", "climbers"),
    ("Bushes", "bushes"),
];
/// Those that had a tab of their own till 2026-12-22: what was tried in them is the recipes' now.
const TABS: [(&str, &str); 3] = [ROWS[0], ROWS[1], ROWS[2]];

pub struct Nature {
    page: Side,
    trees: Trees,
    pages: Pages,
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
    const HELP: help::Page = HELP;

    fn rows() -> Vec<(&'static str, &'static [world::saved::Row])> {
        ROWS.iter().map(|(name, family)| (*name, rows_of(family))).collect()
    }

    fn opened(host: &mut Host<'_>, kept: Option<&Value>) -> Nature {
        host.views.want_trees();
        let of = |k: &str| kept.and_then(|v| v.get(k));
        let page = of("page").and_then(Value::as_str);
        Nature {
            page: Side::ALL.iter().copied().find(|p| page == Some(p.name())).unwrap_or(Side::Trees),
            trees: Trees::opened(host, kept),
            pages: Pages::opened(kept),
            recipes: Recipes::opened(host.root, of("recipes")),
        }
    }

    fn kept(&self) -> Option<Value> {
        let mut kept = self.trees.kept();
        if let Some(k) = kept.as_object_mut() {
            k.insert("page".into(), json!(self.page.name()));
            self.pages.kept(k);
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
        if self.page == Side::Trees {
            self.trees.ui(ui, host);
        } else {
            self.pages.ui(self.page, ui, host, &mut self.recipes);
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
        if to == Side::Trees {
            self.trees.moved();
        } else {
            self.pages.come(to, host);
        }
    }
}
