//! The rush of a ship that goes by near and fast, from outside it (docs/systems/the-jumper-heard.md): dull from afar, it opens to the highest pitches as the ship comes and falls faster
//! than it rose; as it passes a low roar rolls under it, sinking; and a ship that sings is heard to from afar. After what was measured of each ship's in the show: nothing of the show's in it.
use base::glam::Vec3;

use super::Ship;
use super::tears::{self, Tears};
use crate::BLOCK;
use crate::dsp::{Biquad, Kind, Noise, Swell, gain, smooth};
use crate::made::Drive;

/// Its bands' middles, Hz, and how sharp each is.
const BANDS: [(f32, f32); 6] = [(42.0, 0.9), (95.0, 0.8), (280.0, 0.7), (900.0, 0.6), (2600.0, 0.6), (6800.0, 0.5)];
/// So many dB each is under what it is at its nearest, `RISES` s before or `FALLS` s after.
const UNDER: [f32; 6] = [13.0, 14.0, 13.0, 15.0, 20.0, 25.0];
const RISES: f32 = 1.7;
const FALLS: f32 = 0.9;
/// At its nearest it is there whole if it is no more than so many s away at the pace it goes.
const NEAR: f32 = 0.4;
/// Under so many m/s nothing rushes; from so many on, all of it does.
const PACE: [f32; 2] = [10.0, 40.0];
/// s: its highs follow what it is told, and its lows after them.
const FOLLOWS: [f32; 9] = [0.28, 0.25, 0.07, 0.04, 0.04, 0.04, 0.05, 0.05, 0.02];

/// At its nearest it is so much over its engine, dB.
const OVER: f32 = 5.0;
/// How loud pink noise comes out of each band (`each_band_is_as_loud_as_it_says`): asked of it as a ship comes, it would hold the game up.
const COMES_OUT: [f32; 6] = [0.0736, 0.0762, 0.0800, 0.0837, 0.0823, 0.0802];

