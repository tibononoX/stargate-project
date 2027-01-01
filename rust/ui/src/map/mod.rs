//! The star map (M), as today's (docs/webgl-features/01-maps.md): four levels, Ground, Planet, Star system, Galaxy, as tabs at its top, opened on
//! the one that fits where the player is. Ground: where one is, over the game's own view; Planet and Star system: one map in 3D (`system`), framed
//! on a body or on the whole system; Galaxy: the address book's systems (`galaxy`). All from the rules' own figures, none made up.
mod balls;
mod bodies;
mod clock;
mod galaxy;
mod grounds;
pub mod going;
pub mod ground;
mod laid;
mod looks;
pub mod marked;
mod named;
mod painted;
pub mod sights;
pub mod stands;
mod system;
mod view;

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Align2, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use rules::bodies::SystemBodies;

use crate::book;
use crate::look::{self, AMBER, CYAN, SECOND, TEXT, UNIT};
use crate::settings::Settings;
pub use grounds::{Kept, Want};
pub use laid::{decimals, kind, radius_km};
pub use stands::Stands;
use marked::{Marked, Own};
pub use system::Went;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Ground,
    Planet,
    System,
    Galaxy,
}
impl Level {
    pub const ALL: [Level; 4] = [Level::Ground, Level::Planet, Level::System, Level::Galaxy];
    pub fn name(self) -> &'static str {
        ["Ground", "Planet", "Star system", "Galaxy"][self as usize]
    }
    /// The level that fits (the owner, 2026-12-25: "flying jumper should open planet map, on foot the ground map, flying in space the system map"): on the
    /// land, on foot or in a jumper that stands; flying; in space.
    pub fn fitting(land: bool, space: bool) -> Level {
        match (land, space) {
            (true, _) => Level::Ground,
            (_, false) => Level::Planet,
            (_, true) => Level::System,
        }
    }
}

/// The planet one is on: its radius, km; its day, hours; its pull, Earth's 1; its gate's latitude and longitude, and one's own, degrees; how
/// high one is over its ground, m.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chart {
    pub radius: f64,
    pub day: f64,
    pub gravity: f64,
    pub gate: Option<[f64; 2]>,
    pub here: Option<[f64; 2]>,
    pub high: f64,
    /// Its ground on the card's cube, while it is the gate's world: its prime meridian, its east and its pole on its map's frame, by columns
    /// (today's groundFrame.ts); none, not there.
    pub ground: Option<[f64; 9]>,
}
/// What the map is told of where one is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    pub world: String,
    /// The gate's seed of the system one is in.
    pub seed: u32,
    /// The body whose pull holds one, as the rules name it; as a place has it (`sim::places`).
    pub on: Option<String>,
    pub body: String,
    /// What it is called.
    pub called: String,
    /// The scene's moment, ms.
    pub now: f64,
    pub chart: Option<Chart>,
    /// The address book's worlds: the galaxy's systems.
    pub book: Option<book::Book>,
    /// The ground's view as the game drew it; none, not drawn.
    pub seen: Option<ground::Seen>,
    /// The other worlds' grounds kept on the card, as the game has them (today's ground.ts): what their balls are drawn with.
    pub grounds: Vec<Kept>,
    pub stands: Stands,
}

/// Along the ground from one place to another, m, on a ball so big.
pub fn along([a, b]: [f64; 2], [c, d]: [f64; 2], radius_m: f64) -> f64 {
    let (a, b, c, d) = (a.to_radians(), b.to_radians(), c.to_radians(), d.to_radians());
    let h = ((c - a) / 2.0).sin().powi(2) + a.cos() * c.cos() * ((d - b) / 2.0).sin().powi(2);
    2.0 * radius_m * h.sqrt().min(1.0).asin()
}
/// So many m: "850 m", "4.2 km", "12 km".
pub fn metres(m: f64) -> String {
    // (By what it is rounded to: never "1000 m", nor "10.0 km".)
    if m < 999.5 {
        format!("{m:.0} m")
    } else if m < 9950.0 {
        format!("{:.1} km", m / 1000.0)
    } else {
        format!("{} km", system::grouped(m / 1000.0))
    }
}
/// The map's cards and lists where the last frame drew them, laid over it: what is pressed, dragged or wheeled there is not the map's (ticket 251). Asked for right
/// after the map's own `interact`, so that all that is on them lies over these.
fn covered(ui: &Ui, cards: &[Rect]) {
    for (k, r) in cards.iter().enumerate() {
        ui.interact(*r, egui::Id::NULL.with(("map card", k)), egui::Sense::CLICK | egui::Sense::DRAG);
    }
}
/// Whether the pointer is over one of them.
fn over_cards(ui: &Ui, cards: &[Rect]) -> bool {
    ui.ctx().pointer_latest_pos().is_some_and(|p| cards.iter().any(|r| r.contains(p)))
}
/// The wheel turned this frame, notches.
pub fn wheel(ui: &Ui) -> f32 {
    ui.input(|i| i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum())
}
fn latitude_longitude([a, b]: [f64; 2]) -> String {
    format!("{:.2}° {}, {:.2}° {}", a.abs(), if a >= 0.0 { "N" } else { "S" }, b.abs(), if b >= 0.0 { "E" } else { "W" })
}

