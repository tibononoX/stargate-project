//! The Nature Viewer's bamboos (docs/ascended-editor-plan/04-the-phases.md, A7): the plant maker's five forms (`forms::flora::culms`), each a clump
//! or a grove grown on the world as it grows its own in its monsoon forests (`culms::whole_in`, `made_in` on its gravity), stood in rows as its
//! trees are (`standing`): the world's own whole where it is of that form.
use std::time::Duration;

use base::jobs::{Asked, Need, State};
use egui::Ui;
use forms::flora::culms::{BAMBOO_FORMS, BambooForm, Bamboos, whole_in};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Build, Sort, Want, Whole};
use serde_json::{Value, json};
use ui::look;
use world::numbers::kinds::Kind;
use world::numbers::trees::{place_of, roles_of, trees_of_in};

use crate::families::nature::Page;
use crate::families::nature_help::HELP;
use crate::families::recipes::Recipes;
use crate::families::rows::{fact, pick, stepped};
use crate::families::standing::{Standing, ages, row_of};
use crate::tab::Host;

/// What is stood of a form.
const SHOWN: [&str; 3] = ["One clump", "Its seven ages", "Twelve of its form"];

/// What the page reads of its world, on the pool: its trees' world, its bamboo's place, its seed, its own bamboo (its form and whole), the forms' table.
#[derive(Clone)]
pub struct Read {
    pub world: TreeWorld,
    pub place: TreePlace,
    pub seed: u32,
    pub own: Option<(BambooForm, Whole)>,
    pub table: Bamboos,
}
/// A world's bamboo made by the game's own maker from the forms' tables in `saved`, its own or as tried: none where nothing grows.
pub fn read_in(mapped: &world::worlds::Mapped, saved: &world::saved::Saved) -> Option<Read> {
    let (f, seed) = (&mapped.facts, mapped.facts.seed);
    let forms = world::numbers::own_forms::forms_of(seed);
    let trees = trees_of_in(&mapped.map, forms, seed, (&f.env, &f.system, &f.body), saved)?;
    // (Where a world has no monsoon forest: one as the Earth has it.)
    let place = roles_of(&mapped.map, forms).iter().find(|(k, _)| *k == Kind::Bamboo).map_or_else(|| place_of(24.0, 4.0, 1.8, 0.28, 0.2, 0.3), |(_, r)| r.place);
    let own = trees.species.iter().zip(&trees.wholes).find_map(|((kind, _), w)| match w.build {
        Build::Culms { culms } if *kind == Kind::Bamboo => Some((culms.form, w.clone())),
        _ => None,
    });
    Some(Read { world: trees.world, place, seed, own, table: saved.bamboos })
}
/// A form's species on its world: the world's own whole where it is its own form, else that form grown from the same seed.
pub fn whole_of(r: &Read, form: BambooForm) -> Whole {
    match &r.own {
        Some((own, w)) if *own == form => w.clone(),
        _ => whole_in(r.own.as_ref().map_or(r.seed, |o| o.1.seed), &r.place, &r.world, Want::a(Sort::Culms), Some(form), &r.table),
    }
}

pub struct Bamboo {
    of: world::worlds::Which,
    reading: Option<Asked<Option<Read>>>,
    /// The forms' table it was last asked to be made from (`Recipes`).
    from: Option<Bamboos>,
    read: Option<Option<Read>>,
    /// None: the world's own, chosen once read.
    form: Option<usize>,
    shown: usize,
    age: usize,
    tree: u32,
    changed: bool,
    frame: bool,
    standing: Standing,
}

impl Page for Bamboo {
    fn opened(host: &Host<'_>, kept: Option<&Value>) -> Bamboo {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).map(|n| n as usize);
        Bamboo {
            of: host.views.world.flown.which(),
            reading: None,
            from: None,
            read: None,
            form: n("form").map(|f| f.min(BAMBOO_FORMS.len() - 1)),
            shown: n("shown").unwrap_or(0).min(SHOWN.len() - 1),
            age: n("age").unwrap_or(2).min(6),
            tree: n("tree").unwrap_or(0) as u32,
            changed: true,
            frame: true,
            standing: Standing::default(),
        }
    }
    fn kept(&self) -> Value {
        json!({ "form": self.form, "shown": self.shown, "age": self.age, "tree": self.tree })
    }
    fn come(&mut self, _: &mut Host<'_>) {
        (self.changed, self.frame) = (true, true);
    }
    fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
        self.beat(host, recipes.rested());
        if self.reading.is_some() || self.changed || self.standing.waits() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(r)) = &self.read else {
            let why = if self.read.is_some() { "nothing grows here" } else { "making its bamboo…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let own = r.own.as_ref().map(|o| o.0 as usize);
        let its = own.map_or("no bamboo of its own: each form as it would grow there".to_string(), |k| format!("its own bamboo, {}", BAMBOO_FORMS[k].0.to_lowercase()));
        fact(ui, "World", &format!("{name}: {its}"), look::TEXT);
        self.choices(ui, own, recipes);
        self.standing.measured(ui);
        self.culms(ui);
        recipes.ui(ui, host, ("bamboo", self.form.unwrap_or(0)), &HELP);
    }
}

