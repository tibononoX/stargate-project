//! Who walks over a world flown over: carried on by `sim::foot` on the chart, over the land as it is drawn and the rocks near him, kept out of the
//! stumps and trees' trunks near him and what of the gate stands there. The way asked is the eye's own, level.
mod eyes;

use std::cell::{Cell, RefCell};

use forms::jumper::told::Parked;
use sim::aboard::within::{Held, Lean, UPRIGHT, Within, back, quat_of, share};
use sim::ship::times;
use sim::foot::{Ground, Input, Mover, Solid, moved};
use sim::met::rocks_top;
use sim::person::body::Did;
use sim::person::holds::Figure;
use sim::bob::Bob;
use sim::tracks::{Track, What as Left};
use sim::rig::{Ask, Eye, RIG, Rig, View, Who, eye_for, rigged};
use world::moment::{At, Chart, Under};
use world::worlds::{Placed, Squares};

use crate::berths::Moored;
use crate::boarding::ShipMet;

/// An eye on foot is so high over its feet, m (today's `bob.ts`), the man's (whoever one plays: `Walking::eyes`); crouched, so much lower.
pub const EYES: f64 = 1.712;
const CROUCHED: f64 = 0.5;
/// How far round him the rocks and stumps he may meet are gathered, m; how far over the ground his feet are kept (today's `NEAR_ROCKS`,
/// `OVER_GROUND`).
const NEAR_ROCKS: f64 = 5.0;
const OVER_GROUND: f64 = 0.008;
/// Aboard, the land is where it is under the jumper while that is no higher over it than this, m, and no more on its side than this (its up's own
/// up); else nothing one could come down on, so far under it.
const BY_LAND: f64 = 30.0;
const ON_SIDE: f64 = 0.5;
/// What a boot stands on so much over the land is no land: a rock, the gate's stone. Under so much water it leaves no print. m.
const ON_LAND: f64 = 0.04;
const UNDER_WATER: f64 = 0.03;
/// So far under the land, m, a walker is not where he could be (more than a step down into it), but was put there before its ground came.
const UNDER_LAND: f64 = 1.0;
/// The ground's view goes no farther off him by hand, m (today's CameraTrial `PAN_MOST`).
const PAN_MOST: f64 = 40_000.0;

/// What is kept of him as his world is made again: where he stands, how he is seen, the map's height, what he is aboard.
pub(crate) type Stands = (Option<Mover>, View, Option<f64>, Option<Within>);
/// His view at the map moved so far by hand, as high over the land it looks at as over his (`feet`).
fn panned_eye(e: Eye, [px, _, pz]: [f64; 3], [fx, fz]: [f64; 2], top: impl Fn(f64, f64) -> f64) -> Eye {
    if px == 0.0 && pz == 0.0 {
        return e;
    }
    let (x, z) = (e.at[0] + px, e.at[2] + pz);
    Eye { at: [x, (top(x, z) + 10.0).max(e.at[1] + top(fx + px, fz + pz) - top(fx, fz)), z], ..e }
}
/// The ground there, the sea's own top over its floor. The ground lent is given back as it answers: asked for twice at once, it stops the game (2026-12-24).
fn floored(under: &RefCell<&mut Under>, way: [f64; 3], squares: &Squares) -> f64 {
    under.borrow_mut().floor(way, squares).unwrap_or(f64::NEG_INFINITY)
}
/// An eye told as the world is.
fn told(e: &Eye, chart: &Chart, r: f64) -> At {
    At { up: chart.way([e.at[0], e.at[2]], r), y: e.at[1], yaw: e.yaw, pitch: e.pitch, roll: e.roll }
}

/// The prints his feet left this beat, on the planet, where their ground takes one (`bare`: land, no water over it).
fn printed(p: &crate::personed::Personed, m: &Mover, (chart, r): (&Chart, f64), bare: impl Fn([f64; 3]) -> bool) -> [Option<Track>; 2] {
    // (Harder as he goes faster.)
    let press = (0.9 + 0.07 * m.vx.hypot(m.vz)).min(1.3) as f32;
    [(0, Left::Left), (1, Left::Right)].map(|(foot, what)| {
        let (at, heading) = p.left(foot).filter(|(at, _)| bare(*at))?;
        let way = chart.way([at[0], at[2]], r);
        let ahead = chart.way([at[0] + heading.sin(), at[2] + heading.cos()], r);
        let to = [0, 1, 2].map(|k| ahead[k] - way[k]);
        let long = base::sums::length(to);
        Some(Track { way, to: to.map(|v| (v / long) as f32), what, press, at: 0.0, lasts: 0.0 })
    })
}

