//! What a point of origin's figures are drawn with: parts in a square 100 wide, y down, then leant, fitted to their square and given their strokes'
//! breadth, which does not change with the size. Angles in degrees, -90 up.
use std::f64::consts::PI;

use base::sums::{asin, atan2, cos, length, sin};

use super::stroke::{box_of, far, on, way_of};
use super::{Chance, OriginShape, P};

/// A small solid thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    Disc,
    Ring,
    DotRing,
    Moon,
    Half,
    Gem,
    Wedge,
    Peak,
    Block,
}
/// What a part is: a stroke along its places (its ends flared: 1 the first, 2 the last; from so wide to so wide), or a solid, with its hole.
enum What {
    Stroke { ends: u8, wide: [f64; 2], closed: bool },
    Solid { hole: Option<Vec<P>> },
}
struct Part {
    at: Vec<P>,
    what: What,
    /// Round: it stays so, however the rest is drawn askew.
    ball: bool,
    /// To stand clear of all the rest.
    apart: bool,
}
pub(super) struct Pen {
    parts: Vec<Part>,
    /// How broad its strokes are.
    pub w: f64,
    /// How far the whole is leant, if it says so.
    pub lean: Option<f64>,
    stretch: f64,
    /// By how much a stroke is broader at one end than at the other, at most; its own run of numbers, for that.
    hand: f64,
    own: Chance,
    skew: [f64; 3],
    /// The side its moons open to.
    moon: f64,
}
/// The finest a stroke may be, or the stone could not be cut.
const FINEST: f64 = 8.0;

/// A place so far from another, that way.
pub(super) fn at(c: P, long: f64, a: f64) -> P {
    on(c, (a * PI) / 180.0, long)
}
/// An arc's places, `n` steps.
pub(super) fn arc_at(c: P, r: f64, from: f64, to: f64, n: usize) -> Vec<P> {
    (0..=n).map(|i| at(c, r, from + ((to - from) * i as f64) / n as f64)).collect()
}
pub(super) fn round(c: P, r: f64) -> Vec<P> {
    let n = if r > 15.0 { 28 } else { 18 };
    (0..n).map(|i| at(c, r, (f64::from(i) * 360.0) / f64::from(n))).collect()
}
/// How many steps a solid's round side is drawn in, `n` at most: a small one's would be too short to be cut.
fn steps(r: f64, turn: f64, n: usize) -> usize {
    ((r * turn * PI / 180.0 / 9.0).ceil() as usize).clamp(2, n)
}
/// A smooth line through these (Catmull-Rom), three steps a piece.
fn smooth(to: &[P]) -> Vec<P> {
    let near = |i: isize| to[i.clamp(0, to.len() as isize - 1) as usize];
    let mut all = vec![to[0]];
    for i in 0..to.len() as isize - 1 {
        let (a, b, c, d) = (near(i - 1), near(i), near(i + 1), near(i + 2));
        for t in [1.0 / 3.0, 2.0 / 3.0, 1.0] {
            let on =
                |k: usize| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * t + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t);
            all.push([on(0), on(1)]);
        }
    }
    all
}

