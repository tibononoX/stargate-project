//! The Nature Viewer's climbers (docs/ascended-editor-plan/04-the-phases.md, A12): the plant maker's nine forms that climb a tree or hang from it
//! (`forms::climbers`), shown on one of the world's own trees, which is only looked at (W12): that species grown as the game grows it, its
//! climbers the one form alone, as the world's seed draws it for the place that tree stands in (`Climber::of_in`). A tree is shown with all it can
//! carry; twelve each with its share, as they stand in the world (a tree shows what its own turn draws: draw/shaders/climbers.wgsl).
use std::time::Duration;

use base::jobs::{Asked, Need, State};
use egui::Ui;
use forms::climbers::{Climber, Climbers, Climbing as Table, FORMS, Form};
use forms::names::Name;
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Sort, Want as Sorted, Whole, whole_of};
use serde_json::{Value, json};
use ui::look;
use world::numbers::trees::{host_of, place_of, trees_of_in};
use world::saved::Saved;

use crate::families::nature::Page;
use crate::families::nature_help::HELP;
use crate::families::recipes::Recipes;
use crate::families::rows::{fact, pick, stepped};
use crate::families::small::{capital, names_facts};
use crate::families::standing::{Standing, Want, ages, row_of};
use crate::families::trees::named;
use crate::tab::Host;

/// What is stood of a form.
const SHOWN: [&str; 4] = ["One tree, as laden as it gets", "Its seven ages, as laden as they get", "Twelve trees, each with its share", "All nine, a tree each"];
/// A load past which a tree shows all that is laid on it, whatever it draws (its least is 0.28 of its load: `climbers::lay`).
const LADEN: f64 = 4.0;

/// One of the world's trees that can be climbed: its name, the place it stands in, its species as the world made it (its climbers with it).
#[derive(Clone)]
pub struct Tree {
    pub name: String,
    pub place: TreePlace,
    pub whole: Whole,
}
impl Tree {
    /// What it carries of a form in the world.
    pub fn carries(&self, form: Form) -> Option<Climber> {
        self.whole.matter.climbers.iter().flat_map(|c| c.all).flatten().find(|c| c.form == form)
    }
}
/// What the page reads of its world, on the pool: its seed, its trees' world, those of its trees that can be climbed, the forms' table.
#[derive(Clone)]
pub struct Read {
    pub seed: u32,
    pub world: TreeWorld,
    pub trees: Vec<Tree>,
    /// Whether they are the world's own; one made for the page where it has none.
    pub own: bool,
    pub table: Table,
    /// What its trees' climbers are called, each by its seed.
    pub names: Vec<(u32, Option<Name>)>,
}
/// A world's trees made by the game's own maker from the forms' tables in `saved`, its own or as tried: none where nothing grows.
pub fn read_in(mapped: &world::worlds::Mapped, saved: &Saved) -> Option<Read> {
    let (f, seed) = (&mapped.facts, mapped.facts.seed);
    let made = trees_of_in(&mapped.map, world::numbers::own_forms::forms_of(seed), seed, (&f.env, &f.system, &f.body), saved)?;
    let climbs = world::numbers::names::climbers_of(&made, seed).into_iter().map(|(c, n)| (c.seed, n)).collect();
    let (made, names, places) = named(mapped, made);
    let its = made.species.iter().zip(&made.wholes).zip(names.into_iter().zip(places));
    let mut trees: Vec<Tree> = its.filter(|((s, _), _)| host_of(s.0).is_some()).map(|((_, w), (n, place))| Tree { name: n.plain, place, whole: w.clone() }).collect();
    let own = !trees.is_empty();
    if !own {
        // (None that could be climbed: a broad tree of a warm wood, grown on this world.)
        let place = place_of(25.0, 2.0, 2.5, 0.14, 2.5, 0.2);
        trees.push(Tree { name: "a broad tree of a warm wood".to_string(), place, whole: whole_of(seed, &place, &made.world, Sorted::a(Sort::Broad)) });
    }
    Some(Read { seed, world: made.world, trees, own, table: saved.climbers, names: climbs })
}
impl Read {
    /// The tree a form is first shown on: the first of the world's that carries it, else its first.
    pub fn host(&self, form: usize) -> usize {
        self.trees.iter().position(|t| t.carries(FORMS[form]).is_some()).unwrap_or(0)
    }
    /// A form on a tree of the world: as the world has it where the tree carries it, else as it would be there; `load`: how many of its trees
    /// carry it, a share.
    pub fn climber(&self, form: usize, on: usize) -> Climber {
        let ([least, most], t) = (self.table[form].load, &self.trees[on]);
        // (Its own, never drawn again for its place: a rare kind takes a commoner one's species, with what climbs that one where it stands.)
        t.carries(FORMS[form])
            .unwrap_or_else(|| Climber { load: 0.5 * (least + most), ..Climber::of_in(FORMS[form], self.seed, &t.place, &self.world, &self.table[form]) })
    }
    /// A tree of the world with one form alone on it, all of it or its share.
    pub fn dressed(&self, form: usize, on: usize, all: bool) -> Whole {
        let c = self.climber(form, on);
        let mut whole = self.trees[on].whole.clone();
        whole.matter.climbers = Some(Climbers { all: [Some(if all { Climber { load: LADEN, ..c } } else { c }), None, None] });
        whole
    }
}

