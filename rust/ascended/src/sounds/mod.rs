//! The audio tuner (docs/ascended-editor-plan/10-the-audio-tuner.md; the owner, 2026-12-23): the game's own sound heard in a place of its own, any cover of the
//! game's at any hour, one layer of it alone, and drawn from above, each sound where it comes from. Worked out and played by the game's own parts
//! (`desk::aloud`, the `sound` crate): nothing here sounds by a rule of its own, and nothing of the game is changed.
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use desk::aloud::{Aloud, recordings};
use desk::flown::Flown;
use desk::round::{There, boots};
use rules::environment::Biome;
use sound::beds::Land;
use sound::clips::Clips;
use sound::ears::HEADS;
use sound::events::{self, Body, GateLoops, GateNow, Jumper, JumperNow};
use sound::foley::Ground;
use sound::layers::Place;
use sound::life::Moment;
use sound::loudness::{QUIET, sum};
use sound::place::{Around, UNHEARD};
use sound::score::{Hearing, Listener, World};
use sound::table::{Row, Src};
use sound::wind::Spot;

pub mod asked;
pub mod look;
pub mod map;
pub mod places;

use look::{Figures, LAYERS, LINGERS, Look, Mark, RANGES};
use places::{GATE, JUMPER, SEASONS, Small, ahead};

/// dB a layer's level falls a second, once it is quieter.
const FALLS: f32 = 20.0;
/// s after another place is taken: the ear used to it at once; and the time its first calls take.
const TAKEN: f64 = 0.6;
const SETTLES: f64 = 3.0;
/// s between one's own steps, walking.
const STEP: f64 = 0.55;

pub struct Sounds {
    pub look: Look,
    /// An order said what is heard: not what was kept.
    pub asked: bool,
    aloud: Option<Aloud>,
    /// The recordings, read on another thread where the game's own sound has not (it is silent).
    reading: Option<Asked<Clips>>,
    gate: GateLoops,
    jumper: Jumper,
    walked: (f64, u32),
    /// Its own clock, s, that stands still while it is not shown.
    now: f64,
    beaten: Option<Instant>,
    /// What is heard now, and since when.
    of: Option<(Option<usize>, Option<Biome>, World)>,
    /// (The land's own, by which the ear is used to it at once.)
    land: Option<Small>,
    since: f64,
    pub marks: Vec<Mark>,
    /// Each of `LAYERS`' level at the ear, dB SPL, falling slowly.
    pub levels: [f32; LAYERS.len()],
    pub figures: Option<Figures>,
    /// A recording asked for: played with the next beat.
    pub asks: Option<&'static Row>,
    /// Its rectangle in the window, px; none while it is not shown.
    pub rect: Option<[u32; 4]>,
    pub(crate) ground: map::Ground,
}
impl Default for Sounds {
    fn default() -> Sounds {
        Sounds {
            look: Look::default(),
            asked: false,
            aloud: None,
            reading: None,
            gate: GateLoops::default(),
            jumper: Jumper::default(),
            walked: (0.0, 0),
            now: 0.0,
            beaten: None,
            of: None,
            land: None,
            since: 0.0,
            marks: Vec::new(),
            levels: [UNHEARD; LAYERS.len()],
            figures: None,
            asks: None,
            rect: None,
            ground: map::Ground::default(),
        }
    }
}

