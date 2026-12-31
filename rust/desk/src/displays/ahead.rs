//! The land ahead of the jumper, for what is under it (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 5): its true
//! heights, read by a job off the frame's thread from the same squares the ground is drawn by, on a square of places that stays where it is on the world while the jumper goes
//! over it: only what comes in at its edges is read. The solids' program reads it (its first list), and the frame reads its own copy: the way ahead, what it meets, what covers a
//! place. No frame waits for it, nor asks for memory.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use draw::scene::Scene;
use world::moment::Chart;
use world::numbers::covers::Cover;
use world::other_world::Which;
use world::worlds::Placed;

use super::heights::{Reads, level};
use super::small::V3;

/// So many places a side: its own count of a place, over and over, is where it is in the list.
pub const SIDE: usize = 256;
const N: i64 = SIDE as i64;
/// How wide it is, in the strip's own lengths: the strip whichever way it lies in it, and room to go on in.
const COVERS: f64 = 1.3;
/// Read on once the strip's middle is so many places from its own.
const ON: i64 = 6;
/// Its chart laid anew once the jumper is so far from the chart's middle, m: lengths on it are true to a thousandth that far out.
const ANEW: f64 = 300_000.0;

/// A square of places: whose world, on which chart, how far apart (m), its first place's own count.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Square {
    which: Which,
    chart: Chart,
    step: f64,
    first: [i64; 2],
}
impl Square {
    /// Whether what one has is the other's too, where both are.
    fn same(&self, o: &Square) -> bool {
        self.which == o.which && self.chart == o.chart && self.step == o.step
    }
    fn has(&self, at: [i64; 2]) -> bool {
        (0..2).all(|k| (self.first[k]..self.first[k] + N).contains(&at[k]))
    }
}
fn place_of([i, j]: [i64; 2]) -> usize {
    (j.rem_euclid(N) * N + i.rem_euclid(N)) as usize
}

/// What is known of a place: how high it is, its water's top where it is wet, m over the gate's ground; whether it is wet (0 or 1), as the card is told; what covers it, and
/// whether it is the sea.
type High = [f32; 2];
type Covered = (Cover, bool);
struct Room {
    reads: Reads,
    ask: Option<(Arc<Placed>, Square)>,
    /// What it holds; none: not whole.
    held: Option<Square>,
    high: Vec<High>,
    covers: Vec<Covered>,
}

/// Where the jumper is and which way it goes over the land, on the square's chart: the square's own places a unit.
#[derive(Clone, Copy, Debug)]
pub struct Going {
    square: Square,
    radius: f64,
    /// Where it is on the chart, m; the way it goes there, and to its right.
    at: [f64; 2],
    on: [f64; 2],
    right: [f64; 2],
}

