//! The Nature Viewer's cacti (docs/ascended-editor-plan/04-the-phases.md, A6; the owner, 2026-12-22: "Make sure each types are added and able to
//! be visualized in the nature viewer too"): the plant maker's five column forms (`forms::flora::ribbed`), each grown on the world as it grows its
//! own (`ribbed::whole` on its world and its column's place, `made_in` on its gravity: the world's own form is the world's own whole) and stood in
//! rows as its trees are (`standing`), at one age, its seven or twelve of it; and its four low forms, the world's own where it has them, sown and
//! stood by the game's own door (`cacti_low`).
use std::time::Duration;

use base::jobs::{Asked, Need, State};
use egui::Ui;
use forms::flora::cacti::{HABITS, LOW_FORMS, LowCactus, LowForm, Lows};
use forms::flora::ribbed::{COLUMN_FORMS, ColumnForm, Columns};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Sort, Want, Whole};
use ui::look;
use world::numbers::kinds::Kind;

use crate::families::cacti_low::{Asks, Low, SHOWN as LOW_SHOWN, WAYS, shown_of};
use crate::families::nature::Page;
use crate::families::nature_help::HELP;
use crate::families::recipes::{Recipes, Thing};
use crate::families::rows::{fact, pick, stepped};
use crate::families::standing::{SPOT, Standing, ages, row_of};
use crate::tab::Host;

/// Where a world whose map gives its column no place would grow one: a hot desert's year (°C by season, m of rain), dry, windy, open.
const DESERT: TreePlace = TreePlace { warmth: [24.0, 31.0, 24.0, 14.0], rain: [0.03, 0.01, 0.04, 0.05], drying: 2.0, wind: 4.0, open: 0.9 };
/// What is stood of a column form: one, its seven ages, twelve of its form.
const SHOWN: [&str; 3] = ["One cactus", "Its seven ages", "Twelve of its form"];
/// The low forms' names, in `LOW_FORMS`' order, after the five columns in the page's list.
const LOW_NAMES: [&str; 4] = ["Barrel", "Globes", "Cholla", "Prickly pear"];
const FORMS: usize = COLUMN_FORMS.len() + LOW_NAMES.len();

/// What the page reads of its world, on the pool: its trees' world, its column's place, its seed, its own column (its form and whole), its own low cacti.
#[derive(Clone)]
pub struct Read {
    pub world: TreeWorld,
    pub place: TreePlace,
    pub seed: u32,
    pub own: Option<(ColumnForm, Whole)>,
    pub low: Vec<LowCactus>,
    /// The forms' tables it was made with: the world's own, or as tried (`read_in`).
    pub columns: Columns,
    pub lows: Lows,
}
/// A world's cacti read, as the world made them: none where nothing grows.
pub fn read(mapped: &world::worlds::Mapped) -> Option<Read> {
    read_in(mapped, &mapped.facts.saved)
}
/// The same, made again from the forms' tables in `saved` (as tried) by the game's own maker
/// (`trees_of_in`, which `Mapped::trees` is with the world's own).
pub fn read_in(mapped: &world::worlds::Mapped, saved: &world::saved::Saved) -> Option<Read> {
    let (f, seed) = (&mapped.facts, mapped.facts.seed);
    let forms = world::numbers::own_forms::forms_of(seed);
    let trees = world::numbers::trees::trees_of_in(&mapped.map, forms, seed, (&f.env, &f.system, &f.body), saved)?;
    let roles = world::numbers::trees::roles_of(&mapped.map, world::numbers::own_forms::forms_of(seed));
    let place = roles.iter().find(|(k, _)| *k == Kind::ColumnCactus).map_or(DESERT, |(_, r)| r.place);
    let own = trees.species.iter().zip(&trees.wholes).find_map(|((kind, _), w)| match w.build {
        Build::Ribbed { ribbed } if *kind == Kind::ColumnCactus => Some((ribbed.form, w.clone())),
        _ => None,
    });
    Some(Read { world: trees.world, place, seed, own, low: trees.low.clone(), columns: saved.columns, lows: saved.lows })
}
/// A column form's species on its world: the world's own whole where it is its own form, else that form grown from the same seed.
pub fn whole_of(r: &Read, form: ColumnForm) -> Whole {
    match &r.own {
        Some((own, w)) if *own == form => w.clone(),
        _ => forms::flora::ribbed::whole_in(r.own.as_ref().map_or(r.seed, |o| o.1.seed), &r.place, &r.world, Want::a(Sort::Ribbed), Some(form), &r.columns),
    }
}

