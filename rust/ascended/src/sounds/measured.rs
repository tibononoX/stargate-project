//! What comes out, measured as others do: its loudness (LUFS, its true peak), what it is made of by pitch, held and as it goes by, and the checks one makes
//! of it without hearing it (a gap, a click, a loop, one side against the other). As it plays, and of a stretch heard with no device.
use std::collections::VecDeque;

use base::jobs::{Asked, Need, Pool, State};
use sound::ears::Ears;
use sound::meter::{Loud, Meter};
use sound::render::{channel, level, longest_gap, worst_click};
use sound::spectrum::{BANDS, LONG, Looking, at_hz, held, level as told_level, most_alike};

/// s of it kept, to be looked at and checked; columns of its picture a second; how often it is checked, s.
pub const KEPT: usize = 20;
pub const COLUMNS: usize = 20;
const CHECKED: usize = 20;

/// What is checked of a stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Checks {
    /// Of so many seconds.
    pub over: f32,
    /// The longest silence in it, s.
    pub gap: f32,
    /// The biggest jump between two samples, dB over its mean one.
    pub click: f32,
    /// How alike two stretches of it are at the most, 0 to 1, how far apart, s.
    pub alike: (f32, f32),
    /// dB its left is louder than its right.
    pub left: f32,
}
impl Checks {
    pub fn of(pcm: &[f32], ch: usize, rate: f32) -> Checks {
        let ch = ch.max(1);
        let most: Vec<f32> = pcm.chunks_exact(ch).map(|f| f.iter().fold(0.0f32, |a, v| a.max(v.abs()))).collect();
        let sum: Vec<f32> = pcm.chunks_exact(ch).map(|f| f.iter().sum()).collect();
        let each: Vec<Vec<f32>> = (0..ch).map(|c| channel(pcm, ch, c)).filter(|x| level(x) > -100.0).collect();
        let sides = [0, 1].map(|c| if ch > 1 { level(&channel(pcm, ch, c)) } else { 0.0 });
        Checks {
            over: most.len() as f32 / rate,
            gap: longest_gap(&most, rate),
            click: each.iter().map(|x| worst_click(x)).fold(0.0, f32::max),
            alike: most_alike(&sum, rate),
            left: sides[0] - sides[1],
        }
    }
    pub fn said(&self) -> String {
        format!(
            "over {:.0} s: longest gap {:.2} s; worst click {:.0} dB over its mean step; most alike {:.2}, {:.1} s apart; left {:+.1} dB against right",
            self.over, self.gap, self.click, self.alike.0, self.alike.1, self.left
        )
    }
}
/// A loudness in words.
pub fn said(m: Loud) -> String {
    format!("{} LUFS in all, {} LU from its quiet to its loud, true peak {} dBFS", figure(m.whole), figure(m.range), figure(m.peak))
}
pub fn figure(v: f32) -> String {
    if v.is_finite() && v > -120.0 { format!("{v:.1}") } else { "–".into() }
}
/// Its levels by octave, dBFS, from 63 Hz to 16 kHz: a shape one can read.
pub fn octaves(held: &[f32; BANDS]) -> [(f32, f32); 9] {
    std::array::from_fn(|k| {
        let hz = 62.5 * 2f32.powi(k as i32);
        let first = (at_hz(hz) - 3.0).round().max(0.0) as usize;
        let power: f32 = held[first.min(BANDS)..(first + 6).min(BANDS)].iter().map(|l| 10f32.powf(l / 10.0)).sum();
        (hz, told_level(power))
    })
}
pub fn hz(f: f32) -> String {
    if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.0} kHz", f / 1000.0) }
}
pub fn octaves_said(held: &[f32; BANDS]) -> String {
    octaves(held).iter().map(|(f, l)| format!("{} {}", hz(*f), l.round())).collect::<Vec<_>>().join(", ")
}

