//! The Grass family's tab (docs/ascended-editor-plan/03-tabs.md §3, phase A5; the plant maker's slice 1): the grass maker's forms, each a thing
//! Saved by itself (`world::numbers::grass::FORMS`, its rows `FORM_ROWS`); the world's grass made again from them as tried, by the game's own
//! maker (`grass_with`), its kinds, their slots and their pictures put in the Nature Viewer's view whole, where a kind of the form grows.
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use forms::grass::{HIGH, PER_KIND, WIDE, card_sizes, seen_of};
use forms::place::TreeWorld;
use ui::help::{Key, Page, Part, Verb};
use ui::look;
use world::numbers::covers::covers_of;
use world::numbers::grass::{FORMS, Forms, NAMES, WorldGrass, grass_with, where_grows};
use world::worlds::Placed;

use crate::families::family::Family;
use crate::families::grass::{HOUR, IN_GRASS, PLACES, SETTLED};
use crate::families::rows::{REACHES, buttons, fact, pick, words};
use crate::tab::Host;

pub const HELP: Page = Page {
    about: "The grass maker's forms, each a thing of its own: its numbers tried on bars, the world's grass made again from them at once, Saved for the game.",
    parts: &[
        Part { name: "Thing", does: "Which of the 20 forms a world's kinds of grass take, by their places: how many of this world's kinds take it, and whether it is tried." },
        Part { name: "Its kinds here", does: "This world's kinds made from the form as tried: their family and habit, their height." },
        Part { name: "Kind", does: "Which of them the view is sent to, where it grows." },
        Part { name: "Where it grows", does: "Places of the world's map where that kind grows: the view goes there, down in it, at 15:00 there." },
        Part { name: "Patch size", does: "How much of the world round the spot the view draws." },
        Part { name: "Grass shown", does: "Among the world's other kinds, or the kind alone on every cover." },
        Part {
            name: "Its numbers",
            does: "The form's ranges each of its kinds is drawn in, tried: the world's grass made again by the game's own maker, in the view. Saved writes the form to rust/saved/grass/, the game's at its next build; amber, tried and not saved.",
        },
    ],
    keys: &[Key { key: "Mouse", verb: Verb::Hold, does: "In its view: turn round" }, Key { key: "W A S D", verb: Verb::Press, does: "In its view: move over the ground" }],
};

/// A world's grass from forms as tried, by the game's own maker: its kinds seen far off as measured on their pictures, and those pictures, each
/// size's (what the card is given). None where nothing grows.
pub fn made(p: &Placed, forms: &Forms) -> Option<(WorldGrass, Vec<Vec<u8>>)> {
    let (f, map) = (&p.mapped.facts, &p.mapped.map);
    let mut g = grass_with(map, &covers_of(map), f.seed, &TreeWorld::of(&f.env, &f.system, &f.body), forms)?;
    let sizes = card_sizes(&g.kinds);
    let each = WIDE * HIGH * 4 * PER_KIND;
    g.seen = g.kinds.iter().enumerate().map(|(k, kind)| seen_of(kind, &sizes[0][k * each..(k + 1) * each])).collect();
    Some((g, sizes))
}

pub struct GrassForms {
    of: world::worlds::Which,
    making: Option<Asked<Option<(WorldGrass, Vec<Vec<u8>>)>>>,
    /// The world's grass as tried, once made (none: nothing grows); each kind's form.
    made: Option<Option<WorldGrass>>,
    forms: Vec<Option<usize>>,
    /// The form chosen, which of its kinds; where that grows, which place the view is at, when it went there.
    thing: usize,
    kind: usize,
    finding: Option<Asked<Vec<[f64; 2]>>>,
    places: Vec<[f64; 2]>,
    place: usize,
    went: Option<Instant>,
    reach: usize,
    only: bool,
}

