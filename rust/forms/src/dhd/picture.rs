//! The picture of the symbols on the DHD's keys (today's `dhd/symbols.ts` `symbolPicture`, which the page draws on a canvas with its glyph font): one
//! picture for the graphics card, a byte a pixel, white on black, a cell a key, in the keys' order, from the top left, a row of eight then the next;
//! its rows from the top, as the card is given it. A letter of the font is turned as its key has it, made as big as fits its cell, its ink in the
//! middle, then made solid (the font draws in outline); a gate's own point of origin is its shapes filled. Drawn here by a filler of its own (`fill`)
//! from the font's file (`font`): the same symbols at the same places, their edges not the browser's to the bit (`tests/dhd_picture.rs` says how far).
mod fill;
mod font;

pub use font::Letter;

use base::sums::{fixed, round, sin_cos};
use rules::origin::origin_of;

use super::symbols::{ATLAS_ACROSS, ATLAS_CELL, ATLAS_DOWN, FILL, KeySymbol, ink_box, solid};
use super::{least, most};

/// A place in a picture, px: x to the right, y down.
pub type P = [f64; 2];

/// A picture of a byte a pixel, its rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub bytes: Vec<u8>,
}

const CELL: f64 = ATLAS_CELL as f64;

/// A letter's box as the page is told it by its browser (`measureText`), whole px: how far its ink goes left of where it is written (so, less than
/// nothing), right of it, over its line and under it. Edge's, which has Windows's own writer of text tell it: the px its corners reach, a quarter
/// of one further either side, and 3/32 less far up and down (the 39 letters' boxes are the page's: `tests/dhd_picture.rs`).
pub fn told_box(letter: &Letter) -> [f64; 4] {
    let [left, right, over, under] = letter.reach;
    if !(left <= right) {
        return [0.0; 4];
    }
    [1.0 - (left - 0.25).ceil(), (right + 0.25).floor() + 1.0, (over - 3.0 / 32.0).ceil(), (under - 3.0 / 32.0).ceil()]
}

/// A letter written turned: its outline turned about where it is written, and where that is from the middle of its told box, turned too.
#[derive(Clone, Debug)]
pub struct Turned {
    lines: Vec<Vec<P>>,
    pen: P,
    turn: f64,
}
/// A letter as it is written turned so far, degrees clockwise, about the middle of its told box.
fn turned(letter: &Letter, turn: f64) -> Turned {
    let [left, right, over, under] = told_box(letter);
    let (s, c) = sin_cos((turn * std::f64::consts::PI) / 180.0);
    let at = |p: &P| -> P { [p[0] * c - p[1] * s, p[0] * s + p[1] * c] };
    Turned { lines: letter.lines.iter().map(|l| l.iter().map(at).collect()).collect(), pen: at(&[(left - right) / 2.0, (over - under) / 2.0]), turn }
}
/// It `by` times as big, the middle of its told box at `to`: its lines. Where it is written is at a quarter of a px, as the browser writes text; at
/// a whole px up and down where it is written upright or upside down, and across where it is on its side.
fn set(letter: &Turned, by: f64, to: P) -> Vec<Vec<P>> {
    let quarter = |v: f64| round(v * 4.0) / 4.0;
    let (flat, side) = (letter.turn % 180.0 == 0.0, letter.turn % 180.0 == 90.0);
    let pen = [to[0] + by * letter.pen[0], to[1] + by * letter.pen[1]];
    moved(&letter.lines, by, [if side { round(pen[0]) } else { quarter(pen[0]) }, if flat { round(pen[1]) } else { quarter(pen[1]) }])
}
fn moved(lines: &[Vec<P>], by: f64, to: P) -> Vec<Vec<P>> {
    lines.iter().map(|l| l.iter().map(|p| [to[0] + by * p[0], to[1] + by * p[1]]).collect()).collect()
}
/// What is covered, as bytes.
fn inked(cover: &[f32]) -> Vec<u8> {
    cover.iter().map(|c| round(f64::from(*c) * 255.0) as u8).collect()
}