/// What comes out, as it plays.
pub struct Measured {
    meter: Meter,
    ch: usize,
    rate: f32,
    last: VecDeque<f32>,
    looking: Looking,
    /// Samples since the last column.
    owed: usize,
    pub columns: VecDeque<[f32; BANDS]>,
    /// How many there were in all.
    pub drawn: usize,
    /// Over 0.4 s, over 3 s, in all; how many steps of the meter there were then.
    pub loud: Option<(f32, f32, Loud)>,
    told: usize,
    pub checks: Option<Checks>,
    checking: Option<Asked<Checks>>,
    checked: usize,
}
impl Measured {
    pub fn new(ears: Ears, rate: f32) -> Measured {
        let last = VecDeque::with_capacity(KEPT * rate as usize * ears.channels());
        Measured {
            meter: Meter::new(ears, rate),
            ch: ears.channels(),
            rate,
            last,
            looking: Looking::new(rate),
            owed: 0,
            columns: VecDeque::new(),
            drawn: 0,
            loud: None,
            told: 0,
            checks: None,
            checking: None,
            checked: 0,
        }
    }
    /// Whether it is made for these.
    pub fn fits(&self, ears: Ears, rate: f32) -> bool {
        self.ch == ears.channels() && self.rate == rate
    }
    pub fn hear(&mut self, pcm: &[f32]) {
        self.meter.hear(pcm);
        let every = self.rate as usize / COLUMNS;
        for some in pcm.chunks(every * self.ch) {
            let most = KEPT * self.rate as usize * self.ch;
            let over = (self.last.len() + some.len()).saturating_sub(most);
            self.last.drain(..over);
            self.last.extend(some);
            self.owed += some.len() / self.ch;
            if self.owed >= every && self.last.len() >= LONG * self.ch {
                self.owed -= every;
                self.column();
            }
        }
        // (Its loudness told ten times a second: as often as the meter has a step more.)
        if self.meter.steps() > self.told {
            self.told = self.meter.steps();
            let (moment, short) = self.meter.now();
            self.loud = Some((moment, short, self.meter.all()));
        }
    }
    /// Heard by other numbers from here on: its loudness told anew, its picture going on.
    pub fn begins(&mut self, ears: Ears) {
        (self.meter, self.told, self.loud, self.checked) = (Meter::new(ears, self.rate), 0, None, 0);
    }
    fn column(&mut self) {
        let from = self.last.len() - LONG * self.ch;
        let mut sum = [0.0f32; BANDS];
        for c in 0..self.ch {
            let p = self.looking.powers(self.last.iter().skip(from + c).step_by(self.ch).copied());
            sum.iter_mut().zip(p).for_each(|(s, p)| *s += p / self.ch as f32);
        }
        if self.columns.len() == KEPT * COLUMNS {
            self.columns.pop_front();
        }
        self.columns.push_back(sum);
        self.drawn += 1;
    }
    /// Its mean by pitch over its last seconds, dBFS.
    pub fn held(&self, seconds: f64) -> Option<[f32; BANDS]> {
        let n = ((seconds * COLUMNS as f64) as usize).clamp(1, self.columns.len().max(1));
        let some: Vec<_> = self.columns.iter().rev().take(n).copied().collect();
        (!some.is_empty()).then(|| held(&some))
    }
    /// Checked again every two seconds, beside the window.
    pub fn check(&mut self, pool: &Pool) {
        match self.checking.as_mut().map(Asked::take) {
            Some(State::Waiting) => return,
            Some(State::Done(c)) => (self.checks, self.checking) = (Some(c), None),
            Some(State::Failed) => self.checking = None,
            None => {}
        }
        if self.meter.steps() >= self.checked + CHECKED {
            self.checked = self.meter.steps();
            let (pcm, ch, rate) = (self.last.iter().copied().collect::<Vec<f32>>(), self.ch, self.rate);
            self.checking = Some(pool.ask(Need::Ahead, move |_| Checks::of(&pcm, ch, rate)));
        }
    }
    /// All of it in words, for a session.
    pub fn told(&self, seconds: f64) -> String {
        let mut out = String::new();
        if let Some((moment, short, all)) = self.loud {
            out += &format!("\ncomes out at {} LUFS over 0.4 s, {} over 3 s; {}", figure(moment), figure(short), said(all));
        }
        if let Some(h) = self.held(seconds) {
            out += &format!("\nby octave, dBFS: {}", octaves_said(&h));
        }
        self.checks.iter().for_each(|c| out += &format!("\nchecked {}", c.said()));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sound::RATE;
    use sound::ears::HEADS;

    /// A tone of 1 kHz at a known level, the left ear's 6 dB over the right's.
    fn tone(seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE) as usize).map(|k| 0.1 * (std::f32::consts::TAU * 1000.0 * k as f32 / RATE).sin()).flat_map(|v| [v, 0.5 * v]).collect()
    }

    #[test]
    fn a_known_tone_is_told_as_it_is() {
        let mut m = Measured::new(Ears::Headphones(HEADS[1]), RATE);
        for some in tone(5.0).chunks(1777 * 2) {
            m.hear(some);
        }
        // (A stereo tone of 1 kHz: its two sides' powers summed, no weighing at its pitch: BS.1770. 0.1 is -23 dB by power, a half of it 6 less.)
        let (moment, short, all) = m.loud.unwrap_or_else(|| panic!("nothing told"));
        let want = 10.0 * (0.005f32 + 0.00125).log10();
        assert!([moment, short, all.whole].iter().all(|l| (l - want).abs() < 0.15), "{moment} {short} {all:?}, not {want}");
        assert!((all.peak + 20.0).abs() < 0.1, "{all:?}");
        let held = m.held(3.0).unwrap_or_else(|| panic!("no column"));
        let o = octaves(&held);
        assert!((0..9).filter(|k| *k != 4).all(|k| o[k].1 < o[4].1 - 30.0), "{o:?}");
        assert!((o[4].1 - (want - 3.0)).abs() < 0.5, "{o:?}: the mean of its sides");
        assert_eq!(m.drawn, m.columns.len());
        let c = Checks::of(&tone(3.0), 2, RATE);
        assert!((c.left - 6.0).abs() < 0.1 && c.gap < 0.001 && c.click < 6.0 && c.alike.0 > 0.99, "{c:?}: a tone is like itself");
    }

    #[test]
    fn a_gap_and_a_click_are_found() {
        let mut x = tone(3.0);
        x[2 * 48_000..2 * 60_000].fill(0.0);
        x[2 * 100_000] = 0.9;
        let c = Checks::of(&x, 2, RATE);
        assert!((c.gap - 0.25).abs() < 0.01 && c.click > 30.0, "{c:?}");
    }
}
