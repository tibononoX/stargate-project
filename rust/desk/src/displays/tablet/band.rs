//! Its band of figures over the console, and the pyramid over it (docs/teltak-plan/hud.md): the mode in its middle with where on the planet it is, how fast to the left, how
//! high to the right; over it, between two small plates, the place picked and how far that is, or what is wrong.
use core::fmt::Write;

use super::super::hand::{Hand, Icon, Kind, Look, P2, Say, mix};
use super::super::plates::{ALARM, BLACK, CORAL, CREAM, GOLD, IVORY, PINK, RED, WINE};
use super::super::ring::Wrong;
use super::Screen;
use crate::hud_edge::{Flight, Mode, says};
use crate::hud_painter::{Align, Words, height, speed};

/// Its middle, its top and its foot, half as wide as it is; half as wide as its middle part.
pub struct Band {
    pub x: f64,
    pub y: f64,
    pub foot: f64,
    pub half: f64,
}
pub const BAND: Band = Band { x: 792.0, y: 768.0, foot: 848.0, half: 330.0 };
const PART: f64 = 104.0;
/// Its chevrons on either side.
const MANY: usize = 12;
const EACH: f64 = 12.6;
/// Over the height's: how near it is to where the next mode begins.
const RISES: [f32; 3] = [1.0, 0.70, 0.48];

/// What it tells: the flight; where on the planet it is; the place picked, by its kind, its name, how far and how long.
pub struct Figures<'a> {
    pub flight: &'a Flight,
    pub at: Words,
    pub picked: Option<(Kind, Words, Words)>,
}

