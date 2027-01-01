//! The Nature Viewer's grass (the owner, 2026-12-22: "I want a tool to explore grass variation, make it part of the tree viewer"; and, on this page
//! and the Grass tab there was beside it, "Yes, one place"; docs/plant-maker-plan/02-grasses.md, docs/ascended-editor-plan/03-tabs.md §3): the
//! world's own kinds of grass as the Rust game makes them, each one's form, what it was made for and where it grows, its 32 far pictures and what
//! it is seen as far off; under them the form's numbers and their Saved (`recipes`). The world's grass is made again whole from the forms as tried
//! by the game's own maker (`grass_with`) and put in the viewer's view, gone where the kind grows, it alone on every cover or among the others.
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use forms::grass::genes::Grass;
use forms::grass::{HIGH, KINDS, PER_KIND, SLANTS, WIDE, card_sizes, seen_of};
use forms::place::TreeWorld;
use ui::look;
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::grass::{FORMS, Forms, NAMES, WorldGrass, grass_with, where_grows};
use world::worlds::Placed;

use crate::families::nature::Page;
use crate::families::nature_help::HELP;
use crate::families::recipes::Recipes;
use crate::families::rows::{REACHES, buttons, fact, pick, words};
use crate::families::small::names_facts;
use crate::orbit::Aim;
use crate::tab::Host;

/// Where a kind grows, the eye stands as one does in it: over a spot 0.2 m up, 4.5 m off, 20° down.
pub const IN_GRASS: Aim = Aim { at: [0.0, 0.0], high: 0.2, round: 0.7, lift: 0.35, far: 4.5 };
/// How many places it grows in are looked for.
pub const PLACES: usize = 8;
/// The hour set where it grows once the eye is there, a moment after it went (the light from the side, as the game's look rules have it).
pub const HOUR: f64 = 15.0;
pub const SETTLED: Duration = Duration::from_millis(600);
/// The brown ground a kind's pictures are shown over.
const GROUND: [f64; 3] = [0.24, 0.19, 0.14];
/// A kind's pictures at their full size, bytes.
const EACH: usize = WIDE * HIGH * 4 * PER_KIND;

/// A world's grass and its far pictures, each size's (what the card is given).
type Made = (WorldGrass, Vec<Vec<u8>>);
/// A world's grass from forms as tried, by the game's own maker: its kinds seen far off as measured on their pictures. None where nothing grows.
pub fn made(p: &Placed, forms: &Forms) -> Option<Made> {
    let (f, map) = (&p.mapped.facts, &p.mapped.map);
    let mut g = grass_with(map, &covers_of(map), f.seed, &TreeWorld::of(&f.env, &f.system, &f.body), forms)?;
    let sizes = card_sizes(&g.kinds);
    g.seen = g.kinds.iter().enumerate().map(|(k, kind)| seen_of(kind, &sizes[0][k * EACH..(k + 1) * EACH])).collect();
    Some((g, sizes))
}

