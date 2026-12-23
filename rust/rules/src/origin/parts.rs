//! The rarer kind of point of origin, more of a picture: a few strokes with marks in the places they leave free, or, one in eight, no strokes of the
//! common kind at all, none quite the same twice.
use std::f64::consts::PI;

use base::sums::{cos, sin};

use super::stroke::{Part, WIDE, shape_of};
use super::{Chance, OriginShape, P, ROUND};

const MARKS: [&str; 11] = ["sun", "ring", "moon", "arch", "wedge", "peak", "gem", "block", "bar", "bars", "dots"];
const SHAPES: [&str; 24] = [
    "peak", "fork", "house", "cup", "gate", "gem", "bolt", "branch", "wings", "ladder", "trident", "hook", "anvil", "sickle", "bow", "tower", "cross", "steps", "kite", "flag",
    "river", "jaw", "heron", "pillars",
];
const RARE: [&str; 8] = ["stripes", "dawn", "orbits", "moons", "pyramid", "eye", "star", "comet"];
/// Never leant, those of crossing strokes: small, they read as another shape.
const UPRIGHT: [&str; 6] = ["trident", "ladder", "cross", "steps", "anvil", "pyramid"];

fn pairs(xy: &[f64]) -> Vec<P> {
    xy.chunks_exact(2).map(|q| [q[0], q[1]]).collect()
}
fn arc(x: f64, y: f64, r: f64, from: f64, to: f64, n: u32) -> Vec<P> {
    let at = |i: u32| {
        let a = ((from + ((to - from) * f64::from(i)) / f64::from(n)) * PI) / 180.0;
        [x + r * cos(a), y + r * sin(a)]
    };
    (0..=n).map(at).collect()
}

/// The parts drawn so far, and the three numbers of its own a symbol's strokes are moved by.
struct Parts {
    parts: Vec<Part>,
    j: f64,
    k: f64,
    l: f64,
}
impl Parts {
    fn put(&mut self, at: Vec<P>, ends: u8, closed: bool, wide: f64) {
        self.parts.push(Part::Line { at, ends, closed, wide });
    }
    /// A line through these, its ends flared (1 the first, 2 the last).
    fn line(&mut self, ends: u8, xy: &[f64]) {
        self.put(pairs(xy), ends, false, WIDE);
    }
    fn area(&mut self, xy: &[f64]) {
        self.parts.push(Part::Area(pairs(xy)));
    }
    fn moon(&mut self, x: f64, y: f64, up: bool) {
        let (s, to) = (1.0, |a: f64| if up { a } else { -a });
        let mut area = arc(x, y, 11.0 * s, if up { 180.0 } else { 0.0 }, if up { 360.0 } else { 180.0 }, 10);
        area.extend(arc(x, y + to(7.0) * s, 13.0 * s, to(-32.0), to(-148.0), 10));
        self.parts.push(Part::Area(area));
    }
    fn mark(&mut self, which: &str, x: f64, y: f64) {
        match which {
            "sun" => self.parts.push(Part::Disc(x, y, 9.0)),
            "ring" => self.parts.push(Part::Ring(x, y, 8.0, 5.5)),
            "moon" => self.moon(x, y, false),
            "arch" => self.moon(x, y, true),
            "wedge" => self.area(&[x - 9.0, y - 7.0, x + 9.0, y - 7.0, x, y + 10.0]),
            "peak" => self.area(&[x - 9.0, y + 7.0, x + 9.0, y + 7.0, x, y - 10.0]),
            "gem" => self.area(&[x, y - 10.0, x + 8.0, y, x, y + 10.0, x - 8.0, y]),
            "block" => self.area(&[x - 7.0, y - 7.0, x + 7.0, y - 7.0, x + 7.0, y + 7.0, x - 7.0, y + 7.0]),
            "bar" => self.area(&[x - 10.0, y - 3.5, x + 10.0, y - 3.5, x + 10.0, y + 3.5, x - 10.0, y + 3.5]),
            "bars" => [-5.5, 5.5].iter().for_each(|d| self.area(&[x - 9.0, y + d - 2.8, x + 9.0, y + d - 2.8, x + 9.0, y + d + 2.8, x - 9.0, y + d + 2.8])),
            _ => [-8.5, 8.5].iter().for_each(|d| self.parts.push(Part::Disc(x + d, y, 5.0))),
        }
    }
}

