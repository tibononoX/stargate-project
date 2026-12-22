//! The Nature Viewer, its trees' page (named the Tree viewer till the owner, 2026-12-22: "make it part of the tree viewer, that we can rename
//! "Nature Viewer" from now on"; its grass's page: `families::grass`). The trees (docs/ascended-editor-plan/01-the-tree-viewer.md), a viewer only (W12): the world's own species as the Rust game grows
//! them, by kind, at its seven ages, any tree of one by its number; its 23 numbers tried live and forgotten at "Back to its own" (Q3, the
//! owner, 2026-12-22: tried, never saved); each tree grown on the pool once a change has rested, its facts measured from what was made. Shown
//! in a view of its own (`crate::views`; the owner, 2026-12-22: "in its own render window, showing a patch of forest with options to view
//! trees, like the current webgl does"): one tree, its ages, twelve of it or the world's species in rows in a glade of a patch of the world's
//! woods, or the patch itself as the game stands it. It writes nothing anywhere the game reads.
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use forms::age::AGES;
use forms::mesh::packed::Packed;
use forms::species::{Genes, Whole};
use ui::help::{Key, Page, Part, Verb};
use ui::look;
use world::numbers::trees::WorldTrees;

use crate::orbit::Aim;
use crate::tab::{Group, Host, Tab};

/// A change is grown once it has rested so long.
const REST: Duration = Duration::from_millis(180);
/// The world's own trees left out so far round them, m, while cleared.
const CLEARING: f64 = 30.0;
/// In a patch, the eye stands in it as the web's tree maker's does: round, down, how far off, how high over the ground it looks, radians and m.
const IN_PATCH: Aim = Aim { at: [0.0, 0.0], high: 5.2, round: 0.7, lift: -0.12, far: 30.0 };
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

/// One tree of `whole`, by its number, at an age: grown and meshed as the game's pool grows them (`desk::pool`), measured, packed for the card.
pub fn grown(whole: &Whole, tree: u32, age: usize) -> (Facts, Packed) {
    let from = Instant::now();
    let made = forms::mesh::tree::made(whole, tree, AGES[age.min(AGES.len() - 1)]);
    let took = from.elapsed().as_secs_f64() * 1000.0;
    let corners = forms::mesh::STRIDE * 3;
    let facts = Facts { tall: made.tall, foot: made.foot, tries: made.tries, triangles: [made.tree.full.len() / corners, made.tree.mid.len() / corners], took };
    (facts, made.packed())
}

/// What is shown in the view: one tree, its seven ages in a row, twelve trees of its species, each of the world's species, or a patch of
/// the world's woods (as the web's tree maker shows them).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shows {
    One,
    Ages,
    Twelve,
    Species,
    Patch,
}
impl Shows {
    pub const ALL: [Shows; 5] = [Shows::One, Shows::Ages, Shows::Twelve, Shows::Species, Shows::Patch];
    pub fn name(self) -> &'static str {
        match self {
            Shows::One => "One tree",
            Shows::Ages => "Its seven ages",
            Shows::Twelve => "Twelve of it",
            Shows::Species => "The world's species",
            Shows::Patch => "A patch of forest",
        }
    }
}

/// Which page the Nature Viewer shows: its trees or its grass.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Trees,
    Grass,
}
impl Side {
    pub const ALL: [Side; 2] = [Side::Trees, Side::Grass];
    pub fn name(self) -> &'static str {
        match self {
            Side::Trees => "Trees",
            Side::Grass => "Grass",
        }
    }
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
    /// The world its species are of: the world's view's, read again when that one opens another (the Worlds tab).
    of: world::worlds::Which,
    world: Option<Asked<Option<WorldTrees>>>,
    trees: Option<Option<WorldTrees>>,
    /// The patches of the world's woods near its gate, the thickest first, as they are counted.
    counting: Option<Asked<Vec<([f64; 2], usize)>>>,
    patches: Vec<([f64; 2], usize)>,
    /// Which of them the view is at.
    patch: usize,
    species: usize,
    age: usize,
    tree: u32,
    shows: Shows,
    /// The world's own trees cleared round them.
    clear: bool,
    /// Its numbers as tried; none, its own.
    tried: Option<Genes>,
    /// The last change, and when: grown once it has rested.
    changed: Option<Instant>,
    /// The eye to be framed on what is shown, once it stands.
    reframe: bool,
    /// What is being grown: its place in the rows, what was asked.
    asked: Vec<(usize, Want, Asked<(Facts, Packed)>)>,
    /// What was last grown of the tree chosen: what was asked, what it measured.
    facts: Option<(Want, Facts)>,
    /// Its page shown, and its grass's, made the first time it is.
    page: Side,
    grass: Option<crate::families::grass::Grasses>,
    grass_kept: Option<serde_json::Value>,
}

