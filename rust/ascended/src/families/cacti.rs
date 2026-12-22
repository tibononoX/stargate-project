//! The Nature Viewer's cacti (docs/ascended-editor-plan/04-the-phases.md, A6; the owner, 2026-12-22: "Make sure each types are added and able to
//! be visualized in the nature viewer too"): the plant maker's five column forms (`forms::flora::ribbed`), each grown on the world as it grows its
//! own (`ribbed::whole` on its world and its column's place, `made_in` on its gravity: the world's own form is the world's own whole) and stood in
//! rows as its trees are (`stood`), at one age, its seven or twelve of it; the world's own low cacti told (`WorldTrees::low`).
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use egui::Ui;
use forms::age::AGES;
use forms::flora::cacti::{LOW_FORMS, LowCactus};
use forms::flora::ribbed::{COLUMN_FORMS, ColumnForm};
use forms::mesh::packed::Packed;
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Sort, Want, Whole};
use ui::look;
use world::numbers::kinds::Kind;

use crate::families::rows::{fact, pick, stepped, words};
use crate::families::trees::{Facts, grown};
use crate::tab::Host;
use crate::view::Grown;

/// Where a world whose map gives its column no place would grow one: a hot desert's year (°C by season, m of rain), dry, windy, open.
const DESERT: TreePlace = TreePlace { warmth: [24.0, 31.0, 24.0, 14.0], rain: [0.03, 0.01, 0.04, 0.05], drying: 2.0, wind: 4.0, open: 0.9 };
/// Where they stand, m east and south of the gate; the world's own trees and things cleared so far round them, m.
const SPOT: [f64; 2] = [0.0, 60.0];
const CLEARING: f64 = 30.0;
/// What is stood: one, its seven ages, twelve of its form.
const SHOWN: [&str; 3] = ["One cactus", "Its seven ages", "Twelve of its form"];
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
}
/// A world's cacti read: none where nothing grows.
pub fn read(mapped: &world::worlds::Mapped) -> Option<Read> {
    let trees = mapped.trees()?;
    let seed = mapped.facts.seed;
    let roles = world::numbers::trees::roles_of(&mapped.map, world::numbers::own_forms::forms_of(seed));
    let place = roles.iter().find(|(k, _)| *k == Kind::ColumnCactus).map_or(DESERT, |(_, r)| r.place);
    let own = trees.species.iter().zip(&trees.wholes).find_map(|((kind, _), w)| match w.build {
        Build::Ribbed { ribbed } if *kind == Kind::ColumnCactus => Some((ribbed.form, w.clone())),
        _ => None,
    });
    Some(Read { world: trees.world, place, seed, own, low: trees.low.clone() })
}
/// A column form's species on its world: the world's own whole where it is its own form, else that form grown from the same seed.
pub fn whole_of(r: &Read, form: ColumnForm) -> Whole {
    match &r.own {
        Some((own, w)) if *own == form => w.clone(),
        _ => forms::flora::ribbed::whole(r.own.as_ref().map_or(r.seed, |o| o.1.seed), &r.place, &r.world, Want::a(Sort::Ribbed), Some(form)),
    }
}

pub struct Cacti {
    of: world::worlds::Which,
    reading: Option<Asked<Option<Read>>>,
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
}

