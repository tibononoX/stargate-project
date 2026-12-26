//! The land's places and the destinations, on the HUD in every mode (rust/docs/systems/the-jumpers-hud-places.md, phase 5; the second round's
//! `place`, `brackets` and `dock` in docs/jumper-plan/14-hud/edge.html). Places from the planet's making, found once a world on its map (its lakes, its
//! volcanoes and craters, its mountains, its great rivers' mouths), each with one fact of its own numbers: far from where one looks a bare cyan diamond,
//! near the view's middle its name and its fact; big ones seen from farther, as one climbs. Destinations, gold, never folded: the gate, and in space its
//! world's moons and the system's planets, bracketed where they are, how far and how soon; out of sight, docked on the glass's edge.
use core::fmt::Write;
use std::sync::Arc;
use web_time::Instant;

use base::jobs::{self, Asked, Need, Pool};
use rules::bodies::Role;
use sim::space::{Body, Which as Key};
use world::map::volcanoes::{Kind, State};
use world::worlds::{Placed, Which};

use crate::hud_dock::{Glass, Marked, dock};
use crate::hud_names::Names;
use crate::hud_painter::{Align, CYAN, GOLD, Ink, PALE, Painter, Pen, WHITE, Words};
use crate::hud_space::{From, Soon, time};

/// Within this, m, every place is shown; past it, those as big as so many times their size (km) away.
const NEAR: f64 = 400_000.0;
const SEEN_BY_SIZE: f64 = 40.0;
/// Within so far of the view's middle (radians), a place opens: its name and its fact; so many at most.
const OPENS: f64 = 0.21;
const OPEN: usize = 3;
/// So many places considered a frame at most, the nearest the view's middle first.
const MOST: usize = 24;
/// A river's mouth is a place where so much flows at least, m³/s; mountains, where the map's cell stands so high (m over the sea) and is so mountainous.
const GREAT_RIVER: f32 = 5_000.0;
const MOUNTAINS: f32 = 2_500.0;
const RUGGED: f32 = 0.5;
/// A volcano is a place from so high (m), or burning; a crater or a caldera from so wide (km).
const BIG_VOLCANO: f64 = 2_000.0;
const BIG_CRATER: f64 = 15.0;
/// A lake is a place from so wide, km².
const LAKE: f64 = 100.0;
/// Closing on a destination faster than this, m/s, how soon is said; within this, s.
const CLOSING: f64 = 1.0;
const SOON: f64 = 3_600.0;

/// A place of the land: its way from the planet's middle (the land's frame), how high (m over the gate's ground), what it is, its one fact, how big
/// (km).
#[derive(Clone, Copy)]
pub struct Place {
    pub way: [f64; 3],
    pub high: f64,
    pub what: &'static str,
    pub fact: Words,
    pub size: f64,
}

/// What it keeps from frame to frame: the world its places are of, its places, its system's bodies' names, the places seen this frame.
#[derive(Default)]
pub struct Places {
    of: Option<Which>,
    pub list: Vec<Place>,
    bodies: Vec<String>,
    seen: Vec<(f64, usize, [f64; 2])>,
    /// The boxes of the places opened this frame, px: their marks and their words.
    opened: [[f64; 4]; OPEN],
    /// The names on its rivers and its ranges (`hud_names.rs`), whether they are wanted.
    names: Names,
    pub named: bool,
    /// The destinations marked this frame, and when; those of the world left as it was left, since when.
    marked: Vec<Marking>,
    laid: Option<Instant>,
    was: Vec<Marking>,
    left: Option<f64>,
    /// Its places and its names, found on a job's thread as another world's frame takes the jumper; how long they have been there, s.
    finding: Option<(Which, Asked<(Vec<Place>, Names)>)>,
    there: f64,
    /// How long after the last this frame is, s; which of the system's bodies its own world is.
    pub since: f64,
    pub me: usize,
}
/// So long the marks of one world take to give way to another's, s: at once, they told the frame in which its own took the jumper (the owner, 2026-12-25:
/// "user shouldn't be able to tell when it happens").
const GIVES_WAY: f64 = 0.8;
/// A destination as it is marked: which of the system's bodies (none: the gate), its way from the eye as the window has it, m, its radius, what is said.
#[derive(Clone, Copy)]
struct Marking {
    of: Option<u32>,
    way: [f64; 3],
    radius: f64,
    said: Words,
    /// Where it was docked and the way it pointed; how far that is from where another world's marks leave it room (px).
    docked: Option<([f64; 2], [f64; 2])>,
    off: Option<[f64; 2]>,
}

