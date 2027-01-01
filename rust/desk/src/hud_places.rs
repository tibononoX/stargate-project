//! The land's places and the destinations, on the HUD in every mode (rust/docs/systems/the-jumpers-hud-places.md, phase 5; the second round's
//! `place`, `brackets` and `dock` in docs/jumper-plan/14-hud/edge.html). Places from the planet's making, found once a world on its map (its lakes, its
//! volcanoes and craters, its mountains, its great rivers' mouths), each with one fact of its own numbers: far from where one looks a bare cyan diamond,
//! near the view's middle its name and its fact; big ones seen from farther, as one climbs. The gate, and in space every body of the system in view, a small
//! mark over it with its name, how far as one looks at it. What is picked, gold: bracketed where it is, how far and how soon; out of sight, an arrow to it.
use core::fmt::Write;
use std::sync::Arc;
use web_time::Instant;

use base::jobs::{self, Asked, Need, Pool};
use sim::space::{Body, Which as Key};
use world::worlds::{Placed, Which};

use ui::settings::WorldNames;

use crate::caved::Caved;
use crate::hud_dock::{Glass, Marked, pointed};
use crate::hud_names::Names;
use crate::hud_painter::{Align, CYAN, GOLD, Ink, PALE, Painter, Pen, WHITE, Words};
use crate::hud_sights::{Kind, Place, Truing, found, met};
use crate::hud_space::{From, Soon, beyond, time};

/// Within this, m, every place is shown; past it, those as big as so many times their size (km) away.
pub(crate) const NEAR: f64 = 400_000.0;
/// A name longer than so many letters has no room in a row of the list.
const LONG: usize = 20;
const SEEN_BY_SIZE: f64 = 40.0;
/// A cave, small as it is, from nearer alone.
const CAVE_SEEN: f64 = 20_000.0;
/// Within so far of the view's middle (radians), a place opens: its name and its fact; so many at most.
const OPENS: f64 = 0.21;
const OPEN: usize = 3;
/// So many places considered a frame at most, the nearest the view's middle first.
const MOST: usize = 24;
/// Half as high as the gate is, m: its mark is over it.
const GATE: f64 = 3.4;
/// Closing on a destination faster than this, m/s, how soon is said; within this, s.
const CLOSING: f64 = 1.0;
const SOON: f64 = 3_600.0;

/// What it keeps from frame to frame: the world its places are of, its places, its system's bodies' names, the places seen this frame.
#[derive(Default)]
pub struct Places {
    of: Option<Which>,
    pub list: Vec<Place>,
    /// How many times its list has changed; its places read on their true ground.
    pub told: u32,
    truing: Truing,
    /// How many caves had been found as they were last told.
    caves: u32,
    bodies: Vec<String>,
    seen: Vec<(f64, usize, [f64; 2])>,
    /// The boxes of the places opened this frame, px: their marks and their words.
    opened: [[f64; 4]; OPEN],
    /// The names on its rivers and its ranges (`hud_names.rs`), whether they are wanted.
    names: Names,
    pub named: bool,
    /// Which of the sky's bodies are named over them, as the player has it.
    pub worlds: WorldNames,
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
    /// The side the target is told to turn to, all but behind (`Glass::side`).
    side: f64,
    /// The body picked as it was marked this frame: it goes by and by too as another world takes the jumper.
    aimed: Option<Marking>,
    /// How far what is picked is and how soon it is there, as it was marked this frame.
    pub far: Words,
    /// What the ship's nose is on, not picked: its key would pick it; how far its mark has grown for that, 0 to 1.
    pointed: (Option<Pointed>, f64),
}
/// What a nose may be on: the gate, one of the sky's bodies, a place of the list, one's own mark (where, its name).
#[derive(Clone, Copy, PartialEq)]
pub enum Pointed {
    Gate,
    Body(u32),
    Place(usize),
    Mark([f64; 3], Words),
}
/// How long a mark takes to grow as the nose comes on it, s; by how much, and how strong the corners round it (the owner, 2027-01-01: "its icon should get a little bit bigger to hint
/// that you can select it, or some kind of intermediary visual display between unselected and selected").
const GROWS: f64 = 0.15;
const GROWN: f64 = 0.5;
const CORNERS: f32 = 0.95;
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
    /// Where what is picked is (`Places::target` marks it).
    pub picked: Option<[f64; 3]>,
    /// How soon it is there (`arriving.rs`).
    pub soon: Soon,
}