/// The places a symbol's strokes leave free (two together: the same mark on both sides).
fn free(places: &[&[f64]]) -> Vec<Vec<P>> {
    places.iter().map(|xy| pairs(xy)).collect()
}
/// A symbol's strokes drawn, the first twelve: the places it leaves free.
fn strokes(b: &mut Parts, kind: &str, r: &mut Chance) -> Vec<Vec<P>> {
    let (j, k, l) = (b.j, b.k, b.l);
    match kind {
        "peak" => {
            b.line(3, &[18.0, 88.0, 50.0 + j, 36.0 + k, 82.0, 88.0]);
            free(&[&[50.0 + j, 13.0], &[50.0, 78.0]])
        }
        "fork" => {
            b.line(1, &[50.0, 90.0, 50.0, 52.0]);
            b.line(3, &[20.0, 22.0 + k, 50.0, 54.0, 80.0, 22.0 - k]);
            free(&[&[50.0, 20.0], &[24.0, 74.0, 76.0, 74.0]])
        }
        "house" => {
            b.line(3, &[20.0, 88.0, 26.0, 44.0, 50.0, 26.0 + k, 74.0, 44.0, 80.0, 88.0]);
            free(&[&[50.0, 58.0], &[50.0, 84.0]])
        }
        "cup" => {
            b.line(3, &[16.0, 34.0 + k, 32.0, 84.0, 68.0, 84.0, 84.0, 34.0 - k]);
            free(&[&[50.0, 56.0], &[50.0, 26.0]])
        }
        "gate" => {
            b.line(3, &[28.0 + j, 12.0, 30.0, 88.0]);
            b.line(3, &[72.0 - j, 12.0, 70.0, 88.0]);
            b.line(0, &[30.0, 50.0 + k, 70.0, 50.0 + l]);
            free(&[&[50.0, 24.0], &[50.0, 78.0]])
        }
        "gem" => {
            b.put(pairs(&[50.0, 12.0, 84.0, 50.0 + k, 50.0, 88.0, 16.0, 50.0 + l]), 0, true, WIDE);
            free(&[&[50.0, 50.0]])
        }
        "bolt" => {
            b.line(3, &[22.0, 20.0, 62.0 + j, 32.0, 38.0 + j, 64.0, 80.0, 84.0]);
            free(&[&[82.0, 46.0], &[18.0, 62.0]])
        }
        "branch" => {
            b.line(3, &[26.0, 14.0, 26.0, 86.0, 82.0, 86.0]);
            b.line(2, &[26.0, 50.0 + k, 58.0, 38.0 + l]);
            free(&[&[64.0, 64.0], &[76.0, 18.0]])
        }
        "wings" => {
            b.line(3, &[14.0, 30.0 + k, 50.0, 52.0, 86.0, 30.0 - k]);
            b.line(3, &[26.0, 74.0, 50.0, 90.0, 74.0, 74.0]);
            free(&[&[50.0, 22.0]])
        }
        "ladder" => {
            b.line(3, &[34.0, 12.0, 34.0 + j, 88.0]);
            b.line(2, &[34.0, 34.0 + k, 78.0, 26.0]);
            b.line(2, &[34.0 + j / 2.0, 62.0 + l, 78.0, 70.0]);
            free(&[&[66.0, 48.0], &[14.0, 50.0]])
        }
        "trident" => {
            b.line(3, &[50.0, 90.0, 50.0, 14.0]);
            b.line(3, &[18.0, 24.0 + k, 24.0, 58.0, 76.0, 58.0, 82.0, 24.0 - k]);
            free(&[&[24.0, 82.0, 76.0, 82.0]])
        }
        "hook" => {
            b.line(3, &[24.0, 88.0, 24.0, 30.0 + k, 56.0, 16.0, 80.0, 42.0 + l, 60.0, 62.0]);
            free(&[&[52.0, 42.0], &[66.0, 84.0]])
        }
        _ => more_strokes(b, kind, r),
    }
}
/// The other twelve.
fn more_strokes(b: &mut Parts, kind: &str, r: &mut Chance) -> Vec<Vec<P>> {
    let (j, k, l) = (b.j, b.k, b.l);
    match kind {
        "anvil" => {
            b.line(3, &[16.0, 20.0, 84.0, 20.0]);
            b.line(0, &[50.0, 20.0, 50.0, 62.0]);
            b.line(3, &[26.0, 88.0, 50.0, 60.0 + k, 74.0, 88.0]);
            free(&[&[24.0, 46.0, 76.0, 46.0]])
        }
        "sickle" => {
            b.put(arc(50.0, 50.0 + k / 2.0, 33.0, 130.0, 400.0, 14), 3, false, WIDE);
            free(&[&[50.0, 50.0 + k / 2.0], &[56.0, 90.0]])
        }
        "bow" => {
            b.put(arc(50.0, 22.0, 42.0, 160.0, 20.0, 10), 3, false, WIDE);
            b.line(2, &[50.0, 64.0, 50.0, 92.0]);
            free(&[&[50.0, 34.0], &[22.0, 82.0, 78.0, 82.0]])
        }
        "tower" => {
            b.line(3, &[30.0, 88.0, 38.0, 14.0]);
            b.line(3, &[70.0, 88.0, 62.0, 14.0]);
            b.line(3, &[26.0, 14.0, 74.0, 14.0]);
            free(&[&[50.0, 42.0], &[50.0, 76.0]])
        }
        "cross" => {
            b.line(3, &[20.0, 18.0 + k, 80.0, 84.0]);
            b.line(3, &[80.0, 18.0 + l, 20.0, 84.0]);
            free(&[&[50.0, 18.0], &[18.0, 50.0, 82.0, 50.0], &[50.0, 86.0]])
        }
        "steps" => {
            b.line(3, &[12.0, 84.0, 34.0, 84.0, 34.0, 58.0 + k / 2.0, 58.0, 58.0 + k / 2.0, 58.0, 32.0, 86.0, 32.0]);
            free(&[&[26.0, 32.0], &[76.0, 70.0]])
        }
        "kite" => {
            b.put(pairs(&[50.0, 12.0, 78.0, 42.0 + k, 50.0, 62.0, 22.0, 42.0 + k]), 0, true, WIDE);
            b.line(2, &[50.0, 62.0, 50.0 + j, 92.0]);
            free(&[&[50.0, 40.0 + k / 2.0], &[24.0, 78.0, 76.0, 78.0]])
        }
        "flag" => {
            b.line(3, &[28.0, 12.0, 28.0, 90.0]);
            b.line(0, &[28.0, 18.0, 80.0, 36.0 + k, 28.0, 56.0]);
            free(&[&[48.0, 37.0], &[62.0, 76.0]])
        }
        "river" => {
            b.line(3, &[12.0, 38.0 + k, 34.0, 22.0, 62.0, 42.0, 88.0, 24.0 + l]);
            b.line(3, &[12.0, 68.0 + k, 34.0, 52.0, 62.0, 72.0, 88.0, 54.0 + l]);
            free(&[&[50.0, 92.0], &[50.0, 10.0]])
        }
        "jaw" => {
            b.line(3, &[78.0, 14.0, 30.0, 26.0 + k, 22.0, 50.0, 30.0, 74.0 + l, 78.0, 86.0]);
            free(&[&[52.0, 50.0], &[80.0, 50.0]])
        }
        "heron" => {
            b.line(3, &[18.0, 30.0 + k, 44.0, 14.0, 56.0, 46.0, 42.0, 88.0]);
            b.line(2, &[56.0, 46.0, 86.0, 60.0 + l]);
            free(&[&[24.0, 60.0], &[78.0, 26.0]])
        }
        _ => {
            b.line(3, &[22.0, 88.0, 22.0, 30.0 + k]);
            b.line(3, &[50.0, 88.0, 50.0, 14.0]);
            b.line(3, &[78.0, 88.0, 78.0, 30.0 + k]);
            if r.under(0.5) { free(&[&[36.0, 12.0, 64.0, 12.0]]) } else { Vec::new() }
        }
    }
}

