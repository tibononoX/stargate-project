//! The Nature Viewer's page of a small family (the bushes, the mushrooms, the small plants, the stones; docs/ascended-editor-plan/04-the-phases.md, A8 to A11):
//! what this world has of it, made by the game's own maker from the forms as tried; any form of it by a dropdown, the world's own kind where it has
//! one, else made on the place it would grow or lie at; one, twelve at the sizes it stands at, or five, each by another seed; its facts; its
//! form's numbers and their Saved under it. A family is one `impl` of `Family`.
use std::sync::Arc;
use std::time::Duration;

use base::jobs::{Asked, Need, State};
use egui::Ui;
use serde_json::{Value, json};
use ui::look;
use world::saved::Saved;
use world::worlds::Mapped;

use crate::families::little::{Little, Show, Stand};
use crate::families::nature::Page;
use crate::families::nature_help::HELP;
use crate::families::recipes::{Recipes, things_of};
use crate::families::rows::{fact, pick, stepped, ticks, words};
use crate::families::standing::{CLEARING, SPOT};
use crate::tab::Host;
use crate::textures::faced::{ROCKS, Want};
use crate::textures::mossed::moss_of;
use crate::view::Grown;

/// A form of a family: its place in the family's list, and in its second one (how a stone came; 0 where there is none).
pub type Which = (usize, usize);
/// So many of a form side by side, each by another seed.
pub const SEEDS: u32 = 5;

/// What a page asks of its family.
pub trait Family: 'static {
    type Kind: Little + PartialEq;
    /// What its kinds are made from on a world, read once.
    type Read: Send + Sync + 'static;
    /// Its forms' numbers, as `Saved` keeps them.
    type Table: Clone + PartialEq + Send + 'static;
    /// Its things in `Saved` (`FAMILIES`); what it is, in words; what is said where a world has none.
    const FAMILY: &'static str;
    const WHAT: &'static str;
    const NONE: &'static str;
    /// Its list's name, and its "?" (`HELP`'s part); a second list's, its things in words.
    const FORM: (&'static str, &'static str);
    const SECOND: Option<(&'static str, &'static str, &'static [&'static str])> = None;
    /// What may be shown of it.
    const SHOWN: &'static [(&'static str, Show)];

    fn read(mapped: &Mapped) -> Self::Read;
    fn table(saved: &Saved) -> &Self::Table;
    /// The world's own, as its maker makes them from `table`.
    fn own(read: &Self::Read, table: &Self::Table) -> Vec<Self::Kind>;
    /// Which form a kind is of.
    fn which(kind: &Self::Kind) -> Which;
    /// One of a form by its seed, where it would grow on the world.
    fn made(read: &Self::Read, table: &Self::Table, which: Which, seed: u32) -> Self::Kind;
    /// What is told of one, in words; its triangles in full and at its middle level, its model made for them (on the pool).
    fn facts(kind: &Self::Kind) -> Vec<(&'static str, String)>;
    fn triangles(kind: &Self::Kind) -> [usize; 2];
    /// What its time of year does to one so far that nothing else on the page says it (`phase`: 0 its spring's equinox).
    fn now(_: &Self::Kind, _phase: f64) -> Option<&'static str> {
        None
    }
    /// Whether paints are proposed for it, and which: its rock's place in `textures::faced::ROCKS`, whether it is worn.
    fn faced(_: &Self::Kind) -> Option<(usize, bool)> {
        None
    }
    /// The most its maker keeps the game's own under.
    const MOST: [usize; 2];
}

