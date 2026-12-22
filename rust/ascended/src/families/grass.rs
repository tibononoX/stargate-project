//! The Nature Viewer's grass page (the owner, 2026-12-22: "I want a tool to explore grass variation, make it part of the tree viewer, that we can
//! rename "Nature Viewer" from now on, and have it in the AE"; docs/plant-maker-plan/02-grasses.md): the world's own kinds of grass as the Rust
//! game makes them (`world::numbers::grass`), each one's form, what it was made for and where it grows, its 32 far pictures and what it is seen
//! as far off; its numbers tried live within the genes' ranges, or another seed of it, never saved. In the viewer's view: gone where it grows, it
//! alone on every cover or among the others. It writes nothing anywhere the game reads.
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, State};
use forms::grass::genes::{Grass, RANGES};
use forms::grass::{HIGH, KINDS, PER_KIND, SLANTS, WIDE, card_pictures, card_sizes, seen_of};
use ui::look;
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::grass::{WorldGrass, where_grows};
use world::worlds::Placed;

use crate::orbit::Aim;
use crate::tab::Host;

/// A change is painted once it has rested so long.
const REST: Duration = Duration::from_millis(180);
/// Where a kind grows, the eye stands as one does in it: over a spot 0.2 m up, 4.5 m off, 20° down.
pub const IN_GRASS: Aim = Aim { at: [0.0, 0.0], high: 0.2, round: 0.7, lift: 0.35, far: 4.5 };
/// How many places it grows in are looked for.
pub const PLACES: usize = 8;
/// The hour set where it grows once the eye is there, a moment after it went (the light from the side, as the game's look rules have it).
const HOUR: f64 = 15.0;
const SETTLED: Duration = Duration::from_millis(600);
/// A picture's grass, as the sheet of the painter's test shows it: a meadow's green by its tint, over a brown ground.
const GREEN: [f64; 3] = [0.30, 0.45, 0.16];
const GROUND: [f64; 3] = [0.24, 0.19, 0.14];