pub struct Ahead {
    hand: Hand<Room>,
    asked: Option<Square>,
    held: Option<Square>,
    chart: Option<(Which, Chart)>,
    high: Vec<High>,
    covers: Vec<Covered>,
    wanted: Option<Square>,
}
impl Default for Ahead {
    fn default() -> Ahead {
        let lists = || (vec![[0.0; 2]; SIDE * SIDE], vec![(Cover::Marsh, false); SIDE * SIDE]);
        let ((high, covers), (h, c)) = (lists(), lists());
        let room = Room { reads: Reads::default(), ask: None, held: None, high: h, covers: c };
        Ahead { hand: Hand::new(room, read), asked: None, held: None, chart: None, high, covers, wanted: None }
    }
}
impl Ahead {
    /// Over which land, going that way (`up`, the way out from the planet's middle; `on`, a level way), a strip so long (m) is looked at: asked for; what there is of it now.
    /// None: nothing of it yet.
    pub fn going(&mut self, place: &Placed, up: V3, on: V3, long: f64) -> Option<Going> {
        let which = place.mapped.facts.which;
        let radius = place.globe.radius;
        let far = |c: &Chart| {
            let [x, z] = c.flat(up, radius);
            x.hypot(z)
        };
        let chart = match self.chart {
            Some((w, c)) if w == which && far(&c) < ANEW => c,
            was => {
                // (Its ways carried on from the last one's: the lines on the ground keep the way they lie.)
                let turn = match was {
                    Some((w, c)) if w == which => c.frame(up),
                    _ => {
                        let [x, z] = level(up);
                        [x, up, z]
                    }
                };
                let c = Chart { turn, at_gate: false };
                self.chart = Some((which, c));
                c
            }
        };
        let told = |square: Square| told(square, up, on, radius);
        let step = COVERS * long / SIDE as f64;
        let mut square = Square { which, chart, step, first: [0; 2] };
        let g = told(square);
        square.first = core::array::from_fn(|k| ((g.at[k] + 0.5 * long * g.on[k]) / step).round() as i64 - N / 2);
        let near = |s: &Square| s.same(&square) && (0..2).all(|k| (s.first[k] - square.first[k]).abs() < ON);
        if !self.held.as_ref().is_some_and(near) {
            self.wanted = Some(square);
        }
        self.held.filter(|h| h.which == which).map(told)
    }
    /// Another card: given to it again.
    pub fn lost(&mut self) {
        (self.held, self.asked) = (None, None);
    }
    /// A frame: what was read taken and laid on the card, what is looked at asked for.
    pub fn beat(&mut self, pool: &Pool, place: &Arc<Placed>, queue: &draw::writes::Queue, scene: &Scene) {
        let wanted = self.wanted.take();
        if let Some(s) = self.asked {
            let (high, covers) = (&mut self.high, &mut self.covers);
            let took = self.hand.take(|room| {
                (room.held == Some(s)).then(|| {
                    high.copy_from_slice(&room.high);
                    covers.copy_from_slice(&room.covers);
                    scene.solids_high(queue, 0, high);
                })
            });
            match took {
                At::Working => return,
                At::Done(Some(())) => (self.held, self.asked) = (Some(s), None),
                At::Done(None) | At::Free | At::Failed => self.asked = None,
            }
        }
        if let Some(s) = wanted.filter(|s| s.which == place.mapped.facts.which && self.held != Some(*s)) {
            let place = place.clone();
            if self.hand.ask(pool, Need::Ahead, move |room| room.ask = Some((place, s))) {
                self.asked = Some(s);
            }
        }
    }
    /// How high it is so far ahead and so far to the right, m, and whether it is wet; none: not known.
    pub fn high(&self, g: &Going, ahead: f64, right: f64) -> Option<(f64, bool)> {
        let on = g.on(ahead, right);
        let f = on.map(f64::floor);
        let i = f.map(|v| v as i64);
        if self.held != Some(g.square) || !g.square.has(i) || !g.square.has([i[0] + 1, i[1] + 1]) {
            return None;
        }
        let v = |a: i64, b: i64| self.high[place_of([i[0] + a, i[1] + b])];
        let ([s, t], [a, b, c, d]) = ([on[0] - f[0], on[1] - f[1]], [v(0, 0), v(1, 0), v(0, 1), v(1, 1)]);
        let of = |k: usize| {
            let [a, b, c, d] = [a, b, c, d].map(|q| f64::from(q[k]));
            (a + (b - a) * s) * (1.0 - t) + (c + (d - c) * s) * t
        };
        Some((of(0), of(1) > 0.5))
    }
    /// What covers the ground there; whether it is the sea, and whether it is under other water.
    pub fn cover(&self, g: &Going, ahead: f64, right: f64) -> Option<(Cover, bool, bool)> {
        let i = g.on(ahead, right).map(|v| v.round() as i64);
        (self.held == Some(g.square) && g.square.has(i)).then(|| {
            let k = place_of(i);
            let (c, sea) = self.covers[k];
            (c, sea, self.high[k][1] > 0.5)
        })
    }
}
impl Going {
    fn on(&self, ahead: f64, right: f64) -> [f64; 2] {
        core::array::from_fn(|k| (self.at[k] + self.on[k] * ahead + self.right[k] * right) / self.square.step)
    }
    /// The same land from the same place, looked along another level way.
    pub fn toward(&self, up: V3, on: V3) -> Going {
        told(self.square, up, on, self.radius)
    }
    /// How long a strip it has whole, m.
    pub fn long(&self) -> f64 {
        self.square.step * SIDE as f64 / COVERS
    }
    /// For the solids' program: where the jumper is in the square's list, so far to its right (m) a unit across, so far ahead a unit ahead.
    pub fn laid(&self, right: f64, ahead: f64) -> [[f64; 2]; 3] {
        let s = self.square.step;
        [self.at.map(|v| (v / s).rem_euclid(SIDE as f64)), self.right.map(|v| v * right / s), self.on.map(|v| v * ahead / s)]
    }
    /// The way out from the planet's middle there; and back: how far ahead and to the right a way is.
    pub fn way(&self, ahead: f64, right: f64) -> V3 {
        self.square.chart.way(core::array::from_fn(|k| self.at[k] + self.on[k] * ahead + self.right[k] * right), self.radius)
    }
    pub fn of(&self, way: V3) -> [f64; 2] {
        let p = self.square.chart.flat(way, self.radius);
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        [d[0] * self.on[0] + d[1] * self.on[1], d[0] * self.right[0] + d[1] * self.right[1]]
    }
}
/// Where it is on a square's chart, going that way.
fn told(square: Square, up: V3, on: V3, radius: f64) -> Going {
    let at = square.chart.flat(up, radius);
    let a = 1e-4;
    let next = square.chart.flat(unit(core::array::from_fn(|k| up[k] + a * on[k])), radius);
    let [x, z] = [next[0] - at[0], next[1] - at[1]];
    let l = x.hypot(z).max(1e-9);
    Going { square, radius, at, on: [x / l, z / l], right: [-z / l, x / l] }
}
fn unit(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    a.map(|v| v / l)
}