impl Places {
    /// What the ship's nose is on now.
    pub fn points(&mut self, to: Option<Pointed>) {
        if self.pointed.0 != to {
            self.pointed = (to, 0.0);
        }
    }
    /// How far its mark has grown, of one: 0, the nose is not on it.
    fn grown(&self, of: impl Fn(&Pointed) -> bool) -> f64 {
        let t = self.pointed.1;
        if self.pointed.0.as_ref().is_some_and(of) { t * t * (3.0 - 2.0 * t) } else { 0.0 }
    }
    /// Its world's places found anew, where its world has changed: once a world.
    pub fn of(&mut self, place: &Arc<Placed>, pool: Option<&Pool>, bodies: &rules::bodies::SystemBodies) {
        let which = place.mapped.facts.which;
        self.there += self.since;
        if let Some((of, asked)) = &mut self.finding {
            match asked.take() {
                jobs::State::Waiting => {}
                jobs::State::Done((list, names)) if *of == which => {
                    (self.list, self.names, self.finding, self.there) = (list, names, None, 0.0);
                    self.told += 1;
                    self.truing.begins();
                }
                jobs::State::Done(_) | jobs::State::Failed => self.finding = None,
            }
        }
        if self.of == Some(which) {
            // (Its summits, its glaciers' ends, the ground under all of them, one by one as the computer has time.)
            if let Some(pool) = pool
                && self.truing.beat(pool, place, &mut self.list)
            {
                self.told += 1;
            }
            return;
        }
        // (The caves found round one already are to be told here too.)
        (self.of, self.caves) = (Some(which), u32::MAX);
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
        self.told += 1;
        self.bodies = names(bodies, which.seed);
        self.seen = Vec::with_capacity(MOST);
    }

