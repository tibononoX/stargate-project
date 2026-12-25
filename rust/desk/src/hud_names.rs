//! Names that lie on the land's rivers and ranges, seen from high up (rust/docs/systems/the-jumpers-hud-places.md; docs/rust-plan/16-flying-better/07-on-the-land.md,
//! step 4): what it is and one true figure (a river's length, a range's highest), in large faint letters along its course as it falls on the window, turned to
//! be read. Each keeps to its own place on the land while it can be read there; three at the most, never one over another, nor over the displays, the middle
//! of the view faint. Gone some 5 km over the ground.
use core::fmt::Write;

use base::sums::smooth;
use web_time::Instant;
use world::tiles::courses::{Of, courses};
use world::worlds::Placed;

use crate::hud_painter::{Ink, PALE, Painter, Words};
use crate::hud_places::Here;

type P2 = [f64; 2];
type V3 = [f64; 3];
/// They come in between so high over the ground, m, and go between so high.
const FROM: P2 = [5_000.0, 8_000.0];
const TO: P2 = [1_500_000.0, 3_000_000.0];
/// How strong; how much of that at the very middle of the view, whole so far off it (radians).
const STRONG: f64 = 0.6;
const MIDDLE: f64 = 0.45;
const OFF: f64 = 0.17;
/// So many at once; a line looked over for one more, so often, s; a line's places one is held at: every so many of its points.
const AT_ONCE: usize = 3;
const LOOKS: f64 = 0.05;
const EVERY: usize = 3;
/// They come and go in so long, s.
const COMES: f64 = 0.5;
/// Its letters' size (its place among the sizes), the room between them (points).
const LARGE: usize = 0;
const APART: f64 = 5.0;
/// A line is looked at along so many of its points each way from where its name is held; the land there seen no flatter than this (the sine of how steeply).
const EACH_WAY: usize = 12;
const FLAT: f64 = 0.1;
/// How far its word's middle may be off the straight from end to end, of its width; how far the course may leave the curve the word lies on, in letters'
/// heights.
const BENDS: f64 = 0.16;
const LEAVES: f64 = 1.6;
/// One laid may go so many times past either while it goes.
const LOOSE: f64 = 1.7;
/// Two names keep so far apart, in letters' heights; a new one, so much farther.
const CLEAR: f64 = 2.0;
const NEW: f64 = 1.8;
/// So many letters' places of the names laid this frame are kept.
const KEPT: usize = 3 * (ALONG + 1);
const ALONG: usize = 14;
/// A line has no more points than that.
const POINTS: usize = 128;

struct Line {
    /// Places from the planet's middle, m.
    along: Vec<V3>,
    middle: V3,
    /// How far round the planet it goes from its middle, radians.
    round: f64,
    of: Of,
    word: Words,
}
/// A name laid: its line, the point it is held at, whether it reads from its line's end; how much of it there is.
#[derive(Clone, Copy, Debug)]
struct Laid {
    line: usize,
    at: usize,
    back: bool,
    shown: f64,
}
#[derive(Default)]
pub struct Names {
    lines: Vec<Line>,
    laid: [Option<Laid>; AT_ONCE],
    /// The next line looked over, how long since the last was; when it was last laid.
    next: usize,
    since: f64,
    last: Option<Instant>,
}
/// Where names' letters are this frame, px.
struct Taken {
    at: [P2; KEPT],
    many: usize,
}
impl Taken {
    fn near(&self, w: P2, r: f64) -> bool {
        self.at[..self.many].iter().any(|q| (q[0] - w[0]).hypot(q[1] - w[1]) < r)
    }
    fn take(&mut self, w: P2) {
        if self.many < KEPT {
            self.at[self.many] = w;
            self.many += 1;
        }
    }
}

impl Names {
    /// A world's: its lines, found once, on its ground as `coarse` has it (m over the gate's).
    pub fn of(place: &Placed, coarse: &dyn Fn(V3) -> f64) -> Names {
        let mut names = Names::default();
        let (m, r) = (&place.mapped, place.globe.radius);
        for c in courses(&m.plan, &m.map, &m.planes).into_iter().filter(|c| (3..=POINTS).contains(&c.along.len())) {
            let mut word = Words::default();
            let _ = word.write_str(if c.of == Of::River { "RIVER  " } else { "MOUNTAINS  " });
            word.grouped(if c.of == Of::River { c.long } else { c.great });
            let _ = word.write_str(if c.of == Of::River { " km" } else { " m" });
            let out = |d: &V3| {
                let way = place.globe.from_map(*d);
                way.map(|v| v * (r + coarse(way)))
            };
            let along: Vec<V3> = c.along.iter().map(out).collect();
            let middle = unit(along[along.len() / 2]);
            let round = along.iter().map(|p| dot(unit(*p), middle).clamp(-1.0, 1.0).acos()).fold(0.0, f64::max);
            names.lines.push(Line { along, middle, round, of: c.of, word });
        }
        names
    }