/// The job: the square's places it has not yet, a row at a time while it is wanted.
fn read(r: &mut Room, wanted: &Wanted<'_>) {
    let Some((place, s)) = r.ask.take() else { return };
    // (Not whole till it is done: what it is stopped in the middle of is read again from the start.)
    let had = r.held.take().filter(|h| h.same(&s));
    let radius = place.globe.radius;
    for j in s.first[1]..s.first[1] + N {
        if !wanted.still() {
            return;
        }
        for i in s.first[0]..s.first[0] + N {
            if had.is_some_and(|h| h.has([i, j])) {
                continue;
            }
            let way = s.chart.way([i as f64 * s.step, j as f64 * s.step], radius);
            let Some(g) = r.reads.here(&place, way) else { return };
            let k = place_of([i, j]);
            let wet = g.sea || g.water > 0.0;
            r.high[k] = [(g.bed + g.water.max(0.0)) as f32, f32::from(u8::from(wet))];
            r.covers[k] = (g.cover, g.sea);
        }
    }
    r.held = Some(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is to its right is on the right, whichever way it goes, anywhere on the world: the land was laid turned over, left for right, till 2026-12-26.
    #[test]
    fn what_is_to_its_right_is_on_the_right() {
        for up in [[0.3, 0.8, -0.2], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [-0.4, -0.7, 0.5]].map(unit) {
            let [x, z] = level(up);
            let c = Chart { turn: [x, up, z], at_gate: false };
            for k in 0..8 {
                let (s, co) = (0.8 * f64::from(k)).sin_cos();
                let on: V3 = core::array::from_fn(|i| x[i] * s + z[i] * co);
                let right = [on[1] * up[2] - on[2] * up[1], on[2] * up[0] - on[0] * up[2], on[0] * up[1] - on[1] * up[0]];
                let g = told(Square { chart: c, ..square(100.0, [0; 2]) }, up, on, R);
                let [d, a] = g.of(unit(core::array::from_fn(|i| up[i] + 1e-3 * right[i])));
                assert!(a > 6_000.0 && d.abs() < 10.0, "{up:?}, {k}: {a:.0} m to the right, {d:.0} ahead");
            }
        }
    }

    const R: f64 = 6.371e6;
    fn square(step: f64, first: [i64; 2]) -> Square {
        Square { which: Which::gate(3000), chart: Chart::default(), step, first }
    }
    fn going(at: [f64; 2], on: [f64; 2]) -> Going {
        Going { square: square(100.0, [-128, -128]), radius: R, at, on, right: [-on[1], on[0]] }
    }

    /// Every place of a square has its own in the list, wherever the square is; one that moved keeps what both have where it was.
    #[test]
    fn a_square_s_places_are_its_own() {
        for first in [[0, 0], [-300, 77], [12_345, -9_999]] {
            let mut seen = vec![false; SIDE * SIDE];
            for j in 0..N {
                for i in 0..N {
                    let k = place_of([first[0] + i, first[1] + j]);
                    assert!(!core::mem::replace(&mut seen[k], true));
                }
            }
        }
        assert!(square(1.0, [5, 5]).has([260, 260]) && !square(1.0, [5, 5]).has([261, 5]) && !square(1.0, [5, 5]).has([4, 5]));
        assert!(square(1.0, [5, 5]).same(&square(1.0, [9, 5])) && !square(1.0, [5, 5]).same(&square(2.0, [5, 5])));
    }

    /// Ahead and right of the way it goes, and back from a way; the strip fits whichever way it lies.
    #[test]
    fn ahead_and_right_are_the_jumper_s() {
        // (Its chart's back is z: going -z, its right is +x.)
        let g = going([300.0, -200.0], [0.0, -1.0]);
        assert_eq!(g.right, [1.0, 0.0]);
        let q = g.square.chart.flat(g.way(5_000.0, 40.0), R);
        assert!((q[0] - 340.0).abs() < 1e-3 && (q[1] + 5_200.0).abs() < 1e-3, "{q:?}");
        let [a, r] = g.of(g.way(1_234.0, -56.0));
        assert!((a - 1_234.0).abs() < 1e-3 && (r + 56.0).abs() < 1e-3);
        for long in [5_000.0f64, 20_000.0, 60_000.0] {
            let half = super::super::under::across(long) * super::super::small::ASIDE;
            let corner = (0.5 * long).hypot(half) + (ON + 1) as f64 * COVERS * long / SIDE as f64;
            assert!(corner < 0.5 * COVERS * long, "{long}: {corner}");
        }
    }

    /// The land's height between its places, as the card has it.
    #[test]
    fn a_height_is_read_between_its_places() {
        let mut a = Ahead::default();
        let g = going([0.0, 0.0], [0.0, -1.0]);
        assert!(a.high(&g, 0.0, 0.0).is_none(), "nothing held");
        a.held = Some(g.square);
        for j in -128..128i64 {
            for i in -128..128i64 {
                a.high[place_of([i, j])] = [(3 * i - 2 * j) as f32, 0.0];
            }
        }
        let (h, wet) = a.high(&g, 250.0, 130.0).expect("held");
        assert!((h - (3.0 * 1.3 + 2.0 * 2.5)).abs() < 1e-4 && !wet, "{h}");
        assert!(a.high(&g, 20_000.0, 0.0).is_none(), "past it");
        let [at, right, on] = g.laid(100.0, 200.0);
        assert_eq!((at, right, on), ([0.0, 0.0], [1.0, 0.0], [0.0, -2.0]));
    }
}