    /// The caves found round one as one goes, told of with the rest (`caved.rs`), its own list there.
    pub(crate) fn caves_met(&mut self, caved: &Caved, up: [f64; 3]) {
        let Some(which) = self.of.filter(|_| self.finding.is_none()) else { return };
        if core::mem::replace(&mut self.caves, caved.found) == caved.found {
            return;
        }
        for s in caved.on(which) {
            self.told += u32::from(met(&mut self.list, s, up));
        }
    }
    /// What is picked, before all else is marked, which gives way to it: bracketed where it is seen; else an arrow of its own that says where to turn.
    pub fn target(&mut self, p: &mut Painter, h: &Here<'_>, (at, radius, name): ([f64; 3], f64, &str)) {
        let g = h.glass;
        g.side.set(if self.side < 0.0 { -1.0 } else { 1.0 });
        let mut m = destined(h, at, radius);
        m.of = h.bodies.iter().find(|b| b.at == at).and_then(|b| b.id);
        self.aimed = m.of.map(|_| m);
        self.far = m.said;
        match g.point(m.way) {
            Some(Marked::Away(at, dir)) => pointed(p, g, (at, dir), GOLD, (name, m.said.as_str())),
            Some(Marked::Seen(w)) => {
                bracketed(p, h, &m, w, name);
                // (Told from the others: a mark over its brackets, pointing down at it.)
                let u = p.unit;
                let r = seen_wide(h, &m) + 5.0;
                p.triangle([[w[0], w[1] - r * u], [w[0] - 7.0 * u, w[1] - (r + 10.0) * u], [w[0] + 7.0 * u, w[1] - (r + 10.0) * u]], GOLD, 1.0);
            }
            None => {}
        }
        self.side = g.side.get();
    }
    /// The places and the destinations this frame.
    pub fn lay(&mut self, p: &mut Painter, h: &Here<'_>) {
        // (Just come from another world: how much of its marks there is still, `less` of this one's.)
        self.left = self.left.map(|l| l + self.since);
        let less = self.left.map_or(0.0, |l| (1.0 - l / GIVES_WAY).clamp(0.0, 1.0) as f32);
        if less == 0.0 {
            (self.left, _) = (None, self.was.clear());
        }
        self.pointed.1 = (self.pointed.1 + self.since / GROWS).min(1.0);
        p.less = less.max((1.0 - self.there / GIVES_WAY).clamp(0.0, 1.0) as f32);
        self.places(p, h);
        self.marked.clear();
        self.marked.extend(self.aimed.take());
        let on = [self.grown(|o| *o == Pointed::Gate), self.grown(|o| matches!(o, Pointed::Body(_)))];
        let body = if let Some(Pointed::Body(i)) = self.pointed.0 { Some(i) } else { None };
        let (marked, was, worlds) = (&mut self.marked, &self.was, self.worlds);
        let eye = scale(h.from.at.up, h.from.radius + h.from.at.y);
        let mut mark = |p: &mut Painter, of: Option<u32>, at: [f64; 3], (name, radius): (&str, f64)| {
            // (What is behind the planet is not in view, nor what a star, or any other, hides.)
            if h.picked == Some(at) || at != [0.0; 3] && h.from.seen(at).is_none() || hidden(h.bodies, eye, at) {
                return;
            }
            let m = Marking { of, ..destined(h, at, radius) };
            p.less = if was.iter().any(|w| w.of == of) { 0.0 } else { less };
            let grown = if of.is_none() { on[0] } else if of == body { on[1] } else { 0.0 };
            over_it(p, h, &m, name, (worlds, grown));
            marked.push(m);
        };
        if let Some(gate) = h.gate {
            mark(p, None, gate, ("Stargate", GATE));
        }
        // (Its own moons and what it goes round first: where words would lie on others', the later ones' are left out.)
        for own in [true, false] {
            for b in h.bodies.iter().filter(|b| (h.space && worlds != WorldNames::Off && b.key != Key::Home || body.is_some() && b.id == body) && own == matches!(b.key, Key::Moon(_) | Key::Giant | Key::GiantMoon(_))) {
                if let Some(id) = b.id {
                    mark(p, b.id, b.at, (self.bodies.get(id as usize).map_or("", String::as_str), b.radius));
                }
            }
        }
        // (One's own marks are told of as the nose is on one, or it is picked.)
        p.less = less;
        if let Some(Pointed::Mark(at, name)) = self.pointed.0.filter(|_| h.picked.is_none_or(|q| !matches!(self.pointed.0, Some(Pointed::Mark(at, _)) if at == q))) {
            over_it(p, h, &destined(h, at, 0.0), name.as_str(), (worlds, self.grown(|_| true)));
        }
        // (Those of the world left, where they were seen last.)
        p.less = 1.0 - less;
        for w in self.was.iter().filter(|w| (worlds != WorldNames::Off || w.of.is_none()) && !self.marked.iter().any(|m| m.of == w.of)) {
            let name = w.of.map_or("Stargate", |i| self.bodies.get(i as usize).map_or("", String::as_str));
            over_it(p, h, w, name, (worlds, 0.0));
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
        for (k, q) in self.list.iter().enumerate().filter(|(_, q)| q.there) {
            // (What is picked has its own mark.)
            if h.picked == Some(scale(q.way, r + q.high)) {
                continue;
            }
            let most = told_within(q);
            let reach = (most / r).min(horizon);
            if dot(q.way, up) < reach.cos() {
                continue;
            }
            let at = scale(q.way, r + q.high);
            let Some(e) = h.from.seen(at) else { continue };
            let far = length(e);
            if far > most {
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
            let grown = self.grown(|o| *o == Pointed::Place(k));
            let open = (off < OPENS && opened < OPEN || grown > 0.0) && h.figures.is_none_or(|f| !(w[0] > f[0] - 160.0 * u && w[0] < f[2] && w[1] > f[1] && w[1] < f[3] + 50.0 * u));
            // (Nor opened where its words would run over a display's.)
            let open = open && !h.glass.kept([w[0], w[1] - 46.0 * u, w[0] + 90.0 * u, w[1]], 2.0 * u);
            mark(p, w, open.then_some((q.what, q.fact.as_str())), grown);
            if open && opened < OPEN {
                self.opened[opened] = [w[0] - 10.0 * u, w[1] - 48.0 * u, w[0] + 110.0 * u, w[1] + 10.0 * u];
                opened += 1;
            }
        }
    }
}

/// From how far a place is told of, m.
pub(crate) fn told_within(q: &Place) -> f64 {
    if q.kind == Kind::Cave { CAVE_SEEN } else { NEAR.max(SEEN_BY_SIZE * q.size * 1000.0) }
}
/// A place's mark: a diamond, cyan; opened, a stalk up from it, its name over its fact.
/// `grown`: how far, as the ship's nose is on it.
fn mark(p: &mut Painter, w: [f64; 2], said: Option<(&str, &str)>, grown: f64) {
    let u = p.unit;
    let d = 5.0 * (1.0 + GROWN * grown) * u;
    let pen = Pen::of(CYAN, if said.is_some() || grown > 0.0 { 1.0 } else { 0.65 }, 1.6);
    closing(p, w, 13.0, grown);
    p.path(&[[w[0], w[1] - d], [w[0] + d, w[1]], [w[0], w[1] + d], [w[0] - d, w[1]]], &pen, true);
    let Some((what, fact)) = said else { return };
    let top = if fact.is_empty() { 26.0 } else { 44.0 };
    p.line([w[0], w[1] - d - u], [w[0], w[1] - top * u], &Pen::of(CYAN, 1.0, 1.1));
    let name_y = w[1] - (if fact.is_empty() { 18.0 } else { 33.0 }) * u;
    p.word([w[0] + 7.0 * u, name_y], what, &Ink { size: 2, colour: WHITE, alpha: 1.0, spacing: 0.0 }, Align::Start);
    if !fact.is_empty() {
        p.word([w[0] + 7.0 * u, w[1] - 15.0 * u], fact, &Ink { size: 3, colour: CYAN, alpha: 1.0, spacing: 0.0 }, Align::Start);
    }
}

/// How far from its middle a ball's edge is seen, px, its middle ahead: from near, wider than its radius over how far off it is; from its ground, far
/// wider than any window.
fn edge_seen(focal: f64, radius: f64, far: f64) -> f64 {
    focal * radius / (far * far - radius * radius).max(1e-6 * radius * radius).sqrt()
}
/// How far from its middle a destination's brackets are, points: as wide as it is seen, at least so wide.
fn seen_wide(h: &Here<'_>, m: &Marking) -> f64 {
    let seen = if m.way[2] > 0.0 && m.radius > 0.0 { edge_seen(h.glass.lens.px_a_radian(m.way), m.radius, length(m.way)) } else { 0.0 };
    (seen / h.glass.unit + 6.0).max(13.0)
}
/// A destination (its place from the planet's middle; its radius, m) as it is to be marked: how far to it (to its ground) and how soon one is there, where that is known.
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
    Marking { of: None, way: h.glass.lens.turned(e), radius, said }
}
/// What is picked, seen at a place of the window: bracketed, its name and what is said of it by it.
fn bracketed(p: &mut Painter, h: &Here<'_>, m: &Marking, w: [f64; 2], name: &str) {
    let (u, said, r) = (p.unit, m.said, seen_wide(h, m));
    let (first, second) = (Ink { size: 2, colour: GOLD, alpha: 1.0, spacing: 0.0 }, Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.0 });
    let off = (r + 9.0) * u;
    let (x, wide) = (w[0] + off, p.wide(name, &first).max(p.wide(said.as_str(), &second)));
    let y = w[1] - h.glass.raised([x, w[1] - 16.0 * u, x + wide, w[1] + 18.0 * u]);
    // (Behind a display out, its brackets are fainter; its words go to its other side where they would run over that one's, or are left out.)
    let on = |x0: f64| h.glass.kept([x0, y - 16.0 * u, x0 + wide, y + 18.0 * u], 2.0 * u);
    let side = if !on(x) { Some((x, Align::Start)) } else { (w[0] - off - wide > 6.0 * u && !on(w[0] - off - wide)).then_some((w[0] - off, Align::End)) };
    brackets(p, w, r, (GOLD, if h.glass.kept([w[0], w[1], w[0], w[1]], 0.0) { 0.4 } else { 1.0 }));
    h.glass.take([w[0] + 40.0 * u, w[1]]);
    if let Some((x, align)) = side {
        p.word([x, y - 4.0 * u], name, &first, align);
        p.word([x, y + 14.0 * u], said.as_str(), &second, align);
        let x0 = if align == Align::Start { x } else { x - wide };
        h.glass.keep([x0, y - 16.0 * u, x0 + wide, y + 18.0 * u]);
    }
}
/// Whether what is seen at `at`, so big round it, its mark at `tip`, is looked at: the middle of the view on it, or within `near` of its mark, px.
fn looked_at(middle: [f64; 2], (at, seen): ([f64; 2], f64), tip: [f64; 2], near: f64) -> bool {
    let off = |p: [f64; 2]| (p[0] - middle[0]).hypot(p[1] - middle[1]);
    off(tip) < near || off(at) < seen
}

