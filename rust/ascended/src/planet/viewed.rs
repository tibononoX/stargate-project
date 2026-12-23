//! The Planet Viewer's planet as it is viewed (docs/ascended-editor-plan/05-the-planet-viewer.md): the world's own map, its step, how it is looked at,
//! its pictures painted on the pool a step (and a moment) at a time and kept while the world is the same; once the view rests near, a finer picture of
//! what is in it (`near`); its rivers as lines; drawn in the View when "Planet" is chosen over it.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, Pool, State};
use egui::{Align2, Color32, Rect, Sense, Stroke, TextureHandle, TextureOptions};
use ui::look;
use world::map::covers::QuickBiome;
use world::map::ways::V3;
use world::worlds::Mapped;

use super::drawn::{Look, NEAR, drawn_at, mesh, turned, under};
use super::near::{self, Made};
use super::painted::rivers;
use super::tried::Tried;
use super::underfoot::{ACROSS, SIDE, Seen, Square};
use super::{HIGH, Step, WIDE, When, painted};

/// A picture's own: its step, and its moment of the year (a 96th of it) for warmth and rain, or where its star stands (degrees) for its relief lit.
type Of = (Step, Option<u32>);
/// So long the view rests before its near picture is asked; so many m³/s and more a river drawn as a line.
const RESTS: Duration = Duration::from_millis(250);
pub const RIVERS_FROM: f32 = 300.0;

pub struct Viewed {
    pub step: Step,
    pub look: Look,
    /// Its moment of its year, for warmth and rain (none: its year's); the world's south's lag.
    pub when: Option<f64>,
    later: f64,
    /// Its rivers drawn as lines over every step.
    pub rivers: bool,
    /// The level its near pictures are held at (none: as near as it is).
    pub held: Option<u32>,
    /// Where its star stands (`Step::Lit`).
    pub star: super::lit::Star,
    /// How much of its near picture is land, shallows, shelves and deeper, a level each (`Step::Coast`).
    pub shares: Vec<[f64; 4]>,
    /// The world its map is of, the world's view's (the Worlds tab opens another), and its map.
    of: Option<world::worlds::Which>,
    pub mapped: Option<Arc<Mapped>>,
    /// The world's own map, while one made by hand is shown; the numbers that one was made by, and those being made.
    own: Option<Arc<Mapped>>,
    pub tried: Option<Tried>,
    trying: Option<(Tried, Asked<Mapped>)>,
    /// Where its gate stands on its map.
    gate: V3,
    pictures: HashMap<Of, TextureHandle>,
    painting: Option<(Of, Asked<Vec<u8>>)>,
    /// What its map's own stages left, made again the first time a stage's step is shown (`Step::staged`).
    stages: Option<Arc<world::map::Stages>>,
    staging: Option<Asked<world::map::Stages>>,
    /// Its map's covers, made once (the readout's); its rivers' lines.
    covers: Option<Arc<Vec<Option<QuickBiome>>>>,
    covering: Option<Asked<Vec<Option<QuickBiome>>>>,
    lines: Option<Arc<Vec<(V3, V3, f32)>>>,
    lining: Option<Asked<Vec<(V3, V3, f32)>>>,
    /// Its near picture shown, the one being made, the tiles kept for the next; the view's rectangle and since when it rests as it is.
    near: Option<(near::Asked, TextureHandle)>,
    nearing: Option<Asked<Made>>,
    tiles: near::Kept,
    /// Its land's pages for afar as they were last read back from the world's view.
    pub pages: Option<Arc<super::pages::Pages>>,
    rect: Option<Rect>,
    rests: Option<(Look, Rect, Instant)>,
    /// The way on the map under the pointer.
    pub pointed: Option<V3>,
    /// Its ground underfoot, a square round the place last clicked.
    pub under: Under,
}

