//! The Nature Viewer's cacti (docs/ascended-editor-plan/04-the-phases.md, A6; the owner, 2026-12-22: "Make sure each types are added and able to
//! be visualized in the nature viewer too"): the plant maker's five column forms (`forms::flora::ribbed`), each grown on the world as it grows its
//! own (`ribbed::whole` on its world and its column's place, `made_in` on its gravity: the world's own form is the world's own whole) and stood in
//! rows as its trees are (`stood`), at one age, its seven or twelve of it; and its four low forms, the world's own where it has them, sown and stood
//! by the game's own door (`cacti_low`).
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use egui::Ui;
use forms::age::AGES;
use forms::flora::cacti::{LOW_FORMS, LowCactus, Lows};
use forms::flora::ribbed::{COLUMN_FORMS, ColumnForm, Columns};
use forms::mesh::packed::Packed;
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Sort, Want, Whole};
use ui::look;
use world::numbers::kinds::Kind;

use crate::families::nature_help::HELP;
use crate::families::recipes::{Recipes, Thing};
use crate::families::rows::{fact, pick, stepped, words};
use crate::families::trees::{Facts, grown};
use crate::tab::Host;
use crate::view::Grown;

/// Where a world whose map gives its column no place would grow one: a hot desert's year (°C by season, m of rain), dry, windy, open.
const DESERT: TreePlace = TreePlace { warmth: [24.0, 31.0, 24.0, 14.0], rain: [0.03, 0.01, 0.04, 0.05], drying: 2.0, wind: 4.0, open: 0.9 };
/// Where they stand, m east and south of the gate; the world's own trees and things cleared so far round them, m.
const SPOT: [f64; 2] = [0.0, 60.0];
const CLEARING: f64 = 30.0;
/// What is stood of a column form: one, its seven ages, twelve of its form.
const SHOWN: [&str; 3] = ["One cactus", "Its seven ages", "Twelve of its form"];
/// The low forms' names, in `LOW_FORMS`' order, after the five columns in the page's list.
const LOW_NAMES: [&str; 4] = ["Barrel", "Globes", "Cholla", "Prickly pear"];
const FORMS: usize = COLUMN_FORMS.len() + LOW_NAMES.len();
/// A change is grown once it has rested so long.
const REST: Duration = Duration::from_millis(180);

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
    form: usize,
    /// Whether its form was kept (else the world's own is chosen once read).
    kept: bool,
    shown: usize,
    age: usize,
    tree: u32,
    /// Its slots asked of the pool: its place in the rows, its age, and its whole; the chosen one's facts.
    asked: Vec<(usize, usize, Whole, Asked<(Facts, Packed)>)>,
    facts: Option<Facts>,
    changed: Option<Instant>,
    reframe: bool,
    /// Its low forms, and the `tree` they were made for.
    low: crate::families::cacti_low::Low,
    low_tree: Option<u32>,
}