/// Its body: down its left side, and its right.
fn body() -> [[P2; 7]; 2] {
    let Band { x, y, foot, half } = BAND;
    [-1.0, 1.0].map(|s| {
        let at = |a: f64, b: f64| [x + s * a, b];
        [at(half - 16.0, y), at(half, y + 14.0), at(half, foot - 26.0), at(half - 16.0, foot - 12.0), at(PART + 22.0, foot - 12.0), at(PART + 6.0, foot), at(14.0, foot)]
    })
}
pub fn band(h: &mut Hand<'_>, f: &Figures<'_>, (engine, now): (f64, f64)) {
    let (Band { x, y, foot, half }, [left, right]) = (BAND, body());
    let lit = mix(0.7, 1.0, engine);
    h.plate_between(&left, &right, &WINE, lit);
    h.plate(&[[x - 14.0, foot], [x + 14.0, foot], [x, foot + 11.0]], &WINE, lit);
    let mut round = [[0.0; 2]; 15];
    for k in 0..7 {
        (round[k], round[14 - k]) = (right[k], left[k]);
    }
    round[7] = [x, foot + 11.0];
    let line = lit * h.fainter()[1];
    h.round(&round, &Look::of(CREAM, 1.5).op(0.95 * line).glow(5.0));
    for s in [-1.0, 1.0] {
        let a = x + s * half;
        h.gilt(&[[a, y + 14.0], [a - s * 9.0, y + 18.0], [a - s * 9.0, foot - 30.0], [a, foot - 26.0]], lit);
        let b = x + s * PART;
        h.gilt(&[[b + s * 6.0, y - 3.0], [b + s * 12.0, y - 3.0], [b + s * 12.0, foot - 15.0], [b + s * 6.0, foot - 8.0]], lit);
    }
    middle(h, f, now);
    how_fast(h, f.flight, engine);
    how_high(h, f.flight);
}
/// The mode by its sign and its word; where on the planet it is.
fn middle(h: &mut Hand<'_>, f: &Figures<'_>, now: f64) {
    let (Band { x, y, foot, .. }, flight) = (BAND, f.flight);
    let (word, warns) = says(flight);
    let say = Say::of(if word.len() > 9 { 13.0 } else { 15.0 }, if warns { CORAL } else { IVORY }).ls(if word.len() > 9 { 0.8 } else { 2.4 });
    let on = flight.engine.on;
    let beat = if flight.engine.falls { 0.7 + 0.3 * (now * 6.0).sin() } else { 1.0 };
    let wide = h.wide(word, &say);
    let past = if on { 13.0 } else { 0.0 };
    if on {
        h.moded([x - 0.5 * wide - 4.0, y + 26.0], flight.mode, GOLD, 1.0);
    }
    h.word([x - 0.5 * wide + past, y + 31.5], word, &say.op(beat));
    h.word([x, foot - 13.0], f.at.as_str(), &Say::of(11.5, CREAM).op(0.85).to(Align::Middle));
}
/// Chevrons from its middle part outward, so many of them lit.
fn run(h: &mut Hand<'_>, s: f64, much: f64, colour: [f32; 3]) {
    let y = BAND.foot - 27.0;
    for i in 0..MANY {
        let there = (much * MANY as f64 - i as f64).clamp(0.0, 1.0);
        let at = [BAND.x + s * (PART + 30.0 + i as f64 * EACH), y];
        h.arrow(at, [s, 6.0], if there > 0.0 { colour } else { CREAM }, if there > 0.0 { 0.35 + 0.65 * there } else { 0.18 });
    }
}
/// How fast; under it how much of the most it may go here that is, how far its throttle is; who holds it back, or that most.
fn how_fast(h: &mut Hand<'_>, f: &Flight, engine: f64) {
    let Band { x, y, foot, half } = BAND;
    let (left, line) = (x - PART - 26.0, y + 31.0);
    let mut w = Words::default();
    let unit = speed(f.speed, &mut w);
    let small = Say::of(12.0, CREAM).to(Align::End);
    let to = left - h.word([left, line], unit, &small) - 6.0;
    let to = to - h.word([to, line], w.as_str(), &Say::of(17.0, GOLD).to(Align::End));
    let out = x - half + 18.0;
    if let Some(goes) = f.read.goes {
        run(h, -1.0, goes * engine, GOLD);
        w.clear();
        let _ = write!(w, "{:.0} %", 100.0 * f.throttle);
        h.word([out, foot - 22.0], w.as_str(), &Say::of(11.5, CREAM));
        // (As much of whose hold it is as there is room for.)
        let say = Say::of(11.0, CREAM).op(0.75);
        let mut most = f.read.most.as_str();
        while !most.is_empty() && h.wide(most, &say) > to - out - 8.0 {
            most = most.split_once(' ').map_or("", |m| m.1);
        }
        h.word([out, line - 1.0], most, &say);
    }
}
/// How high; under it how near that is to where the next mode begins; over what is under it, or how high its orbit takes it.
fn how_high(h: &mut Hand<'_>, f: &Flight) {
    let Band { x, y, foot, half } = BAND;
    let (right, line, out) = (x + PART + 26.0, y + 31.0, x + half - 18.0);
    let less = 1.0 - f64::from(f.read.less);
    let mut w = Words::default();
    h.alpha(less, |h| {
        let unit = height(f.height.1, &mut w);
        let to = right + h.word([right, line], w.as_str(), &Say::of(17.0, GOLD)) + 6.0;
        let to = to + h.word([to, line], unit, &Say::of(12.0, CREAM));
        if let Some((what, v)) = f.under {
            let unit = height(v, &mut w);
            let _ = write!(w, " {unit}");
            let say = Say::of(11.5, CREAM).op(0.9);
            let wide = h.wide(w.as_str(), &say);
            // (Beside it where there is room, else under it.)
            let at = if out - wide - 14.0 > to + 8.0 { [out - wide, line] } else { [out - wide, foot - 22.0] };
            h.word(at, w.as_str(), &say);
            h.sign([at[0] - 9.0, at[1] - 4.2], what, &Look::of(CREAM, 1.2).op(0.9).glow(0.0), 0.78);
        }
    });
    if let Some([up, _]) = f.read.climb {
        run(h, 1.0, up.clamp(0.0, 1.0), RISES);
    } else if f.mode == Mode::Flight {
        run(h, 1.0, 0.0, RISES);
    }
}

