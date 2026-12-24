//! What the wormhole sounds like from inside (docs/systems/the-ride-heard.md): the web's trip (`web/src/lib/wormhole/sound.ts`, `tunnelSound.ts`), made from what
//! was measured in the films, by the levels the owner saved there; here all round one, made as it is heard, never the same twice however long the world there
//! takes. Its tunnel's roar from four sides, each its own; a whoosh for each band of light, come from ahead, by on every side of one, gone behind (or the other
//! way); far voices given back by a great space; the stars closing in; the blow of its end as all turns white, with the gate's own sound as one steps through.
//! In the view's frame: x to its right, y up, z ahead. All of it follows the trip's own time as it is told, so that nothing drifts from what is seen.
use base::glam::Vec3;

use crate::dsp::{Biquad, Delay, Kind, Noise, Swell, Swept, db, even, gain, smooth};
use crate::ears::encode;
use crate::echoes::{Echoes, OPEN, Room};
use crate::made::{ClipPlay, Gen};
use crate::{BLOCK, clips::Clips};

mod now_and_then;
pub mod parts;
mod whoosh;
use now_and_then::{Sweep, Tone};
use parts::{CLOSE_LONG, COMES, DRAWN, END_LONG, ENTRY_LONG, LEAD, MOUTH, PARTS, Playing, STARS, STARS_LONG, TURNS, When};
use whoosh::Whoosh;

/// A band of light in the tunnel's wall: when it passes the eye (the trip's s), which way and how fast (radii a second, over 0 going ahead), how long, how bright.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Band {
    pub at: f32,
    pub goes: f32,
    pub long: f32,
    pub bright: f32,
}
/// How the trip stands, told each frame: s since one stepped in; how far to the right its tunnel goes off ahead (-1 to 1); how hard it bends (0 to 1); when all
/// turns white at its end, when the first of the stars comes, when the tube began to close again after them (s of the trip; none: not known, none to come); how
/// fast the stars go, of the show's pace; how loud it is let be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Riding {
    pub t: f32,
    pub leans: f32,
    pub bend: f32,
    pub white: Option<f32>,
    pub stars: Option<f32>,
    pub closes: Option<f32>,
    pub pace: f32,
    pub loud: f32,
}
pub const STILL: Riding = Riding { t: 0.0, leans: 0.0, bend: 0.0, white: None, stars: None, closes: None, pace: 1.3, loud: 1.0 };
#[derive(Clone, Copy, Debug)]
pub enum Told {
    /// One has stepped in: the trip's seed; the gate's sound as one steps through, and how far into it its burst is, s.
    Begins(u32, Option<(ClipPlay, f32)>),
    Goes(Riding),
    Passes(Band),
    /// No more trip: its end is heard out where it came, else it dies away at once.
    Over,
}

/// The owner's own levels (`web/src/defaults/wormholeSound.ts`), dB over what each part was made at, and how much a whoosh's pitch falls as it goes by.
struct Levels {
    rumble: f32,
    body: f32,
    air: f32,
    glints: f32,
    bands: f32,
    entry: f32,
    stars: f32,
    clouds: f32,
    voices: f32,
    arrival: f32,
    falls: f32,
}
const DB: Levels = Levels { rumble: 11.0, body: 6.0, air: 4.0, glints: 4.0, bands: 6.0, entry: 10.0, stars: 9.0, clouds: 8.0, voices: 8.0, arrival: 0.0, falls: 0.13 };
/// All of it into what holds it in (over 10 dB under the top by two parts in five, in 5 ms, let go in a quarter of a second), and out of it: its roar some 20 dB over a quiet
/// place, its blows under the guard.
const INTO: f32 = 0.63;
const HELD: [f32; 3] = [-10.0, 10.0, 2.5];
const OUT: f32 = 0.7;
/// How loud its roar is on the way in, by the trip's s: half of it at once, as the gate's hum stops then.
const COMES_UP: [[f32; 2]; 5] = [[0.0, 0.0], [0.03, 0.75], [0.5, 0.85], [1.2, 0.95], [TURNS[1], 1.0]];
/// Drawn up as the end comes, then gone in so long, s.
const DRAWN_UP: f32 = 1.5;
const DIES: f32 = 0.16;
/// Told nothing of the trip for so long, s (its picture stands still), it goes on no more.
const WAITS: f32 = 0.5;
/// The world one leaves is gone in so long; the one there comes up out of the white from and to so long after it, s.
const LEAVES: f32 = 0.1;
const THERE: [f32; 2] = [0.05, 0.9];
/// The far voices' space, 3.2 s long; how much of them comes straight.
const SPACE: Room = Room { tail: 3.2, tail_gain: 0.5, bright: 4200.0, pre: 0.05, ..OPEN };
pub(super) const STRAIGHT: f32 = 0.45;