impl Cacti {
    pub fn opened(host: &Host<'_>, kept: Option<&serde_json::Value>) -> Cacti {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0) as usize;
        Cacti {
            of: host.views.world.flown.which(),
            reading: None,
            from: None,
            read: None,
            form: n("form").min(FORMS - 1),
            kept: kept.is_some_and(|v| v.get("form").is_some()),
            shown: n("shown").min(SHOWN.len() - 1),
            age: kept.and_then(|v| v.get("age")?.as_u64()).map_or(2, |a| (a as usize).min(AGES.len() - 1)),
            tree: n("tree") as u32,
            asked: Vec::new(),
            facts: None,
            changed: None,
            reframe: true,
            low: Default::default(),
            low_tree: None,
        }
    }
    pub fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "form": self.form, "shown": self.shown, "age": self.age, "tree": self.tree })
    }
    /// The world's cacti made again on the pool from the forms as tried, where they are others than those they were made from; shown once made.
    fn made_from(&mut self, host: &Host<'_>, tried: Option<&world::saved::Saved>) {
        let Some(t) = tried.filter(|t| self.from != Some((t.columns, t.lows))) else { return };
        self.from = Some((t.columns, t.lows));
        let (place, saved) = (host.views.world.flown.over.place().clone(), t.clone());
        self.reading = Some(host.pool.ask(Need::UnderTheFeet, move |_| read_in(&place.mapped, &saved)));
        self.low_tree = None;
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
    pub fn moved(&mut self) {
        (self.reframe, self.changed) = (true, Some(Instant::now()));
    }
    /// Which low form is chosen, if one is.
    fn low(&self) -> Option<usize> {
        self.form.checked_sub(COLUMN_FORMS.len())
    }
    /// The recipe behind the form chosen: its family's, its place in it.
    pub fn thing(form: usize) -> Thing {
        form.checked_sub(COLUMN_FORMS.len()).map_or(("column-cacti", form), |k| ("low-cacti", k))
    }
    /// The rows: each one's place in them, its age and its tree's number.
    fn row(&self) -> Vec<(usize, usize, u32)> {
        match self.shown {
            1 => (0..AGES.len()).map(|a| (a, a, self.tree)).collect(),
            2 => (0..12).map(|k| (k, self.age, self.tree.wrapping_add(k as u32))).collect(),
            _ => vec![(0, self.age, self.tree)],
        }
    }
    /// Answers taken (the models to the view), what has rested asked: never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&world::saved::Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            if let Some(view) = &mut host.views.trees {
                self.low.gone(view);
            }
            *self = Cacti { form: self.form, kept: self.kept, shown: self.shown, age: self.age, tree: self.tree, ..Cacti::opened(host, None) };
        }
        self.made_from(host, tried);
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            let first = self.read.is_none();
            (self.read, self.reading, self.low_tree) = (Some(r), None, None);
            if let Some(own) = self.read.as_ref().and_then(Option::as_ref).and_then(|r| r.own.as_ref()).map(|o| o.0).filter(|_| !self.kept) {
                self.form = COLUMN_FORMS.iter().position(|f| f.1 == own).unwrap_or(self.form);
            }
            // (Made again as tried: the eye left as it was turned.)
            (self.reframe, self.changed) = (self.reframe || first, Some(Instant::now()));
        }
        let Some(view) = &mut host.views.trees else { return };
        let chosen = if self.shown == 1 { self.age } else { 0 };
        let mut k = 0;
        while k < self.asked.len() {
            match self.asked[k].3.take() {
                State::Waiting => k += 1,
                State::Failed => drop(self.asked.swap_remove(k)),
                State::Done((f, p)) => {
                    let (at, age, whole, _) = self.asked.swap_remove(k);
                    view.stood.model(at, p, crate::stood::Dressed { whole, age: AGES[age], blossoms: false });
                    if at == chosen {
                        self.facts = Some(f);
                    }
                }
            }
        }
        view.stood.at(SPOT);
        view.stood.clear_round(CLEARING);
        view.grown = Grown::ALL;
        self.low.beat(view, SPOT);
        let Some(Some(r)) = &self.read else { return };
        if !self.changed.is_some_and(|t| t.elapsed() >= REST) {
            return;
        }
        self.changed = None;
        if let Some(chosen) = self.low() {
            (self.asked, self.facts) = (Vec::new(), None);
            view.stood.stand(&[]);
            if self.low_tree != Some(self.tree) {
                self.low.ask(host.pool, r, self.tree);
                self.low_tree = Some(self.tree);
            }
            self.low.stand((chosen, self.shown), std::mem::take(&mut self.reframe));
            return;
        }
        self.low.gone(view);
        let row = self.row();
        view.stood.stand(&row.iter().map(|(k, ..)| *k).collect::<Vec<_>>());
        if std::mem::take(&mut self.reframe) {
            view.stood.reframe();
        }
        let (whole, gravity) = (whole_of(r, COLUMN_FORMS[self.form].1), r.world.gravity);
        // (New asks drop those before: an `Asked` dropped is not begun.)
        self.asked = row
            .into_iter()
            .map(|(at, age, tree)| {
                let w = whole.clone();
                let need = if at == chosen { Need::UnderTheFeet } else { Need::Ahead };
                (at, age, whole.clone(), host.pool.ask(need, move |_| grown(&w, tree, age, gravity)))
            })
            .collect();
    }
}

