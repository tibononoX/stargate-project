//! The HUD's orbit mode (rust/docs/systems/the-jumpers-hud.md; the owner, 2026-12-26: "show orbit status in easy to read and understand way"): what the ground's
//! hologram is to hover. The world small over the sill, the jumper's orbit round it and the jumper on it, its lowest point always on the left, its highest on the
//! right, how high each is and how soon it is there; and in a word whether it stays up, comes down or leaves, with what that asks.
use core::f64::consts::{PI, TAU};
use core::fmt::Write;

use sim::space::Which;

use crate::hud_edge::{Edged, Laid};
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, GREEN, Ink, PALE, Painter, Pen, WHITE, Words};
use crate::hud_signs::{Sign, laid};
use crate::piloting::Piloting;

type V3 = [f64; 3];

/// Its orbit round what holds it: how far that one's ground is from its middle, m, and where space begins over it; how round it is and how wide (its half
/// parameter, m); how far round from its lowest it is now, radians; its turning's worth (m²/s); its pull; how fast it goes, m/s. How it lies: its middle from
/// the planet's (m, in the land's ways), the ways to its lowest and square to that, on ahead; how the ground under it turns, radians a second.
/// How far from its middle it is held, m; whether it has air.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    pub(crate) ground: f64,
    air: f64,
    e: f64,
    l: f64,
    pub(crate) angle: f64,
    pub(crate) turns: f64,
    mu: f64,
    goes: f64,
    pub(crate) mid: V3,
    lies: [V3; 2],
    pub(crate) spin: V3,
    reach: f64,
    pub(crate) airs: bool,
}
/// Whether it stays up; comes down into the air (or so near a ground with none) in so long, s; leaves for good.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Holds {
    Stays,
    Falls(f64),
    Leaves,
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// What holds the jumper: the moon that carries it, the body whose pull holds it far out, its sun too, or its world. Where its middle is from its world's; the
/// jumper from that one, and how it goes as the stars see it (m, m/s; all in the land's ways); its pull; its ground, and where space begins over it, from its middle;
/// how far it holds, m; how its ground turns, where that is told, and whether it has air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct By {
    pub key: Which,
    pub at: V3,
    pub p: V3,
    pub v: V3,
    pub mu: f64,
    pub near: [f64; 2],
    reach: f64,
    spin: V3,
    airs: bool,
}
impl By {
    pub fn now(p: &Piloting, radius: f64, sea: Option<f64>) -> Option<By> {
        let (f, flight) = (&p.flying, p.flying.ship.flight());
        let home = sim::flying::tops(p.here()?, flight).0;
        let a = f.aloft.as_ref()?;
        let body = |key| p.bodies().iter().find(|b| b.key == key);
        // (All of it in the land's ways, as the jumper is kept in them; its speed as the stars have it: by a moon near its world, it has it so already.)
        let turning = if f.carry.is_some_and(|c| c.share >= 0.5) && f.far.is_none() { [0.0; 3] } else { cross(p.spin(), a.p) };
        let v = [0, 1, 2].map(|k| a.v[k] + turning[k]);
        let round = |key, reach: Option<f64>| {
            let b = body(key)?;
            let near = [b.radius, b.radius + sim::flying::meets(b, home, flight).top];
            Some(By {
                key,
                at: b.at,
                p: [0, 1, 2].map(|k| a.p[k] - b.at[k]),
                v,
                mu: sim::drive::GM_EARTH * b.mass,
                near,
                reach: reach.unwrap_or(b.sphere),
                spin: [0.0; 3],
                airs: false,
            })
        };
        if let Some(c) = f.carry.as_ref().filter(|c| c.share >= 0.5) {
            return round(c.key, Some(c.reach));
        }
        if let Some(far) = f.far.as_ref().filter(|far| far.of != Which::Home) {
            return round(far.of, None);
        }
        let ground = radius + sea.unwrap_or(0.0);
        let reach = body(Which::Home).map_or(f64::INFINITY, |b| b.sphere);
        Some(By { key: Which::Home, at: [0.0; 3], p: a.p, v, mu: p.gravity() * radius * radius, near: [ground, ground + home.top], reach, spin: p.spin(), airs: p.air().is_some() })
    }
}