pub struct Cacti {
    of: world::worlds::Which,
    reading: Option<Asked<Option<Read>>>,
    /// The forms' tables it was last asked to be made from (`Recipes`).
    from: Option<(Columns, Lows)>,
    read: Option<Option<Read>>,
    /// None: the world's own column, chosen once read.
    form: Option<usize>,
    shown: usize,
    age: usize,
    tree: u32,
    /// To be stood again; the eye framed on them again.
    changed: bool,
    frame: bool,
    standing: Standing,
    /// The cholla's way of growing asked for; none: its seed's.
    way: Option<usize>,
    /// Its low forms, and what they were made for.
    low: Low,
    low_of: Option<Asks>,
}

impl Page for Cacti {
    fn opened(host: &Host<'_>, kept: Option<&serde_json::Value>) -> Cacti {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).map(|n| n as usize);
        Cacti {
            of: host.views.world.flown.which(),
            reading: None,
            from: None,
            read: None,
            form: n("form").map(|f| f.min(FORMS - 1)),
            shown: n("shown").unwrap_or(0),
            age: n("age").unwrap_or(2).min(6),
            tree: n("tree").unwrap_or(0) as u32,
            changed: true,
            frame: true,
            standing: Standing::default(),
            way: n("way").map(|w| w.min(HABITS.len() - 1)),
            low: Low::default(),
            low_of: None,
        }
    }
    fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "form": self.form, "shown": self.shown, "age": self.age, "tree": self.tree, "way": self.way })
    }
    fn come(&mut self, _: &mut Host<'_>) {
        self.moved();
    }
    /// The world's cacti, the form chosen as it is shown, its facts; its recipe under them.
    fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
        self.beat(host, recipes.rested());
        if self.reading.is_some() || self.changed || self.standing.waits() || self.low.waits() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(r)) = &self.read else {
            let why = if self.read.is_some() { "nothing grows here" } else { "making its cacti…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let its = r.own.as_ref().map_or("none of its own: each form as it would grow there".to_string(), |o| format!("its own column, {}", name_of(o.0)));
        fact(ui, "World", &format!("{name}: {its}"), look::TEXT);
        let lows: Vec<&str> = r.low.iter().map(|k| LOW_NAMES[k.form as usize]).collect();
        let lows = if lows.is_empty() { "none: no desert warm enough for any of the four".to_string() } else { lows.join(", ").to_lowercase() };
        fact(ui, "Its low cacti", &lows, look::TEXT);
        look::heading(ui, "The cactus");
        let named = |(k, n): (usize, &str)| {
            let here = if self.its_own(k) == Some(true) { " · here" } else { "" };
            format!("{n}{here}{}", if recipes.is_tried(Cacti::thing(k)) { " · tried" } else { "" })
        };
        let names: Vec<String> = COLUMN_FORMS.iter().map(|f| f.0).chain(LOW_NAMES).enumerate().map(named).collect();
        if let Some(k) = pick(ui, ("cactus form", "Form"), &names, self.chosen(), HELP.part("Cacti: the form")) {
            self.form = Some(k);
            self.moved();
        }
        self.choices(ui);
        recipes.ui(ui, host, Cacti::thing(self.chosen()), &HELP);
    }
}