/// Him, and what he meets near him, gathered where he last was (on the chart): the rocks as they lie, and all he bumps into.
pub struct Walking {
    walker: Option<Mover>,
    gathered: [f64; 2],
    met: crate::underfoot::Met,
    joined: Vec<Solid>,
    /// The caves near, as they lie on the chart (`Flown::afoot`).
    pub(crate) hollows: crate::caved::met::Hollows,
    /// What of the ships he may stand on, gathered with them.
    floors: Vec<Solid>,
    /// Whether he is in the place behind a gate's water: its walls stop him.
    pub within: bool,
    /// His body, once his figure is read.
    pub person: Option<crate::personed::Personed>,
    /// Another's, asked for and being read.
    reading: Option<crate::personed::Reading>,
    /// The camera on foot (today's `rig.ts`), the way of seeing asked, and where the view is drawn from now (none: his own eyes).
    rig: Option<Rig>,
    pub view: View,
    pub drawn: Option<At>,
    /// What his body did.
    done: crate::footfalls::Footfalls,
    /// The prints his feet left this beat, for the world he walks on to keep (`Flown::afoot`); when is its to say.
    pub(crate) prints: [Option<Track>; 2],
    /// His head through his eyes (today's `bob.ts`).
    bob: Option<Bob>,
    /// Where the view is from over his feet through his eyes, steadied (`sim::bob::placed`); how far the view is in his eyes (1), not behind him (0).
    place: Option<sim::bob::Place>,
    into: f64,
    /// How much his head moves the view, the player's comfort: 1 as the game has it, 0 still.
    pub motion: f64,
    /// How softly the camera follows where it is turned, s (the player's; none through his eyes).
    pub soft: f64,
    /// The star map's ground, open: its view so high over him (m); none, shut (today's CameraTrial `groundHigh`).
    pub map: Option<f64>,
    /// The ground's view moved by hand (m along the chart), going back over him once asked or shut; how high it was last asked.
    pan: [f64; 2],
    homing: bool,
    high: f64,
    /// The ground's view as drawn: its eye, the ground under it, where the gate is (on the chart, 4 m over its ground); none, not up at the map.
    pub map_eye: Option<(Eye, f64, [f64; 3])>,
    /// Aboard the jumper, on foot or sat: where he is reckoned and where that is now (`sim::aboard::within`). None: on the world's own ground.
    aboard: Option<Within>,
    /// How far he leans yet from the upright of what he stands on, just come aboard or ashore.
    lean: Lean,
    /// The eye the view is drawn from and his own, where they are reckoned: as he is set down into a seat nothing else tells them.
    own_eye: Option<(Eye, [f64; 3])>,
    /// How far his eyes are aside of his feet on the chart, m, off the jumper and still leaning from its upright: his feet are found from them.
    aside: [f64; 2],
    /// Through his own eyes nothing of him is drawn (the player's setting).
    pub(crate) bodiless: bool,
}
impl Walking {
    /// The map open by the beat's asks (today's M, at any of its levels): the view up, at the height last asked, if the ground's view has not set one.
    pub fn map_open(&mut self, open: bool) {
        if open && self.map.is_none() {
            self.map = Some(self.high);
        }
    }
}
impl Default for Walking {
    fn default() -> Walking {
        Walking::of(Figure::Man)
    }
}
impl Walking {
    /// As new, `who` played: read here, if they were another.
    pub fn anew_as(&mut self, who: Figure) {
        if self.person.as_ref().is_none_or(|p| p.who != who) {
            self.person = Walking::of(who).person;
        }
        self.reading = None;
        self.anew();
    }
    /// As new, the person kept: his model and motion read once (some 0.6 s), only how and where he stood forgotten.
    pub fn anew(&mut self) {
        let (person, reading) = (self.person.take().map(crate::personed::Personed::anew), self.reading.take());
        // (What he did is counted on: whoever heard it so far would else miss the next.)
        let done = self.done.anew();
        *self = Walking { done, reading, ..Walking::with(person) };
    }
    pub fn of(who: Figure) -> Walking {
        Walking::with(crate::personed::Personed::new(who).map_err(|e| println!("the person: {e}")).ok())
    }
    /// How high one's eyes are over one's feet as one stands, m.
    pub fn eyes(&self) -> f64 {
        self.person.as_ref().map_or(EYES, crate::personed::Personed::eyes)
    }
    /// How high they are over one's feet now, m.
    fn eyes_of(&self, m: &Mover) -> f64 {
        self.eyes() - if m.crouched { CROUCHED } else { 0.0 }
    }
    /// Whom one plays from now on: read beside the frames, unless it is that one already; `comes` puts them there.
    pub fn plays(&mut self, who: Figure) {
        if self.person.as_ref().is_some_and(|p| p.who == who || p.ordered) {
            self.reading = None;
        } else if self.reading.as_ref().is_none_or(|r| r.who != who) {
            self.reading = Some(crate::personed::Reading::new(who));
        }
    }
    /// The one asked for put in the other's place, once read: how much higher their eyes are, m. None: nobody new.
    pub(crate) fn comes(&mut self) -> Option<f64> {
        let there = self.reading.as_ref()?.there()?;
        self.reading = None;
        let new = there.map_err(|e| println!("the person: {e}")).ok()?;
        Some(self.taken_over(new))
    }
    /// Another person put in the place of the one there: how much higher their eyes are, m.
    pub(crate) fn taken_over(&mut self, mut new: crate::personed::Personed) -> f64 {
        let was = self.eyes();
        if let Some(old) = &self.person {
            new.takes_over(old, self.walker.as_ref());
        }
        (self.person, self.bob, self.place) = (Some(new), None, None);
        self.eyes() - was
    }
    fn with(person: Option<crate::personed::Personed>) -> Walking {
        /// Room from the start for so many things met round one: a list that grows as one walks asks for memory in the midst of a frame.
        const MET: usize = 3072;
        Walking { walker: None, gathered: [f64::NAN; 2], met: Default::default(), joined: Vec::with_capacity(MET), hollows: Default::default(), floors: Vec::with_capacity(MET), within: false, person, reading: None, rig: None, view: View::Eyes, drawn: None, done: Default::default(), prints: [None; 2], bob: None, place: None, into: 1.0, motion: 1.0, soft: RIG.soft, map: None, pan: [0.0; 2], homing: false, high: ui::ground::FIRST_HIGH, map_eye: None, aboard: None, lean: Lean(UPRIGHT), own_eye: None, aside: [0.0; 2], bodiless: false }
    }
}
impl Walking {
    /// Stood where the eye is from now on: who walked elsewhere is forgotten.
    pub fn stood(&mut self) {
        self.walker = None;
        if let Some(p) = &mut self.person {
            p.stood();
        }
        (self.rig, self.bob, self.aside) = (None, None, [0.0; 2]);
    }
    /// Where he stands, how he is seen, the map's height, what he is aboard: what is kept of him as his world is made again under him (`remade.rs`).
    pub(crate) fn stands(&self) -> Stands {
        (self.walker, self.view, self.map, self.aboard)
    }
    pub(crate) fn stands_so(&mut self, stands: Stands) {
        (self.walker, self.view, self.map, self.aboard) = stands;
    }
    /// Aboard the jumper as it is (`now`), from now on if he was not: where he is reckoned.
    pub(crate) fn aboard(&mut self, now: &Parked) -> Within {
        *self.aboard.get_or_insert_with(|| Within::of(now))
    }
    pub fn is_aboard(&self) -> bool {
        self.aboard.is_some()
    }
    /// Up from a seat of the jumper as it is, aboard it on foot from here: how it would stand level.
    pub(crate) fn stands_up(&mut self, now: &Parked) -> Parked {
        self.stood();
        let within = Within::of(now);
        (self.aboard, self.lean, self.own_eye) = (Some(within), Lean(UPRIGHT), None);
        within.own
    }
    pub(crate) fn stands_at(&mut self, at: [f64; 3], facing: f64) {
        self.walker = Some(Mover::standing(at, facing));
    }
    /// His eyes on the chart, just stood up there, and the way he looks, as he is reckoned: the way he looked on the chart, or as he faces.
    pub(crate) fn stood_eye(&self, looked: Option<[f64; 3]>, facing: f64) -> ([f64; 3], [f64; 3]) {
        let held = self.held();
        let eyes = self.walker.map_or([0.0; 3], |m| [m.x, m.y + self.eyes(), m.z]);
        let way = looked.map_or([facing.sin(), 0.0, facing.cos()], |v| held.map_or(v, |h| h.back_way(v)));
        (held.map_or(eyes, |h| h.at(eyes)), way)
    }
    /// From where he is reckoned to the chart, leaning as he does; none: he is on it, upright.
    fn held(&self) -> Option<Held> {
        let held = self.aboard.and_then(|w| w.held());
        self.walker.map_or(held, |m| Held::leaning(held, [m.x, m.y, m.z], self.lean.0))
    }
    /// A way he looks or goes, on the chart.
    pub fn way(&self, v: [f64; 3]) -> [f64; 3] {
        self.held().map_or(v, |h| h.way(v))
    }
    /// A way on the chart, as he is reckoned.
    pub fn own_way(&self, v: [f64; 3]) -> [f64; 3] {
        self.held().map_or(v, |h| h.back_way(v))
    }
    /// The jumper gone on to where it is now, he with it if he is aboard (ticket 133: it slid away under him); told each beat, after its own.
    pub(crate) fn goes_with(&mut self, now: &Parked, s: f64) {
        self.lean.beat(s);
        if let Some(w) = &mut self.aboard {
            w.now = *now;
        }
        self.keeps();
    }
    /// The jumper drawn so and he with it, his body `by` off where he is reckoned: for a frame between two beats (`evenly.rs`).
    pub(crate) fn drawn_with(&mut self, now: &Parked, by: [f64; 3]) {
        if let Some(w) = &mut self.aboard {
            w.now = *now;
        }
        self.keeps();
        if let Some(p) = self.person.as_mut().filter(|_| by != [0.0; 3]) {
            let h = p.held.unwrap_or(Held::NONE);
            let by = h.way(by);
            p.held = Some(Held { to: [0, 1, 2].map(|k| h.to[k] + by[k]), ..h });
        }
    }
    /// Aboard on foot, all he looks at in it told by it alone, no chart in it (the owner, 2026-12-27: "the ship you're in is becomes your character's main reference
    /// frame"): where it stands as he is reckoned in it, his eyes there and the way he looks (`way`: by `At`'s own angles). None: he is not.
    pub(crate) fn own_looks(&self, way: [f64; 3]) -> Option<(Parked, [f64; 3], [f64; 3])> {
        let (w, m) = (self.aboard?, self.walker?);
        // (Through his eyes, from where the view is.)
        let own = self.own_eye.filter(|_| self.in_his_eyes()).map(|(e, _)| e.at);
        let (feet, eyes) = ([m.x, m.y, m.z], own.unwrap_or([m.x, m.y + self.eyes_of(&m), m.z]));
        // (Just come aboard a tilted one, he leans yet.)
        let round = quat_of(&w.held().unwrap_or(Held::NONE).turn);
        let lean = if self.lean.0 == UPRIGHT { UPRIGHT } else { times(times(back(round), self.lean.0), round) };
        Some(Held::leaning(None, feet, lean).map_or((w.own, eyes, way), |h| (w.own, h.at(eyes), h.way(way))))
    }
    /// Where his feet are as he is reckoned, and whether that is aboard the jumper.
    pub fn reckoned(&self) -> Option<([f64; 3], bool)> {
        self.walker.map(|m| ([m.x, m.y, m.z], self.aboard.is_some()))
    }
    /// His body's joints told where he is reckoned; himself, whether he is seen through his own eyes.
    fn keeps(&mut self) {
        let (held, own_eyes) = (self.held(), !self.behind());
        if let Some(p) = &mut self.person {
            (p.held, p.own_eyes) = (held, own_eyes);
        }
    }
    /// His eye on the chart where it is now, and the one the view is drawn from, nothing of him moving but what he is aboard: as he is set down into
    /// a seat. None: he is not aboard.
    pub(crate) fn carried(&mut self, at: &At, (chart, r): (&Chart, f64)) -> Option<At> {
        self.aboard?;
        let ((drawn, eyes), held) = (self.own_eye?, self.held());
        let e = held.map_or(drawn, |h| h.eye(drawn));
        self.drawn = Some(told(&e, chart, r));
        let [x, y, z] = held.map_or(eyes, |h| h.at(eyes));
        Some(At { up: chart.way([x, z], r), y, ..*at })
    }
    /// Come aboard as he stands over its floors (`floors`, in its own frame; `now`: as it is), ashore past them, where he is and as he is, but
    /// that he leans over to the other upright (today's `CameraTrial.tsx`, `aboardAt`). `at`: his eye, its way turned as he is.
    pub(crate) fn boards(&mut self, floors: &[forms::jumper::solid::Floor], now: &Parked, at: &mut At, (chart, r): (&Chart, f64)) {
        let (tilt, by, turned) = if let Some(w) = self.aboard {
            let Some(m) = self.walker else { return };
            if sim::aboard::aboard_at(floors, &w.own, [m.x, m.y, m.z]) {
                return;
            }
            let ((turned, tilt), feet) = (w.turned(), w.held().map_or([m.x, m.y, m.z], |h| h.at([m.x, m.y, m.z])));
            self.aboard = None;
            self.lean.ashore(tilt);
            // (The eye told is where it was in the jumper, tilted: his feet are not under it. He was shoved so far down the slope as he left the ramp.)
            let [ex, ez] = chart.flat(at.up, r);
            self.aside = [ex - feet[0], ez - feet[2]];
            (tilt, [feet[0] - m.x, feet[1] - m.y, feet[2] - m.z], turned)
        } else {
            // (Where the eye is on the chart, which may have been laid anew since: `step`.)
            let ([x, z], y) = (self.under_eye(chart.flat(at.up, r)), self.walker.map_or(at.y - self.eyes(), |m| m.y));
            if !sim::aboard::aboard_at(floors, now, [x, y, z]) {
                return;
            }
            let w = Within::of(now);
            let tilt = w.turned().1;
            self.aboard = Some(w);
            let own = w.held().map_or([x, y, z], |h| h.back([x, y, z]));
            match &mut self.walker {
                Some(m) => {
                    (m.x, m.z) = (x, z);
                    self.lean.aboard(tilt);
                }
                // (Stood anew: `step` puts him there, upright in it.)
                None => self.lean = Lean(UPRIGHT),
            }
            (tilt, [own[0] - x, own[1] - y, own[2] - z], 0.0)
        };
        self.gathered = [f64::NAN; 2];
        if by == [0.0; 3] && turned == 0.0 && tilt == UPRIGHT {
            return;
        }
        let (sin, cos) = turned.sin_cos();
        let round = |[x, z]: [f64; 2]| [x * cos + z * sin, z * cos - x * sin];
        if let Some(m) = &mut self.walker {
            (m.x, m.y, m.z, m.facing) = (m.x + by[0], m.y + by[1], m.z + by[2], m.facing + turned);
            ([m.vx, m.vz], m.go) = (round([m.vx, m.vz]), round(m.go));
        }
        if let Some(rig) = &mut self.rig {
            rig.at = [0, 1, 2].map(|k| rig.at[k] + by[k]);
            (rig.yaw, rig.yaw_to) = (rig.yaw + turned, rig.yaw_to + turned);
        }
        at.yaw += turned;
        // (His body with him; turned round since he came aboard, stood anew there.)
        if let Some(p) = &mut self.person {
            if turned == 0.0 { p.shifted(by) } else { p.stood() }
        }
    }
    /// Where the jumper stands for what he meets of it: as he is reckoned aboard it, as it is else; and where he is by that.
    pub(crate) fn meets(&self, now: &Parked, [x, y, z]: [f64; 3]) -> (Parked, [f64; 3]) {
        let Some(w) = self.aboard else { return (*now, [x, y, z]) };
        let own = self.walker.map_or_else(|| w.held().map_or([x, y, z], |h| h.back([x, y, z])), |m| [m.x, m.y, m.z]);
        (w.own, own)
    }
    /// What he meets round there, gathered again once he has gone a metre, or the chart was laid anew: the rocks, stumps and trunks within reach;
    /// with what of the gate stands there (`gate`: its event horizon a wall), and the jumper's, in the room they had. Aboard, the jumper's alone.
    /// And those of the ships that stand by with them (`hull`).
    fn gathers(&mut self, (forest, (ship, hull), gate): (Option<&crate::forest::Forest>, (Option<&ShipMet<'_>>, Option<Moored<'_>>), Option<bool>), (place, chart): (&Placed, &Chart), [x, z]: [f64; 2]) {
        let ashore = self.aboard.is_none();
        if let Some(forest) = forest.filter(|_| ashore && !((self.gathered[0] - x).abs() < 1.0 && (self.gathered[1] - z).abs() < 1.0)) {
            self.gathered = [x, z];
            self.met.gather(forest.things(), place, chart, [x, z], NEAR_ROCKS + 1.5);
            forest.trunks(place, chart, [x, z], NEAR_ROCKS + 1.5, |x, z, r, foot| self.met.post(x, z, r, foot));
        }
        self.joined.clear();
        self.joined.extend(self.met.blocks.iter().filter(|_| ashore).chain(ship.map_or(&[][..], |g| &g.ground.blocks)).chain(hull.map_or(&[][..], |h| h.blocks)).cloned());
        self.floors.clear();
        self.floors.extend(ship.map_or(&[][..], |g| &g.ground.solids).iter().chain(hull.map_or(&[][..], |h| h.solids)).cloned());
        if let Some(shut) = gate.filter(|_| ashore) {
            sim::met::gate_built(shut, &mut self.joined);
            if self.within {
                sim::met::within_built(&mut self.joined);
            }
        }
    }
    /// Where his feet are under his eye there.
    fn under_eye(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        [x - self.aside[0], z - self.aside[1]]
    }
    /// Whether he is seen from behind him, not through his eyes.
    pub fn behind(&self) -> bool {
        self.view != View::Eyes
    }
    /// Where his feet are, on the chart.
    pub fn feet(&self) -> Option<[f64; 3]> {
        let own = self.walker.map(|m| [m.x, m.y, m.z])?;
        Some(self.aboard.and_then(|w| w.held()).map_or(own, |h| h.at(own)))
    }
    /// What his body did (a foot set down, a breath: `sim::person::body`) since it had done so many things, the last few of it, and whether each was
    /// on what stands on the land (a boulder, the gate's steps), not on it; how many it has done.
    pub fn did(&self, since: u64) -> (&[(Did, bool)], u64) {
        self.done.since(since)
    }
    /// Where a place of him is on the chart, from where he is reckoned.
    pub fn placed(&self, p: [f64; 3]) -> [f64; 3] {
        self.held().map_or(p, |h| h.at(p))
    }
    /// How fast he goes over the ground, m/s; none: not on it, in the air.
    pub fn goes(&self) -> Option<f64> {
        self.walker.filter(|m| m.grounded).map(|m| m.vx.hypot(m.vz))
    }
    /// Which way he faces (radians: his way `[sin, cos]` on the chart).
    pub fn facing(&self) -> Option<f64> {
        let m = self.walker?;
        let Some(h) = self.held() else { return Some(m.facing) };
        let [x, _, z] = h.way([m.facing.sin(), 0.0, m.facing.cos()]);
        Some(x.atan2(z))
    }
    /// How he stands now, where he is reckoned, for sitting down from it.
    pub fn stood_at(&self) -> Option<sim::seated::Stood> {
        let m = self.walker?;
        self.person.as_ref()?.standing(forms::person::pose::Spot { x: m.x, y: m.y, z: m.z, facing: m.facing })
    }
    /// The ground's view dragged so many px, the land held under the mouse as far as it is under the view's middle (today's CameraTrial `panBy`);
    /// `focal`: px for 1 m across at 1 m away. Asked back over him: `home`.
    pub fn panned(&mut self, [dx, dy]: [f32; 2], home: bool, focal: f64) {
        if home {
            self.homing = true;
        }
        let Some((e, under, _)) = self.map_eye.filter(|_| dx != 0.0 || dy != 0.0) else { return };
        let far = ((e.at[1] - under) / e.pitch.sin().max(0.2)).max(30.0);
        let k = far / focal;
        let (sy, cy) = (e.yaw.sin(), e.yaw.cos());
        // (Its right, and ahead along the ground: up the screen, stretched by the slant.)
        let up = 1.0 / e.pitch.sin().max(0.3);
        let (dx, dy) = (f64::from(dx), f64::from(dy));
        self.homing = false;
        self.pan[0] += (-cy * dx - sy * dy * up) * k;
        self.pan[1] += (sy * dx - cy * dy * up) * k;
        let off = self.pan[0].hypot(self.pan[1]);
        if off > PAN_MOST {
            self.pan = self.pan.map(|v| v * PAN_MOST / off);
        }
    }
    /// The ground's view as high as the map asks; moved by hand, going back over whoever it is over once asked, or shut.
    fn homes(map: Option<f64>, (high, pan, homing): (&mut f64, &mut [f64; 2], &mut bool), s: f64) {
        if let Some(h) = map {
            *high = h;
        } else {
            *homing = true;
        }
        if *homing {
            let k = (-s * 7.0).exp();
            *pan = pan.map(|v| v * k);
            if pan[0].hypot(pan[1]) < 0.5 {
                (*pan, *homing) = ([0.0; 2], false);
            }
        }
    }
    /// Flying the free camera, the ground's view over it (today's CameraTrial `groundView`, free): over where it is, moved by hand, as high over the
    /// ground there as asked, at the map's tilt, its heading the camera's. `amid`: the place under the camera in the middle of the
    /// view, as he is on foot (sat in the jumper). `land`: the ground at a place of the chart, m. None: the map's ground is not open.
    pub fn aloft(&mut self, (at, amid): (&At, bool), (chart, r): (&Chart, f64), mut land: impl FnMut(f64, f64) -> f64, s: f64) -> Option<At> {
        Self::homes(self.map, (&mut self.high, &mut self.pan, &mut self.homing), s);
        let Some(high) = self.map else {
            self.map_eye = None;
            return None;
        };
        let [x, z] = chart.flat(at.up, r);
        // (Its look meets the ground so far ahead of it.)
        let behind = if amid { high / RIG.map_tilt.to_radians().tan() } else { 0.0 };
        let (x, z) = (x + self.pan[0] + behind * at.yaw.sin(), z + self.pan[1] + behind * at.yaw.cos());
        let under = land(x, z);
        let e = Eye { at: [x, under + high, z], yaw: at.yaw, pitch: RIG.map_tilt.to_radians(), roll: 0.0 };
        let [gx, gz] = chart.flat(world::sky::UP, r);
        self.map_eye = Some((e, under, [gx, land(gx, gz) + 4.0, gz]));
        Some(At { up: chart.way([x, z], r), y: e.at[1], yaw: e.yaw, pitch: e.pitch, roll: 0.0 })
    }
    /// The ground's view was moved off him (today's: more than 5 m).
    pub fn is_panned(&self) -> bool {
        self.pan[0].hypot(self.pan[1]) > 5.0
    }
    /// The next way of seeing (today's V): near, middle, far behind him, through his eyes.
    pub fn next_view(&mut self) {
        self.view = View::ALL[(self.view as usize + 1) % View::ALL.len()];
    }
    /// Him as this beat finds him. (Stood anew: on what is under his feet there, the jumper's floors too. And never under the land: where its ground came
    /// only after he was put there (a place far from the gate, its squares made after), he is stood on it, his body with him (docs/BUGS.md, the owner
    /// twice, 2026-12-22: "You're still under the ground").)
    fn starts((walker, person): (&mut Option<Mover>, &mut Option<crate::personed::Personed>), [x, y, z]: [f64; 3], ground: &Ground<'_>, land: impl Fn(f64, f64) -> Option<f64>) -> Mover {
        match walker.take() {
            Some(w) if land(w.x, w.z).is_some_and(|l| w.y < l + OVER_GROUND - UNDER_LAND) => {
                if let Some(p) = person {
                    p.stood();
                }
                Mover::standing([x, ground.surface_at(x, z, land(x, z).unwrap_or(y) + OVER_GROUND + 0.3), z], w.facing)
            }
            Some(w) => w,
            None => Mover::standing([x, ground.surface_at(x, z, y + 0.3), z], 0.0),
        }
    }
    /// A beat of `s` seconds: where the eye is after it. `forest`: the trees and what lies among them, if any is drawn; `gate`: whether the gate
    /// stands on the chart (its own), and its wormhole not calm yet: what of it stops him (`sim::met::gate_built`); `asked`: the way he is asked
    /// to go as he faces (to his right, back), how fast, a jump, a crouch. Aboard the jumper all of it is reckoned in that, as if it stood level
    /// (`boards`), the land under it too, nothing else of the world met.
    pub fn step(&mut self, (place, squares, under): (&Placed, &Squares, &mut Under), (forest, (ship, hull), gate): (Option<&crate::forest::Forest>, (Option<ShipMet<'_>>, Option<Moored<'_>>), Option<bool>), at: &At, asked: &Input, s: f64) -> At {
        let (r, chart, stood) = (place.globe.radius, under.chart, at.y - self.eyes());
        let (ship, held) = (ship.as_ref(), self.aboard.and_then(|w| w.held()));
        let (aboard, hull) = (self.aboard, hull.filter(|_| self.aboard.is_none()));
        let [x, z] = self.under_eye(chart.flat(at.up, r));
        let [x, y, z] = match (aboard, self.walker) {
            (Some(_), Some(m)) => [m.x, m.y, m.z],
            _ => held.map_or([x, stood, z], |h| h.back([x, stood, z])),
        };
        let mapped = self.map.is_some() || self.rig.as_ref().is_some_and(|r| r.map > 0.0);
        let under = RefCell::new(under);
        let last = Cell::new(stood);
        // (Where its squares are not there yet, the ground as it last was. No open water holds him up: he walks on its bed, `Under::bottom`; its ice does.
        // Out of a ship so high up that none is made there, as its whole map has it, not his own feet's height: he stood on nothing.)
        let bed = |x: f64, z: f64| {
            let (way, mut under) = (chart.way([x, z], r), under.borrow_mut());
            if let Some(ground) = under.bottom(way, squares, stood) {
                last.set(ground);
            } else if aboard.is_none() {
                last.set(Some(under.coarse(way)).filter(|c| stood - c > BY_LAND).unwrap_or(last.get()));
            }
            last.get()
        };
        // (In a cave, or by one: its floor, its walls.)
        let mut hollows = std::mem::take(&mut self.hollows);
        if aboard.is_none() {
            hollows.enters([x, z], y, bed(x, z));
            hollows.gathers([x, z], y, &bed);
        }
        // (Aboard, as it lies under the jumper: none one could come down on, high over it or that on its side.)
        let none = aboard.filter(|w| none_under(w, (&mut under.borrow_mut(), squares), (&chart, r), stood)).map(|w| w.own.at[1] - BY_LAND);
        // (Seen from the map's height, as it lies: far off along a tilted floor would be far under it.)
        let lies = aboard.filter(|_| mapped).map_or(held, |w| Held::leaning(held, [x, y, z], back(w.turned().1)));
        let land = |x: f64, z: f64| match (none, &lies) {
            (Some(none), _) => none,
            (None, Some(h)) => h.land(&bed, [x, z], y),
            (None, None) => hollows.land([x, z], y, bed(x, z)),
        };
        self.sees_anew();
        self.gathers((forest, (ship, hull), gate), (place, &chart), [x, z]);
        self.joined.extend(hollows.walls().iter().filter(|_| aboard.is_none()).cloned());
        let rocks = if aboard.is_some() { &[][..] } else { &self.met.rocks[..] };
        // (Where the jumper stands turned off square, its floors are the ground there.)
        let floor = |x: f64, z: f64| ship.map_or(f64::NEG_INFINITY, |g| g.floor(x, z));
        let earth = |x: f64, z: f64| {
            // (Over its floors the land is under them, not asked for.)
            let floor = floor(x, z);
            if aboard.is_some() && floor.is_finite() { floor + OVER_GROUND } else { land(x, z).max(rocks_top(rocks, [x, y, z])).max(floor) + OVER_GROUND }
        };
        let input = self.asked_by(asked, at.yaw);
        // (The chart may have been laid anew since: he is where the eye is on it. Under the Earth's pull on every world, as today's game has him.)
        let ground = Ground { earth: &earth, solids: &self.floors, blocks: &self.joined };
        let was = Walking::starts((&mut self.walker, &mut self.person), [x, y, z], &ground, |x, z| aboard.is_none().then(|| land(x, z)));
        let was = self.person.as_ref().map_or(was, |p| p.drive(&was));
        let m = moved(&Mover { x, z, ..was }, &input, &ground, s, 1.0);
        if let Some(p) = &mut self.person {
            // (His body reads the ground's height alone (`sim::person`): what he stands on that is built on it, the jumper's floors square to the
            // chart, is put in it, up to a step over his feet as today's feet reach for it (`feet.ts` `high`). Without them his feet were set on the
            // land under its floor: the owner's play-through, 2026-12-21, "floor in slippery, player clipping through".)
            let stood = |x: f64, z: f64| ground.surface_at(x, z, m.y + sim::foot::STEP + 0.02);
            p.walk(&m, &Ground { earth: &stood, solids: ground.solids, blocks: ground.blocks }, s);
            self.done.keeps(p.did(), p.soles(&stood), |at| stood(at[0], at[2]) - land(at[0], at[2]));
            self.prints = printed(p, &m, (&chart, r), |[x, y, z]| aboard.is_none() && !self.within && (y - land(x, z)).abs() < ON_LAND && floored(&under, chart.way([x, z], r), squares) - land(x, z) < UNDER_WATER);
        }
        self.walker = Some(m);
        // (The map's view is over the sea, not over its floor.)
        let top = |x: f64, z: f64| if aboard.is_some() { land(x, z) } else { land(x, z).max(floored(&under, chart.way([x, z], r), squares)) };
        let over = |x: f64, z: f64| if mapped { earth(x, z).max(top(x, z)) } else { earth(x, z) };
        // (The camera after him: the mouse turned the eye's way, which is the rig's, and the way he goes is the rig's, as today's.)
        Self::homes(self.map, (&mut self.high, &mut self.pan, &mut self.homing), s);
        let (rigs, eyes) = (sim::rig::RigSettings { map_far: self.high, soft: self.soft, ..RIG }, self.eyes_of(&m));
        let rig = self.rig.get_or_insert_with(|| Rig::at([m.x, m.y, m.z], at.yaw, &RIG));
        let drag = [(rig.yaw_to - at.yaw) / (0.0026 * RIG.mouse), (at.pitch - rig.pitch_to) / (0.0026 * RIG.mouse)];
        let ask = Ask { turn: 0.0, way: 0.0, drag, view: self.view, map: self.map.is_some() };
        let who = Who { at: [m.x, m.y, m.z], v: [m.vx, m.vz], facing: m.facing, sprints: asked.pace == sim::foot::Pace::Sprint && (m.vx, m.vz) != (0.0, 0.0), crouches: m.crouched };
        let room = |from: [f64; 3], way: [f64; 3], far: f64| ship.map_or(far, |g| g.room(from, way, far)).min(hull.map_or(far, |h| h.room(from, way, far))).min(hollows.room(from, way, far, &bed));
        *rig = rigged(rig, &rigs, &who, &ask, &over, s, Some(&room));
        let rig = &rig.clone();
        let (yaw, pitch, eyes) = (rig.yaw_to, rig.pitch_to, m.y + eyes);
        let (up, feet) = (rig.map > 0.004, [m.x, m.y, m.z]);
        let behind = eye_for(rig, &rigs, &over, false, Some(&room));
        let e = if up { behind } else { self.through_him(&m, (yaw, pitch), behind, s) };
        // (Up at the map one looks down on the world, not on the jumper's floor: its own upright by and by, `held`.)
        let (from_afar, held) = (rig.map, Held::leaning(held, feet, self.lean.0));
        let seen_from = aboard.filter(|_| from_afar > 0.0).map_or(held, |w| Held::leaning(held, feet, share(back(w.turned().1), sim::rig::smooth(0.0, 0.5, from_afar))));
        let [px, pz] = self.pan.map(|v| v * from_afar);
        let e = panned_eye(e, held.map_or([px, 0.0, pz], |h| h.back_way([px, 0.0, pz])), [m.x, m.z], top);
        self.map_eye = up.then(|| {
            let [gx, gz] = chart.flat(world::sky::UP, r);
            let e = seen_from.map_or(e, |h| h.eye(e));
            (e, bed(e.at[0], e.at[2]).max(floored(&under, chart.way([e.at[0], e.at[2]], r), squares)), [gx, bed(gx, gz) + 4.0, gz])
        });
        self.own_eye = Some((e, [m.x, eyes, m.z]));
        self.drawn = Some(told(&seen_from.map_or(e, |h| h.eye(e)), &chart, r));
        let [ex, ey, ez] = held.map_or([m.x, eyes, m.z], |h| h.at([m.x, eyes, m.z]));
        self.aside = if aboard.is_some() { [0.0; 2] } else { [ex - m.x, ez - m.z] };
        self.keeps();
        self.hollows = hollows;
        At { up: chart.way([ex, ez], r), y: ey, yaw, pitch, ..*at }
    }
}