/// Its roar's four sides, degrees from ahead to the right.
const SIDES: [f32; 4] = [-48.0, 48.0, 132.0, -132.0];
/// Its three depths (under 200 Hz, to 2.5 kHz, over): RMS as measured in the films (`ROAR`), how often and how deep each swells.
const DEPTHS: [[f32; 3]; 3] = [[0.0327, 1.2, 0.4], [0.0363, 2.2, 0.3], [0.0158, 7.0, 0.3]];
/// The tube's own notes: Hz, dB, how narrow.
const NOTES: [[f32; 3]; 9] = [
    [60.0, -42.0, 36.0],
    [114.0, -43.0, 54.0],
    [126.0, -42.0, 57.0],
    [252.0, -47.0, 78.0],
    [416.0, -43.5, 92.0],
    [589.0, -48.0, 100.0],
    [1116.0, -49.6, 110.0],
    [1186.0, -48.6, 111.0],
    [1586.0, -48.0, 115.0],
];
fn way(degrees: f32) -> Vec3 {
    let a = degrees.to_radians();
    Vec3::new(a.sin(), 0.0, a.cos())
}

struct Side {
    noise: Noise,
    over: Biquad,
    cuts: [Biquad; 4],
    swells: [Swell; 3],
    jet: Delay,
}
struct Roar {
    sides: [Side; 4],
    swells: [Swell; 3],
    notes: [Swept; NOTES.len()],
    /// How far round one each note is, degrees.
    turned: [f32; NOTES.len()],
}

/// So many tones and sweeps at once.
const TONES: usize = 72;
const SWEEPS: usize = 14;

/// So many pass at a time, so many are told ahead.
const WHOOSHES: usize = 4;
const AHEAD: usize = 24;

