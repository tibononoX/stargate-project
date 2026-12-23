//! What is heard in a world flown over or walked on (docs/systems/heard.md): the sound crate's hearing fed from it each frame (where the ear
//! is and looks, the air, the land round it, the gate's machine, the jumper, one's steps), its mixer on the default device, played there.
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rules::environment::Biome;
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{self, Body, GateLoops, GateNow, Jumper, JumperNow};
use sound::life::Moment;
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::score::{Hearing, Levels, Listener, World};

use crate::flown::Flown;
use crate::round::{Round, ground_of};

/// Orders the ring to the device holds.
const ORDERS: usize = 4096;
/// s before a lost device is looked for again.
const AGAIN: f64 = 2.0;
/// m walked between two steps.
const STRIDE: f64 = 0.75;

pub struct Heard {
    hearing: Hearing,
    clips: Arc<Clips>,
    out: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
    gate: GateLoops,
    jumper: Jumper,
    /// The gate's cues heard up to this time of the world's clock, ms.
    heard_to: f64,
    world: Option<u32>,
    tried: f64,
    walked: f64,
    was: Option<[f64; 3]>,
    /// The sun over the horizon, degrees; whether it last went up.
    sun: f64,
    rises: bool,
    beats: u32,
    /// The player's choice: through headphones, or the device's speakers.
    headphones: bool,
    /// The device's channels.
    ch: usize,
}
/// The ears a device of `ch` channels is heard by, as the player chose: headphones, or its own speakers (two channels: a stereo pair).
pub fn ears_for(ch: usize, headphones: bool) -> Ears {
    match (headphones, Ears::for_channels(ch)) {
        (true, _) => Ears::Headphones(HEADS[1]),
        (false, Ears::Headphones(_)) => Ears::Speakers(Layout::Stereo),
        (false, e) => e,
    }
}
/// The device's own way out: its channels and rate, the mixer moved into what it calls.
fn device(clips: &Arc<Clips>, lost: &Arc<AtomicBool>, headphones: bool) -> Option<(cpal::Stream, rtrb::Producer<Order>, Ears, usize)> {
    let host = cpal::default_host();
    let dev = host.default_output_device()?;
    let config = dev.default_output_config().ok()?;
    if config.sample_format() != cpal::SampleFormat::F32 {
        println!("sound: the device wants {:?} samples, not f32: none played", config.sample_format());
        return None;
    }
    let config = config.config();
    let ch = usize::from(config.channels);
    // (The player's setting: headphones, or the device's own speakers; `Heard::set` changes it.)
    let ears = ears_for(ch, headphones);
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(ORDERS);
    let mut mixer = Mixer::new(ears, config.sample_rate as f32, clips.clone());
    let made = mixer.channels();
    let mut block = vec![0.0f32; sound::BLOCK * made];
    let mut left = 0;
    let gone = lost.clone();
    let stream = dev
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                while let Ok(o) = rx.pop() {
                    mixer.order(o);
                }
                for frame in data.chunks_mut(ch) {
                    if left == 0 {
                        mixer.block(&mut block);
                        left = sound::BLOCK;
                    }
                    let at = (sound::BLOCK - left) * made;
                    for (c, o) in frame.iter_mut().enumerate() {
                        *o = if c < made { block[at + c] } else { 0.0 };
                    }
                    left -= 1;
                }
            },
            move |e| {
                println!("sound: {e}");
                gone.store(true, Ordering::Relaxed);
            },
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((stream, tx, ears, ch))
}
impl Heard {
    /// Today's clips read (`web/src/assets/sounds`), the default device opened; with none, nothing is played but all is worked out.
    pub fn open(rust: &Path) -> Heard {
        let (clips, wrong) = Clips::read(&rust.join("../web/src/assets/sounds"));
        for w in wrong {
            println!("sound: {w}");
        }
        Heard::of(clips)
    }
    /// The clips given (a page fetches them), the default device opened.
    pub fn of(clips: Clips) -> Heard {
        let clips = Arc::new(clips);
        let lost = Arc::new(AtomicBool::new(false));
        let (out, tx, ears, ch) = match device(&clips, &lost, true) {
            Some((s, tx, ears, ch)) => (Some(s), tx, ears, ch),
            None => (None, rtrb::RingBuffer::new(ORDERS).0, Ears::Speakers(Layout::Stereo), 2),
        };
        let hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        Heard { hearing, clips, out, lost, gate: GateLoops::default(), jumper: Jumper::default(), heard_to: f64::INFINITY, world: None, tried: 0.0, walked: 0.0, was: None, sun: 0.0, rises: false, beats: 0, headphones: true, ch }
    }
    /// A device lost (or none): the next looked for, every few seconds.
    fn keep_device(&mut self, s: f64) {
        if (self.out.is_some() && !self.lost.load(Ordering::Relaxed)) || s - self.tried < AGAIN {
            return;
        }
        self.tried = s;
        self.out = None;
        self.lost.store(false, Ordering::Relaxed);
        if let Some((stream, tx, ears, ch)) = device(&self.clips, &self.lost, self.headphones) {
            self.ch = ch;
            self.out = Some(stream);
            self.hearing.anew(tx, ears);
            (self.gate, self.jumper) = (GateLoops::default(), Jumper::default());
        }
    }
    /// The player's sound settings, heard from the next beat: the volumes, how wide loud and quiet stand apart, headphones or speakers. Ears
    /// of another count of channels than the mixer's need the device opened again (at once, by `keep_device`).
    pub fn set(&mut self, s: &ui::settings::Sound) {
        let headphones = s.headphones;
        self.hearing.levels = Levels { whole: s.whole, kinds: s.kinds };
        self.hearing.ear.range = match s.range {
            ui::settings::Range::Night => Range::Night,
            ui::settings::Range::Normal => Range::Normal,
            ui::settings::Range::Cinema => Range::Cinema,
        };
        if headphones != self.headphones {
            self.headphones = headphones;
            let ears = ears_for(self.ch, headphones);
            if ears.channels() == self.hearing.ears.channels() && self.out.is_some() {
                self.hearing.set_ears(ears);
            } else {
                self.tried = f64::NEG_INFINITY;
                self.lost.store(true, Ordering::Relaxed);
            }
        }
    }
    /// The player's choice of ears.
    pub fn headphones(&self) -> bool {
        self.headphones
    }

