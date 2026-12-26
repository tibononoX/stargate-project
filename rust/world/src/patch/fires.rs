//! What fire lies near a place, as the rules of the ground are given it: each live volcano's flows, its ash, its springs' pools, drawn from its own number.
use base::num::V4;
use base::sums::{round, sin_cos, sqrt};

use crate::map::fire::{Drawn, FLOWS, LiveFire, NO_LAVA, POOL_STEP as STEP, POOLS, REACH, TURNS, across_at};
use crate::map::lava::{LAKE, rag};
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
        let flows = self.drawn.flows.iter().flatten().filter(|f| f.years <= 0.0).map(|f| f.inside(a, b, wide, fray)).fold(-1e5, f64::max);
        if self.active && self.crater > 0.0 && self.drawn.erupts() { flows.max(LAKE * self.crater * (1.0 + 0.12 * wide) - long([a, b])) } else { flows }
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
/// How far apart what is molten round the eye is looked for, m; how far from it; how far apart two of its lamps stand at the least.
const EVERY: f64 = 16.0;
const ROUND: i32 = 7;
const APART: f64 = 36.0;
/// The most lamps of it.
pub const MOST_LAMPS: usize = 8;

/// A patch of molten rock told as a lamp: whose, and which place of its lattice (the same one wherever the eye is); where, on the gate's frame; how much of it, m².
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Molten {
    pub id: [i32; 3],
    pub at: V3,
    pub wide: f64,
}
/// What is molten round the point q, a few lamps for all of it, the nearest first (today's `lavaLight.ts` `lampsRound`; its lattice lies on the volcano, not on
/// the chart: laid anew as one goes, its lamps stay where they are). Each place's light is its nearest lamp's.
pub fn molten_round(all: &[Fire], q: V3, out: &mut Vec<Molten>) {
    out.clear();
    let reach = EVERY * f64::from(ROUND);
    let Some((which, v)) = all.iter().enumerate().filter(|(_, v)| v.melts() && v.off(q) < reach).min_by(|a, b| a.1.off(q).total_cmp(&b.1.off(q))) else { return };
    let to: V3 = core::array::from_fn(|k| q[k] - v.c[k]);
    let eye = [dot(to, v.east), dot(to, v.north)];
    let near = eye.map(|m| round(m / EVERY) as i32);
    let mut found = [([0i32; 2], 0.0); (2 * ROUND as usize + 1).pow(2)];
    let mut many = 0;
    for k in 0..found.len() as i32 {
        let place = [near[0] + k % (2 * ROUND + 1) - ROUND, near[1] + k / (2 * ROUND + 1) - ROUND];
        let [a, b] = place.map(|i| f64::from(i) * EVERY);
        let far = long([a - eye[0], b - eye[1]]);
        if far < reach && v.molten(a, b) > 0.0 {
            found[many] = (place, far);
            many += 1;
        }
    }
    let found = &mut found[..many];
    found.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    let apart = |l: &Molten, p: &[i32; 2]| EVERY * sqrt(f64::from((l.id[1] - p[0]).pow(2) + (l.id[2] - p[1]).pow(2)));
    for (p, _) in found.iter() {
        if out.len() < MOST_LAMPS && out.iter().all(|l| apart(l, p) >= APART) {
            let [a, b] = p.map(|i| f64::from(i) * EVERY);
            out.push(Molten { id: [which as i32, p[0], p[1]], at: core::array::from_fn(|k| v.c[k] + a * v.east[k] + b * v.north[k]), wide: 0.0 });
        }
    }
    for (p, _) in found.iter() {
        if let Some(l) = out.iter_mut().min_by(|a, b| apart(a, p).total_cmp(&apart(b, p))) {
            l.wide += EVERY * EVERY;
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
        for (k, l) in out.iter().enumerate() {
            let to: V3 = core::array::from_fn(|i| l.at[i] - all[0].c[i]);
            assert!(all[0].molten(dot(to, all[0].east), dot(to, all[0].north)) > 0.0, "it stands on molten rock");
            assert!(l.wide >= EVERY * EVERY && out[..k].iter().all(|o| long(core::array::from_fn::<f64, 3, _>(|i| o.at[i] - l.at[i])) >= APART));
        }
        // (A few steps on, the places are the same ones: no lamp slides with the eye.)
        molten_round(&all, core::array::from_fn(|k| at[k] + 3.0 * all[0].east[k]), &mut next);
        assert!(next.iter().all(|l| (0..3).all(|k| ((l.at[k] - all[0].c[k]) - f64::from(l.id[1]) * EVERY * all[0].east[k] - f64::from(l.id[2]) * EVERY * all[0].north[k]).abs() < 1e-6)));
        molten_round(&all, core::array::from_fn(|k| at[k] + 60_000.0 * all[0].east[k]), &mut out);
        assert!(out.is_empty(), "far from it, none");
        let (cold, at) = fire(false);
        molten_round(&[cold], at, &mut out);
        assert!(out.is_empty(), "a flow gone cold lights nothing");
    }
}
