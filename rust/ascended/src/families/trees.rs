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
use forms::names::Name;
use forms::place::TreePlace;
use forms::species::{Genes, Whole};
use ui::help::Page;
use ui::look;
use world::numbers::trees::WorldTrees;

use crate::families::rows::{LEVELS, REACHES, buttons, fact, number, pick, stepped, ticks, words};
use crate::orbit::Aim;
use crate::stood::Turn;
use crate::tab::{Group, Host, Tab};
use crate::view::Grown;

/// A world's species read: its trees, their names, the place each grows in.
type Read = (WorldTrees, Vec<Name>, Vec<TreePlace>);
/// A world's species, their names and their places, on the pool; none where nothing grows.
fn read(mapped: &world::worlds::Mapped) -> Option<Read> {
    let trees = mapped.trees()?;
    let seed = mapped.facts.seed;
    let roles = world::numbers::trees::roles_of(&mapped.map, world::numbers::own_forms::forms_of(seed));
    let mean = TreePlace { warmth: [15.0; 4], rain: [1.0; 4], drying: 1.0, wind: 3.0, open: 0.3 };
    let places = trees.species.iter().map(|(kind, _)| roles.iter().find(|(k, _)| k == kind).map_or(mean, |(_, r)| r.place)).collect();
    let names = forms::names::trees::names_of(&trees.wholes.iter().collect::<Vec<_>>(), seed);
    Some((trees, names, places))
}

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
    /// How high it stands, m; its trunk's radius at its foot, m; how far across its crown reaches, m.
    pub tall: f64,
    pub foot: f64,
    pub across: f64,
    /// How many tries its check took.
    pub tries: u32,
    /// Its triangles in full and at the middle level.
    pub triangles: [usize; 2],
    /// How long it took to grow and mesh, one thread, ms.
    pub took: f64,
}

/// One tree of `whole`, by its number, at an age, on a world of so much gravity (g): grown and meshed as the game's pool grows them
/// (`desk::pool`: its broad boughs sagging, `made_in`), measured, packed for the card.
pub fn grown(whole: &Whole, tree: u32, age: usize, gravity: f64) -> (Facts, Packed) {
    let from = Instant::now();
    let made = forms::mesh::tree::made_in(whole, tree, AGES[age.min(AGES.len() - 1)], gravity);
    let took = from.elapsed().as_secs_f64() * 1000.0;
    let corners = forms::mesh::STRIDE * 3;
    let reach = made.tree.full.chunks_exact(forms::mesh::STRIDE).map(|c| f64::from(c[0]).hypot(f64::from(c[2]))).fold(0.0, f64::max);
    let facts =
        Facts { tall: made.tall, foot: made.foot, across: 2.0 * reach, tries: made.tries, triangles: [made.tree.full.len() / corners, made.tree.mid.len() / corners], took };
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
    Biome,
}
impl Shows {
    pub const ALL: [Shows; 6] = [Shows::One, Shows::Ages, Shows::Twelve, Shows::Species, Shows::Patch, Shows::Biome];
    pub fn name(self) -> &'static str {
        match self {
            Shows::One => "One tree",
            Shows::Ages => "Its seven ages",
            Shows::Twelve => "Twelve of it",
            Shows::Species => "The world's species",
            Shows::Patch => "A patch of forest",
            Shows::Biome => "By biome",
        }
    }
    /// The world's own, as the game stands them, not rows.
    pub fn of_the_world(self) -> bool {
        matches!(self, Shows::Patch | Shows::Biome)
    }
}