/// A square of its ground (`underfoot`): the place clicked, how wide (of `ACROSS`), what of it is seen; the one read, the one being read, its picture.
#[derive(Default)]
pub struct Under {
    pub at: Option<V3>,
    pub across: usize,
    pub seen: usize,
    pub square: Option<Arc<Square>>,
    reading: Option<(V3, usize, Asked<Square>)>,
    picture: Option<((usize, super::lit::Star), TextureHandle)>,
}
impl Under {
    pub fn reading(&self) -> bool {
        self.reading.is_some()
    }
    /// Read on the pool once a place is clicked or its width changed, one at a time; its picture painted when what is seen of it changes.
    pub fn beat(&mut self, ctx: &egui::Context, pool: &Pool, placed: &Arc<world::worlds::Placed>, star: super::lit::Star) -> Option<egui::TextureId> {
        if let Some((.., asked)) = &mut self.reading
            && let State::Done(s) = asked.take()
        {
            (self.square, self.reading, self.picture) = (Some(Arc::new(s)), None, None);
        }
        let at = self.at?;
        let km = ACROSS[self.across.min(ACROSS.len() - 1)];
        if self.reading.is_none() && self.square.as_ref().is_none_or(|s| s.at != at || s.km != km) {
            let p = placed.clone();
            self.reading = Some((at, self.across, pool.ask(Need::UnderTheFeet, move |_| Square::read(&p, at, km))));
        }
        let square = self.square.as_ref()?;
        let of = (self.seen, star);
        if self.picture.as_ref().is_none_or(|(o, _)| *o != of) {
            let image = egui::ColorImage::from_rgba_unmultiplied([SIDE, SIDE], &square.painted(Seen::ALL[self.seen.min(Seen::ALL.len() - 1)], star));
            self.picture = Some((of, ctx.load_texture("planet underfoot", image, TextureOptions::LINEAR)));
        }
        self.picture.as_ref().map(|(_, t)| t.id())
    }
}

impl Default for Viewed {
    fn default() -> Viewed {
        Viewed {
            step: Step::Sea,
            look: Look { globe: true, middle: [0.0, 0.0], near: 1.0 },
            when: None,
            later: 0.5,
            rivers: false,
            held: None,
            star: super::lit::STAR,
            shares: Vec::new(),
            of: None,
            mapped: None,
            own: None,
            tried: None,
            trying: None,
            gate: [0.0, 1.0, 0.0],
            pictures: HashMap::new(),
            painting: None,
            stages: None,
            staging: None,
            covers: None,
            covering: None,
            lines: None,
            lining: None,
            near: None,
            nearing: None,
            tiles: HashMap::new(),
            pages: None,
            rect: None,
            rests: None,
            pointed: None,
            under: Under { across: 2, ..Under::default() },
        }
    }
}

