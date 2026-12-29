//! How moving air comes and goes (docs/systems/the-lands-voices.md): great eddies that break into lesser ones, those into lesser still, each half as long and some four fifths
//! as strong (Kolmogorov's cascade). A wind is no even hiss swelling to a slow beat: it buffets at every pace at once, now still for a while, now torn.
use crate::dsp::{Biquad, Kind, Noise, even, smooth};

/// So many sizes of eddy, each twice as quick as the one before.
const SIZES: usize = 6;
/// How strong each is beside the one twice as long: the cube root of a half.
const WEAKER: f32 = 0.793_7;

/// One size: what it goes from and to, how far on its way it is.
#[derive(Clone, Copy, Debug, Default)]
struct Eddy {
    from: f32,
    to: f32,
    on: f32,
    by: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Eddies {
    each: [Eddy; SIZES],
    /// The slowest's pace, Hz.
    slowest: f32,
    /// What makes the whole stray by 1.
    even: f32,
}
impl Eddies {
    /// From so slow (Hz) up, over `SIZES` octaves.
    pub fn new(slowest: f32, noise: &mut Noise) -> Eddies {
        // (Between two draws of -1 to 1 a smooth way strays by 0.5 in the mean of it: 1/3 times 0.743.)
        let power: f32 = (0..SIZES).map(|k| WEAKER.powi(2 * k as i32)).sum::<f32>() / 3.0 * 0.743;
        let each = std::array::from_fn(|_| Eddy { from: noise.white(), to: noise.white(), on: noise.share(), by: 0.7 + 0.6 * noise.share() });
        Eddies { each, slowest, even: 1.0 / power.sqrt() }
    }
    /// So many seconds on: how far it strays now, by 1 as a rule, either way.
    pub fn on(&mut self, dt: f32, noise: &mut Noise) -> f32 {
        let (mut sum, mut strong, mut hz) = (0.0, 1.0, self.slowest);
        for e in &mut self.each {
            e.on += dt * hz * e.by;
            if e.on >= 1.0 {
                *e = Eddy { from: e.to, to: noise.white(), on: (e.on - 1.0).min(0.99), by: 0.7 + 0.6 * noise.share() };
            }
            sum += strong * (e.from + (e.to - e.from) * e.on * e.on * (3.0 - 2.0 * e.on));
            (strong, hz) = (strong * WEAKER, 2.0 * hz);
        }
        sum * self.even
    }
}
/// What an air that strays so far is multiplied by, `deep` how much: never under nothing, in bursts, as loud in the mean of its power as if it were still.
pub fn torn(strays: f32, deep: f32) -> f32 {
    (deep * strays - deep * deep).exp()
}

/// Three parts of a water, each tumbling by itself: how loud each is as a block ends, that it may go there evenly over the next.
#[derive(Clone, Copy, Debug)]
pub struct Tumbling {
    each: [Eddies; 3],
    was: [f32; 3],
}
impl Tumbling {
    /// Each from its slowest pace, Hz.
    pub fn new(slowest: [f32; 3], noise: &mut Noise) -> Tumbling {
        Tumbling { each: slowest.map(|hz| Eddies::new(hz, noise)), was: [1.0; 3] }
    }
    /// So long on, s, each so deep: from what to what each goes.
    pub fn on(&mut self, dt: f32, deep: [f32; 3], noise: &mut Noise) -> [[f32; 2]; 3] {
        std::array::from_fn(|k| {
            let to = torn(self.each[k].on(dt, noise), deep[k]);
            [std::mem::replace(&mut self.was[k], to), to]
        })
    }
}
/// Between the two ends of a block, `u` of the way.
#[inline]
pub fn along([from, to]: [f32; 2], u: f32) -> f32 {
    from + (to - from) * u
}

/// What the wind sounds of over open land and at one's ears, from the deepest: its buffets, its body, the air it tears, its hiss. Each a band whose middle (Hz) climbs with
/// its speed (m/s), so narrow, so loud beside the body, louder still as it blows harder (dB a doubling over 6 m/s); its slowest eddies' pace (Hz) and how deep they cut.
struct Part {
    hz: (f32, f32),
    q: f32,
    db: f32,
    more: f32,
    slowest: f32,
    deep: f32,
}
const PARTS: [Part; 4] = [
    Part { hz: (42.0, 4.0), q: 0.55, db: 1.0, more: 0.0, slowest: 0.35, deep: 0.5 },
    Part { hz: (105.0, 17.0), q: 0.5, db: 0.0, more: 0.0, slowest: 0.55, deep: 0.38 },
    Part { hz: (330.0, 48.0), q: 0.5, db: -9.0, more: 1.5, slowest: 0.9, deep: 0.42 },
    Part { hz: (1300.0, 130.0), q: 0.4, db: -22.0, more: 2.5, slowest: 1.4, deep: 0.45 },
];
/// What all of them follow together: the great eddies' pace, Hz, and how deep.
const ALL: (f32, f32) = (0.11, 0.22);
/// Round edges in a strong wind it whistles: how narrow, how far its pitch strays with the air (octaves).
const WHISTLES: f32 = 11.0;
const STRAYS: f32 = 0.16;
/// What brings it to the nominal level at its mean speed.
const LEVEL: f32 = 0.09;
/// Over so many Hz, and so many more each m/s, there is less and less of it: at some twice its body's pitch it is a hiss no longer, but a breath.
const FALLS: (f32, f32) = (700.0, 90.0);

/// The wind over the land: no hiss, but air that buffets and tears at every pace at once, its pitches climbing with its speed; a whistle round edges in a strong one; its gusts
/// as they go by, or, told of none, those any wind has.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub speed: f32,
    /// The gust now, times that; none told, 0.
    pub passing: f32,
    follows: f32,
    noise: Noise,
    all: Eddies,
    each: [Eddies; PARTS.len()],
    bands: [Biquad; PARTS.len()],
    was: [f32; PARTS.len()],
    falls: Biquad,
    edge: [Biquad; 2],
    whistled: f32,
}
impl Wind {
    pub fn new(seed: u32, speed: f32) -> Wind {
        let mut noise = Noise::new(seed);
        noise.white();
        let all = Eddies::new(ALL.0, &mut noise);
        let each = std::array::from_fn(|k| Eddies::new(PARTS[k].slowest, &mut noise));
        Wind {
            speed,
            passing: 0.0,
            follows: 1.0,
            noise,
            all,
            each,
            bands: Default::default(),
            was: [0.0; PARTS.len()],
            falls: Biquad::default(),
            edge: Default::default(),
            whistled: 0.0,
        }
    }
    pub(crate) fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let long = out.len() as f32;
        let dt = long / rate;
        self.follows += (if self.passing > 0.0 { self.passing } else { 1.0 } - self.follows) * (6.0 * dt).min(1.0);
        let together = self.all.on(dt, &mut self.noise);
        // (Told of a gust, its own great swells are less.)
        let deep = if self.passing > 0.0 { 0.6 * ALL.1 } else { ALL.1 };
        let v = self.speed.max(0.0) * self.follows * (0.5 * deep * together).exp();
        // (Its level is by its mean speed; a gust's own rise is here.)
        let swell = LEVEL * self.follows.max(0.0).powf(1.6) * torn(together, deep);
        let mut now = [0.0; PARTS.len()];
        for (k, p) in PARTS.iter().enumerate() {
            let strays = self.each[k].on(dt, &mut self.noise);
            let hz = p.hz.0 + p.hz.1 * v;
            self.bands[k].set(Kind::Band, hz * (0.25 * p.deep * strays).exp(), p.q, rate);
            let db = p.db + p.more * (v.max(1.0) / 6.0).log2();
            now[k] = swell * torn(strays, p.deep) * crate::dsp::gain(db) * even(hz, p.q, rate);
        }
        self.falls.set(Kind::Low, FALLS.0 + FALLS.1 * v, 0.5, rate);
        let strays = self.each[2].on(0.0, &mut self.noise);
        let edge = (470.0 + 45.0 * v) * (STRAYS * strays).exp2();
        for (e, k) in self.edge.iter_mut().zip([1.0, 1.62]) {
            e.set(Kind::Band, k * edge, WHISTLES, rate);
        }
        // (It comes with a buffet and goes with it.)
        let whistle = 0.32 * smooth(8.0, 22.0, v) * swell * torn(strays, 0.7) * even(edge, WHISTLES, rate);
        let (was, whistled) = (std::mem::replace(&mut self.was, now), std::mem::replace(&mut self.whistled, whistle));
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / long;
            let x = self.noise.white();
            let mut y = 0.0;
            for k in 0..PARTS.len() {
                y += self.bands[k].run(x * (was[k] + (now[k] - was[k]) * t));
            }
            let mut y = self.falls.run(y);
            if whistle > 0.0 || whistled > 0.0 {
                let x = x * (whistled + (whistle - whistled) * t);
                y += self.edge[0].run(x) + 0.35 * self.edge[1].run(x);
            }
            *o = y;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_strays_by_one_is_as_loud_as_a_still_air_and_goes_at_every_pace() {
        let mut noise = Noise::new(5);
        let mut e = Eddies::new(0.3, &mut noise);
        let x: Vec<f32> = (0..200_000).map(|_| e.on(0.0027, &mut noise)).collect();
        let n = x.len() as f32;
        let mean = |f: &dyn Fn(f32) -> f32| x.iter().map(|v| f(*v)).sum::<f32>() / n;
        let (at, strays, loud) = (mean(&|v| v), mean(&|v| v * v).sqrt(), mean(&|v| torn(v, 0.5).powi(2)));
        // (How much it changes over so long: more and more, no pace of its own.)
        let over = |k: usize| (x.windows(k + 1).map(|w| (w[k] - w[0]).powi(2)).sum::<f32>() / n).sqrt();
        println!("mean {at:.2}, strays {strays:.2}, power {loud:.2}; over 0.03 s {:.2}, 0.1 {:.2}, 0.4 {:.2}, 1.5 {:.2}", over(11), over(37), over(148), over(555));
        assert!(at.abs() < 0.12 && (0.85..1.15).contains(&strays) && (0.75..1.25).contains(&loud));
        assert!(over(37) > 1.25 * over(11) && over(148) > 1.2 * over(37) && over(555) > 1.15 * over(148));
    }
}