impl Orbit {
    /// From its place and its speed about the middle of what holds it (as the stars see it), that one's pull, its ground and where space begins over it.
    pub fn of(p: V3, v: V3, mu: f64, [ground, air]: [f64; 2]) -> Option<Orbit> {
        let (r, h) = (dot(p, p).sqrt(), cross(p, v));
        let turns = dot(h, h).sqrt();
        if r < 1.0 || turns < 1.0 || mu <= 0.0 {
            return None;
        }
        let l = turns * turns / mu;
        // (How round it is, along the way to its lowest and square to it: from how far it is, and how fast it goes up.)
        let (on, off) = (l / r - 1.0, dot(p, v) / r * turns / mu);
        let angle = off.atan2(on).rem_euclid(TAU);
        let ((s, c), up, ahead) = (angle.sin_cos(), p.map(|q| q / r), cross(h, p).map(|q| q / (turns * r)));
        let lies = [[0, 1, 2].map(|k| c * up[k] - s * ahead[k]), [0, 1, 2].map(|k| s * up[k] + c * ahead[k])];
        Some(Orbit { ground, air, e: on.hypot(off), l, angle, turns, mu, goes: dot(v, v).sqrt(), mid: [0.0; 3], lies, spin: [0.0; 3], reach: f64::INFINITY, airs: true })
    }
    /// The jumper's now, round what holds it.
    pub fn now(p: &Piloting, radius: f64, sea: Option<f64>) -> Option<Orbit> {
        let by = By::now(p, radius, sea)?;
        Orbit::of(by.p, by.v, by.mu, by.near).map(|o| Orbit { mid: by.at, spin: by.spin, reach: by.reach, airs: by.airs, ..o })
    }
    /// The way from its middle so far round from its lowest.
    pub(crate) fn way(&self, angle: f64) -> V3 {
        let (s, c) = angle.sin_cos();
        [0, 1, 2].map(|k| c * self.lies[0][k] + s * self.lies[1][k])
    }
    /// How far round from where it is it is followed: once round; to where it comes into the air; to as far as it ever goes round, leaving.
    pub(crate) fn ends(&self) -> f64 {
        let round = |r: f64| ((self.l / r - 1.0) / self.e.max(1e-12)).clamp(-1.0, 1.0).acos();
        match self.holds() {
            Holds::Falls(_) => (TAU - round(self.air) - self.angle).rem_euclid(TAU),
            Holds::Stays => TAU,
            Holds::Leaves => {
                let out = self.at(self.angle).is_none_or(|r| r >= self.reach);
                (round(if out { f64::INFINITY } else { self.reach }) - self.angle).rem_euclid(TAU)
            }
        }
    }
    /// How far from the middle it is so far round.
    pub(crate) fn at(&self, angle: f64) -> Option<f64> {
        let k = 1.0 + self.e * angle.cos();
        (k > 1e-6).then(|| self.l / k)
    }
    fn low(&self) -> f64 {
        self.l / (1.0 + self.e)
    }
    fn high(&self) -> Option<f64> {
        (self.e < 1.0 - 1e-6).then(|| self.l / (1.0 - self.e))
    }
    /// How long to so far round from its lowest, s, on ahead: what it sweeps, piece by piece.
    pub(crate) fn till(&self, angle: f64) -> f64 {
        const PIECES: usize = 256;
        let on = (angle - self.angle).rem_euclid(TAU);
        let step = on / PIECES as f64;
        (0..PIECES).filter_map(|k| self.at(self.angle + (k as f64 + 0.5) * step)).map(|r| r * r / self.turns * step).sum()
    }
    /// How long once round, s.
    fn round(&self) -> Option<f64> {
        self.high().map(|h| TAU * ((h + self.low()) / 2.0).powi(3).sqrt() / self.mu.sqrt())
    }
    pub fn holds(&self) -> Holds {
        let back = self.high().is_some_and(|h| h <= self.reach);
        if self.low() < self.air && (back || self.angle > PI) {
            // (Where it comes in on its way to its lowest; in it already: now.)
            let meets = ((self.l / self.air - 1.0) / self.e.max(1e-12)).clamp(-1.0, 1.0).acos();
            let inside = self.at(self.angle).is_some_and(|r| r <= self.air);
            return Holds::Falls(if inside { 0.0 } else { self.till(TAU - meets) });
        }
        if back { Holds::Stays } else { Holds::Leaves }
    }
    /// How much faster it must go to stay up, m/s, or (less than nothing) slower not to leave, the way it goes now; none where no speed that way would do: too steep.
    fn asks(&self) -> Option<f64> {
        let r = self.at(self.angle)?;
        let level = self.turns / self.goes;
        // (As fast as brings its lowest to where the air ends, and its highest to as far as it is held.)
        let slowest = 2.0 * self.mu * (1.0 / self.air - 1.0 / r) / ((level / self.air).powi(2) - 1.0);
        let fastest = 2.0 * self.mu * (1.0 / r - 1.0 / self.reach) / (1.0 - (level / self.reach).powi(2));
        if r <= self.air || r >= self.reach || level <= self.air || slowest > fastest {
            return None;
        }
        match self.holds() {
            Holds::Stays => Some(0.0),
            Holds::Falls(_) => Some(slowest.sqrt() - self.goes),
            Holds::Leaves => Some(fastest.sqrt() - self.goes),
        }
    }
}

