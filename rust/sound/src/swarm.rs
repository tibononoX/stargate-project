//! A crowd of insects or of frogs afar, none told from another (docs/systems/the-animals-voices.md): a shimmer of all their pitches that never stops, a few of them heard
//! through it, each in its own time, the whole swelling and sinking by itself. In place of the plain chorus (`calls::Chorus`), whose few sang on a beat, all alike.
//! Those near are callers in their places (`nights`).
use crate::calls::{Call, ChorusKind, Pulse};
use crate::dsp::{Biquad, Kind, Noise, hann, smooth};
use crate::turbulence::{Eddies, torn};

/// So many are heard through it on one side.
const FEW: usize = 5;
/// Samples between two looks at how loud a tone is: a croak beats up to 150 times a second.
const STEP: usize = 32;
/// How a kind's crowd is.
#[derive(Clone, Copy, Debug)]
struct How {
    /// How narrow its shimmer's pitches are; how far its two bands lie from its call's pitch, as shares of it.
    q: f32,
    apart: [f32; 2],
    /// How much of it never stops; how much its few add; how far it swells.
    floor: f32,
    few: f32,
    swells: f32,
    /// How many times as long as an insects' each swell takes; how many more of the few leave a call out as it sinks.
    slow: f32,
    joins: f32,
    /// What brings it to its plain chorus's level (`tests/days.rs`).
    k: f32,
}
fn how(kind: ChorusKind, call: &Call) -> How {
    match kind {
        ChorusKind::Frogs => pond(call),
        // (Tones: its few ring clear, over a thin shimmer of theirs.)
        ChorusKind::Crickets => How { q: 26.0, apart: [0.985, 1.02], floor: 1.2, few: 0.95, swells: 0.3, slow: 1.0, joins: 0.0, k: 0.47 },
        // (Trees full of them, one tree joining as another tires.)
        ChorusKind::Cicadas => How { q: 7.0, apart: [0.95, 1.07], floor: 1.0, few: 0.0, swells: 0.7, slow: 1.0, joins: 0.0, k: 0.5 },
        ChorusKind::Grasshoppers => How { q: 2.2, apart: [0.9, 1.15], floor: 0.22, few: 1.0, swells: 0.35, slow: 1.0, joins: 0.0, k: 0.49 },
        _ => How { q: 3.5, apart: [0.93, 1.1], floor: 0.2, few: 1.0, swells: 0.3, slow: 1.0, joins: 0.0, k: 0.74 },
    }
}
/// The frogs of a water: one begins, the others join in till all of them call, then fewer and fewer, for as long as chance has it. By their call: a peep that
/// climbs, a croak, a long trill, a snore.
fn pond(call: &Call) -> How {
    let of = |q: f32, floor: f32, k: f32| How { q, apart: [0.94, 1.07], floor, few: 1.0, swells: 0.75, slow: 1.8, joins: 0.65, k };
    match call.pulse {
        Pulse::Tone => How { apart: [1.0, 1.12], ..of(9.0, 1.6, 0.64) },
        _ if call.hz > 1200.0 => of(12.0, 2.0, 0.7),
        _ if call.hz > 300.0 => of(5.0, 3.0, 0.51),
        _ => of(4.0, 4.0, 0.55),
    }
}
/// One of the few: how long since it began to call, how long till its next, s; how loud, its shade of the pitch, its tone, how loud it was as the last block ended.
#[derive(Clone, Copy, Debug, Default)]
struct One {
    t: f32,
    next: f32,
    loud: f32,
    shade: f32,
    tone: [f32; 2],
    was: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Swarm {
    /// How fast for its warmth.
    pub pace: f32,
    call: Call,
    how: How,
    tones: bool,
    /// How much of a second tone, twice as high, a throat has beside its first.
    throat: f32,
    /// How fast each beat of a throat rings away, 1/s; none: each pulse swells and sinks.
    rings: f32,
    few: [One; FEW],
    /// Its swell: from what it goes to what, 0 to 1, how long since it began to, how long it takes, s.
    swell: [f32; 4],
    was: f32,
    /// The air between, never still: they come nearer and go.
    air: Eddies,
    noise: Noise,
    bands: [Biquad; 2],
    /// How much higher than at its mildest they sing, as warm as it was when the bands were set.
    warm: f32,
}
impl Swarm {
    pub fn new(kind: ChorusKind, call: Call, seed: u32, rate: f32) -> Swarm {
        let (mut noise, how, frogs) = (Noise::new(seed), how(kind, &call), kind == ChorusKind::Frogs);
        noise.white();
        let few = std::array::from_fn(|_| {
            let next = call.period * (0.2 + noise.share());
            One { t: next * noise.share(), next, loud: 0.0, shade: if frogs { 0.88 + 0.24 * noise.share() } else { 0.96 + 0.08 * noise.share() }, tone: [1.0, 0.0], was: 0.0 }
        });
        let bands = how.apart.map(|a| Biquad::new(Kind::Band, (call.hz * a).min(0.4 * rate), how.q, rate));
        let air = Eddies::new(0.35, &mut noise);
        Swarm {
            pace: 1.0,
            call,
            how,
            tones: frogs || kind == ChorusKind::Crickets,
            throat: if frogs && call.pulse != Pulse::Tone { 0.5 } else { 0.0 },
            rings: if frogs && call.pulse != Pulse::Tone { std::f32::consts::PI * call.hz / call.q.max(1.0) } else { 0.0 },
            few,
            swell: [noise.share(), noise.share(), 0.0, how.slow * (2.0 + 6.0 * noise.share())],
            was: how.floor,
            air,
            noise,
            bands,
            warm: 1.0,
        }
    }
    /// How loud one's call is, s after it began.
    fn calls(&self, t: f32) -> f32 {
        let c = self.call;
        let rate = c.rate * self.pace.powf(0.8);
        if t < 0.0 {
            return 0.0;
        }
        let swells = |j: f32| 1.0 - c.swell + c.swell * (std::f32::consts::PI * j / c.pulses.max(1) as f32).sin();
        // (A frog's sac: struck by each beat, ringing on till the next, and after the last.)
        if self.rings > 0.0 {
            let j = (t * rate).floor().min(c.pulses as f32 - 1.0);
            let (into, left) = (t - j / rate, if j > 0.0 { (-self.rings / rate).exp() * swells(j - 1.0) } else { 0.0 });
            return left + (swells(j) * (-self.rings * into).exp() - left) * smooth(0.0, 0.2 / rate.max(100.0), into);
        }
        let (j, long) = ((t * rate).floor(), c.length.max(0.009));
        let into = t - j / rate;
        if j >= c.pulses as f32 || into > long {
            return 0.0;
        }
        hann(into / long) * swells(j)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let long = out.len() as f32;
        let step = long / rate;
        // (The warmer, the higher, as each of those near does.)
        let warm = self.pace.powf(0.15);
        if (warm - self.warm).abs() > 1e-3 {
            self.warm = warm;
            self.bands.iter_mut().zip(self.how.apart).for_each(|(b, a)| b.set(Kind::Band, (warm * self.call.hz * a).min(0.4 * rate), self.how.q, rate));
        }
        // (More of them, then fewer, each time for as long as chance has it: no beat.)
        self.swell[2] += step;
        if self.swell[2] >= self.swell[3] {
            // (A pond's goes from few to all of them and back; the insects' where it may.)
            let to = match (self.how.joins > 0.0, self.swell[1] > 0.5) {
                (true, true) => 0.35 * self.noise.share(),
                (true, false) => 0.65 + 0.35 * self.noise.share(),
                _ => self.noise.share(),
            };
            self.swell = [self.swell[1], to, 0.0, self.how.slow * (2.5 + 7.0 * self.noise.share())];
        }
        let [a, b, since, whole] = self.swell;
        let many = a + (b - a) * smooth(0.0, whole, since);
        let waves = torn(self.air.on(step, &mut self.noise), 0.17) * (1.0 + self.how.swells * (2.0 * many - 1.0));
        let mut now = [0.0; FEW];
        for (k, now) in now.iter_mut().enumerate() {
            let mut one = self.few[k];
            one.t += step;
            if one.t >= one.next {
                // (Each in its own time, never quite the same twice; now and then one leaves a call out.)
                let period = self.call.period / self.pace;
                (one.t, one.next, one.loud) = (
                    0.0,
                    period * (0.85 + 0.3 * self.noise.share()),
                    if self.noise.share() < 0.2 + self.how.joins * (1.0 - many) { 0.0 } else { 0.35 + 0.65 * self.noise.share() },
                );
            }
            if !self.tones {
                *now = one.loud * self.calls(one.t) * self.how.few;
            }
            self.few[k] = one;
        }
        let level = self.how.k;
        let floor = self.how.floor * waves + now.iter().sum::<f32>();
        let (from, slope) = (self.was, (floor - self.was) / long);
        self.was = floor;
        for (k, o) in out.iter_mut().enumerate() {
            let x = self.noise.white() * (from + slope * k as f32);
            // (A cricket's is a pure tone: one band through the other, no hiss beside it.)
            let first = self.bands[0].run(x);
            *o = if self.tones { self.bands[1].run(first) } else { first + self.bands[1].run(x) } * level;
        }
        // (Each of the tones: heard while it calls, and a little after.)
        let whole = self.call.pulses as f32 / (self.call.rate * self.pace.powf(0.8)) + self.call.length + 8.0 / self.rings.max(100.0) + step;
        for k in (0..FEW).filter(|_| self.tones) {
            let mut one = self.few[k];
            if one.was == 0.0 && (one.loud == 0.0 || one.t > whole) {
                continue;
            }
            // (A peep climbs as it goes.)
            let climbs = if self.call.to > 0.0 { 1.0 + (self.call.to / self.call.hz - 1.0) * (one.t / self.call.length).clamp(0.0, 1.0) } else { 1.0 };
            let (s, c) = (std::f32::consts::TAU * self.call.hz * climbs * warm * one.shade / rate).sin_cos();
            let ([mut x, mut y], mut t) = (one.tone, one.t - step);
            for part in out.chunks_mut(STEP) {
                t += part.len() as f32 / rate;
                let now = if one.t > whole { 0.0 } else { one.loud * self.calls(t) * self.how.few };
                let up = (now - one.was) / part.len() as f32;
                for (k, o) in part.iter_mut().enumerate() {
                    (x, y) = (x * c - y * s, x * s + y * c);
                    *o += (y + 2.0 * self.throat * x * y) * (one.was + up * k as f32) * level;
                }
                one.was = now;
            }
            let round = 1.5 - 0.5 * (x * x + y * y);
            one.tone = [x * round, y * round];
            self.few[k] = one;
        }
        true
    }
}
