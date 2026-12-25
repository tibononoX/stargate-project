//! The audio tuner (docs/ascended-editor-plan/10-the-audio-tuner.md; the owner, 2026-12-23): the game's own sound heard in a place of its own, any cover of the
//! game's at any hour, one layer of it alone, and drawn from above, each sound where it comes from. Worked out and played by the game's own parts
//! (`desk::aloud`, the `sound` crate): nothing here sounds by a rule of its own, and nothing of the game is changed but by what is saved. What is tried of a
//! sound's figures is heard over the game's (`tried`). What comes out is measured (`measured`), and written to a file (`file`).
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use desk::aloud::{Aloud, recordings};
use desk::flown::Flown;
use desk::round::There;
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
pub mod scenes;
pub mod stands;
pub mod strip;
pub mod there;
pub mod tried;

use look::{Figures, LAYERS, LINGERS, Look, Mark, RANGES};
use measured::Measured;
use places::{STRAYS, Small};
use there::{By, Doing, TAKEN, Told};
use tried::Tried;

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
    /// What it is heard by: the game's numbers, and those tried.
    pub tried: Tried,
    /// What one does there.
    doing: Doing,
    /// Its own clock, s, that stands still while it is not shown; how long the ear has walked, s.
    now: f64,
    walked: f64,
    beaten: Option<Instant>,
    /// What is heard now, and since when; which cover the ear is over, where its land says.
    of: Option<(Option<usize>, World)>,
    over: Option<usize>,
    /// (The land's own, by which the ear is used to it at once.)
    land: Option<Small>,
    since: f64,
    pub marks: Vec<Mark>,
    /// Each of `LAYERS`' level at the ear, dB SPL, falling slowly.
    pub levels: [f32; LAYERS.len()],
    pub figures: Option<Figures>,
    /// A recording asked for: played with the next beat; a jumper overhead.
    pub asks: Option<&'static Row>,
    pub overhead: bool,
    /// What came out, till another place is taken.
    pub measured: Option<Measured>,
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
        Sounds { aloud: Some(Aloud::handing_back(Arc::new(clips), true)), ..Sounds::default() }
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
        let game = world.sounding().map(|h| h.recorded().clone());
        let silent = game.is_none();
        let clips = game.or_else(|| {
            let root = root.to_path_buf();
            let reading = self.reading.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| recordings(&root)));
            match reading.take() {
                State::Waiting => None,
                State::Done(clips) => Some(Arc::new(clips)),
                State::Failed => Some(Arc::default()),
            }
        });
        self.aloud = clips.map(|c| Aloud::handing_back(c, silent));
    }
    /// A frame of the editor's: heard on while it is shown, silenced where it is while it is not.
    pub fn frame(&mut self, world: &crate::view::View, with: (&Pool, &Path)) {
        let shown = self.rect.is_some();
        if shown {
            self.tried.begins(with.1);
            self.opened(world, with);
        }
        self.aloud.iter_mut().for_each(|a| a.hearing.silence(!shown));
        if !shown {
            self.beaten = None;
            return;
        }
        let dt = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        self.frames(world.sounded(), with.0, dt);
    }
    /// The same with what is there given: the world opened, whether its sun rises. Heard for `dt` s more, and measured.
    pub fn frames(&mut self, world: Option<(&Flown, bool)>, pool: &Pool, dt: f64) {
        self.beat(world, dt);
        let Some(a) = &mut self.aloud else { return };
        a.mixed(dt);
        let ears = a.hearing.ears;
        let Some(b) = &mut a.back else { return };
        self.came.clear();
        b.came(&mut self.came);
        if self.measured.as_ref().is_none_or(|m| !m.fits(ears, b.rate)) {
            self.measured = Some(Measured::new(ears, b.rate));
        }
        if let Some(m) = &mut self.measured {
            m.hear(&self.came);
            m.check(pool);
        }
    }
    /// Heard for `dt` s more; the world opened, if it is there, and whether its sun rises.
    pub fn beat(&mut self, world: Option<(&Flown, bool)>, dt: f64) {
        let Some(a) = &mut self.aloud else { return };
        self.now += dt;
        self.since += dt;
        a.through((self.look.out < HEADS.len()).then_some(self.look.out));
        if a.keep(self.now) {
            self.doing = Doing::default();
        }
        let (h, own) = (&mut a.hearing, self.tried.own());
        h.ear.range = RANGES[self.look.range].1;
        h.levels.whole = if self.look.on { self.look.whole } else { 0.0 };
        h.levels.kinds = self.look.kinds;
        h.layers = self.look.heard();
        if *h.own() != own {
            h.heard_by(&own);
            self.measured.iter_mut().for_each(|m| m.begins(h.ears));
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
    /// Told of the place, and of what one does in it.
    fn heard(&mut self, dt: f64, p: &Told<'_>) {
        let Some(a) = &mut self.aloud else { return };
        let of = (self.look.cover, p.world);
        self.over = there::cover_at(p);
        let (h, doing) = (&mut a.hearing, &mut self.doing);
        if self.of.replace(of) != Some(of) {
            (self.since, self.levels, self.measured) = (0.0, [UNHEARD; LAYERS.len()], None);
            self.marks.clear();
            doing.ends(h);
            h.world(&p.world);
            h.unplayed = 0;
        }
        if std::mem::take(&mut self.overhead) {
            doing.overhead();
        }
        doing.beat(h, (self.now, dt, self.since < TAKEN), p, &self.look);
        if let Some(row) = self.asks.take() {
            Doing::plays(h, row, p, &self.look);
        }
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
        let Some(h) = self.hearing() else { return };
        let from = f64::from(h.wind.from.x).atan2(f64::from(h.wind.from.z)).to_degrees().rem_euclid(360.0);
        self.figures = Some(Figures { lasting: h.lasting, used: h.ear.used, wind: h.wind.speed, from, sun, unplayed: h.unplayed });
    }
    /// The game's own hearing, as it is told the place.
    pub fn hearing(&self) -> Option<&Hearing> {
        self.aloud.as_ref().map(|a| &a.hearing)
    }
    /// What is heard now, kept whole to be heard again with no device. None: why not, in words.
    pub fn kept(&self, world: Option<(&Flown, bool)>) -> Result<file::Asked, String> {
        let a = self.aloud.as_ref().ok_or("nothing is heard yet")?;
        let kept = there::Kept::of(&self.look, world, seed(world)).ok_or("the world opened is not in yet")?;
        let by = By { ears: a.hearing.ears, range: RANGES[self.look.range].1, layers: self.look.heard() };
        Ok(file::Asked { kept, by, own: self.tried.own(), clips: a.recorded().clone() })
    }
    /// The air it is heard through.
    pub fn air(&self) -> sound::place::Air {
        places::of(&self.look, 1).listener.air
    }
    /// Whose life is heard, once it is, by which the curves are drawn: its world's, on the cover the ear is over (none: its land does not say).
    pub fn lives(&self) -> Option<(World, Option<usize>)> {
        self.of.map(|o| (o.1, self.over))
    }
}
/// The voices' seed: the world opened's.
fn seed(world: Option<(&Flown, bool)>) -> u32 {
    world.map_or(1, |(f, _)| f.over.place().mapped.facts.seed)
}