impl Pen {
    pub(super) fn new(r: &mut Chance, own: Chance) -> Pen {
        let w = r.between(8.5, 13.0);
        let stretch = if r.under(0.75) { r.between(0.74, 1.3) } else { 1.0 };
        let hand = if r.under(0.7) { 0.5 } else { 0.0 };
        let skew = if r.under(0.6) { [r.between(-0.13, 0.13), r.between(-0.1, 0.1), r.between(-0.0016, 0.0016)] } else { [0.0; 3] };
        Pen { parts: Vec::new(), w, lean: None, stretch, hand, own, skew, moon: r.pick(&[-90.0, -90.0, 90.0, 0.0]) }
    }
    /// How many parts it has.
    pub(super) fn many(&self) -> usize {
        self.parts.len()
    }
    pub(super) fn put(&mut self, at: Vec<P>, ends: u8, wide: [f64; 2]) {
        self.parts.push(Part { at, what: What::Stroke { ends, wide: wide.map(|w| w.max(FINEST)), closed: false }, ball: false, apart: false });
    }
    /// A line, its ends flared.
    pub(super) fn line(&mut self, at: &[P]) {
        self.line_of(at, 3, self.w);
    }
    /// A line, these ends of it flared (1 the first, 2 the last).
    pub(super) fn ended(&mut self, at: &[P], ends: u8) {
        self.line_of(at, ends, self.w);
    }
    pub(super) fn line_of(&mut self, at: &[P], ends: u8, w: f64) {
        let k = self.hand * (self.own.share() - 0.5);
        self.put(at.to_vec(), ends, [w * (1.0 + k), w * (1.0 - k)]);
    }
    pub(super) fn curve(&mut self, at: &[P]) {
        self.curve_of(at, 3, [self.w; 2]);
    }
    pub(super) fn curve_of(&mut self, at: &[P], ends: u8, wide: [f64; 2]) {
        self.put(smooth(at), ends, wide);
    }
    pub(super) fn arc(&mut self, c: P, r: f64, from: f64, to: f64) {
        self.arc_of(c, r, [from, to], 3, self.w);
    }
    pub(super) fn arc_of(&mut self, c: P, r: f64, [from, to]: [f64; 2], ends: u8, w: f64) {
        let n = (((to - from).abs() / 18.0 + 0.5).floor() as usize).max(6);
        self.put(arc_at(c, r, from, to, n), ends, [w; 2]);
    }
    fn closed(&mut self, at: Vec<P>, w: f64, ball: bool) {
        self.parts.push(Part { at, what: What::Stroke { ends: 0, wide: [w.max(FINEST); 2], closed: true }, ball, apart: false });
    }
    pub(super) fn looped(&mut self, at: &[P], w: f64) {
        self.closed(at.to_vec(), w, false);
    }
    pub(super) fn hoop(&mut self, c: P, r: f64, w: f64) {
        self.closed(round(c, r), w, true);
    }
    /// A plain stroke out from a middle, from so far to so far.
    pub(super) fn ray(&mut self, c: P, from: f64, to: f64, a: f64) {
        self.line_of(&[at(c, from, a), at(c, to, a)], 0, 8.0);
    }
    fn solid(&mut self, line: Vec<P>, hole: Option<Vec<P>>, ball: bool) {
        // (A corner on the next one is none.)
        let n = line.len();
        let at = if hole.is_some() { line } else { (0..n).filter(|i| far(line[*i], line[(i + 1) % n]) > 0.4).map(|i| line[i]).collect() };
        self.parts.push(Part { at, what: What::Solid { hole }, ball, apart: false });
    }
    pub(super) fn area(&mut self, at: &[P]) {
        self.solid(at.to_vec(), None, false);
    }
    pub(super) fn disc(&mut self, c: P, r: f64) {
        self.solid(round(c, r), None, true);
    }
    /// A disc with a hole in it, anywhere.
    pub(super) fn holed(&mut self, c: P, r: f64, hole: P, by: f64) {
        self.solid(round(c, r), Some(round(hole, by)), false);
    }
    pub(super) fn block(&mut self, [x, y]: P, h: f64) {
        self.area(&[[x - h, y - h], [x + h, y - h], [x + h, y + h], [x - h, y + h]]);
    }
    /// A wedge, pointing that way.
    pub(super) fn tri(&mut self, c: P, s: f64, a: f64) {
        self.area(&[at(c, s, a), at(c, s, a + 125.0), at(c, s, a - 125.0)]);
    }
    /// Half a disc, its flat side through that place, its round one up or down.
    pub(super) fn half(&mut self, c: P, r: f64, up: bool) {
        let n = steps(r, 180.0, 14);
        self.area(&if up { arc_at(c, r, 180.0, 360.0, n) } else { arc_at(c, r, 0.0, 180.0, n) });
    }
    /// What a disc has between two heights.
    pub(super) fn band(&mut self, c: P, r: f64, top: f64, foot: f64) {
        let [p, q] = [top, foot].map(|v| (asin((v / r).clamp(-1.0, 1.0)) * 180.0) / PI);
        let n = steps(r * 0.8, q - p, 8);
        let mut line = arc_at(c, r, p, q, n);
        line.extend(arc_at(c, r, 180.0 - q, 180.0 - p, n));
        self.area(&line);
    }
    pub(super) fn oval(&mut self, [x, y]: P, [a, b]: [f64; 2]) {
        self.area(&round([0.0; 2], 20.0).iter().map(|[u, v]| [x + (u * a) / 20.0, y + (v * b) / 20.0]).collect::<Vec<P>>());
    }
    /// An oval cut in two, upright.
    pub(super) fn capsule(&mut self, [x, y]: P, [a, b]: [f64; 2], gap: f64) {
        for s in [-1.0, 1.0] {
            self.area(&arc_at([0.0; 2], 1.0, -90.0, 90.0, 10).iter().map(|[u, v]| [x + s * (gap / 2.0 + u * (a - gap / 2.0)), y + v * b]).collect::<Vec<P>>());
        }
    }
    /// A crescent that opens that way, its horns blunt; `thin`: how thick it is.
    pub(super) fn crescent(&mut self, c: P, r: f64, to: f64, thin: f64) {
        let open = (48.0 * PI) / 180.0;
        let (held, p) = (0.84 * r, -r + thin * 1.5 * r);
        let (hx, hy) = (held * cos(open), held * sin(open));
        // (The hollow's circle goes through its horns and as far back as it is thick.)
        let m = (p * p - held * held) / (2.0 * (p - hx));
        let b = (atan2(hy, hx - m) * 180.0) / PI;
        let mut line = arc_at([0.0; 2], r, 48.0, 312.0, steps(r, 264.0, 18));
        line.extend(arc_at([m, 0.0], m - p, 360.0 - b, b, steps(r, 200.0, 12)));
        self.area(&line.iter().map(|[u, v]| at(at(c, *u, to), *v, to + 90.0)).collect::<Vec<P>>());
    }
    /// A nail of cuneiform: its head there, so big, its tail so long, that way.
    pub(super) fn nail(&mut self, p: P, a: f64, long: f64, s: f64) {
        let (neck, tip) = (at(p, s * 0.9, a), at(p, long, a));
        self.area(&[(p, s), (neck, 5.2), (tip, 4.5), (tip, -4.5), (neck, -5.2), (p, -s)].map(|(q, h)| at(q, h, a + 90.0)));
    }
    pub(super) fn mark(&mut self, which: Mark, [x, y]: P, s: f64) {
        let r = 10.0 * s;
        match which {
            Mark::Disc => self.disc([x, y], r),
            Mark::Ring => self.hoop([x, y], r, 8.0),
            Mark::DotRing => {
                self.hoop([x, y], r * 1.55, 8.0);
                self.disc([x, y], (r * 0.5).max(5.0));
            }
            Mark::Moon => self.crescent([x, y], r * 1.25, self.moon, 0.42),
            Mark::Half => self.half([x, y + r * 0.5], r * 1.2, true),
            Mark::Gem => self.area(&[[x, y - r * 1.15], [x + r * 0.9, y], [x, y + r * 1.15], [x - r * 0.9, y]]),
            Mark::Wedge => self.tri([x, y], r * 1.15, 90.0),
            Mark::Peak => self.tri([x, y], r * 1.15, -90.0),
            Mark::Block => self.block([x, y], r * 0.82),
        }
    }
    /// Something small beside the figure, clear of it: what makes two of a kind two signs.
    pub(super) fn companion(&mut self, r: &mut Chance) {
        const KINDS: [Mark; 9] = [Mark::Disc, Mark::Disc, Mark::Ring, Mark::Wedge, Mark::Peak, Mark::Gem, Mark::Block, Mark::Moon, Mark::Half];
        let [x0, y0, x1, y1] = box_of(self.parts.iter().map(|p| p.at.as_slice()));
        let (n, mid, h) = (self.parts.len(), (x0 + x1) / 2.0, (x1 - x0) / 2.0);
        let side = r.one();
        let edge = if side < 0.0 { x0 } else { x1 };
        let y = y0 + (y1 - y0) * r.pick(&[0.08, 0.5, 0.92]);
        match r.whole(9) {
            0 => {
                let (a, b) = (h * r.between(0.5, 1.1), h * r.between(0.5, 1.1));
                self.ended(&[[mid - a, y1 + 17.0], [mid + b, y1 + 17.0]], r.pick(&[0, 3, 3]));
            }
            1 => self.ended(&[[mid - h * 0.8, y0 - 17.0], [mid + h * 0.8, y0 - 17.0]], r.pick(&[0, 3, 3])),
            2 | 3 => self.mark(r.pick(&KINDS), [edge + side * 17.0, y], r.between(0.9, 1.5)),
            4 => self.mark(r.pick(&KINDS), [mid, if r.under(0.5) { y0 - 18.0 } else { y1 + 18.0 }], r.between(0.9, 1.5)),
            5 => {
                let k = r.pick(&KINDS);
                self.mark(k, [x0 - 14.0, y], 0.95);
                self.mark(k, [x1 + 14.0, y], 0.95);
            }
            6 => {
                self.mark(r.pick(&KINDS), [edge + side * 17.0, y0 + 8.0], r.between(0.9, 1.5));
                self.mark(Mark::Disc, [edge + side * 15.0, y1 - 10.0], 0.85);
            }
            7 => {
                let top = y0 + r.between(0.0, 20.0);
                self.line(&[[edge + side * 16.0, top], [edge + side * r.between(12.0, 20.0), y1 - r.between(0.0, 20.0)]]);
            }
            _ => self.nail([edge + side * 16.0, y0 + 6.0], 90.0 + side * 5.0, (y1 - y0) * r.between(0.45, 0.85), 12.0),
        }
        self.parts[n..].iter_mut().for_each(|p| p.apart = true);
    }
    /// Its shapes, each with whether it is to stand clear: the whole turned over or not (`flip`, -1 or 1), leant, as large as its square takes.
    pub(super) fn shapes(&self, flip: f64) -> Vec<(OriginShape, bool)> {
        let a = (self.lean.unwrap_or(0.0) * PI) / 180.0;
        let ([sx, sy, bow], c, s) = (self.skew, cos(a), sin(a));
        // (Drawn a little askew, as by hand; what is round stays round, and goes with its middle.)
        let askew = |[x, y]: P| -> P {
            let (u, v) = ((x - 50.0) * self.stretch, y - 50.0);
            [50.0 + u + sx * v + bow * v * v, y + sy * u]
        };
        let turn = |[x, y]: P| -> P {
            let (u, v) = ((x - 50.0) * flip, y - 50.0);
            [u * c - v * s, u * s + v * c]
        };
        let laid = |p: &Part| {
            let n = p.at.len() as f64;
            let middle = p.at.iter().fold([0.0; 2], |t, q| [t[0] + q[0] / n, t[1] + q[1] / n]);
            let by = askew(middle);
            let to = |q: &P| turn(if p.ball { [q[0] + by[0] - middle[0], q[1] + by[1] - middle[1]] } else { askew(*q) });
            let hole = if let What::Solid { hole: Some(h) } = &p.what { Some(h.iter().map(to).collect::<Vec<P>>()) } else { None };
            (p.at.iter().map(to).collect::<Vec<P>>(), hole)
        };
        let all: Vec<_> = self.parts.iter().map(laid).collect();
        let [x0, y0, x1, y1] = box_of(all.iter().map(|p| p.0.as_slice()));
        let k = 80.0 / (x1 - x0).max(y1 - y0);
        let fit = |line: Vec<P>| -> Vec<P> { line.into_iter().map(|[x, y]| [50.0 + (x - (x0 + x1) / 2.0) * k, 50.0 + (y - (y0 + y1) / 2.0) * k]).collect() };
        let made = |(p, (at, hole)): (&Part, (Vec<P>, Option<Vec<P>>))| {
            let shape = match p.what {
                What::Solid { .. } => (fit(at), hole.map(fit)),
                What::Stroke { ends, wide, closed } => stroke(&fit(at), ends, wide, closed),
            };
            (shape, p.apart)
        };
        self.parts.iter().zip(all).map(made).collect()
    }
}