impl Bamboo {
    /// Answers taken, what changed asked, the view told: never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&world::saved::Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            *self = Bamboo { form: self.form, shown: self.shown, age: self.age, tree: self.tree, ..Bamboo::opened(host, None) };
        }
        if let Some(t) = tried.filter(|t| self.from != Some(t.bamboos)) {
            self.from = Some(t.bamboos);
            let (place, saved) = (host.views.world.flown.over.place().clone(), t.clone());
            self.reading = Some(host.pool.ask(Need::UnderTheFeet, move |_| read_in(&place.mapped, &saved)));
        }
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            let own = r.as_ref().and_then(|r| r.own.as_ref()).map_or(0, |o| o.0 as usize);
            self.form = self.form.or(r.is_some().then_some(own));
            (self.read, self.reading, self.changed) = (Some(r), None, true);
        }
        let Some(view) = &mut host.views.trees else { return };
        self.standing.beat(view);
        let (Some(Some(r)), Some(form), true) = (&self.read, self.form, self.changed) else { return };
        self.changed = false;
        let row = row_of(&whole_of(r, BAMBOO_FORMS[form].1), self.shown, (self.age, self.tree));
        let chosen = if self.shown == 1 { self.age } else { 0 };
        self.standing.ask((host.pool, view), row, (chosen, r.world.gravity, std::mem::take(&mut self.frame)));
    }
    fn choices(&mut self, ui: &mut Ui, own: Option<usize>, recipes: &Recipes) {
        look::heading(ui, "In the view");
        let marked = |(k, f): (usize, &(&str, BambooForm))| {
            let here = if own == Some(k) { " · here" } else { "" };
            format!("{}{here}{}", f.0, if recipes.is_tried(("bamboo", k)) { " · tried" } else { "" })
        };
        let names: Vec<String> = BAMBOO_FORMS.iter().enumerate().map(marked).collect();
        let mut moved = false;
        if let Some(k) = pick(ui, ("bamboo form", "Form"), &names, self.form.unwrap_or(0), HELP.part("Bamboo: the form")) {
            (self.form, moved) = (Some(k), true);
        }
        let shown = SHOWN.map(String::from);
        if let Some(k) = pick(ui, ("bamboo shown", "Shown"), &shown, self.shown, HELP.part("Bamboo: shown")) {
            (self.shown, moved) = (k, true);
        }
        if self.shown != 1
            && let Some(k) = pick(ui, ("bamboo age", "Age"), &ages(), self.age, HELP.part("Age"))
        {
            (self.age, moved) = (k, true);
        }
        if let Some(by) = stepped(ui, "Clump", &format!("{}", self.tree + 1), HELP.part("Tree")) {
            (self.tree, moved) = (self.tree.saturating_add_signed(by as i32), true);
        }
        if moved {
            (self.changed, self.frame) = (true, true);
        }
    }
    /// Its culms, as its genes have them.
    fn culms(&self, ui: &mut Ui) {
        let (Some(Some(r)), Some(form)) = (&self.read, self.form) else { return };
        let Build::Culms { culms: c } = whole_of(r, BAMBOO_FORMS[form].1).build else { return };
        let grove = if c.apart > 0.0 { format!("{} culms, {:.1} m apart", c.culms, c.apart) } else { format!("{} culms, a clump {:.1} m across at its foot", c.culms, 2.0 * c.foot) };
        fact(ui, "Grown", &grove, look::TEXT);
        fact(ui, "A culm", &format!("{:.1} m high, {:.1} cm across at its foot, {} internodes", c.tall, 200.0 * c.r, c.joints), look::TEXT);
    }
}