/// The rarer: no strokes of the common kind, the first four.
fn rare(b: &mut Parts, kind: &str, r: &mut Chance) {
    match kind {
        "stripes" => {
            let (n, wide) = (r.some(4.0, 7.0), r.near(29.0, 5.0));
            for i in 0..n as u32 {
                let (t, u) = (f64::from(i) / n, (f64::from(i) + 0.6) / n);
                let x = |v: f64| wide * (1.0 - v);
                b.area(&[50.0 - x(t), 12.0 + 78.0 * t + 3.0, 50.0 + x(t), 12.0 + 78.0 * t - 3.0, 50.0 + x(u), 12.0 + 78.0 * u - 3.0, 50.0 - x(u), 12.0 + 78.0 * u + 3.0]);
            }
        }
        "dawn" => {
            let (n, big) = (r.some(3.0, 6.0), r.some(12.0, 18.0));
            b.parts.push(if r.under(0.6) { Part::Disc(50.0, 56.0, big) } else { Part::Ring(50.0, 56.0, big - 3.0, 7.0) });
            for i in 0..n as u32 {
                let a = PI * (1.1 + (0.8 * f64::from(i)) / (n - 1.0));
                let ray = pairs(&[50.0 + 42.0 * cos(a), 56.0 + 42.0 * sin(a), 50.0 + 25.0 * cos(a), 56.0 + 25.0 * sin(a)]);
                b.put(ray, if r.under(0.5) { 1 } else { 0 }, false, 7.0);
            }
            if r.under(0.8) {
                b.line(3, &[14.0, 88.0, 86.0, 88.0]);
            }
        }
        "orbits" => {
            b.parts.push(Part::Ring(50.0, 50.0, 35.0, 7.0));
            b.mark(["sun", "gem", "wedge", "block", "ring"][r.whole(5)], 50.0, 50.0);
            let n = r.some(1.0, 4.0);
            let mut a = r.share() * ROUND;
            for _ in 0..n as u32 {
                b.parts.push(Part::Disc(50.0 + 35.0 * cos(a), 50.0 + 35.0 * sin(a), r.near(9.0, 2.5)));
                a += 0.9 + r.share() * 1.4;
            }
        }
        "moons" => {
            let (n, from, full) = (r.some(2.0, 6.0), r.share() * ROUND, r.under(0.5));
            b.mark(["sun", "gem", "block", "ring", "peak"][r.whole(5)], 50.0, 50.0);
            for i in 0..n as u32 {
                let a = from + (f64::from(i) * ROUND) / n;
                let (x, y) = (50.0 + 33.0 * cos(a), 50.0 + 33.0 * sin(a));
                let whole = full || (i == 0 && n > 2.0);
                b.parts.push(if whole { Part::Disc(x, y, if n > 4.0 { 8.0 } else { 10.0 }) } else { Part::Ring(x, y, if n > 4.0 { 6.5 } else { 8.5 }, 5.0) });
            }
        }
        _ => more_rare(b, kind, r),
    }
}
/// The other four.
fn more_rare(b: &mut Parts, kind: &str, r: &mut Chance) {
    let (k, l) = (b.k, b.l);
    match kind {
        "pyramid" => {
            let (n, wide, top) = (r.some(3.0, 5.0), r.near(38.0, 7.0), r.some(5.0, 14.0));
            let high = 72.0 / n;
            for i in 0..n as u32 {
                let (h, y) = (top + ((wide - top) * f64::from(i)) / (n - 1.0), 24.0 + high * f64::from(i));
                b.area(&[50.0 - h, y, 50.0 + h, y, 50.0 + h + 4.0, y + high * 0.68, 50.0 - h - 4.0, y + high * 0.68]);
            }
            if r.under(0.7) {
                b.mark(["sun", "ring", "moon", "gem"][r.whole(4)], 50.0, 8.0);
            }
        }
        "eye" => {
            b.put(pairs(&[10.0, 50.0 + l, 50.0, 24.0 + k, 90.0, 50.0 - l, 50.0, 76.0 - k]), 0, true, WIDE);
            b.mark(["sun", "ring", "gem", "block"][r.whole(4)], 50.0, 50.0);
            let n = r.some(0.0, 3.0);
            for i in 0..n as u32 {
                let off = f64::from(i) - (n - 1.0) / 2.0;
                b.put(pairs(&[50.0 + off * 22.0, 96.0, 50.0 + off * 18.0, 82.0]), 1, false, 7.0);
            }
        }
        "star" => {
            let (n, from) = (r.some(3.0, 5.0), r.share());
            let (long, short) = (r.near(40.0, 4.0), r.near(30.0, 7.0));
            for i in 0..n as u32 {
                let (a, big) = (from + (f64::from(i) * PI) / n, if i % 2 == 1 { short } else { long });
                b.put(pairs(&[50.0 - big * cos(a), 50.0 - big * sin(a), 50.0 + big * cos(a), 50.0 + big * sin(a)]), 3, false, 7.0);
            }
        }
        _ => {
            b.parts.push(Part::Disc(70.0, 28.0, 14.0));
            for (d, long) in [(-14.0, r.near(52.0, 8.0)), (0.0, r.near(66.0, 6.0)), (14.0, r.near(52.0, 8.0))] {
                b.put(pairs(&[62.0 + d * 0.7, 40.0 + d * 0.7, 62.0 + d * 0.7 - long * 0.72, 40.0 + d * 0.7 + long * 0.72]), 2, false, 7.0);
            }
        }
    }
}

