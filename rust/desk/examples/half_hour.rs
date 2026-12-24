//! How loud half an hour of play is (docs/systems/the-sound-mixer.md), with no window and faster than it plays: a walk in a wood at dawn, a plain, a flight in
//! the jumper, a desert, a shore, a jungle at night, and the four dialled gates between them, as the game tells its sound each of them, through one hearing
//! whose ear carries on from one to the next. In LUFS with the true peak, for the whole and for each part, in the three ranges.
//! `cargo run --profile live -p desk --example half_hour [-- <seconds of each part, at the most>] [speakers]`.
use std::path::Path;
use std::sync::Arc;

use base::glam::Vec3;
use desk::aloud::{HEAD, recordings};
use desk::dialling::{Dialling, HERE};
use desk::round::{air_of, ground_of, met, spot_over};
use rules::environment::Biome;
use rules::gate::{GateEvent, Outcome};
use rules::system::Life;
use sound::RATE;
use sound::beds::{BARE, Land, Of, Patch, Water};
use sound::clips::Clips;
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS, Layout};
use sound::events::{self, Body, GateLoops, GateNow, Jumper, JumperNow};
use sound::life::Moment;
use sound::loudness::Range;
use sound::meter::{Loud, Meter};
use sound::own::Own;
use sound::place::{Around, Met};
use sound::render::Between;
use sound::score::{Hearing, Listener, World};

const EAR: f64 = 1.7;
/// m between two steps walking (`heard.rs`), and m/s at a run, which is how one goes unless one slows down (`sim::foot`).
const STRIDE: f64 = 0.75;
const RUN: f64 = 3.8;
/// The gate's middle and its DHD (`forms::dhd::told::SPOT`), m; where one stands at the DHD.
const GATE: [f64; 3] = [0.0, 2.9, 0.0];
const DHD: [f64; 3] = [-4.1, 1.0, 4.6];
const AT_DHD: [f64; 2] = [-4.1, 5.5];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    /// About the land: away from its gate, or its sea, and back, by turns walking and standing still.
    Walks,
    /// The DHD's keys, its dome, the kawoosh, some steps, through; the wormhole behind one there, till it shuts.
    Dials,
    /// Aboard, the ramp shut: up, across the land at speed, down.
    Flies,
}
struct Part {
    name: &'static str,
    does: Does,
    seconds: f32,
    biome: Biome,
    celsius: f32,
    /// The sun's height, degrees, at its beginning and its end.
    sun: (f64, f64),
    /// m to the sea, west to east; none: far inland.
    sea: Option<f32>,
}
const fn part(name: &'static str, does: Does, seconds: f32, biome: Biome, celsius: f32, sun: (f64, f64), sea: Option<f32>) -> Part {
    Part { name, does, seconds, biome, celsius, sun, sea }
}
const PARTS: [Part; 10] = [
    part("a wood at dawn", Does::Walks, 240.0, Biome::Forest, 14.0, (-2.0, 8.0), None),
    part("its gate dialled, through", Does::Dials, 60.0, Biome::Forest, 14.0, (8.0, 9.0), None),
    part("a plain in the morning", Does::Walks, 240.0, Biome::Plains, 18.0, (25.0, 28.0), None),
    part("a flight over it", Does::Flies, 360.0, Biome::Plains, 18.0, (28.0, 32.0), None),
    part("its gate dialled, through", Does::Dials, 60.0, Biome::Plains, 18.0, (32.0, 33.0), None),
    part("a desert at noon", Does::Walks, 240.0, Biome::Desert, 33.0, (62.0, 62.0), None),
    part("its gate dialled, through", Does::Dials, 60.0, Biome::Desert, 33.0, (62.0, 61.0), None),
    part("a shore in the afternoon", Does::Walks, 240.0, Biome::Beach, 22.0, (30.0, 26.0), Some(140.0)),
    part("its gate dialled, through", Does::Dials, 60.0, Biome::Beach, 22.0, (26.0, 25.0), Some(140.0)),
    part("a jungle at night", Does::Walks, 240.0, Biome::Jungle, 25.0, (-30.0, -34.0), None),
];
const SEED: u32 = 3000;