/// What it is laid on this frame: the eye (`From`), the glass, the box the figures take (kept clear), the mode's being space, where the gate is (its way
/// from the planet's middle), the sky's bodies, how fast it goes (on the chart's axes at the eye).
pub struct Here<'a> {
    pub from: &'a From<'a>,
    pub glass: &'a Glass<'a>,
    pub figures: Option<[f64; 4]>,
    pub space: bool,
    pub gate: Option<[f64; 3]>,
    pub bodies: &'a [Body],
    pub going: Option<[f64; 3]>,
    /// The body kept as the target (a display's row picked): marked even where it is not seen.
    pub kept: Option<u32>,
    /// How soon it is there (`arriving.rs`).
    pub soon: Soon,
}

impl Places {
    /// Its world's places found anew, where its world has changed: once a world.
    pub fn of(&mut self, place: &Arc<Placed>, pool: Option<&Pool>, bodies: &rules::bodies::SystemBodies) {
        let which = place.mapped.facts.which;
        self.there += self.since;
        if let Some((of, asked)) = &mut self.finding {
            match asked.take() {
                jobs::State::Waiting => {}
                jobs::State::Done((list, names)) if *of == which => (self.list, self.names, self.finding, self.there) = (list, names, None, 0.0),
                jobs::State::Done(_) | jobs::State::Failed => self.finding = None,
            }
        }
        if self.of == Some(which) {
            return;
        }
        self.of = Some(which);
        // (Those marked as it was left go by and by, if any were a moment ago.)
        self.was.clear();
        self.left = self.laid.filter(|l| l.elapsed().as_secs_f64() < crate::hud::SHOWN).map(|_| -self.since);
        if self.left.is_some() {
            self.was.append(&mut self.marked);
        }
        // (Played on, on a job's thread: they took 11 ms of the frame that came to them.)
        (self.list, self.names, self.finding, self.there) = (Vec::new(), Names::default(), None, GIVES_WAY);
        let place = place.clone();
        let find = move || (found(&place), Names::of(&place, &|way| coarse(&place, way).max(sea(&place).unwrap_or(f64::NEG_INFINITY))));
        match pool {
            Some(pool) => self.finding = Some((which, pool.ask(Need::UnderTheFeet, move |_| find()))),
            None => (self.list, self.names) = find(),
        }
        self.bodies = (0..bodies.bodies.len()).map(|i| name(bodies, i)).collect();
        self.seen = Vec::with_capacity(MOST);
    }