impl Viewed {
    /// Each frame: the world's map taken again once it is another world's (looking at its gate), its step's picture asked for, what came put on
    /// the card; its near picture asked once the view rests.
    pub fn beat(&mut self, ctx: &egui::Context, pool: &Pool, world: &mut crate::view::View) {
        let which = world.flown.which();
        if self.of != Some(which) {
            let place = world.flown.over.place();
            let (mapped, gate) = (place.mapped.clone(), place.gate.place.up);
            self.look.middle = super::drawn::degrees(mapped.facts.seed, gate);
            (self.of, self.mapped, self.own, self.gate, self.tried, self.trying) = (Some(which), Some(mapped.clone()), Some(mapped), gate, None, None);
            self.fresh();
        }
        self.later = world.flown.over.light.sky.tones.later();
        self.took(ctx);
        let Some(mapped) = self.mapped.clone() else { return };
        let of = self.of_now();
        if self.step.paged() {
            self.paged(pool, (of, mapped.facts.seed), world);
        } else if self.step.staged() && self.stages.is_none() {
            if self.staging.is_none() {
                let m = mapped.clone();
                self.staging = Some(pool.ask(Need::UnderTheFeet, move |_| super::painted::stages(&m)));
            }
        } else if self.painting.is_none() && !self.pictures.contains_key(&of) {
            let (step, when, m, s, star) = (self.step, self.moment(), mapped.clone(), self.stages.clone(), self.star);
            let of_it = move || if step == Step::Lit { super::lit::whole(&m, star) } else { painted(step, &m, when, s.as_deref()) };
            self.painting = Some((of, pool.ask(Need::UnderTheFeet, move |_| of_it())));
        }
        if self.covers.is_none() && self.covering.is_none() {
            let m = mapped.clone();
            self.covering = Some(pool.ask(Need::Ahead, move |_| super::painted::covers(&m)));
        }
        if self.rivers && self.lines.is_none() && self.lining.is_none() {
            let m = mapped.clone();
            self.lining = Some(pool.ask(Need::Ahead, move |_| rivers(&m, RIVERS_FROM)));
        }
        self.ask_near(pool, &mapped);
    }
    /// A step of its land's pages for afar: read back from the world's view once they are not as they were read, painted once they are.
    fn paged(&mut self, pool: &Pool, (of, seed): (Of, u32), world: &mut crate::view::View) {
        world.paged.want(&world.flown.over.land.afar);
        let Some(got) = world.paged.got.clone() else { return };
        if self.pages.as_ref().is_none_or(|p| !Arc::ptr_eq(p, &got)) {
            self.pictures.retain(|(step, _), _| !step.paged());
            (self.pages, self.near) = (Some(got.clone()), None);
        }
        if self.painting.is_none() && !self.pictures.contains_key(&of) {
            self.painting = Some((of, pool.ask(Need::UnderTheFeet, move |_| super::pages::painted(of.0, seed, &got))));
        }
    }
    /// All it made of its map let go of: another map is shown.
    fn fresh(&mut self) {
        (self.covers, self.lines, self.pointed) = (None, None, None);
        self.under = Under { across: self.under.across, seen: self.under.seen, ..Under::default() };
        (self.pictures, self.painting, self.covering, self.lining, self.near, self.nearing) = (HashMap::new(), None, None, None, None, None);
        (self.stages, self.staging) = (None, None);
        self.tiles.clear();
        self.pages = None;
    }
    /// A map made by hand asked for: the world's facts with these numbers (`Tried`), made on the pool, shown once made.
    pub fn try_numbers(&mut self, pool: &Pool, t: Tried) {
        let Some(own) = self.own.clone() else { return };
        self.trying = Some((t, pool.ask(Need::Ahead, move |_| t.made(&own.facts))));
    }
    /// The world's own map shown again.
    pub fn own_map(&mut self) {
        if self.tried.is_some() || self.trying.is_some() {
            (self.mapped, self.tried, self.trying) = (self.own.clone(), None, None);
            self.fresh();
        }
    }
    /// The numbers of a map being made by hand.
    pub fn making(&self) -> Option<Tried> {
        self.trying.as_ref().map(|(t, _)| *t)
    }
    /// The world's own facts.
    pub fn own_facts(&self) -> Option<&world::worlds::Facts> {
        self.own.as_ref().map(|m| m.facts.as_ref())
    }
    /// What the pool made, taken: pictures, covers, lines, the near picture, a map made by hand.
    fn took(&mut self, ctx: &egui::Context) {
        if let Some((t, asked)) = &mut self.trying
            && let State::Done(made) = asked.take()
        {
            (self.mapped, self.tried, self.trying) = (Some(Arc::new(made)), Some(*t), None);
            self.fresh();
        }
        if let Some((of, asked)) = &mut self.painting
            && let State::Done(rgba) = asked.take()
        {
            if self.pictures.len() > 24 {
                self.pictures.clear();
            }
            let image = egui::ColorImage::from_rgba_unmultiplied([WIDE, HIGH], &rgba);
            self.pictures.insert(*of, ctx.load_texture(format!("planet {}", of.0.name()), image, TextureOptions::LINEAR));
            self.painting = None;
        }
        if let Some(asked) = &mut self.staging
            && let State::Done(s) = asked.take()
        {
            (self.stages, self.staging) = (Some(Arc::new(s)), None);
        }
        if let Some(asked) = &mut self.covering
            && let State::Done(c) = asked.take()
        {
            (self.covers, self.covering) = (Some(Arc::new(c)), None);
        }
        if let Some(asked) = &mut self.lining
            && let State::Done(l) = asked.take()
        {
            (self.lines, self.lining) = (Some(Arc::new(l)), None);
        }
        if let Some(asked) = &mut self.nearing
            && let State::Done(made) = asked.take()
        {
            if self.tiles.len() + made.tiles.len() > near::KEPT {
                self.tiles.clear();
            }
            self.tiles.extend(made.tiles);
            let image = egui::ColorImage::from_rgba_unmultiplied(made.size, &made.rgba);
            self.shares = made.shares;
            self.near = Some((made.asked, ctx.load_texture("planet near", image, TextureOptions::LINEAR)));
            self.nearing = None;
        }
    }
    /// The near picture asked, once the view has rested as it is and shows finer than its map: one at a time, the last one let go once another is.
    fn ask_near(&mut self, pool: &Pool, mapped: &Arc<Mapped>) {
        let Some(r) = self.rect else { return };
        let now = Instant::now();
        match self.rests {
            Some((look, rect, _)) if look == self.look && rect == r => {}
            _ => self.rests = Some((self.look, r, now)),
        }
        let radius = mapped.map.radius_km;
        let level = self.held.map_or_else(|| near::level_for(self.look, r, radius), |l| l.min(world::tiles::finest(radius)));
        let rested = self.rests.is_some_and(|(.., since)| now - since >= RESTS);
        let asked = near::Asked { step: self.step, look: self.look, rect: r, when: self.moment(), level, wanted: level, rivers: self.rivers, star: self.star };
        let shown = self.near.as_ref().is_some_and(|(a, _)| *a == near::Asked { level: a.level, ..asked });
        if !rested || level == 0 || !self.step.finer() || shown || self.nearing.is_some() {
            return;
        }
        if let Some(pages) = self.pages.clone().filter(|_| self.step.paged()) {
            let seed = mapped.facts.seed;
            self.nearing = Some(pool.ask(Need::UnderTheFeet, move |_| super::pages::near(asked, seed, &pages)));
            return;
        }
        let (m, kept) = (mapped.clone(), self.tiles.clone());
        self.nearing = Some(pool.ask(Need::UnderTheFeet, move |_| near::near(asked, &m, &kept, world::map::crew::Crew(None))));
    }
    /// Its moment of the year, as its pictures are made at it.
    pub fn moment(&self) -> Option<When> {
        self.when.filter(|_| self.step.seasonal()).map(|phase| When { phase, later: self.later })
    }
    fn of_now(&self) -> Of {
        let star = (self.step == Step::Lit).then(|| self.star[0].round() as u32 * 1000 + self.star[1].round() as u32);
        (self.step, star.or_else(|| self.moment().map(|w| (w.phase.rem_euclid(1.0) * 96.0).round() as u32)))
    }
    /// Whether its step's picture, or its near one, is being painted.
    pub fn painting(&self) -> bool {
        (self.painting.is_some() && !self.pictures.contains_key(&self.of_now())) || self.nearing.is_some() || self.staging.is_some()
    }
    /// The level its near picture shows (0: its map's own).
    pub fn level(&self) -> u32 {
        self.near.as_ref().filter(|(a, _)| a.look == self.look && a.step == self.step).map_or(0, |(a, _)| a.level)
    }
    /// What is told of the place under the pointer (`super::told`).
    pub fn told(&self) -> Option<Vec<(String, String)>> {
        let (mapped, covers, d) = (self.mapped.as_ref()?, self.covers.as_ref()?, self.pointed?);
        let mut lines = super::told(self.step, mapped, covers, d, (self.moment(), self.stages.as_deref()));
        if let Some(pages) = self.pages.as_ref().filter(|_| self.step.paged()) {
            lines.splice(2..2, super::pages::told(pages, d, mapped.map.radius_km));
        }
        if self.step.levelled() {
            lines.splice(2..2, super::levels::told(mapped, &self.tiles, d));
        }
        if self.step == Step::Lit {
            let (level, radius) = (self.level(), mapped.map.radius_km);
            let light = match super::lit::taken(mapped, &self.tiles, level, d, self.star) {
                None => "in the shade another throws".to_string(),
                Some(t) => format!("{:.0} % of it, level ground {:.0} %", 100.0 * t, 100.0 * self.star[0].to_radians().sin()),
            };
            lines.splice(2..2, [("Its star's light".to_string(), light), ("Its heights".to_string(), format!("drawn {:.1} times as high", super::lit::raised(level, radius)))]);
        }
        Some(lines)
    }
    /// The middle looked at taken back to its gate.
    pub fn home(&mut self) {
        if let Some(m) = &self.mapped {
            self.look.middle = super::drawn::degrees(m.facts.seed, self.gate);
        }
    }