pub struct Ride {
    rate: f32,
    live: bool,
    /// Its own time, the trip's as last told and since gone on, s.
    t: f32,
    told: f32,
    now: Riding,
    /// Begun and not told yet how it stands; when the tunnel last closed again, till that is heard out; how far it is let go of, 0 to 1.
    fresh: bool,
    closed: Option<f32>,
    leaves: f32,
    noise: Noise,
    roar: Roar,
    leans: f32,
    bend: f32,
    /// How loud the roar, its walls, the whooshes, the clouds, its rumble and the voices are now.
    levels: [f32; 6],
    sweeps: Vec<Option<Sweep>>,
    tones: Vec<Option<Tone>>,
    /// s till the next of each: a swoop, a cloud's whoosh, its glass, a voice, a moan, a whistle, a glint, a quick one.
    next: [f32; 8],
    side: f32,
    /// Whether the stars' tones are set, for the stars that come at...
    starred: Option<f32>,
    parts: Vec<Vec<Playing>>,
    bands: [Option<Band>; AHEAD],
    whooshes: Vec<Whoosh>,
    surface: Option<(ClipPlay, f32)>,
    space: Echoes,
    far: [f32; BLOCK],
    /// How hard it is held in, dB; how loud it is let be; dying away, once dropped.
    peak: f32,
    held: f32,
    loud: f32,
    dropped: bool,
    pub out: [[f32; BLOCK]; 4],
    pub deep: [f32; BLOCK],
    two: [[f32; BLOCK]; 2],
    /// For a test: one part alone, by its place in `PARTS` (over them: the roar, the whooshes, the sweeps, the tones).
    pub alone: Option<usize>,
}
impl Ride {
    pub fn new(rate: f32) -> Ride {
        let mut noise = Noise::new(1);
        let n = &mut noise;
        let sides = std::array::from_fn(|i| Side {
            noise: Noise::new(31 + i as u32),
            over: Biquad::new(Kind::High, 30.0, 0.7, rate),
            cuts: [
                Biquad::new(Kind::Low, 200.0, 0.7, rate),
                Biquad::new(Kind::High, 200.0, 0.7, rate),
                Biquad::new(Kind::Low, 2500.0, 0.7, rate),
                Biquad::new(Kind::Low, 8500.0, 0.7, rate),
            ],
            swells: DEPTHS.map(|d| Swell::new(0.7 * d[1], 0.6 * d[2], n)),
            jet: Delay::new(64),
        });
        let roar = Roar { sides, swells: DEPTHS.map(|d| Swell::new(d[1], d[2], &mut noise)), notes: Default::default(), turned: std::array::from_fn(|i| i as f32 * 137.0) };
        let mut space = Echoes::new(rate);
        space.room(&SPACE);
        Ride {
            rate,
            live: false,
            t: 0.0,
            told: 0.0,
            now: STILL,
            fresh: false,
            closed: None,
            leaves: 0.0,
            roar,
            leans: 0.0,
            bend: 0.0,
            levels: [0.0; 6],
            sweeps: vec![None; SWEEPS],
            tones: vec![None; TONES],
            next: [0.0; 8],
            side: 1.0,
            starred: None,
            parts: PARTS.iter().map(|p| p.layers.iter().map(|l| Playing::new(&mut noise, l)).collect()).collect(),
            bands: [None; AHEAD],
            whooshes: (0..WHOOSHES).map(|_| Whoosh::new(rate, &mut noise)).collect(),
            surface: None,
            space,
            far: [0.0; BLOCK],
            peak: 0.0,
            held: 0.0,
            loud: 1.0,
            dropped: false,
            out: [[0.0; BLOCK]; 4],
            deep: [0.0; BLOCK],
            two: [[0.0; BLOCK]; 2],
            alone: None,
            noise,
        }
    }
    pub fn live(&self) -> bool {
        self.live
    }
    /// How much of the world is heard: none in the tunnel, up again out of its white.
    pub fn world(&self) -> f32 {
        if !self.live {
            return 1.0;
        }
        let back = self.now.white.map_or(0.0, |w| smooth(w + THERE[0], w + THERE[1], self.t));
        (1.0 - smooth(0.0, LEAVES, self.t)).max(back).max(self.leaves)
    }
    pub fn told(&mut self, told: Told) {
        match told {
            Told::Begins(seed, surface) => {
                self.noise = Noise::new(seed | 1);
                (self.live, self.dropped, self.t, self.told, self.now) = (true, false, 0.0, 0.0, STILL);
                (self.starred, self.surface, self.bands, self.levels, self.loud) = (None, surface, [None; AHEAD], [0.0; 6], 1.0);
                self.sweeps.fill(None);
                self.tones.fill(None);
                self.whooshes.iter_mut().for_each(|w| w.live = false);
                (self.fresh, self.closed, self.leaves) = (true, None, 0.0);
                self.next = [0.5, 0.2, 0.1, 1.4, 5.0, 3.5, 0.9, 0.4].map(|s| s * (0.6 + 0.8 * self.noise.share()));
            }
            Told::Goes(now) => {
                (self.now, self.told) = (now, now.t);
                if (self.told - self.t).abs() > 1.5 {
                    self.t = self.told;
                }
                // (Not where another device takes it up on its way.)
                if std::mem::take(&mut self.fresh) && now.t < DRAWN {
                    self.zip();
                }
                // (The trip has done with its closing before it is heard out.)
                self.closed = now.closes.or(self.closed.filter(|c| (0.0..CLOSE_LONG).contains(&(now.t - c))));
            }
            Told::Passes(b) => {
                if let Some(place) = self.bands.iter_mut().find(|b| b.is_none()) {
                    *place = Some(b);
                }
            }
            Told::Over => self.dropped = true,
        }
    }
    fn wants(&self, part: usize) -> bool {
        self.alone.is_none_or(|a| a == part)
    }
    /// A block of it, into `out` (round one, in the view's frame) and `deep`.
    pub fn run(&mut self, clips: &Clips) {
        self.out.iter_mut().for_each(|c| c.fill(0.0));
        self.deep.fill(0.0);
        if !self.live {
            return;
        }
        // (Its time goes on by itself; off the trip's, it is made up a little faster or slower, never by a jump that would be heard.)
        // (Told nothing for longer than that, it waits there with what is seen.)
        let dt = BLOCK as f32 / self.rate;
        let waits = !self.dropped && self.told > self.now.t + WAITS;
        self.told += if waits { 0.0 } else { dt };
        self.t += dt * if waits { (5.0 * (self.told + 0.2 - self.t)).clamp(0.0, 1.0) } else { (1.0 + 2.0 * (self.told - self.t)).clamp(0.4, 2.0) };
        let ends = self.now.white.is_some_and(|w| self.t > w + END_LONG);
        let gone = self.dropped && self.now.white.is_none_or(|w| self.t < w);
        let was = self.loud;
        self.loud = if gone { (self.loud - dt / 0.2).max(0.0) } else { self.loud + (self.now.loud - self.loud) * (dt / 0.05).min(1.0) };
        self.leaves = if gone { (self.leaves + dt / 0.2).min(1.0) } else { 0.0 };
        if ends || self.leaves >= 1.0 {
            self.live = false;
            return;
        }
        self.follow(dt);
        if self.wants(PARTS.len()) {
            self.roars(dt);
        }
        self.come(dt);
        self.pass();
        self.swept(dt);
        self.sung(dt);
        self.once();
        self.through(clips);
        let far = self.far;
        self.space.run(&far, &mut self.out);
        self.hold([was, self.loud]);
    }
    /// How loud each of it is now, by where the trip is.
    fn follow(&mut self, dt: f32) {
        let (t, n) = (self.t, self.now);
        let roar = match n.white {
            Some(w) if t > w => DRAWN_UP * (-(t - w) / DIES).exp(),
            Some(w) => 1.0 + (DRAWN_UP - 1.0) * ((t - w + COMES) / COMES).clamp(0.0, 1.0),
            None => 1.0,
        } * between(&COMES_UP, t);
        let [walls, whooshes, clouds, rumble, voices] = around_stars(t, n.stars, n.closes, n.pace);
        self.levels = [roar, walls, whooshes, clouds, rumble, voices];
        let to = if t < TURNS[0] {
            1.0
        } else {
            let turned = smooth(TURNS[0], TURNS[1], t);
            1.0 - turned + turned * n.leans.clamp(-1.0, 1.0)
        };
        self.leans += (to - self.leans) * (dt / 0.12).min(1.0);
        self.bend += (n.bend.clamp(0.0, 1.0) - self.bend) * (dt / 0.25).min(1.0);
    }
    /// The tunnel's roar: four sides of it, each its own noise in three depths, more from where it bends to and harder as it does; its notes, turning slowly
    /// round one; its air given again a moment later, that moment sliding, as a jet's.
    fn roars(&mut self, dt: f32) {
        let [roar, walls, _, _, rumble, _] = self.levels;
        let of = [gain(DB.rumble) * rumble, gain(DB.body) * walls * (1.0 + 0.25 * self.bend), gain(DB.air) * walls * (1.0 + 0.8 * self.bend)];
        let all: [f32; 3] = std::array::from_fn(|d| self.roar.swells[d].on(dt, &mut self.noise) * of[d] * roar);
        for (i, s) in self.roar.sides.iter_mut().enumerate() {
            let at = SIDES[i];
            let leans = (1.0 + 0.55 * self.leans * at.to_radians().sin()).max(0.2);
            let k: [f32; 3] = std::array::from_fn(|d| s.swells[d].on(dt, &mut self.noise) * all[d] * leans * 0.707 * DEPTHS[d][0] / DEPTH_RAW[d]);
            let u = (self.t / 7.3 + 0.31 * i as f32).fract();
            let late = 0.000_08 * 7f32.powf(1.0 - (2.0 * u - 1.0).abs()) * self.rate;
            let e = encode(way(at), 0.1);
            for n in 0..BLOCK {
                let x = s.over.run(s.noise.pink());
                let [low, up] = [s.cuts[0].run(x), s.cuts[1].run(x)];
                let mid = s.cuts[2].run(up);
                let high = s.cuts[3].run(up - mid);
                s.jet.push(high);
                let v = low * k[0] + mid * k[1] + (high + 0.45 * s.jet.read(late)) * 0.91 * k[2];
                for (o, e) in self.out.iter_mut().zip(e) {
                    o[n] += e * v;
                }
                self.deep[n] += low * k[0];
            }
        }
        for (i, (f, [hz, level, q])) in self.roar.notes.iter_mut().zip(NOTES).enumerate() {
            f.tune(hz, q, self.rate);
            self.roar.turned[i] += dt * 360.0 * [0.03, -0.05, 0.07, -0.04][i % 4];
            let e = encode(way(self.roar.turned[i]), 0.2);
            let k = gain(level) * even(hz, q, self.rate) * roar * if hz < 200.0 { of[0] } else { of[1] };
            for n in 0..BLOCK {
                let v = f.run(self.noise.white())[1] * k;
                for (o, e) in self.out.iter_mut().zip(e) {
                    o[n] += e * v;
                }
            }
        }
    }
    /// The parts heard once, each at its moment.
    fn once(&mut self) {
        let (t, n) = (self.t, self.now);
        for (i, (part, playing)) in PARTS.iter().zip(&mut self.parts).enumerate() {
            let (at, long, level) = match part.when {
                When::Entry => (Some(t), ENTRY_LONG, DB.entry),
                When::Stars => (n.stars.map(|s| t - s + LEAD), LEAD + STARS_LONG / n.pace, DB.stars),
                When::Close => (self.closed.map(|c| t - c), CLOSE_LONG, DB.stars),
                When::End => (n.white.map(|w| t - w + COMES), COMES + END_LONG, DB.arrival),
            };
            let Some(at) = at.filter(|at| (0.0..long).contains(at)) else { continue };
            // (No stars once the end has begun.)
            if self.alone.is_some_and(|a| a != i) || (part.when == When::Stars && n.white.zip(n.stars).is_some_and(|(w, s)| s >= w)) {
                continue;
            }
            // (Its last tenth of a second dies away, whatever is left of it.)
            let k = part.loud / part.raw * gain(level) * (10.0 * (long - at)).min(1.0);
            for (l, p) in part.layers.iter().zip(playing) {
                let Some(pan) = p.run(l, (at, (at - LEAD) * n.pace), k, &mut self.noise, self.rate, &mut self.two) else { continue };
                let deep = l.takes == parts::Takes::Low;
                for (side, x) in [-65.0f32, 65.0].into_iter().zip(&self.two) {
                    let e = encode(way(side + 70.0 * pan), 0.15);
                    for n in 0..BLOCK {
                        for (o, e) in self.out.iter_mut().zip(e) {
                            o[n] += e * x[n];
                        }
                        if deep {
                            self.deep[n] += 0.7 * x[n];
                        }
                    }
                }
            }
        }
    }
    /// Out through the gate there as all turns white: the gate's own sound as one steps through, its burst on the white.
    fn through(&mut self, clips: &Clips) {
        let Some((clip, burst)) = self.surface.filter(|_| self.alone.is_none()) else { return };
        let Some(white) = self.now.white.filter(|w| self.t >= w - burst) else { return };
        // (Told late: from as far in as it should be by now.)
        let mut g = Gen::Clip(clip);
        if clip.at == 0.0 && self.t - (white - burst) > 0.02 {
            let rate = clips.rates.get(clip.clip).copied().unwrap_or(self.rate);
            g = Gen::Clip(ClipPlay { at: f64::from((self.t - white + burst) * rate), ..clip });
        }
        let goes_on = g.fill(&mut self.two[0], clips, self.rate);
        let e = encode(Vec3::Z, 0.6);
        for n in 0..BLOCK {
            for (o, e) in self.out.iter_mut().zip(e) {
                o[n] += e * self.two[0][n] * SURFACE;
            }
        }
        self.surface = if let (true, Gen::Clip(c)) = (goes_on, g) { Some((c, burst)) } else { None };
    }
    /// All of it held in together: its blows punchy, nothing over the top.
    fn hold(&mut self, loud: [f32; 2]) {
        if self.alone.is_some() {
            return;
        }
        let [over, knee, by] = HELD;
        const STEP: usize = 32;
        for from in (0..BLOCK).step_by(STEP) {
            let top = self.out[0][from..from + STEP].iter().fold(0.0f32, |a, x| a.max(x.abs())) * INTO * 0.7;
            let s = STEP as f32 / self.rate;
            self.peak += (top - self.peak) * (1.0 - (-s / if top > self.peak { 0.005 } else { 0.25 }).exp());
            let x = db(self.peak.max(1e-6)) - over;
            let to = (1.0 / by - 1.0)
                * if x < -0.5 * knee {
                    0.0
                } else if x < 0.5 * knee {
                    (x + 0.5 * knee).powi(2) / (2.0 * knee)
                } else {
                    x
                };
            let (a, b) = (self.held, to);
            self.held = to;
            let at = |n: usize| loud[0] + (loud[1] - loud[0]) * n as f32 / BLOCK as f32;
            let (g0, g1) = (gain(a) * at(from), gain(b) * at(from + STEP));
            for n in from..from + STEP {
                let g = (g0 + (g1 - g0) * (n - from) as f32 / STEP as f32) * INTO * OUT;
                self.out.iter_mut().for_each(|o| o[n] *= g);
                self.deep[n] *= g;
            }
        }
    }
}
/// The gate's sound as one comes out, of its nominal level.
const SURFACE: f32 = 1.0;
/// How loud each depth of the roar is as made (`Noise::pink` through its filters), RMS.
const DEPTH_RAW: [f32; 3] = [0.0867, 0.1003, 0.1024];