/// Which page the Nature Viewer shows: its trees or its grass.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Trees,
    Grass,
    Cacti,
}
impl Side {
    pub const ALL: [Side; 3] = [Side::Trees, Side::Grass, Side::Cacti];
    pub fn name(self) -> &'static str {
        match self {
            Side::Trees => "Trees",
            Side::Grass => "Grass",
            Side::Cacti => "Cacti",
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
    world: Option<Asked<Option<Read>>>,
    trees: Option<Option<WorldTrees>>,
    /// Its species' names (`forms::names`), and the place each grows in (its kind's, `roles_of`), in their order.
    names: Vec<Name>,
    places: Vec<TreePlace>,
    /// The year of the species chosen where it grows, made once it is chosen.
    year: Option<(usize, crate::families::year::Year)>,
    /// The patches of the world's woods near its gate, the thickest first, as they are counted.
    counting: Option<Asked<Vec<([f64; 2], usize)>>>,
    patches: Vec<([f64; 2], usize)>,
    /// Which of them the view is at.
    patch: usize,
    /// By biome: the world's biomes (none till they are read), which one, which of its places; when the view was sent there, its hour set
    /// a moment after.
    finding: Option<Asked<Vec<crate::families::biomes::Biome>>>,
    biomes: Option<Vec<crate::families::biomes::Biome>>,
    biome: usize,
    place: usize,
    went: Option<Instant>,
    /// The biome chosen's places as the view goes to them, each its place in the biome's and its trees (`biomes::standing`), and which
    /// biome they are of; counted on the pool.
    standing: Option<(usize, Vec<(usize, usize)>)>,
    counting_trees: Option<(usize, Asked<Vec<(usize, usize)>>)>,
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
    /// What was last grown of each tree of the rows: its place in them, what was asked, what it measured.
    facts: Vec<(usize, Want, Facts)>,
    /// How much of the world round the spot its view draws (`rows::REACHES`); its sections open: its year, the list, its numbers, its measures.
    reach: usize,
    /// The level its trees are drawn at (`rows::LEVELS`).
    level: usize,
    open: [bool; 4],
    /// A patch's measures, when they were taken, how many trees waited for their models.
    measured: Option<(Instant, crate::families::measures::Measures, usize)>,
    /// Its page shown, and its grass's, made the first time it is.
    page: Side,
    grass: Option<crate::families::grass::Grasses>,
    grass_kept: Option<serde_json::Value>,
    cacti: Option<crate::families::cacti::Cacti>,
    cacti_kept: Option<serde_json::Value>,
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
            Shows::One | Shows::Patch | Shows::Biome => vec![(0, w)],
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
            let (trees, names, places) = match t {
                Some((t, n, p)) => (Some(t), n, p),
                None => (None, Vec::new(), Vec::new()),
            };
            (self.trees, self.names, self.places, self.world, self.year) = (Some(trees), names, places, None, None);
            self.moved();
        }
        if let Some(a) = &mut self.counting
            && let State::Done(p) = a.take()
        {
            (self.patches, self.counting) = (p, None);
            self.moved();
        }
        self.biomed(pool, view);
        let chosen = self.chosen();
        let mut k = 0;
        while k < self.asked.len() {
            match self.asked[k].2.take() {
                State::Waiting => k += 1,
                State::Failed => drop(self.asked.swap_remove(k)),
                State::Done((f, p)) => {
                    let (at, want, _) = self.asked.swap_remove(k);
                    // (Dressed as its species, its numbers as tried, for the moment of its year: `stood::Dressed`.)
                    let Some(mut whole) = self.wholes().get(want.species).cloned() else { continue };
                    whole.genes = want.genes;
                    let blossoms = self.trees.as_ref().and_then(Option::as_ref).and_then(|t| t.species.get(want.species)).is_some_and(|s| s.0 as usize == desk::blossom::KIND);
                    view.stood.model(at, p, crate::stood::Dressed { whole, age: AGES[want.age.min(AGES.len() - 1)], blossoms });
                    self.facts.retain(|(k, ..)| *k != at);
                    self.facts.push((at, want, f));
                }
            }
        }
        let spot = self.patches.get(self.patch).map_or([0.0, 60.0], |p| p.0);
        view.stood.at(spot);
        let rows = !self.shows.of_the_world();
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
            let gone = self.gone(view);
            match (rows, self.shows, &mut view.orbit) {
                (true, ..) => view.stood.reframe(),
                (false, Shows::Biome, Some(o)) => {
                    if let Some(way) = gone {
                        o.sent(way, IN_PATCH);
                        self.went = Some(Instant::now());
                    }
                }
                (false, _, Some(o)) => o.home(Aim { at: spot, ..IN_PATCH }),
                (false, _, None) => {}
            }
        }
        // (New asks drop those before: an `Asked` dropped is not begun, or told it is not wanted.)
        let wholes = self.wholes().to_vec();
        let gravity = self.trees.as_ref().and_then(Option::as_ref).map_or(1.0, |t| t.world.gravity);
        self.asked = row
            .into_iter()
            .filter_map(|(k, want)| {
                let mut whole = wholes.get(want.species)?.clone();
                whole.genes = want.genes;
                let (tree, age) = (want.tree, want.age);
                let need = if k == chosen { Need::UnderTheFeet } else { Need::Ahead };
                Some((k, want, pool.ask(need, move |_| grown(&whole, tree, age, gravity))))
            })
            .collect();
    }
}