pub struct Climbing {
    of: world::worlds::Which,
    reading: Option<Asked<Option<Read>>>,
    /// The forms' table it was last asked to be made from (`Recipes`).
    from: Option<Table>,
    read: Option<Option<Read>>,
    /// None: the first form the world has; the tree none: the form's own (`Read::host`).
    form: Option<usize>,
    on: Option<usize>,
    shown: usize,
    age: usize,
    tree: u32,
    changed: bool,
    frame: bool,
    standing: Standing,
}

impl Page for Climbing {
    fn opened(host: &Host<'_>, kept: Option<&Value>) -> Climbing {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).map(|n| n as usize);
        Climbing {
            of: host.views.world.flown.which(),
            reading: None,
            from: None,
            read: None,
            form: n("form").map(|f| f.min(FORMS.len() - 1)),
            on: n("on"),
            shown: n("shown").unwrap_or(0).min(SHOWN.len() - 1),
            age: n("age").unwrap_or(2).min(6),
            tree: n("tree").unwrap_or(0) as u32,
            changed: true,
            frame: true,
            standing: Standing::default(),
        }
    }
    fn kept(&self) -> Value {
        json!({ "form": self.form, "on": self.on, "shown": self.shown, "age": self.age, "tree": self.tree })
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
            let why = if self.read.is_some() { "nothing grows here" } else { "making its trees…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let its: Vec<&str> = FORMS.iter().filter(|f| r.trees.iter().any(|t| t.carries(**f).is_some())).map(|f| f.name()).collect();
        let its = match (r.own, its.is_empty()) {
            (false, _) => "no tree that could be climbed: each form as it would grow there".to_string(),
            (_, true) => "nothing climbs its trees: each form as it would grow there".to_string(),
            _ => its.join(", "),
        };
        fact(ui, "World", &format!("{name}: {its}"), look::TEXT);
        self.choices(ui, recipes);
        self.told(ui);
        self.standing.measured(ui);
        recipes.ui(ui, host, ("climbers", self.form.unwrap_or(0)), &HELP);
    }
}

impl Climbing {
    /// Answers taken, what changed asked, the view told: never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            *self = Climbing { form: self.form, shown: self.shown, age: self.age, tree: self.tree, ..Climbing::opened(host, None) };
        }
        if let Some(t) = tried.filter(|t| self.from != Some(t.climbers)) {
            self.from = Some(t.climbers);
            let (place, saved) = (host.views.world.flown.over.place().clone(), t.clone());
            self.reading = Some(host.pool.ask(Need::UnderTheFeet, move |_| read_in(&place.mapped, &saved)));
        }
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            let first = r.as_ref().and_then(|r| (0..FORMS.len()).find(|k| r.trees.iter().any(|t| t.carries(FORMS[*k]).is_some())));
            self.form = self.form.or(r.is_some().then_some(first.unwrap_or(0)));
            (self.read, self.reading, self.changed) = (Some(r), None, true);
        }
        let Some(view) = &mut host.views.trees else { return };
        view.stood.turned(self.shown == 2);
        self.standing.beat(view);
        let (Some((r, form, on)), true) = (self.chosen(), self.changed) else { return };
        let (at, chosen) = ((self.age, self.tree), [0, self.age, 0, form][self.shown]);
        let row = match self.shown {
            3 => (0..FORMS.len()).map(|k| Want { at: k, whole: r.dressed(k, on, true), tree: self.tree, age: self.age }).collect(),
            shown => row_of(&r.dressed(form, on, shown != 2), shown, at),
        };
        let gravity = r.world.gravity;
        self.changed = false;
        self.standing.ask((host.pool, view), row, (chosen, gravity, std::mem::take(&mut self.frame)));
    }
    /// What is read, the form chosen and the tree it is on.
    fn chosen(&self) -> Option<(&Read, usize, usize)> {
        let (r, form) = (self.read.as_ref()?.as_ref()?, self.form?);
        Some((r, form, self.on.filter(|k| *k < r.trees.len()).unwrap_or_else(|| r.host(form))))
    }
    fn choices(&mut self, ui: &mut Ui, recipes: &Recipes) {
        look::heading(ui, "In the view");
        let Some((r, form, on)) = self.chosen() else { return };
        let marked = |(k, f): (usize, &Form)| {
            let here = if r.trees.iter().any(|t| t.carries(*f).is_some()) { " · here" } else { "" };
            format!("{}{here}{}", capital(f.name()), if recipes.is_tried(("climbers", k)) { " · tried" } else { "" })
        };
        let names: Vec<String> = FORMS.iter().enumerate().map(marked).collect();
        let trees: Vec<String> = r.trees.iter().map(|t| format!("{}{}", capital(&t.name), if t.carries(FORMS[form]).is_some() { " · carries it" } else { "" })).collect();
        let mut moved = false;
        if let Some(k) = pick(ui, ("climber form", "Form"), &names, form, HELP.part("Climbers: the form")) {
            (self.form, self.on, moved) = (Some(k), None, true);
        }
        if let Some(k) = pick(ui, ("climber tree", "On"), &trees, on, HELP.part("Climbers: on")) {
            (self.on, moved) = (Some(k), true);
        }
        let shown = SHOWN.map(String::from);
        if let Some(k) = pick(ui, ("climber shown", "Shown"), &shown, self.shown, HELP.part("Climbers: shown")) {
            (self.shown, moved) = (k, true);
        }
        if self.shown != 1
            && let Some(k) = pick(ui, ("climber age", "Age"), &ages(), self.age, HELP.part("Age"))
        {
            (self.age, moved) = (k, true);
        }
        if let Some(by) = stepped(ui, "Tree", &format!("{}", self.tree + 1), HELP.part("Tree")) {
            (self.tree, moved) = (self.tree.saturating_add_signed(by as i32), true);
        }
        if moved {
            (self.changed, self.frame) = (true, true);
        }
    }
    /// The climber chosen, as its world draws it.
    fn told(&self, ui: &mut Ui) {
        let Some((r, form, on)) = self.chosen() else { return };
        let (c, here) = (r.climber(form, on), r.trees[on].carries(FORMS[form]).is_some());
        look::heading(ui, "The climber");
        fact(ui, "Of", if here { "this world's own, on this tree" } else { "made on this world, for this tree" }, look::TEXT);
        // (A tree's own roots have no name but its.)
        let name = if here { r.names.iter().find(|n| n.0 == c.seed).and_then(|n| n.1.clone()) } else { forms::names::climbers::names_of(&[&c], r.seed).pop().flatten() };
        names_facts(name.as_ref()).iter().for_each(|(what, n)| fact(ui, what, n, look::TEXT));
        fact(ui, "Trees with it", &format!("{:.0} % of them carry some", 100.0 * c.load), look::TEXT);
        if c.girth > 0.0 {
            fact(ui, "Its stem", &format!("{:.1} cm thick at the most", 200.0 * c.girth), look::TEXT);
        }
        if c.many > 0.0 {
            fact(ui, "How many", &format!("{:.0} on the most laden tree", c.many), look::TEXT);
        }
        if c.long > 0.0 {
            fact(ui, "Long", &format!("{:.2} m", c.long), look::TEXT);
        }
        if !FORMS[form].leafless() {
            fact(ui, "Its leaves", if c.falls { "gone with its tree's" } else { "green all year" }, look::TEXT);
        }
    }
}