impl Cacti {
    /// The world's cacti made again on the pool from the forms as tried, where they are others than those they were made from; shown once made.
    fn made_from(&mut self, host: &Host<'_>, tried: Option<&world::saved::Saved>) {
        let Some(t) = tried.filter(|t| self.from != Some((t.columns, t.lows))) else { return };
        self.from = Some((t.columns, t.lows));
        let (place, saved) = (host.views.world.flown.over.place().clone(), t.clone());
        self.reading = Some(host.pool.ask(Need::UnderTheFeet, move |_| read_in(&place.mapped, &saved)));
        self.low_of = None;
    }
    /// What the world has of a form of the list: its own column, its own low one; none, read not yet.
    pub fn its_own(&self, form: usize) -> Option<bool> {
        let r = self.read.as_ref()?.as_ref()?;
        Some(match form.checked_sub(COLUMN_FORMS.len()) {
            None => r.own.as_ref().is_some_and(|o| o.0 == COLUMN_FORMS[form].1),
            Some(k) => r.low.iter().any(|o| Some(&o.form) == LOW_FORMS.get(k).map(|f| &f.1)),
        })
    }
    /// Shown again, or otherwise: stood and framed again.
    fn moved(&mut self) {
        (self.frame, self.changed) = (true, true);
    }
    /// Its place in the page's list.
    fn chosen(&self) -> usize {
        self.form.unwrap_or(0)
    }
    /// Which low form is chosen, if one is.
    fn low(&self) -> Option<usize> {
        self.chosen().checked_sub(COLUMN_FORMS.len())
    }
    /// What is shown, of what the form chosen has.
    fn shown(&self) -> usize {
        self.shown.min(self.low().map_or(SHOWN.len(), shown_of) - 1)
    }
    /// Whether the form chosen has ways of growing to choose from (a cholla).
    fn its_ways(&self) -> bool {
        self.low().is_some_and(|k| LOW_FORMS[k].1 == LowForm::Cholla)
    }
    /// The recipe behind the form chosen: its family's, its place in it.
    pub fn thing(form: usize) -> Thing {
        form.checked_sub(COLUMN_FORMS.len()).map_or(("column-cacti", form), |k| ("low-cacti", k))
    }
    /// Answers taken (the models to the view), what changed asked: never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&world::saved::Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            if let Some(view) = &mut host.views.trees {
                self.low.gone(view);
            }
            *self = Cacti { form: self.form, shown: self.shown, age: self.age, tree: self.tree, way: self.way, ..Cacti::opened(host, None) };
        }
        self.made_from(host, tried);
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            let own = r.as_ref().and_then(|r| r.own.as_ref()).map(|o| o.0);
            self.form = self.form.or_else(|| COLUMN_FORMS.iter().position(|f| Some(f.1) == own));
            // (Made again as tried: the eye left as it was turned.)
            (self.read, self.reading, self.low_of, self.changed) = (Some(r), None, None, true);
        }
        let Some(view) = &mut host.views.trees else { return };
        self.standing.beat(view);
        self.low.beat(view, SPOT);
        let (Some(Some(r)), true) = (&self.read, self.changed) else { return };
        self.changed = false;
        let frame = std::mem::take(&mut self.frame);
        if let Some(chosen) = self.low() {
            self.standing.gone();
            view.stood.stand(&[]);
            let shown = self.shown();
            let asks = (self.tree, self.way, shown == WAYS);
            if self.low_of != Some(asks) {
                self.low.ask_lows(host.pool, r, asks);
                self.low_of = Some(asks);
            }
            self.low.stand((chosen, LOW_SHOWN[shown].1), frame);
            return;
        }
        self.low.gone(view);
        let row = row_of(&whole_of(r, COLUMN_FORMS[self.chosen()].1), self.shown(), (self.age, self.tree));
        let chosen = if self.shown() == 1 { self.age } else { 0 };
        self.standing.ask((host.pool, view), row, (chosen, r.world.gravity, frame));
    }
    /// How the form chosen is shown (its age, its tree or seed) and its facts.
    fn choices(&mut self, ui: &mut Ui) {
        if self.its_ways() {
            let ways: Vec<String> = std::iter::once("as its seed has it").chain(HABITS.iter().map(|h| h.name)).map(String::from).collect();
            if let Some(k) = pick(ui, ("cholla way", "Grows as"), &ways, self.way.map_or(0, |w| w + 1), HELP.part("Cacti: grows as")) {
                self.way = k.checked_sub(1);
                self.moved();
            }
        }
        let shown: Vec<String> = match self.low() {
            Some(k) => LOW_SHOWN[..shown_of(k)].iter().map(|s| s.0.into()).collect(),
            None => SHOWN.map(String::from).into(),
        };
        if let Some(k) = pick(ui, ("cactus shown", "Shown"), &shown, self.shown(), HELP.part("Cacti: shown")) {
            self.shown = k;
            self.moved();
        }
        if self.shown() != 1
            && self.low().is_none()
            && let Some(k) = pick(ui, ("cactus age", "Age"), &ages(), self.age, HELP.part("Age"))
        {
            self.age = k;
            self.moved();
        }
        let (name, help_of) = if self.low().is_some() { ("Seed", "Cacti: seed") } else { ("Tree", "Tree") };
        if let Some(by) = stepped(ui, name, &format!("{}", self.tree + 1), HELP.part(help_of)) {
            self.tree = self.tree.saturating_add_signed(by as i32);
            self.moved();
        }
        match self.low() {
            Some(k) => {
                let at = if self.shown() == WAYS { self.way.unwrap_or(0) } else { k };
                let own = self.low.kinds.get(at).is_some_and(|k| self.read.iter().flatten().any(|r| r.low.contains(k)));
                self.low.facts(ui, self.read.iter().flatten().next(), (at, own));
            }
            None => self.standing.measured(ui),
        }
    }
}

/// A column form's name.
fn name_of(form: ColumnForm) -> &'static str {
    COLUMN_FORMS.iter().find(|f| f.1 == form).map_or("?", |f| f.0)
}