/// The page: the world's cacti, the form chosen as it is shown, its facts; its recipe under them.
impl Cacti {
    pub fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
        self.beat(host, recipes.rested());
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(r)) = &self.read else {
            let why = if self.read.is_some() { "nothing grows here" } else { "making its cacti…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            if self.reading.is_some() {
                ui.ctx().request_repaint_after(Duration::from_millis(60));
            }
            return;
        };
        let own = r.own.as_ref().map(|o| o.0);
        let its = own.map_or("none of its own: each form as it would grow there".to_string(), |f| format!("its own column, {}", name_of(f)));
        fact(ui, "World", &format!("{name}: {its}"), look::TEXT);
        let lows: Vec<&str> = r.low.iter().map(|k| LOW_NAMES[k.form as usize]).collect();
        let lows = if lows.is_empty() { "none: no desert warm enough for any of the four".to_string() } else { lows.join(", ").to_lowercase() };
        fact(ui, "Its low cacti", &lows, look::TEXT);
        let low = r.low.clone();
        let low_own = |k: usize| low.iter().any(|o| o.form == LOW_FORMS[k].1);
        look::heading(ui, "The cactus");
        let columns = COLUMN_FORMS.iter().map(|(n, f)| if Some(*f) == own { format!("{n} · here") } else { (*n).to_string() });
        let lows = LOW_NAMES.iter().enumerate().map(|(k, n)| if low_own(k) { format!("{n} · here") } else { (*n).to_string() });
        let tried = |(k, n): (usize, String)| if recipes.is_tried(Cacti::thing(k)) { format!("{n} · tried") } else { n };
        let names: Vec<String> = columns.chain(lows).enumerate().map(tried).collect();
        if let Some(k) = pick(ui, ("cactus form", "Form"), &names, self.form, HELP.part("Cacti: the form")) {
            (self.form, self.kept) = (k, true);
            self.moved();
        }
        self.choices(ui);
        recipes.ui(ui, host, Cacti::thing(self.form), &HELP);
    }
    /// How the form chosen is shown (its age, its tree or seed) and its facts; repainted while anything waits.
    fn choices(&mut self, ui: &mut Ui) {
        if self.reading.is_some() || self.changed.is_some() || !self.asked.is_empty() || self.low.waits() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        let own = self.low().and_then(|k| self.its_own(k + COLUMN_FORMS.len())).unwrap_or(false);
        let shown: Vec<String> = if self.low().is_some() { crate::families::cacti_low::SHOWN.to_vec() } else { SHOWN.to_vec() }.iter().map(|s| (*s).to_string()).collect();
        if let Some(k) = pick(ui, ("cactus shown", "Shown"), &shown, self.shown, HELP.part("Cacti: shown")) {
            self.shown = k;
            self.moved();
        }
        if self.shown != 1 && self.low().is_none() {
            let ages: Vec<String> = AGES.iter().map(|a| words(&format!("{a:?}"))).collect();
            if let Some(k) = pick(ui, ("cactus age", "Age"), &ages, self.age, HELP.part("Age")) {
                self.age = k;
                self.moved();
            }
        }
        let (name, help_of) = if self.low().is_some() { ("Seed", "Cacti: seed") } else { ("Tree", "Tree") };
        if let Some(by) = stepped(ui, name, &format!("{}", self.tree + 1), HELP.part(help_of)) {
            self.tree = self.tree.wrapping_add_signed(by as i32);
            self.moved();
        }
        match self.low() {
            Some(k) => self.low.facts(ui, k, self.tree == 0 && own),
            None => self.measured(ui),
        }
    }
    fn measured(&self, ui: &mut Ui) {
        look::heading(ui, "Measured");
        let Some(f) = &self.facts else {
            fact(ui, "Growing", "…", look::SECOND);
            return;
        };
        fact(ui, "Height", &format!("{:.1} m", f.tall), look::TEXT);
        fact(ui, "Its foot", &format!("{:.2} m across", 2.0 * f.foot), look::TEXT);
        fact(ui, "Across", &format!("{:.1} m", f.across), look::TEXT);
        fact(ui, "Triangles", &format!("{} in full, {} at the middle level", f.triangles[0], f.triangles[1]), look::TEXT);
        fact(ui, "Grown in", &format!("{:.1} ms, one thread", f.took), look::TEXT);
    }
}

/// A column form's name.
fn name_of(form: ColumnForm) -> &'static str {
    COLUMN_FORMS.iter().find(|f| f.1 == form).map_or("?", |f| f.0)
}