    /// The places and the destinations this frame.
    pub fn lay(&mut self, p: &mut Painter, h: &Here<'_>) {
        // (Just come from another world: how much of its marks there is still, `less` of this one's.)
        self.left = self.left.map(|l| l + self.since);
        let less = self.left.map_or(0.0, |l| (1.0 - l / GIVES_WAY).clamp(0.0, 1.0) as f32);
        if less == 0.0 {
            (self.left, _) = (None, self.was.clear());
        }
        p.less = less.max((1.0 - self.there / GIVES_WAY).clamp(0.0, 1.0) as f32);
        self.places(p, h);
        self.marked.clear();
        let (marked, was) = (&mut self.marked, &mut self.was);
        let mut marks = |p: &mut Painter, of: Option<u32>, at: [f64; 3], (name, radius): (&str, f64)| {
            let mut m = Marking { of, ..destined(h, at, radius) };
            let mut placed = h.glass.marked_clear(m.way);
            let was = was.iter_mut().find(|w| w.of == of);
            p.less = if was.is_some() { 0.0 } else { less };
            // (Docked aside of what else is marked, and that is another world's now: from where it was to its own place, softly.)
            if let (Some(w), Some(Marked::Docked(to, _))) = (was, &mut placed) {
                let own = *to;
                let from = *w.off.get_or_insert_with(|| w.docked.map_or([0.0; 2], |(d, _)| [d[0] - own[0], d[1] - own[1]]));
                *to = [own[0] + from[0] * f64::from(less), own[1] + from[1] * f64::from(less)];
            }
            m.docked = if let Some(Marked::Docked(to, dir)) = placed { Some((to, dir)) } else { None };
            self::marks(p, h, &m, placed, name);
            marked.push(m);
        };
        // (Those seen through the glass first, so that the docks keep clear of their words.)
        for docked in [false, true] {
            if let Some(gate) = h.gate.filter(|g| is_docked(h, *g) == docked) {
                marks(p, None, gate, ("Stargate", 0.0));
            }
            if !h.space {
                continue;
            }
            for b in h.bodies.iter().filter(|b| matches!(b.key, Key::Moon(_) | Key::Planet(_) | Key::Giant | Key::GiantMoon(_))) {
                let name = b.id.and_then(|i| self.bodies.get(i as usize)).map_or("", String::as_str);
                // (A planet of the system marked only where it is seen; its own moons and the giant always.)
                let always = !matches!(b.key, Key::Planet(_)) || b.id.is_some() && b.id == h.kept;
                if (always || on_glass(h, b.at)) && is_docked(h, b.at) == docked {
                    marks(p, b.id, b.at, (name, b.radius));
                }
            }
        }
        // (Those of the world left, where they were seen last.)
        p.less = 1.0 - less;
        for w in self.was.iter().filter(|w| !self.marked.iter().any(|m| m.of == w.of)) {
            let name = w.of.map_or("Stargate", |i| self.bodies.get(i as usize).map_or("", String::as_str));
            self::marks(p, h, w, w.docked.map(|(at, dir)| Marked::Docked(at, dir)).or_else(|| h.glass.marked_clear(w.way)), name);
        }
        p.less = 0.0;
        self.laid = Some(Instant::now());
    }

    /// The names on its rivers and its ranges, the places laid: the jumper so high over the ground, m.
    pub fn name(&mut self, p: &mut Painter, h: &Here<'_>, high: f64) {
        self.names.lay(p, h, (high, self.named), &self.opened);
    }
    /// A body's name, as the star map says it.
    pub fn name_of(&self, id: u32) -> &str {
        self.bodies.get(id as usize).map_or("", String::as_str)
    }