fn between<const N: usize>(at: &[[f32; 2]; N], t: f32) -> f32 {
    let k = at.iter().position(|a| a[0] > t);
    match k {
        None => at[N - 1][1],
        Some(0) => at[0][1],
        Some(k) => at[k - 1][1] + (at[k][1] - at[k - 1][1]) * (t - at[k - 1][0]) / (at[k][0] - at[k - 1][0]),
    }
}
/// How loud the walls' sound, the whooshes, the clouds, the rumble and the far voices are round the stars closing in, by the trip's time: nothing of its walls
/// once the tunnel's mouth goes by, back with the bands, the clouds between them; the voices the loudest there.
pub fn around_stars(t: f32, stars: Option<f32>, closes: Option<f32>, pace: f32) -> [f32; 5] {
    const FAR: f32 = 0.55;
    const TUBE: [f32; 5] = [1.0, 1.0, 0.0, 1.0, FAR];
    let Some(first) = stars else { return TUBE };
    let show = |s: f32| first + s / pace;
    let all: [(f32, [f32; 5]); 8] = [
        (first - 0.8, TUBE),
        (first + MOUTH[0] - 0.3, [1.0, 1.0, 0.0, 1.0, FAR + (1.0 - FAR) * 0.56]),
        (first + MOUTH[0] + 0.1, [0.4, 0.0, 0.0, 0.55, 1.0]),
        (show(STARS[0] + 0.05), [0.4, 0.0, 0.0, 0.55, 1.0]),
        (show(STARS[0] + 0.4), [0.5, 1.0, 0.0, 0.55, 1.0]),
        (show(STARS[0] + 1.2), [0.8, 1.0, 0.0, 0.55, 1.0]),
        (show(4.4), [0.8, 1.0, 0.0, 0.55, 1.0]),
        (show(5.0), [0.8, 1.0, 1.0, 0.55, 1.0]),
    ];
    let at = |t: f32| {
        let k = all.iter().position(|a| a.0 > t);
        match k {
            None => all[7].1,
            Some(0) => all[0].1,
            Some(k) => {
                let (a, b) = (all[k - 1], all[k]);
                let u = (t - a.0) / (b.0 - a.0).max(1e-3);
                std::array::from_fn(|i| a.1[i] + (b.1[i] - a.1[i]) * u)
            }
        }
    };
    let Some(c) = closes.filter(|c| t > *c) else { return at(t) };
    let (from, u) = (at(c), ((t - c) / MOUTH[1]).clamp(0.0, 1.0));
    std::array::from_fn(|i| from[i] + (TUBE[i] - from[i]) * u)
}