/// The 32 pictures of a kind as the page shows them: a ring's sort a row (its 8 side by side), coloured as its cards are; each upright, its
/// rows read from the bottom up as forms keeps them (the card's order). A texel's colour as `card_pixels.wgsl` gives it (and the plant maker's
/// world/tests/grass_sheet.rs): its kind's own green under its star (`Grass::green`), its straw and its heads by their shares (the picture's
/// third channel and its second), all by its brightness (its first), over the brown ground by how much it covers (its fourth).
pub fn sheet(g: &Grass, own: &[u8]) -> egui::ColorImage {
    let (w, h) = (WIDE * forms::grass::EACH, HIGH * KINDS.len());
    let mut rgba = vec![0u8; w * h * 4];
    for layer in 0..PER_KIND {
        let (col, row) = (layer % forms::grass::EACH, layer / forms::grass::EACH);
        for y in 0..HIGH {
            for x in 0..WIDE {
                let p = &own[((layer * HIGH + (HIGH - 1 - y)) * WIDE + x) * 4..][..4];
                let c = f64::from(p[3]) / 255.0;
                let of = |v: u8| f64::from(v) / f64::from(p[3].max(1));
                let (b, heads) = (of(p[0]), of(p[1]));
                let straw = of(p[2]).min(1.0 - heads);
                let o = (((row * HIGH + y) * w) + col * WIDE + x) * 4;
                for k in 0..3 {
                    let leaf = if p[3] > 0 { (g.green[k] * (1.0 - heads - straw) + g.straw[k] * straw + g.head_tone[k] * heads) * 2.0 * b } else { 0.0 };
                    rgba[o + k] = ((GROUND[k] + (leaf.min(1.0) - GROUND[k]) * c).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
                }
                rgba[o + 3] = 255;
            }
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba)
}

pub struct Grasses {
    /// The world they are of: the world's view's.
    of: world::worlds::Which,
    /// The world's grass from the forms as tried, once made (none: nothing grows), its pictures; the forms it was last asked from; each kind's
    /// form.
    making: Option<Asked<Option<Made>>>,
    made: Option<Option<WorldGrass>>,
    pictures: Vec<Vec<u8>>,
    from: Option<Forms>,
    forms: Vec<Option<usize>>,
    names: Vec<forms::names::Name>,
    /// The form chosen (none till the world's grass is made: its first kind's), and which of the world's kinds: one of the form, if it has any.
    form: Option<usize>,
    kind: Option<usize>,
    /// The kind's pictures as shown, and of which.
    shown: Option<(usize, egui::TextureHandle)>,
    /// Where it grows, as they are found; which one the view is at; when it went there (its hour set a moment after).
    finding: Option<Asked<Vec<[f64; 2]>>>,
    places: Vec<[f64; 2]>,
    place: usize,
    went: Option<Instant>,
    /// It alone on every cover, in the view.
    only: bool,
    /// How much of the world round the spot its view draws (`rows::REACHES`); its sections open: about it, its pictures.
    reach: usize,
    open: [bool; 2],
}

impl Page for Grasses {
    fn opened(host: &Host<'_>, kept: Option<&serde_json::Value>) -> Grasses {
        let of = |k: &str| kept.and_then(|v| v.get(k));
        Grasses {
            of: host.views.world.flown.which(),
            making: None,
            made: None,
            pictures: Vec::new(),
            from: None,
            forms: Vec::new(),
            names: Vec::new(),
            form: of("form").and_then(|v| v.as_str()).and_then(|n| NAMES.iter().position(|f| *f == n)),
            kind: None,
            shown: None,
            finding: None,
            places: Vec::new(),
            place: 0,
            went: None,
            only: of("only").and_then(serde_json::Value::as_bool).unwrap_or(false),
            reach: of("reach").and_then(serde_json::Value::as_u64).map_or(1, |r| (r as usize).min(REACHES.len() - 1)),
            open: of("sections").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or([true, false]),
        }
    }
    fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "form": self.form.map(|f| NAMES[f]), "only": self.only, "reach": self.reach, "sections": self.open })
    }
    /// Its kind alone again if it was, the view where it grows.
    fn come(&mut self, host: &mut Host<'_>) {
        self.alone(host);
        self.go(host);
    }
    /// The world's grass; the kind chosen, its form, its facts, where it grows, its pictures; its form's recipe under them.
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, recipes: &mut Recipes) {
        self.beat(host, recipes.rested());
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        match &self.made {
            None => fact(ui, "World", &format!("{name}: making its grass…"), look::SECOND),
            Some(None) => fact(ui, "World", &format!("{name}: no grass, nothing grows here"), look::SECOND),
            Some(Some(g)) => fact(ui, "World", &format!("{name}, {} kinds of grass", g.kinds.len()), look::TEXT),
        }
        if self.made.is_none() {
            return;
        }
        self.choice(ui, host, recipes);
        let form = self.form.unwrap_or(0);
        if self.kind.is_some() {
            self.in_view(ui, host);
            self.facts(ui);
            self.pictures(ui);
        } else if look::section(ui, "About it", &mut self.open[0]) {
            let (f, listed) = (&FORMS[form], |v: Vec<String>| v.join(", ").to_lowercase());
            fact(ui, "Family", &words(&format!("{:?}", f.family)), look::TEXT);
            fact(ui, "Habits", &listed(f.habits.iter().map(|h| words(&format!("{h:?}"))).collect()), look::TEXT);
            fact(ui, "Blades", &listed(f.sections.iter().map(|s| words(&format!("{s:?}"))).collect()), look::TEXT);
            fact(ui, "Seed heads", &listed(f.forms.iter().map(|h| words(&format!("{h:?}"))).collect()), look::TEXT);
        }
        recipes.ui(ui, host, ("grass", form), &HELP);
    }
}
impl Grasses {
    fn place(host: &Host<'_>) -> Arc<Placed> {
        host.views.world.flown.over.place().clone()
    }
    /// The world's kinds of a form.
    pub fn kinds_of(forms: &[Option<usize>], form: usize) -> Vec<usize> {
        forms.iter().enumerate().filter(|(_, f)| **f == Some(form)).map(|(k, _)| k).collect()
    }
    /// A kind of the world chosen (its form with it), or a form with no kind here: where it grows looked for, the view sent there once found.
    fn chose(&mut self, host: &mut Host<'_>, form: usize, kind: Option<usize>) {
        (self.form, self.kind, self.shown, self.places, self.place, self.finding) = (Some(form), kind, None, Vec::new(), 0, None);
        self.alone(host);
        let (Some(Some(g)), Some(kind)) = (&self.made, kind) else { return };
        let (p, g) = (Grasses::place(host), g.clone());
        self.finding = Some(host.pool.ask(Need::Ahead, move |_| {
            let map = &p.mapped.map;
            where_grows(map, &covers_of(map), &g, p.mapped.facts.seed, kind, PLACES)
        }));
    }
    fn alone(&self, host: &mut Host<'_>) {
        if let Some(v) = &mut host.views.trees {
            v.sown.alone(self.kind.filter(|_| self.only));
        }
    }

