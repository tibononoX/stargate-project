//! What is heard in a world flown over or walked on (docs/systems/what-is-heard.md): the sound crate's hearing fed from it each frame (where the ear
//! is and looks, the air, the land round it, the gate's machine, the jumper, one's steps), played by `aloud`.
use std::path::Path;
use std::sync::Arc;

use sound::clips::Clips;
use sound::events::{self, Body, GateLoops, GateNow, Jumper, Stands};
use sound::foley::{Ground, HitKind};

use crate::aloud::{Aloud, recordings};
use crate::flown::Flown;
use crate::round::There;
use crate::taped::Taped;

mod cued;
mod ship;
mod water;

/// Low growth so thick (`Lay::grown`) begins to brush one's legs, and stands to the knees.
const KNEES: (f32, f32) = (0.35, 0.95);
/// m from the gate's middle: what stands on the land there is the gate's stone.
const BY_GATE: f64 = 9.0;

pub struct Heard {
    aloud: Aloud,
    gate: GateLoops,
    jumper: Jumper,
    /// How many times its mode had changed as it was last heard; how far up its engine is wound, 0 to 1, as last told at such a time, s.
    changes: u32,
    wound: (f64, f64),
    /// Whether the ship flown is down on the ground, and when it last stood there, s.
    down: (bool, f64),
    /// Which of the gate's cues were heard.
    cued: cued::Cued,
    world: Option<u32>,
    /// The way through the gate.
    way: water::Way,
    /// How many of the things the walker's body did were heard.
    did: u64,
    /// The sun over the horizon, degrees; whether it last went up.
    sun: f64,
    /// Now, and when a bar moved was last heard, s.
    now: f64,
    ticked: f64,
    rises: bool,
    beats: u32,
    /// Its world is being loaded: nothing is heard.
    waits: bool,
    /// How many times one had come to where one went.
    came: Option<u32>,
    /// When a cave's drops were last heard, s.
    dripped: f64,
    /// No device plays it: mixed and kept here, to be written (a copy given orders); when it was last mixed, s.
    taped: Option<(Taped, f64)>,
}
impl Heard {
    /// Today's clips read, the default device opened; with none, nothing is played but all is worked out.
    pub fn open(rust: &Path) -> Heard {
        Heard::of(recordings(rust))
    }
    /// The clips given (a page fetches them), the default device opened.
    pub fn of(clips: impl Into<Arc<Clips>>) -> Heard {
        Heard::with(Aloud::of(clips.into(), false), None)
    }
    /// The Ascended Editor's: as `open`, what comes out handed back, to be measured.
    pub fn measured(rust: &Path) -> Heard {
        Heard::with(Aloud::handing_back(Arc::new(recordings(rust)), false), None)
    }
    /// The same by no device.
    pub fn unplayed(clips: Arc<Clips>) -> Heard {
        Heard::with(Aloud::handing_back(clips, true), None)
    }
    /// What a copy given orders hears: played by no device, kept to be written.
    pub fn taped(rust: &Path) -> Heard {
        let clips = Arc::new(recordings(rust));
        let (aloud, orders) = Aloud::given(clips.clone());
        Heard::with(aloud, Some((Taped::new(clips, orders), f64::INFINITY)))
    }
    /// What was heard since the last time, written; what is heard now, in words.
    pub fn written(&mut self, to: &Path) -> Result<String, String> {
        self.taped.as_mut().ok_or("it is played, not kept".to_string()).and_then(|t| t.0.written(to))
    }
    pub fn said(&self) -> String {
        crate::taped::said(self.aloud.hearing.ear.used, self.aloud.hearing.told())
    }
    /// Who sings or calls round the ear, near or far: how many of each kind, how often now, in words.
    pub fn who(&self, there: &There<'_>) -> String {
        let all = self.aloud.hearing.singers(&there.moment(self.rises, self.aloud.hearing.wind.speed));
        let each = |(s, n, often): &(sound::life::Singer, usize, f32)| format!("{:?} {n} of {}, {often:.1} a minute", s.kind, s.many);
        if all.is_empty() { "nobody sings there".into() } else { format!("who sings there: {}", all.iter().map(each).collect::<Vec<_>>().join(", ")) }
    }
    fn with(aloud: Aloud, taped: Option<(Taped, f64)>) -> Heard {
        let aloud = aloud.as_saved();
        Heard {
            taped,
            aloud,
            gate: GateLoops::default(),
            jumper: Jumper::default(),
            changes: 0,
            wound: (0.0, f64::INFINITY),
            down: (true, f64::INFINITY),
            cued: cued::Cued::default(),
            world: None,
            way: water::Way::default(),
            did: u64::MAX,
            sun: 0.0,
            now: 0.0,
            ticked: 0.0,
            rises: false,
            beats: 0,
            waits: false,
            came: None, dripped: f64::NEG_INFINITY,
        }
    }
    /// The player's sound settings, heard from the next beat.
    pub fn set(&mut self, s: &ui::settings::Sound) {
        self.aloud.set(s);
    }
    /// Lent to the Ascended Editor's audio tuner: which layers of it, by which figures; what comes out.
    pub fn lent(&mut self) -> &mut Aloud {
        &mut self.aloud
    }
    /// The game's own again, all of it, once it was lent; its volumes and its ears are the settings' (`set`).
    pub fn given_back(&mut self) {
        self.aloud.given_back();
    }
    /// Whether a device plays it.
    pub fn played(&self) -> bool {
        self.aloud.played()
    }
    /// What it is heard through in fact: as the device was found, or as chosen.
    pub fn through(&self) -> ui::settings::Through {
        self.aloud.heard_by()
    }
    /// What was done on the screens: a screen opened or shut before a press, which it came by; a bar moved, some fifteen times a second at the most.
    pub fn screens(&mut self, did: ui::Did) {
        let kind = if self.waits {
            return;
        } else if did.opened {
            HitKind::Opens
        } else if did.shut {
            HitKind::Shuts
        } else if did.pressed {
            HitKind::Press
        } else if did.set && self.now - self.ticked > 0.065 {
            self.ticked = self.now;
            HitKind::Tick
        } else {
            return;
        };
        events::on_screen(&mut self.aloud.hearing, kind, self.beats);
    }
    /// Which of the options' ways the device can play.
    pub fn offered(&self) -> [bool; ui::settings::Through::ALL.len()] {
        self.aloud.offered()
    }
    pub fn recorded(&self) -> &Arc<Clips> {
        self.aloud.recorded()
    }
    /// Silenced where it is while its world waits, or going on from there.
    pub fn silence(&mut self, on: bool) {
        self.aloud.hearing.silence(on);
    }