/// How a letter's edge is written by the page's browser, which is not how it fills a path: Edge has Windows write text, which softens an edge over
/// its neighbours (a quarter from each side, a seventh from above and below) and thickens it: what is so covered, of 32 parts, to what is inked, of
/// 255. Read off today's two pictures (the 28 letters in 39 whose ink the trial finds where today's does), not known from Windows:
/// `tests/dhd_picture.rs` says how near it comes. (The trial's ink is found without it: more of them are found where today's are.)
const SOFT_ACROSS: f32 = 0.25;
const SOFT_DOWN: f32 = 0.14;
#[rustfmt::skip]
const WRITTEN: [f32; 33] = [
    0.0, 0.0, 0.0, 1.0, 4.0, 16.0, 40.0, 65.0, 83.0, 100.0, 113.0, 127.0, 142.0, 154.0, 165.0, 177.0, 187.0, 197.0, 206.0, 214.0, 222.0, 228.0, 234.0,
    239.0, 244.0, 248.0, 252.0, 254.0, 255.0, 255.0, 255.0, 255.0, 255.0,
];
/// A letter's cover (a picture `side` px square) as the page's browser writes it: its ink, 0 to 255.
fn written(cover: &[f32], side: usize) -> Vec<u8> {
    let soft = |from: &[f32], step: usize, by: f32| -> Vec<f32> {
        let at = |i: usize| {
            let along = if step == 1 { i % side } else { i / side };
            let before = if along > 0 { from[i - step] } else { 0.0 };
            let after = if along + 1 < side { from[i + step] } else { 0.0 };
            (1.0 - 2.0 * by) * from[i] + by * (before + after)
        };
        (0..from.len()).map(at).collect()
    };
    let inked = |c: &f32| {
        let at = (c.clamp(0.0, 1.0) * 32.0).min(31.999);
        let (i, t) = (at as usize, at.fract());
        round(f64::from(WRITTEN[i] + (WRITTEN[i + 1] - WRITTEN[i]) * t)) as u8
    };
    soft(&soft(cover, 1, SOFT_ACROSS), side, SOFT_DOWN).iter().map(inked).collect()
}

/// Where a letter's ink is once turned, in a trial picture two cells wide, the letter written at its middle (`ink_box`'s four), and how much bigger
/// it is drawn for its ink to fit its cell.
pub fn fitted(letter: &Turned) -> ([f64; 4], f64) {
    let side = 2 * ATLAS_CELL;
    let cover = fill::filled(&set(letter, 1.0, [CELL, CELL]), side, side);
    let mut data = vec![0u8; 4 * side * side];
    inked(&cover).iter().enumerate().for_each(|(i, v)| data[4 * i + 3] = *v);
    let found = ink_box(&data, side);
    (found, least(1.5, (FILL * CELL) / most(most(found[2], found[3]), 1.0)))
}

/// A letter's cell: its ink in the middle, as big as fits, made solid. (Made solid before its edge is softened, where today's is after: the same
/// outer edge, and no speck left inside where two lines' softened inner edges meet.)
fn letter_cell(letter: char, turn: f64) -> Vec<u8> {
    let lines = letter_turned(letter, turn);
    let (found, by) = fitted(&lines);
    let middle = [CELL / 2.0 + by * (CELL - found[0]), CELL / 2.0 + by * (CELL - found[1])];
    let mut ink = inked(&fill::filled(&set(&lines, by, middle), ATLAS_CELL, ATLAS_CELL));
    solid(&mut ink, ATLAS_CELL);
    let cover: Vec<f32> = ink.iter().map(|v| f32::from(*v) / 255.0).collect();
    written(&cover, ATLAS_CELL)
}

