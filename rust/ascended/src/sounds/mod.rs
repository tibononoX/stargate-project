//! The audio tuner (docs/ascended-editor-plan/10-the-audio-tuner.md; the owner, 2026-12-23): the game's own sound heard in a place of its own, any cover of the
//! game's at any hour, one layer of it alone, and drawn from above, each sound where it comes from. Worked out and played by the game's own parts
//! (`desk::aloud`, the `sound` crate): nothing here sounds by a rule of its own, and nothing of the game is changed. Beside it, in step, another way of hearing
//! the same place (`ways`): a proposition's, the figures tried; one key swaps them. What comes out is measured (`measured`), and written to a file (`file`).
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use desk::aloud::{Aloud, recordings};
use desk::flown::Flown;
use desk::round::There;
use rules::environment::Biome;
use sound::clips::Clips;
use sound::ears::HEADS;
use sound::layers::Place;
use sound::loudness::sum;
use sound::place::UNHEARD;
use sound::score::{Hearing, World};
use sound::table::Row;

pub mod asked;
pub mod curves;
pub mod file;
pub mod look;
pub mod map;
pub mod measured;
pub mod pictured;
pub mod places;
pub mod proposed;
pub mod scenes;
pub mod stands;
pub mod strip;
pub mod there;
pub mod ways;

use look::{Figures, LAYERS, LINGERS, Look, Mark, RANGES, Whose};
use measured::Measured;
use places::{STRAYS, Small};
use there::{By, Doing, TAKEN, Told};
use ways::Ways;

/// dB a layer's level falls a second, once it is quieter.
const FALLS: f32 = 20.0;
/// s after another place is taken: the time its first calls take.
const SETTLES: f64 = 3.0;

#[derive(Default)]
pub struct Sounds {
    pub look: Look,
    /// An order said what is heard: not what was kept.
    pub asked: bool,
    aloud: Option<Aloud>,
    /// The game's recordings, read on another thread where the game's own sound has not (it is silent).
    reading: Option<Asked<Clips>>,
    clips: Option<Arc<Clips>>,
    /// Whose own recordings are among those heard now: a layer's proposition, as it was last read.
    records: Option<(Whose, char, u32)>,
    pub ways: Ways,
    /// What one does there, to each way.
    doing: [Doing; 2],
    /// Its own clock, s, that stands still while it is not shown; how long the ear has walked, s.
    now: f64,
    walked: f64,
    beaten: Option<Instant>,
    /// What is heard now, by what, and since when; which cover the ear is over, where its land says.
    of: Option<(Option<usize>, Option<Biome>, World)>,
    over: Option<usize>,
    /// (The land's own, by which the ear is used to it at once.)
    land: Option<Small>,
    since: f64,
    /// Which way is let out now.
    pub other: bool,
    pub marks: Vec<Mark>,
    /// Each of `LAYERS`' level at the ear, dB SPL, falling slowly.
    pub levels: [f32; LAYERS.len()],
    pub figures: Option<Figures>,
    /// A recording asked for: played with the next beat; a jumper overhead.
    pub asks: Option<&'static Row>,
    pub overhead: bool,
    /// Each way's as it came out: since when it is, till another place is taken.
    pub measured: [Option<Measured>; 2],
    came: Vec<f32>,
    /// Its rectangle in the window, px; none while it is not shown.
    pub rect: Option<[u32; 4]>,
    pub(crate) ground: map::Ground,
    /// How large the map was last drawn, its radius.
    pub(crate) drawn: Option<f32>,
    pub(crate) picture: strip::Picture,
}

