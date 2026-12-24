//! The whoosh of a band of light in the tunnel's wall (the web's `bandSound`, measured in Atlantis' clip): its throat sings in six places, its breath under them, its
//! highs only as it is close, the air it pushes; come from ahead of one, by on every side, gone behind, or the other way.
use base::glam::Vec3;

use super::parts::{MOUTH, PARTS, STARS};
use super::{Band, DB, Ride};
use crate::BLOCK;
use crate::dsp::{Delay, Noise, Swell, Swept, gain, smooth};
use crate::ears::encode;

/// The whoosh of a band of light.
pub(super) struct Whoosh {
    band: Band,
    /// The most there is of its light as it passes; its throat's own pitch, each note's loudness and place.
    most: [f32; 2],
    own: f32,
    notes: [[f32; 2]; THROAT.len()],
    f: [[Swept; 2]; THROAT.len() + 1],
    air: [[Swept; 2]; 2],
    low: [[Swept; 2]; 2],
    wall: [Delay; 2],
    torn: [Swell; 2],
    was: [f32; THROAT.len() + 3],
    pub(super) live: bool,
}
/// Heard from so long before its light passes, to so long after, s.
const BEFORE: f32 = 0.8;
const AFTER: f32 = 0.65;
/// Where it sings: Hz, dB, how narrow (as measured in Atlantis').
const THROAT: [[f32; 3]; 6] = [[640.0, -7.0, 4.0], [1500.0, -1.0, 7.0], [2030.0, 0.0, 8.0], [2900.0, -5.0, 6.0], [3650.0, -1.0, 8.0], [5050.0, -5.0, 7.0]];
/// How loud one is as it passes at its brightest, RMS, and is as made.
const BAND_LOUD: f32 = 0.068;
const BAND_RAW: f32 = 0.98;
/// A band's light as it is heard at so far: all along its length (its rim crisp, its light dying away behind), each part of it the fainter the farther, in the
/// tube's radii: how loud in all, how loud its highs, which only what is close has; how much of it is ahead (1) or behind (-1).
fn light(rim: f32, long: f32) -> [f32; 3] {
    let [mut e, mut n, mut a] = [0.0f32; 3];
    let mut z = -12.0f32;
    while z <= 12.0 {
        let x = (z - rim) / long;
        let l = if x > 0.0 { (-16.0 * x * x).exp() } else { (1.45 * x).exp() };
        let far = 1.0 + z * z;
        e += l / far;
        n += l / (far * far);
        a += l / far * z / far.sqrt();
        z += 0.3;
    }
    [e, n, a / e.max(1e-9)]
}
impl Whoosh {
    pub(super) fn new(rate: f32, noise: &mut Noise) -> Whoosh {
        Whoosh {
            band: Band::default(),
            most: [1.0; 2],
            own: 1.0,
            notes: [[0.0; 2]; THROAT.len()],
            f: Default::default(),
            air: Default::default(),
            low: Default::default(),
            wall: [Delay::new((0.004 * rate) as usize), Delay::new((0.004 * rate) as usize)],
            torn: [Swell::new(15.0, 0.5, noise), Swell::new(5.5, 0.35, noise)],
            was: [0.0; THROAT.len() + 3],
            live: false,
        }
    }
    pub(super) fn begins(&mut self, b: Band, noise: &mut Noise) {
        self.band = b;
        self.most = [0.0; 2];
        for k in 0..24 {
            let [e, n, _] = light(-1.0 + 0.1 * k as f32 * (1.0 + b.long), b.long);
            self.most = [self.most[0].max(e), self.most[1].max(n)];
        }
        self.own = 0.84 * 1.42f32.powf(noise.share());
        self.notes = std::array::from_fn(|i| {
            let [hz, level, q] = THROAT[i];
            [hz * (0.95 + 0.1 * noise.share()), 2.1 * gain(level + 5.0 * noise.share() - 2.5) * (q / 6.0).sqrt()]
        });
        self.was = [0.0; THROAT.len() + 3];
        self.wall.iter_mut().for_each(Delay::clear);
        self.live = true;
    }
    /// A block of it at the trip's `t`; how much of it is ahead of one.
    fn run(&mut self, t: f32, level: f32, noise: &mut Noise, rate: f32, two: &mut [[f32; BLOCK]; 2]) -> f32 {
        let b = self.band;
        let x = t - b.at;
        let long = BEFORE + AFTER + (1.5 * b.long / b.goes.abs()).min(1.2);
        let [e, n, ahead] = light(b.goes * x, b.long);
        let (loud, near) = ((e / self.most[0]).min(1.0).sqrt(), (n / self.most[1]).min(1.0).sqrt());
        let since = x + BEFORE;
        let ends = smooth(0.0, 0.3, since) * (1.0 - smooth(long - 0.3, long, since)) * level * BAND_LOUD / BAND_RAW * b.bright.powf(0.7);
        // (Coming, whichever way it goes, its pitch is up; going, down.)
        let pitch = self.own * (1.0 - DB.falls * b.goes.signum() * ahead);
        let dt = BLOCK as f32 / rate;
        let tear = (self.torn[0].on(dt, noise) * self.torn[1].on(dt, noise)).max(0.05);
        const M: usize = THROAT.len();
        let mut now = [0.0; M + 3];
        for i in 0..M {
            now[i] = self.notes[i][1] * ends * loud.powf(2.1) * tear;
            self.f[i].iter_mut().for_each(|f| f.tune(self.notes[i][0] * pitch, THROAT[i][2], rate));
        }
        now[M] = 0.42 * ends * loud.powf(1.8) * (0.6 + 0.4 * tear);
        now[M + 1] = 0.2 * ends * near * near * (0.82 + 0.18 * ahead) * tear;
        now[M + 2] = 0.95 * ends * loud * loud;
        self.f[M].iter_mut().for_each(|f| f.tune(1900.0 * pitch, 0.6, rate));
        self.air.iter_mut().flatten().for_each(|f| f.tune(6800.0, 0.71, rate));
        self.low.iter_mut().flatten().for_each(|f| f.tune(190.0 * pitch, 0.71, rate));
        // (The tube's other wall gives it again a moment later, the less late the nearer: the sweep of what passes in a tube.)
        let late = (0.0011 + 0.0017 * (1.0 - near)) * rate;
        for k in 0..BLOCK {
            let u = (k + 1) as f32 / BLOCK as f32;
            let g: [f32; M + 3] = std::array::from_fn(|i| self.was[i] + (now[i] - self.was[i]) * u);
            let both = noise.white();
            for c in 0..2 {
                let x = 1.7 * (0.75 * both + 0.66 * noise.white());
                let mut v = 0.0;
                for i in 0..=M {
                    v += self.f[i][c].run(x)[1] * g[i];
                }
                let ([a, b], [d, e]) = (&mut self.air[c], &mut self.low[c]);
                v += b.run(a.run(x)[2])[2] * g[M + 1] + e.run(d.run(x)[0])[0] * g[M + 2];
                self.wall[c].push(v);
                two[c][k] = (v + 0.38 * self.wall[c].read(late)) * 0.84;
            }
        }
        self.was = now;
        self.live = since < long;
        ahead
    }
}
impl Ride {
    /// The bands of light that pass.
    pub(super) fn pass(&mut self) {
        let (t, n) = (self.t, self.now);
        let walls = |at: f32| n.stars.is_none_or(|s| at < s + MOUTH[0] - 0.3 || at > s + (STARS[0] + 0.25) / n.pace);
        for told in &mut self.bands {
            let Some(b) = *told else { continue };
            if t < b.at - BEFORE {
                continue;
            }
            *told = None;
            // (Late by more than it is heard before it passes, or where the tunnel has no wall, or once all is white: none.)
            if t > b.at || !walls(b.at) || n.white.is_some_and(|w| b.at > w) {
                continue;
            }
            if let Some(w) = self.whooshes.iter_mut().find(|w| !w.live) {
                w.begins(b, &mut self.noise);
            }
        }
        let level = self.levels[2] * gain(DB.bands);
        let wants = self.wants(PARTS.len() + 1);
        for w in self.whooshes.iter_mut().filter(|w| w.live) {
            let ahead = w.run(t, level, &mut self.noise, self.rate, &mut self.two);
            if !wants {
                continue;
            }
            // (Its ring, from where it is seen: ahead, all round as it passes, behind.)
            let side = (1.0 - ahead * ahead).max(0.0).sqrt();
            for (s, x) in [-1.0f32, 1.0].into_iter().zip(&self.two) {
                let e = encode(Vec3::new(s * side, 0.0, ahead), 0.1);
                for n in 0..BLOCK {
                    for (o, e) in self.out.iter_mut().zip(e) {
                        o[n] += e * x[n];
                    }
                }
            }
        }
    }
}
