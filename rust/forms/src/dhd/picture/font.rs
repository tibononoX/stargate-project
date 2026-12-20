//! The glyph font's letters as outlines (today's page asks its browser for them: `sg1Glyph`, web/src/assets/fonts/sg1-glyphs.ttf, the same file kept
//! here): a TrueType file read for what the picture needs alone, which glyph a letter has, where that glyph stands, its outline, the curves of it cut
//! into straight lines.
use base::sums::round;

use super::P;

static FONT: &[u8] = include_bytes!("sg1-glyphs.ttf");
/// Straight lines a curve is cut into.
const CUTS: usize = 16;

fn u16_at(at: usize) -> Option<usize> {
    Some(usize::from(u16::from_be_bytes([*FONT.get(at)?, *FONT.get(at + 1)?])))
}
fn i16_at(at: usize) -> Option<f64> {
    Some(f64::from(i16::from_be_bytes([*FONT.get(at)?, *FONT.get(at + 1)?])))
}
fn u32_at(at: usize) -> Option<usize> {
    Some((u16_at(at)? << 16) | u16_at(at + 2)?)
}
/// Where a table of the file begins.
fn table(tag: &[u8; 4]) -> Option<usize> {
    (0..u16_at(4)?).map(|i| 12 + 16 * i).find(|at| FONT.get(*at..*at + 4) == Some(tag.as_slice())).and_then(|at| u32_at(at + 8))
}
/// Which glyph a letter has (the table of Windows's letters, in ranges: its format 4).
fn glyph_of(letter: char) -> Option<usize> {
    let (cmap, letter) = (table(b"cmap")?, letter as usize);
    let at = (0..u16_at(cmap + 2)?).map(|i| cmap + 4 + 8 * i).find(|at| u16_at(*at) == Some(3) && u16_at(*at + 2) == Some(1))?;
    let ranges = cmap + u32_at(at + 4)?;
    if u16_at(ranges)? != 4 {
        return None;
    }
    let many = u16_at(ranges + 6)? / 2;
    let (ends, starts, shifts, offsets) = (ranges + 14, ranges + 16 + 2 * many, ranges + 16 + 4 * many, ranges + 16 + 6 * many);
    for r in 0..many {
        if letter > u16_at(ends + 2 * r)? {
            continue;
        }
        let (start, shift, offset) = (u16_at(starts + 2 * r)?, u16_at(shifts + 2 * r)?, u16_at(offsets + 2 * r)?);
        if letter < start {
            return None;
        }
        if offset == 0 {
            return Some((letter + shift) & 0xffff);
        }
        let glyph = u16_at(offsets + 2 * r + offset + 2 * (letter - start))?;
        return (glyph != 0).then_some((glyph + shift) & 0xffff);
    }
    None
}
/// Where a glyph's outline is in the file, and where the next one's begins.
fn glyph_at(glyph: usize) -> Option<(usize, usize)> {
    let (loca, glyf) = (table(b"loca")?, table(b"glyf")?);
    let long = u16_at(table(b"head")? + 50)? != 0;
    let at = |g: usize| if long { u32_at(loca + 4 * g) } else { u16_at(loca + 2 * g).map(|o| 2 * o) };
    Some((glyf + at(glyph)?, glyf + at(glyph + 1)?))
}
/// How far a glyph's left edge is from where it is written (its side bearing).
fn bearing(glyph: usize) -> Option<f64> {
    let (hmtx, wide) = (table(b"hmtx")?, u16_at(table(b"hhea")? + 34)?);
    i16_at(if glyph < wide { hmtx + 4 * glyph + 2 } else { hmtx + 4 * wide + 2 * (glyph - wide) })
}