/// The pyramid, stepped, its eye lit as far as `lit`.
fn pyramid(h: &mut Hand<'_>, [x, y]: P2, k: f64, colour: [f32; 3], lit: f64) {
    let p = |a: f64, b: f64| [x + a * k, y + b * k];
    h.round(&[p(-13.0, 8.0), p(0.0, -10.0), p(13.0, 8.0)], &Look::of(colour, 1.8 * k).glow(6.0));
    h.line(&[p(-8.4, 3.2), p(8.4, 3.2)], &Look::of(colour, 1.1 * k).op(0.8));
    h.line(&[p(-5.0, -1.6), p(5.0, -1.6)], &Look::of(colour, 1.1 * k).op(0.8));
    h.shape(&[p(-3.2, -3.0), p(0.0, -7.2), p(3.2, -3.0)], colour, (0.35 + 0.65 * lit, 6.0 * lit));
}
/// A small plate on one side of the pyramid, so long, its foot at that height.
fn side(s: f64, long: f64, y: f64) -> [P2; 5] {
    [[44.0, y - 25.0], [54.0 + long, y - 25.0], [62.0 + long, y - 16.0], [62.0 + long, y], [66.0, y]].map(|[a, b]| [BAND.x + s * a, b])
}
/// How high it stands over them.
pub const CROWN: f64 = 37.0;
/// The pyramid between its two plates, its foot at a height; `out`, how far each screen is: one that is out tells itself of what is wrong.
pub fn crown(h: &mut Hand<'_>, y: f64, f: &Figures<'_>, (wrong, out): (&Wrong, [f64; super::MANY]), (engine, now): (f64, f64)) {
    let x = BAND.x;
    let mut all =
        [(Icon::Under, Screen::Under), (Icon::Ship, Screen::Ship)].into_iter().filter_map(|(k, s)| wrong.said[k as usize].filter(|_| out[s as usize] < 0.5).map(|w| (k, w)));
    let first = all.next();
    let second = all.next().filter(|_| f.picked.is_none());
    let left = [[x - 58.0, y], [x - 34.0, y - 27.0], [x - 12.0, y - 27.0], [x, y - 37.0]];
    let right = left.map(|[a, b]| [2.0 * x - a, b]);
    let [mut l, mut r] = [left, right];
    l.reverse();
    r.reverse();
    h.plate_between(&l, &r, &super::super::plates::GILT, mix(0.6, 1.0, engine));
    let within = |p: [P2; 4]| p.map(|[a, b]| [x + (a - x) * 0.86, mix(y - 3.0, b + 5.0, ((y - b) / 10.0).clamp(0.0, 1.0))]);
    h.plate_between(&within(l), &within(r), &BLACK, 1.0);
    h.plate_between(&within(l), &within(r), &WINE, 0.7);
    pyramid(h, [x, y - 12.0], 0.82, if first.is_some() { RED } else { GOLD }, engine);
    for (s, w) in [(1.0, &first), (-1.0, &second)] {
        let Some((k, w)) = w else { continue };
        let say = Say::of(13.0, IVORY);
        let long = h.wide(w.as_str(), &say) + 44.0;
        let beat = if s > 0.0 { 0.75 + 0.25 * (now * 6.0).sin() } else { 1.0 };
        h.tag(&side(s, long, y), &ALARM, RED, 1.0);
        let from = if s > 0.0 { x + 66.0 } else { x - 62.0 - long };
        h.emblem([from + 18.0, y - 12.0], *k, PINK, 0.8, beat);
        h.word([from + 36.0, y - 8.0], w.as_str(), &say);
    }
    let Some((kind, name, far)) = &f.picked else { return };
    let say = Say::of(13.0, GOLD);
    let long = (h.wide(name.as_str(), &say) + 40.0).max(120.0);
    h.tag(&side(-1.0, long, y), &WINE, CREAM, 1.0);
    h.sigil([x - 48.0 - long, y - 12.0], *kind, GOLD, 0.8, 1.0);
    h.word([x - 34.0 - long, y - 8.0], name.as_str(), &say);
    if first.is_none() {
        let say = Say::of(12.5, IVORY);
        h.tag(&side(1.0, h.wide(far.as_str(), &say) + 24.0, y), &WINE, CREAM, 1.0);
        h.word([x + 68.0, y - 8.0], far.as_str(), &say);
    }
}