impl Tab for Trees {
    const NAME: &'static str = "Nature Viewer";
    const WAS: &'static [&'static str] = &["Tree viewer"];
    const GROUP: Group = Group::Families;
    const HELP: Page = crate::families::nature_help::HELP;

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Trees {
        host.views.want_trees();
        let (world, counting) = Trees::asked(host);
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0);
        let shows = Shows::ALL.into_iter().find(|s| kept.and_then(|v| v.get("shows")?.as_str()) == Some(s.name())).unwrap_or(Shows::Ages);
        Trees {
            of: host.views.world.flown.which(),
            world,
            trees: None,
            names: Vec::new(),
            places: Vec::new(),
            year: None,
            counting,
            patches: Vec::new(),
            patch: n("patch") as usize,
            finding: None,
            biomes: None,
            biome: n("biome") as usize,
            place: n("place") as usize,
            went: None,
            standing: None,
            counting_trees: None,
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
            facts: Vec::new(),
            reach: kept.and_then(|v| v.get("reach")?.as_u64()).map_or(3, |r| (r as usize).min(REACHES.len() - 1)),
            level: kept.and_then(|v| v.get("level")?.as_u64()).map_or(0, |l| (l as usize).min(LEVELS.len() - 1)),
            open: kept.and_then(|v| serde_json::from_value(v.get("open")?.clone()).ok()).unwrap_or([true; 4]),
            measured: None,
            page: Side::ALL.into_iter().find(|p| kept.and_then(|v| v.get("page")?.as_str()) == Some(p.name())).unwrap_or(Side::Trees),
            grass: None,
            grass_kept: kept.and_then(|v| v.get("grass")).cloned(),
            cacti: None,
            cacti_kept: kept.and_then(|v| v.get("cacti")).cloned(),
        }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        let grass = self.grass.as_ref().map(crate::families::grass::Grasses::kept).or_else(|| self.grass_kept.clone());
        let cacti = self.cacti.as_ref().map(crate::families::cacti::Cacti::kept).or_else(|| self.cacti_kept.clone());
        Some(
            serde_json::json!({ "species": self.species, "age": self.age, "tree": self.tree, "shows": self.shows.name(), "around": self.around, "grown": [self.grown.trees, self.grown.grass, self.grown.things], "patch": self.patch, "biome": self.biome, "place": self.place, "page": self.page.name(), "grass": grass, "cacti": cacti, "reach": self.reach, "level": self.level, "open": self.open }),
        )
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.followed(host);
        let turn = host.turn(Trees::NAME);
        if turn == Turn::Taken {
            self.moved();
        }
        if self.paged(ui, host, turn) {
            return;
        }
        if let Some(view) = host.views.trees.as_mut().filter(|_| turn != Turn::Anothers || self.trees.is_none()) {
            view.reach = REACHES[self.reach].1;
            view.level = LEVELS[self.level].1;
            self.beat(host.pool, view);
        }
        if !self.asked.is_empty()
            || self.changed.is_some()
            || self.world.is_some()
            || self.counting.is_some()
            || self.finding.is_some()
            || self.counting_trees.is_some()
            || self.went.is_some()
        {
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
        self.species = self.species.min(count - 1);
        let names: Vec<String> = (0..count).map(|k| self.plain(k)).collect();
        self.said(ui);
        self.shown(ui);
        self.tree(ui, &names);
        if let Some(view) = &mut host.views.trees {
            self.year_of(ui, view);
        }
        if let (true, Some(view)) = (self.shows.of_the_world(), &host.views.trees) {
            self.measures(ui, view);
        }
        self.list(ui);
        self.numbers(ui);
    }
}