    /// A frame: `s` the program's own clock, s.
    pub fn beat(&mut self, f: &Flown, s: f64) {
        self.keep_device(s);
        self.beats = self.beats.wrapping_add(1);
        let place = f.over.place().clone();
        let facts = &place.mapped.facts;
        let env = &place.gate.env;
        if self.world != Some(facts.seed) {
            self.world = Some(facts.seed);
            self.hearing.world(&World { biome: env.biome, variant: env.variant, lives: facts.body.life, habitability: facts.body.habitability as f32, seed: facts.seed });
            (self.heard_to, self.was) = (f64::INFINITY, None);
            self.gate.stop(&mut self.hearing);
        }
        let (r, chart, under) = (f.over.radius(), f.over.under.chart, &f.over.under);
        let [ex, ez] = chart.flat(f.at.up, r);
        let ear = [ex, f.at.y, ez];
        let look = f.at.in_sky();
        let celsius = place.gate.place.warmth as f32;
        let land = Round { under, chart, r, ear, sea: under.sea(), biome: env.biome };
        let ground = land.high(0.0, 0.0);
        let air = land.air(f.over.light.sky.airless(), env.atmosphere.pressure, celsius);
        let l = Listener { at: ear, ahead: [look[0], look[1], -look[2]], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air };
        let spot = land.spot(ground, facts.seed);
        let sun = f.over.light.hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees();
        // (As life goes it moves some hundred-thousandth of a degree a frame, and none while the clock is held: which way it last went.)
        if sun != self.sun {
            (self.rises, self.sun) = (sun > self.sun, sun);
        }
        let rising = place.gate.place.locked.is_none().then_some(self.rises);
        let moment = Moment { sun: sun as f32, rising, season: None, celsius, wind: self.hearing.wind.speed };
        self.hearing.beat(s, &l, &land, &land, &moment, &spot);
        self.gate_heard(f, f.when.played);
        self.ship_heard(f);
        self.steps(f, ear, ground, env.biome);
    }
    fn gate_heard(&mut self, f: &Flown, now: f64) {
        let Some(g) = &f.gated else { return };
        let Some(d) = &g.dialled else { return };
        let gate = [0.0, g.horizon.centre(), 0.0];
        let dhd = [forms::dhd::told::SPOT[0], g.dhd_high.unwrap_or(0.0) + 1.0, forms::dhd::told::SPOT[1]];
        if self.heard_to.is_infinite() {
            self.heard_to = now;
        }
        for c in d.machine.cues.iter().filter(|c| c.planet_id == d.here && c.at > self.heard_to && c.at <= now) {
            events::cue(&mut self.hearing, c.name, c.n, (c.at as u32).wrapping_mul(2_654_435_761), gate, dhd);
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
        self.gate.set(&mut self.hearing, &GateNow { at: gate, wormhole, iris, alarm: None, ring });
    }
    fn ship_heard(&mut self, f: &Flown) {
        let Some(p) = &f.ship else { return };
        let b = p.flying.ship;
        let speed = (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt() as f32;
        let j = JumperNow { running: b.on, aboard: f.seated, at: b.at, throttle: b.drive.clamp(0.0, 1.0) as f32, speed };
        self.jumper.set(&mut self.hearing, &j, 77);
    }
    /// One's own steps, a stride apart, while one walks on the ground.
    fn steps(&mut self, f: &Flown, ear: [f64; 3], ground: f64, biome: Biome) {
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
            events::body(&mut self.hearing, Body::Step, ground_of(biome), force, 0.0, None, self.beats);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_ears_win_over_the_devices_count() {
        assert!(matches!(ears_for(2, true), Ears::Headphones(_)));
        assert_eq!(ears_for(2, false), Ears::Speakers(Layout::Stereo));
        assert_eq!(ears_for(6, false), Ears::Speakers(Layout::Five1));
        // (Headphones on a device of six: heard in its first two.)
        assert!(matches!(ears_for(6, true), Ears::Headphones(_)));
    }
}
