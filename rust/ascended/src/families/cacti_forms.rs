//! The Column cacti and Low cacti families' tabs (docs/ascended-editor-plan/04-the-phases.md, A6; the plant maker's slice 2): the five column
//! forms and the four low ones, each a thing Saved by itself (`world::saved`, its rows `numbers::cacti_rows`); the world's cacti made again from
//! them as tried by the game's own maker (`trees_of_in`), the form chosen stood in the Nature Viewer's view as its Cacti page stands it (`Cacti`).
use ui::help::{Key, Page, Part, Verb};
use world::saved::Saved;

use crate::families::cacti::Cacti;
use crate::families::family::Family;
use crate::tab::Host;

const KEYS: &[Key] =
    &[Key { key: "Mouse", verb: Verb::Hold, does: "In its view: turn round" }, Key { key: "W A S D", verb: Verb::Press, does: "In its view: move over the ground" }];
const SHOWN: Part = Part {
    name: "Cacti: shown",
    does: "A column: one, its seven ages or twelve of its form, in rows 60 m south of the gate. A low one: one at its own height, twelve at the heights it stands at, or the four forms side by side. In the world's light.",
};
const AGE: Part = Part { name: "Age", does: "Young, half-grown, grown, old, ancient, dead, ancient dead: the seven ages a column has." };

pub const COLUMN_HELP: Page = Page {
    about: "The plant maker's five column cacti, each a thing of its own: its ranges tried on bars, the world's cacti made again from them at once and the form stood in the view, Saved for the game.",
    parts: &[
        Part {
            name: "Thing",
            does: "Which of the five forms: saguaro, cardon, organ pipe, tree cactus, woolly column; \"this world's\" where the world grows it as its own column.",
        },
        SHOWN,
        AGE,
        Part { name: "Tree", does: "Which of the form, by its number: each grows its own way from it." },
        Part {
            name: "Its numbers",
            does: "The form's ranges every column of it is drawn in, tried: the world's cacti made again by the game's own maker, the form in the view. Saved writes the form to rust/saved/column-cacti/, the game's at its next build; amber, tried and not saved.",
        },
    ],
    keys: KEYS,
};
pub const LOW_HELP: Page = Page {
    about: "The plant maker's four low cacti, each a thing of its own: its ranges tried on bars, the world's low cacti made again from them at once and stood in the view, Saved for the game.",
    parts: &[
        Part { name: "Thing", does: "Which of the four forms: barrel, globes, cholla, prickly pear pads; \"this world's\" where the world has it among its low cacti." },
        SHOWN,
        Part { name: "Cacti: seed", does: "Which of the form, by its seed: 1 is the world's own where it has that form; each other number another of it, made on the same place." },
        Part {
            name: "Its numbers",
            does: "The form's ranges every one of it is drawn in, tried: the world's low cacti made again by the game's own maker, stood in the view by the game's own programs. Saved writes the form to rust/saved/low-cacti/, the game's at its next build; amber, tried and not saved.",
        },
    ],
    keys: KEYS,
};

/// A cacti family's tab: the Nature Viewer's Cacti page shown from outside, its forms from `first` on; the tables last tried, given it again on
/// another world.
pub struct Shown {
    page: Cacti,
    first: usize,
    of: world::worlds::Which,
    tried: Option<Saved>,
}
impl Shown {
    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>, first: usize) -> Shown {
        host.views.want_trees();
        Shown { page: Cacti::opened(host, kept), first, of: host.views.world.flown.which(), tried: None }
    }
    fn beat(&mut self, (host, tab): (&mut Host<'_>, &'static str), tried: Option<&Saved>, thing: usize) {
        self.page.show(self.first + thing);
        let turn = host.turn(tab);
        self.page.beat(host, turn);
        let now = host.views.world.flown.which();
        if let Some(t) = tried.cloned().or_else(|| self.tried.clone().filter(|_| now != self.of)) {
            self.page.tried(host, t.clone());
            (self.tried, self.of) = (Some(t), now);
        }
    }
    fn here(&self, thing: usize) -> Option<String> {
        self.page.its_own(self.first + thing).filter(|own| *own).map(|_| "this world's".to_string())
    }
}

pub struct ColumnCacti(Shown);
pub struct LowCacti(Shown);

impl Family for ColumnCacti {
    const NAME: &'static str = "Column cacti";
    const FAMILY: &'static str = "column-cacti";
    const HELP: Page = COLUMN_HELP;
    const ROWS: &'static [world::saved::Row] = &world::numbers::cacti_rows::COLUMN_ROWS;

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> ColumnCacti {
        ColumnCacti(Shown::opened(host, kept, 0))
    }
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&Saved>, thing: usize) {
        self.0.beat((host, Self::NAME), tried, thing);
    }
    fn here(&self, thing: usize) -> Option<String> {
        self.0.here(thing)
    }
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut Host<'_>, _: usize) {
        self.0.page.choices(ui, &COLUMN_HELP);
    }
    fn kept(&self) -> serde_json::Value {
        self.0.page.kept()
    }
}

impl Family for LowCacti {
    const NAME: &'static str = "Low cacti";
    const FAMILY: &'static str = "low-cacti";
    const HELP: Page = LOW_HELP;
    const ROWS: &'static [world::saved::Row] = &world::numbers::cacti_rows::LOW_ROWS;

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> LowCacti {
        LowCacti(Shown::opened(host, kept, forms::flora::ribbed::COLUMN_FORMS.len()))
    }
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&Saved>, thing: usize) {
        self.0.beat((host, Self::NAME), tried, thing);
    }
    fn here(&self, thing: usize) -> Option<String> {
        self.0.here(thing)
    }
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut Host<'_>, _: usize) {
        self.0.page.choices(ui, &LOW_HELP);
    }
    fn kept(&self) -> serde_json::Value {
        self.0.page.kept()
    }
}