impl Trees {
    /// The page chosen; the grass's shown if it is (true). Its trees' rows let go of while the grass is shown, stood again as they come back.
    fn paged(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, turn: Turn) -> bool {
        let pages: Vec<String> = Side::ALL.iter().map(|p| p.name().to_string()).collect();
        let at = Side::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        if let Some(k) = pick(ui, ("nature page", "Page"), &pages, at, Trees::HELP.part("Page")) {
            self.page = Side::ALL[k];
            if let Some(view) = &mut host.views.trees {
                view.cleared();
            }
            match (self.page, &mut self.cacti) {
                (Side::Trees, _) => self.moved(),
                (Side::Cacti, Some(c)) => c.moved(),
                _ => {}
            }
        }
        if host.views.shown != crate::views::Shown::Nature {
            buttons(ui, |ui| {
                if look::button(ui, "Show its view", true, false).clicked() {
                    host.views.want_trees();
                }
            });
        }
        if self.page == Side::Cacti {
            let kept = self.cacti_kept.take();
            let cacti = self.cacti.get_or_insert_with(|| crate::families::cacti::Cacti::opened(host, kept.as_ref()));
            cacti.ui(ui, (host, turn), &Trees::HELP);
        }
        if self.page != Side::Grass {
            return self.page == Side::Cacti;
        }
        let kept = self.grass_kept.take();
        let grass = self.grass.get_or_insert_with(|| crate::families::grass::Grasses::opened(host, kept.as_ref()));
        grass.ui(ui, host, &Trees::HELP);
        true
    }
    /// The world's species and its patches near its gate, asked of the pool.
    fn asked(host: &Host<'_>) -> (Option<Asked<Option<Read>>>, Option<Asked<Vec<([f64; 2], usize)>>>) {
        let place = host.views.world.flown.over.place().clone();
        let (p, q) = (place.clone(), place);
        (Some(host.pool.ask(Need::Ahead, move |_| read(&p.mapped))), Some(host.pool.ask(Need::Ahead, move |_| crate::families::patch::patches(&q))))
    }
    /// Another world opened in the world's view: its species read again, its patches counted again, its own view made again of it.
    fn followed(&mut self, host: &mut Host<'_>) {
        let now = host.views.world.flown.which();
        if now == self.of {
            return;
        }
        (self.world, self.counting) = Trees::asked(host);
        (self.of, self.trees, self.patches, self.patch, self.species, self.tried, self.year) = (now, None, Vec::new(), 0, 0, None, None);
        (self.finding, self.biomes, self.biome, self.place, self.standing, self.counting_trees) = (None, None, 0, 0, None, None);
        self.facts.clear();
        self.asked.clear();
        self.reframe = true;
        // (Its view made again of the world now, unless `Views::follow` has made it already.)
        if host.views.trees.as_ref().is_none_or(|t| t.flown.which() != now) {
            host.views.trees = None;
            host.views.wanted = true;
        }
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
        if self.shows.of_the_world() {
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
        if self.shows == Shows::Biome {
            self.biome_of(ui);
        } else {
            self.patch_of(ui);
        }
        let reaches: Vec<String> = REACHES.iter().map(|r| r.0.to_string()).collect();
        if let Some(k) = pick(ui, ("nature reach", "Patch size"), &reaches, self.reach, Trees::HELP.part("Patch size")) {
            self.reach = k;
        }
        let levels: Vec<String> = LEVELS.iter().map(|l| l.0.to_string()).collect();
        if let Some(k) = pick(ui, ("nature level", "Level"), &levels, self.level, Trees::HELP.part("Level")) {
            self.level = k;
        }
        if !self.shows.of_the_world() {
            let around: Vec<String> = AROUND.iter().map(|a| a.to_string()).collect();
            if let Some(k) = pick(ui, ("nature around", "Round them"), &around, self.around, Trees::HELP.part("Round them")) {
                self.around = k;
                self.moved();
            }
        }
    }
    /// Which patch of the woods near the gate.
    fn patch_of(&mut self, ui: &mut egui::Ui) {
        let patches: Vec<String> = self.patches.iter().enumerate().map(|(k, ([x, z], n))| format!("{} · {n} trees, {:.0} m from the gate", k + 1, x.hypot(*z))).collect();
        if patches.is_empty() {
            fact(ui, "Patch", if self.counting.is_some() { "counting the woods…" } else { "none near the gate" }, look::SECOND);
        } else if let Some(k) = pick(ui, ("nature patch", "Patch"), &patches, self.patch.min(patches.len() - 1), Trees::HELP.part("Patch")) {
            self.patch = k;
            self.moved();
        }
    }
    /// By biome: which of the world's biomes, which of its places, and what grows in it.
    fn biome_of(&mut self, ui: &mut egui::Ui) {
        let Some(biomes) = &self.biomes else {
            fact(ui, "Biome", "reading the world's map…", look::SECOND);
            return;
        };
        if biomes.is_empty() {
            fact(ui, "Biome", "none: it has no land", look::SECOND);
            return;
        }
        let names: Vec<String> = biomes.iter().map(|b| format!("{} · {:.1} % of its land", words(&format!("{:?}", b.biome)), 100.0 * b.share)).collect();
        let b = biomes[self.biome.min(biomes.len() - 1)].clone();
        if let Some(k) = pick(ui, ("nature biome", "Biome"), &names, self.biome.min(names.len() - 1), Trees::HELP.part("Biome")) {
            (self.biome, self.place) = (k, 0);
            self.moved();
        }
        match self.standing.as_ref().filter(|s| s.0 == self.biome) {
            None => fact(ui, "Place", "counting its trees…", look::SECOND),
            Some((_, standing)) => {
                let places: Vec<String> = standing
                    .iter()
                    .enumerate()
                    .map(|(k, (at, n))| {
                        let [lat, lon] = b.places[*at];
                        format!("{} · {lat:.1}°, {lon:.1}° · {n} trees", k + 1)
                    })
                    .collect();
                if let Some(k) = pick(ui, ("nature biome place", "Place"), &places, self.place.min(places.len().saturating_sub(1)), Trees::HELP.part("Place")) {
                    self.place = k;
                    self.moved();
                }
            }
        }
        let wooded = match b.wooded {
            w if w >= 1.0 => "a wood".to_string(),
            w if w > 0.0 => format!("{:.0} % a wood", 100.0 * w),
            _ => "none stand in it as a wood".to_string(),
        };
        fact(ui, "Its trees", &wooded, look::TEXT);
        let kinds = |k: &[usize]| k.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ");
        let grass = match (b.grass.is_empty(), b.shade) {
            (true, None) => "none".to_string(),
            (false, None) => format!("kinds {}", kinds(&b.grass)),
            (true, Some(s)) => format!("under its trees {}", s + 1),
            (false, Some(s)) => format!("kinds {}; under its trees {}", kinds(&b.grass), s + 1),
        };
        fact(ui, "Its grass", &grass, look::TEXT);
    }
    /// By biome: the world's biomes asked of the pool the first time, taken once read; the view's hour set where it was sent, a moment after.
    fn biomed(&mut self, pool: &base::jobs::Pool, view: &mut crate::view::View) {
        if self.shows == Shows::Biome && self.biomes.is_none() && self.finding.is_none() {
            let p = view.flown.over.place().clone();
            self.finding = Some(pool.ask(Need::Ahead, move |_| crate::families::biomes::biomes(&p.mapped.map, p.mapped.grass().as_ref(), p.mapped.facts.seed)));
        }
        if let Some(a) = &mut self.finding
            && let State::Done(b) = a.take()
        {
            (self.biomes, self.finding) = (Some(b), None);
        }
        // (The biome chosen's trees counted round each of its places, once it is read, before the view goes there.)
        let k = self.biome.min(self.biomes.as_ref().map_or(0, |b| b.len().saturating_sub(1)));
        if self.shows == Shows::Biome
            && let Some(b) = self.biomes.as_ref().and_then(|b| b.get(k)).cloned()
            && self.standing.as_ref().is_none_or(|s| s.0 != k)
            && self.counting_trees.as_ref().is_none_or(|c| c.0 != k)
        {
            let p = view.flown.over.place().clone();
            self.counting_trees = Some((k, pool.ask(Need::Ahead, move |_| crate::families::biomes::standing(&p, &b))));
        }
        if let Some((k, a)) = &mut self.counting_trees
            && let State::Done(s) = a.take()
        {
            (self.standing, self.counting_trees) = (Some((*k, s)), None);
            self.moved();
        }
        if let Some(t) = self.went
            && t.elapsed() >= crate::families::grass::SETTLED
        {
            view.set_hour(crate::families::grass::HOUR);
            self.went = None;
        }
    }
    /// The place of the biome chosen as a way in the land's frame (as `--at` puts the eye: `families::grass`); none till its biomes are read.
    fn gone(&self, view: &crate::view::View) -> Option<[f64; 3]> {
        let (b, (k, standing)) = (self.biomes.as_ref()?, self.standing.as_ref()?);
        let [lat, lon] = *b.get(*k)?.places.get(standing.get(self.place)?.0)?;
        let p = view.flown.over.place();
        Some(p.globe.from_map(world::other_world::way_on_planet(p.mapped.facts.seed, lat, lon)))
    }

    /// Which tree: its species, its age, its number.
    fn tree(&mut self, ui: &mut egui::Ui, species: &[String]) {
        look::heading(ui, "The tree");
        if let Some(k) = pick(ui, ("nature species", "Species"), species, self.species, Trees::HELP.part("Species")) {
            (self.species, self.tried) = (k, None);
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

    /// A species' plain name; its kind's, while names are read.
    fn plain(&self, k: usize) -> String {
        match (self.names.get(k), &self.trees) {
            (Some(n), _) => n.plain.clone(),
            (None, Some(Some(t))) => t.species.get(k).map_or_else(String::new, |(kind, _)| words(&format!("{kind:?}"))),
            _ => String::new(),
        }
    }

    /// What the world's numbers that are not the Earth's do to the species chosen where it grows.
    fn said(&self, ui: &mut egui::Ui) {
        let (Some(Some(t)), Some(place)) = (&self.trees, self.places.get(self.species)) else { return };
        for s in crate::families::said::said_of(&t.world, place) {
            fact(ui, &s.what, &s.did, look::SECOND);
        }
    }

    /// The species chosen's year where it grows: its time of year, which moves the world's date; its season and its chart.
    fn year_of(&mut self, ui: &mut egui::Ui, view: &mut crate::view::View) {
        let (Some(Some(t)), Some(place)) = (&self.trees, self.places.get(self.species)) else { return };
        if self.year.as_ref().is_none_or(|(k, _)| *k != self.species) {
            self.year = Some((self.species, crate::families::year::Year::of(place, &t.wholes[self.species])));
        }
        if !look::section(ui, "Its year", &mut self.open[0]) {
            return;
        }
        let Some((_, year)) = &self.year else { return };
        let when = view.year();
        if let Some(to) = number(ui, "Time of its year", (&format!("{when:.2}"), "0 its spring, a quarter its summer", look::TEXT), when) {
            view.set_year(to);
        }
        ui.add(egui::Label::new(egui::RichText::new(year.told(when)).font(look::read(0.85)).color(look::SECOND)).wrap());
        crate::families::year::chart(ui, year, when);
        look::help(ui, Trees::HELP.part("Its year"));
    }

    /// The list: each tree shown, its names, what it is, its figures; one clicked chosen.
    fn list(&mut self, ui: &mut egui::Ui) {
        let Some(Some(t)) = &self.trees else { return };
        if !look::section(ui, "The list", &mut self.open[1]) {
            return;
        }
        use crate::families::listed::{Entry, about, figures};
        let rows = self.row();
        let chosen = self.chosen();
        let entries: Vec<Entry> = rows
            .iter()
            .map(|(at, want)| {
                let latin = self.names.get(want.species).map(|n| n.latin.clone()).filter(|_| matches!(self.shows, Shows::One | Shows::Species | Shows::Patch));
                let title = match self.shows {
                    Shows::Ages => words(&format!("{:?}", AGES[want.age])),
                    Shows::Twelve => format!("Tree {}", want.tree),
                    _ => self.plain(want.species),
                };
                let figures = self.facts.iter().find(|(k, w, _)| k == at && w == want).map(|(.., f)| figures(f));
                Entry { title, latin, here: None, about: about(&t.wholes[want.species]), figures, chosen: *at == chosen }
            })
            .collect();
        let Some(k) = crate::families::listed::ui(ui, &entries) else { return };
        let want = &rows[k].1;
        match self.shows {
            Shows::Ages => self.age = want.age,
            Shows::Twelve => self.tree = want.tree,
            Shows::Species => (self.species, self.tried) = (want.species, None),
            Shows::One | Shows::Patch | Shows::Biome => return,
        }
        self.change();
    }

    /// A patch's measures (`families::measures`): its trees as the forest stands them, measured again each second.
    fn measures(&mut self, ui: &mut egui::Ui, view: &crate::view::View) {
        use crate::families::measures::{measured, stands_of};
        if !look::section(ui, "Its measures", &mut self.open[3]) {
            return;
        }
        look::help(ui, Trees::HELP.part("Its measures"));
        if self.measured.as_ref().is_none_or(|(at, ..)| at.elapsed() >= Duration::from_secs(1)) {
            let (stands, waits) = stands_of(view);
            self.measured = Some((Instant::now(), measured(&stands, view.reach.unwrap_or(0.0)), waits));
        }
        let Some(Some(t)) = &self.trees else { return };
        let named = |kind: usize| t.species.iter().position(|(k, _)| *k as usize == kind).map_or_else(|| format!("Kind {kind}"), |k| self.plain(k));
        if let Some((_, m, waits)) = &self.measured {
            crate::families::measures::ui(ui, m, *waits, &named);
        }
    }

    fn numbers(&mut self, ui: &mut egui::Ui) {
        let Some(own) = self.whole().map(|w| w.genes) else { return };
        if !look::section(ui, "Its numbers", &mut self.open[2]) {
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
