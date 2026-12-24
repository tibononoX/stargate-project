//! A stretch of sound as a picture, for whoever cannot hear it: pitch upward, time across, the louder the lighter, beside it its mean by pitch; the ways it was
//! heard one under another, by one scale. The same colours as the tuner's own picture (`strip`).
use desk::driven::{Picture, lettered};
use sound::spectrum::{BANDS, at_hz, columns, held, level};

/// dB from the darkest to the lightest.
pub const DEEP: f32 = 60.0;
/// The colours from none of it to the most, one hue, always lighter.
const SHADES: [[f32; 3]; 5] = [[4.0, 12.0, 22.0], [10.0, 52.0, 92.0], [32.0, 140.0, 190.0], [150.0, 225.0, 240.0], [240.0, 252.0, 255.0]];
/// A level's colour, 0 to 1.
pub fn shade(share: f32) -> [u8; 3] {
    let at = share.clamp(0.0, 1.0) * (SHADES.len() - 1) as f32;
    let k = (at as usize).min(SHADES.len() - 2);
    std::array::from_fn(|c| (SHADES[k][c] + (SHADES[k + 1][c] - SHADES[k][c]) * (at - k as f32)) as u8)
}
/// The pitches named beside it, Hz.
pub const PITCHES: [f32; 9] = [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 15_000.0];
pub fn pitch(hz: f32) -> String {
    if hz < 1000.0 { format!("{hz:.0}") } else { format!("{:.0}k", hz / 1000.0) }
}
/// The lightest's level for these, dBFS: the loudest of them, on a step of 5 dB.
pub fn top<'a>(all: impl Iterator<Item = &'a [f32; BANDS]>) -> f32 {
    let most = all.flat_map(|c| c.iter()).fold(0.0f32, |a, p| a.max(*p));
    (level(most) / 5.0).ceil() * 5.0
}

/// px: the picture's sides, each band's height, what is left of it, between it and its mean, its mean's width, over it, under it.
const WIDE: usize = 1200;
const BAND: usize = 7;
const LEFT: usize = 60;
const GAP: usize = 14;
const MEAN: usize = 260;
const OVER: usize = 34;
const UNDER: usize = 30;
const LETTERS: f32 = 17.0;
const BACK: [u8; 3] = [1, 7, 13];
const GRID: [u8; 3] = [40, 62, 78];
const INK: [u8; 3] = [150, 215, 235];

/// Each way's name and what was heard, its channels one after another.
pub fn picture(ways: &[(String, Vec<f32>)], ch: usize, rate: f32) -> Picture {
    let one = OVER + BANDS * BAND + UNDER;
    let (w, h) = (LEFT + WIDE + GAP + MEAN + GAP, one * ways.len());
    let mut p: Picture = (w as u32, h as u32, BACK.repeat(w * h));
    let letters = ui::letters::made(&[LETTERS]);
    let all: Vec<Vec<[f32; BANDS]>> = ways.iter().map(|(_, pcm)| columns(pcm, ch, rate, WIDE)).collect();
    let top = top(all.iter().flatten());
    for (n, ((name, pcm), cols)) in ways.iter().zip(&all).enumerate() {
        let (y0, foot) = (n * one + OVER, n * one + OVER + BANDS * BAND);
        let mut put = |x: usize, y: usize, c: [u8; 3]| p.2[(y * w + x) * 3..][..3].copy_from_slice(&c);
        for (x, c) in cols.iter().enumerate() {
            for (b, power) in c.iter().enumerate() {
                let c = shade((level(*power) - top) / DEEP + 1.0);
                (0..BAND).for_each(|k| put(LEFT + x, foot - 1 - b * BAND - k, c));
            }
        }
        let (mean, right) = (held(cols), LEFT + WIDE + GAP);
        for f in PITCHES {
            let y = foot - (at_hz(f) * BAND as f32) as usize;
            (0..MEAN).for_each(|x| put(right + x, y, GRID));
            (0..6).for_each(|x| put(LEFT - 1 - x, y, GRID));
        }
        for (b, l) in mean.iter().enumerate() {
            let long = (((l - top) / DEEP + 1.0).clamp(0.0, 1.0) * MEAN as f32) as usize;
            for x in 0..long {
                (1..BAND).for_each(|k| put(right + x, foot - 1 - b * BAND - k + 1, INK));
            }
        }
        let seconds = pcm.len() as f32 / ch as f32 / rate;
        let every = if seconds > 30.0 { 10.0 } else if seconds > 12.0 { 5.0 } else { 1.0 };
        let marks: Vec<f32> = (0..).map(|k| k as f32 * every).take_while(|t| *t < seconds).collect();
        for t in &marks {
            (0..5).for_each(|k| put(LEFT + (t / seconds * WIDE as f32) as usize, foot + k, GRID));
        }
        let mut say = |text: &str, at: [usize; 2]| lettered(&mut p, &letters, text, at.map(|v| v as u32));
        say(name, [LEFT, y0 - 10]);
        say(&format!("mean by pitch, {:.0} to {top:.0} dBFS", top - DEEP), [right, y0 - 10]);
        PITCHES.iter().for_each(|f| say(&pitch(*f), [6, foot - (at_hz(*f) * BAND as f32) as usize + 6]));
        marks.iter().for_each(|t| say(&format!("{t:.0} s"), [LEFT + (t / seconds * WIDE as f32) as usize, foot + 22]));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn louder_is_always_lighter() {
        let light = |k: usize| shade(k as f32 / 40.0).iter().map(|v| u32::from(*v)).sum::<u32>();
        assert!((0..40).all(|k| light(k) < light(k + 1)));
    }

    /// A tone is a line at its own height, the picture's other bands dark; in its mean, its bar alone is long.
    #[test]
    fn a_tone_is_a_line_at_its_pitch() {
        let x: Vec<f32> = (0..96_000).map(|k| 0.3 * (std::f32::consts::TAU * 1000.0 * k as f32 / 48_000.0).sin()).collect();
        let (w, h, rgb) = picture(&[("A tone".into(), x)], 1, 48_000.0);
        assert_eq!((w as usize * h as usize * 3, h as usize), (rgb.len(), OVER + BANDS * BAND + UNDER));
        let at = |x: usize, band: usize| rgb[((OVER + (BANDS - band) * BAND - BAND / 2) * w as usize + x) * 3 + 1];
        let own = at_hz(1000.0) as usize;
        assert!(at(LEFT + 500, own) > 200 && at(LEFT + 500, own + 12) < 60 && at(LEFT + 500, own - 12) < 60, "{} {}", at(LEFT + 500, own), at(LEFT + 500, own + 12));
    }
}