    /// A frame, at `s` seconds by a clock that only ever goes on; nothing while its world is being loaded. (It was given the one the frames' figures are told by, begun again every half second, so nothing
    /// heard was ever over: some twenty steps on, nothing else had a voice; nor was the land round the ear asked again.)
    pub fn beat(&mut self, f: &Flown, s: f64) -> &mut Heard {
        self.beat_by(f, s, f.trip.ridden().map(|t| (t, f.trip.going())))
    }
    /// The same, by this ride through the wormhole, and whether one is still in it, whoever has it: the game's own; the Ascended Editor's, its bar's.
    pub fn beat_by(&mut self, f: &Flown, s: f64, ride: water::Ride) -> &mut Heard {
        self.now = s;
        if self.aloud.keep(s) {
            (self.gate, self.jumper, self.way) = (GateLoops::default(), Jumper::default(), water::Way::default());
        }
        self.beats = self.beats.wrapping_add(1);
        self.waits = f.loading().is_some();
        if self.waits {
            self.aloud.hearing.waits();
            // (What its gate did meanwhile is over.)
            self.cued = cued::Cued::default();
        } else {
            self.all_heard(f, s, ride);
        }
        if let Some((t, was)) = &mut self.taped {
            t.goes((s - was.min(s)).min(0.5));
            *was = s;
        }
        self
    }
    fn all_heard(&mut self, f: &Flown, s: f64, ride: water::Ride) {
        let there = There::of(f);
        if self.world != Some(there.world.seed) {
            self.world = Some(there.world.seed);
            self.aloud.hearing.world(&there.world);
            self.cued = cued::Cued::default();
            self.gate.stop(&mut self.aloud.hearing);
            // (Flown there in it, it goes on; else what stands there is another.)
            if !f.seated {
                self.no_ship();
            }
        }
        // (As life goes it moves some hundred-thousandth of a degree a frame, and none while the clock is held: which way it last went.)
        if there.sun != self.sun {
            (self.rises, self.sun) = (there.sun > self.sun, there.sun);
        }
        let moment = there.moment(self.rises, self.aloud.hearing.wind.speed);
        self.aloud.hearing.fronts = Some(there.fronts);
        self.aloud.hearing.beat(s, &there.listener, &there.land, &there.land, &moment, &there.spot);
        let (underfoot, stands, drowned, deep) = (there.underfoot, there.gate, there.drowned, there.deep);
        self.gate_heard(f, f.when.played);
        self.water_heard(f, ride.filter(|r| r.1).map(|r| r.0.riding().t));
        self.ride_heard(ride.map(|r| r.0));
        self.ship_heard(f, s);
        // (Far in a cave, what is outside is all but gone.)
        if deep > 0.0 {
            self.aloud.hearing.shut_in(deep as f32);
        }
        // (Its own drops, each where it falls.)
        let was = std::mem::replace(&mut self.dripped, s);
        if (0.0..1.0).contains(&(s - was)) {
            for (at, seed) in f.walking.hollows.drops([was, s], there.listener.at) {
                events::drop_falls(&mut self.aloud.hearing, at, seed);
            }
        }
        // (Where one went, come to: a short tone.)
        let came = Some(f.placed.going.came);
        if self.came.replace(f.placed.going.came).is_some_and(|was| Some(was) != came) {
            events::on_screen(&mut self.aloud.hearing, HitKind::Beep(880.0, 0.14), self.beats);
        }
        self.body_heard(f, (underfoot, stands), drowned);
    }
    fn gate_heard(&mut self, f: &Flown, now: f64) {
        let Some((g, d)) = f.gated.as_ref().and_then(|g| Some((g, g.dialled.as_ref()?))) else {
            return self.gate.stop(&mut self.aloud.hearing);
        };
        let gate = [0.0, g.horizon.centre(), 0.0];
        let dhd = [forms::dhd::told::SPOT[0], g.dhd_high.unwrap_or(0.0) + 1.0, forms::dhd::told::SPOT[1]];
        let stands = Stands::upright(gate, dhd);
        // (One who goes through is heard at the water itself: `water_heard`.)
        let due = self.cued.due(&d.machine, d.here, now);
        for c in due.iter().filter(|c| c.name != rules::gate::CueName::TravelWormhole) {
            events::cue(&mut self.aloud.hearing, c.name, c.n, (c.at as u32).wrapping_mul(2_654_435_761), &stands);
        }
        let state = d.machine.gate(d.here);
        let ring = state.as_ref().and_then(|s| {
            let left = s.ring.started_at + s.ring.duration_ms - now;
            let back = matches!(s.phase, rules::gate::GatePhase::Failed) || s.aborting;
            (s.ring.duration_ms > 0.0 && left > 0.0).then_some(((s.ring.started_at as u64) ^ (s.ring.to.to_bits() << 1), back, (left / 1000.0) as f32))
        });
        let iris = state.as_ref().and_then(|s| s.iris).is_some_and(|i| i.closed);
        let wormhole = d.moves.and_then(|m| m.wormhole).is_some();
        self.gate.set(&mut self.aloud.hearing, &GateNow { at: gate, wormhole, iris, alarm: None, ring });
    }
    /// What one's own body does, each thing where it does it, on what is under that foot: the jumper's floor, a boulder, the gate's stone, or the land.
    fn body_heard(&mut self, f: &Flown, there: (Ground, Option<[f64; 3]>), drowned: bool) {
        use sim::person::body::{Cue, Part};
        // (What it did before one listened is not heard.)
        let (did, done) = f.walking.did(self.did.min(f.walking.did(0).1));
        self.did = done;
        if !f.walks || f.seated {
            return;
        }
        let aboard = f.walking.is_aboard();
        for (k, (d, raised)) in did.iter().enumerate() {
            // (No breath is heard under the sea.)
            if drowned && matches!(d.kind, Cue::Inhale | Cue::Exhale | Cue::Effort) {
                continue;
            }
            let at = f.walking.placed(d.at);
            let kind = match d.kind {
                Cue::Step if d.part == Some(Part::Ball) => Body::Ball,
                Cue::Step => Body::Step,
                Cue::Push => Body::Push,
                Cue::Scuff => Body::Scuff,
                Cue::Skid => Body::Skid,
                Cue::Jump => Body::Jump,
                Cue::Land => Body::Land,
                Cue::Cloth => Body::Cloth,
                Cue::Gear => Body::Gear,
                Cue::Inhale => Body::Inhale,
                Cue::Exhale => Body::Exhale,
                Cue::Effort => Body::Effort,
            };
            let pale = f.crossing.within;
            let on = if pale {
                Ground::Pale
            } else if aboard {
                Ground::Metal
            } else {
                stood_on(at, *raised, there)
            };
            // (On what one pressed before: firmer.)
            let again = !pale && !aboard && !raised && matches!(d.kind, Cue::Step | Cue::Push) && f.trodden(at);
            let (on, firm) = if again { trod_again(on) } else { (on, 1.0) };
            let (h, seed, force) = (&mut self.aloud.hearing, self.beats.wrapping_mul(16).wrapping_add(k as u32), firm * d.force as f32);
            events::body(h, kind, on, force, d.seconds.unwrap_or(0.0) as f32, Some(at), seed);
            if d.kind == Cue::Push && !aboard && !raised && !pale {
                events::brushed(h, sound::dsp::smooth(KNEES.0, KNEES.1, f.lay.grown()), force, Some(at), seed ^ 3);
            }
        }
    }
}
/// What is under a foot there: the land's own, or, on what stands on it (`raised`), a boulder, or the gate's stone by the gate.
fn stood_on(at: [f64; 3], raised: bool, (land, gate): (Ground, Option<[f64; 3]>)) -> Ground {
    if !raised {
        return land;
    }
    if gate.is_some_and(|g| (at[0] - g[0]).hypot(at[2] - g[2]) < BY_GATE) { Ground::Stone } else { Ground::Rock }
}
/// A step where one stepped before: what it is on by then, and how much of the step's force is heard: snow is packed, the rest gives less.
fn trod_again(on: Ground) -> (Ground, f32) {
    match on {
        Ground::Snow => (Ground::HardSnow, 0.8),
        Ground::Sand | Ground::DampSand | Ground::Mud | Ground::Dirt | Ground::Ash | Ground::Moss | Ground::Litter | Ground::WetLitter | Ground::Grass | Ground::Salt => (on, 0.75),
        _ => (on, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fresh snow stepped in before sounds packed; stone is stone.
    #[test]
    fn trodden_ground_sounds_firmer() {
        assert_eq!(trod_again(Ground::Snow), (Ground::HardSnow, 0.8));
        assert!(trod_again(Ground::Mud).1 < 1.0);
        assert_eq!(trod_again(Ground::Stone), (Ground::Stone, 1.0));
    }
    #[test]
    fn a_foot_is_heard_on_what_it_stands_on() {
        let on = |at, raised| stood_on(at, raised, (Ground::Grass, Some([0.0, 13.0, 0.0])));
        assert_eq!(on([30.0, 90.1, 5.0], false), Ground::Grass);
        assert_eq!(on([30.0, 11.0, 5.0], true), Ground::Rock);
        assert_eq!((on([3.0, 11.0, 2.0], true), on([3.0, 9.8, 2.0], false)), (Ground::Stone, Ground::Grass));
    }
}
