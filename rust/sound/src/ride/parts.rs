//! What is heard once in a ride, each at its moment, as the web's was made from the films' (`web/src/lib/wormhole/sound.ts`): stepping in, the stars closing
//! in, the tube closing round one again, the end. Layers of noise through filters, their pitch, loudness and side told moment by moment, made as they are heard.
use crate::dsp::{Noise, Swell, Swept, smooth};

/// The trip's own moments (`sim::trip`: `LINES`, `ENTRY`, `ARRIVAL`, `MOUTH`, `SLIT`; held to them by a test of desk's), s.
/// The place behind the water, breaking up from the first moment on: all lines, gone; the eye turned into the tunnel from, to.
pub const LINES: [f32; 2] = [1.15, 1.95];
pub const TURNS: [f32; 2] = [0.8, 2.05];
/// The end comes so long before all is white.
pub const COMES: f32 = 2.6;
/// The tunnel's mouth goes by so long after the first star; it closes round one again in so long.
pub const MOUTH: [f32; 2] = [0.4, 1.6];
/// From the first star, at the show's pace: the bands come, the last is lit, the last is gone.
pub const STARS: [f32; 3] = [2.8, 3.5, 4.9];
/// Heard from so long before the first star.
pub const LEAD: f32 = 0.4;
/// s being taken, the end after its white, and the tube's closing are heard.
pub const ENTRY_LONG: f32 = 3.6;
pub const END_LONG: f32 = 3.8;
pub const CLOSE_LONG: f32 = MOUTH[1] + 1.15;
/// s, at the show's pace, the stars are heard from the first.
pub const STARS_LONG: f32 = 5.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    Low,
    Band,
    High,
}
/// A layer of one: through which filter, how narrow, how much its two sides share, torn so many times a second, so deep; at a moment (s of its part's own; the
/// same at the show's pace, for the stars) its pitch, its loudness, its side (-1 left, 1 right).
pub struct Layer {
    pub takes: Takes,
    pub q: f32,
    pub shared: f32,
    pub torn: [f32; 2],
    pub now: fn(f32, f32) -> [f32; 3],
}
const fn low(shared: f32, now: fn(f32, f32) -> [f32; 3]) -> Layer {
    Layer { takes: Takes::Low, q: 0.71, shared, torn: [0.0; 2], now }
}
const fn band(q: f32, shared: f32, now: fn(f32, f32) -> [f32; 3]) -> Layer {
    Layer { takes: Takes::Band, q, shared, torn: [0.0; 2], now }
}
const fn high(shared: f32, now: fn(f32, f32) -> [f32; 3]) -> Layer {
    Layer { takes: Takes::High, q: 0.71, shared, torn: [0.0; 2], now }
}
/// When a part is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Entry,
    Stars,
    Close,
    End,
}
/// Layers made together: how loud at their loudest quarter of a second (RMS, a side; the roar's own is about 0.05), and how loud they are as they are (measured:
/// `each_part_is_as_loud_as_said`).
pub struct Part {
    pub name: &'static str,
    pub when: When,
    pub loud: f32,
    pub raw: f32,
    pub layers: &'static [Layer],
}
/// The share two sides have in common, where none is said: their own 5 to 6 dB under it, as in the clips.
const SHARED: f32 = 0.56;
fn e(x: f32) -> f32 {
    x.exp()
}
fn pull(t: f32) -> f32 {
    e(-((t - 1.32) / if t < 1.32 { 0.5 } else { 0.62 }).powi(2))
}
/// From the side the tunnel is on, till the eye has turned to it.
fn aside(t: f32) -> f32 {
    0.9 * (1.0 - smooth(TURNS[0], TURNS[1], t))
}
fn swell(t: f32) -> f32 {
    smooth(0.1, 1.55, t).powf(1.4) * e(-(t - 1.65).max(0.0) / 0.55) * (1.0 - smooth(ENTRY_LONG - 0.5, ENTRY_LONG, t))
}
fn whoom(t: f32, [from, to]: [f32; 2], k: f32, q: f32, gain: f32) -> [f32; 3] {
    let waver = 1.0 + 0.012 * (std::f32::consts::TAU * (4.2 + 1.3 * k) * t + k).sin();
    let loud = smooth(0.15, 0.75, t).powf(1.2) * (1.0 - smooth(1.12, 1.42, t));
    [(from + (to - from) * smooth(0.25, 0.8, t)) * waver, gain * (q / 6.0).sqrt() * loud, -0.9 + 1.65 * smooth(0.3, 1.15, t)]
}
/// The place torn into lines: drawn out harder and harder, let go of as the tunnel has one.
fn torn(t: f32) -> f32 {
    smooth(-0.2, 0.95 * LINES[0], t).powf(1.4) * (1.0 - smooth(LINES[0], LINES[1] + 0.1, t))
}
fn blow_in(t: f32) -> f32 {
    let x = t - LINES[0] + 0.05;
    smooth(0.0, 0.06, x) * e(-x.max(0.0) / 0.42)
}
/// The end's: s after all is white.
fn after(t: f32) -> f32 {
    t - COMES
}
fn rise(t: f32, tau: f32) -> f32 {
    let x = after(t);
    smooth(0.0, 0.5, t) * e(x.min(0.0) / tau) * if x > 0.0 { e(-x / 0.16) } else { 1.0 }
}
fn climb(t: f32) -> f32 {
    (t / COMES).clamp(0.0, 1.0).powf(1.7)
}
fn blow(t: f32, up: f32, down: f32) -> f32 {
    let x = after(t);
    if x < 0.0 { 0.0 } else { smooth(0.0, up, x) * e(-(x - up).max(0.0) / down) * (1.0 - smooth(END_LONG - 0.6, END_LONG, x)) }
}
fn floods(t: f32) -> f32 {
    let x = after(t);
    if x < 0.0 { smooth(0.4, COMES, t).powf(2.2) } else { e(-x / 0.06) }
}
/// The stars': s after the tunnel's mouth goes by.
fn dark(t: f32) -> f32 {
    let x = t - LEAD - MOUTH[0];
    smooth(-0.14, 0.05, x) * e(-(x - 0.1).max(0.0) / 0.3)
}
fn sizzle(s: f32) -> f32 {
    smooth(0.6, 1.4, s) * (0.85 + 0.15 * smooth(1.4, STARS[1], s)) * (1.0 - smooth(STARS[2] - 0.45, STARS[2] + 0.2, s))
}
fn hum(s: f32) -> f32 {
    smooth(0.2, 0.9, s) * (1.0 - smooth(STARS[2] - 0.5, STARS[2] + 0.3, s))
}
fn rushes(s: f32) -> f32 {
    smooth(3.7, 4.75, s).powi(2) * (1.0 - smooth(4.82, 4.98, s))
}
fn swish(s: f32) -> f32 {
    let x = s - STARS[2] + 0.02;
    smooth(0.0, 0.03, x) * (1.0 - smooth(0.08, 0.26, x))
}
fn sweep(t: f32) -> f32 {
    smooth(0.0, 0.85 * MOUTH[1], t).powf(1.6) * e(-(t - 0.9 * MOUTH[1]).max(0.0) / 0.22)
}

