//! What fire lies near a place, as the rules of the ground are given it: each live volcano's flows, its ash, its springs' pools, drawn from its own number.
use base::num::V4;
use base::sums::{round, sin_cos};

use crate::map::fire::{Drawn, FLOWS, LiveFire, NO_LAVA, POOL_STEP as STEP, POOLS, REACH, TURNS, across_at};
use crate::map::ways::{V3, dot, long};

/// How many volcanoes a place may have by it; the rows of four one takes: its own, its flows' two each, its pools' a half each.
const MOST: usize = 10;
const HEAD: usize = 5;
const EACH: usize = HEAD + 2 * FLOWS as usize + POOLS as usize / 2;

/// A live volcano on the gate's frame: its middle, m, where the relief is read; its east and its north; its sizes, m.
#[derive(Clone, Debug)]
pub struct Fire {
    c: V3,
    east: V3,
    north: V3,
    wide: f64,
    crater: f64,
    active: bool,
    ashy: bool,
    seed: u32,
    spring: V3,
    drawn: Drawn,
}
impl Fire {
    /// `gate`: where in its relief's pattern its gate stands, m.
    pub fn on(v: &LiveFire, radius: f64, gate: V3, turned: impl Fn(V3) -> V3) -> Fire {
        let ((east, north), at) = (across_at(v.at), turned(v.at));
        let (wide, crater) = (v.wide * radius, v.crater * radius);
        Fire {
            c: [radius * at[0] + gate[0], radius * (at[1] - 1.0) + gate[1], radius * at[2] + gate[2]],
            east: turned(east),
            north: turned(north),
            wide,
            crater,
            active: v.active,
            ashy: v.ashy,
            seed: v.seed,
            spring: v.spring,
            drawn: Drawn::new(v, radius),
        }
    }
    /// How far the point q is from anything of it, m, at the least (0 and under: it may be in it).
    pub fn off(&self, q: V3) -> f64 {
        let to: V3 = core::array::from_fn(|k| q[k] - self.c[k]);
        let (a, b) = (dot(to, self.east), dot(to, self.north));
        let mut near = long([a, b]) - 4.2 * self.crater.max(if self.ashy { self.drawn.ash } else { 0.0 });
        if self.spring[2] > 0.0 {
            near = near.min(long([a - self.spring[0], b - self.spring[1]]) - 1.3 * self.spring[2] - 130.0);
        }
        for f in self.drawn.flows.iter().flatten() {
            let (s, c) = sin_cos(f.way);
            let along = a * c + b * s - f.from;
            let past = (-f.half - 130.0 - along).max(along - (f.long + f.half + 130.0)).max(0.0);
            near = near.min(long([past, ((b * c - a * s).abs() - (0.115 * f.long + 1.6 * f.half + 130.0)).max(0.0)]));
        }
        // (Round the planet's far side too, where its map's plane would have it near.)
        near.max(long(to) - (REACH[0] * self.wide + REACH[1]))
    }
    fn put(&self, q: V3, to: &mut [V4<f32>]) {
        let mut row = |k: usize, v: [f64; 4]| to[k] = V4::from(v.map(|v| v as f32));
        let (e, n, s) = (self.east, self.north, self.spring);
        row(0, [self.c[0] - q[0], self.c[1] - q[1], self.c[2] - q[2], if self.active { self.wide } else { -self.wide }]);
        row(1, [e[0], e[1], e[2], f64::from(self.seed % 89)]);
        row(2, [n[0], n[1], n[2], if self.ashy { self.crater + 1.0 } else { -self.crater - 1.0 }]);
        row(3, [s[0], s[1], s[2], self.drawn.flows.iter().flatten().count() as f64]);
        let (sin, cos) = sin_cos(self.drawn.wind);
        row(4, [self.drawn.ash, cos, sin, self.drawn.flows.iter().flatten().fold(NO_LAVA, |a, f| a.min(f.years))]);
        for (k, f) in self.drawn.flows.iter().flatten().enumerate() {
            let (sin, cos) = sin_cos(f.way);
            row(HEAD + 2 * k, [f.from, f.long, f.half, f.years]);
            row(HEAD + 2 * k + 1, [cos, sin, f.high, f.sways[0] * TURNS + f.sways[1]]);
        }
        for (k, p) in self.drawn.pools[..if self.spring[2] > 0.0 { POOLS as usize } else { 0 }].chunks_exact(2).enumerate() {
            let place = |p: &[f64; 3]| (round((p[0] - s[0]) / STEP) + TURNS / 2.0) * TURNS + round((p[1] - s[1]) / STEP) + TURNS / 2.0;
            row(HEAD + 2 * FLOWS as usize + k, [place(&p[0]), p[0][2], place(&p[1]), p[1][2]]);
        }
    }
}
/// A few of them: their places among all, the nearest first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Few {
    many: usize,
    of: [usize; MOST],
}
impl core::ops::Deref for Few {
    type Target = [usize];
    fn deref(&self) -> &[usize] {
        &self.of[..self.many]
    }
}
/// Those that reach within `reach` m of the point q.
pub fn near(all: &[Fire], q: V3, reach: f64) -> Few {
    let (mut out, mut offs) = (Few::default(), [f64::INFINITY; MOST]);
    for (i, v) in all.iter().enumerate() {
        if long(core::array::from_fn::<f64, 3, _>(|k| q[k] - v.c[k])) > REACH[0] * v.wide + REACH[1] + reach {
            continue;
        }
        let off = v.off(q);
        let at = offs[..out.many].iter().position(|n| off < *n).unwrap_or(out.many);
        if off >= reach || at == MOST {
            continue;
        }
        out.many = (out.many + 1).min(MOST);
        offs[at..out.many].rotate_right(1);
        out.of[at..out.many].rotate_right(1);
        (offs[at], out.of[at]) = (off, i);
    }
    out
}
/// These told from the point q; how many.
pub fn put(all: &[Fire], near: &[usize], q: V3, to: &mut [V4<f32>; EACH * MOST]) -> i32 {
    for (n, i) in near.iter().enumerate() {
        all[*i].put(q, &mut to[EACH * n..][..EACH]);
    }
    near.len() as i32
}
/// Both at once.
pub fn give(all: &[Fire], q: V3, reach: f64, to: &mut [V4<f32>; EACH * MOST]) -> i32 {
    put(all, &near(all, q, reach), q, to)
}