impl Trees {
    fn wholes(&self) -> &[Whole] {
        self.trees.as_ref().and_then(Option::as_ref).map_or(&[], |t| &t.wholes[..])
    }
    fn whole(&self) -> Option<&Whole> {
        self.wholes().get(self.species)
    }
    fn want(&self) -> Option<Want> {
        let w = self.whole()?;
        Some(Want { species: self.species, tree: self.tree, age: self.age, genes: self.tried.unwrap_or(w.genes) })
    }
    /// The tree chosen's place in the rows.
    fn chosen(&self) -> usize {
        match self.shows {
            Shows::Ages => self.age,
            Shows::Species => self.species,
            _ => 0,
        }
    }
    /// The rows shown: each tree's place in them and what it is.
    fn row(&self) -> Vec<(usize, Want)> {
        let Some(w) = self.want() else { return Vec::new() };
        match self.shows {
            // (A patch's trees are the world's own: the one chosen grown for its facts alone.)
            Shows::One | Shows::Patch => vec![(0, w)],
            Shows::Ages => (0..AGES.len()).map(|a| (a, Want { age: a, ..w.clone() })).collect(),
            Shows::Twelve => (0..12u32).map(|k| (k as usize, Want { tree: w.tree.wrapping_add(k), ..w.clone() })).collect(),
            Shows::Species => (0..self.wholes().len().min(crate::stood::SLOTS))
                .map(|k| (k, if k == self.species { w.clone() } else { Want { species: k, genes: self.wholes()[k].genes, ..w.clone() } }))
                .collect(),
        }
    }
    fn change(&mut self) {
        self.changed = Some(Instant::now());
    }
    /// Shown otherwise, or elsewhere: the eye framed on it again.
    fn moved(&mut self) {
        self.reframe = true;
        self.change();
    }

    /// Answers taken (the models to the view), and what has rested asked: never waits.
    fn beat(&mut self, pool: &base::jobs::Pool, view: &mut crate::view::View) {
        if let Some(a) = &mut self.world
            && let State::Done(t) = a.take()
        {
            (self.trees, self.world) = (Some(t), None);
            self.moved();
        }
        if let Some(a) = &mut self.counting
            && let State::Done(p) = a.take()
        {
            (self.patches, self.counting) = (p, None);
            self.moved();
        }
        let chosen = self.chosen();
        let mut k = 0;
        while k < self.asked.len() {
            match self.asked[k].2.take() {
                State::Waiting => k += 1,
                State::Failed => drop(self.asked.swap_remove(k)),
                State::Done((f, p)) => {
                    let (at, want, _) = self.asked.swap_remove(k);
                    if at == chosen {
                        self.facts = Some((want, f));
                    }
                    view.stood.model(at, p);
                }
            }
        }
        let spot = self.patches.get(self.patch).map_or([0.0, 60.0], |p| p.0);
        view.stood.at(spot);
        let rows = self.shows != Shows::Patch;
        view.stood.clear_round(if self.clear && rows { CLEARING } else { 0.0 });
        if !(self.changed.is_some_and(|t| t.elapsed() >= REST) && self.whole().is_some() && self.counting.is_none()) {
            return;
        }
        self.changed = None;
        let row = self.row();
        view.stood.stand(&if rows { row.iter().map(|(k, _)| *k).collect() } else { Vec::new() });
        if std::mem::take(&mut self.reframe) {
            match (rows, &mut view.orbit) {
                (true, _) => view.stood.reframe(),
                (false, Some(o)) => o.asked = Aim { at: spot, ..IN_PATCH },
                (false, None) => {}
            }
        }
        // (New asks drop those before: an `Asked` dropped is not begun, or told it is not wanted.)
        let wholes = self.wholes().to_vec();
        self.asked = row
            .into_iter()
            .filter_map(|(k, want)| {
                let mut whole = wholes.get(want.species)?.clone();
                whole.genes = want.genes;
                let (tree, age) = (want.tree, want.age);
                let need = if k == chosen { Need::UnderTheFeet } else { Need::Ahead };
                Some((k, want, pool.ask(need, move |_| grown(&whole, tree, age))))
            })
            .collect();
    }
}