/// A corner of a glyph's outline: on it, or what a curve between two bends towards.
#[derive(Clone, Copy)]
struct Corner {
    at: P,
    on: bool,
}
/// The corners' places one way, from `at` in the file: each a step from the one before, short (`byte`), or the same again (`same`). And where they end.
fn steps(flags: &[u8], mut at: usize, byte: u8, same: u8) -> Option<(Vec<f64>, usize)> {
    let mut v = 0.0;
    let mut all = Vec::with_capacity(flags.len());
    for f in flags {
        if f & byte != 0 {
            let by = f64::from(*FONT.get(at)?);
            v += if f & same != 0 { by } else { -by };
            at += 1;
        } else if f & same == 0 {
            v += i16_at(at)?;
            at += 2;
        }
        all.push(v);
    }
    Some((all, at))
}
/// A glyph's corners, a list a line round, in the font's own units, y up.
fn corners(at: usize) -> Option<Vec<Vec<Corner>>> {
    let lines = i16_at(at)?;
    // (A glyph made of others: the font has none.)
    if lines < 0.0 {
        return None;
    }
    let ends: Vec<usize> = (0..lines as usize).map(|i| u16_at(at + 10 + 2 * i)).collect::<Option<_>>()?;
    let many = ends.last().map_or(0, |e| e + 1);
    let mut next = at + 10 + 2 * ends.len();
    next += 2 + u16_at(next)?;
    let mut flags = Vec::with_capacity(many);
    while flags.len() < many {
        let f = *FONT.get(next)?;
        let again = if f & 8 != 0 { usize::from(*FONT.get(next + 1)?) } else { 0 };
        next += if f & 8 != 0 { 2 } else { 1 };
        flags.extend(std::iter::repeat_n(f, 1 + again));
    }
    flags.truncate(many);
    let (xs, next) = steps(&flags, next, 2, 16)?;
    let (ys, _) = steps(&flags, next, 4, 32)?;
    let mut from = 0;
    let mut all = Vec::with_capacity(ends.len());
    for end in ends {
        all.push((from..=end).map(|i| Corner { at: [xs[i], ys[i]], on: flags[i] & 1 != 0 }).collect());
        from = end + 1;
    }
    Some(all)
}
/// A line round, its curves cut into straight lines: the places it goes through.
fn straight(line: &[Corner]) -> Vec<P> {
    let mid = |a: P, b: P| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    // (Between two bends there is a place on the line, halfway, that the file leaves out.)
    let mut whole = Vec::with_capacity(2 * line.len());
    for (i, c) in line.iter().enumerate() {
        let before = line[(i + line.len() - 1) % line.len()];
        if !c.on && !before.on {
            whole.push(Corner { at: mid(before.at, c.at), on: true });
        }
        whole.push(*c);
    }
    let Some(first) = whole.iter().position(|c| c.on) else { return Vec::new() };
    let (n, mut out) = (whole.len(), Vec::new());
    let mut i = 0;
    while i < n {
        let (a, b) = (whole[(first + i) % n], whole[(first + i + 1) % n]);
        out.push(a.at);
        if b.on {
            i += 1;
            continue;
        }
        let c = whole[(first + i + 2) % n];
        for k in 1..CUTS {
            let t = k as f64 / CUTS as f64;
            let (u, v, w) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            out.push([u * a.at[0] + v * b.at[0] + w * c.at[0], u * a.at[1] + v * b.at[1] + w * c.at[1]]);
        }
        i += 2;
    }
    out
}

/// A letter as the page writes it: its outline (its lines round), and how far its corners reach, the bends of its curves with them (left, right, over
/// the line it is written on, under it). In px, x to the right of where it is written, y down from its line.
#[derive(Clone, Debug, Default)]
pub struct Letter {
    pub lines: Vec<Vec<P>>,
    pub reach: [f64; 4],
}
/// A letter written `size` px tall, each corner at a 64th of a px, as who draws a TrueType font has them; its left edge at its side bearing, as a
/// browser has it, though the file's outline may stand elsewhere. None: a letter the font has not.
pub fn letter_of(letter: char, size: f64) -> Option<Letter> {
    let glyph = glyph_of(letter)?;
    let (at, end) = glyph_at(glyph)?;
    if end <= at {
        return Some(Letter::default());
    }
    let by = size / u16_at(table(b"head")? + 18)? as f64;
    let px = |units: f64| round(units * by * 64.0) / 64.0;
    let slid = px(bearing(glyph)? - i16_at(at + 2)?);
    let mut lines = corners(at)?;
    lines.iter_mut().flatten().for_each(|c| c.at = [px(c.at[0]) + slid, -px(c.at[1])]);
    let all = || lines.iter().flatten().map(|c| c.at);
    let most = |of: usize, sign: f64| all().fold(f64::NEG_INFINITY, |m, p| m.max(sign * p[of]));
    let reach = [-most(0, -1.0), most(0, 1.0), most(1, -1.0), most(1, 1.0)];
    Some(Letter { lines: lines.iter().map(|l| straight(l)).filter(|l| l.len() > 2).collect(), reach })
}
