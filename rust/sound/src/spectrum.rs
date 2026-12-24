//! What a sound is made of by pitch, held or as it goes by, and how alike two stretches of it are (docs/systems/the-sound-mixer.md): how a session looks at a
//! sound it cannot hear. By Fourier's sum, its samples a power of two.
use std::f32::consts::TAU;

/// Bands of pitch, a sixth of an octave each, from `LOWEST` Hz up: to some 17 kHz.
pub const BANDS: usize = 54;
const LOWEST: f32 = 34.0;
/// Samples looked at at once: 85 ms at 48 kHz.
pub const LONG: usize = 4096;
/// dBFS a band is told as, when there is less.
pub const NONE: f32 = -140.0;

/// The middle of a band, Hz.
pub fn hz_of(band: usize) -> f32 {
    LOWEST * 2f32.powf((band as f32 + 0.5) / 6.0)
}
/// Where a pitch lies among the bands, in bands from the lowest's foot.
pub fn at_hz(hz: f32) -> f32 {
    6.0 * (hz / LOWEST).log2()
}

/// Fourier's sum of `re` and `im` in place, as many as a power of two.
pub fn turned(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        // (Each stage's own turns, by doubles: a million samples in, singles would drift.)
        let step = -std::f64::consts::PI / half as f64;
        let turns: Vec<(f32, f32)> = (0..half).map(|k| (step * k as f64).sin_cos()).map(|(s, c)| (c as f32, s as f32)).collect();
        for from in (0..n).step_by(2 * half) {
            for (k, (c, s)) in turns.iter().enumerate() {
                let (a, b) = (from + k, from + k + half);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

/// Tells a stretch of `LONG` samples by its bands.
pub struct Looking {
    window: Vec<f32>,
    /// Each band's sums: which it takes, how much of each.
    bands: Vec<Vec<(usize, f32)>>,
    re: Vec<f32>,
    im: Vec<f32>,
}
impl Looking {
    pub fn new(rate: f32) -> Looking {
        let window: Vec<f32> = (0..LONG).map(|k| 0.5 - 0.5 * (TAU * k as f32 / LONG as f32).cos()).collect();
        let per = rate / LONG as f32;
        let edge = |b: usize| LOWEST * 2f32.powf(b as f32 / 6.0) / per;
        // (A band narrower than a sum is wide takes its share of it.)
        let taken = |b: usize| {
            let (lo, hi) = (edge(b), edge(b + 1).min(LONG as f32 / 2.0));
            ((lo - 0.5).floor().max(1.0) as usize..=(hi + 0.5).ceil() as usize).map(|k| (k, ((k as f32 + 0.5).min(hi) - (k as f32 - 0.5).max(lo)).max(0.0))).filter(|s| s.1 > 0.0 && s.0 < LONG / 2).collect()
        };
        Looking { window, bands: (0..BANDS).map(taken).collect(), re: vec![0.0; LONG], im: vec![0.0; LONG] }
    }
    /// Each band's mean power in it (a sine at its fullest: a half).
    pub fn powers(&mut self, x: impl Iterator<Item = f32>) -> [f32; BANDS] {
        self.im.fill(0.0);
        self.re.fill(0.0);
        for ((o, x), w) in self.re.iter_mut().zip(x).zip(&self.window) {
            *o = x * w;
        }
        turned(&mut self.re, &mut self.im);
        // (A raised cosine keeps 3/8 of the power; each pitch is there twice, above and below none.)
        let by = 2.0 / (LONG as f32 * LONG as f32) / 0.375;
        std::array::from_fn(|b| self.bands[b].iter().map(|(k, share)| share * (self.re[*k].powi(2) + self.im[*k].powi(2))).sum::<f32>() * by)
    }
}
/// dBFS, by mean power.
pub fn level(power: f32) -> f32 {
    if power > 1e-14 { 10.0 * power.log10() } else { NONE }
}

/// So many columns of a sound as it goes by, each its bands' power, the mean of its channels.
pub fn columns(pcm: &[f32], ch: usize, rate: f32, many: usize) -> Vec<[f32; BANDS]> {
    let mut look = Looking::new(rate);
    let long = pcm.len() / ch.max(1);
    (0..many)
        .map(|c| {
            let from = c * long / many.max(1);
            let mut sum = [0.0f32; BANDS];
            for one in 0..ch {
                let p = look.powers(pcm.iter().skip(from * ch + one).step_by(ch).copied().take(LONG));
                sum.iter_mut().zip(p).for_each(|(s, p)| *s += p / ch as f32);
            }
            sum
        })
        .collect()
}
/// Their mean, dBFS.
pub fn held(columns: &[[f32; BANDS]]) -> [f32; BANDS] {
    std::array::from_fn(|b| level(columns.iter().map(|c| c[b]).sum::<f32>() / columns.len().max(1) as f32))
}

/// How alike two stretches of it are at the most, from half a second to half of it apart: 1 where it is played again as it was (a loop), near 0 where all is
/// made anew; and how far apart they are, s. A steady tone is like itself too.
pub fn most_alike(x: &[f32], rate: f32) -> (f32, f32) {
    const BY: usize = 4;
    // (A quarter of its samples say it, its lowest left out: those drift and are like themselves for a while.)
    let mut low = crate::dsp::Biquad::new(crate::dsp::Kind::Low, 0.4 * rate / BY as f32, 0.7, rate);
    let mut high = crate::dsp::Biquad::new(crate::dsp::Kind::High, 150.0, 0.7, rate);
    let x: Vec<f32> = x.iter().map(|v| low.run(high.run(*v))).step_by(BY).collect();
    let (n, first) = (x.len(), (0.5 * rate / BY as f32) as usize);
    if n < 4 * first.max(1) {
        return (0.0, 0.0);
    }
    let long = (2 * n).next_power_of_two();
    let (mut re, mut im) = (x.clone(), vec![0.0; long]);
    re.resize(long, 0.0);
    turned(&mut re, &mut im);
    for (r, i) in re.iter_mut().zip(&mut im) {
        (*r, *i) = (*r * *r + *i * *i, 0.0);
    }
    // (A sum that is even turns back by itself, `long` times over.)
    turned(&mut re, &mut im);
    let mut sums = vec![0.0f64; n + 1];
    for (k, v) in x.iter().enumerate() {
        sums[k + 1] = sums[k] + f64::from(v * v);
    }
    let of = |lag: usize| f64::from(re[lag]) / long as f64 / (sums[n - lag] * (sums[n] - sums[lag])).sqrt().max(1e-12);
    let (lag, most) = (first..n / 2).map(|lag| (lag, of(lag))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    (most.max(0.0) as f32, (lag * BY) as f32 / rate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;
    use crate::dsp::Noise;

    fn noise(seed: u32, seconds: f32) -> Vec<f32> {
        let mut n = Noise::new(seed);
        (0..(seconds * RATE) as usize).map(|_| 0.3 * n.white()).collect()
    }

    /// A tone at half its fullest: its own band has its level, those an octave off nothing of it.
    #[test]
    fn a_tone_is_told_at_its_pitch_as_loud_as_it_is() {
        for hz in [60.0f32, 440.0, 1000.0, 9000.0] {
            let x: Vec<f32> = (0..LONG).map(|k| 0.5 * (TAU * hz * k as f32 / RATE).sin()).collect();
            let p = Looking::new(RATE).powers(x.iter().copied());
            let own = at_hz(hz) as usize;
            let all = level(p.iter().sum());
            assert!((all + 9.0).abs() < 0.5, "{hz} Hz: {all:.1} dBFS in all of them");
            let most = (0..BANDS).max_by(|a, b| p[*a].total_cmp(&p[*b])).unwrap_or(0);
            assert!(most.abs_diff(own) <= 1, "{hz} Hz: in {most}, not {own}");
            assert!(level(p[(own + 6).min(BANDS - 1)]) < all - 40.0 || own + 6 >= BANDS);
        }
        assert!(hz_of(BANDS - 1) < 0.5 * RATE && at_hz(hz_of(20)) - 20.5 < 1e-3);
    }

    #[test]
    fn a_noise_has_all_its_power_among_its_bands() {
        let x = noise(3, 2.0);
        let all = held(&columns(&x, 1, RATE, 40)).iter().map(|l| 10f32.powf(l / 10.0)).sum::<f32>();
        // (Those of it over the last band, a quarter of an even noise, are not told.)
        assert!((level(all) - crate::render::level(&x) + 1.5).abs() < 0.7, "{:.1} of {:.1}", level(all), crate::render::level(&x));
    }

    #[test]
    fn a_loop_is_like_itself_and_what_is_made_anew_is_not() {
        let (once, bar) = (noise(5, 12.0), noise(9, 3.0));
        let looped: Vec<f32> = bar.iter().cycle().copied().take(once.len()).collect();
        let ((made, _), (again, apart)) = (most_alike(&once, RATE), most_alike(&looped, RATE));
        assert!(made < 0.05 && again > 0.98 && (apart - 3.0).abs() < 0.01, "made {made:.3}, looped {again:.3} at {apart:.2} s");
        // (Under other sounds as loud as itself, a loop shows by its share.)
        let under: Vec<f32> = looped.iter().zip(&once).map(|(a, b)| a + b).collect();
        let (part, apart) = most_alike(&under, RATE);
        assert!((0.4..0.6).contains(&part) && (apart - 3.0).abs() < 0.01, "{part:.2} at {apart:.2} s");
        assert_eq!(most_alike(&once[..100], RATE), (0.0, 0.0));
    }
}
