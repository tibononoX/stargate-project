//! What fire lies near a place, as the rules of the ground are given it: each live volcano's flows, its ash, its springs' pools, drawn from its own number.
use base::num::V4;
use base::sums::{round, sin_cos};

use crate::map::fire::{Drawn, FLOWS, LiveFire, NO_LAVA, POOL_STEP as STEP, POOLS, REACH, TURNS, across_at};
use crate::map::lava::{LAKE, bays, rag};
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
    /// Whether anything of it is molten now.
    fn melts(&self) -> bool {
        self.drawn.flows.iter().flatten().any(|f| f.years <= 0.0)
    }
    /// How far inside molten rock a place of it is, `a` m east and `b` north of its middle (under 0: how far from it): the rules' own sum (`made/fire.wgsl`).
    fn molten(&self, a: f64, b: f64) -> f64 {
        let at = f64::from(self.seed % 89);
        let wide = rag(a, b, 230.0, at) * 0.6 + rag(a, b, 87.0, at + 4.1) * 0.4;
        let fray = rag(a, b, 41.0, at + 1.3) * 0.6 + rag(a, b, 13.0, at + 2.9) * 0.4;
        let flows = self.drawn.flows.iter().flatten().filter(|f| f.years <= 0.0).map(|f| f.molten(a, b, wide, fray)).fold(-1e5, f64::max);
        if self.active && self.crater > 0.0 && self.drawn.erupts() { flows.max(LAKE * self.crater * (1.0 + 0.12 * wide + bays(a, b, LAKE * self.crater, at)) - long([a, b])) } else { flows }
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
/// How far apart what is molten round the eye is looked for, m; how many of those places a side of a patch has; how many patches from the eye they are looked for.
const EVERY: f64 = 16.0;
const SIDE: i32 = 3;
const ROUND: i32 = 2;
/// The most lamps of it.
pub const MOST_LAMPS: usize = 8;

/// A patch of molten rock told as a lamp: whose, and which patch of its ground; where, on the gate's frame; how much of it, m².
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Molten {
    pub id: [i32; 3],
    pub at: V3,
    pub wide: f64,
}
/// What is molten round the point q, a few lamps for all of it, the nearest first: one a patch 48 m wide, in the middle of what is molten there. The patches lie
/// on the volcano, so a lamp's place and its strength are the same wherever the eye is, and as one walks only the farthest of them change. (Today's
/// `lavaLight.ts` chose them from the eye on, all of them others every few steps.)
pub fn molten_round(all: &[Fire], q: V3, out: &mut Vec<Molten>) {
    out.clear();
    let side = EVERY * f64::from(SIDE);
    let reach = side * f64::from(ROUND);
    let Some((which, v)) = all.iter().enumerate().filter(|(_, v)| v.melts() && v.off(q) < reach).min_by(|a, b| a.1.off(q).total_cmp(&b.1.off(q))) else { return };
    let to: V3 = core::array::from_fn(|k| q[k] - v.c[k]);
    let eye = [dot(to, v.east), dot(to, v.north)];
    let near = eye.map(|m| round(m / side) as i32);
    for k in 0..(2 * ROUND + 1).pow(2) {
        let patch = [near[0] + k % (2 * ROUND + 1) - ROUND, near[1] + k / (2 * ROUND + 1) - ROUND];
        let middle = patch.map(|i| f64::from(i) * side);
        if long([middle[0] - eye[0], middle[1] - eye[1]]) >= reach {
            continue;
        }
        let (mut many, mut sum) = (0.0, [0.0; 2]);
        for j in 0..SIDE * SIDE {
            let [a, b] = [middle[0] + f64::from(j % SIDE - SIDE / 2) * EVERY, middle[1] + f64::from(j / SIDE - SIDE / 2) * EVERY];
            if v.molten(a, b) > 0.0 {
                (many, sum) = (many + 1.0, [sum[0] + a, sum[1] + b]);
            }
        }
        if many > 0.0 {
            let [a, b] = sum.map(|s| s / many);
            out.push(Molten { id: [which as i32, patch[0], patch[1]], at: core::array::from_fn(|k| v.c[k] + a * v.east[k] + b * v.north[k]), wide: many * EVERY * EVERY });
        }
    }
    let far = |l: &Molten| long(core::array::from_fn::<f64, 3, _>(|k| l.at[k] - q[k]));
    out.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id)));
    out.truncate(MOST_LAMPS);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A volcano on an Earth's size whose first flow runs now, or not; a point half way down that flow.
    fn fire(erupts: bool) -> (Fire, V3) {
        let radius = 6.371e6;
        let of = |seed| Fire::on(&LiveFire { at: [0.0, 1.0, 0.0], wide: 0.002, crater: 0.000_1, active: true, ashy: false, seed, spring: [0.0; 3] }, radius, [0.0; 3], |v| v);
        let v = (0..5000).map(of).find(|v| v.drawn.flows[0].is_some() && v.melts() == erupts).expect("one in fifteen does");
        let f = v.drawn.flows[0].expect("its first flow");
        let (s, c) = sin_cos(f.way);
        let inside = (-400..400).map(|k| (f.from + 0.5 * f.long, f64::from(k) * 5.0)).map(|(l, o)| [l * c - o * s, l * s + o * c]).max_by(|a, b| v.molten(a[0], a[1]).total_cmp(&v.molten(b[0], b[1])));
        let [a, b] = inside.expect("some place of it");
        let at = core::array::from_fn(|k| v.c[k] + a * v.east[k] + b * v.north[k]);
        (v, at)
    }

    #[test]
    fn what_is_molten_is_a_few_lamps_that_stay_where_they_are() {
        let (v, at) = fire(true);
        let (all, mut out, mut next) = ([v], Vec::new(), Vec::new());
        molten_round(&all, at, &mut out);
        assert!((2..=MOST_LAMPS).contains(&out.len()), "{}", out.len());
        assert!(out.iter().all(|l| (256.0..=9.0 * 256.0).contains(&l.wide)));
        // (Walking 40 m, a step at a time: each lamp keeps its place and its strength, the nearest ones stay, two at the most change at once.)
        for step in 1..=40 {
            molten_round(&all, core::array::from_fn(|k| at[k] + f64::from(step) * all[0].east[k]), &mut next);
            let kept = |l: &&Molten| out.iter().any(|o| o == *l);
            assert!(next.iter().all(|l| out.iter().all(|o| o.id != l.id || o == l)), "none slides or changes");
            assert!(next.iter().filter(|l| !kept(l)).count() <= 2, "step {step}");
            assert!(next.iter().take(3).all(|l| kept(&l)), "step {step}");
            std::mem::swap(&mut out, &mut next);
        }
        molten_round(&all, core::array::from_fn(|k| at[k] + 60_000.0 * all[0].east[k]), &mut out);
        assert!(out.is_empty(), "far from it, none");
        let (cold, at) = fire(false);
        molten_round(&[cold], at, &mut out);
        assert!(out.is_empty(), "a flow gone cold lights nothing");
    }
}