/// What the map keeps while it is open: the systems made, the one shown, the galaxy's view and what was picked there.
#[derive(Default)]
pub struct State {
    made: HashMap<(u32, bool), Arc<SystemBodies>>,
    sys: Option<system::Sys>,
    /// Another world's system, come down into from the galaxy.
    visiting: Option<u32>,
    /// The body one is on, as the Planet level opened framed on it: Esc shuts the map from there.
    home: Option<usize>,
    galaxy: galaxy::Gal,
    /// Where the rules place each address: made once.
    placed: Option<Arc<rules::galaxy::Galaxy>>,
    /// The keys pressed this frame, and Shift and Ctrl held.
    pub keys: Vec<String>,
    pub shift: bool,
    pub ctrl: bool,
    last: Option<f64>,
    /// The level drawn last.
    drawn: Option<Level>,
    /// What it asks of the game's view this frame (`packet::map`), and the part of the window that is.
    pub painted: Vec<packet::map::Draw>,
    pub cut: Option<Rect>,
    /// The ground's view, kept while the game runs; what it asks this frame.
    pub ground: ground::Ground,
    pub ground_asks: Option<ground::Asks>,
    /// The worlds whose grounds are asked for this frame, the one shown biggest last.
    pub wanted: Vec<Want>,
    /// The one of the player's own marks that is picked.
    pub marked: Marked,
}
impl State {
    pub(crate) fn far(&self) -> f64 {
        self.galaxy.far()
    }
    /// Opened: it starts on the whole system or the gate's world, the clock on now, the galaxy on the whole of it, or on that system (its gate's seed).
    pub fn opened(&mut self, on: Option<u32>) {
        (self.sys, self.visiting, self.home, self.last, self.drawn) = (None, None, None, None, None);
        self.galaxy = galaxy::Gal::default();
        on.into_iter().for_each(|seed| self.galaxy.asks(seed));
        self.marked.pick(None);
    }
    fn made(&mut self, seed: u32, own: bool) -> Arc<SystemBodies> {
        self.made
            .entry((seed, own))
            .or_insert_with(|| {
                let (env, system) = system_of(seed, own);
                Arc::new(rules::bodies::system_bodies(&system, &env, seed))
            })
            .clone()
    }
    /// Esc: back a step inside the map. False: nothing to go back from, the map is shut.
    pub fn back(&mut self, level: &mut Level) -> bool {
        if (self.marked.picked.is_some() || self.marked.stood.picked.is_some()) && *level != Level::Galaxy {
            self.marked.pick(None);
            return true;
        }
        match *level {
            Level::Planet if self.home.is_some() && self.visiting.is_none() && self.sys.as_ref().and_then(system::Sys::picked) == self.home => false,
            Level::Planet | Level::System => {
                if self.sys.as_mut().is_some_and(system::Sys::up_a_step) {
                    *level = if self.sys.as_ref().is_some_and(system::Sys::framed) { Level::Planet } else { Level::System };
                    return true;
                }
                if self.visiting.is_some() {
                    *level = Level::Galaxy;
                    return true;
                }
                false
            }
            Level::Galaxy => self.galaxy.back(),
            Level::Ground => false,
        }
    }
}

/// What the map asks of the game: an address lit on the DHD (or cleared); shut.
#[derive(Default)]
pub struct Asks {
    pub book: Option<book::Asks>,
    pub shut: bool,
}