    /// Laid this frame from the eye, the jumper so high over the ground (m); those there before kept where they are, one more looked for; none wanted: they go.
    /// `opened`: the boxes of the places' own words.
    pub fn lay(&mut self, p: &mut Painter, h: &Here<'_>, (high, wanted): (f64, bool), opened: &[[f64; 4]]) {
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(0.0, |t| (now - t).as_secs_f64().min(0.1));
        let much = smooth(FROM[0], FROM[1], high) * (1.0 - smooth(TO[0], TO[1], high));
        let wanted = wanted && much > 0.0;
        if !wanted && self.laid.iter().all(Option::is_none) {
            return;
        }
        let mut taken = Taken { at: [[0.0; 2]; KEPT], many: 0 };
        let mut laid = self.laid;
        for slot in &mut laid {
            let Some(n) = slot else { continue };
            let seen = self.seen(h, n.line, n.at.saturating_sub(EACH_WAY)..n.at + EACH_WAY + 1);
            let half = self.half(p, n.line);
            let Some((c, by)) = self.fitted(p, (n.line, n.at, half), &seen).filter(|c| c.1 < LOOSE && h.glass.clear_at(c.0.mid)) else {
                *slot = None;
                continue;
            };
            let stays = wanted && by <= 1.0 && free(p, h, &c, (&taken, CLEAR), opened);
            let by = if stays { dt } else { -dt };
            n.shown = (n.shown + by / COMES).min(1.0);
            if n.shown <= 0.0 {
                *slot = None;
                continue;
            }
            n.back = c.back(n.back);
            let c = if n.back { c.turned() } else { c };
            word(p, h, (&self.lines[n.line], &c), much * n.shown);
            (0..=ALONG).for_each(|k| taken.take(c.at(k as f64 / ALONG as f64)));
        }
        // (One more, where there is room for it: the one held the nearest to what one looks at.)
        self.since += dt;
        let room = wanted && !self.lines.is_empty() && self.since >= LOOKS;
        if let Some(slot) = laid.iter_mut().find(|s| s.is_none()).filter(|_| room) {
            self.since = 0.0;
            // (The next in reach: those that are not cost nothing.)
            for _ in 0..self.lines.len() {
                let line = self.next % self.lines.len();
                self.next = line + 1;
                if self.in_reach(line, h) && !self.laid.iter().flatten().any(|n| n.line == line) {
                    *slot = self.found(p, h, line, (&taken, opened));
                    break;
                }
            }
        }
        self.laid = laid;
    }
    /// Where a name of that line may be held now: the nearest to the middle of the view of its places where it lies well, on nothing.
    fn found(&self, p: &Painter, h: &Here<'_>, line: usize, (taken, opened): (&Taken, &[[f64; 4]])) -> Option<Laid> {
        let (seen, half) = (self.seen(h, line, 0..POINTS), self.half(p, line));
        // (Nearest first, so that what costs is asked of few: one is taken as soon as it does.)
        let mut near = [(f64::INFINITY, 0); POINTS / EVERY + 1];
        for (n, at) in near.iter_mut().zip((0..self.lines[line].along.len()).step_by(EVERY)) {
            let from_middle = |w: P2| (w[0] - 0.5 * h.glass.lens.size[0]).hypot(w[1] - 0.5 * h.glass.lens.size[1]);
            *n = (seen[at].map_or(f64::INFINITY, from_middle), at);
        }
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        near.iter().take_while(|n| n.0.is_finite()).find_map(|&(_, at)| {
            let (c, _) = self.fitted(p, (line, at, half), &seen).filter(|(_, by)| *by < 0.8)?;
            free(p, h, &c, (taken, CLEAR + NEW), opened).then_some(Laid { line, at, back: c.b[0] < c.a[0], shown: 0.0 })
        })
    }
    /// Half as long as a line's word is, px, a little room with it.
    fn half(&self, p: &Painter, line: usize) -> f64 {
        0.5 * p.wide(self.lines[line].word.as_str(), &ink(1.0)) + 6.0 * p.unit
    }
    /// Whether any of a line is this side of the planet's edge.
    fn in_reach(&self, line: usize, h: &Here<'_>) -> bool {
        let (l, r) = (&self.lines[line], h.from.radius);
        let horizon = (r / (r + h.from.at.y.max(0.0))).acos();
        dot(l.middle, h.from.at.up).clamp(-1.0, 1.0).acos() < horizon + l.round
    }
    /// Where some of a line's points are on the window, those seen this side of the planet's edge, and steeply enough.
    fn seen(&self, h: &Here<'_>, line: usize, some: core::ops::Range<usize>) -> [Option<P2>; POINTS] {
        let l = &self.lines[line].along;
        let mut out = [None; POINTS];
        let eye = h.from.at.up.map(|v| v * (h.from.radius + h.from.at.y));
        for k in some.start..some.end.min(l.len()) {
            let to = unit(core::array::from_fn(|i| eye[i] - l[k][i]));
            if dot(unit(l[k]), to) > FLAT {
                out[k] = h.from.seen(l[k]).and_then(|e| h.glass.lens.on_window(h.glass.lens.turned(e)));
            }
        }
        out
    }
    /// The curve a line's name lies on, held at one of its points, `half` as long as its word; and how near it is to bending or leaving its course too much (1: as
    /// much as it may). None where the line does not go so far.
    fn fitted(&self, p: &Painter, (line, at, half): (usize, usize, f64), seen: &[Option<P2>; POINTS]) -> Option<(Curve, f64)> {
        let mid = seen[at]?;
        let last = self.lines[line].along.len() - 1;
        let one = walked(mid, half, (1..=EACH_WAY.min(at)).map(|k| seen[at - k]))?;
        let other = walked(mid, half, (1..=EACH_WAY.min(last - at)).map(|k| seen[at + k]))?;
        let c = Curve { a: one.0, mid, b: other.0 };
        let passed = (1..=one.1).filter_map(|k| seen[at - k]).chain((1..=other.1).filter_map(|k| seen[at + k]));
        let leaves = passed.map(|w| c.off(w)).fold(0.0, f64::max) / (LEAVES * p.cap(LARGE).max(1.0));
        Some((c, leaves.max(c.bends() / BENDS)))
    }
}
/// From a place along others till so far, px, is gone: where that is, and how many it went past; none where they end before.
fn walked(from: P2, far: f64, along: impl Iterator<Item = Option<P2>>) -> Option<(P2, usize)> {
    let (mut at, mut left) = (from, far);
    for (k, to) in along.enumerate() {
        let to = to?;
        let d = (to[0] - at[0]).hypot(to[1] - at[1]);
        if d >= left {
            let s = left / d.max(1e-9);
            return Some(([at[0] + s * (to[0] - at[0]), at[1] + s * (to[1] - at[1])], k));
        }
        (at, left) = (to, left - d);
    }
    None
}
/// The curve a word lies on: from its one end through its middle to its other, px.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Curve {
    a: P2,
    mid: P2,
    b: P2,
}
impl Curve {
    /// What pulls it aside so that it goes through its middle.
    fn pull(&self) -> P2 {
        [0, 1].map(|k| 2.0 * self.mid[k] - 0.5 * (self.a[k] + self.b[k]))
    }
    fn at(&self, t: f64) -> P2 {
        let (q, s) = (self.pull(), 1.0 - t);
        [0, 1].map(|k| s * s * self.a[k] + 2.0 * s * t * q[k] + t * t * self.b[k])
    }
    /// Which way it goes there: a unit.
    fn way(&self, t: f64) -> P2 {
        let q = self.pull();
        let v = [0, 1].map(|k| (1.0 - t) * (q[k] - self.a[k]) + t * (self.b[k] - q[k]));
        let l = v[0].hypot(v[1]).max(1e-9);
        [v[0] / l, v[1] / l]
    }
    /// How far its middle is off the straight's between its ends, of their distance.
    fn bends(&self) -> f64 {
        let m = [0, 1].map(|k| self.mid[k] - 0.5 * (self.a[k] + self.b[k]));
        m[0].hypot(m[1]) / (self.b[0] - self.a[0]).hypot(self.b[1] - self.a[1]).max(1e-9)
    }
    /// How far off it a place is.
    fn off(&self, w: P2) -> f64 {
        let to = |p: P2, q: P2| {
            let (v, u) = ([q[0] - p[0], q[1] - p[1]], [w[0] - p[0], w[1] - p[1]]);
            let t = ((v[0] * u[0] + v[1] * u[1]) / (v[0] * v[0] + v[1] * v[1]).max(1e-9)).clamp(0.0, 1.0);
            (u[0] - t * v[0]).hypot(u[1] - t * v[1])
        };
        (0..8).map(|k| to(self.at(f64::from(k) / 8.0), self.at(f64::from(k + 1) / 8.0))).fold(f64::INFINITY, f64::min)
    }
    fn turned(&self) -> Curve {
        Curve { a: self.b, mid: self.mid, b: self.a }
    }
    /// Whether it reads from its other end: the way it did till that is plainly upside down, so that one straight up never flickers.
    fn back(&self, was: bool) -> bool {
        let right = (self.b[0] - self.a[0]) / (self.b[0] - self.a[0]).hypot(self.b[1] - self.a[1]).max(1e-9);
        right < if was { 0.15 } else { -0.15 }
    }
}
fn ink(alpha: f64) -> Ink {
    Ink { size: LARGE, colour: PALE, alpha: alpha as f32, spacing: APART }
}
/// Whether a name's curve lies on nothing: all of it through the glass, off the displays and the figures, the places' words, the destinations, and so far
/// (letters' heights) off the names laid.
fn free(p: &Painter, h: &Here<'_>, c: &Curve, (taken, by): (&Taken, f64), opened: &[[f64; 4]]) -> bool {
    let cap = p.cap(LARGE).max(1.0);
    let on = |b: &[f64; 4], w: P2| w[0] > b[0] - cap && w[0] < b[2] + cap && w[1] > b[1] - cap && w[1] < b[3] + cap;
    (0..=ALONG).map(|k| c.at(k as f64 / ALONG as f64)).all(|w| {
        h.glass.clear_at(w)
            && !h.glass.kept([w[0], w[1], w[0], w[1]], 1.5 * cap)
            && !h.glass.by_taken(w, 60.0 * p.unit)
            && !h.figures.iter().chain(opened).any(|b| on(b, w))
            && !taken.near(w, by * cap)
    })
}
/// A name laid on its curve: a river's over its water, a range's on its crest; fainter in the middle of the view.
fn word(p: &mut Painter, h: &Here<'_>, (l, c): (&Line, &Curve), much: f64) {
    let lens = h.glass.lens;
    let faint = |w: P2| {
        let off = ((w[0] - 0.5 * lens.size[0]).hypot(w[1] - 0.5 * lens.size[1]) / lens.focal).atan();
        (MIDDLE + (1.0 - MIDDLE) * smooth(0.3 * OFF, OFF, off)) as f32
    };
    let raised = p.cap(LARGE) * if l.of == Of::River { 0.7 } else { -0.5 };
    let long = p.wide(l.word.as_str(), &ink(1.0)) + 12.0 * p.unit;
    let at = |s: f64| {
        let t = 0.5 + s / long;
        (c.at(t), c.way(t))
    };
    p.along(l.word.as_str(), &ink(STRONG * much), raised, &at, &faint);
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|v| v / l)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word's curve goes as far each way along its line as it is wide, and no name lies where its line ends before.
    #[test]
    fn a_name_is_as_long_as_its_word_along_its_line() {
        let line = |n: usize| (1..=n).map(|k| Some([100.0 + 30.0 * k as f64, 50.0]));
        let (end, past) = walked([100.0, 50.0], 100.0, line(6)).expect("it goes so far");
        assert_eq!((end, past), ([200.0, 50.0], 3));
        assert!(walked([100.0, 50.0], 100.0, line(3)).is_none());
        assert!(walked([100.0, 50.0], 100.0, line(6).enumerate().map(|(k, w)| w.filter(|_| k != 1))).is_none(), "not past the planet's edge");
    }

    /// The curve goes through its ends and its middle, bends as its line does; a place of its line is told how far off it is.
    #[test]
    fn a_name_bends_with_its_line() {
        let c = Curve { a: [0.0, 0.0], mid: [100.0, 20.0], b: [200.0, 0.0] };
        assert_eq!([c.at(0.0), c.at(0.5), c.at(1.0)], [c.a, c.mid, c.b]);
        assert!((c.bends() - 0.1).abs() < 1e-9 && c.way(0.5) == [1.0, 0.0] && c.way(0.0)[1] > 0.3);
        assert!(c.off([100.0, 20.0]) < 0.5 && (c.off([100.0, 45.0]) - 25.0).abs() < 0.5);
        assert_eq!(c.turned().a, c.b);
    }

    /// It is turned to be read, and one that runs straight up the window keeps the way it had.
    #[test]
    fn a_name_is_turned_to_be_read_and_never_flickers() {
        let c = |x: f64| Curve { a: [0.0, 0.0], mid: [0.5 * x, 50.0], b: [x, 100.0] };
        assert!(c(-80.0).back(false) && !c(80.0).back(true));
        assert!(c(5.0).back(true) && c(-5.0).back(true) && !c(5.0).back(false) && !c(-5.0).back(false));
    }
}