/// An end's corners, going out, from the side that is on its left: spread, its sole hollow, as the ring's own signs have theirs. `w`, `v`: how broad the
/// stroke is at its end `p`, and at the place before, `q`.
fn foot(p: P, q: P, w: f64, v: f64) -> [P; 5] {
    let (out, long) = (way_of(q, p), far(p, q));
    let back = (long * 0.7).min(10.0);
    let b = on(p, out, -back);
    let (held, big) = ((w + ((v - w) * back) / long) / 2.0, (w / 2.0 + 3.2).max(8.6));
    let (left, right) = (out + PI / 2.0, out - PI / 2.0);
    [on(b, left, held), on(on(p, out, 2.5), left, big), on(p, out, 1.2), on(on(p, out, 2.5), right, big), on(b, right, held)]
}
/// A stroke along a path as one outline, its corners to their point.
fn stroke(path: &[P], ends: u8, [w0, w1]: [f64; 2], closed: bool) -> OriginShape {
    let n = path.len();
    let wide = |i: usize| w0 + ((w1 - w0) * i as f64) / (n as f64 - 1.0);
    let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for (i, &p) in path.iter().enumerate() {
        let (is_first, is_last) = (!closed && i == 0, !closed && i == n - 1);
        let (before, after) = (path[(i + n - 1) % n], path[(i + 1) % n]);
        let a = if is_first { way_of(p, after) } else { way_of(before, p) };
        let b = if is_last { a } else { way_of(p, after) };
        let half = atan2(sin(b - a), cos(b - a)) / 2.0;
        let long = wide(i) / 2.0 / cos(half).max(0.45);
        left.push(on(p, a + half + PI / 2.0, long));
        right.push(on(p, a + half + PI / 2.0, -long));
    }
    if closed {
        let size = |l: &[P]| (0..n).fold(0.0, |s, i| s + l[i][0] * l[(i + 1) % n][1] - l[i][1] * l[(i + 1) % n][0]).abs();
        return if size(&left) > size(&right) { (left, Some(right)) } else { (right, Some(left)) };
    }
    // (A curve's short steps that a flare goes over are left out.)
    let near = |p: P, q: P| length([p[0] - q[0], p[1] - q[1]]) <= 11.0;
    let (mut a, mut b) = (1, n - 1);
    while ends & 1 != 0 && a + 1 < b && near(path[a], path[0]) {
        a += 1;
    }
    while ends & 2 != 0 && b > a + 1 && near(path[b - 1], path[n - 1]) {
        b -= 1;
    }
    let mut line = left[a..b].to_vec();
    if ends & 2 != 0 {
        line.extend(foot(path[n - 1], path[b - 1], wide(n - 1), wide(b - 1)))
    } else {
        line.extend([left[n - 1], right[n - 1]])
    }
    line.extend(right[a..b].iter().rev());
    if ends & 1 != 0 {
        line.extend(foot(path[0], path[a], wide(0), wide(a)))
    } else {
        line.extend([right[0], left[0]])
    }
    (line, None)
}