/// Half of the picture at the most, points; how high its middle is over the sill; the least its world's ball is drawn.
const WIDE: f64 = 54.0;
const LEAST: f64 = 2.5;
const UP: f64 = 96.0;
/// Half as wide as all of it is, its words too.
const SIDE: f64 = WIDE + 88.0;
/// So far beside the sill's middle it stands, points; how high all of it is over it.
const ASIDE: f64 = 270.0;
const TOP: f64 = UP + WIDE + 56.0;
/// Its orbit is drawn in so many pieces.
const PIECES: usize = 72;
/// How it is drawn, to its true scale (the owner, 2026-12-26, of heights drawn larger near the ground: "That orbit shape doesn't look right"): points a metre, and
/// how far to the right of the picture's middle its world's is. Its world and all its orbit as wide as the picture; one that leaves, as far as it is seen by.
fn framed(o: &Orbit) -> (f64, f64) {
    let near = o.low().max(o.ground);
    let seen = || (3.0 * near).max(1.3 * o.at(o.angle).unwrap_or(near));
    let far = o.high().filter(|_| o.holds() != Holds::Leaves).unwrap_or_else(seen).max(o.ground);
    let scale = 2.0 * WIDE / (near + far);
    (scale, (near - far) / 2.0 * scale)
}
/// A place of its orbit from the picture's middle, points: its lowest on the left, and it goes round against the clock. None past the picture, leaving.
fn drawn(o: &Orbit, (scale, world): (f64, f64), angle: f64) -> Option<[f64; 2]> {
    let r = o.at(angle)? * scale;
    let q = [world - r * angle.cos(), -r * angle.sin()];
    (q[0].hypot(q[1]) < WIDE + 1.0).then_some(q)
}
/// So many seconds, said shortly.
pub(crate) fn soon(t: f64, w: &mut Words) {
    if t < 2.0 * 86_400.0 {
        crate::hud_space::time(t, w);
    } else {
        w.grouped((t / 86_400.0).round());
        let _ = write!(w, " days");
    }
}