/// A number of a kind tried by a bar: its name, read and set, its range (the genes' own, widened to hold the kind's own number).
type Gene = (&'static str, fn(&mut Grass) -> &mut f64, fn(&Grass) -> [f64; 2]);
pub const GENES: [Gene; 12] = [
    ("tall, m", |g| &mut g.tall, |g| RANGES.tall[g.habit as usize]),
    ("thick", |g| &mut g.thick, |_| RANGES.thick),
    ("blades shown of six", |g| &mut g.shown, |_| RANGES.shown),
    ("clumps", |g| &mut g.clumps, |_| RANGES.clumps),
    ("wide", |g| &mut g.wide, |_| RANGES.wide),
    ("rolled", |g| &mut g.rolls, |_| RANGES.rolls),
    ("taper", |g| &mut g.taper, |_| RANGES.taper),
    ("twist", |g| &mut g.twist, |_| RANGES.twist),
    ("lean", |g| &mut g.lean, |_| RANGES.lean),
    ("seed heads", |g| &mut g.heads, |_| RANGES.heads),
    ("awns", |g| &mut g.awns, |_| RANGES.awns),
    ("dead", |g| &mut g.dead, |_| RANGES.dead),
];

/// A kind painted: its own 32 pictures for the page; all the world's kinds' sizes for the view, when tried; what it is seen as far off.
struct Painted {
    kind: usize,
    own: Vec<u8>,
    all: Option<Vec<Vec<u8>>>,
    seen: [[f32; 2]; 3],
}
fn painted(kinds: Vec<Grass>, kind: usize, all: bool) -> Painted {
    let own = card_pictures(&kinds, kind * PER_KIND, (kind + 1) * PER_KIND);
    let seen = seen_of(&kinds[kind], &own);
    Painted { kind, own, all: all.then(|| card_sizes(&kinds)), seen }
}

/// The 32 pictures of a kind as the page shows them: a ring's sort a row (its 8 side by side), coloured as its cards are.
fn sheet(g: &Grass, own: &[u8]) -> egui::ColorImage {
    let (w, h) = (WIDE * forms::grass::EACH, HIGH * KINDS.len());
    let mut rgba = vec![0u8; w * h * 4];
    let green = [0, 1, 2].map(|c| GREEN[c] * g.tint[c]);
    for layer in 0..PER_KIND {
        let (col, row) = (layer % forms::grass::EACH, layer / forms::grass::EACH);
        for y in 0..HIGH {
            for x in 0..WIDE {
                let p = &own[((layer * HIGH + y) * WIDE + x) * 4..][..4];
                let [b, _, s, c] = [p[0], p[1], p[2], p[3]].map(|v| f64::from(v) / 255.0);
                let o = (((row * HIGH + y) * w) + col * WIDE + x) * 4;
                for k in 0..3 {
                    let leaf = if c > 0.0 { (green[k] + (g.straw[k] - green[k]) * (s / c)) * 2.0 * b / c } else { 0.0 };
                    rgba[o + k] = ((GROUND[k] + (leaf - GROUND[k]) * c).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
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
    world: Option<Asked<Option<WorldGrass>>>,
    grass: Option<Option<WorldGrass>>,
    kind: usize,
    /// Its numbers as tried; none, its own.
    tried: Option<Grass>,
    changed: Option<Instant>,
    painting: Option<Asked<Painted>>,
    /// The kind's pictures as shown, and what it is seen as: of which kind, as tried or not.
    shown: Option<(usize, bool, egui::TextureHandle, [[f32; 2]; 3])>,
    /// Where it grows, as they are found; which one the view is at; when it went there (its hour set a moment after).
    finding: Option<Asked<Vec<[f64; 2]>>>,
    places: Vec<[f64; 2]>,
    place: usize,
    went: Option<Instant>,
    /// It alone on every cover, in the view.
    only: bool,
}

impl Grasses {
    pub fn opened(host: &Host<'_>, kept: Option<&serde_json::Value>) -> Grasses {
        let n = |k: &str| kept.and_then(|v| v.get(k)?.as_u64()).unwrap_or(0);
        Grasses {
            of: host.views.world.flown.which(),
            world: Some(Grasses::asked(host)),
            grass: None,
            kind: n("kind") as usize,
            tried: None,
            changed: None,
            painting: None,
            shown: None,
            finding: None,
            places: Vec::new(),
            place: 0,
            went: None,
            only: kept.and_then(|v| v.get("only")?.as_bool()).unwrap_or(false),
        }
    }
    pub fn kept(&self) -> serde_json::Value {
        serde_json::json!({ "kind": self.kind, "only": self.only })
    }
    fn place(host: &Host<'_>) -> Arc<Placed> {
        host.views.world.flown.over.place().clone()
    }
    fn asked(host: &Host<'_>) -> Asked<Option<WorldGrass>> {
        let p = Grasses::place(host);
        host.pool.ask(Need::Ahead, move |_| p.mapped.grass())
    }
    /// Another world opened in the world's view: its grass read again.
    pub fn followed(&mut self, host: &Host<'_>) {
        let now = host.views.world.flown.which();
        if now != self.of {
            *self = Grasses { of: now, kind: 0, only: self.only, ..Grasses::opened(host, None) };
        }
    }
    fn kinds(&self) -> &[Grass] {
        self.grass.as_ref().and_then(Option::as_ref).map_or(&[], |g| g.kinds.as_slice())
    }
    /// The kinds as tried: the world's own, the chosen one's numbers as tried.
    fn as_tried(&self) -> Vec<Grass> {
        let mut kinds = self.kinds().to_vec();
        if let (Some(t), Some(k)) = (self.tried, kinds.get_mut(self.kind)) {
            *k = t;
        }
        kinds
    }
    fn change(&mut self) {
        self.changed = Some(Instant::now());
    }
    /// Another kind chosen: its pictures painted, where it grows found, the view sent to the first place.
    fn chose(&mut self, host: &Host<'_>, kind: usize) {
        (self.kind, self.tried, self.shown, self.places, self.place) = (kind, None, None, Vec::new(), 0);
        self.change();
        let Some(Some(g)) = &self.grass else { return };
        let (p, g) = (Grasses::place(host), g.clone());
        self.finding = Some(host.pool.ask(Need::Ahead, move |_| {
            let map = &p.mapped.map;
            where_grows(map, &covers_of(map), &g, p.mapped.facts.seed, kind, PLACES)
        }));
    }

    /// Answers taken, what has rested asked, the view told; never waits.
    fn beat(&mut self, host: &mut Host<'_>) {
        if let Some(a) = &mut self.world
            && let State::Done(g) = a.take()
        {
            (self.grass, self.world) = (Some(g), None);
            let k = self.kind.min(self.kinds().len().saturating_sub(1));
            self.chose(host, k);
        }
        if let Some(a) = &mut self.finding
            && let State::Done(p) = a.take()
        {
            (self.places, self.finding) = (p, None);
            self.go(host);
        }
        if let Some(a) = &mut self.painting
            && let State::Done(p) = a.take()
        {
            self.painting = None;
            self.shown_anew(host, p);
        }
        if let (Some(t), Some(view)) = (self.went, &mut host.views.trees)
            && t.elapsed() >= SETTLED
        {
            view.set_hour(HOUR);
            self.went = None;
        }
        if !(self.changed.is_some_and(|t| t.elapsed() >= REST) && !self.kinds().is_empty()) {
            return;
        }
        self.changed = None;
        let (kinds, kind, all) = (self.as_tried(), self.kind.min(self.kinds().len() - 1), self.tried.is_some() || self.shown.as_ref().is_some_and(|s| s.1));
        self.painting = Some(host.pool.ask(Need::UnderTheFeet, move |_| painted(kinds, kind, all)));
    }
    /// A kind painted: its sheet shown; tried, the view's kinds and pictures as tried, its own again once it is back to them.
    fn shown_anew(&mut self, host: &mut Host<'_>, p: Painted) {
        let kinds = self.as_tried();
        let Some(g) = kinds.get(p.kind) else { return };
        let texture = host.ctx.load_texture("grass kind", sheet(g, &p.own), egui::TextureOptions::LINEAR);
        self.shown = Some((p.kind, self.tried.is_some(), texture, p.seen));
        let Some(view) = &mut host.views.trees else { return };
        let tried = self.tried.map(|t| vec![(p.kind, t.rows(p.seen))]).unwrap_or_default();
        view.sown.ask(tried, self.only.then_some(p.kind));
        if let Some(all) = p.all {
            view.sown.pictured(kinds.len() as u32, all);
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

/// The page, under the Nature Viewer's choice of trees or grass.
impl Grasses {
    pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, help: &ui::help::Page) {
        self.followed(host);
        self.beat(host);
        if self.world.is_some() || self.changed.is_some() || self.painting.is_some() || self.finding.is_some() || self.went.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
        look::heading(ui, "The world");
        let name = host.views.world.here().world;
        let Some(Some(g)) = &self.grass else {
            let why = if self.grass.is_some() { "no grass: nothing grows here" } else { "reading its grass…" };
            row(ui, &name, why, look::SECOND);
            return;
        };
        let count = g.kinds.len();
        row(ui, &name, &format!("{count} kinds of grass"), look::TEXT);
        row(ui, "Its lines", &format!("the warm path over a mean year of {:.1} °C; cold under a summer of {:.1} °C", g.lines.c4, g.lines.cold), look::TEXT);
        if count == 0 {
            return;
        }
        let names: Vec<String> = (0..count).map(|k| kind_name(g, k)).collect();
        let mut chosen = None;
        look::heading(ui, "The kind");
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("grass kind")
                .selected_text(&names[self.kind.min(count - 1)])
                .width(ui.available_width() - 2.0 * look::UNIT)
                .height(24.0 * look::UNIT)
                .show_ui(ui, |ui| {
                    for (k, n) in names.iter().enumerate() {
                        if ui.selectable_label(k == self.kind, n).clicked() && k != self.kind {
                            chosen = Some(k);
                        }
                    }
                });
            look::help(ui, help.part("Grass: the kind"));
        });
        if let Some(k) = chosen {
            self.chose(host, k);
        }
        self.facts(ui);
        self.pictures(ui, help);
        self.in_view(ui, host, help);
        self.numbers(ui, help);
    }

    fn facts(&self, ui: &mut egui::Ui) {
        let Some(Some(g)) = &self.grass else { return };
        let k = self.kind.min(g.kinds.len() - 1);
        let own = g.kinds[k];
        let colour = if self.tried.is_some() { look::AMBER } else { look::TEXT };
        let x = self.tried.unwrap_or(own);
        row(ui, "Its form", &format!("{:?}, {:?}, blades {:?}, heads {:?}", x.family, x.habit, x.section, x.head), colour);
        row(ui, "Its path", if x.c4 { "warm (C4)" } else { "cool (C3)" }, colour);
        row(ui, "Its height", &format!("{:.2} m, {:.1} of six blades shown, {:.0} % heads, {:.0} % dead", x.tall, x.shown, x.heads * 100.0, x.dead * 100.0), colour);
        let (group, cold) = g.homes.get(k).copied().map_or(("?".to_string(), false), |(gr, c)| (format!("{gr:?}"), c));
        let share: f64 = g.niches.iter().filter(|n| n.kind == k).map(|n| n.share).sum();
        row(ui, "Made for", &format!("{group}{}; {:.1} % of the grassy land", if cold { ", cold" } else { "" }, share * 100.0), look::TEXT);
        let on: Vec<String> = (0..COVERS.len())
            .filter_map(|c| {
                let s = g.slots[c].iter().flatten().find(|s| s.kind == k)?;
                Some(format!("{} ({})", cover_name(c), summers(s.from, s.to)))
            })
            .collect();
        let under: Vec<String> = (0..COVERS.len()).filter(|c| g.shade[*c] == Some(k)).map(cover_name).collect();
        row(ui, "Grows on", &if on.is_empty() { "–".to_string() } else { on.join(", ") }, look::TEXT);
        if !under.is_empty() {
            row(ui, "Under the trees of", &under.join(", "), look::TEXT);
        }
    }

    fn pictures(&self, ui: &mut egui::Ui, help: &ui::help::Page) {
        ui.horizontal(|ui| {
            look::heading(ui, "Its pictures");
            look::help(ui, help.part("Grass: its pictures"));
        });
        let Some((kind, tried, texture, seen)) = &self.shown else {
            row(ui, "Painting…", "", look::AMBER);
            return;
        };
        let fresh = *kind == self.kind && *tried == self.tried.is_some() && self.painting.is_none() && self.changed.is_none();
        let w = ui.available_width();
        ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(w, w * (HIGH * KINDS.len()) as f32 / (WIDE * forms::grass::EACH) as f32)));
        let colour = if fresh { look::CYAN } else { look::AMBER };
        for (i, s) in SLANTS.iter().enumerate() {
            let name = format!("Seen far off, {:.0}° down", s.asin().to_degrees());
            row(ui, &name, &format!("{:.2} its ground, {:.2} straw", seen[i][0], seen[i][1]), colour);
        }
        if !fresh {
            row(ui, "Painting…", "", look::AMBER);
        }
    }

    fn in_view(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>, help: &ui::help::Page) {
        look::heading(ui, "In the view");
        let many = self.places.len();
        let words = match self.places.get(self.place) {
            Some([lat, lon]) => format!("{} of {many}: {lat:.2}, {lon:.2}", self.place + 1),
            None if self.finding.is_some() => "looking…".into(),
            None => "nowhere among the map's covers (by water, on coasts, by lava)".into(),
        };
        if let Some(by) = stepper(ui, "Where it grows", &words, help.part("Grass: where it grows"))
            && many > 0
        {
            self.place = (self.place + many).wrapping_add_signed(by) % many;
            self.go(host);
        }
        ui.horizontal(|ui| {
            if look::button(ui, "It alone on every cover", true, self.only).clicked() {
                self.only = !self.only;
                if let Some(v) = &mut host.views.trees {
                    let tried = match (&self.tried, &self.shown) {
                        (Some(t), Some((k, true, _, seen))) => vec![(*k, t.rows(*seen))],
                        _ => Vec::new(),
                    };
                    v.sown.ask(tried, self.only.then_some(self.kind));
                }
            }
            if look::button(ui, "Go there again", true, false).clicked() {
                self.go(host);
            }
            look::help(ui, help.part("Grass: in the view"));
        });
    }

    fn numbers(&mut self, ui: &mut egui::Ui, help: &ui::help::Page) {
        let Some(own) = self.kinds().get(self.kind).copied() else { return };
        look::heading(ui, "Its numbers");
        ui.horizontal(|ui| {
            look::help(ui, help.part("Grass: its numbers"));
            if look::button(ui, "Another seed", true, false).clicked() {
                let mut t = self.tried.unwrap_or(own);
                t.seed = t.seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
                self.tried = Some(t);
                self.change();
            }
            if self.tried.is_some() && look::button(ui, "Back to its own", true, false).clicked() {
                self.tried = None;
                self.change();
            }
        });
        let mut tried = self.tried.unwrap_or(own);
        let mut moved = false;
        for (name, of, range) in GENES {
            let mut base = own;
            let own_v = *of(&mut base);
            let [lo, hi] = range(&own);
            let (lo, hi) = (lo.min(own_v), hi.max(own_v));
            let v = of(&mut tried);
            let changed = (*v - own_v).abs() > 1e-9;
            let words = format!("{name}  {:.3}{}", *v, if changed { format!("  (its own {own_v:.3})") } else { String::new() });
            ui.label(egui::RichText::new(words).font(look::read(0.85)).color(if changed { look::AMBER } else { look::TEXT }));
            if let Some(s) = crate::editor::light::bar(ui, Some(((*v - lo) / (hi - lo).max(1e-9)).clamp(0.0, 1.0))) {
                *v = lo + s * (hi - lo);
                moved = true;
            }
        }
        if tried.seed != own.seed {
            row(ui, "Its seed", &format!("{} (its own {})", tried.seed, own.seed), look::AMBER);
        }
        if moved {
            self.tried = Some(tried);
            self.change();
        }
    }
}

/// A kind as the list names it: its number, its form, its height, what it was made for.
fn kind_name(g: &WorldGrass, k: usize) -> String {
    let x = &g.kinds[k];
    let home = g.homes.get(k).map_or(String::new(), |(gr, cold)| format!(" · {gr:?}{}", if *cold { ", cold" } else { "" }));
    format!("{} · {:?} {:?}{} · {:.2} m{home}", k + 1, x.family, x.habit, if x.c4 { " C4" } else { "" }, x.tall)
}
fn cover_name(c: usize) -> String {
    match COVERS[c] {
        Cover::Map(q) => format!("{q:?}"),
        other => format!("{other:?}"),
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

fn row(ui: &mut egui::Ui, name: &str, value: &str, colour: egui::Color32) {
    ui.horizontal_wrapped(|ui| {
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
