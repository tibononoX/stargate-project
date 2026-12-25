//! The audio tuner (docs/ascended-editor-plan/10-the-audio-tuner.md; the owner, 2026-12-23): the game's own sound heard in a place of its own, any cover of the
//! game's at any hour, one layer of it alone, and drawn from above, each sound where it comes from. Worked out and played by the game's own parts
//! (`desk::aloud`, the `sound` crate): nothing here sounds by a rule of its own, and nothing of the game is changed but by what is saved. What is tried of a
//! sound's figures is heard over the game's (`tried`). What comes out is measured (`measured`), and written to a file (`file`). In a tab of its own (`aside`),
//! beside the world's view, it is the world itself that is heard and drawn, as one flies or walks in it.
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use desk::aloud::{Aloud, recordings};
use desk::flown::Flown;
use desk::heard::Heard as Voiced;
use desk::round::There;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Place, Told as Heard};
use sound::loudness::sum;
use sound::place::{Air, UNHEARD};
use sound::score::{Hearing, World};
use sound::table::Row;

pub mod aside;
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

use crate::view::{Its, View};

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
    /// By which ears it was last heard, through what air.
    ears: Option<Ears>,
    air: Option<Air>,
    /// It is in a tab of its own (the Sound Map), beside the world's view or in a window, and no view; laid out there, not behind another tab.
    pub aside: bool,
    pub laid: bool,
    /// Asked for elsewhere, by its icons.
    pub wants: Option<aside::Where>,
    /// The world itself is what is heard, as one flies it, by its view's own sound; whether a device plays that.
    live: Option<bool>,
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
    /// Where the north is on that land, degrees by east of its own up the map: a world's chart leans from it, a place's own does not.
    north: f64,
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
        let clips = Arc::new(clips);
        Sounds { aloud: Some(Aloud::handing_back(clips.clone(), true)), clips: Some(clips), ..Sounds::default() }
    }
    /// Whether a device plays it.
    pub fn played(&self) -> bool {
        self.live.unwrap_or_else(|| self.aloud.as_ref().is_some_and(Aloud::played))
    }
    /// Whether what was asked for is what is heard, long enough for its first calls.
    pub fn settled(&self) -> bool {
        self.since > SETTLES
    }
    /// Another place asked for by an order: waited for anew.
    pub fn again(&mut self) {
        self.since = 0.0;
    }
    /// The recordings: those the game's own sound has read, else read here. None: they are being read.
    fn reads(&mut self, world: &View, (pool, root): (&Pool, &Path)) -> Option<Arc<Clips>> {
        if self.clips.is_none() {
            self.clips = world.sounding().map(|h| h.recorded().clone()).or_else(|| {
                let root = root.to_path_buf();
                let reading = self.reading.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| recordings(&root)));
                match reading.take() {
                    State::Waiting => None,
                    State::Done(clips) => Some(Arc::new(clips)),
                    State::Failed => Some(Arc::default()),
                }
            });
        }
        self.clips.clone()
    }
    /// A frame of the editor's: heard on while it is shown, silenced where it is while it is not. In a tab of its own beside the world's view, one of the two is
    /// heard: the world itself, by its own sound lent, or a place in its stead.
    pub fn frame(&mut self, world: &mut View, with: (&Pool, &Path)) {
        let shown = if self.aside { self.laid } else { self.rect.is_some() };
        let live = shown && self.lives();
        if !live {
            self.live = None;
            world.sounds_as(if shown && self.aside { Its::Hushed } else { Its::Own });
        }
        self.aloud.iter_mut().for_each(|a| a.hearing.silence(!shown || live));
        if !shown {
            self.beaten = None;
            return;
        }
        self.tried.begins(with.1);
        let Some(clips) = self.reads(world, with) else { return };
        let dt = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        if !live {
            self.aloud.get_or_insert_with(|| Aloud::handing_back(clips, world.quiet));
            return self.frames(world.sounded(), with.0, dt);
        }
        // (The world not shown, another view before it: it waits where it is.)
        let (runs, hour) = (world.runs(), world.here().hour);
        if let Some((f, rises, h)) = world.lends(|| Voiced::unplayed(clips)).filter(|_| runs) {
            self.look.hour = hour.unwrap_or(self.look.hour);
            let a = h.lent();
            self.flown((f, rises), a, dt);
            measured((&mut self.measured, &mut self.came), a, with.0, dt);
        }
    }
    /// The same with what is there given: the world opened, whether its sun rises. Heard for `dt` s more, and measured.
    pub fn frames(&mut self, world: Option<(&Flown, bool)>, pool: &Pool, dt: f64) {
        self.beat(world, dt);
        if let Some(a) = &mut self.aloud {
            measured((&mut self.measured, &mut self.came), a, pool, dt);
        }
    }
    /// The world itself, where one is and as one looks, by its own sound, beaten already: drawn, and heard as is asked here from its next beat on.
    pub fn flown(&mut self, (f, rises): (&Flown, bool), a: &mut Aloud, dt: f64) {
        let t = There::of(f);
        self.now += dt;
        self.since += dt;
        if self.live.replace(a.played()).is_none() {
            // (What came out before one listened is not told.)
            (self.of, self.land, self.look.stands, self.look.walks) = (None, None, [0.0; 2], false);
            a.back.iter_mut().for_each(|b| b.came(&mut self.came));
        }
        // (The world's own wind, season and voices: what is written to a file, and drawn in the tab, is by them.)
        (self.look.wind, self.look.season, self.look.seed) = (t.spot.breeze, 0, None);
        self.look.turned = there::turned(&t);
        self.north = there::north(f, &t);
        self.taken((None, t.world));
        self.asks_of(a);
        let p = there::opened(&self.look, &t, rises, a.hearing.wind.speed);
        (self.over, self.air) = (there::cover_at(&p), Some(p.listener.air));
        if let Some(row) = self.asks.take() {
            Doing::plays(&mut a.hearing, row, &p, &self.look);
        }
        self.marked(&a.hearing.told(), dt);
        self.figures = Some(figured(&a.hearing, (t.sun, rises)));
    }
    /// A hearing told how it is to be heard: by which ears, how loud, which layers of it, by which figures.
    fn asks_of(&mut self, a: &mut Aloud) {
        a.through((self.look.out < HEADS.len()).then_some(self.look.out));
        let (h, own) = (&mut a.hearing, self.tried.own());
        h.ear.range = RANGES[self.look.range].1;
        h.levels.whole = if self.look.on { self.look.whole } else { 0.0 };
        h.levels.kinds = self.look.kinds;
        h.layers = self.look.heard();
        if *h.own() != own {
            h.heard_by(&own);
            self.measured.iter_mut().for_each(|m| m.begins(h.ears));
        }
        self.ears = Some(h.ears);
    }
    /// Another place, or another world: what was told of the last one let go of. True: it is another.
    fn taken(&mut self, of: (Option<usize>, World)) -> bool {
        let another = self.of.replace(of) != Some(of);
        if another {
            (self.since, self.levels, self.measured) = (0.0, [UNHEARD; LAYERS.len()], None);
            self.marks.clear();
        }
        another
    }
    /// Heard for `dt` s more; the world opened, if it is there, and whether its sun rises.
    pub fn beat(&mut self, world: Option<(&Flown, bool)>, dt: f64) {
        let Some(mut a) = self.aloud.take() else { return };
        self.now += dt;
        self.since += dt;
        self.asks_of(&mut a);
        if a.keep(self.now) {
            self.doing = Doing::default();
        }
        self.placed(world, &mut a.hearing, dt);
        self.aloud = Some(a);
    }
    fn placed(&mut self, world: Option<(&Flown, bool)>, h: &mut Hearing, dt: f64) {
        if self.look.walks && self.look.cover.is_some() {
            self.walked += dt;
            self.look.stands = [places::along(self.walked, places::walk(&self.look)), 0.0];
        }
        let wind = h.wind.speed;
        match (self.look.cover, world) {
            (None, Some((f, rises))) => {
                let t = There::of(f);
                self.north = there::north(f, &t);
                self.heard(h, dt, &there::opened(&self.look, &t, rises, wind));
                self.figures = Some(figured(h, (t.sun, rises)));
            }
            (Some(_), _) => {
                self.north = 0.0;
                let l = self.look;
                let still = Small { from: [0.0; 2], ..places::of(&l, seed(world)).land };
                if self.land.replace(still) != Some(still) {
                    self.since = 0.0;
                }
                let sun = there::placed(&l, seed(world), wind, |p, sun| {
                    self.heard(h, dt, p);
                    sun
                });
                self.figures = Some(figured(h, sun));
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
    fn heard(&mut self, h: &mut Hearing, dt: f64, p: &Told<'_>) {
        (self.over, self.air) = (there::cover_at(p), Some(p.listener.air));
        if self.taken((self.look.cover, p.world)) {
            self.doing.ends(h);
            h.world(&p.world);
            h.unplayed = 0;
        }
        if std::mem::take(&mut self.overhead) {
            self.doing.overhead();
        }
        self.doing.beat(h, (self.now, dt, self.since < TAKEN), p, &self.look);
        if let Some(row) = self.asks.take() {
            Doing::plays(h, row, p, &self.look);
        }
        self.marked(&h.told(), dt);
    }
    /// What plays now, drawn; each layer's level.
    fn marked(&mut self, told: &[Heard], dt: f64) {
        self.marks.iter_mut().for_each(|m| m.since += dt);
        for t in told {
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
    /// The game's own hearing, as it is told a place of the tuner's.
    pub fn hearing(&self) -> Option<&Hearing> {
        self.aloud.as_ref().map(|a| &a.hearing)
    }
    /// What is heard now, kept whole to be heard again with no device. None: why not, in words.
    pub fn kept(&self, world: Option<(&Flown, bool)>) -> Result<file::Asked, String> {
        let ears = self.ears.or_else(|| self.aloud.as_ref().map(|a| a.hearing.ears));
        let (Some(clips), Some(ears)) = (self.clips.clone(), ears) else { return Err("nothing is heard yet".into()) };
        let kept = there::Kept::of(&self.look, world, seed(world)).ok_or("the world opened is not in yet")?;
        let by = By { ears, range: RANGES[self.look.range].1, layers: self.look.heard() };
        Ok(file::Asked { kept, by, own: self.tried.own(), clips })
    }
    /// The air it is heard through.
    pub fn air(&self) -> Air {
        self.air.unwrap_or_else(|| places::of(&self.look, 1).listener.air)
    }
    /// Whose life is heard, once it is, by which the curves are drawn: its world's, on the cover the ear is over (none: its land does not say).
    pub fn life(&self) -> Option<(World, Option<usize>)> {
        self.of.map(|o| (o.1, self.over))
    }
}
/// The voices' seed: the world opened's.
fn seed(world: Option<(&Flown, bool)>) -> u32 {
    world.map_or(1, |(f, _)| f.over.place().mapped.facts.seed)
}
/// What a hearing says of its ear and its wind, the sun there.
fn figured(h: &Hearing, sun: (f64, bool)) -> Figures {
    let from = f64::from(h.wind.from.x).atan2(f64::from(h.wind.from.z)).to_degrees().rem_euclid(360.0);
    Figures { lasting: h.lasting, used: h.ear.used, wind: h.wind.speed, from, sun, unplayed: h.unplayed }
}
/// What came out since the last time, `dt` s of it where no device plays it, measured.
fn measured((of, came): (&mut Option<Measured>, &mut Vec<f32>), a: &mut Aloud, pool: &Pool, dt: f64) {
    a.mixed(dt);
    let ears = a.hearing.ears;
    let Some(b) = &mut a.back else { return };
    came.clear();
    b.came(came);
    if of.as_ref().is_none_or(|m| !m.fits(ears, b.rate)) {
        *of = Some(Measured::new(ears, b.rate));
    }
    if let Some(m) = of {
        m.hear(came);
        m.check(pool);
    }
}