impl Tab for Trees {
    const NAME: &'static str = "Nature Viewer";
    const WAS: &'static [&'static str] = &["Tree viewer"];
    const GROUP: Group = Group::Families;
    const HELP: Page = Page {
        about: "The world's own trees and grass as the Rust game makes them, in a view of their own, and what a change does to them. A viewer: nothing it does is saved.",
        parts: &[
            Part { name: "The world", does: "The world the view runs; its species, one a kind it fills (oak, spruce, palm...), as its numbers choose them." },
            Part { name: "Species", does: "Which of the world's species: its kind, its seed." },
            Part { name: "Age", does: "Young, half-grown, grown, old, ancient, dead, ancient dead: the seven ages every tree of the game has." },
            Part { name: "Tree", does: "Which tree of the species, by its number: each grows its own way from it." },
            Part {
                name: "Shown",
                does: "One tree, its seven ages, twelve of it or each of the world's species, in rows in a glade of a patch of the world's woods; or the patch itself, its trees stood by the game's rule. In the world's light; the world's own trees cleared round the rows, or not.",
            },
            Part { name: "Patch", does: "Which patch of the world's woods near its gate the view is in: the thickest first, each 160 m from the others at least." },
            Part { name: "Its numbers", does: "Its species' numbers, tried from a quarter to four times its own: grown at once, never saved; amber while tried." },
            Part {
                name: "Measured",
                does: "From the tree grown: how high, its trunk at its foot, the tries its check took, its triangles in full and at the middle level, the time to grow it.",
            },
            Part { name: "Page", does: "Its trees or its grass: what the viewer shows and tries, in the same view." },
            Part {
                name: "Grass: the kind",
                does: "One of the world's own kinds of grass, made from its places, its seed and its gravity (16 at most): its form, its path, its height, what it was made for and where it grows (each cover by the summers it takes, and under which trees).",
            },
            Part {
                name: "Grass: its pictures",
                does: "Its 32 far pictures, painted from its numbers and its own seed: a row for each of the four sorts of card, eight of each, coloured as the cards are. Seen far off: how much of its ground's colour and of straw the land shows of it, at three slants, measured on them.",
            },
            Part {
                name: "Grass: where it grows",
                does: "Places of the world's map where it grows, the middles of its stretches first, some 290 km apart: the view goes there, down in it, at 15:00 there.",
            },
            Part { name: "Grass: in the view", does: "It alone on every cover, or among the world's other kinds as they grow; the view sent where it grows again." },
            Part {
                name: "Grass: its numbers",
                does: "Its numbers tried within the ranges every kind is drawn in, or another seed of it: painted and shown in the view at once, never saved; amber while tried.",
            },
        ],
        keys: &[
            Key { key: "Mouse", verb: Verb::Hold, does: "In its view: turn round" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
            Key { key: "W A S D", verb: Verb::Press, does: "In its view: move over the ground; the arrows turn" },
            Key { key: "Back to its own", verb: Verb::Press, does: "Every number tried forgotten" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Trees {
        host.views.want_trees();
        let (world, counting) = Trees::asked(host);
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0);
        let shows = Shows::ALL.into_iter().find(|s| kept.and_then(|v| v.get("shows")?.as_str()) == Some(s.name())).unwrap_or(Shows::Ages);
        Trees {
            of: host.views.world.flown.which(),
            world,
            trees: None,
            counting,
            patches: Vec::new(),
            patch: n("patch") as usize,
            species: n("species") as usize,
            age: n("age").min(6) as usize,
            tree: n("tree") as u32,
            shows,
            clear: kept.and_then(|v| v.get("clear")?.as_bool()).unwrap_or(true),
            tried: None,
            changed: None,
            reframe: true,
            asked: Vec::new(),
            facts: None,
            page: Side::ALL.into_iter().find(|p| kept.and_then(|v| v.get("page")?.as_str()) == Some(p.name())).unwrap_or(Side::Trees),
            grass: None,
            grass_kept: kept.and_then(|v| v.get("grass")).cloned(),
        }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        let grass = self.grass.as_ref().map(crate::families::grass::Grasses::kept).or_else(|| self.grass_kept.clone());
        Some(
            serde_json::json!({ "species": self.species, "age": self.age, "tree": self.tree, "shows": self.shows.name(), "clear": self.clear, "patch": self.patch, "page": self.page.name(), "grass": grass }),
        )
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.followed(host);
        if self.paged(ui, host) {
            return;
        }
        if let Some(view) = &mut host.views.trees {
            self.beat(host.pool, view);
        }
        if !self.asked.is_empty() || self.changed.is_some() || self.world.is_some() || self.counting.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        if host.views.shown != crate::views::Shown::Nature {
            ui.horizontal(|ui| {
                if look::button(ui, "Show its view", true, false).clicked() {
                    host.views.want_trees();
                }
            });
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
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
        let label = format!("{:?} · seed {}", trees.species[self.species].0, trees.wholes.get(self.species).map_or(0, |w| w.seed));
        self.shown(ui);
        look::heading(ui, "The trees");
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
    /// The page chosen; the grass's shown if it is (true). Its trees' rows let go of while the grass is shown, stood again as they come back.
    fn paged(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) -> bool {
        let mut to = None;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("nature page").selected_text(self.page.name()).width(ui.available_width() - 2.0 * look::UNIT).height(24.0 * look::UNIT).show_ui(
                ui,
                |ui| {
                    for p in Side::ALL {
                        if ui.selectable_label(p == self.page, p.name()).clicked() && p != self.page {
                            to = Some(p);
                        }
                    }
                },
            );
            look::help(ui, Trees::HELP.part("Page"));
        });
        if let Some(p) = to {
            self.page = p;
            if let Some(view) = &mut host.views.trees {
                view.stood.stand(&[]);
                view.stood.clear_round(0.0);
            }
            if p == Side::Trees {
                self.moved();
            }
        }
        if self.page != Side::Grass {
            return false;
        }
        if host.views.shown != crate::views::Shown::Nature {
            ui.horizontal(|ui| {
                if look::button(ui, "Show its view", true, false).clicked() {
                    host.views.want_trees();
                }
            });
        }
        let kept = self.grass_kept.take();
        let grass = self.grass.get_or_insert_with(|| crate::families::grass::Grasses::opened(host, kept.as_ref()));
        grass.ui(ui, host, &Trees::HELP);
        true
    }
    /// The world's species and its patches near its gate, asked of the pool.
    fn asked(host: &Host<'_>) -> (Option<Asked<Option<WorldTrees>>>, Option<Asked<Vec<([f64; 2], usize)>>>) {
        let place = host.views.world.flown.over.place().clone();
        let (p, q) = (place.clone(), place);
        (Some(host.pool.ask(Need::Ahead, move |_| p.mapped.trees())), Some(host.pool.ask(Need::Ahead, move |_| crate::families::patch::patches(&q))))
    }
    /// Another world opened in the world's view: its species read again, its patches counted again, its own view made again of it.
    fn followed(&mut self, host: &mut Host<'_>) {
        let now = host.views.world.flown.which();
        if now == self.of {
            return;
        }
        (self.world, self.counting) = Trees::asked(host);
        (self.of, self.trees, self.patches, self.patch, self.species, self.tried, self.facts) = (now, None, Vec::new(), 0, 0, None, None);
        self.asked.clear();
        self.reframe = true;
        host.views.trees = None;
        host.views.wanted = true;
    }
    /// What the view shows, the patch it is in, and the world's own trees round the rows.
    fn shown(&mut self, ui: &mut egui::Ui) {
        look::heading(ui, "Shown");
        ui.horizontal_wrapped(|ui| {
            for s in Shows::ALL {
                if look::button(ui, s.name(), true, self.shows == s).clicked() && self.shows != s {
                    self.shows = s;
                    self.moved();
                }
            }
            look::help(ui, Trees::HELP.part("Shown"));
        });
        let many = self.patches.len();
        let words = match self.patches.get(self.patch) {
            Some(([x, z], n)) => format!("{} of {many}: {n} trees, {:.0} m from the gate", self.patch + 1, x.hypot(*z)),
            None if self.counting.is_some() => "counting the woods…".into(),
            None => "none near the gate".into(),
        };
        if let Some(by) = stepper(ui, "Patch", &words, Trees::HELP.part("Patch"))
            && many > 0
        {
            self.patch = (self.patch + many).wrapping_add_signed(by) % many;
            self.moved();
        }
        if self.shows != Shows::Patch {
            ui.horizontal_wrapped(|ui| {
                if look::button(ui, "The world's trees cleared", true, self.clear).clicked() {
                    self.clear = !self.clear;
                }
            });
        }
    }

    fn measured(&self, ui: &mut egui::Ui) {
        look::heading(ui, "Measured");
        let Some((want, f)) = &self.facts else {
            row(ui, "Growing…", "", look::AMBER);
            return;
        };
        let chosen = self.row().into_iter().find(|(k, _)| *k == self.chosen()).map(|(_, w)| w);
        let fresh = chosen.as_ref() == Some(want) && !self.asked.iter().any(|(k, ..)| *k == self.chosen());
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
            look::help(ui, Trees::HELP.part("Its numbers"));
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