pub const PARTS: &[Part] = &[
    // The place behind the water torn into lines, no flash: they rise as they are drawn out and thin as they go; the pull into the tunnel from the side it is on; a
    // swell under it all.
    Part {
        name: "the tearing",
        when: When::Entry,
        loud: 0.1,
        raw: 0.150,
        layers: &[
            high(0.3, |t, _| [3800.0 + 1800.0 * smooth(0.0, LINES[0], t), 0.05 * torn(t), 0.0]),
            band(0.8, SHARED, |t, _| [650.0 * 5f32.powf(smooth(0.0, LINES[0], t)), 0.13 * torn(t), 0.0]),
            Layer {
                takes: Takes::Band,
                q: 2.2,
                shared: 0.2,
                torn: [24.0, 0.75],
                now: |t, _| [2300.0 + 2500.0 * smooth(0.0, LINES[0], t) - 2100.0 * smooth(LINES[0], LINES[1], t), 0.13 * torn(t), 0.0],
            },
            band(1.5, SHARED, |t, _| [320.0 + 1500.0 * smooth(0.3, 1.4, t) - 900.0 * smooth(1.5, 3.0, t), 0.3 * pull(t), aside(t)]),
            band(5.0, SHARED, |t, _| [700.0 + 1500.0 * smooth(0.4, 1.5, t) - 700.0 * smooth(1.5, 2.8, t), 0.16 * pull(t), aside(t)]),
            low(0.9, |t, _| [95.0, 1.5 * swell(t), 0.0]),
            band(1.1, 0.7, |t, _| [230.0 + 90.0 * swell(t), 0.22 * swell(t), 0.0]),
        ],
    },
    // Low notes wavering, two drawing together, going by from left to right.
    Part {
        name: "the whoom",
        when: When::Entry,
        loud: 0.08,
        raw: 0.111,
        layers: &[
            band(10.0, 0.5, |t, _| whoom(t, [410.0, 305.0], 0.0, 10.0, 1.0)),
            band(10.0, 0.5, |t, _| whoom(t, [255.0, 288.0], 1.0, 10.0, 0.9)),
            band(1.4, 0.5, |t, _| whoom(t, [330.0, 330.0], 2.0, 1.4, 0.8)),
            band(7.0, 0.5, |t, _| whoom(t, [820.0, 765.0], 3.0, 7.0, 0.22)),
        ],
    },
    // The deep swell as the tunnel opens.
    Part {
        name: "the deep swell",
        when: When::Entry,
        loud: 0.09,
        raw: 0.046,
        layers: &[low(0.95, |t, _| [62.0, smooth(1.05, 1.7, t) * e(-(t - 1.9).max(0.0) / 0.45) * (1.0 - smooth(ENTRY_LONG - 0.4, ENTRY_LONG, t)), 0.0])],
    },
    // The punch as the tunnel has one, and the rush that pulls one in.
    Part {
        name: "the blow",
        when: When::Entry,
        loud: 0.1,
        raw: 0.054,
        layers: &[low(0.95, |t, _| [80.0 - 35.0 * smooth(LINES[0], LINES[0] + 0.5, t), blow_in(t), 0.0]), band(1.2, 0.8, |t, _| [180.0 - 70.0 * smooth(LINES[0], LINES[0] + 0.4, t), 0.45 * blow_in(t), 0.0])],
    },
    Part {
        name: "the rush in",
        when: When::Entry,
        loud: 0.06,
        raw: 0.431,
        layers: &[band(0.8, 0.5, |t, _| [200.0 * 17f32.powf(smooth(0.0, LINES[0], t)), smooth(0.0, 0.85, t).powf(1.3) * (1.0 - smooth(1.0, 1.45, t)), 0.0])],
    },
    // The stars: into the dark as the tunnel's mouth goes by; their sizzle, a hum under it; the bands rushing in over the last of them, the swish as it goes.
    Part {
        name: "into the dark",
        when: When::Stars,
        loud: 0.08,
        raw: 0.087,
        layers: &[low(0.85, |t, _| [150.0 - 70.0 * smooth(0.0, 0.6, t - LEAD - MOUTH[0]), dark(t), 0.0]), band(1.1, 0.7, |t, _| [200.0, 0.3 * dark(t), 0.0])],
    },
    Part {
        name: "the stars' breath",
        when: When::Stars,
        loud: 0.026,
        raw: 0.467,
        layers: &[band(0.9, 0.4, |_, s| [3600.0 + 2400.0 * smooth(0.1, 1.0, s), smooth(0.1, 0.75, s) * (1.0 - smooth(0.7, 1.05, s)), 0.0])],
    },
    Part {
        name: "the stars' sizzle",
        when: When::Stars,
        loud: 0.024,
        raw: 0.533,
        layers: &[band(0.9, 0.4, |_, s| [5000.0, sizzle(s), 0.0]), band(1.3, 0.3, |_, s| [10_500.0, 0.15 * sizzle(s) * smooth(0.7, 1.3, s), 0.0])],
    },
    Part {
        name: "the stars' hum",
        when: When::Stars,
        loud: 0.018,
        raw: 0.086,
        layers: &[band(2.2, 0.85, |_, s| [118.0, hum(s), 0.0]), band(3.0, 0.85, |_, s| [92.0, 0.7 * hum(s), 0.0])],
    },
    Part {
        name: "the bands' rush",
        when: When::Stars,
        loud: 0.055,
        raw: 0.459,
        layers: &[
            band(0.9, 0.45, |_, s| [1000.0 * 3.5f32.powf(smooth(3.7, 4.85, s)), rushes(s), 0.0]),
            band(2.5, 0.35, |_, s| [1600.0 * 2.6f32.powf(smooth(3.8, 4.85, s)), 0.5 * rushes(s), 0.0]),
        ],
    },
    Part {
        name: "the last star",
        when: When::Stars,
        loud: 0.03,
        raw: 0.245,
        layers: &[band(3.0, 0.4, |_, s| [9500.0 * (6500.0f32 / 9500.0).powf(smooth(4.88, 5.1, s)), swish(s), 0.0]), band(4.0, 0.4, |_, s| [4100.0, 0.5 * swish(s), 0.0])],
    },
    // The tube closing round one again: the clouds swept together, high to low; a soft blow as it is round.
    Part {
        name: "the closing sweep",
        when: When::Close,
        loud: 0.06,
        raw: 0.319,
        layers: &[
            band(1.0, 0.4, |t, _| [5200.0 * 0.25f32.powf(smooth(0.0, MOUTH[1], t)), sweep(t), 0.0]),
            band(3.0, 0.3, |t, _| [7000.0 * (2.0f32 / 7.0).powf(smooth(0.1, MOUTH[1], t)), 0.35 * sweep(t), 0.0]),
        ],
    },
    Part {
        name: "the tube round again",
        when: When::Close,
        loud: 0.05,
        raw: 0.054,
        layers: &[low(0.85, |t, _| [120.0, smooth(-0.12, 0.02, t - MOUTH[1]) * e(-(t - MOUTH[1]).max(0.0) / 0.3), 0.0])],
    },
    // The end: the roar drawn up as its light nears; as all is white the low blow, its air falling away.
    Part {
        name: "the end",
        when: When::End,
        loud: 0.115,
        raw: 0.280,
        layers: &[
            band(1.4, SHARED, |t, _| [260.0 * 9f32.powf(climb(t)), 0.2 * rise(t, 0.75), 0.0]),
            band(6.0, SHARED, |t, _| [420.0 * 7f32.powf(climb(t)), 0.17 * rise(t, 0.6), 0.0]),
            high(0.25, |t, _| [5600.0, 0.034 * rise(t, 0.3), 0.0]),
            low(0.9, |t, _| [130.0 - 45.0 * smooth(0.0, 1.2, after(t)), 3.6 * blow(t, 0.09, 0.62), 0.0]),
            band(0.9, 0.6, |t, _| [420.0 - 170.0 * smooth(0.0, 1.0, after(t)), 0.95 * blow(t, 0.03, 0.42), 0.0]),
            band(0.7, 0.35, |t, _| [2600.0 * e(-0.8 * after(t).max(0.0)), 0.23 * blow(t, 0.02, 0.36), 0.0]),
            high(0.25, |t, _| [5200.0, 0.038 * blow(t, 0.02, 0.2), 0.0]),
        ],
    },
    // The rush as its light floods the view, the deep swelling under it.
    Part {
        name: "the light's rush",
        when: When::End,
        loud: 0.07,
        raw: 0.548,
        layers: &[band(0.7, 0.45, |t, _| [300.0 * 15f32.powf(smooth(0.4, COMES, t)), floods(t), 0.0]), low(0.9, |t, _| [70.0, 0.8 * floods(t), 0.0])],
    },
    // As all is white: a deep thump at once, a crack over it.
    Part { name: "the thump", when: When::End, loud: 0.17, raw: 0.040, layers: &[low(0.95, |t, _| [60.0 - 20.0 * smooth(0.0, 0.8, after(t)), struck(t, 0.015, 0.7), 0.0])] },
    Part { name: "the crack", when: When::End, loud: 0.06, raw: 0.606, layers: &[high(0.3, |t, _| [1800.0, struck(t, 0.004, 0.22), 0.0])] },
];
fn struck(t: f32, up: f32, down: f32) -> f32 {
    let x = after(t);
    if x < 0.0 { 0.0 } else { smooth(0.0, up, x) * e(-x / down) }
}