impl GrassForms {
    fn place(host: &Host<'_>) -> Arc<Placed> {
        host.views.world.flown.over.place().clone()
    }
    /// The world's kinds of the form chosen.
    fn kinds(&self) -> Vec<usize> {
        self.forms.iter().enumerate().filter(|(_, f)| **f == Some(self.thing)).map(|(k, _)| k).collect()
    }
    /// Where the kind chosen grows, looked for.
    fn find(&mut self, host: &Host<'_>) {
        (self.places, self.place) = (Vec::new(), 0);
        let (Some(Some(g)), Some(&kind)) = (&self.made, self.kinds().get(self.kind)) else { return };
        let (p, g) = (GrassForms::place(host), g.clone());
        self.finding = Some(host.pool.ask(Need::Ahead, move |_| {
            let map = &p.mapped.map;
            where_grows(map, &covers_of(map), &g, p.mapped.facts.seed, kind, PLACES)
        }));
    }
    /// The view sent to the place chosen, its eye down in it, its hour set there a moment after.
    fn go(&mut self, host: &mut Host<'_>) {
        let Some([lat, lon]) = self.places.get(self.place).copied() else { return };
        let p = GrassForms::place(host);
        let way = p.globe.from_map(world::other_world::way_on_planet(p.mapped.facts.seed, lat, lon));
        if let Some(o) = host.views.trees.as_mut().and_then(|v| v.orbit.as_mut()) {
            o.sent(way, IN_GRASS);
            self.went = Some(Instant::now());
        }
    }
    /// The world's grass made as tried: in the view whole, its pictures painted anew; where its kind grows found, the first time.
    fn shown(&mut self, host: &mut Host<'_>, made: Option<(WorldGrass, Vec<Vec<u8>>)>) {
        let seed = GrassForms::place(host).mapped.facts.seed;
        let (grass, sizes) = made.map_or((None, None), |(g, s)| (Some(g), Some(s)));
        self.forms = grass.as_ref().map_or(Vec::new(), |g| (0..g.kinds.len()).map(|k| g.form_of_kind(k, seed)).collect());
        if let Some(v) = &mut host.views.trees {
            let whole = grass.as_ref().map(|g| {
                let (many, kinds, slots, shade) = g.rows();
                (many, kinds.to_vec(), slots.to_vec(), shade.to_vec())
            });
            v.sown.whole(whole);
            v.sown.ask(Vec::new(), self.only.then(|| self.kinds().get(self.kind).copied()).flatten());
            if let (Some(g), Some(sizes)) = (&grass, sizes) {
                v.sown.pictured(g.kinds.len() as u32, sizes);
            }
        }
        let first = self.made.is_none();
        self.made = Some(grass);
        if first {
            self.find(host);
        }
    }
}