/// Where it stands on the sill (px), its ways right and up there: beside its middle, on the side its speed and height are, so that the planet is seen ahead, and its
/// orbit on it.
fn stands(l: &Laid<'_>, e: &Edged, unit: f64) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    let (foot, right, up) = crate::hud_holo::foot(l, e.sign)?;
    let side = if e.figures.is_some_and(|b| 0.5 * (b[0] + b[2]) < foot[0]) { -ASIDE } else { ASIDE };
    Some((core::array::from_fn(|k| foot[k] + right[k] * side * unit), right, up))
}
/// The box the picture and its words take on the window (left, top, right, bottom; px): nothing else is told there.
pub fn taken(l: &Laid<'_>, e: &Edged, unit: f64) -> Option<[f64; 4]> {
    let (foot, right, up) = stands(l, e, unit)?;
    let at = |x: f64, y: f64| [0, 1].map(|k| foot[k] + (right[k] * x + up[k] * y) * unit);
    let (side, top) = (SIDE + 34.0, TOP + 26.0);
    let [a, b, c, d] = [at(-side, 20.0), at(side, 20.0), at(-side, top), at(side, top)];
    let of = |k: usize, f: fn(f64, f64) -> f64| f(f(a[k], b[k]), f(c[k], d[k]));
    Some([of(0, f64::min), of(1, f64::min), of(0, f64::max), of(1, f64::max)])
}
/// The picture and what it says, so much of it there (0 to 1), out of the sill's middle (`foot`, its ways right and up on the window).
pub fn orbit(p: &mut Painter, l: &Laid<'_>, e: &Edged, o: &Orbit, much: f64) {
    let Some((foot, right, up)) = stands(l, e, p.unit).filter(|_| much > 0.01) else { return };
    let (u, all) = (p.unit, p.marks.len());
    let at = |x: f64, y: f64| [foot[0] + (right[0] * x + up[0] * y) * u, foot[1] + (right[1] * x + up[1] * y) * u];
    crate::hud_holo::beam(p, (foot, right, up));
    let from = p.marks.len();
    let holds = o.holds();
    let colour = if holds == Holds::Stays { CYAN } else { AMBER };
    let (scale, world) = framed(o);
    let on = |angle: f64| drawn(o, (scale, world), angle).map(|[x, y]| at(x, UP + y));
    p.round(at(world, UP), (o.ground * scale).max(LEAST), &Pen::of(BLUE, 0.95, 1.4), 0.34, [0.0, TAU]);
    p.round(at(world, UP), (o.air * scale).max(LEAST), &Pen { edge: 0.0, ..Pen::of(PALE, 0.3, 1.0) }, 0.0, [0.0, TAU]);
    // (One that comes down, all of it, faint, through its world too: how far it is from going round.)
    if matches!(holds, Holds::Falls(_)) {
        for k in 0..PIECES {
            let [a, b] = [k, k + 1].map(|k| on(TAU * k as f64 / PIECES as f64));
            if let (Some(a), Some(b)) = (a, b) {
                p.line(a, b, &Pen { edge: 0.0, ..Pen::of(colour, 0.38, 1.2) });
            }
        }
    }
    // (What is ahead of it as bright as can be, what it has gone by fainter; ended where it comes into the air, or leaves.)
    let ends = o.ends();
    for k in 0..PIECES {
        let [a, b] = [k, k + 1].map(|k| on(o.angle + ends * k as f64 / PIECES as f64));
        if let (Some(a), Some(b)) = (a, b) {
            p.line(a, b, &Pen::of(colour, 1.0 - 0.6 * (k as f32 / PIECES as f32), 2.0));
        }
    }
    let ink = Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.4 };
    let mut words = Words::default();
    // (Its sign beside how high, and under that how soon.)
    let said = |p: &mut Painter, w: &mut Words, sign: Sign, (r, angle): (f64, f64), (x, align): (f64, Align)| {
        w.clear();
        let unit = crate::hud_painter::height(r - o.ground, w);
        let _ = write!(w, " {unit}");
        let way = if align == Align::Start { 1.0 } else { -1.0 };
        let c = at(x + 7.0 * way, UP + 6.5);
        laid(p, c, sign, &Pen::of(PALE, 1.0, 1.5), 1.05);
        p.word(at(x + 19.0 * way, UP + 1.0), w.as_str(), &Ink { size: 5, colour: WHITE, ..ink }, align);
        w.clear();
        soon(o.till(angle), w);
        p.word(at(x + 19.0 * way, UP - 14.0), w.as_str(), &ink, align);
    };
    // (The highest and the lowest: a mark on its path, how high, how soon; the lowest under the air is none it comes to.)
    let side = WIDE + 14.0;
    // (Coming down past its highest, it comes there no more.)
    if let Some(high) = o.high().filter(|_| (PI - o.angle).rem_euclid(TAU) <= ends) {
        if let Some(c) = on(PI) {
            p.diamond(c, 3.6, &Pen::of(WHITE, 1.0, 1.4));
        }
        said(p, &mut words, Sign::Peak, (high, PI), (side, Align::Start));
    }
    if o.low() >= o.air && (o.high().is_some() || o.angle > PI) {
        if let Some(c) = on(0.0) {
            p.diamond(c, 3.6, &Pen::of(WHITE, 1.0, 1.4));
        }
        said(p, &mut words, Sign::Low, (o.low(), 0.0), (-side, Align::End));
    }
    // (The jumper, pointing the way it goes.)
    if let (Some(a), Some(b)) = (on(o.angle), on(o.angle + 0.02)) {
        let n = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        let (x, y) = ((b[0] - a[0]) / n * u, (b[1] - a[1]) / n * u);
        let c = |on: f64, aside: f64| [a[0] + x * on - y * aside, a[1] + y * on + x * aside];
        p.triangle([c(4.5, 0.0), c(-2.5, 2.2), c(-2.5, -2.2)], GOLD, 1.0);
    }
    // (Whether it stays up, in a sign, and in how long it is once round, or down; under that how much faster or slower keeps it up.)
    let (sign, tint) = match holds {
        Holds::Stays => (Sign::Stays, GREEN),
        Holds::Falls(_) => (Sign::Falls, AMBER),
        Holds::Leaves => (Sign::Leaves, AMBER),
    };
    let row = |p: &mut Painter, y: f64, sign: Sign, (tint, k): ([f32; 3], f64), words: &Words, ink: &Ink| {
        let wide = p.wide(words.as_str(), ink) / u;
        let gap = if wide > 0.0 { 7.0 } else { 0.0 };
        let left = -0.5 * (12.0 * k + gap + wide);
        laid(p, at(left + 6.0 * k, y + 5.5), sign, &Pen::of(tint, 1.0, 1.8).glowing(3.0), k);
        p.word(at(left + 12.0 * k + gap, y), words.as_str(), ink, Align::Start);
    };
    words.clear();
    match holds {
        Holds::Stays => soon(o.round().unwrap_or(0.0), &mut words),
        Holds::Falls(t) => soon(t, &mut words),
        Holds::Leaves => {}
    }
    row(p, UP + WIDE + 32.0, sign, (tint, 1.7), &words, &Ink { size: 5, colour: tint, ..ink });
    if let Some(asks) = o.asks().filter(|a| a.abs() >= 1.0) {
        so_fast(asks, &mut words);
        row(p, UP + WIDE + 9.0, if asks > 0.0 { Sign::Faster } else { Sign::Slower }, (WHITE, 1.0), &words, &ink);
    }
    // (A soft pane under it all: over a bright world its thin lines were lost.)
    let [a, b, c] = [at(-SIDE - 34.0, TOP + 26.0), at(SIDE + 34.0, TOP + 26.0), at(-SIDE - 34.0, 34.0)];
    p.pane_piece(from, [a, b, c], 44.0, 0.3, (0.0, (c[1] - a[1]).abs(), Some([a[0], b[0]])));
    p.dimmed(all, much as f32);
}