    fn places(&mut self, p: &mut Painter, h: &Here<'_>) {
        let (lens, u) = (h.glass.lens, p.unit);
        self.seen.clear();
        let r = h.from.radius;
        // (First by the angle round the planet alone, cheap: none past the horizon, nor farther than it is seen from.)
        let up = h.from.at.up;
        let horizon = (r / (r + h.from.at.y.max(0.0) + 9_000.0)).acos() + 0.02;
        for (k, q) in self.list.iter().enumerate() {
            let reach = (NEAR.max(SEEN_BY_SIZE * q.size * 1000.0) / r).min(horizon);
            if dot(q.way, up) < reach.cos() {
                continue;
            }
            let at = scale(q.way, r + q.high);
            let Some(e) = h.from.seen(at) else { continue };
            let far = length(e);
            if far > NEAR && far > SEEN_BY_SIZE * q.size * 1000.0 {
                continue;
            }
            let t = lens.turned(e);
            let Some(w) = lens.on_window(t).filter(|w| h.glass.through(*w) && !h.glass.on_tabs([w[0], w[1], w[0], w[1]], 6.0 * u)) else { continue };
            let off = (t[0].hypot(t[1]) / t[2].max(1e-9)).atan();
            if self.seen.len() < MOST {
                self.seen.push((off, k, w));
            } else if let Some(worst) = self.seen.iter_mut().max_by(|a, b| a.0.total_cmp(&b.0)).filter(|s| s.0 > off) {
                *worst = (off, k, w);
            }
        }
        self.seen.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut opened = 0;
        self.opened = [[0.0; 4]; OPEN];
        for &(off, k, w) in &self.seen {
            let q = &self.list[k];
            let open = off < OPENS && opened < OPEN && h.figures.is_none_or(|f| !(w[0] > f[0] - 160.0 * u && w[0] < f[2] && w[1] > f[1] && w[1] < f[3] + 50.0 * u));
            // (Nor opened where its words would run over a display's.)
            let open = open && !h.glass.kept([w[0], w[1] - 46.0 * u, w[0] + 90.0 * u, w[1]], 2.0 * u);
            mark(p, w, open.then_some((q.what, q.fact.as_str())));
            if open {
                self.opened[opened] = [w[0] - 10.0 * u, w[1] - 48.0 * u, w[0] + 110.0 * u, w[1] + 10.0 * u];
                opened += 1;
            }
        }
    }
}

/// A place's mark: a diamond, cyan; opened, a stalk up from it, its name over its fact.
fn mark(p: &mut Painter, w: [f64; 2], said: Option<(&str, &str)>) {
    let u = p.unit;
    let d = 5.0 * u;
    let pen = Pen::of(CYAN, if said.is_some() { 1.0 } else { 0.65 }, 1.6);
    p.path(&[[w[0], w[1] - d], [w[0] + d, w[1]], [w[0], w[1] + d], [w[0] - d, w[1]]], &pen, true);
    let Some((what, fact)) = said else { return };
    let top = if fact.is_empty() { 26.0 } else { 44.0 };
    p.line([w[0], w[1] - 6.0 * u], [w[0], w[1] - top * u], &Pen::of(CYAN, 1.0, 1.1));
    let name_y = w[1] - (if fact.is_empty() { 18.0 } else { 33.0 }) * u;
    p.word([w[0] + 7.0 * u, name_y], what, &Ink { size: 2, colour: WHITE, alpha: 1.0, spacing: 0.0 }, Align::Start);
    if !fact.is_empty() {
        p.word([w[0] + 7.0 * u, w[1] - 15.0 * u], fact, &Ink { size: 3, colour: CYAN, alpha: 1.0, spacing: 0.0 }, Align::Start);
    }
}

/// Whether a destination (its place from the planet's middle) is out of sight through the glass, to be docked.
fn is_docked(h: &Here<'_>, at: [f64; 3]) -> bool {
    !on_glass(h, at)
}