/// The rarer kind's shapes.
pub(super) fn parts_of(r: &mut Chance) -> Vec<OriginShape> {
    let mut b = Parts { parts: Vec::new(), j: r.near(0.0, 7.0), k: r.near(0.0, 6.0), l: r.near(0.0, 6.0) };
    let kind = if r.under(1.0 / 8.0) {
        let kind = RARE[r.whole(RARE.len())];
        rare(&mut b, kind, r);
        kind
    } else {
        let kind = SHAPES[r.whole(SHAPES.len())];
        let mut left = strokes(&mut b, kind, r);
        let many = [1, 1, 2, 2, 3][r.whole(5)];
        for _ in 0..many {
            if left.is_empty() {
                break;
            }
            let mark = MARKS[r.whole(MARKS.len())];
            for [x, y] in left.remove(r.whole(left.len())) {
                b.mark(mark, x, y);
            }
        }
        kind
    };
    // Turned over or leant, as a whole.
    let (flip, over) = (r.under(0.5), kind != "dawn" && r.under(0.3));
    let by = [0.0, 0.0, 0.0, -14.0, 12.0, 24.0, -24.0][r.whole(7)];
    let leans = r.under(0.7) && !UPRIGHT.contains(&kind);
    let lean = by * if leans { 1.0 } else { 0.0 } * (PI / 180.0);
    let at = |[x, y]: P| -> P {
        let (u, v) = ((x - 50.0) * if flip { -1.0 } else { 1.0 }, (y - 50.0) * if over { -1.0 } else { 1.0 });
        [50.0 + u * cos(lean) - v * sin(lean), 50.0 + u * sin(lean) + v * cos(lean)]
    };
    b.parts.iter().map(|p| shape_of(p, &at)).collect()
}
