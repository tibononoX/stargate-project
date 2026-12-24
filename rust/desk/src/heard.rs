//! What is heard in a world flown over or walked on (docs/systems/what-is-heard.md): the sound crate's hearing fed from it each frame (where the ear
//! is and looks, the air, the land round it, the gate's machine, the jumper, one's steps), played by `aloud`.
use std::path::Path;
use std::sync::Arc;

use sim::felt::Mode;
use sound::clips::Clips;
use sound::events::{self, Body, GateLoops, GateNow, Jumper, JumperNow, Stands};
use sound::foley::Ground;
use sound::ride::Told;

use crate::aloud::{Aloud, recordings};
use crate::flown::Flown;
use crate::round::There;

/// Its engine stopped, the jumper's turbines are heard winding down so long, s.
const WINDS_DOWN: f64 = 2.2;
/// s: the ride's bands of light are told so far ahead, longer than a frame ever takes.
const TOLD_AHEAD: f64 = 10.0;
/// m walked between two steps.
const STRIDE: f64 = 0.75;

pub struct Heard {
    aloud: Aloud,
    gate: GateLoops,
    jumper: Jumper,
    /// How many times its mode had changed as it was last heard; how far up its engine is wound, 0 to 1, as last told at such a time, s.
    changes: u32,
    wound: (f64, f64),
    /// The gate's cues heard up to this time of the world's clock, ms.
    heard_to: f64,
    world: Option<u32>,
    /// The ride through the wormhole heard: how many of its bands of light were told.
    ride: Option<usize>,
    walked: f64,
    was: Option<[f64; 3]>,
    /// The sun over the horizon, degrees; whether it last went up.
    sun: f64,
    rises: bool,
    beats: u32,
}
impl Heard {
    /// Today's clips read, the default device opened; with none, nothing is played but all is worked out.
    pub fn open(rust: &Path) -> Heard {
        Heard::of(recordings(rust))
    }
    /// The clips given (a page fetches them), the default device opened.
    pub fn of(clips: Clips) -> Heard {
        let aloud = Aloud::of(Arc::new(clips), false).as_saved();
        Heard { aloud, gate: GateLoops::default(), jumper: Jumper::default(), changes: 0, wound: (0.0, f64::INFINITY), heard_to: f64::INFINITY, world: None, ride: None, walked: 0.0, was: None, sun: 0.0, rises: false, beats: 0 }
    }
    /// The player's sound settings, heard from the next beat.
    pub fn set(&mut self, s: &ui::settings::Sound) {
        self.aloud.set(s);
    }
    /// The player's choice of ears.
    pub fn headphones(&self) -> bool {
        self.aloud.headphones()
    }
    pub fn recorded(&self) -> &Arc<Clips> {
        self.aloud.recorded()
    }
    /// Silenced where it is while its world waits, or going on from there.
    pub fn silence(&mut self, on: bool) {
        self.aloud.hearing.silence(on);
    }