    /// Each frame: answers taken, the view told; never waits. `tried`: every form as tried, once it rests.
    fn beat(&mut self, host: &mut Host<'_>, tried: Option<&world::saved::Saved>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            *self = Grasses { of: now, form: self.form, only: self.only, reach: self.reach, open: self.open, ..Grasses::opened(host, None) };
        }
        if let Some(t) = tried.filter(|t| self.from != Some(t.grass)) {
            self.from = Some(t.grass);
            let (p, forms) = (Grasses::place(host), t.grass);
            self.making = Some(host.pool.ask(Need::UnderTheFeet, move |_| made(&p, &forms)));
        }
        if let Some(a) = &mut self.making
            && let State::Done(m) = a.take()
        {
            self.making = None;
            self.made_anew(host, m);
        }
        // (A view made again has the world's own grass: this one laid in it again.)
        if let (Some(Some(g)), Some(v)) = (&self.made, &mut host.views.trees)
            && !v.sown.given()
        {
            let (many, kinds, slots, shade) = g.rows();
            v.sown.whole(Some((many, kinds.to_vec(), slots.to_vec(), shade.to_vec())));
            v.sown.pictured(g.kinds.len() as u32, self.pictures.clone());
            v.sown.alone(self.kind.filter(|_| self.only));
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
    /// The world's grass made anew: its kinds' forms; the kind chosen again, one of the same form; to be laid in the view.
    fn made_anew(&mut self, host: &mut Host<'_>, made: Option<Made>) {
        let (first, seed) = (self.made.is_none(), Grasses::place(host).mapped.facts.seed);
        let (grass, pictures) = made.map_or((None, Vec::new()), |(g, s)| (Some(g), s));
        self.forms = grass.as_ref().map_or(Vec::new(), |g| (0..g.kinds.len()).map(|k| g.form_of_kind(k, seed)).collect());
        self.names = grass.as_ref().map_or(Vec::new(), |g| forms::names::grass::names_of(&g.kinds.iter().collect::<Vec<_>>(), seed));
        (self.made, self.pictures, self.shown) = (Some(grass), pictures, None);
        if let Some(v) = &mut host.views.trees {
            v.sown.whole(None);
        }
        let form = self.form.or_else(|| self.forms.iter().flatten().next().copied()).unwrap_or(0);
        let kinds = Grasses::kinds_of(&self.forms, form);
        let kind = self.kind.filter(|k| kinds.contains(k)).or(kinds.first().copied());
        // (The view left where it is while a bar is moved, unless the form's kinds came or went.)
        if first || kind != self.kind {
            self.chose(host, form, kind);
        }
    }
    /// The view sent where it grows (the place chosen), its eye down in it, its hour set there a moment after.
    fn go(&mut self, host: &mut Host<'_>) {
        let Some([lat, lon]) = self.places.get(self.place).copied() else { return };
        let p = Grasses::place(host);
        // (As `--at` puts the eye: the map's way, then the land's frame: `desk::start::From::on_map`, `Globe::from_map`.)
        let way = p.globe.from_map(world::other_world::way_on_planet(p.mapped.facts.seed, lat, lon));
        if let Some(o) = host.views.trees.as_mut().and_then(|v| v.orbit.as_mut()) {
            o.sent(way, IN_GRASS);
            self.went = Some(Instant::now());
        }
    }
}

/// The page's parts: the kind chosen, its form, its facts, where it grows, its pictures.
impl Grasses {
    /// Which of the world's kinds; or which form, the world's kinds of it counted, one it has none of too: its numbers are every world's.
    fn choice(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, recipes: &Recipes) {
        look::heading(ui, "The kind");
        let form = self.form.unwrap_or(0);
        if let Some(Some(g)) = self.made.as_ref().filter(|_| !self.forms.is_empty()) {
            // (A form this world has no kind of: said first in the list, chosen till a kind is.)
            let none = self.kind.is_none().then(|| format!("none is {}", NAMES[form]));
            let names: Vec<String> = none.iter().cloned().chain((0..g.kinds.len()).map(|k| kind_name(g, k))).collect();
            if let Some(k) = pick(ui, ("grass kind", "This world's"), &names, self.kind.unwrap_or(0), HELP.part("Grass: the kind"))
                && let Some(k) = k.checked_sub(usize::from(none.is_some()))
                && let Some(f) = self.forms[k]
            {
                self.chose(host, f, Some(k));
            }
        }
        let named = |(k, n): (usize, &&str)| {
            let here = Grasses::kinds_of(&self.forms, k).len();
            let here = if here > 0 { format!(" · {here} here") } else { String::new() };
            format!("{n}{here}{}", if recipes.is_tried(("grass", k)) { " · tried" } else { "" })
        };
        let forms: Vec<String> = NAMES.iter().enumerate().map(named).collect();
        if let Some(f) = pick(ui, ("grass form", "Form"), &forms, form, HELP.part("Grass: the form")) {
            let kind = Grasses::kinds_of(&self.forms, f).first().copied();
            self.chose(host, f, kind);
        }
    }