/// How much faster or slower, m/s: to the metre while one can thrust so finely, then as speed is said.
fn so_fast(asks: f64, words: &mut Words) {
    words.clear();
    if asks.abs() < 10_000.0 {
        words.grouped(asks.abs().ceil());
        let _ = write!(words, " m/s");
    } else {
        let unit = crate::hud_painter::speed(asks, words);
        let _ = write!(words, " {unit}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6.371e6;
    const MU: f64 = 3.986e14;
    fn of(high: f64, [up, on]: [f64; 2]) -> Orbit {
        Orbit::of([0.0, R + high, 0.0], [on, up, 0.0], MU, [R, R + 1.0e5]).unwrap()
    }
    /// A round one stays up, once round in an hour and a half; faster it goes higher, and leaves past what holds it; slower it comes down, as soon as is swept.
    #[test]
    fn it_says_whether_it_stays() {
        let round = (MU / (R + 4.0e5)).sqrt();
        let o = of(4.0e5, [0.0, round]);
        assert!(o.holds() == Holds::Stays && (o.round().unwrap() - 5545.0).abs() < 10.0 && (o.low() - R - 4.0e5).abs() < 10.0, "{o:?}");
        let o = of(4.0e5, [0.0, round + 200.0]);
        assert!(o.holds() == Holds::Stays && o.angle.min(TAU - o.angle) < 1e-6 && o.high().unwrap() > R + 1.0e6);
        // (Half a turn from its lowest to its highest: half as long as once round.)
        assert!((o.till(PI) / o.round().unwrap() - 0.5).abs() < 1e-3);
        let o = of(4.0e5, [0.0, round * 1.5]);
        assert!(o.holds() == Holds::Leaves && o.asks().unwrap() < 0.0 && o.high().is_none());
        let o = of(4.0e5, [0.0, round - 200.0]);
        let Holds::Falls(t) = o.holds() else { panic!("{o:?}") };
        assert!((600.0..2800.0).contains(&t) && (50.0..200.0).contains(&o.asks().unwrap()), "{t} {:?}", o.asks());
        // (Falling almost straight from 400 km to 100: 4 min and more, by the sums of anything let go there.)
        let Holds::Falls(t) = of(4.0e5, [0.0, 10.0]).holds() else { panic!() };
        assert!((250.0..275.0).contains(&t), "{t}");
        // (Come from far, going by: it leaves; come straight at it: down.)
        assert_eq!(of(4.0e7, [-9_000.0, 6_000.0]).holds(), Holds::Leaves);
        assert!(matches!(of(4.0e7, [-9_000.0, 100.0]).holds(), Holds::Falls(_)));
    }
    /// What it asks is so, whichever way it goes: that much faster it stays up, that much slower it does not leave; with none asked, no speed that way stays.
    #[test]
    fn what_it_asks_is_so() {
        let held = |v: [f64; 2]| Orbit { reach: 9.0e8, ..of(4.0e5, v) };
        let mut told = [0; 3];
        for steep in [-0.8, -0.4, -0.2, -0.05, 0.0, 0.05, 0.2, 0.4, 0.8_f64] {
            for fast in [3_000.0, 6_000.0, 7_400.0, 9_000.0, 10_840.0, 11_500.0, 20_000.0] {
                let going = |v: f64| [v * steep.sin(), v * steep.cos()];
                let o = held(going(fast));
                match (o.holds(), o.asks()) {
                    (Holds::Stays, _) => told[0] += 1,
                    (_, Some(more)) => {
                        told[1] += 1;
                        let by = more.signum() * 0.5;
                        assert!(held(going(fast + more + by)).holds() == Holds::Stays && held(going(fast + more - by)).holds() != Holds::Stays, "{steep} {fast}: {more}");
                    }
                    (_, None) => {
                        told[2] += 1;
                        assert!((1..240).all(|k| held(going(f64::from(k) * 100.0)).holds() != Holds::Stays), "{steep} {fast}");
                    }
                }
            }
        }
        // (Just under what leaves for good, past where its world holds it: it leaves.)
        assert!(told.iter().all(|n| *n > 2) && held([0.0, 10_840.0]).holds() == Holds::Leaves && of(4.0e5, [0.0, 10_840.0]).holds() == Holds::Stays, "{told:?}");
    }
    /// It is drawn to its true scale, whole, within its picture: its lowest on the left edge, its highest on the right, its world's ball as large beside them as it is.
    #[test]
    fn it_is_drawn_to_scale() {
        let round = (MU / (R + 4.0e5)).sqrt();
        for more in [0.0, 200.0, 2_300.0, 3_100.0] {
            let o = of(4.0e5, [0.0, round + more]);
            let (scale, world) = framed(&o);
            let [low, high] = [0.0, PI].map(|a| drawn(&o, (scale, world), a).unwrap());
            assert!((low[0] + WIDE).abs() < 1e-6 && (high[0] - WIDE).abs() < 1e-6 && low[1].abs() < 1e-6 && high[1].abs() < 1e-6, "{low:?} {high:?}");
            assert!(((world - low[0]) / (R * scale) - o.low() / R).abs() < 1e-9 && ((high[0] - world) / (R * scale) - o.high().unwrap() / R).abs() < 1e-9);
            assert!((0..100).all(|k| drawn(&o, (scale, world), f64::from(k) / 100.0 * TAU).is_some()), "{more}: whole");
        }
        // (Its ball within the picture whatever it does; the jumper too.)
        for v in [[0.0, round - 2_000.0], [0.0, 10.0], [0.0, round * 1.5], [9_000.0, 9_000.0]] {
            let o = of(4.0e5, v);
            let (scale, world) = framed(&o);
            assert!(world - R * scale > -WIDE - 1e-6 && world + R * scale < WIDE + 1e-6 && drawn(&o, (scale, world), o.angle).is_some(), "{v:?}");
        }
    }
}