pub fn shown(ui: &mut Ui, screen: Rect, (open, words, time): (f32, f32, f64), (map, own): (Option<&Map>, &mut Own), (level, fits): (&mut Level, Option<Level>), s: &mut Settings, state: &mut State) -> (Asks, bool) {
    let mut asks = Asks::default();
    let mut changed = false;
    let dt = state.last.map_or(0.0, |l| (time - l).clamp(0.0, 0.1));
    state.last = Some(time);
    let r = screen.shrink2(vec2(2.5 * UNIT, 2.5 * UNIT));
    let r = Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - UNIT));
    // (The map fills the view, as today's: space behind it drawn by the game's view, no glass nor grid over it; the ground is the game's own view.)
    state.painted.clear();
    state.ground_asks = None;
    state.wanted.clear();
    state.cut = (open > 0.0 && *level != Level::Ground).then_some(screen);
    if words <= 0.0 {
        return (asks, changed);
    }
    ui.set_opacity(words);
    let inner = r.shrink(1.2 * UNIT);
    let Some(m) = map else {
        tabs(ui, inner, level, fits);
        ui.painter().text(inner.center(), Align2::CENTER_CENTER, "No map here", look::read(1.2), SECOND);
        return (asks, changed);
    };
    let still = s.game.motion <= 0.0;
    // (Another level asked, by a tab or a key: the Planet level framed on where one is, the Star system level on the whole of it; from another
    // world's system seen from the galaxy, back to one's own.)
    if state.drawn.is_some_and(|d| d != *level) {
        let from_afar = state.drawn == Some(Level::Galaxy) && state.visiting.is_some();
        if from_afar || (*level == Level::Planet && state.visiting.is_some()) {
            (state.visiting, state.sys) = (None, None);
        }
        if let Some(x) = state.sys.as_mut() {
            if *level == Level::System {
                x.whole();
            } else if *level == Level::Planet && !x.framed() {
                let on = m.on.as_ref().filter(|_| x.own).and_then(|id| x.b.bodies.iter().position(|y| y.id == *id));
                x.pick(on.unwrap_or(x.gate()));
            }
        }
    }
    state.marked.told(own.told.made, state.drawn.is_none());
    state.marked.follows(own.told, &m.stands, state.visiting.filter(|_| *level != Level::Ground).unwrap_or(m.seed), m.seed);
    match *level {
        Level::Ground => {
            let marks = state.keys.iter().any(|k| k == balls::MARKS);
            state.ground_asks = Some(ground::shown(ui, (screen, inner), m, &mut state.ground, (own, &mut state.marked, marks), (dt, still, ui.ctx().pixels_per_point())));
        }
        Level::Planet | Level::System => {
            if let Some(Went::Pick(seed)) = systems(ui, (screen, inner), (m, own), level, state, (dt, still)) {
                asks.book = Some(book::Asks::Pick(seed));
            }
        }
        Level::Galaxy => {
            let placed = state.placed.get_or_insert_with(|| Arc::new(rules::galaxy::Galaxy::new())).clone();
            let g = galaxy::Told { book: m.book.as_ref(), galaxy: &placed, here: m.seed, ships: &m.stands.ships, keys: &state.keys, shift: state.shift, ctrl: state.ctrl, dt, still };
            match state.galaxy.drawn(ui, (screen, inner), &g, (&mut s.book, &mut changed, own), &mut state.painted) {
                Some(galaxy::Went::Into(seed)) => {
                    state.visiting = (seed != m.seed).then_some(seed);
                    state.sys = None;
                    *level = Level::System;
                    state.drawn = Some(Level::System);
                    state.keys.clear();
                    return (asks, changed);
                }
                Some(galaxy::Went::Pick(seed)) => asks.book = Some(book::Asks::Pick(seed)),
                Some(galaxy::Went::Dhd(seed)) => {
                    if m.book.as_ref().and_then(|b| b.lit) != Some(seed) {
                        asks.book = Some(book::Asks::Pick(seed));
                    }
                    asks.shut = true;
                }
                Some(galaxy::Went::Shut) => asks.shut = true,
                None => {}
            }
        }
    }
    state.drawn = Some(*level);
    tabs(ui, inner, level, fits);
    state.keys.clear();
    (asks, changed)
}

/// The book's Earth: its seed.
pub const EARTH: u32 = 0;