impl Cacti {
    pub fn opened(host: &Host<'_>, kept: Option<&serde_json::Value>) -> Cacti {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0) as usize;
        let place = host.views.world.flown.over.place().clone();
        Cacti {
            of: host.views.world.flown.which(),
            reading: Some(host.pool.ask(Need::Ahead, move |_| read(&place.mapped))),
            read: None,
            form: n("form").min(COLUMN_FORMS.len() - 1),
            kept: kept.is_some_and(|v| v.get("form").is_some()),
            shown: n("shown").min(SHOWN.len() - 1),
            age: kept.and_then(|v| v.get("age")?.as_u64()).map_or(2, |a| (a as usize).min(AGES.len() - 1)),
            tree: n("tree") as u32,
            asked: Vec::new(),
            facts: None,
            changed: None,
            reframe: true,
        }
    }
    pub fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "form": self.form, "shown": self.shown, "age": self.age, "tree": self.tree })
    }
    /// Shown again, or otherwise: stood and framed again.
    pub fn moved(&mut self) {
        (self.reframe, self.changed) = (true, Some(Instant::now()));
    }
    /// The rows: each one's place in them, its age and its tree's number.
    fn row(&self) -> Vec<(usize, usize, u32)> {
        match self.shown {
            1 => (0..AGES.len()).map(|a| (a, a, self.tree)).collect(),
            2 => (0..12).map(|k| (k, self.age, self.tree.wrapping_add(k as u32))).collect(),
            _ => vec![(0, self.age, self.tree)],
        }
    }
    /// Answers taken (the models to the view), what has rested asked: never waits.
    fn beat(&mut self, host: &mut Host<'_>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            *self = Cacti { form: self.form, kept: self.kept, shown: self.shown, age: self.age, tree: self.tree, ..Cacti::opened(host, None) };
        }
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            (self.read, self.reading) = (Some(r), None);
            if let Some(own) = self.read.as_ref().and_then(Option::as_ref).and_then(|r| r.own.as_ref()).map(|o| o.0).filter(|_| !self.kept) {
                self.form = COLUMN_FORMS.iter().position(|f| f.1 == own).unwrap_or(self.form);
            }
            self.moved();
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
        let Some(Some(r)) = &self.read else { return };
        if !self.changed.is_some_and(|t| t.elapsed() >= REST) {
            return;
        }
        self.changed = None;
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

/// The page, under the Nature Viewer's choice of trees, grass or cacti.
impl Cacti {
    pub fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>, help: &ui::help::Page) {
        self.beat(host);
        if self.reading.is_some() || self.changed.is_some() || !self.asked.is_empty() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(r)) = &self.read else {
            let why = if self.read.is_some() { "nothing grows here" } else { "reading its cacti…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let own = r.own.as_ref().map(|o| o.0);
        let its = own.map_or("none of its own: each form as it would grow there".to_string(), |f| format!("its own column, {}", name_of(f)));
        fact(ui, "World", &format!("{name}: {its}"), look::TEXT);
        let low = r.low.clone();
        look::heading(ui, "The column cactus");
        let names: Vec<String> = COLUMN_FORMS.iter().map(|(n, f)| if Some(*f) == own { format!("{n} · this world's") } else { (*n).to_string() }).collect();
        if let Some(k) = pick(ui, ("cactus form", "Form"), &names, self.form, help.part("Cacti: the form")) {
            (self.form, self.kept) = (k, true);
            self.moved();
        }
        let shown: Vec<String> = SHOWN.iter().map(|s| (*s).to_string()).collect();
        if let Some(k) = pick(ui, ("cactus shown", "Shown"), &shown, self.shown, help.part("Cacti: shown")) {
            self.shown = k;
            self.moved();
        }
        if self.shown != 1 {
            let ages: Vec<String> = AGES.iter().map(|a| words(&format!("{a:?}"))).collect();
            if let Some(k) = pick(ui, ("cactus age", "Age"), &ages, self.age, help.part("Age")) {
                self.age = k;
                self.moved();
            }
        }
        if let Some(by) = stepped(ui, "Tree", &format!("{}", self.tree + 1), help.part("Tree")) {
            self.tree = self.tree.wrapping_add_signed(by as i32);
            self.moved();
        }
        self.measured(ui);
        low_ones(ui, &low, help);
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
/// The world's own low cacti, each its form and its size.
fn low_ones(ui: &mut Ui, low: &[LowCactus], help: &ui::help::Page) {
    look::heading(ui, "Its low cacti");
    if low.is_empty() {
        fact(ui, "Its own", "none: no desert warm enough for any of the four", look::SECOND);
    }
    for k in low {
        let form = LOW_FORMS.iter().find(|f| f.1 == k.form).map_or("?", |f| f.0);
        let parts = if k.parts == 1 { "1 part".to_string() } else { format!("{} parts", k.parts) };
        fact(ui, &words(form), &format!("{:.2} m high, {:.2} m across; {parts}", k.tall, k.wide), look::TEXT);
    }
    look::help(ui, help.part("Cacti: low ones"));
}