/// A destination (its place from the planet's middle; its name and radius, m): bracketed where it is seen through the glass, its name, how far to it
/// (to its ground) and how soon one is there, where that is known; else docked on the glass's edge, the same said.
pub(crate) fn destination(p: &mut Painter, h: &Here<'_>, at: [f64; 3], (name, radius): (&str, f64)) {
    let m = destined(h, at, radius);
    marks(p, h, &m, h.glass.marked_clear(m.way), name);
}
/// The same, as it is to be marked.
fn destined(h: &Here<'_>, at: [f64; 3], radius: f64) -> Marking {
    let e = h.from.way(at);
    let far = (length(e) - radius).max(0.0);
    let mut said = Words::default();
    distance(far, &mut said);
    let soon = match h.soon {
        Soon::Told(of) => of.filter(|t| t.0 == at).map(|t| t.1),
        Soon::Closing => h.going.map(|v| far / (dot(v, e) / length(e).max(1e-9)).max(0.0)).filter(|t| *t < SOON.min(far / CLOSING)),
    };
    if let Some(t) = soon {
        let _ = write!(said, " · ");
        time(t, &mut said);
    }
    Marking { of: None, way: h.glass.lens.turned(e), radius, said, docked: None, off: None }
}
/// A destination marked, `placed` on the glass: `destination`.
fn marks(p: &mut Painter, h: &Here<'_>, m: &Marking, placed: Option<Marked>, name: &str) {
    let (lens, u) = (h.glass.lens, p.unit);
    let Marking { way: t, radius, said, .. } = *m;
    match placed {
        Some(Marked::Seen(w)) => {
            // (As wide as it is seen, at least so wide.)
            let seen = if t[2] > 0.0 { lens.focal * radius / length(t).max(1.0) } else { 0.0 };
            let r = (seen / u + 6.0).max(13.0);
            let (first, second) = (Ink { size: 2, colour: GOLD, alpha: 1.0, spacing: 0.0 }, Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.0 });
            let off = (r + 9.0) * u;
            let (x, wide) = (w[0] + off, p.wide(name, &first).max(p.wide(said.as_str(), &second)));
            let y = w[1] - h.glass.raised([x, w[1] - 16.0 * u, x + wide, w[1] + 18.0 * u]);
            // (Behind a display out, its brackets are fainter; its words go to its other side where they would run over that one's, or are left out.)
            let on = |x0: f64| h.glass.kept([x0, y - 16.0 * u, x0 + wide, y + 18.0 * u], 2.0 * u);
            let side = if !on(x) { Some((x, Align::Start)) } else { Some((w[0] - off, Align::End)).filter(|_| w[0] - off - wide > 6.0 * u && !on(w[0] - off - wide)) };
            brackets(p, w, r, if h.glass.kept([w[0], w[1], w[0], w[1]], 0.0) { 0.4 } else { 1.0 });
            h.glass.take([w[0] + 40.0 * u, w[1]]);
            if let Some((x, align)) = side {
                p.word([x, y - 4.0 * u], name, &first, align);
                p.word([x, y + 14.0 * u], said.as_str(), &second, align);
            }
        }
        Some(Marked::Docked(at, dir)) => dock(p, h.glass, (at, dir), GOLD, (name, Some(said.as_str()))),
        None => {}
    }
}
/// Whether a place (from the planet's middle) is seen through the glass.
fn on_glass(h: &Here<'_>, at: [f64; 3]) -> bool {
    let lens = h.glass.lens;
    lens.on_window(lens.turned(h.from.way(at))).is_some_and(|w| h.glass.clear_at(w))
}
/// Four corners about a place, so far (points), gold, so strong.
fn brackets(p: &mut Painter, w: [f64; 2], r: f64, strong: f32) {
    let u = p.unit;
    let pen = Pen::of(GOLD, strong, 2.0);
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = [w[0] + a * r * u, w[1] + b * r * u];
        p.path(&[[corner[0], corner[1] - b * 6.0 * u], corner, [corner[0] - a * 6.0 * u, corner[1]]], &pen, false);
    }
}

