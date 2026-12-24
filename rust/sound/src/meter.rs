//! Loudness as others measure it (docs/systems/the-sound-mixer.md): what comes out, in LUFS (ITU-R BS.1770-4, the gates and windows of EBU R 128), how far
//! its quiet stands from its loud (EBU Tech 3342), its true peak. The rules are public: two filters, sums, and a look between the samples.
use crate::ears::{Ears, Layout};

/// Steps a second, each a tenth of a second long: what every window is made of.
const STEPS: f32 = 10.0;
/// Steps in the moment's window (0.4 s) and in the short one (3 s).
const MOMENT: usize = 4;
const SHORT: usize = 30;
/// LUFS under which nothing counts; and so much under the mean of the rest (LU), for the whole and for the range.
pub const SILENT: f32 = -70.0;
const GATE: f32 = -10.0;
const RANGE_GATE: f32 = -20.0;
/// Samples looked at on each side of where one looks between two, and how many looks from one to the next.
pub(crate) const REACH: usize = 6;
pub(crate) const TAPS: usize = 2 * REACH;
pub(crate) const LOOKS: usize = 4;

/// Two poles, two zeros, by doubles: its lowest corner is too low for singles to hold it.
#[derive(Clone, Copy, Debug, Default)]
struct Filter {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}
impl Filter {
    /// What the head adds to the highs: 4 dB over some 1.7 kHz.
    fn head(rate: f64) -> Filter {
        let (k, q) = ((std::f64::consts::PI * 1_681.974_450_955_533 / rate).tan(), 0.707_175_236_955_419_6);
        let high = 10f64.powf(3.999_843_853_973_347 / 20.0);
        let mid = high.powf(0.499_666_774_154_541_6);
        let n = 1.0 + k / q + k * k;
        Filter { b: [(high + mid * k / q + k * k) / n, 2.0 * (k * k - high) / n, (high - mid * k / q + k * k) / n], a: [2.0 * (k * k - 1.0) / n, (1.0 - k / q + k * k) / n], z: [0.0; 2] }
    }
    /// The lows the ear hears less: under some 40 Hz.
    fn lows(rate: f64) -> Filter {
        let (k, q) = ((std::f64::consts::PI * 38.135_470_876_024_44 / rate).tan(), 0.500_327_037_323_877_3);
        let n = 1.0 + k / q + k * k;
        Filter { b: [1.0, -2.0, 1.0], a: [2.0 * (k * k - 1.0) / n, (1.0 - k / q + k * k) / n], z: [0.0; 2] }
    }
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}
struct Channel {
    /// How much it counts: a speaker at one's side more, the deep one not at all.
    counts: f64,
    weigh: [Filter; 2],
    /// Its last samples, twice over, so that they always lie in a row.
    last: [f32; 2 * TAPS],
}
/// Hears what comes out, block after block, and tells how loud it was, all of it or any stretch.
pub struct Meter {
    channels: Vec<Channel>,
    between: [[f32; TAPS]; LOOKS - 1],
    /// The most a peak can stand over the samples round it.
    most: f32,
    at: usize,
    /// The step being heard: its power so far, its samples, its peak; how many samples one is.
    power: f64,
    heard: usize,
    peak: f32,
    long: usize,
    /// Each step's mean power, weighed and summed over the channels; its true peak.
    steps: Vec<f32>,
    peaks: Vec<f32>,
}
/// How loud a stretch was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loud {
    /// LUFS, gated: how loud it is taken to be.
    pub whole: f32,
    /// LU from its quiet (a tenth of it is quieter) to its loud (a twentieth is louder).
    pub range: f32,
    /// LUFS: its loudest 0.4 s and its loudest 3 s.
    pub moment: f32,
    pub short: f32,
    /// dBTP.
    pub peak: f32,
}
fn lufs(power: f64) -> f32 {
    (-0.691 + 10.0 * power.max(1e-20).log10()) as f32
}
fn power(lufs: f32) -> f64 {
    10f64.powf((f64::from(lufs) + 0.691) / 10.0)
}
fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len().max(1) as f64
}
/// Where between two samples the k-th look is: a sine over its angle, under a window.
pub(crate) fn looks() -> [[f32; TAPS]; LOOKS - 1] {
    std::array::from_fn(|k| {
        let off = (k + 1) as f64 / LOOKS as f64;
        let h: [f64; TAPS] = std::array::from_fn(|i| {
            let x = i as f64 - (REACH as f64 - 1.0) - off;
            let a = std::f64::consts::PI * x;
            a.sin() / a * (0.5 * a / REACH as f64).cos().powi(2)
        });
        let sum = h.iter().sum::<f64>();
        h.map(|v| (v / sum) as f32)
    })
}
impl Meter {
    /// For what comes out for `ears`, its channels one after another per sample.
    pub fn new(ears: Ears, rate: f32) -> Meter {
        let speakers: &[(usize, f32)] = match ears {
            Ears::Headphones(_) => Layout::Stereo.speakers(),
            Ears::Speakers(l) => l.speakers(),
        };
        let counts = |c: usize| speakers.iter().find(|s| s.0 == c).map_or(0.0, |s| if (60.0..=120.0).contains(&s.1.abs()) { 1.41 } else { 1.0 });
        let r = f64::from(rate);
        let channels = (0..ears.channels()).map(|c| Channel { counts: counts(c), weigh: [Filter::head(r), Filter::lows(r)], last: [0.0; 2 * TAPS] }).collect();
        let between = looks();
        let most = between.iter().map(|h| h.iter().map(|v| v.abs()).sum::<f32>()).fold(1.0, f32::max);
        Meter { channels, between, most, at: 0, power: 0.0, heard: 0, peak: 0.0, long: (rate / STEPS).round() as usize, steps: Vec::new(), peaks: Vec::new() }
    }
    pub fn hear(&mut self, pcm: &[f32]) {
        let ch = self.channels.len();
        for frame in pcm.chunks_exact(ch) {
            self.at = (self.at + 1) % TAPS;
            for (x, c) in frame.iter().zip(&mut self.channels) {
                (c.last[self.at], c.last[self.at + TAPS]) = (*x, *x);
                if c.counts > 0.0 {
                    let [first, then] = &mut c.weigh;
                    let y = then.run(first.run(f64::from(*x)));
                    self.power += c.counts * y * y;
                }
                self.peak = self.peak.max(x.abs());
                // (Looked at between the samples only where a peak could stand over the step's.)
                let row = &c.last[self.at + 1..self.at + 1 + TAPS];
                if row.iter().fold(0.0f32, |a, v| a.max(v.abs())) * self.most > self.peak {
                    for h in &self.between {
                        self.peak = self.peak.max(h.iter().zip(row).map(|(a, b)| a * b).sum::<f32>().abs());
                    }
                }
            }
            self.heard += 1;
            if self.heard == self.long {
                self.steps.push((self.power / self.long as f64) as f32);
                self.peaks.push(self.peak);
                (self.power, self.heard, self.peak) = (0.0, 0, 0.0);
            }
        }
    }
    /// So many tenths of a second heard: where a stretch begins and ends.
    pub fn steps(&self) -> usize {
        self.steps.len()
    }
    fn windows(&self, (a, b): (usize, usize), wide: usize) -> Vec<f64> {
        self.steps[a..b].windows(wide).map(|w| w.iter().map(|v| f64::from(*v)).sum::<f64>() / wide as f64).collect()
    }
    /// LUFS over the last 0.4 s, and over the last 3 s (what there is of them).
    pub fn now(&self) -> (f32, f32) {
        let over = |n: usize| {
            let s = &self.steps[self.steps.len().saturating_sub(n)..];
            lufs(s.iter().map(|v| f64::from(*v)).sum::<f64>() / s.len().max(1) as f64)
        };
        (over(MOMENT), over(SHORT))
    }
    /// All of it.
    pub fn all(&self) -> Loud {
        self.over(0, self.steps.len())
    }
    /// From one step to another, as if nothing else had been heard.
    pub fn over(&self, from: usize, to: usize) -> Loud {
        let to = to.min(self.steps.len());
        let of = (from.min(to), to);
        let most = |x: &[f64]| lufs(x.iter().copied().fold(0.0, f64::max));
        let (moments, shorts) = (self.windows(of, MOMENT), self.windows(of, SHORT));
        let gated = |x: &[f64], under: f32| {
            let heard: Vec<f64> = x.iter().copied().filter(|p| *p > power(SILENT)).collect();
            let gate = power(lufs(mean(&heard)) + under);
            heard.into_iter().filter(|p| *p > gate).collect::<Vec<f64>>()
        };
        let whole = lufs(mean(&gated(&moments, GATE)));
        let mut spread = gated(&shorts, RANGE_GATE);
        spread.sort_by(f64::total_cmp);
        let at = |share: f64| spread.get(((spread.len().max(1) - 1) as f64 * share).round() as usize).map_or(SILENT, |p| lufs(*p));
        let peak = self.peaks[of.0..of.1].iter().copied().fold(0.0, f32::max);
        Loud { whole, range: at(0.95) - at(0.1), moment: most(&moments), short: most(&shorts), peak: crate::dsp::db(peak) }
    }
}