/// How a ship goes by: each band at its nearest, dB, all of them together near none; its rumble as it passes; how loud it sings at its nearest.
struct Passes {
    bands: [f32; 6],
    rumbles: f32,
    /// How loud what tears is, right as it passes.
    tears: Option<f32>,
    sings: Option<f32>,
}
fn passes(ship: Ship) -> Passes {
    match ship {
        // (Its song first; the air under it deep, each octave less than the one under it.)
        Ship::Jumper => Passes { bands: [-16.0, -4.0, -8.0, -11.0, -18.0, -24.0], rumbles: -9.0, tears: None, sings: Some(0.0) },
        Ship::Teltak => Passes { bands: [-13.0, -7.0, -7.0, -11.0, -15.5, -17.0], rumbles: 5.0, tears: Some(0.0), sings: None },
    }
}
/// The jumper's song, the same in every pass of it in the show: one note, Hz, and fainter ones over it (how many times it, dB); each sung by so many at once, so far from one
/// another that they beat, some eight times a second for the first; each of those wavers so much, so many times a second.
const SUNG: f32 = 632.0;
const OVER_IT: [(f32, f32); 6] = [(1.0, 0.0), (1.28, -15.0), (1.83, -19.0), (2.33, -20.0), (2.77, -21.0), (3.28, -21.0)];
const TOGETHER: [(f32, f32); 3] = [(1.0, 0.0), (0.988, -3.0), (1.0055, -9.0)];
const WAVERS: (f32, f32) = (0.7, 0.0025);
/// Heard before the rest: it is only so many dB under it `RISES` s before, or `FALLS` after.
const SONG_UNDER: f32 = 5.0;
/// The rumble: its pitch sinks from one to the other, Hz, from so long before it is at its nearest to so long after, s; how wide it is.
const SINKS: ([f32; 2], [f32; 2]) = ([130.0, 45.0], [-0.4, 0.8]);
const WIDE: f32 = 0.9;
/// It comes up so many dB a second, is whole from one to the other, s after its nearest, and goes so many a second; so many less for each second its nearest is off, over `NEAR`.
const ROLLS: (f32, [f32; 2], f32) = (18.0, [0.1, 0.35], 12.0);
const FARTHER: f32 = 10.0;
/// The same for what tears, there only as it passes right by; how much of the rumble is torn with it, 0 to 1.
const RIPS: (f32, [f32; 2], f32) = (45.0, [-0.03, 0.35], 26.0);
const TORN: f32 = 0.7;
/// It rolls: so many times a second, so deep; how hard it is driven, so that it is heard on small speakers too.
const UNEVEN: [(f32, f32); 2] = [(9.0, 0.5), (4.0, 0.35)];
const HARD: f32 = 1.6;
/// How loud it comes out (`its_rumble_is_as_loud_as_it_says`).
const RUMBLES_OUT: f32 = 0.7395;
/// How it goes by one, from where it is (m, from the ear) and how fast it goes: how near it is to its nearest, 1 there and less by its time before or after; how much of it rushes;
/// s since it was at its nearest; how far that is, in s at its pace.
pub fn rushes(at: Vec3, goes: Vec3) -> Drive {
    let fast = goes.length().max(1.0);
    let since = at.dot(goes) / (fast * fast);
    let away = (at.length() / fast - NEAR).max(0.0);
    let near = 1.0 - away / if since < 0.0 { RISES } else { FALLS };
    Drive { a: near.max(-3.0), b: pace(goes), c: since, d: (at - goes * since).length() / fast, ..Drive::default() }
}
/// Whether so fast a ship rushes at all.
pub fn is_fast(goes: Vec3) -> bool {
    goes.length() > PACE[0]
}
/// How much of it does, 0 to 1.
pub fn pace(goes: Vec3) -> f32 {
    smooth(PACE[0], PACE[1], goes.length())
}
/// The notes a ship sings: where each is in its wave, for each that sings it.
#[derive(Clone, Copy, Debug)]
struct Song {
    db: f32,
    at: [[[f32; 2]; OVER_IT.len()]; TOGETHER.len()],
    wavers: [Swell; TOGETHER.len()],
}
impl Song {
    fn new(db: f32, noise: &mut Noise) -> Song {
        let all: f32 = OVER_IT.iter().flat_map(|n| TOGETHER.map(|w| gain(n.1 + w.1).powi(2) / 2.0)).sum();
        let at = TOGETHER.map(|w| {
            OVER_IT.map(|n| {
                let (s, c) = (std::f32::consts::TAU * noise.share()).sin_cos();
                [c, s].map(|v| v * gain(n.1 + w.1) / all.sqrt())
            })
        });
        Song { db, at, wavers: TOGETHER.map(|_| Swell::new(WAVERS.0, WAVERS.1, noise)) }
    }
    /// A block of it, one all together.
    fn sung(&mut self, out: &mut [f32], noise: &mut Noise, rate: f32) {
        for ((voice, wavers), (apart, _)) in self.at.iter_mut().zip(&mut self.wavers).zip(TOGETHER) {
            let hz = SUNG * apart * wavers.on(out.len() as f32 / rate, noise);
            for ([c, s], (times, _)) in voice.iter_mut().zip(OVER_IT) {
                let (ds, dc) = (std::f32::consts::TAU * hz * times / rate).sin_cos();
                let far = c.hypot(*s);
                for o in out.iter_mut() {
                    (*c, *s) = (*c * dc - *s * ds, *c * ds + *s * dc);
                    *o += *s;
                }
                // (Turned so often, it would shrink or grow a little.)
                let back = far / c.hypot(*s);
                (*c, *s) = (*c * back, *s * back);
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Rush {
    /// What it is told (`rushes`).
    pub told: Drive,
    whole: f32,
    most: [f32; 6],
    bands: [Biquad; 6],
    rumbles: f32,
    roar: Biquad,
    uneven: [Swell; 2],
    /// How it rolled as the last block ended.
    rolled: f32,
    tears: Option<(f32, Tears)>,
    song: Option<Song>,
    noise: Noise,
    /// The levels as the last block ended: its bands', its rumble's, its tears', its song's; s since its nearest then.
    was: [f32; 9],
    since: f32,
}
impl Rush {
    pub fn new(ship: Ship, d: Drive, seed: u32, rate: f32) -> Rush {
        let (p, whole) = (passes(ship), gain(crate::loudness::NOMINAL + OVER));
        let mut noise = Noise::new(seed ^ 0x7a5);
        let mut r = Rush {
            told: d,
            whole,
            most: std::array::from_fn(|k| gain(p.bands[k]) / COMES_OUT[k]),
            bands: BANDS.map(|(hz, q)| Biquad::new(Kind::Band, hz, q, rate)),
            rumbles: gain(p.rumbles) / RUMBLES_OUT,
            roar: Biquad::default(),
            uneven: UNEVEN.map(|(per, deep)| Swell::new(per, deep, &mut noise)),
            rolled: 1.0,
            tears: p.tears.map(|db| (gain(db) / tears::COMES_OUT, Tears::new(&mut noise, rate))),
            song: p.sings.map(|db| Song::new(db, &mut noise)),
            noise,
            was: [0.0; 9],
            since: d.c,
        };
        r.was = r.now();
        r
    }
    fn now(&self) -> [f32; 9] {
        let Drive { a: near, b: pace, c: since, d: off, .. } = self.told;
        let there = |(comes, [from, to], goes): (f32, [f32; 2], f32)| (since - from).min(0.0) * comes - (since - to).max(0.0) * goes - (off - NEAR).max(0.0) * FARTHER;
        let at = |k: usize| match k {
            0..6 => self.most[k] * gain((near - 1.0) * UNDER[k]),
            6 => self.rumbles * gain(there(ROLLS)),
            7 => self.tears.as_ref().map_or(0.0, |t| t.0 * gain(there(RIPS))),
            _ => self.song.as_ref().map_or(0.0, |s| gain(s.db + (near - 1.0) * SONG_UNDER)),
        };
        std::array::from_fn(|k| self.whole * pace * at(k))
    }
    /// The low roar under it, its pitch sinking as it passes, rolling: near 0.6 whatever its pitch.
    fn roars(&mut self, pink: f32) -> f32 {
        (HARD * self.roar.run(pink) / COMES_OUT[1]).tanh()
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let n = out.len().min(BLOCK);
        let dt = n as f32 / rate;
        let (to, was) = (self.now(), self.was);
        let now: [f32; 9] = std::array::from_fn(|k| was[k] + (to[k] - was[k]) * (1.0 - (-dt / FOLLOWS[k]).exp()));
        self.since += (self.told.c - self.since) * (1.0 - (-dt / FOLLOWS[6]).exp());
        let ([high, low], [from, by]) = SINKS;
        self.roar.set(Kind::Band, high * (low / high).powf(smooth(from, by, self.since)), WIDE, rate);
        // (What rolls is all its lows, together.)
        let (rolled, rolls): (f32, f32) = (self.rolled, self.uneven.iter_mut().map(|s| s.on(dt, &mut self.noise)).product());
        self.rolled = rolls;
        let (mut song, mut torn, mut bursts) = ([0.0; BLOCK], [0.0; BLOCK], [0.0; BLOCK]);
        let rips = self.tears.is_some() && was[7].max(now[7]) > 1e-4;
        if let Some((_, t)) = self.tears.as_mut().filter(|_| rips) {
            t.block(smooth(RIPS.1[0], RIPS.1[1] + 0.4, self.since), &mut bursts[..n], &mut torn[..n], &mut self.noise, rate);
        }
        // (How much of the rumble is torn: none but as it rips.)
        let much = if rips { TORN * (now[7] / (self.whole * self.told.b * self.tears.as_ref().map_or(1.0, |t| t.0)).max(1e-6)).min(1.0) } else { 0.0 };
        if let Some(s) = &mut self.song {
            s.sung(&mut song[..n], &mut self.noise, rate);
        }
        for (i, o) in out[..n].iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            let l = |k: usize| was[k] + (now[k] - was[k]) * u;
            let pink = self.noise.pink();
            let rushes: f32 = (0..6).map(|k| self.bands[k].run(pink) * l(k)).sum();
            *o = rushes + self.roars(pink) * l(6) * (rolled + (rolls - rolled) * u) * (1.0 - much + 2.2 * much * bursts[i]) + torn[i] * l(7) + song[i] * l(8);
        }
        self.was = now;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    /// Whatever its pitch.
    #[test]
    fn its_rumble_is_as_loud_as_it_says() {
        for since in [-1.0, 0.2, 2.0] {
            let mut r = Rush::new(Ship::Teltak, Drive { c: since, ..Drive::default() }, 5, RATE);
            r.fill(&mut [0.0; BLOCK], RATE);
            let n = 1usize << 19;
            let out = ((0..n)
                .map(|_| {
                    f64::from({
                        let p = r.noise.pink();
                        r.roars(p)
                    })
                    .powi(2)
                })
                .sum::<f64>()
                / n as f64)
                .sqrt() as f32;
            println!("its rumble comes out {out:.4}");
            assert!((out / RUMBLES_OUT - 1.0).abs() < 0.12, "{out:.4}");
        }
    }
    #[test]
    fn each_band_is_as_loud_as_it_says() {
        let mut noise = Noise::new(5);
        let n = 1usize << 20;
        let out = BANDS.map(|(hz, q)| {
            let mut f = Biquad::new(Kind::Band, hz, q, RATE);
            ((0..n).map(|_| f64::from(f.run(noise.pink())).powi(2)).sum::<f64>() / n as f64).sqrt() as f32
        });
        println!("comes out {out:.4?}");
        assert!(out.iter().zip(COMES_OUT).all(|(a, b)| (a / b - 1.0).abs() < 0.12), "{out:.4?}");
    }
}