/// The land there as its whole map has it, over the gate's ground, m; its sea's top, where it has one (`world::moment::Under` has the same).
fn coarse(place: &Placed, way: [f64; 3]) -> f64 {
    place.high(way) + place.globe.land[0]
}
fn sea(place: &Placed) -> Option<f64> {
    (place.mapped.map.kit.no_water <= 0.5).then_some(place.globe.land[0])
}
/// Its world's places, from its map: its lakes, its volcanoes and craters, its mountains, its great rivers' mouths.
fn found(place: &Placed) -> Vec<Place> {
    let mut list = Vec::new();
    let (map, plan) = (&place.mapped.map, &place.mapped.plan);
    let (size, km) = (map.size, map.radius_km);
    let way_of = |c: usize| {
        let (face, j, i) = (c / (size * size), (c / size) % size, c % size);
        world::map::ways::face_way(face, (i as f64 + 0.5) / size as f64, (j as f64 + 0.5) / size as f64)
    };
    let mut put = |on_map: [f64; 3], what: &'static str, fact: Words, size: f64, high: Option<f64>| {
        let way = place.globe.from_map(on_map);
        list.push(Place { way, high: high.unwrap_or_else(|| coarse(place, way)), what, fact, size });
    };
    let level = sea(place);
    let sea = level.unwrap_or(0.0);
    for lake in plan.water.lakes.iter().filter(|l| l.area >= LAKE && !l.plain) {
        let mut m = [0.0; 3];
        for &c in &lake.cells {
            let w = way_of(c as usize);
            m = [m[0] + w[0], m[1] + w[1], m[2] + w[2]];
        }
        let what = if lake.flat {
            "Salt flat"
        } else if lake.frozen {
            "Frozen lake"
        } else if lake.closed {
            "Salt lake"
        } else {
            "Lake"
        };
        let mut fact = Words::default();
        grouped(&mut fact, lake.area);
        let _ = write!(fact, " km²");
        put(scale(m, 1.0 / length(m).max(1e-9)), what, fact, lake.area.sqrt(), Some(sea + lake.level));
    }
    for v in plan.volcanoes.iter().chain(&plan.craters) {
        let (what, crater) = match v.kind {
            Kind::Seamount => continue,
            Kind::Impact => ("Crater", true),
            Kind::Basin => ("Basin", true),
            Kind::Caldera => ("Caldera", false),
            Kind::Shield | Kind::Giant | Kind::Swell | Kind::Strato | Kind::Patera => ("Volcano", false),
        };
        // (How wide: its crater, where it has one; else its foot.)
        let wide = if v.crater > 0.0 { v.crater } else { v.wide } * km;
        // (Only the great ones: a volcano so high, or burning; a crater or a caldera so wide.)
        if if crater || v.kind == Kind::Caldera { wide < BIG_CRATER } else { v.high < BIG_VOLCANO && v.state != State::Active } {
            continue;
        }
        // (One whose top is under the sea is no place one goes to.)
        if level.is_some_and(|sea| coarse(place, place.globe.from_map(v.at)) < sea) {
            continue;
        }
        let mut fact = Words::default();
        if crater || v.kind == Kind::Caldera {
            grouped(&mut fact, wide);
            let _ = write!(fact, " km wide");
        } else {
            let state = match v.state {
                State::Active => "active",
                State::Dormant => "dormant",
                State::Extinct => "extinct",
            };
            let _ = write!(fact, "{state} · ");
            grouped(&mut fact, v.high);
            let _ = write!(fact, " m");
        }
        put(v.at, what, fact, wide.max(1.0), None);
    }
    let w = &plan.water;
    for c in 0..map.cells.len() / 4 {
        let (high, rugged) = (map.cells[c * 4], map.cells[c * 4 + 3]);
        // (Mountains: a cell higher than those round it on its face, high and rugged.)
        if high > MOUNTAINS && rugged > RUGGED && highest_round(&map.cells, size, c) {
            let mut fact = Words::default();
            grouped(&mut fact, f64::from(high));
            let _ = write!(fact, " m");
            put(way_of(c), "Mountains", fact, km * 1.5 / size as f64, None);
        }
        // (A great river's mouth: where its water goes to the sea from the land.)
        if w.down.get(c) == Some(&-1) && !w.is_ocean(c) && w.closed.get(c) == Some(&0) && w.flow.get(c).is_some_and(|f| *f >= GREAT_RIVER) {
            let mut fact = Words::default();
            grouped(&mut fact, f64::from(w.flow[c]));
            let _ = write!(fact, " m³/s");
            put(way_of(c), "River mouth", fact, f64::from(w.flow[c]).sqrt(), None);
        }
    }
    list
}
/// Whether a cell stands higher than the eight round it on its face (one on its face's edge is not said).
fn highest_round(cells: &[f32], size: usize, c: usize) -> bool {
    let (face, j, i) = (c / (size * size), (c / size) % size, c % size);
    if i == 0 || j == 0 || i + 1 >= size || j + 1 >= size {
        return false;
    }
    let h = cells[c * 4];
    (0..3).all(|dj| (0..3).all(|di| (di == 1 && dj == 1) || cells[((face * size + j + dj - 1) * size + i + di - 1) * 4] < h))
}
/// A body's name, as the star map says it: a real one's; else by its order, a moon by what it goes round.
fn name(b: &rules::bodies::SystemBodies, i: usize) -> String {
    let x = &b.bodies[i];
    if let Some(n) = x.name {
        return n.into();
    }
    match x.role {
        Role::Star => "The star".into(),
        Role::Planet => format!("Planet {}", x.order),
        Role::Moon => {
            let up = x.parent.as_ref().and_then(|p| b.bodies.iter().position(|y| y.id == *p));
            let roman = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];
            let n = roman.get(x.order.wrapping_sub(1)).map_or_else(|| x.order.to_string(), |s| (*s).to_string());
            match up {
                Some(u) if !b.bodies[u].gate => format!("{} {n}", name(b, u)),
                _ => format!("Moon {n}"),
            }
        }
    }
}
/// A distance as the HUD says it (the owner, 2026-12-22: "The units should be ly, ls, km, m"): m, then km with a tenth, then whole km, then
/// light-seconds and light-years (`hud_painter::light`).
pub fn distance(m: f64, w: &mut Words) {
    let mut lit = Words::default();
    let _ = if m < 1_000.0 {
        write!(w, "{m:.0} m")
    } else if m < 100_000.0 {
        write!(w, "{:.1} km", m / 1000.0)
    } else if let Some(unit) = crate::hud_painter::light(m, &mut lit) {
        write!(w, "{} {unit}", lit.as_str())
    } else {
        grouped(w, m / 1000.0);
        write!(w, " km")
    };
}
/// A whole number with its thousands parted by commas.
fn grouped(w: &mut Words, v: f64) {
    let n = v.round().max(0.0) as u64;
    let (a, b, c) = (n / 1_000_000, (n / 1000) % 1000, n % 1000);
    let _ = if a > 0 {
        write!(w, "{a},{b:03},{c:03}")
    } else if b > 0 {
        write!(w, "{b},{c:03}")
    } else {
        write!(w, "{c}")
    };
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_parted_by_thousands() {
        let said = |v: f64| {
            let mut w = Words::default();
            grouped(&mut w, v);
            w.as_str().to_string()
        };
        assert_eq!([said(7.4), said(2_394.0), said(1_250_400.0)], ["7", "2,394", "1,250,400"]);
        let far = |m: f64| {
            let mut w = Words::default();
            distance(m, &mut w);
            w.as_str().to_string()
        };
        assert_eq!([far(11.2), far(2_640.0), far(113_812_000.0), far(3.97e12)], ["11 m", "2.6 km", "113,812 km", "13,242 ls"]);
    }

    /// A cell higher than all eight round it is the highest round; one with a higher neighbour, or on its face's edge, is not.
    #[test]
    fn mountains_are_the_highest_cell_round() {
        let size = 4;
        let mut cells = vec![0.0f32; 6 * size * size * 4];
        let c = (size + 1) * size + 2;
        cells[c * 4] = 2_000.0;
        assert!(highest_round(&cells, size, c));
        cells[(c + 1) * 4] = 2_500.0;
        assert!(!highest_round(&cells, size, c) && !highest_round(&cells, size, 0));
    }
}