impl Family for GrassForms {
    const NAME: &'static str = "Grass";
    const FAMILY: &'static str = "grass";
    const HELP: Page = HELP;
    const ROWS: &'static [world::saved::Row] = &world::numbers::grass::FORM_ROWS;

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> GrassForms {
        host.views.want_trees();
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0) as usize;
        GrassForms {
            of: host.views.world.flown.which(),
            making: None,
            made: None,
            forms: Vec::new(),
            thing: usize::MAX,
            kind: n("kind"),
            finding: None,
            places: Vec::new(),
            place: 0,
            went: None,
            reach: kept.and_then(|v| v.get("reach")?.as_u64()).map_or(1, |r| (r as usize).min(REACHES.len() - 1)),
            only: kept.and_then(|v| v.get("only")?.as_bool()).unwrap_or(false),
        }
    }

    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&world::saved::Saved>, thing: usize) {
        let now = host.views.world.flown.which();
        if now != self.of {
            (self.of, self.made, self.forms, self.places, self.finding) = (now, None, Vec::new(), Vec::new(), None);
        }
        // (Its view its own: another tab's rows and things let go of as it comes to it.)
        host.turn(Self::NAME);
        let forms = tried.map(|t| t.grass).or_else(|| (self.made.is_none() && self.making.is_none()).then_some(FORMS));
        if let Some(forms) = forms {
            let p = GrassForms::place(host);
            self.making = Some(host.pool.ask(Need::UnderTheFeet, move |_| made(&p, &forms)));
        }
        if let Some(a) = &mut self.making
            && let State::Done(m) = a.take()
        {
            self.making = None;
            self.shown(host, m);
        }
        if thing != self.thing {
            (self.thing, self.kind) = (thing, if self.thing == usize::MAX { self.kind } else { 0 });
            self.find(host);
        }
        if let Some(a) = &mut self.finding
            && let State::Done(p) = a.take()
        {
            (self.places, self.finding) = (p, None);
            self.go(host);
        }
        if let (Some(t), Some(view)) = (self.went, &mut host.views.trees)
            && t.elapsed() >= SETTLED
        {
            view.set_hour(HOUR);
            self.went = None;
        }
        if let Some(v) = &mut host.views.trees {
            (v.reach, v.grown) = (REACHES[self.reach].1, crate::view::Grown::ALL);
        }
        if self.making.is_some() || self.finding.is_some() || self.went.is_some() {
            host.ctx.request_repaint_after(Duration::from_millis(60));
        }
    }

    fn here(&self, thing: usize) -> Option<String> {
        let n = self.forms.iter().filter(|f| **f == Some(thing)).count();
        (n > 0).then(|| if n == 1 { "1 kind here".to_string() } else { format!("{n} kinds here") })
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, thing: usize) {
        let form = &FORMS[thing.min(FORMS.len() - 1)];
        let listed = |v: Vec<String>| v.join(", ").to_lowercase();
        fact(ui, "Family", &words(&format!("{:?}", form.family)), look::TEXT);
        fact(ui, "Habits", &listed(form.habits.iter().map(|h| words(&format!("{h:?}"))).collect()), look::TEXT);
        fact(ui, "Blades", &listed(form.sections.iter().map(|s| words(&format!("{s:?}"))).collect()), look::TEXT);
        fact(ui, "Seed heads", &listed(form.forms.iter().map(|h| words(&format!("{h:?}"))).collect()), look::TEXT);
        look::heading(ui, "In the view");
        let name = host.views.world.here().world;
        let Some(Some(g)) = &self.made else {
            let why = if self.made.is_some() { "no grass: nothing grows here" } else { "making its grass…" };
            fact(ui, "World", &format!("{name}: {why}"), look::SECOND);
            return;
        };
        let colour = if self.making.is_some() { look::AMBER } else { look::TEXT };
        fact(ui, "World", &format!("{name}, {} kinds of grass", g.kinds.len()), colour);
        let kinds = self.kinds();
        if kinds.is_empty() {
            fact(ui, "Its kinds here", &format!("none: no place of this world is {}'s", NAMES[thing]), look::SECOND);
            return;
        }
        let named: Vec<String> = kinds.iter().map(|k| format!("{} · {}, {:.2} m", k + 1, words(&format!("{:?}", g.kinds[*k].habit)), g.kinds[*k].tall)).collect();
        if let Some(k) = pick(ui, ("grass form kind", "Kind"), &named, self.kind.min(kinds.len() - 1), HELP.part("Kind")) {
            self.kind = k;
            self.find(host);
        }
        self.where_grows(ui, host);
    }

    fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "kind": self.kind, "reach": self.reach, "only": self.only })
    }
}

impl GrassForms {
    fn where_grows(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        let places: Vec<String> = self.places.iter().enumerate().map(|(k, [lat, lon])| format!("{} · {lat:.2}, {lon:.2}", k + 1)).collect();
        if places.is_empty() {
            let why = if self.finding.is_some() { "looking…" } else { "nowhere among the map's covers" };
            fact(ui, "Where it grows", why, look::SECOND);
        } else if let Some(k) = pick(ui, ("grass form place", "Where it grows"), &places, self.place.min(places.len() - 1), HELP.part("Where it grows")) {
            self.place = k;
            self.go(host);
        }
        let reaches: Vec<String> = REACHES.iter().map(|r| r.0.to_string()).collect();
        if let Some(k) = pick(ui, ("grass form reach", "Patch size"), &reaches, self.reach, HELP.part("Patch size")) {
            self.reach = k;
        }
        let shown = ["Among the world's other kinds".to_string(), "The kind alone on every cover".to_string()];
        if let Some(k) = pick(ui, ("grass form alone", "Grass shown"), &shown, usize::from(self.only), HELP.part("Grass shown")) {
            self.only = k == 1;
            let alone = self.only.then(|| self.kinds().get(self.kind).copied()).flatten();
            if let Some(v) = &mut host.views.trees {
                v.sown.ask(Vec::new(), alone);
            }
        }
        let mut again = false;
        buttons(ui, |ui| again = look::button(ui, "Go there again", true, false).clicked());
        if again {
            self.go(host);
        }
    }
}
