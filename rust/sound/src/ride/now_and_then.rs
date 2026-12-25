//! What comes now and then in the ride, never twice alike: the body's swoops, the clouds' whooshes and their glass between the bands, the glints, the far voices; the
//! film's zip as the tunnel has one, the stars' metallic swell. Sweeps of noise and tones, each its own, set as its time comes.
use super::parts::{LEAD, LINES, PARTS};
use super::{DB, Ride, STRAIGHT, way};
use crate::BLOCK;
use crate::dsp::{Swept, even, gain, smooth, turn};
use crate::ears::{Round, encode};

/// Where the clouds between the bands ring, Hz, the first five the most.
const GLASS: [f32; 10] = [5920.0, 6470.0, 6680.0, 7250.0, 7900.0, 10_200.0, 10_700.0, 11_300.0, 13_100.0, 14_400.0];

/// A far voice's loudness, of its own, for all of them to be at 0.045 at their loudest.
const VOICES: f32 = 0.05;
/// A band of noise that sweeps by: from, to (Hz) in `up` s, then to another in `down`; there in `rises` s, gone from `falls` s on; from one side of one to
/// another (degrees); how loud (RMS); with its highs, or none.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sweep {
    t: f32,
    hz: [f32; 3],
    up: f32,
    down: f32,
    rises: f32,
    falls: f32,
    q: f32,
    from: [f32; 2],
    loud: f32,
    sharp: bool,
    f: [Swept; 2],
    was: f32,
}
/// A tone: from `t` s (under 0: to come) for `lasts`; its pitch, from how many times it and how soon there; swelling to its loudest at `most` of its time; its
/// waver (times a second, how deep), its flutter; its octave; where from; which part of it (its loudness told by that).
#[derive(Clone, Copy, Debug)]
pub(super) struct Tone {
    of: Of,
    t: f32,
    lasts: f32,
    hz: f32,
    from: f32,
    there: f32,
    most: f32,
    waver: [f32; 2],
    flutter: [f32; 2],
    octave: f32,
    loud: f32,
    ways: Round,
    phase: [f32; 3],
    wander: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Of {
    Entry,
    Stars,
    Glints,
    Voices,
}
impl Ride {
    /// What comes now and then, set as its time comes.
    pub(super) fn come(&mut self, dt: f32) {
        let [_, walls, _, clouds, _, voices] = self.levels;
        let soon = self.now.white.is_some_and(|w| self.t > w - 0.3);
        for k in 0..self.next.len() {
            self.next[k] -= dt;
            if self.next[k] > 0.0 {
                continue;
            }
            let mut r = || self.noise.share();
            self.next[k] = match k {
                0 => 0.8 + 0.45 * r(),
                1 => 0.5 + 0.7 * r(),
                2 => 0.6 + 0.6 * r(),
                3 => 0.6 + 1.1 * r(),
                4 => 7.0 + 5.0 * r(),
                5 => 4.0 + 5.0 * r(),
                6 => 0.7 + 0.8 * r(),
                _ => 0.5 + 0.8 * r(),
            };
            if soon {
                continue;
            }
            match k {
                0 if walls > 0.05 => self.swoop(),
                1 if clouds > 0.05 => self.cloud(),
                2 if clouds > 0.05 => self.glass(),
                3 if voices > 0.0 => self.voice(),
                4 if voices > 0.0 => self.moan(),
                5 if voices > 0.0 => self.whistle(),
                6 if walls > 0.05 => self.glint(),
                7 if walls > 0.05 => self.quick(),
                _ => {}
            }
        }
        if let Some(at) = self.now.stars.filter(|at| self.t > at - LEAD && self.starred != Some(*at)) {
            self.starred = Some(at);
            self.stars(at);
        }
    }
    fn sweep(&mut self, s: Sweep) {
        if let Some(place) = self.sweeps.iter_mut().find(|s| s.is_none()) {
            *place = Some(s);
        }
    }
    fn tone(&mut self, t: Tone) {
        if let Some(place) = self.tones.iter_mut().find(|t| t.is_none()) {
            *place = Some(t);
        }
    }
    /// The body's swoop: its middle climbing from 1.4 to 2.3 kHz and back, about one a second.
    fn swoop(&mut self) {
        let mut r = || self.noise.share();
        let (own, at) = (0.9 + 0.2 * r(), 360.0 * r());
        let s = Sweep {
            t: 0.0,
            hz: [1400.0, 2300.0, 1400.0].map(|f| f * own),
            up: 0.42,
            down: 0.53,
            rises: 0.3,
            falls: 0.43,
            q: 1.6,
            from: [at, at + 50.0 * (r() - 0.5)],
            loud: 0.022 * (0.6 + 0.4 * r()) * gain(DB.body),
            sharp: false,
            f: Default::default(),
            was: 0.0,
        };
        self.sweep(s);
    }
    /// The clouds between the bands: a big whoosh, from about 1 kHz up to 4 to 9 and back, some sharp, by to one side or over.
    fn cloud(&mut self) {
        let mut r = || self.noise.share();
        let sharp = r() < 0.2;
        let (lo, hi) = (900.0 + 600.0 * r(), if sharp { 9000.0 + 4000.0 * r() } else { 4000.0 + 5000.0 * r() });
        let (up, down) = (0.18 + 0.15 * r(), 0.25 + 0.25 * r());
        let from = 140.0 * (r() - 0.5);
        let s = Sweep {
            t: 0.0,
            hz: [lo, hi, 1.3 * lo],
            up,
            down,
            rises: 0.8 * up,
            falls: up + 0.04,
            q: 1.3 + 1.2 * r(),
            from: [from, from + 160.0 * (r() - 0.5)],
            loud: 0.06 * (0.55 + 0.45 * r()) * gain(DB.clouds),
            sharp,
            f: Default::default(),
            was: 0.0,
        };
        self.sweep(s);
    }
    /// Their glassy ringing: narrow bands that slide into place and hold, two or three at a time.
    fn glass(&mut self) {
        for _ in 0..2 + usize::from(self.noise.share() < 0.4) {
            let mut r = || self.noise.share();
            let f = GLASS[if r() < 0.82 { (5.0 * r()) as usize } else { 5 + (5.0 * r()) as usize }.min(9)] * (0.994 + 0.012 * r());
            let (slide, hold, at) = (0.2 + 0.1 * r(), 0.35 + 0.65 * r(), 180.0 * (r() - 0.5));
            let off = if r() < 0.5 { -1.0 } else { 1.0 } * (0.02 + 0.02 * r());
            let s = Sweep {
                t: -0.15 * r(),
                hz: [f * (1.0 + off), f, f],
                up: slide,
                down: hold + 0.3,
                rises: 0.7 * slide,
                falls: slide + hold,
                q: 12.0,
                from: [at, at],
                loud: 0.018 * if f < 9000.0 { 1.0 } else { 0.55 } * (0.5 + 0.5 * r()) * gain(DB.clouds),
                sharp: false,
                f: Default::default(),
                was: 0.0,
            };
            self.sweep(s);
        }
    }
    /// A place well to a side, by turns; now and then ahead.
    fn aside(&mut self) -> f32 {
        if self.noise.share() < 0.2 {
            return 30.0 * (self.noise.share() - 0.5);
        }
        self.side = -self.side;
        self.side * (35.0 + 95.0 * self.noise.share())
    }
    fn sings(&mut self, hz: f32, lasts: f32, from: f32, [waver, deep, octave]: [f32; 3], at: f32, loud: f32) {
        let phase = [self.noise.share(), self.noise.share(), self.noise.share()];
        let loud = loud * VOICES * gain(DB.voices);
        self.tone(Tone {
            of: Of::Voices,
            t: 0.0,
            lasts,
            hz,
            from,
            there: 0.6 * lasts,
            most: 0.4,
            waver: [waver, deep],
            flutter: [0.0; 2],
            octave,
            loud,
            ways: encode(way(at), 0.1),
            phase,
            wander: 0.0,
        });
    }
    /// A far voice: a tone from 450 Hz to 1.6 kHz, a few higher, wavering, half of them with their octave, some gliding up into their pitch.
    fn voice(&mut self) {
        let at = self.aside();
        let mut r = || self.noise.share();
        let hz = if r() < 0.18 { 1600.0 * 1.5f32.powf(r()) } else { 450.0 * 3.55f32.powf(r().powf(1.3)) };
        let (lasts, deep) = (0.8 + 1.4 * r(), if r() < 0.25 { 0.002 } else { 0.006 + 0.012 * r() });
        let (waver, octave) = (5.5 + 2.5 * r(), if r() < 0.5 { 0.3 + 0.3 * r() } else { 0.0 });
        let (from, loud) = (if r() < 0.4 { 0.99 - 0.02 * r() } else { 1.0 }, 0.6 + 0.4 * r());
        self.sings(hz, lasts, from, [waver, deep, octave], at, loud);
    }
    /// The moan: two tones a whole tone apart, warbling against each other.
    fn moan(&mut self) {
        let at = self.aside();
        let (hz, lasts) = (835.0 * (0.96 + 0.08 * self.noise.share()), 1.1 + 0.5 * self.noise.share());
        for over in [1.0, 1.138] {
            let waver = 7.5 + self.noise.share();
            self.sings(hz * over, lasts, 1.0, [waver, 0.03, 0.0], at, 1.3);
        }
    }
    /// A whistle, falling.
    fn whistle(&mut self) {
        let at = self.aside();
        let (to, from, lasts) = (1300.0 + 500.0 * self.noise.share(), 2600.0 + 600.0 * self.noise.share(), 0.6 + 0.4 * self.noise.share());
        self.sings(to, lasts, from / to, [6.0, 0.003, 0.0], at, 0.35);
    }
    /// A thin glassy streak: three close high notes, hissing, sliding down a little.
    fn glint(&mut self) {
        let mut r = || self.noise.share();
        let (hz, lasts, at, slides) = (5200.0 * 1.8f32.powf(r()), 0.9 + 1.6 * r(), 360.0 * r(), 0.02 + 0.06 * r());
        for j in 0..3 {
            let mut r = || self.noise.share();
            let t = Tone {
                of: Of::Glints,
                t: -0.08 * r(),
                lasts: lasts * (0.7 + 0.3 * r()),
                hz: hz * (1.0 + 0.035 * j as f32 + 0.01 * r()) * (1.0 - slides),
                from: 1.0 / (1.0 - slides),
                there: lasts,
                most: 0.45,
                waver: [0.0; 2],
                flutter: [0.0; 2],
                octave: 0.0,
                loud: 0.0085 * 1.41 * gain(DB.glints),
                ways: encode(way(at + 40.0 * (r() - 0.5)), 0.0),
                phase: [r(); 3],
                wander: 0.001,
            };
            self.tone(t);
        }
    }
    /// A quick one, down.
    fn quick(&mut self) {
        let mut r = || self.noise.share();
        let deep = 0.12 + 0.1 * r();
        let t = Tone {
            of: Of::Glints,
            t: 0.0,
            lasts: 0.16 + 0.1 * r(),
            hz: 4800.0 * 1.45f32.powf(r()) * (1.0 - deep),
            from: 1.0 / (1.0 - deep),
            there: 0.12,
            most: 0.45,
            waver: [0.0; 2],
            flutter: [0.0; 2],
            octave: 0.0,
            loud: 0.012 * 1.41 * gain(DB.glints),
            ways: encode(way(360.0 * r()), 0.0),
            phase: [r(); 3],
            wander: 0.0,
        };
        self.tone(t);
    }
    /// The film's zip as one is in the tunnel, the place one left all lines: a buzz on 780 Hz, its harmonics plunging to their pitch, the high ones first and gone first.
    pub(super) fn zip(&mut self) {
        for h in 3..=13 {
            let mut r = || self.noise.share();
            let high = (h - 3) as f32 / 10.0;
            let lasts = 0.22 * (1.0 - 0.6 * high);
            let t = Tone {
                of: Of::Entry,
                t: 0.25 - LINES[0] - 0.03 * (1.0 - high),
                lasts,
                hz: h as f32 * 780.0 * (0.998 + 0.004 * r()),
                from: 1.12,
                there: 0.055,
                most: 0.02,
                waver: [0.0; 2],
                flutter: [0.0; 2],
                octave: 0.0,
                loud: 0.045 * 0.42 * (0.6 + 0.8 * r()) * (1.0 - 0.35 * high) * gain(DB.entry),
                ways: encode(way(-10.0 + 60.0 * (r() - 0.5)), 0.2),
                phase: [r(); 3],
                wander: 0.0,
            };
            self.tone(t);
        }
    }
    /// The stars' metallic swell: some fifty tones that make no chord, each as a cymbal played backwards and cut short, the higher the later.
    fn stars(&mut self, first: f32) {
        let pace = self.now.pace;
        for _ in 0..40 + (15.0 * self.noise.share()) as usize {
            let mut r = || self.noise.share();
            let up = r().powf(1.2);
            let on = 0.1 + 0.6 * up.powf(1.2) * (0.45 + 0.55 * r()) + 0.12 * r();
            let lasts = (0.2 + 0.38 * r()) * (1.15 - 0.45 * up);
            let glides = if r() < 0.3 { 0.005 + 0.015 * r() } else { 0.0 };
            let wide = if r() < 0.8 { 80.0 } else { 220.0 };
            let t = Tone {
                of: Of::Stars,
                t: self.t - first - on / pace,
                lasts: lasts / pace,
                hz: 2450.0 * 4.4f32.powf(up) * (1.0 + glides),
                from: 1.0 / (1.0 + glides),
                there: lasts,
                most: 0.72,
                waver: [0.0; 2],
                flutter: [9.0 + 12.0 * r(), 0.2 + 0.25 * r()],
                octave: 0.0,
                loud: 0.05 * 0.42 * (0.5 + 0.5 * r()) * gain(DB.stars),
                ways: encode(way(wide * (r() - 0.5)), 0.1),
                phase: [r(); 3],
                wander: 0.0006,
            };
            self.tone(t);
        }
    }
    pub(super) fn swept(&mut self, dt: f32) {
        let [roar, walls, _, clouds, _, _] = self.levels;
        let wants = self.wants(PARTS.len() + 2);
        for place in &mut self.sweeps {
            let Some(s) = place else { continue };
            s.t += dt;
            let (t, ends) = (s.t, s.up + s.down);
            if t > ends {
                *place = None;
                continue;
            }
            let hz = if t < s.up { s.hz[0] * (s.hz[1] / s.hz[0]).powf(smooth(0.0, s.up, t)) } else { s.hz[1] * (s.hz[2] / s.hz[1]).powf(smooth(s.up, ends, t)) };
            // (A swoop is its walls'; a cloud's, the clouds'.)
            let of = roar * if s.q == 1.6 { walls } else { clouds };
            let now = s.loud * smooth(0.0, s.rises, t) * (1.0 - smooth(s.falls, ends, t)) * of;
            s.f[0].tune(hz, s.q, self.rate);
            s.f[1].tune(6500.0, 0.71, self.rate);
            let e = encode(way(s.from[0] + (s.from[1] - s.from[0]) * smooth(0.0, ends, t)), 0.35);
            let (k, sharp) = (even(hz, s.q, self.rate), if s.sharp { 0.5 * smooth(0.5 * s.up, s.up, t) } else { 0.0 });
            for n in 0..BLOCK {
                let x = self.noise.white();
                let v = (s.f[0].run(x)[1] * k + sharp * s.f[1].run(x)[2]) * (s.was + (now - s.was) * (n + 1) as f32 / BLOCK as f32);
                if wants {
                    for (o, e) in self.out.iter_mut().zip(e) {
                        o[n] += e * v;
                    }
                }
            }
            s.was = now;
        }
    }
    pub(super) fn sung(&mut self, dt: f32) {
        self.far.fill(0.0);
        let [roar, walls, _, _, _, voices] = self.levels;
        let wants = self.wants(PARTS.len() + 3);
        for place in &mut self.tones {
            let Some(s) = place else { continue };
            if s.t + dt <= 0.0 {
                s.t += dt;
                continue;
            }
            if s.t >= s.lasts || !wants {
                *place = None;
                continue;
            }
            let of = match s.of {
                Of::Entry | Of::Stars => 1.0,
                Of::Glints => roar * walls,
                Of::Voices => roar * voices,
            };
            let env = |t: f32| {
                if t <= 0.0 { 0.0 } else { smooth(0.0, s.most * s.lasts, t).powf(if s.of == Of::Stars { 1.6 } else { 1.0 }) * (1.0 - smooth(s.most * s.lasts, s.lasts, t)) }
            };
            let (g0, g1) = (env(s.t) * s.loud * of, env(s.t + dt) * s.loud * of);
            let u = ((s.t + 0.5 * dt).max(0.0) / s.there.max(1e-3)).min(1.0);
            // (A plunge slows as it lands; a glide goes evenly.)
            let glide = s.from + (1.0 - s.from) * if s.of == Of::Entry { 1.0 - (-3.0 * (s.t.max(0.0)) / s.there).exp() } else { smooth(0.0, 1.0, u) };
            let per = 1.0 / dt;
            let waver = 1.0 + s.waver[1] * turn(&mut s.phase[1], s.waver[0], per) * smooth(0.05, 0.4, s.t);
            let flutter = 1.0 - s.flutter[1] + s.flutter[1] * turn(&mut s.phase[2], s.flutter[0], per);
            let hz = s.hz * glide * waver * (1.0 + s.wander * self.noise.white() * 6.0);
            for n in 0..BLOCK {
                let mut v = turn(&mut s.phase[0], hz, self.rate);
                if s.octave > 0.0 {
                    // (Its octave, by its own sine: sin 2x = 2 sin x cos x.)
                    v += s.octave * (std::f32::consts::TAU * 2.0 * s.phase[0]).sin();
                }
                v *= (g0 + (g1 - g0) * (n + 1) as f32 / BLOCK as f32) * flutter;
                let straight = if s.of == Of::Voices { STRAIGHT } else { 1.0 };
                for (o, e) in self.out.iter_mut().zip(s.ways) {
                    o[n] += e * v * straight;
                }
                if s.of == Of::Voices {
                    self.far[n] += v;
                }
            }
            s.t += dt;
        }
    }
}
