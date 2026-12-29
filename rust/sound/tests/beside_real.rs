//! What is made, held to recordings of the real thing (docs/rust-plan/21-the-sound/12-beside-real-recordings.md): its colour by octaves, how it comes and goes, how uneven its grain
//! is. The recordings are not here, only what was measured of them, in the very way it is measured below.
use sound::RATE;
use sound::blown::{Blown, Through, nature};
use sound::clips::Clips;
use sound::flowing::{Flowing, Voice, nature as water};
use sound::made::{Gen, Wind};
use sound::shore::Shore;

const N: usize = 1024;
const HOP: usize = N / 2;
/// The octaves told apart, by their middles: 250 Hz to 8 kHz.
const OCTAVES: usize = 6;

/// What is measured of a sound: each octave beside the loudest, dB; how much its octaves change from one 0.04 s to the next and one 0.17 s to the next, dB; the evenness of
/// its grain at 1, 2 and 4 kHz (3: as even as noise; the more, the more a few of its grains stand out).
#[derive(Debug)]
struct Told {
    colour: [f32; OCTAVES],
    changes: [f32; 2],
    grain: [f32; 3],
}
/// The power of each octave in each short stretch.
fn octaves(x: &[f32]) -> Vec<[f32; OCTAVES]> {
    let window: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos()).collect();
    x.windows(N)
        .step_by(HOP)
        .map(|w| {
            let (mut re, mut im): (Vec<f32>, Vec<f32>) = (w.iter().zip(&window).map(|(a, b)| a * b).collect(), vec![0.0; N]);
            fourier(&mut re, &mut im);
            let mut sums = [0.0; OCTAVES];
            for k in 1..N / 2 {
                let o = (k as f32 * RATE / N as f32 / 250.0 * std::f32::consts::SQRT_2).log2().floor();
                if (0.0..OCTAVES as f32).contains(&o) {
                    sums[o as usize] += re[k] * re[k] + im[k] * im[k];
                }
            }
            sums
        })
        .collect()
}
fn fourier(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    for i in 1..n {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut long = 2;
    while long <= n {
        for k in 0..long / 2 {
            let (s, c) = (-std::f32::consts::TAU * k as f32 / long as f32).sin_cos();
            for i in (k..n).step_by(long) {
                let j = i + long / 2;
                let (r, m) = (re[j] * c - im[j] * s, re[j] * s + im[j] * c);
                (re[j], im[j]) = (re[i] - r, im[i] - m);
                (re[i], im[i]) = (re[i] + r, im[i] + m);
            }
        }
        long *= 2;
    }
}
fn db(x: f32) -> f32 {
    10.0 * (x + 1e-20).log10()
}
fn mean(x: impl ExactSizeIterator<Item = f32>) -> f32 {
    let n = x.len() as f32;
    x.sum::<f32>() / n
}
/// How much an octave changes from one stretch of `n` to the next, about the mean of four of them, dB.
fn changes(all: &[[f32; OCTAVES]], o: usize, n: usize) -> f32 {
    let stretches: Vec<f32> = all.chunks_exact(n).map(|c| db(mean(c.iter().map(|s| s[o])))).collect();
    let fours = stretches.chunks_exact(4).map(|f| {
        let m = mean(f.iter().copied());
        f.iter().map(|v| (v - m).powi(2)).sum::<f32>() / 3.0
    });
    mean(fours.collect::<Vec<_>>().into_iter()).sqrt()
}
/// How uneven what lies near a pitch is within each tenth of a second.
fn grain(x: &[f32], hz: f32) -> f32 {
    let mut b = sound::dsp::Biquad::new(sound::dsp::Kind::Band, hz, 1.4, RATE);
    let y: Vec<f32> = x.iter().map(|v| b.run(*v).powi(2)).collect();
    let parts: Vec<f32> = y.chunks_exact(4800).skip(1).map(|c| mean(c.iter().map(|e| e * e)) / mean(c.iter().copied()).powi(2).max(1e-30)).collect();
    mean(parts.into_iter())
}
fn told(x: &[f32]) -> Told {
    let all = octaves(x);
    let colour: [f32; OCTAVES] = std::array::from_fn(|o| db(mean(all.iter().map(|s| s[o]))));
    let top = colour.iter().copied().fold(f32::MIN, f32::max);
    Told { colour: colour.map(|c| c - top), changes: [4, 16].map(|n| mean((0..OCTAVES).map(|o| changes(&all, o, n)))), grain: [1000.0, 2000.0, 4000.0].map(|hz| grain(x, hz)) }
}

/// So many s of several of them at once, each so loud, as one ear has them.
fn together(seconds: f32, all: Vec<(f32, Gen)>) -> Vec<f32> {
    let clips = Clips::default();
    let mut x = vec![0.0f32; (seconds * RATE) as usize / 128 * 128];
    for (loud, mut g) in all {
        let mut out = [0.0; 128];
        for to in x.chunks_mut(128) {
            g.fill(&mut out, &clips, RATE);
            to.iter_mut().zip(out).for_each(|(t, o)| *t += loud * o);
        }
    }
    x
}
/// The wind's: one on each of four sides. A bank's: the nearest place of it, two more farther along.
fn sides(of: impl Fn(u32) -> Gen) -> Vec<f32> {
    together(20.0, (1..5).map(|k| (0.5, of(77 + 7919 * k))).collect())
}
fn bank(seconds: f32, of: impl Fn(u32, f32) -> Gen) -> Vec<f32> {
    together(seconds, [(0.8, 0.0), (0.42, 0.6), (0.42, 1.3)].iter().enumerate().map(|(k, (loud, late))| (*loud, of(3 + 7919 * k as u32, *late))).collect())
}

/// Each beside what was recorded: the page it is from, its colour, its changes, its grain.
#[test]
fn each_goes_as_the_real_thing_was_recorded_to_go() {
    let blown = |t, v| sides(|s| Gen::Blown(Blown::new(nature(t), s, v, RATE)));
    let river = |much, white| bank(20.0, |s, _| Gen::Flowing(Flowing::new((Voice::Brook, water(Voice::Brook)), s, much, 1.0, RATE).white(white)));
    let beach = |v| bank(54.0, |s, late| Gen::Flowing(Flowing::beach((v, water(v)), (s, 5), 0.6, 9.0, 100.0 - f64::from(late), RATE)));
    let all = [
        // (Two plains, in a wind and in a strong one: freesound 139337, 167684.)
        ("wind over a plain", sides(|s| Gen::Wind(Wind::new(s, 7.0))), Told { colour: [0.0, -3.0, -8.0, -13.0, -20.0, -28.0], changes: [1.2, 1.2], grain: [3.1, 3.1, 3.1] }),
        // (freesound 202989, 523389, 483123; under the reeds' own it is the wind's.)
        ("a pine in a strong wind", blown(Through::Needles, 8.0), Told { colour: [-4.0, -2.0, 0.0, -6.0, -17.0, -25.0], changes: [1.1, 0.7], grain: [3.0, 3.0, 3.1] }),
        ("leaves", blown(Through::BroadLeaves, 6.0), Told { colour: [-3.0, 0.0, -1.0, -3.0, -3.0, -3.0], changes: [1.1, 0.8], grain: [3.1, 3.4, 3.7] }),
        ("reeds", blown(Through::Reeds, 6.0), Told { colour: [f32::NAN, f32::NAN, -6.0, -3.0, -1.0, 0.0], changes: [f32::NAN; 2], grain: [3.9, 4.3, 4.9] }),
        // (freesound 642776, 414906.)
        ("a brook", river(0.1, 0.35), Told { colour: [-15.0, -3.0, 0.0, -1.0, -4.0, -6.0], changes: [1.7, 1.3], grain: [3.3, 3.4, 3.9] }),
        ("a rapid", river(0.5, 0.9), Told { colour: [-13.0, -4.0, 0.0, -3.0, -7.0, -12.0], changes: [2.0, 1.3], grain: [4.3, 5.4, 8.6] }),
        // (freesound 121102, 352356; its great waves lie lower than that beach's small ones.)
        ("shingle", beach(Voice::Shingle), Told { colour: [-7.0, -1.0, 0.0, -2.0, -5.0, -8.0], changes: [1.6, 2.4], grain: [3.7, 4.2, 4.6] }),
        ("sand", beach(Voice::Sand), Told { colour: [f32::NAN, -3.0, 0.0, 0.0, -3.0, -5.0], changes: [1.8, 2.8], grain: [3.5, 3.6, 3.9] }),
        // (freesound 426074: a great surf from afar, before what the way takes. That one hardly comes and goes, many beaches at once; ours is one shore, whose waves are told apart: its colour alone.)
        (
            "a surf afar",
            sides(|s| Gen::Shore(Shore::new((s, 5), 0.8, 9.0, 100.0, RATE))),
            Told { colour: [0.0, -6.0, -9.0, -13.0, -17.0, -24.0], changes: [f32::NAN; 2], grain: [3.0, 3.0, 3.0] },
        ),
    ];
    let mut off = Vec::new();
    for (name, x, real) in &all {
        let ours = told(x);
        println!("{name}: {ours:.1?}\n    real {real:.1?}");
        // (Two stretches of one recording are within 2 dB of one another; two recordings of one kind within some 5.)
        let colour = ours.colour.iter().zip(real.colour).any(|(a, b)| (a - b).abs() > 6.5);
        let changes = ours.changes.iter().zip(real.changes).any(|(a, b)| !b.is_nan() && !(0.55..1.8).contains(&(a / b)));
        // (By how much it is over an even noise's.)
        let grain = ours.grain.iter().zip(real.grain).any(|(a, b)| *a > 3.0 + 2.5 * (b - 3.0) + 0.4 || *a < 3.0 + 0.15 * (b - 3.0) - 0.15);
        if colour || changes || grain {
            off.push((name, colour, changes, grain));
        }
    }
    assert!(off.is_empty(), "off the real thing (colour, changes, grain): {off:?}");
}
