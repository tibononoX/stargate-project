//! An alien wood's own afar (docs/systems/the-animals-voices.md): fungus clickers, frond tickers, the lantern wood's glass. In place of the plain chorus, whose few each
//! kept a beat of their own: here one begins its kind's phrase and its neighbours take it up, so that it runs through the wood, dies, and is begun again elsewhere;
//! farther off, single strokes. All of it struck things that ring: no noise, no hum.
use crate::calls::{Call, ChorusKind};
use crate::dsp::Noise;

/// So many near enough to be told apart on one side; so many strokes ring at once.
const THROATS: usize = 7;
const RINGING: usize = 16;
/// The most strokes a phrase has.
const LONGEST: usize = 40;

/// What a kind's stroke is, and how its phrases go round.
#[derive(Clone, Copy, Debug)]
struct How {
    /// How long its own tone rings, s; a second tone: how many times as high, how strong beside the first, how long it rings.
    rings: f32,
    second: [f32; 3],
    /// How soon its strokes are at their loudest, s: a click, or a bowl touched.
    soft: f32,
    /// How often a phrase is taken up by another; how soon after it began, as shares of it.
    taken: f32,
    after: [f32; 2],
    /// Silence after one that nobody took up, s; the far ones' strokes a second.
    rests: [f32; 2],
    far: f32,
    /// What brings it to its plain chorus's level (`tests/days.rs`).
    k: f32,
}
fn how(kind: ChorusKind, call: &Call) -> How {
    let tone = call.q / (std::f32::consts::PI * call.hz);
    match kind {
        // (A hard click on a hollow stem: the stem's own note under it.)
        ChorusKind::Clicks => How { rings: tone.max(0.002), second: [0.37, 0.55, 0.011], soft: 0.0002, taken: 0.8, after: [0.7, 1.15], rests: [0.4, 2.2], far: 5.0, k: 1.884 },
        // (Dry leaf ribs; one roll starts the next before it is done: a wave over the wood.)
        ChorusKind::Ticks => How { rings: 0.0016, second: [0.52, 0.6, 0.005], soft: 0.0002, taken: 0.85, after: [0.2, 0.5], rests: [0.8, 3.5], far: 7.0, k: 0.692 },
        // (Struck glass: its second tone is a bar's, not an octave.)
        _ => How { rings: 0.2, second: [2.756, 0.16, 0.06], soft: 0.004, taken: 0.72, after: [0.6, 1.3], rests: [0.6, 3.0], far: 1.6, k: 3.981 },
    }
}
/// A stroke that rings: its two tones, how each turns a sample, how loud and how fast each dies, and what is still missing of its beginning.
#[derive(Clone, Copy, Debug, Default)]
struct Stroke {
    tone: [[f32; 2]; 2],
    turns: [[f32; 2]; 2],
    loud: [f32; 2],
    dies: [f32; 2],
    rises: [f32; 2],
}
/// One of the wood's: its shade of the pitch, how far it is heard from (1 near), the phrase it is in: how far along, s, the next stroke, its strokes' pitch, how loud.
#[derive(Clone, Copy, Debug, Default)]
struct Throat {
    shade: f32,
    near: f32,
    t: f32,
    next: usize,
    higher: f32,
    loud: f32,
    sings: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Strange {
    /// How fast for its warmth.
    pub pace: f32,
    call: Call,
    how: How,
    /// Its kind's phrase: when each stroke comes, s, how high and how loud it is; how many; how long it all is.
    phrase: [[f32; 3]; LONGEST],
    strokes: usize,
    long: f32,
    throats: [Throat; THROATS],
    /// Till another begins, s; how high it will, against the last.
    waits: f32,
    higher: f32,
    till_far: f32,
    ringing: [Stroke; RINGING],
    noise: Noise,
}
impl Strange {
    /// Whether a kind's crowd is one of these.
    pub fn is(kind: ChorusKind) -> bool {
        matches!(kind, ChorusKind::Clicks | ChorusKind::Ticks | ChorusKind::Glass)
    }
    pub fn new(kind: ChorusKind, call: Call, seed: u32) -> Strange {
        let (mut noise, how) = (Noise::new(seed), how(kind, &call));
        noise.white();
        let throats = std::array::from_fn(|_| Throat { shade: 0.93 + 0.14 * noise.share(), near: 0.25 + 0.75 * noise.share().powi(2), ..Throat::default() });
        let (phrase, strokes, long) = phrase_of(kind, &call);
        let waits = 0.8 * noise.share();
        Strange { pace: 1.0, call, how, phrase, strokes, long, throats, waits, higher: 1.0, till_far: 0.0, ringing: [Stroke::default(); RINGING], noise }
    }
    /// One stroke, in the place of the faintest that still rings.
    fn strike(&mut self, hz: f32, loud: f32, rate: f32) {
        let h = self.how;
        let of = |s: &Stroke| s.loud[0].max(s.loud[1]);
        let Some(at) = self.ringing.iter_mut().min_by(|a, b| of(a).total_cmp(&of(b))) else { return };
        let turns = |hz: f32| {
            let (s, c) = (std::f32::consts::TAU * hz.min(0.42 * rate) / rate).sin_cos();
            [c, s]
        };
        // (As much of it whatever its length: a short stroke is a louder one.)
        let loud = loud * h.k * (0.01 / h.rings.max(h.second[2])).sqrt();
        *at = Stroke {
            tone: [[1.0, 0.0]; 2],
            turns: [turns(hz), turns(hz * h.second[0])],
            loud: [loud, loud * h.second[1]],
            dies: [(-1.0 / (h.rings * rate)).exp(), (-1.0 / (h.second[2] * rate)).exp()],
            rises: [1.0, (-1.0 / (h.soft * rate)).exp()],
        };
    }
    /// One takes up the phrase: whoever is silent, any of them.
    fn begins(&mut self, higher: f32) {
        let from = (self.noise.share() * THROATS as f32) as usize;
        let loud = 0.7 + 0.3 * self.noise.share();
        if let Some(k) = (0..THROATS).map(|k| (from + k) % THROATS).find(|k| !self.throats[*k].sings) {
            self.throats[k] = Throat { t: 0.0, next: 0, higher, loud, sings: true, ..self.throats[k] };
        }
        let [a, b] = self.how.after;
        if self.noise.share() < self.how.taken {
            self.waits = self.long * (a + (b - a) * self.noise.share());
            // (Glass answers a step up or down its own chord; the others at their own pitch.)
            let step = if self.how.soft > 0.001 { [1.0, self.call.alternate, 1.0 / self.call.alternate][(self.noise.share() * 2.99) as usize] } else { 1.0 };
            self.higher = if (0.7..1.5).contains(&(higher * step)) { higher * step } else { 1.0 };
        } else {
            let [a, b] = self.how.rests;
            self.waits = self.long + a + (b - a) * self.noise.share();
            self.higher = 1.0;
        }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let step = out.len() as f32 / rate;
        let quick = step * self.pace.powf(0.8);
        let hz = self.call.hz * self.pace.powf(0.15);
        self.waits -= quick;
        if self.waits <= 0.0 {
            self.begins(self.higher);
        }
        for k in 0..THROATS {
            let mut one = self.throats[k];
            if !one.sings {
                continue;
            }
            one.t += quick;
            while one.next < self.strokes && self.phrase[one.next][0] <= one.t {
                let [_, high, loud] = self.phrase[one.next];
                let (a, b) = (self.noise.white(), self.noise.share());
                self.strike(hz * one.shade * one.higher * high * (1.0 + 0.006 * a), one.near * one.loud * loud * (0.8 + 0.2 * b), rate);
                one.next += 1;
            }
            one.sings = one.next < self.strokes;
            self.throats[k] = one;
        }
        self.till_far -= quick;
        if self.till_far <= 0.0 {
            // (By chance alone: no beat in it.)
            self.till_far = -self.noise.share().max(1e-3).ln() / self.how.far;
            let (a, b, c) = (self.noise.share(), self.noise.share(), self.noise.share());
            let high = if b < 0.5 { 1.0 } else { self.call.alternate };
            self.strike(hz * (0.9 + 0.2 * a) * high, 0.05 + 0.1 * c, rate);
        }
        out.fill(0.0);
        for s in self.ringing.iter_mut().filter(|s| s.loud[0].max(s.loud[1]) > 1e-5) {
            for o in out.iter_mut() {
                for k in 0..2 {
                    let ([x, y], [c, d]) = (s.tone[k], s.turns[k]);
                    s.tone[k] = [x * c - y * d, x * d + y * c];
                    s.loud[k] *= s.dies[k];
                    *o += s.tone[k][1] * s.loud[k] * (1.0 - s.rises[0]);
                }
                s.rises[0] *= s.rises[1];
            }
        }
        true
    }
}
/// A kind's phrase, the same for all of it on a world: drawn from its call, which the world gave it.
fn phrase_of(kind: ChorusKind, call: &Call) -> ([[f32; 3]; LONGEST], usize, f32) {
    let mut own = Noise::new(call.hz.to_bits() ^ call.rate.to_bits().rotate_left(9));
    own.white();
    let (n, mut t, mut phrase) = ((call.pulses as usize).clamp(1, LONGEST), 0.0, [[0.0; 3]; LONGEST]);
    // (Where it holds its breath; which way it runs: quicker and quicker, or slower.)
    let (holds, runs) = (1 + (own.share() * (n as f32 - 1.0)) as usize, 0.5 * (own.share() - 0.4));
    let chord = [1.0, call.alternate, call.alternate * call.alternate / 1.5, 2.0 / call.alternate];
    for (k, p) in phrase.iter_mut().take(n).enumerate() {
        let along = k as f32 / n as f32;
        let (high, loud, gap) = match kind {
            ChorusKind::Clicks => {
                let high = own.share() < 0.4;
                (if high { call.alternate } else { 1.0 }, if high { 0.7 } else { 1.0 }, if k + 1 == holds { 2.6 } else { 1.0 - runs * (along - 0.5) })
            }
            // (A roll that gathers, runs and slackens.)
            ChorusKind::Ticks => {
                let hump = (std::f32::consts::PI * (along + 0.5 / n as f32)).sin();
                (0.92 + 0.16 * hump, 0.15 + 0.85 * hump, 1.5 - 0.9 * hump)
            }
            _ => {
                let of = if k == 0 { 0 } else { (own.share() * 3.99) as usize };
                (chord[of], 1.0 - 0.5 * along, if k + 1 == holds { 3.0 } else { 1.3 })
            }
        };
        *p = [t, high, loud];
        t += gap / call.rate;
    }
    (phrase, n, t)
}