    /// A frame: `s` the program's own clock, s.
    pub fn beat(&mut self, f: &Flown, s: f64) {
        if self.aloud.keep(s) {
            (self.gate, self.jumper, self.ride) = (GateLoops::default(), Jumper::default(), None);
        }
        self.beats = self.beats.wrapping_add(1);
        let there = There::of(f);
        if self.world != Some(there.world.seed) {
            self.world = Some(there.world.seed);
            self.aloud.hearing.world(&there.world);
            (self.heard_to, self.was) = (f64::INFINITY, None);
            self.gate.stop(&mut self.aloud.hearing);
        }
        // (As life goes it moves some hundred-thousandth of a degree a frame, and none while the clock is held: which way it last went.)
        if there.sun != self.sun {
            (self.rises, self.sun) = (there.sun > self.sun, there.sun);
        }
        let moment = there.moment(self.rises, self.aloud.hearing.wind.speed);
        self.aloud.hearing.beat(s, &there.listener, &there.land, &there.land, &moment, &there.spot);
        let (ear, ground, underfoot) = (there.land.ear, there.ground, there.underfoot);
        self.gate_heard(f, f.when.played);
        self.ride_heard(f);
        self.ship_heard(f, s);
        self.steps(f, ear, ground, underfoot);
    }
    fn gate_heard(&mut self, f: &Flown, now: f64) {
        let Some(g) = &f.gated else { return };
        let Some(d) = &g.dialled else { return };
        let gate = [0.0, g.horizon.centre(), 0.0];
        let dhd = [forms::dhd::told::SPOT[0], g.dhd_high.unwrap_or(0.0) + 1.0, forms::dhd::told::SPOT[1]];
        let stands = Stands::upright(gate, dhd);
        if self.heard_to.is_infinite() {
            self.heard_to = now;
        }
        for c in d.machine.cues.iter().filter(|c| c.planet_id == d.here && c.at > self.heard_to && c.at <= now) {
            events::cue(&mut self.aloud.hearing, c.name, c.n, (c.at as u32).wrapping_mul(2_654_435_761), &stands);
        }
        self.heard_to = now;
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
    /// The ride through the wormhole: its moments told as they stand, its bands of light some seconds ahead.
    fn ride_heard(&mut self, f: &Flown) {
        let h = &mut self.aloud.hearing;
        let Some(t) = f.trip.ridden() else {
            if self.ride.take().is_some() {
                h.ride(Told::Over);
            }
            return;
        };
        let mut told = self.ride.unwrap_or_else(|| {
            h.ride(Told::Begins(t.seed(), events::through(h, t.seed())));
            0
        });
        let now = t.riding();
        h.ride(Told::Goes(now));
        for b in t.passes(told, f64::from(now.t) + TOLD_AHEAD) {
            h.ride(Told::Passes(b));
            told += 1;
        }
        self.ride = Some(told);
    }
    fn ship_heard(&mut self, f: &Flown, s: f64) {
        let Some(p) = &f.ship else { return };
        let b = p.flying.ship;
        // (Up as its power comes up, from where it still was; down by its own time.)
        let dt = (s - self.wound.1).clamp(0.0, 0.25);
        let up = if b.on { (self.wound.0 + dt / sim::ship::FLIGHT.power_up).min(1.0).max(b.drive) } else { (self.wound.0 - dt / WINDS_DOWN).max(0.0) };
        self.wound = (up, s);
        let feels = &p.feeling;
        // (Its strain as its power has come up.)
        let j = JumperNow { up: up as f32, aboard: f.seated, at: b.at, strain: (feels.strain * b.drive.clamp(0.0, 1.0)) as f32, press: feels.now.pressed as f32 };
        self.jumper.set(&mut self.aloud.hearing, &j, 77);
        if core::mem::replace(&mut self.changes, feels.changes) != feels.changes && b.on && f.seated {
            let hz = match feels.mode {
                Mode::Hover => 58.0,
                Mode::Flight => 73.0,
                Mode::Space => 49.0,
            };
            self.jumper.mode(&mut self.aloud.hearing, hz, feels.changes);
        }
    }
    /// One's own steps, a stride apart, while one walks on the ground.
    fn steps(&mut self, f: &Flown, ear: [f64; 3], ground: f64, underfoot: Ground) {
        let on_foot = f.walks && !f.seated && ear[1] - ground < sim::foot::TALL + 0.5;
        let Some(was) = self.was.replace(ear).filter(|_| on_foot) else { return };
        let d = ((ear[0] - was[0]).powi(2) + (ear[2] - was[2]).powi(2)).sqrt();
        if d > 5.0 {
            return;
        }
        self.walked += d;
        if self.walked >= STRIDE {
            self.walked -= STRIDE;
            let force = (0.35 + 0.1 * d * 60.0).min(0.9) as f32;
            events::body(&mut self.aloud.hearing, Body::Step, underfoot, force, 0.0, None, self.beats);
        }
    }
}