    /// Drawn in the View, over `r`: the mouse held turns it, the wheel brings it nearer; the place under the pointer kept.
    pub fn ui(&mut self, ui: &mut egui::Ui, r: Rect) {
        self.rect = Some(r);
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, Color32::from_rgb(4, 10, 18));
        let response = ui.interact(r, ui.scope_id().with("planet"), Sense::click_and_drag());
        let Some(mapped) = self.mapped.clone() else { return };
        let seed = mapped.facts.seed;
        if response.dragged() {
            self.look.middle = turned(self.look, r, response.drag_delta());
        }
        if response.hovered() {
            let wheel = ui.input(|i| i.smooth_scroll_delta.y);
            self.look.near = (self.look.near * f64::from(wheel * 0.002).exp()).clamp(NEAR[0], NEAR[1]);
        }
        self.pointed = response.hover_pos().and_then(|at| under(seed, self.look, r, at));
        // (A place clicked: its ground underfoot, on the world's own map alone.)
        if response.clicked() && self.tried.is_none() {
            self.under.at = self.pointed.or(self.under.at);
        }
        match self.pictures.get(&self.of_now()).or_else(|| self.pictures.values().next()) {
            Some(t) => drop(p.add(egui::Shape::mesh(mesh(t.id(), seed, self.look, r)))),
            None => drop(p.text(r.center(), Align2::CENTER_CENTER, "PAINTING THE PLANET…", look::titled(0.9), look::SECOND)),
        }
        // (Its near picture, while the view is as it was made for.)
        let near = self
            .near
            .as_ref()
            .filter(|(a, _)| a.level > 0 && a.look == self.look && a.rect == r && a.step == self.step && a.when == self.moment() && (a.star == self.star || a.step != Step::Lit) && self.held.is_none_or(|l| a.wanted == l));
        if let Some((_, t)) = near {
            p.image(t.id(), r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        // (Its rivers' lines from its map's cells, while its near picture, which has its finer tiles' own, is not shown.)
        if let Some(lines) = self.lines.as_ref().filter(|_| self.rivers && near.is_none()) {
            let wide = if self.look.globe { f32::INFINITY } else { super::drawn::flat(r, self.look.near).width() / 4.0 };
            for (a, b, share) in lines.iter() {
                if let (Some(x), Some(y)) = (drawn_at(seed, self.look, r, *a), drawn_at(seed, self.look, r, *b))
                    && (x.x - y.x).abs() < wide
                {
                    p.line_segment([x, y], Stroke::new(0.6 + 2.4 * share, Color32::from_rgb(60, 150, 255).gamma_multiply(0.5 + 0.5 * share)));
                }
            }
        }
        // (Its volcanoes and craters, over its land before its sea and in their own step.)
        if matches!(self.step, Step::Raw | Step::Volcanoes) {
            super::fiery::drawn(&p, &mapped, self.look, r);
        }
        if self.look.globe {
            let (c, radius) = super::drawn::globe(r, self.look.near);
            p.circle_stroke(c, radius, Stroke::new(1.0, look::SECOND.gamma_multiply(0.5)));
        }
        // (Its gate, on the world's own map.)
        if let Some(at) = drawn_at(seed, self.look, r, self.gate).filter(|_| self.tried.is_none()) {
            p.circle_stroke(at, 7.0, Stroke::new(2.0, look::AMBER));
            p.text(at + egui::vec2(10.0, -10.0), Align2::LEFT_BOTTOM, "GATE", look::strong(0.75), look::AMBER);
        }
        if let Some(at) = self.under.at.and_then(|d| drawn_at(seed, self.look, r, d)) {
            p.rect_stroke(Rect::from_center_size(at, egui::vec2(9.0, 9.0)), 0.0, Stroke::new(1.5, look::CYAN), egui::StrokeKind::Middle);
        }
        if let Some(at) = self.pointed.and_then(|d| drawn_at(seed, self.look, r, d)) {
            p.circle_stroke(at, 4.0, Stroke::new(1.5, look::CYAN));
        }
    }
}