/// Twice the area a line goes round, its sign by which way.
fn turn_of(line: &[P]) -> f64 {
    (0..line.len()).fold(0.0, |s, i| {
        let (p, q) = (line[i], line[(i + 1) % line.len()]);
        s + p[0] * q[1] - q[0] * p[1]
    })
}
/// A gate's own point of origin as the page draws it (shared `origin.ts` `originPath`): its lines in a square 100 wide, each place to a tenth, its
/// pieces all the same way round, its holes the other.
pub fn origin_lines(address: &str, world: u32) -> Vec<Vec<P>> {
    let way = |line: &[P], sign: f64| -> Vec<P> {
        let places = line.iter().map(|p| [fixed(p[0], 1), fixed(p[1], 1)]);
        if turn_of(line) * sign > 0.0 { places.collect() } else { places.rev().collect() }
    };
    let mut lines = Vec::new();
    for (at, hole) in origin_of(address, world) {
        lines.push(way(&at, 1.0));
        if let Some(hole) = hole {
            lines.push(way(&hole, -1.0));
        }
    }
    lines
}
/// The cell of a gate's own point of origin: its square in the middle, as big as the widest letter.
fn origin_cell(address: &str, world: u32) -> Vec<u8> {
    let by = (FILL * CELL) / 100.0;
    inked(&fill::filled(&moved(&origin_lines(address, world), by, [CELL / 2.0 - 50.0 * by, CELL / 2.0 - 50.0 * by]), ATLAS_CELL, ATLAS_CELL))
}

/// A letter as the page writes it a cell tall. (One the font has not: nothing.)
pub fn letter_written(letter: char) -> Letter {
    font::letter_of(letter, CELL).unwrap_or_default()
}
/// A letter written turned, about where the page writes it (what `fitted` is asked).
pub fn letter_turned(letter: char, turn: f64) -> Turned {
    turned(&letter_written(letter), turn)
}

/// The picture of these symbols (a DHD's keys, each through `symbol_of`): 1024 by 640 px, the first forty of them.
pub fn symbol_picture(symbols: &[KeySymbol]) -> Picture {
    let (wide, high) = (ATLAS_ACROSS * ATLAS_CELL, ATLAS_DOWN * ATLAS_CELL);
    let mut bytes = vec![0u8; wide * high];
    for (i, symbol) in symbols.iter().enumerate().take(ATLAS_ACROSS * ATLAS_DOWN) {
        let cell = match symbol {
            KeySymbol::Letter { letter, turn } => letter_cell(*letter, *turn),
            KeySymbol::Origin { address, world } => origin_cell(address, *world),
        };
        let (x, y) = ((i % ATLAS_ACROSS) * ATLAS_CELL, (i / ATLAS_ACROSS) * ATLAS_CELL);
        for (row, line) in cell.chunks_exact(ATLAS_CELL).enumerate() {
            let at = (y + row) * wide + x;
            bytes[at..at + ATLAS_CELL].copy_from_slice(line);
        }
    }
    Picture { wide, high, bytes }
}

/// A picture's smaller sizes, each half the one before (four pixels' mean, or two's where it is one px wide or tall), down to one px: what the card
/// reads from afar (today's asks its card for them, `generateMipmap`).
pub fn smaller(picture: &Picture) -> Vec<Picture> {
    let mut all: Vec<Picture> = Vec::new();
    loop {
        let from = all.last().unwrap_or(picture);
        if from.wide <= 1 && from.high <= 1 {
            return all;
        }
        let (wide, high) = ((from.wide / 2).max(1), (from.high / 2).max(1));
        let (across, down) = (from.wide.min(2), from.high.min(2));
        let mean = |i: usize| {
            let (x, y) = (i % wide, i / wide);
            let sum: usize = (0..down).flat_map(|j| (0..across).map(move |k| (j, k))).map(|(j, k)| usize::from(from.bytes[(2 * y + j) * from.wide + 2 * x + k])).sum();
            ((2 * sum + across * down) / (2 * across * down)) as u8
        };
        let bytes = (0..wide * high).map(mean).collect();
        all.push(Picture { wide, high, bytes });
    }
}
