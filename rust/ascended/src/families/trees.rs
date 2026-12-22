//! The Tree viewer (docs/ascended-editor-plan/01-the-tree-viewer.md), a viewer only (W12): the world's own species as the Rust game grows
//! them, by kind, at its seven ages, any tree of one by its number; its 23 numbers tried live and forgotten at "Back to its own" (Q3, the
//! owner, 2026-12-22: tried, never saved); each tree grown on the pool once a change has rested, its facts measured from what was made. It
//! writes nothing anywhere the game reads.
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use forms::age::AGES;
use forms::species::{Genes, Whole};
use ui::help::{Key, Page, Part, Verb};
use ui::look;
use world::numbers::trees::WorldTrees;

use crate::tab::{Group, Host, Tab};

/// A change is grown once it has rested so long.
const REST: Duration = Duration::from_millis(180);
/// A try reaches from a quarter to four times its own number.
const TRIED: [f64; 2] = [0.25, 4.0];

/// The numbers of a species tried by a bar, by name, each read and set (its 23 but `stems`, a whole number).
pub const GENES: [(&str, fn(&mut Genes) -> &mut f64); 22] = [
    ("tall", |g| &mut g.tall),
    ("wide", |g| &mut g.wide),
    ("base", |g| &mut g.base),
    ("foot", |g| &mut g.foot),
    ("widest", |g| &mut g.widest),
    ("under", |g| &mut g.under),
    ("over", |g| &mut g.over),
    ("flat", |g| &mut g.flat),
    ("lead", |g| &mut g.lead),
    ("angle", |g| &mut g.angle),
    ("space", |g| &mut g.space),
    ("rise", |g| &mut g.rise),
    ("rise side", |g| &mut g.rise_side),
    ("shed", |g| &mut g.shed),
    ("bottle", |g| &mut g.bottle),
    ("stilts", |g| &mut g.stilts),
    ("planks", |g| &mut g.planks),
    ("wander", |g| &mut g.wander),
    ("crook", |g| &mut g.crook),
    ("lop", |g| &mut g.lop),
    ("years", |g| &mut g.years),
    ("vigour", |g| &mut g.vigour),
];

/// What a tree made measures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    /// How high it stands, m; its trunk's radius at its foot, m.
    pub tall: f64,
    pub foot: f64,
    /// How many tries its check took.
    pub tries: u32,
    /// Its triangles in full and at the middle level.
    pub triangles: [usize; 2],
    /// How long it took to grow and mesh, one thread, ms.
    pub took: f64,
}

/// One tree of `whole`, by its number, at an age: grown and meshed as the game's pool grows them (`desk::pool`), measured.
pub fn grown(whole: &Whole, tree: u32, age: usize) -> Facts {
    let from = Instant::now();
    let made = forms::mesh::tree::made(whole, tree, AGES[age.min(AGES.len() - 1)]);
    let took = from.elapsed().as_secs_f64() * 1000.0;
    let corners = forms::mesh::STRIDE * 3;
    Facts { tall: made.tall, foot: made.foot, tries: made.tries, triangles: [made.tree.full.len() / corners, made.tree.mid.len() / corners], took }
}

/// What is asked of the pool: the species, the tree, its age, its numbers as tried.
#[derive(Clone, Debug, PartialEq)]
struct Want {
    species: usize,
    tree: u32,
    age: usize,
    genes: Genes,
}

pub struct Trees {
    world: Option<Asked<Option<WorldTrees>>>,
    trees: Option<Option<WorldTrees>>,
    species: usize,
    age: usize,
    tree: u32,
    /// Its numbers as tried; none, its own.
    tried: Option<Genes>,
    /// The last change, and when: grown once it has rested.
    changed: Option<Instant>,
    asked: Option<(Want, Asked<Facts>)>,
    /// What was last grown: what was asked, what it measured.
    facts: Option<(Want, Facts)>,
}