/// Flat land of one cover, a biome's, its sea so far east.
struct Flat {
    biome: Biome,
    sea: Option<f32>,
    high: f64,
}
impl Land for Flat {
    fn at(&self, east: f32, north: f32) -> Patch {
        if self.sea.is_some_and(|s| east > s) {
            return Patch { water: Water::Sea, of: Of::Cover(COVERS.iter().position(|c| c.name == "beach").unwrap_or(0) as u8), ..BARE };
        }
        let (name, water) = match self.biome {
            Biome::Forest => ("woods", false),
            Biome::Desert => ("sand sea", false),
            Biome::Beach => ("beach", false),
            // (A pond in the jungle, some 30 m off.)
            Biome::Jungle => ("jungle", (north - 40.0).hypot(east) < 9.0),
            _ => ("meadows", false),
        };
        let k = COVERS.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("no cover {name}"));
        let (c, of) = (&COVERS[k], Of::Cover(k as u8));
        if water {
            return Patch { water: Water::Lake, of, ..BARE };
        }
        Patch { trees: c.trees, grass: c.grass, of, ..BARE }
    }
}
impl Around for Flat {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        met((from, dir, far), self.high, None, |_, _| 0.0)
    }
}
/// One's own place and what one does, a tenth of a second at a time.
struct Player {
    at: [f64; 2],
    high: f64,
    /// Which way one looks, radians from north by east.
    turned: f64,
    walked: f64,
    steps: u32,
    gate: GateLoops,
    jumper: Jumper,
    dialling: Dialling,
    heard_to: f64,
    through: bool,
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
impl Player {
    fn new() -> Player {
        let dialling = Dialling::new(SEED);
        Player { at: AT_DHD, high: EAR, turned: 0.0, walked: 0.0, steps: 0, gate: GateLoops::default(), jumper: Jumper::default(), dialling, heard_to: 0.0, through: false }
    }
    fn goes(&mut self, h: &mut Hearing, biome: Biome, to: [f64; 2]) {
        let d = (to[0] - self.at[0]).hypot(to[1] - self.at[1]);
        self.at = to;
        self.walked += d;
        while self.walked >= STRIDE {
            self.walked -= STRIDE;
            self.steps += 1;
            events::body(h, Body::Step, ground_of(biome), (0.35 + d).min(0.9) as f32, 0.0, None, self.steps);
        }
    }
    /// A quarter of a part standing still, twice; the rest at a run, out and back.
    fn walks(&mut self, h: &mut Hearing, p: &Part, t: f64) {
        let turn = (t % 60.0 < 40.0).then_some(if ((t / 60.0) as u32).is_multiple_of(2) { 1.0 } else { -1.0 });
        self.turned += 0.03 * (t * 0.35).sin();
        if let Some(way) = turn {
            let d = RUN * 0.1 * way;
            self.goes(h, p.biome, [self.at[0] + d * 0.8, self.at[1] + d * 0.6]);
        }
    }
    fn dials(&mut self, h: &mut Hearing, p: &Part, (t, now): (f64, f64)) {
        if t < 0.05 {
            (self.at, self.turned, self.through) = (AT_DHD, 0.4, false);
            self.dialling = Dialling::new(SEED);
            self.heard_to = now;
            // (A key each second and a half, as a hand finds them.)
            self.dialling.dial(HERE, 2, now + 2000.0, 1500.0);
        }
        self.dialling.tick(now);
        if t > 22.0 && t < 25.0 {
            self.goes(h, p.biome, [self.at[0] + 0.13, self.at[1] - 0.15]);
        }
        if t > 27.0 && !self.through {
            let went = self.dialling.act(&GateEvent::EnterWormhole { planet_id: HERE, behind: false, vortex: false }, now);
            assert!(matches!(went, Outcome::Travel { .. }), "{went:?}: the gate is not open");
            self.through = true;
        }
        if (40.0..40.05).contains(&t) {
            self.dialling.act(&GateEvent::PressActivate { planet_id: HERE, can_close_inbound: true }, now);
        }
        // (One's own gate alone, as the game hears it.)
        let from = self.heard_to;
        for c in self.dialling.cues.iter().filter(|c| c.planet_id == HERE && c.at > from && c.at <= now) {
            events::cue(h, c.name, c.n, (c.at as u32).wrapping_mul(2_654_435_761), &events::Stands::upright(GATE, DHD));
        }
        self.heard_to = now;
        let open = self.dialling.gate(HERE).is_some_and(|g| g.phase == rules::gate::GatePhase::Open);
        self.gate.set(h, &GateNow { at: GATE, wormhole: open, iris: false, alarm: None, ring: None });
    }
    fn flies(&mut self, h: &mut Hearing, p: &Part, t: f64) {
        let all = f64::from(p.seconds);
        let up = smooth(10.0, 60.0, t) * (1.0 - smooth(all - 60.0, all - 15.0, t));
        self.high = EAR + 800.0 * up;
        let speed = 150.0 * smooth(20.0, 80.0, t) * (1.0 - smooth(all - 80.0, all - 20.0, t));
        self.at[0] += speed * 0.1;
        self.turned = std::f64::consts::FRAC_PI_2;
        let running = t > 3.0 && t < all - 3.0;
        self.jumper.set(h, &JumperNow { up: if running { 1.0 } else { 0.0 }, aboard: true, at: [self.at[0], self.high, self.at[1]], strain: (0.15 + 0.6 * up) as f32, press: (speed / 510.0).powi(2).min(1.0) as f32 }, 77);
    }
}
/// The half hour in one range: the meter, where each part ends in it, the samples the guard held.
fn heard(ears: Ears, range: Range, clips: &Arc<Clips>, most: f32) -> (Meter, Vec<usize>, u64) {
    let mut b = Between::new(ears, range, clips.clone(), RATE);
    b.hearing.heard_by(&Own::game());
    let mut meter = Meter::new(ears, RATE);
    let (mut p, mut ends, mut clock) = (Player::new(), Vec::new(), 0.0f64);
    let mut world = None;
    for (k, part) in PARTS.iter().enumerate() {
        let seconds = part.seconds.min(most);
        let seed = SEED + k as u32;
        if world != Some(part.biome) {
            world = Some(part.biome);
            b.hearing.world(&World { biome: part.biome, variant: None, lives: Life::Complex, habitability: 0.8, seed });
            p.at = AT_DHD;
        }
        // (Ten seconds at a time: a half hour of samples is a lot of memory.)
        let pieces = (seconds / 10.0).ceil() as usize;
        for piece in 0..pieces {
            let from = piece as f64 * 10.0;
            let pcm = b.render(10.0, |h, t| {
                let (t, now) = (from + t, clock + t);
                let sun = part.sun.0 + (part.sun.1 - part.sun.0) * t / f64::from(part.seconds);
                match part.does {
                    Does::Walks => p.walks(h, part, t),
                    Does::Dials => p.dials(h, part, (t, now * 1000.0)),
                    Does::Flies => p.flies(h, part, t),
                }
                let (up, at) = ([0.0, 1.0, 0.0], [p.at[0], p.high, p.at[1]]);
                let ahead = [p.turned.sin(), 0.0, -p.turned.cos()];
                let l = Listener { at, ahead, top: up, up, air: air_of(false, 1.0, part.celsius, false) };
                let land = Flat { biome: part.biome, sea: part.sea.map(|s| s - p.at[0] as f32), high: p.high };
                let moment = Moment { sun: sun as f32, rising: Some(part.sun.1 > part.sun.0), season: None, celsius: part.celsius, wind: h.wind.speed };
                h.beat(now, &l, &land, &land, &moment, &spot_over(part.biome, p.high as f32, seed));
            });
            clock += 10.0;
            meter.hear(&pcm);
        }
        ends.push(meter.steps());
    }
    let held = b.mixer.held;
    (meter, ends, held)
}

fn main() {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let most = said.iter().find_map(|a| a.parse().ok()).unwrap_or(f32::MAX);
    let ears = if said.iter().any(|a| a == "speakers") { Ears::Speakers(Layout::Stereo) } else { Ears::Headphones(HEADS[HEAD]) };
    let clips = Arc::new(recordings(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")));
    let ranges = [Range::Night, Range::Normal, Range::Cinema];
    // (A thread a range: three cores for a minute or two.)
    let all: Vec<(Meter, Vec<usize>, u64)> =
        std::thread::scope(|s| ranges.map(|r| s.spawn({ let clips = &clips; move || heard(ears, r, clips, most) })).into_iter().map(|t| t.join().unwrap_or_else(|_| panic!("a range failed"))).collect());
    let line = |l: &Loud| format!("{:>7.1}{:>7.1}{:>8.1}{:>8.1}{:>7.1}", l.whole, l.range, l.moment, l.short, l.peak);
    for (range, (m, ends, held)) in ranges.iter().zip(&all) {
        println!("\n{range:?}, {:.1} minutes: LUFS, LU, loudest 0.4 s, loudest 3 s, dBTP; {held} samples held by the guard", m.steps() as f32 / 600.0);
        println!("{:<30}{}", "all of it", line(&m.all()));
        for (k, p) in PARTS.iter().enumerate() {
            println!("{:<30}{}", p.name, line(&m.over(if k == 0 { 0 } else { ends[k - 1] }, ends[k])));
        }
    }
}