impl Sounds {
    /// Heard through no device: worked out as ever (a copy given orders, a test).
    pub fn unplayed(clips: Clips) -> Sounds {
        let clips = Arc::new(clips);
        Sounds { aloud: Some(Aloud::both(clips.clone(), true)), clips: Some(clips), ..Sounds::default() }
    }
    /// Whether a device plays it.
    pub fn played(&self) -> bool {
        self.aloud.as_ref().is_some_and(Aloud::played)
    }
    /// Whether what was asked for is what is heard, long enough for its first calls.
    pub fn settled(&self) -> bool {
        self.since > SETTLES && !self.ways.waits(&self.look)
    }
    /// Another place asked for by an order: waited for anew.
    pub fn again(&mut self) {
        self.since = 0.0;
    }
    /// The way out: the default device, with the recordings the game's own sound has read; where it is silent, read here and none opened. Opened again once
    /// a proposition has recordings of its own.
    fn opened(&mut self, world: &crate::view::View, (pool, root): (&Pool, &Path)) {
        let game = world.sounding().map(|h| h.recorded().clone());
        let silent = game.is_none();
        if self.clips.is_none() {
            self.clips = game.or_else(|| {
                let root = root.to_path_buf();
                let reading = self.reading.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| recordings(&root)));
                match reading.take() {
                    State::Waiting => None,
                    State::Done(clips) => Some(Arc::new(clips)),
                    State::Failed => Some(Arc::default()),
                }
            });
        }
        self.lent(silent);
    }
    /// Heard by these recordings, a proposition's own among them; `silent`: through no device.
    fn lent(&mut self, silent: bool) {
        let Some(clips) = &self.clips else { return };
        let picked = self.ways.picked(&self.look).filter(|(_, r)| !r.recorded.is_empty());
        let records = picked.map(|(p, _)| (self.look.family, p.letter, p.times));
        if self.aloud.is_some() && records == self.records {
            return;
        }
        let clips = picked.map_or(clips.clone(), |(p, r)| Arc::new(r.with(clips, &p.letter.to_string())));
        (self.aloud, self.records, self.of) = (Some(Aloud::both(clips, silent)), records, None);
        self.doing = Default::default();
    }
    /// A frame of the editor's: heard on while it is shown, silenced where it is while it is not.
    pub fn frame(&mut self, world: &crate::view::View, with: (&Pool, &Path)) {
        if self.rect.is_none() {
            self.beaten = None;
            self.aloud.iter_mut().for_each(|a| {
                a.hearing.silence(true);
                a.beside.iter_mut().for_each(|b| b.hearing.silence(true));
            });
            return;
        }
        self.ways.files(&self.look, with);
        self.opened(world, with);
        self.aloud.iter_mut().for_each(|a| {
            a.hearing.silence(false);
            a.beside.iter_mut().for_each(|b| b.hearing.silence(false));
        });
        let dt = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        self.frames(world.sounded(), with.0, dt);
    }
    /// The same with what is there given: the world opened, whether its sun rises. Heard for `dt` s more, the two ways measured.
    pub fn frames(&mut self, world: Option<(&Flown, bool)>, pool: &Pool, dt: f64) {
        self.beat(world, dt);
        self.matches(world, pool);
        let Some(a) = &mut self.aloud else { return };
        a.mixed(dt);
        let ears = a.hearing.ears;
        let Some(b) = &mut a.beside else { return };
        self.came.clear();
        b.came(&mut self.came);
        let m = &mut self.measured[usize::from(self.other)];
        if m.as_ref().is_none_or(|m| !m.fits(ears, b.rate)) {
            *m = Some(Measured::new(ears, b.rate));
        }
        if let Some(m) = m {
            m.hear(&self.came);
            m.check(pool);
        }
    }
    /// The two ways' loudness measured, once what is asked has been so a moment.
    pub(crate) fn matches(&mut self, world: Option<(&Flown, bool)>, pool: &Pool) {
        let Some(a) = &self.aloud else { return };
        let by = By { ears: a.hearing.ears, range: RANGES[self.look.range].1, layers: self.look.heard(), one_ear: false };
        self.ways.measures(&self.look, pool, (a.recorded(), by), world, seed(world));
    }
    /// Heard for `dt` s more; the world opened, if it is there, and whether its sun rises.
    pub fn beat(&mut self, world: Option<(&Flown, bool)>, dt: f64) {
        let Some(a) = &mut self.aloud else { return };
        self.now += dt;
        self.since += dt;
        a.through((self.look.out < HEADS.len()).then_some(self.look.out));
        if a.keep(self.now) {
            self.doing = Default::default();
        }
        let [own, other] = self.ways.owns(&self.look, a.recorded());
        self.other = self.ways.other(&self.look);
        a.beside.iter().for_each(|b| b.let_out(self.other));
        let each = std::iter::once((&mut a.hearing, own)).chain(a.beside.iter_mut().map(|b| (&mut b.hearing, other)));
        for ((h, own), measured) in each.zip(&mut self.measured) {
            h.ear.range = RANGES[self.look.range].1;
            h.levels.whole = if self.look.on { self.look.whole } else { 0.0 };
            h.levels.kinds = self.look.kinds;
            h.layers = self.look.heard();
            if *h.own() != own {
                h.heard_by(&own);
                measured.iter_mut().for_each(|m| m.begins(h.ears));
            }
        }
        if self.look.walks && self.look.cover.is_some() {
            self.walked += dt;
            self.look.stands = [places::along(self.walked, places::walk(&self.look)), 0.0];
        }
        let wind = a.hearing.wind.speed;
        match (self.look.cover, world) {
            (None, Some((f, rises))) => {
                let t = There::of(f);
                self.heard(dt, &there::opened(&self.look, &t, rises, wind));
                self.told((t.sun, rises));
            }
            (Some(_), _) => {
                let l = self.look;
                let still = Small { from: [0.0; 2], ..places::of(&l, seed(world)).land };
                if self.land.replace(still) != Some(still) {
                    self.since = 0.0;
                }
                let sun = there::placed(&l, seed(world), wind, |p, sun| {
                    self.heard(dt, p);
                    sun
                });
                self.told(sun);
            }
            // (The world opened not there yet.)
            _ => {}
        }
    }
    /// The ear moved so far, m east and north, no farther from the place's middle than it may.
    pub fn moved(&mut self, by: [f32; 2]) {
        let s = &mut self.look.stands;
        *s = [0, 1].map(|k| (s[k] + by[k]).clamp(-STRAYS, STRAYS));
    }
    /// Walking begun where the ear is, or from the walk's own beginning.
    pub fn walk(&mut self, on: bool) {
        (self.look.walks, self.walked) = (on, 0.0);
    }
    /// Both ways told of the place, and of what one does in it.
    fn heard(&mut self, dt: f64, p: &Told<'_>) {
        let Some(a) = &mut self.aloud else { return };
        let of = (self.look.cover, p.biome, p.world);
        self.over = there::cover_at(p);
        let new = self.of.replace(of) != Some(of);
        if new {
            (self.since, self.levels) = (0.0, [UNHEARD; LAYERS.len()]);
            self.marks.clear();
            self.measured = [None, None];
        }
        let (now, taken) = (self.now, self.since < TAKEN);
        for (h, doing) in std::iter::once(&mut a.hearing).chain(a.beside.iter_mut().map(|b| &mut b.hearing)).zip(&mut self.doing) {
            if new {
                doing.ends(h);
                h.world(&p.world);
                h.unplayed = 0;
            }
            if self.overhead {
                doing.overhead();
            }
            doing.beat(h, (now, dt, taken), p, &self.look);
            if let Some(row) = self.asks {
                Doing::plays(h, row, p, &self.look);
            }
        }
        if let Some(b) = a.beside.as_mut().filter(|b| b.hearing.own().brought.is_some()) {
            there::one_ear([&mut a.hearing, &mut b.hearing].into_iter());
        }
        (self.asks, self.overhead) = (None, false);
        self.marked(dt);
    }
    /// What plays now, drawn; each layer's level.
    fn marked(&mut self, dt: f64) {
        let Some(h) = self.hearing() else { return };
        let told = h.told();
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
    fn told(&mut self, sun: (f64, bool)) {
        let (Some(h), Some((_, biome, _))) = (self.hearing(), self.of) else { return };
        let from = f64::from(h.wind.from.x).atan2(f64::from(h.wind.from.z)).to_degrees().rem_euclid(360.0);
        self.figures = Some(Figures { biome, lasting: h.lasting, used: h.ear.used, wind: h.wind.speed, from, sun, unplayed: h.unplayed });
    }
    /// The game's own hearing, as it is told the place, by the way let out.
    pub fn hearing(&self) -> Option<&Hearing> {
        let a = self.aloud.as_ref()?;
        Some(a.beside.as_ref().filter(|_| self.other).map_or(&a.hearing, |b| &b.hearing))
    }
    /// What is heard now, kept whole to be heard again with no device: by which ways, with their names.
    /// None: why not, in words.
    pub fn kept(&self, world: Option<(&Flown, bool)>) -> Result<file::Asked, String> {
        let a = self.aloud.as_ref().ok_or("nothing is heard yet")?;
        let l = self.look;
        if let Some(c) = l.proposed.filter(|_| self.ways.picked(&l).is_none()) {
            let wrong = self.ways.proposed.iter().find(|p| p.letter == c).and_then(|p| p.wrong.clone());
            return Err(format!("{c} of {}: {}", l.family.said(), wrong.unwrap_or("not there".into())));
        }
        let kept = there::Kept::of(&l, world, seed(world)).ok_or("the world opened is not in yet")?;
        let matched = self.ways.matched(&l);
        let by = By { ears: a.hearing.ears, range: RANGES[l.range].1, layers: l.heard(), one_ear: matched.is_some_and(|m| m.by().is_some()) };
        let [own, other] = self.ways.owns(&l, a.recorded()).map(|o| (o, a.recorded().clone()));
        let mut ways = vec![("today's".to_string(), own)];
        let tried = (!self.ways.tried.is_empty()).then(|| "as tried".to_string());
        ways.extend(l.proposed.map(String::from).or(tried).map(|name| (name, other)));
        Ok(file::Asked { kept, by, ways, matched })
    }
    /// What the other way is heard by.
    pub fn hearing_other(&self) -> Option<&sound::own::Own> {
        Some(self.aloud.as_ref()?.beside.as_ref()?.hearing.own())
    }
    /// The air it is heard through.
    pub fn air(&self) -> sound::place::Air {
        places::of(&self.look, 1).listener.air
    }
    /// Whose life is heard, once it is, by which the curves are drawn: its world's, on the cover the ear is over (none: its biome's, as all of it is heard).
    pub fn lives(&self) -> Option<(World, Option<usize>)> {
        self.of.map(|o| (o.2, self.over))
    }
}
/// The voices' seed: the world opened's.
fn seed(world: Option<(&Flown, bool)>) -> u32 {
    world.map_or(1, |(f, _)| f.over.place().mapped.facts.seed)
}