/// A world's own and its system's, as the map shows them (today's planetDetails.ts `worldOf`): Earth seen from elsewhere is the real one, in the
/// Solar System; any other its seed's. (Play in 3D makes no Earth of its own yet: one on Earth's seed is on its seed's world, the map as its sky.)
pub fn system_of(seed: u32, own: bool) -> (rules::environment::Environment, rules::system::StarSystem) {
    if seed == EARTH && !own {
        return (rules::solar::earth_environment(), rules::solar::solar_system());
    }
    let env = rules::environment::seeded_planet(seed);
    let system = rules::system::star_system(&env, seed);
    (env, system)
}

/// A system's map framed on its gate's world, as the Planet level opens on it, a window `size` points, at `now` (ms), with nothing else round it:
/// what the card is told to draw (for the screens' tests).
pub fn framed(seed: u32, own: bool, size: [f32; 2], now: f64) -> packet::map::Map {
    let (env, system) = system_of(seed, own);
    let mut x = system::Sys::new(seed, Arc::new(rules::bodies::system_bodies(&system, &env, seed)), own);
    x.pick(x.gate());
    x.cam.now = x.cam.to;
    let ctx = egui::Context::default();
    let mut draws = Vec::new();
    // (Its first frames lay out its names; the third is the one drawn.)
    for _ in 0..3 {
        draws.clear();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]))), ..Default::default() };
        let mut o = ctx.run_ui(input, |ui| {
            let t = system::Told { world: "", now, on: None, chart: None, keys: &[], shift: false, ctrl: false, dt: 0.016, still: true, lit: None, grounds: &[], stands: &Default::default() };
            let r = ui.max_rect();
            let (told, mut asks) = Default::default();
            x.drawn(ui, (r, r), &t, (&mut Own { told: &told, asks: &mut asks }, &mut Marked::default()), &mut draws);
        });
        o.textures_delta.clear();
    }
    packet::map::Map { cut: [0.0, 0.0, size[0], size[1]], scale: 1.0, draws }
}

/// The Planet and Star system levels: the system shown made once, then drawn; the level it is framed at.
fn systems(ui: &mut Ui, (screen, inner): (Rect, Rect), (m, own): (&Map, &mut Own), level: &mut Level, state: &mut State, (dt, still): (f64, bool)) -> Option<Went> {
    let seed = state.visiting.unwrap_or(m.seed);
    if state.sys.as_ref().is_none_or(|x| x.seed != seed) {
        let b = state.made(seed, seed == m.seed);
        let mut x = system::Sys::new(seed, b, seed == m.seed);
        if *level == Level::Planet {
            let on = m.on.as_ref().and_then(|id| x.b.bodies.iter().position(|y| y.id == *id));
            x.pick(on.unwrap_or(x.gate()));
            x.cam.now = x.cam.to;
            state.home = if state.visiting.is_none() { x.picked() } else { None };
        }
        state.sys = Some(x);
        // (What was picked was another system's, or another world's.)
        if state.visiting.is_some() {
            state.marked.stood.picked = None;
        }
    }
    let x = state.sys.as_mut()?;
    let on = m.on.as_ref().filter(|_| x.own).and_then(|id| x.b.bodies.iter().position(|y| y.id == *id));
    let told = system::Told {
        world: &if x.own { m.world.clone() } else { rules::names::gate_world(seed) },
        now: m.now,
        on,
        chart: m.chart.as_ref(),
        keys: &state.keys,
        shift: state.shift,
        ctrl: state.ctrl,
        dt,
        still,
        lit: m.book.as_ref().and_then(|b| b.lit),
        grounds: &m.grounds,
        stands: &m.stands,
    };
    let went = x.drawn(ui, (screen, inner), &told, (own, &mut state.marked), &mut state.painted);
    state.wanted = x.wanted.clone();
    *level = match went {
        Some(Went::Galaxy) => Level::Galaxy,
        Some(Went::Ground) => Level::Ground,
        _ if x.framed() => Level::Planet,
        _ => Level::System,
    };
    went
}