impl Trees {
    fn whole(&self) -> Option<&Whole> {
        self.trees.as_ref()?.as_ref()?.wholes.get(self.species)
    }
    fn want(&self) -> Option<Want> {
        let w = self.whole()?;
        Some(Want { species: self.species, tree: self.tree, age: self.age, genes: self.tried.unwrap_or(w.genes) })
    }
    fn change(&mut self) {
        self.changed = Some(Instant::now());
    }

    /// Answers taken, and what has rested asked: never waits.
    fn beat(&mut self, pool: &base::jobs::Pool) {
        if let Some(a) = &mut self.world
            && let State::Done(t) = a.take()
        {
            (self.trees, self.world) = (Some(t), None);
            self.change();
        }
        if let Some((want, a)) = &mut self.asked {
            match a.take() {
                State::Done(f) => {
                    self.facts = Some((want.clone(), f));
                    self.asked = None;
                }
                State::Failed => self.asked = None,
                State::Waiting => {}
            }
        }
        if self.changed.is_some_and(|t| t.elapsed() >= REST)
            && let (Some(want), Some(whole)) = (self.want(), self.whole().cloned())
        {
            self.changed = None;
            let mut whole = whole;
            whole.genes = want.genes;
            let (tree, age) = (want.tree, want.age);
            // (A new ask drops the one before: an `Asked` dropped is not begun, or told it is not wanted.)
            self.asked = Some((want, pool.ask(Need::UnderTheFeet, move |_| grown(&whole, tree, age))));
        }
    }
}

impl Tab for Trees {
    const NAME: &'static str = "Tree viewer";
    const GROUP: Group = Group::Families;
    const HELP: Page = Page {
        about: "The world's own trees as the Rust game grows them, and what a change does to them. A viewer: nothing it does is saved.",
        parts: &[
            Part { name: "The world", does: "The world the view runs; its species, one a kind it fills (oak, spruce, palm...), as its numbers choose them." },
            Part { name: "Species", does: "Which of the world's species: its kind, its seed." },
            Part { name: "Age", does: "Young, half-grown, grown, old, ancient, dead, ancient dead: the seven ages every tree of the game has." },
            Part { name: "Tree", does: "Which tree of the species, by its number: each grows its own way from it." },
            Part { name: "Its numbers", does: "Its species' numbers, tried from a quarter to four times its own: grown at once, never saved; amber while tried." },
            Part {
                name: "Measured",
                does: "From the tree grown: how high, its trunk at its foot, the tries its check took, its triangles in full and at the middle level, the time to grow it.",
            },
        ],
        keys: &[Key { key: "Back to its own", verb: Verb::Press, does: "Every number tried forgotten" }],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Trees {
        let place = host.view.flown.over.place().clone();
        let world = Some(host.pool.ask(Need::Ahead, move |_| place.mapped.trees()));
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0);
        Trees { world, trees: None, species: n("species") as usize, age: n("age").min(6) as usize, tree: n("tree") as u32, tried: None, changed: None, asked: None, facts: None }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({ "species": self.species, "age": self.age, "tree": self.tree }))
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.beat(host.pool);
        if self.asked.is_some() || self.changed.is_some() || self.world.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.view.here().world;
        let Some(Some(trees)) = &self.trees else {
            let why = if self.trees.is_some() { "no trees: nothing grows here" } else { "reading its species…" };
            row(ui, &name, why, look::SECOND);
            return;
        };
        let count = trees.species.len();
        row(ui, &name, &format!("{count} species"), look::TEXT);
        if count == 0 {
            return;
        }
        self.species = self.species.min(count - 1);
        let (kind, _) = &trees.species[self.species];
        let seed = trees.wholes.get(self.species).map_or(0, |w| w.seed);
        look::heading(ui, "The trees");
        let label = format!("{kind:?} · seed {seed}");
        if stepper(ui, "Species", &label, Trees::HELP.parts[1].does).map(|by| self.species = (self.species + count).wrapping_add_signed(by) % count).is_some() {
            (self.tried, self.facts) = (None, None);
            self.change();
        }
        ui.horizontal_wrapped(|ui| {
            for (k, a) in AGES.iter().enumerate() {
                if look::button(ui, &format!("{a:?}"), true, self.age == k).clicked() && self.age != k {
                    self.age = k;
                    self.change();
                }
            }
        });
        if let Some(by) = stepper(ui, "Tree", &format!("number {}", self.tree), Trees::HELP.parts[3].does) {
            self.tree = self.tree.wrapping_add_signed(by as i32);
            self.change();
        }
        self.measured(ui);
        self.numbers(ui);
    }
}