/// One layer as it plays: each side's two filters, how loud it was, how it is torn.
#[derive(Clone, Copy, Debug)]
pub struct Playing {
    f: [[Swept; 2]; 2],
    gain: f32,
    torn: Swell,
}
impl Playing {
    pub fn new(noise: &mut Noise, l: &Layer) -> Playing {
        Playing { f: Default::default(), gain: 0.0, torn: Swell::new(l.torn[0], l.torn[1], noise) }
    }
    /// A block of it into two sides, `k` times as loud as it is; its side now (none: nothing is heard of it).
    pub fn run(&mut self, l: &Layer, (t, show): (f32, f32), k: f32, noise: &mut Noise, rate: f32, sides: &mut [[f32; crate::BLOCK]; 2]) -> Option<f32> {
        let [hz, gain, pan] = (l.now)(t, show);
        let was = self.gain;
        self.gain = gain * k * if l.torn[0] > 0.0 { self.torn.on(crate::BLOCK as f32 / rate, noise).max(0.0) } else { 1.0 };
        if was < 3e-5 && self.gain < 3e-5 {
            return None;
        }
        self.f.iter_mut().flatten().for_each(|f| f.tune(hz, l.q, rate));
        let (own, both) = ((1.0 - l.shared).sqrt() * 1.7, l.shared.sqrt() * 1.7);
        for n in 0..crate::BLOCK {
            let g = was + (self.gain - was) * (n + 1) as f32 / crate::BLOCK as f32;
            let m = both * noise.white();
            for (f, side) in self.f.iter_mut().zip(sides.iter_mut()) {
                let v = f[0].run(m + own * noise.white());
                // (Two in a row where an edge has to be steep.)
                side[n] = g * match l.takes {
                    Takes::Low => f[1].run(v[0])[0],
                    Takes::Band => v[1],
                    Takes::High => f[1].run(v[2])[2],
                };
            }
        }
        Some(pan)
    }
}