/// The four levels' tabs at the top, an icon each, the one shown named under it, the one that fits marked with a dot. True: one was clicked.
fn tabs(ui: &mut Ui, r: Rect, level: &mut Level, fits: Option<Level>) -> bool {
    let cell = 3.2 * UNIT;
    let left = r.center().x - 2.0 * cell;
    let mut clicked = false;
    for (k, l) in Level::ALL.into_iter().enumerate() {
        let at = Rect::from_min_size(pos2(left + k as f32 * cell, r.top()), vec2(cell, cell));
        let mut response = ui.interact(at, egui::Id::NULL.with(("map tab", k)), Sense::click());
        if fits == Some(l) {
            response = response.on_hover_text(format!("{}: where you are", l.name()));
        } else {
            response = response.on_hover_text(l.name());
        }
        let on = *level == l;
        let p = ui.painter();
        if on || response.hovered() {
            p.rect_filled(at.shrink(0.2 * UNIT), 0.0, if on { look::CHOSEN } else { look::DEEP });
        }
        icon(p, at.shrink(0.75 * UNIT), l, if on { look::WHITE } else { CYAN });
        if fits == Some(l) {
            p.circle_filled(at.right_top() + vec2(-0.5 * UNIT, 0.5 * UNIT), 0.18 * UNIT, AMBER);
        }
        if on {
            p.text(at.center_bottom() + vec2(0.0, 0.25 * UNIT), Align2::CENTER_TOP, l.name(), look::read(0.8), TEXT);
        }
        if response.clicked() && !on {
            *level = l;
            clicked = true;
        }
    }
    clicked
}

/// A level's icon: hills and a map pin; a ringed planet; a star, two orbits, a planet on each; a two-armed spiral.
fn icon(p: &egui::Painter, r: Rect, l: Level, c: egui::Color32) {
    let s = Stroke::new(1.4, c);
    let (mid, w) = (r.center(), r.width() * 0.5);
    let at = |x: f32, y: f32| mid + vec2(x, y) * w;
    match l {
        Level::Ground => {
            p.add(Shape::line(vec![at(-1.0, 0.8), at(-0.45, 0.15), at(-0.05, 0.55), at(0.45, -0.05), at(1.0, 0.8)], s));
            p.circle_stroke(at(0.2, -0.55), 0.22 * w, s);
            p.line_segment([at(0.2, -0.33), at(0.2, 0.05)], s);
        }
        Level::Planet => {
            p.circle_stroke(mid, 0.5 * w, s);
            let ring: Vec<Pos2> = (0..=32).map(|k| (k as f32 / 32.0) * std::f32::consts::TAU).map(|a| at(0.95 * a.cos(), 0.3 * a.sin() - 0.2 * a.cos())).collect();
            p.add(Shape::line(ring, s));
        }
        Level::System => {
            p.circle_filled(mid, 0.16 * w, c);
            p.circle_stroke(mid, 0.5 * w, Stroke::new(1.0, c));
            p.circle_stroke(mid, 0.9 * w, Stroke::new(1.0, c));
            p.circle_filled(at(0.35, -0.35), 0.1 * w, c);
            p.circle_filled(at(-0.64, 0.64), 0.13 * w, c);
        }
        Level::Galaxy => {
            for turn in [0.0f32, std::f32::consts::PI] {
                let arm: Vec<Pos2> = (0..=24)
                    .map(|k| {
                        let t = k as f32 / 24.0;
                        let a = turn + t * 3.6;
                        at(t * a.cos(), t * a.sin() * 0.85)
                    })
                    .collect();
                p.add(Shape::line(arm, s));
            }
            p.circle_filled(mid, 0.12 * w, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_on_the_level_that_fits() {
        assert_eq!([(true, false), (false, false), (false, true)].map(|(l, s)| Level::fitting(l, s)), [Level::Ground, Level::Planet, Level::System]);
    }
    /// Opened on the world one is on, Esc shuts it; another body looked at, back up a step first.
    #[test]
    fn esc_shuts_it_from_where_it_opened() {
        let mut s = State::default();
        let b = s.made(3000, true);
        let mut x = system::Sys::new(3000, b, true);
        let gate = x.gate();
        x.pick(gate);
        (s.home, s.sys) = (x.picked(), Some(x));
        let mut l = Level::Planet;
        assert!(!s.back(&mut l), "shut");
        let other = (0..).find(|i| *i != gate).unwrap_or(1);
        if let Some(x) = s.sys.as_mut() {
            x.pick(other);
        }
        assert!(s.back(&mut l), "up a step");
    }

    #[test]
    fn along_the_ground_a_quarter_round_is_a_quarter_of_its_girth() {
        let quarter = along([0.0, 0.0], [0.0, 90.0], 1000.0);
        assert!((quarter - std::f64::consts::FRAC_PI_2 * 1000.0).abs() < 1e-6);
        assert_eq!(metres(850.0), "850 m");
        assert_eq!(metres(4200.0), "4.2 km");
        assert_eq!(metres(12_400.0), "12 km");
    }
}