/// Whether the jumper one is aboard has no land one could come down on: high over it or on its side. Where its squares are not at hand (from high up), as its whole map
/// has it: the ground was his own feet's height a beat before there, which held him up as the jumper fell, till he was out of it through its roof, left behind in space (the
/// owner's play-through, 2026-12-27).
fn none_under(w: &Within, (under, squares): (&mut Under, &Squares), (chart, r): (&Chart, f64), from: f64) -> bool {
    let way = chart.way([w.now.at[0], w.now.at[2]], r);
    w.now.turn[4] < ON_SIDE || w.now.at[1] - under.bottom(way, squares, from).unwrap_or_else(|| under.coarse(way)) > BY_LAND
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flying free with the map's ground open, the view is over the camera as high over the ground as asked, at the map's tilt, its heading kept;
    /// moved by hand, over the place it was moved to; shut, the camera's own again.
    #[test]
    fn the_ground_s_view_over_the_free_camera() {
        let (chart, r) = (Chart { turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], at_gate: true }, 6.0e6);
        let at = At { up: chart.way([120.0, -40.0], r), y: 2500.0, yaw: 0.7, pitch: -0.1, roll: 0.0 };
        let land = |x: f64, _z: f64| 100.0 + 0.1 * x;
        let mut w = Walking { map: Some(900.0), ..Walking::default() };
        let seen = w.aloft((&at, false), (&chart, r), land, 1.0 / 60.0).expect("over it");
        let [x, z] = chart.flat(seen.up, r);
        assert!((x - 120.0).abs() < 1e-6 && (z + 40.0).abs() < 1e-6, "{x} {z}");
        assert!((seen.y - (112.0 + 900.0)).abs() < 1e-9 && seen.yaw == 0.7 && (seen.pitch - 72f64.to_radians()).abs() < 1e-12);
        assert!(w.map_eye.is_some_and(|(_, under, _)| (under - 112.0).abs() < 1e-9));
        w.panned([0.0, -40.0], false, 800.0);
        let moved = w.aloft((&at, false), (&chart, r), land, 1.0 / 60.0).expect("over it");
        assert!(chart.flat(moved.up, r)[0] != 120.0 || chart.flat(moved.up, r)[1] != -40.0, "moved by hand");
        // (Sat in the jumper, moved by nothing: what is under it is in the middle of the view.)
        w.pan = [0.0; 2];
        let sat = w.aloft((&at, true), (&chart, r), land, 1.0 / 60.0).expect("over it");
        let ([x, z], far) = (chart.flat(sat.up, r), 900.0 / 72f64.to_radians().tan());
        assert!((x - far * at.yaw.sin() - 120.0).abs() < 1e-6 && (z - far * at.yaw.cos() + 40.0).abs() < 1e-6, "behind it: {x} {z}");
        w.map = None;
        assert!(w.aloft((&at, false), (&chart, r), land, 1.0 / 60.0).is_none() && w.map_eye.is_none());
    }
}
