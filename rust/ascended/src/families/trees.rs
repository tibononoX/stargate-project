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

use crate::families::rows::{REACHES, buttons, fact, number, pick, stepped, ticks, words};
use crate::orbit::Aim;
use crate::tab::{Group, Host, Tab};
use crate::view::Grown;

/// A change is grown once it has rested so long.
const REST: Duration = Duration::from_millis(180);
/// The world's own trees left out so far round them, m, while cleared.
const CLEARING: f64 = 30.0;
/// In a patch, the eye stands in it as the web's tree maker's does: round, down, how far off, how high over the ground it looks, radians and m.
const IN_PATCH: Aim = Aim { at: [0.0, 0.0], high: 5.2, round: 0.7, lift: -0.12, far: 30.0 };
/// Round the rows: the world's own trees and things.
const AROUND: [&str; 3] = ["Nothing: the rows alone", "The world's trees, cleared round them", "The world's trees, standing"];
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
    /// Round the rows, the world's own trees and things: none (the rows alone), cleared round them, or standing (`AROUND`).
    around: usize,
    /// In a patch of forest, which of the world's own grow (its boxes).
    grown: Grown,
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
    /// How much of the world round the spot its view draws (`rows::REACHES`); its sections open: measured, its numbers.
    reach: usize,
    open: [bool; 2],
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
        view.stood.clear_round(if self.around == 1 && rows { CLEARING } else { 0.0 });
        view.grown = match (rows, self.around) {
            (false, _) => self.grown,
            (true, 0) => Grown::NONE,
            (true, _) => Grown::ALL,
        };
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
                does: "One tree, its seven ages, twelve of it or each of the world's species, in rows in the middle of the patch (alone, or among the world's trees: Round them); or a patch of the world's woods itself, its trees stood by the game's rule. In the world's light.",
            },
            Part {
                name: "Grown in it",
                does: "In a patch of forest, which of the world's own grow in the view: its trees, its grass, today's rocks and small plants (to be replaced). Those to come, faint, as each family is made.",
            },
            Part {
                name: "Round them",
                does: "Round one tree, its ages, twelve of it or the species: nothing but the ground (the rows alone); the world's own trees and things cleared 30 m round them; or standing as the game stands them.",
            },
            Part { name: "Patch", does: "Which patch of the world's woods near its gate the view is in: the thickest first, each 160 m from the others at least." },
            Part { name: "Its numbers", does: "Its species' numbers, tried from a quarter to four times its own: grown at once, never saved; amber while tried." },
            Part {
                name: "Measured",
                does: "From the tree grown: how high, its trunk at its foot, the tries its check took, its triangles in full and at the middle level, the time to grow it.",
            },
            Part { name: "Page", does: "Its trees or its grass: what the viewer shows and tries, in the same view." },
            Part {
                name: "Patch size",
                does: "How much of the world round the spot its view draws, by how wide it is across: past it, and where its sky would be, a plain backdrop, as the web's tree maker has it; or the whole world, to its horizon.",
            },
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
            around: kept.and_then(|v| v.get("around")?.as_u64()).map_or(0, |a| (a as usize).min(AROUND.len() - 1)),
            grown: kept.and_then(|v| serde_json::from_value::<[bool; 3]>(v.get("grown")?.clone()).ok()).map_or(Grown::ALL, |[trees, grass, things]| Grown { trees, grass, things }),
            tried: None,
            changed: None,
            reframe: true,
            asked: Vec::new(),
            facts: None,
            reach: kept.and_then(|v| v.get("reach")?.as_u64()).map_or(3, |r| (r as usize).min(REACHES.len() - 1)),
            open: kept.and_then(|v| serde_json::from_value(v.get("open")?.clone()).ok()).unwrap_or([true; 2]),
            page: Side::ALL.into_iter().find(|p| kept.and_then(|v| v.get("page")?.as_str()) == Some(p.name())).unwrap_or(Side::Trees),
            grass: None,
            grass_kept: kept.and_then(|v| v.get("grass")).cloned(),
        }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        let grass = self.grass.as_ref().map(crate::families::grass::Grasses::kept).or_else(|| self.grass_kept.clone());
        Some(
            serde_json::json!({ "species": self.species, "age": self.age, "tree": self.tree, "shows": self.shows.name(), "around": self.around, "grown": [self.grown.trees, self.grown.grass, self.grown.things], "patch": self.patch, "page": self.page.name(), "grass": grass, "reach": self.reach, "open": self.open }),
        )
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.followed(host);
        if self.paged(ui, host) {
            return;
        }
        if let Some(view) = &mut host.views.trees {
            view.reach = REACHES[self.reach].1;
            self.beat(host.pool, view);
        }
        if !self.asked.is_empty() || self.changed.is_some() || self.world.is_some() || self.counting.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(trees)) = &self.trees else {
            let why = if self.trees.is_some() { "no trees: nothing grows here" } else { "reading its species…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let count = trees.species.len();
        fact(ui, "World", &format!("{name}, {count} species"), look::TEXT);
        if count == 0 {
            return;
        }
        let names: Vec<String> = trees.species.iter().zip(&trees.wholes).map(|((kind, _), w)| format!("{} · seed {}", words(&format!("{kind:?}")), w.seed)).collect();
        self.species = self.species.min(count - 1);
        self.shown(ui);
        self.tree(ui, &names);
        self.measured(ui);
        self.numbers(ui);
    }
}