impl Sounds {
    /// Heard through no device: worked out as ever (a copy given orders, a test).
    pub fn unplayed(clips: Clips) -> Sounds {
        Sounds { aloud: Some(Aloud::of(Arc::new(clips), true)), ..Sounds::default() }
    }
    /// Whether a device plays it.
    pub fn played(&self) -> bool {
        self.aloud.as_ref().is_some_and(Aloud::played)
    }
    /// Whether what was asked for is what is heard, long enough for its first calls.
    pub fn settled(&self) -> bool {
        self.since > SETTLES
    }
    /// Another place asked for by an order: waited for anew.
    pub fn again(&mut self) {
        self.since = 0.0;
    }
    /// The way out: the default device, with the recordings the game's own sound has read; where it is silent, read here and none opened.
    fn opened(&mut self, world: &crate::view::View, (pool, root): (&Pool, &Path)) {
        if self.aloud.is_some() {
            return;
        }
        if let Some(h) = world.sounding() {
            self.aloud = Some(Aloud::of(h.recorded().clone(), false));
            return;
        }
        let root = root.to_path_buf();
        let reading = self.reading.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| recordings(&root)));
        match reading.take() {
            State::Waiting => {}
            State::Done(clips) => self.aloud = Some(Aloud::of(Arc::new(clips), true)),
            State::Failed => self.aloud = Some(Aloud::of(Arc::new(Clips::default()), true)),
        }
    }
    /// A frame of the editor's: heard on while it is shown, silenced where it is while it is not.
    pub fn frame(&mut self, world: &crate::view::View, with: (&Pool, &Path)) {
        if self.rect.is_none() {
            self.beaten = None;
            self.aloud.iter_mut().for_each(|a| a.hearing.silence(true));
            return;
        }
        self.opened(world, with);
        self.aloud.iter_mut().for_each(|a| a.hearing.silence(false));
        let dt = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        self.beat(world.flown.loading().is_none().then_some((&world.flown, world.here().hour)), dt);
    }
    /// Heard for `dt` s more; the world opened, if it is there, with its hour.
    pub fn beat(&mut self, world: Option<(&Flown, Option<f64>)>, dt: f64) {
        let l = self.look;
        let Some(a) = &mut self.aloud else { return };
        self.now += dt;
        self.since += dt;
        a.through((l.out < HEADS.len()).then_some(l.out));
        a.hearing.ear.range = RANGES[l.range].1;
        a.hearing.levels.whole = if l.on { l.whole } else { 0.0 };
        a.hearing.layers = l.heard();
        if a.keep(self.now) {
            (self.gate, self.jumper) = (GateLoops::default(), Jumper::default());
        }
        let season = SEASONS[l.season].1;
        match (l.cover, world) {
            (None, Some((f, hour))) => {
                let t = There::of(f);
                let rises = hour.is_some_and(|h| h < 12.0);
                let listener = Listener { ahead: ahead(l.turned), ..t.listener };
                let moment = Moment { season, ..t.moment(rises, a.hearing.wind.speed) };
                let world = World { seed: l.seed.unwrap_or(t.world.seed), ..t.world };
                self.heard(dt, (&world, &listener, &Spot { breeze: l.wind, ..t.spot }, &moment), &t.land, (t.ground, t.underfoot, t.gate));
                self.told(None, (t.sun, rises));
            }
            (Some(_), _) => {
                let s = places::of(&l, world.map_or(1, |(f, _)| f.over.place().mapped.facts.seed));
                let moment = s.moment(season, a.hearing.wind.speed);
                if self.land.replace(s.land) != Some(s.land) {
                    self.since = 0.0;
                }
                self.heard(dt, (&s.world, &s.listener, &s.spot, &moment), &s.land, (0.0, boots(s.land.of, s.land.frost.snow, s.world.biome), None));
                self.told(l.biome, s.sun);
            }
            // (The world opened not there yet.)
            _ => {}
        }
    }
    /// The game's own hearing told of the place, and of what one does in it: `high` the ground's height, what the boots meet, the gate where the world has one.
    fn heard<L: Land + Around>(&mut self, dt: f64, (world, l, spot, moment): (&World, &Listener, &Spot, &Moment), land: &L, (high, ground, gate): (f64, Ground, Option<[f64; 3]>)) {
        let Some(a) = &mut self.aloud else { return };
        let h = &mut a.hearing;
        let of = (self.look.cover, self.look.biome, *world);
        if self.of.replace(of) != Some(of) {
            self.gate.stop(h);
            self.jumper.set(h, &JumperNow { running: false, aboard: false, at: l.at, throttle: 0.0, speed: 0.0 }, 0);
            h.world(world);
            h.unplayed = 0;
            (self.since, self.levels) = (0.0, [UNHEARD; LAYERS.len()]);
            self.marks.clear();
        }
        h.beat(self.now, l, land, land, moment, spot);
        if self.since < TAKEN {
            h.ear.used = h.lasting.max(QUIET);
        }
        let by = |[east, north]: [f64; 2], up: f64| [l.at[0] + east, high + up, l.at[2] - north];
        let gate = gate.unwrap_or(by(GATE, 2.9));
        self.gate.set(h, &GateNow { at: gate, wormhole: self.look.gate, iris: false, alarm: None, ring: None });
        self.jumper.set(h, &JumperNow { running: self.look.jumper, aboard: false, at: by(JUMPER, 1.2), throttle: 0.3, speed: 0.0 }, 77);
        self.walked.0 += dt;
        if self.look.steps && self.walked.0 > STEP {
            self.walked = (0.0, self.walked.1.wrapping_add(1));
            events::body(h, Body::Step, ground, 0.6, 0.0, None, self.walked.1);
        }
        if let Some(Row { name, src: Src::Clip(path), .. }) = self.asks.take() {
            let at = match *name {
                n if n.starts_with("dhd") => Some([l.at[0] + 0.8 * l.ahead[0], l.at[1] - 0.5, l.at[2] + 0.8 * l.ahead[2]]),
                n if n.ends_with("alarm") || matches!(n, "through" | "chat" | "auto dial") => None,
                _ => Some(gate),
            };
            let _ = events::clip(h, name, path, at, 0.0, false);
        }
        self.marked(dt);
    }
    /// What plays now, drawn; each layer's level.
    fn marked(&mut self, dt: f64) {
        let Some(a) = &self.aloud else { return };
        let told = a.hearing.told();
        self.marks.iter_mut().for_each(|m| m.since += dt);
        for t in &told {
            match self.marks.iter_mut().find(|m| m.told.id == t.id) {
                Some(m) => (m.told, m.since) = (*t, 0.0),
                None => self.marks.push(Mark { told: *t, since: 0.0 }),
            }
        }
        self.marks.retain(|m| m.since == 0.0 || (m.since < LINGERS && matches!(m.told.place, Place::At(_))));
        for (level, layer) in self.levels.iter_mut().zip(LAYERS) {
            let now = sum(told.iter().filter(|t| t.layer == layer).map(|t| t.spl)).max(UNHEARD);
            *level = now.max(*level - FALLS * dt as f32);
        }
    }
    fn told(&mut self, biome: Option<Biome>, sun: (f64, bool)) {
        let Some(h) = self.aloud.as_ref().map(|a| &a.hearing) else { return };
        let from = f64::from(h.wind.from.x).atan2(f64::from(h.wind.from.z)).to_degrees().rem_euclid(360.0);
        self.figures = Some(Figures { biome, lasting: h.lasting, used: h.ear.used, wind: h.wind.speed, from, sun, unplayed: h.unplayed });
    }
    /// The game's own hearing, as it is told the place.
    pub fn hearing(&mut self) -> Option<&mut Hearing> {
        self.aloud.as_mut().map(|a| &mut a.hearing)
    }
}