impl Trees {
    fn measured(&self, ui: &mut egui::Ui) {
        look::heading(ui, "Measured");
        let Some((want, f)) = &self.facts else {
            row(ui, "Growing…", "", look::AMBER);
            return;
        };
        let fresh = self.want().as_ref() == Some(want) && self.asked.is_none();
        let colour = if fresh { look::CYAN } else { look::AMBER };
        row(ui, "Height", &format!("{:.1} m", f.tall), colour);
        row(ui, "Trunk at its foot", &format!("{:.2} m", f.foot * 2.0), colour);
        row(ui, "Tries of its check", &f.tries.to_string(), colour);
        row(ui, "Triangles", &format!("{} in full, {} middle", f.triangles[0], f.triangles[1]), colour);
        row(ui, "Grown in", &format!("{:.0} ms, one thread", f.took), colour);
        if !fresh {
            row(ui, "Growing…", "", look::AMBER);
        }
    }

    fn numbers(&mut self, ui: &mut egui::Ui) {
        let Some(own) = self.whole().map(|w| w.genes) else { return };
        ui.horizontal(|ui| {
            look::heading(ui, "Its numbers");
        });
        ui.horizontal(|ui| {
            look::help(ui, Trees::HELP.parts[4].does);
            if self.tried.is_some() && look::button(ui, "Back to its own", true, false).clicked() {
                self.tried = None;
                self.change();
            }
        });
        let mut tried = self.tried.unwrap_or(own);
        let mut moved = false;
        for (name, of) in GENES {
            let mut base = own;
            let own_v = *of(&mut base);
            let v = of(&mut tried);
            let changed = (*v - own_v).abs() > 1e-9;
            let words = format!("{name}  {:.3}{}", *v, if changed { format!("  (its own {own_v:.3})") } else { String::new() });
            ui.label(egui::RichText::new(words).font(look::read(0.85)).color(if changed { look::AMBER } else { look::TEXT }));
            let (lo, hi) = if own_v.abs() > 1e-9 { (own_v * TRIED[0], own_v * TRIED[1]) } else { (0.0, 1.0) };
            let (lo, hi) = (lo.min(hi), lo.max(hi));
            let share = ((*v - lo) / (hi - lo)).clamp(0.0, 1.0);
            if let Some(s) = crate::editor::light::bar(ui, Some(share)) {
                *v = lo + s * (hi - lo);
                moved = true;
            }
        }
        if moved {
            self.tried = Some(tried);
            self.change();
        }
    }
}

fn row(ui: &mut egui::Ui, name: &str, value: &str, colour: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(name).font(look::read(0.9)).color(look::SECOND));
        ui.label(egui::RichText::new(value).font(look::strong(0.95)).color(colour));
    });
}

/// A row with ‹ ›: its name, what it shows, its "?". Gives -1 or 1 when stepped.
fn stepper(ui: &mut egui::Ui, name: &str, shown: &str, help: &str) -> Option<isize> {
    let mut by = None;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(name).font(look::read(0.9)).color(look::SECOND));
        if look::button(ui, "‹", true, false).clicked() {
            by = Some(-1);
        }
        ui.label(egui::RichText::new(shown).font(look::strong(0.95)).color(look::CYAN));
        if look::button(ui, "›", true, false).clicked() {
            by = Some(1);
        }
        look::help(ui, help);
    });
    by
}