impl Trees {
    /// The page chosen; the grass's shown if it is (true). Its trees' rows let go of while the grass is shown, stood again as they come back.
    fn paged(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) -> bool {
        let pages: Vec<String> = Side::ALL.iter().map(|p| p.name().to_string()).collect();
        let at = Side::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        if let Some(k) = pick(ui, ("nature page", "Page"), &pages, at, Trees::HELP.part("Page")) {
            self.page = Side::ALL[k];
            if let Some(view) = &mut host.views.trees {
                view.stood.stand(&[]);
                view.stood.clear_round(0.0);
            }
            if self.page == Side::Trees {
                self.moved();
            }
        }
        if host.views.shown != crate::views::Shown::Nature {
            buttons(ui, |ui| {
                if look::button(ui, "Show its view", true, false).clicked() {
                    host.views.want_trees();
                }
            });
        }
        if self.page != Side::Grass {
            return false;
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
    /// What the view shows, the patch it is in, how much of the world round it, and the world's own trees round the rows.
    fn shown(&mut self, ui: &mut egui::Ui) {
        look::heading(ui, "In the view");
        let shows: Vec<String> = Shows::ALL.iter().map(|s| s.name().to_string()).collect();
        let at = Shows::ALL.iter().position(|s| *s == self.shows).unwrap_or(0);
        if let Some(k) = pick(ui, ("nature shows", "Shown"), &shows, at, Trees::HELP.part("Shown")) {
            self.shows = Shows::ALL[k];
            self.moved();
        }
        if self.shows == Shows::Patch {
            let mut g = self.grown;
            let mut boxes: [(&str, Option<&mut bool>); 10] = [
                ("Trees", Some(&mut g.trees)),
                ("Grass", Some(&mut g.grass)),
                ("Today's rocks and small plants", Some(&mut g.things)),
                ("Cacti", None),
                ("Bamboo", None),
                ("Mushrooms", None),
                ("Stones", None),
                ("Bushes", None),
                ("Small plants", None),
                ("Vines and lianas", None),
            ];
            if ticks(ui, "Grown in it", &mut boxes, Trees::HELP.part("Grown in it")) {
                self.grown = g;
            }
        }
        let patches: Vec<String> = self.patches.iter().enumerate().map(|(k, ([x, z], n))| format!("{} · {n} trees, {:.0} m from the gate", k + 1, x.hypot(*z))).collect();
        if patches.is_empty() {
            fact(ui, "Patch", if self.counting.is_some() { "counting the woods…" } else { "none near the gate" }, look::SECOND);
        } else if let Some(k) = pick(ui, ("nature patch", "Patch"), &patches, self.patch.min(patches.len() - 1), Trees::HELP.part("Patch")) {
            self.patch = k;
            self.moved();
        }
        let reaches: Vec<String> = REACHES.iter().map(|r| r.0.to_string()).collect();
        if let Some(k) = pick(ui, ("nature reach", "Patch size"), &reaches, self.reach, Trees::HELP.part("Patch size")) {
            self.reach = k;
        }
        if self.shows != Shows::Patch {
            let around: Vec<String> = AROUND.iter().map(|a| a.to_string()).collect();
            if let Some(k) = pick(ui, ("nature around", "Round them"), &around, self.around, Trees::HELP.part("Round them")) {
                self.around = k;
                self.moved();
            }
        }
    }

    /// Which tree: its species, its age, its number.
    fn tree(&mut self, ui: &mut egui::Ui, species: &[String]) {
        look::heading(ui, "The tree");
        if let Some(k) = pick(ui, ("nature species", "Species"), species, self.species, Trees::HELP.part("Species")) {
            (self.species, self.tried, self.facts) = (k, None, None);
            self.change();
        }
        let ages: Vec<String> = AGES.iter().map(|a| words(&format!("{a:?}"))).collect();
        if let Some(k) = pick(ui, ("nature age", "Age"), &ages, self.age, Trees::HELP.part("Age")) {
            self.age = k;
            self.change();
        }
        if let Some(by) = stepped(ui, "Tree", &format!("number {}", self.tree), Trees::HELP.part("Tree")) {
            self.tree = self.tree.wrapping_add_signed(by as i32);
            self.change();
        }
    }

    fn measured(&mut self, ui: &mut egui::Ui) {
        if !look::section(ui, "Measured", &mut self.open[0]) {
            return;
        }
        let Some((want, f)) = &self.facts else {
            fact(ui, "Tree", "growing…", look::AMBER);
            return;
        };
        let chosen = self.row().into_iter().find(|(k, _)| *k == self.chosen()).map(|(_, w)| w);
        let fresh = chosen.as_ref() == Some(want) && !self.asked.iter().any(|(k, ..)| *k == self.chosen());
        let colour = if fresh { look::CYAN } else { look::AMBER };
        fact(ui, "Height", &format!("{:.1} m", f.tall), colour);
        fact(ui, "Trunk at its foot", &format!("{:.2} m across", f.foot * 2.0), colour);
        fact(ui, "Tries of its check", &f.tries.to_string(), colour);
        fact(ui, "Triangles", &format!("{} in full\n{} at the middle level", f.triangles[0], f.triangles[1]), colour);
        fact(ui, "Grown in", &format!("{:.0} ms, one thread", f.took), colour);
        if !fresh {
            fact(ui, "Tree", "growing…", look::AMBER);
        }
    }

    fn numbers(&mut self, ui: &mut egui::Ui) {
        let Some(own) = self.whole().map(|w| w.genes) else { return };
        if !look::section(ui, "Its numbers", &mut self.open[1]) {
            return;
        }
        let mut back = false;
        buttons(ui, |ui| {
            look::help(ui, Trees::HELP.part("Its numbers"));
            back = self.tried.is_some() && look::button(ui, "Back to its own", true, false).clicked();
        });
        if back {
            self.tried = None;
            self.change();
        }
        let mut tried = self.tried.unwrap_or(own);
        let mut moved = false;
        for (name, of) in GENES {
            let mut base = own;
            let own_v = *of(&mut base);
            let v = of(&mut tried);
            let colour = if (*v - own_v).abs() > 1e-9 { look::AMBER } else { look::TEXT };
            let (lo, hi) = if own_v.abs() > 1e-9 { (own_v * TRIED[0], own_v * TRIED[1]) } else { (0.0, 1.0) };
            let (lo, hi) = (lo.min(hi), lo.max(hi));
            let share = ((*v - lo) / (hi - lo)).clamp(0.0, 1.0);
            if let Some(s) = number(ui, name, (&format!("{:.3}", *v), &format!("its own {own_v:.3}"), colour), share) {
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