    fn facts(&mut self, ui: &mut egui::Ui) {
        if !look::section(ui, "About it", &mut self.open[0]) {
            return;
        }
        let (Some(Some(g)), Some(k)) = (&self.made, self.kind) else { return };
        let (x, colour) = (g.kinds[k], if self.making.is_some() { look::AMBER } else { look::TEXT });
        let named = |v: String| words(&v).to_lowercase();
        names_facts(self.names.get(k)).iter().for_each(|(what, n)| fact(ui, what, n, colour));
        fact(ui, "Family", &format!("{}, {}", words(&format!("{:?}", x.family)), named(format!("{:?}", x.habit))), colour);
        let path = if x.c4 { format!("warm (C4): years over {:.1} °C", g.lines.c4) } else { format!("cool (C3): years under {:.1} °C", g.lines.c4) };
        fact(ui, "Path", &path, colour);
        fact(ui, "Height", &format!("{:.2} m", x.tall), colour);
        fact(ui, "Blades", &format!("{}, {:.1} of six shown", words(&format!("{:?}", x.section)), x.shown), colour);
        fact(ui, "Seed heads", &format!("{}, {:.0} % of the tufts", words(&format!("{:?}", x.head)), x.heads * 100.0), colour);
        fact(ui, "Dead", &format!("{:.0} %", x.dead * 100.0), colour);
        let (group, cold) = g.homes.get(k).copied().map_or(("?".to_string(), false), |(gr, c)| (words(&format!("{gr:?}")), c));
        let share: f64 = g.niches.iter().filter(|n| n.kind == k).map(|n| n.share).sum();
        fact(ui, "Made for", &format!("{group}{}\n{:.1} % of the grassy land", if cold { ", cold" } else { "" }, share * 100.0), look::TEXT);
        let on: Vec<String> = (0..COVERS.len())
            .filter_map(|c| {
                let s = g.slots[c].iter().flatten().find(|s| s.kind == k)?;
                Some(format!("{}: {}", cover_name(c), summers(s.from, s.to)))
            })
            .collect();
        fact(ui, "Grows on", &if on.is_empty() { "–".to_string() } else { on.join("\n") }, look::TEXT);
        let under: Vec<String> = (0..COVERS.len()).filter(|c| g.shade[*c] == Some(k)).map(cover_name).collect();
        if !under.is_empty() {
            fact(ui, "Under the trees of", &under.join("\n"), look::TEXT);
        }
    }