/// A form shown: the world's own, which form it is, and so many of it (the world's own first where it has that form, at its first seed).
pub struct Made<K> {
    pub own: Vec<K>,
    pub which: Which,
    pub kinds: Vec<K>,
    /// The first one's facts, its triangles (`Family::triangles`).
    pub facts: Vec<(&'static str, String)>,
    pub triangles: [usize; 2],
}
/// Made from what the world gives and the forms as tried: `asked`, else the world's first; the seeds from `seed` on, 0 the world's own.
pub fn made<F: Family>(read: &F::Read, table: &F::Table, asked: Option<Which>, (world, seed): (u32, u32)) -> Made<F::Kind> {
    let own = F::own(read, table);
    let which = asked.or_else(|| own.first().map(F::which)).unwrap_or_default();
    let its = own.iter().find(|k| F::which(k) == which);
    let kinds: Vec<F::Kind> = (0..SEEDS)
        .map(|i| match (seed.wrapping_add(i), its) {
            (0, Some(k)) => k.clone(),
            (n, _) => F::made(read, table, which, world.wrapping_add(n.wrapping_mul(7919))),
        })
        .collect();
    let (facts, triangles) = (F::facts(&kinds[0]), F::triangles(&kinds[0]));
    Made { own, which, kinds, facts, triangles }
}

pub struct Small<F: Family> {
    of: world::worlds::Which,
    reading: Option<Asked<F::Read>>,
    read: Option<Arc<F::Read>>,
    /// The forms' numbers it was last made from (`Recipes`).
    from: Option<F::Table>,
    making: Option<Asked<Made<F::Kind>>>,
    own: Option<Vec<F::Kind>>,
    facts: Vec<(&'static str, String)>,
    triangles: [usize; 2],
    /// None: the world's own first one, chosen once it is known.
    which: Option<Which>,
    shown: usize,
    seed: u32,
    /// What the world grows there among them, its grass and its things; none, they stand alone in their clearing.
    round: bool,
    /// To be made again; the eye to be framed on them again.
    changed: bool,
    frame: bool,
    stand: Stand<F::Kind>,
    /// Its world's mosses (`textures::mossed::moss_of`), once its paints are shown.
    moss: Option<[i32; 2]>,
}

impl<F: Family> Page for Small<F> {
    fn opened(host: &Host<'_>, kept: Option<&Value>) -> Small<F> {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64());
        let second = F::SECOND.map_or(1, |s| s.2.len());
        Small {
            of: host.views.world.flown.which(),
            reading: None,
            read: None,
            from: None,
            making: None,
            own: None,
            facts: Vec::new(),
            triangles: [0; 2],
            which: n("form").map(|f| ((f as usize).min(things_of(F::FAMILY).len() - 1), (n("second").unwrap_or(0) as usize).min(second - 1))),
            shown: (n("shown").unwrap_or(0) as usize).min(F::SHOWN.len() - 1),
            seed: n("seed").unwrap_or(0) as u32,
            round: kept.and_then(|v| v.get("round")?.as_bool()).unwrap_or(false),
            changed: true,
            frame: true,
            stand: Stand::default(),
            moss: None,
        }
    }
    fn kept(&self) -> Value {
        json!({ "form": self.which.map(|w| w.0), "second": self.which.map(|w| w.1), "shown": self.shown, "seed": self.seed, "round": self.round })
    }
    fn come(&mut self, _: &mut Host<'_>) {
        (self.changed, self.frame) = (true, true);
    }
    fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
        self.beat(host, recipes.rested());
        if self.reading.is_some() || self.making.is_some() || self.changed || self.stand.waits() || host.views.trees.as_ref().is_some_and(|v| v.faced.waits()) {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let (Some(own), Some(which)) = (&self.own, self.which) else {
            fact(ui, "World", &format!("{name}: making its {}…", F::WHAT), look::SECOND);
            return;
        };
        fact(ui, "World", &if own.is_empty() { format!("{name}: {}", F::NONE) } else { format!("{name}, {} kinds of {}", own.len(), F::WHAT) }, look::TEXT);
        let own: Vec<Which> = own.iter().map(F::which).collect();
        self.choices(ui, (&own, which), recipes);
        let phase = host.views.trees.as_ref().map(crate::view::View::year);
        self.measured(ui, own.contains(&which), phase.zip(self.stand.kinds.first()).and_then(|(phase, k)| F::now(k, phase)));
        if let Some(e) = host.views.trees.as_ref().and_then(|v| v.faced.wrong.as_ref()) {
            fact(ui, "Its paints", e, look::AMBER);
        }
        recipes.ui(ui, host, (F::FAMILY, self.which.unwrap_or(which).0), &HELP);
    }
}

impl<F: Family> Small<F> {
    /// Answers taken, what changed asked again, the view told: never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            if let Some(view) = &mut host.views.trees {
                self.stand.gone(view);
            }
            *self = Small { which: self.which, shown: self.shown, seed: self.seed, round: self.round, ..Small::opened(host, None) };
        }
        let place = host.views.world.flown.over.place();
        if self.read.is_none() && self.reading.is_none() {
            let p = place.clone();
            self.reading = Some(host.pool.ask(Need::UnderTheFeet, move |_| F::read(&p.mapped)));
        }
        if let Some(a) = &mut self.reading
            && let State::Done(r) = a.take()
        {
            (self.read, self.reading, self.changed) = (Some(Arc::new(r)), None, true);
        }
        if let Some(t) = tried.map(F::table).filter(|t| self.from.as_ref() != Some(*t)) {
            (self.from, self.changed) = (Some(t.clone()), true);
        }
        if let (true, Some(r), Some(t)) = (self.changed, &self.read, &self.from) {
            let (r, t, which, of) = (r.clone(), t.clone(), self.which, (place.mapped.facts.seed, self.seed));
            self.making = Some(host.pool.ask(Need::UnderTheFeet, move |_| made::<F>(&r, &t, which, of)));
            self.changed = false;
        }
        if let Some(a) = &mut self.making
            && let State::Done(m) = a.take()
        {
            (self.own, self.which, self.facts, self.triangles, self.making) = (Some(m.own), Some(m.which), m.facts, m.triangles, None);
            // (Its paints side by side: the same one, as many times.)
            let paints = F::SHOWN[self.shown].1 == Show::Paints;
            self.stand.given(if paints { vec![m.kinds[0].clone(); 1 + F::faced(&m.kinds[0]).map_or(0, |(rock, _)| ROCKS[rock].letters.len())] } else { m.kinds });
            self.stand.stand((0, F::SHOWN[self.shown].1), std::mem::take(&mut self.frame));
        }
        let Some(view) = &mut host.views.trees else { return };
        view.stood.stand(&[]);
        view.stood.at(SPOT);
        // (The world's own out of their way, however wide the rows of a big one.)
        view.stood.clear_round(CLEARING.max(self.stand.reach + 10.0));
        view.grown = if self.round { Grown::ALL } else { Grown { trees: true, ..Grown::NONE } };
        self.stand.beat(view, SPOT);
        // (Another one on its way to stand there: its paints left as they are till it does.)
        let paints = F::SHOWN[self.shown].1 == Show::Paints;
        if !(paints && self.stand.waits()) {
            let faced = self.stand.kinds.first().filter(|_| paints).and_then(F::faced);
            let moss = &mut self.moss;
            let want = faced.map(|(rock, worn)| Want { rock, first: view.flown.shown_kinds().start, worn, moss: *moss.get_or_insert_with(|| moss_of(&place.mapped.facts)) });
            view.faced.ask(host.root, want);
        }
    }
    /// Its form, its second list's, how it is shown, by which seed, with the world's grass or not.
    fn choices(&mut self, ui: &mut Ui, (own, which): (&[Which], Which), recipes: &Recipes) {
        let mut to = which;
        look::heading(ui, "In the view");
        let (name, help) = F::FORM;
        let marked = |k: usize, n: &str| {
            let here = if own.iter().any(|w| w.0 == k) { " · here" } else { "" };
            let tried = if recipes.is_tried((F::FAMILY, k)) { " · tried" } else { "" };
            format!("{}{here}{tried}", capital(n))
        };
        let names: Vec<String> = things_of(F::FAMILY).iter().enumerate().map(|(k, n)| marked(k, n)).collect();
        if let Some(k) = pick(ui, (F::FAMILY, name), &names, which.0, HELP.part(help)) {
            // (Another form: as this world has it, where it does.)
            to = own.iter().copied().find(|w| w.0 == k).unwrap_or((k, which.1));
        }
        if let Some((name, help, list)) = F::SECOND {
            let names: Vec<String> = list.iter().enumerate().map(|(k, n)| format!("{}{}", capital(n), if own.contains(&(which.0, k)) { " · here" } else { "" })).collect();
            if let Some(k) = pick(ui, ("small second", name), &names, which.1, HELP.part(help)) {
                to.1 = k;
            }
        }
        if to != which {
            (self.which, self.seed, self.changed, self.frame) = (Some(to), 0, true, true);
        }
        let shown: Vec<String> = F::SHOWN.iter().map(|s| s.0.to_string()).collect();
        if let Some(k) = pick(ui, ("small shown", "Shown"), &shown, self.shown, HELP.part("Small: shown")) {
            // (Other kinds are stood for its paints: made again.)
            self.changed |= (F::SHOWN[k].1 == Show::Paints) != (F::SHOWN[self.shown].1 == Show::Paints);
            self.shown = k;
            self.stand.stand((0, F::SHOWN[k].1), true);
        }
        if let Some(by) = stepped(ui, "Seed", &format!("{}", self.seed + 1), HELP.part("Small: seed")) {
            (self.seed, self.changed) = (self.seed.saturating_add_signed(by as i32), true);
        }
        ticks(ui, "Round them", &mut [("What the world grows there", Some(&mut self.round))], HELP.part("Small: round"));
    }
    fn measured(&self, ui: &mut Ui, own: bool, now: Option<&str>) {
        look::heading(ui, "Measured");
        if let Some(now) = now {
            fact(ui, "Now", now, look::AMBER);
        }
        fact(ui, "Of", if own && self.seed == 0 { "this world's own" } else { "made on this world" }, look::TEXT);
        for (name, value) in &self.facts {
            fact(ui, name, value, look::TEXT);
        }
        // (Amber: heavier than any the game has, as a form tried with too much of it is.)
        let ([full, mid], [most, most_mid]) = (self.triangles, F::MOST);
        let over = full > most || mid > most_mid;
        let more = if over { format!("; the game's keep under {most} and {most_mid}") } else { String::new() };
        fact(ui, "Triangles", &format!("{full} in full, {mid} at the middle level{more}"), if over { look::AMBER } else { look::TEXT });
    }
}

/// A name with its first letter a capital.
pub fn capital(name: &str) -> String {
    let mut c = name.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}
/// Names in a list, one of each, in plain words.
pub fn listed<T: std::fmt::Debug>(of: impl IntoIterator<Item = T>) -> String {
    let mut all: Vec<String> = Vec::new();
    for n in of {
        let n = words(&format!("{n:?}")).to_lowercase();
        if !all.contains(&n) {
            all.push(n);
        }
    }
    all.join(", ")
}