/// Pale corners that close in on what the ship's nose is on, so far from its middle in the end, points.
fn closing(p: &mut Painter, w: [f64; 2], r: f64, grown: f64) {
    if grown > 0.0 {
        brackets(p, w, r + 8.0 * (1.0 - grown), (PALE, CORNERS * grown as f32));
    }
}
/// What is in view and not picked: a small mark over it, its name over that, how far as one looks at it. Its words left out where they would lie on others. `grown`: how far its mark has,
/// as the ship's nose is on it.
fn over_it(p: &mut Painter, h: &Here<'_>, m: &Marking, name: &str, (worlds, grown): (WorldNames, f64)) {
    let (g, u) = (h.glass, p.unit);
    let Some(w) = g.lens.on_window(m.way) else { return };
    // (Over its top as it is seen; one so near that its top is off the glass needs none.)
    let seen = if m.radius > 0.0 { edge_seen(g.lens.px_a_radian(m.way), m.radius, length(m.way)) } else { 0.0 };
    let top = [w[0], w[1] - seen.max(3.0 * u) - 5.0 * u];
    let tip = if grown > 0.0 && !g.clear_at(top) { w } else { top };
    if !g.clear_at(tip) || g.kept([tip[0], tip[1], tip[0], tip[1]], 2.0 * u) {
        return;
    }
    let (d, more) = (4.5 * (1.0 + GROWN * grown) * u, grown as f32);
    p.path(&[[tip[0] - d, tip[1] - d], tip, [tip[0] + d, tip[1] - d]], &Pen::of(PALE, 0.7 + 0.3 * more, 1.3 + 0.5 * grown), false);
    closing(p, w, seen_wide(h, m), grown);
    let middle = g.lens.looked();
    let looked = grown > 0.0 || looked_at(middle, (w, seen), tip, OPENS.tan() * g.lens.focal) || (worlds == WorldNames::All && m.of.is_some());
    g.take(tip);
    // (Its name and how far, only as one looks at it: the chevron alone says that something is there.)
    if !looked {
        return;
    }
    let (first, second) = (Ink { size: 3, colour: PALE, alpha: 0.8 + 0.2 * more, spacing: 0.0 }, Ink { size: 3, colour: PALE, alpha: 0.55 + 0.25 * more, spacing: 0.0 });
    let wide = p.wide(name, &first).max(p.wide(m.said.as_str(), &second));
    let foot = tip[1] - d - 4.5 * u;
    let b = [tip[0] - 0.5 * wide, foot - 27.0 * u, tip[0] + 0.5 * wide, foot + 2.0 * u];
    if g.kept(b, 3.0 * u) || !g.clear_at([tip[0], b[1]]) {
        return;
    }
    p.word([tip[0], foot - 14.0 * u], name, &first, Align::Middle);
    p.word([tip[0], foot], m.said.as_str(), &second, Align::Middle);
    g.keep(b);
}
/// Whether one of the sky's bodies hides a place from the eye (both from the planet's middle, m), but the planet itself (`From::seen`) and the one whose place it is.
pub(crate) fn hidden(bodies: &[Body], eye: [f64; 3], at: [f64; 3]) -> bool {
    let from = |v: [f64; 3], b: &Body| core::array::from_fn(|i| v[i] - b.at[i]);
    bodies.iter().any(|b| b.key != Key::Home && b.at != at && beyond(from(eye, b), from(at, b), b.radius))
}
/// Four corners about a place, so far (points), of a colour, so strong.
fn brackets(p: &mut Painter, w: [f64; 2], r: f64, (colour, strong): ([f32; 3], f32)) {
    let u = p.unit;
    let pen = Pen::of(colour, strong, 2.0);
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
/// Its system's bodies' names, as the star map says them (`rules::names`); a gate's world by where it is, where its own name is too long for a row.
fn names(b: &rules::bodies::SystemBodies, seed: u32) -> Vec<String> {
    let (star, world) = (rules::names::star_of(seed), rules::names::gate_world(seed));
    let long = world.chars().count() > LONG;
    (0..b.bodies.len()).map(|i| if long && b.bodies[i].gate { rules::names::place(b, &star, i) } else { rules::names::body(b, &star, i, &world) }).collect()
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

    /// What the ship's nose is on grows from its own size, the rest not; told again, it goes on; another begins anew.
    #[test]
    fn what_the_nose_is_on_grows() {
        let mut p = Places::default();
        let on = |p: &Places, id: u32| p.grown(|o| *o == Pointed::Body(id));
        p.points(Some(Pointed::Body(3)));
        assert_eq!((on(&p, 3), on(&p, 4)), (0.0, 0.0));
        p.pointed.1 = 1.0;
        p.points(Some(Pointed::Body(3)));
        assert_eq!((on(&p, 3), on(&p, 4)), (1.0, 0.0));
        p.points(Some(Pointed::Body(4)));
        assert_eq!((on(&p, 3), on(&p, 4)), (0.0, 0.0));
        p.points(None);
        assert_eq!(on(&p, 4), 0.0);
    }

    /// A star hides what is behind it, not what is beside it or before it; nor itself.
    #[test]
    fn what_is_behind_a_star_is_not_marked() {
        let body = |key, at, radius| Body { key, id: None, at, radius, mass: 1.0, sphere: 0.0 };
        let star = [0.0, 0.0, -2e9];
        let bodies = [body(Key::Home, [0.0; 3], 6e6), body(Key::Sun, star, 7e8)];
        let hid = |at| hidden(&bodies, [0.0, 7e6, 0.0], at);
        assert_eq!([[0.0, 1e8, -9e10], [6e10, 0.0, -9e10], [0.0, 0.0, -1e9], [0.0, 0.0, 9e10], star].map(hid), [true, false, false, false, false]);
    }
    /// A ball's edge is where the eye's way just touches it: from two radii off its middle, 30 degrees aside.
    #[test]
    fn a_mark_is_over_the_edge_one_sees() {
        assert!((edge_seen(771.0, 1.0, 2.0) - 771.0 * 30f64.to_radians().tan()).abs() < 1e-9);
        assert!((edge_seen(771.0, 1.0, 1000.0) - 0.771).abs() < 1e-5 && [1.0, 0.5].iter().all(|far| (edge_seen(771.0, 1.0, *far) - 771_000.0).abs() < 1.0));
    }
    /// One that fills much of the view is looked at though its mark, over its top, is far from where one looks; one beside is not.
    #[test]
    fn what_one_faces_is_looked_at() {
        let at = |x: f64, seen: f64| looked_at([800.0, 430.0], ([x, 430.0], seen), [x, 430.0 - seen], 160.0);
        assert_eq!([at(800.0, 270.0), at(1_000.0, 270.0), at(1_200.0, 270.0), at(900.0, 3.0), at(1_000.0, 3.0)], [true, true, false, true, false]);
    }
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
}