    fn in_view(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "In the view");
        let places: Vec<String> = self.places.iter().enumerate().map(|(k, [lat, lon])| format!("{} · {lat:.2}, {lon:.2}", k + 1)).collect();
        if places.is_empty() {
            let why = if self.finding.is_some() { "looking…" } else { "nowhere among the map's covers (by water, on coasts, by lava)" };
            fact(ui, "Where it grows", why, look::SECOND);
        } else if let Some(k) = pick(ui, ("grass place", "Where it grows"), &places, self.place.min(places.len() - 1), HELP.part("Grass: where it grows")) {
            self.place = k;
            self.go(host);
        }
        let reaches: Vec<String> = REACHES.iter().map(|r| r.0.to_string()).collect();
        if let Some(k) = pick(ui, ("grass reach", "Patch size"), &reaches, self.reach, HELP.part("Patch size")) {
            self.reach = k;
        }
        let shown = ["Among the world's other kinds".to_string(), "It alone on every cover".to_string()];
        if let Some(k) = pick(ui, ("grass alone", "Grass shown"), &shown, usize::from(self.only), HELP.part("Grass: in the view")) {
            self.only = k == 1;
            self.alone(host);
        }
        let mut again = false;
        buttons(ui, |ui| again = look::button(ui, "Go there again", true, false).clicked());
        if again {
            self.go(host);
        }
    }

    fn pictures(&mut self, ui: &mut egui::Ui) {
        if !look::section(ui, "Its pictures", &mut self.open[1]) {
            return;
        }
        buttons(ui, |ui| {
            ui.label(egui::RichText::new("32 far off, a row for each sort of card").font(look::read(0.9)).color(look::SECOND));
            look::help(ui, HELP.part("Grass: its pictures"));
        });
        let (Some(Some(g)), Some(k)) = (&self.made, self.kind) else { return };
        let Some(own) = self.pictures.first().and_then(|s| s.get(k * EACH..(k + 1) * EACH)) else { return };
        if self.shown.as_ref().is_none_or(|s| s.0 != k) {
            self.shown = Some((k, ui.ctx().load_texture("grass kind", sheet(&g.kinds[k], own), egui::TextureOptions::LINEAR)));
        }
        let w = ui.available_width();
        if let Some((_, texture)) = &self.shown {
            ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(w, w * (HIGH * KINDS.len()) as f32 / (WIDE * forms::grass::EACH) as f32)));
        }
        let colour = if self.making.is_some() { look::AMBER } else { look::CYAN };
        for (s, seen) in SLANTS.iter().zip(g.seen.get(k).into_iter().flatten()) {
            fact(ui, &format!("Seen far off, {:.0}° down", s.asin().to_degrees()), &format!("{:.2} its ground, {:.2} straw", seen[0], seen[1]), colour);
        }
    }
}

/// A kind as the list names it, short enough to be read whole: its number, its habit (its family where it is no grass), its height, what it was
/// made for.
fn kind_name(g: &WorldGrass, k: usize) -> String {
    let x = &g.kinds[k];
    let home = g.homes.get(k).map_or(String::new(), |(gr, cold)| format!(" · {}{}", words(&format!("{gr:?}")), if *cold { ", cold" } else { "" }));
    let (family, habit) = (format!("{:?}", x.family), words(&format!("{:?}", x.habit)));
    let named = if family == "Grass" { habit } else { format!("{}, {}", words(&family), habit.to_lowercase()) };
    format!("{} · {named} · {:.2} m{home}", k + 1, x.tall)
}
fn cover_name(c: usize) -> String {
    match COVERS[c] {
        Cover::Map(q) => words(&format!("{q:?}")),
        other => words(&format!("{other:?}")),
    }
}
/// A slot's summers, °C, its open ends said so.
fn summers(from: f64, to: f64) -> String {
    match (from <= -99.0, to >= 99.0) {
        (true, true) => "every summer".into(),
        (true, false) => format!("summers under {to:.1} °C"),
        (false, true) => format!("summers over {from:.1} °C"),
        (false, false) => format!("summers of {from:.1} to {to:.1} °C"),
    }
}
