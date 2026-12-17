//! What fire lies near a place, as the rules of the ground are given it: each live volcano's flows, its ash, its springs' pools, drawn from its own number.
use core::f64::consts::PI;

use base::num::V4;
use base::sums::{power, round, sin_cos, sqrt};

use crate::map::fire::{LiveFire, across_at, fire_draw};
use crate::map::own::OWN_AT;
use crate::map::ways::{V3, dot, long};

/// How many volcanoes a place may have by it; the rows of four one takes: its own, its flows' two each, its pools' a half each.
const MOST: usize = 10;
const HEAD: usize = 5;
const FLOWS: u32 = 6;
const POOLS: u32 = 8;
const EACH: usize = HEAD + 2 * FLOWS as usize + POOLS as usize / 2;
/// How far past a volcano's foot anything of it lies, of its foot's width and m.
const REACH: [f64; 2] = [1.35, 900.0];
/// No flow: so many years ago.
const NO_LAVA: f64 = 1e9;
/// A turn in so many steps; a pool's place in steps of so many m: so that both sides have the same.
const TURNS: f64 = 4096.0;
const STEP: f64 = 0.125;

#[derive(Clone, Copy, Debug)]
struct Flow {
    way: f64,
    from: f64,
    long: f64,
    half: f64,
    years: f64,
    high: f64,
    sways: [f64; 2],
}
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
    flows: Vec<Flow>,
    pools: Vec<[f64; 3]>,
    /// How far its ash goes, m, which way, how old.
    ash: [f64; 3],
}
impl Fire {
    pub fn on(v: &LiveFire, radius: f64, turned: impl Fn(V3) -> V3) -> Fire {
        let ((east, north), at) = (across_at(v.at), turned(v.at));
        let (wide, crater) = (v.wide * radius, v.crater * radius);
        let flows = flows_of(v, wide, crater);
        let years = flows.iter().fold(NO_LAVA, |a, f| a.min(f.years));
        Fire {
            c: [radius * at[0] + OWN_AT[0], radius * (at[1] - 1.0) + OWN_AT[1], radius * at[2] + OWN_AT[2]],
            east: turned(east),
            north: turned(north),
            wide,
            crater,
            active: v.active,
            ashy: v.ashy,
            seed: v.seed,
            spring: v.spring,
            flows,
            pools: pools_of(v),
            ash: [(0.22 * wide).clamp(500.0, 6000.0), 2.0 * PI * fire_draw(v.seed, 9, 0), years],
        }
    }
    /// How far the point q is from anything of it, m, at the least (0 and under: it may be in it).
    fn off(&self, q: V3) -> f64 {
        let to: V3 = core::array::from_fn(|k| q[k] - self.c[k]);
        let (a, b) = (dot(to, self.east), dot(to, self.north));
        let mut near = long([a, b]) - 4.2 * self.crater.max(if self.ashy { self.ash[0] } else { 0.0 });
        if self.spring[2] > 0.0 {
            near = near.min(long([a - self.spring[0], b - self.spring[1]]) - 1.3 * self.spring[2] - 130.0);
        }
        for f in &self.flows {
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
        row(3, [s[0], s[1], s[2], self.flows.len() as f64]);
        let (sin, cos) = sin_cos(self.ash[1]);
        row(4, [self.ash[0], cos, sin, self.ash[2]]);
        for (k, f) in self.flows.iter().enumerate() {
            let (sin, cos) = sin_cos(f.way);
            row(HEAD + 2 * k, [f.from, f.long, f.half, f.years]);
            row(HEAD + 2 * k + 1, [cos, sin, f.high, f.sways[0] * TURNS + f.sways[1]]);
        }
        for (k, p) in self.pools.chunks_exact(2).enumerate() {
            let place = |p: &[f64; 3]| (round((p[0] - s[0]) / STEP) + TURNS / 2.0) * TURNS + round((p[1] - s[1]) / STEP) + TURNS / 2.0;
            row(HEAD + 2 * FLOWS as usize + k, [place(&p[0]), p[0][2], place(&p[1]), p[1][2]]);
        }
    }
}
fn flows_of(v: &LiveFire, wide: f64, crater: f64) -> Vec<Flow> {
    (0..FLOWS)
        .filter_map(|i| {
            let u = |k| fire_draw(v.seed, i, k);
            if u(0) > if v.active { 0.95 } else { 0.7 } {
                return None;
            }
            let years = match (v.active, i) {
                (true, 0) if u(1) < 0.06 => 0.0,
                (true, 0) => 3.0 + 150.0 * u(1) * u(1),
                (true, _) => 30.0 * power(400.0, u(1)),
                _ => 500.0 * power(40.0, u(1)),
            };
            let half = (0.045 * wide * (0.6 + 0.8 * u(5))).clamp(90.0, 900.0);
            Some(Flow {
                years,
                half,
                way: 2.0 * PI * (f64::from(i) + 0.15 + 0.7 * u(2)) / f64::from(FLOWS),
                from: (1.2 * crater).max((0.08 + 0.5 * u(3) * u(3)) * wide),
                long: ((0.35 + 0.6 * u(4)) * wide).clamp(1500.0, 22_000.0),
                high: (3.5 + 6.0 * u(0)) * (half / 300.0).clamp(0.5, 1.4),
                sways: [(TURNS * u(1)).floor(), (TURNS * u(3)).floor()],
            })
        })
        .collect()
}
/// Its springs' pools: how far east and north of it, how wide, m.
fn pools_of(v: &LiveFire) -> Vec<[f64; 3]> {
    if v.spring[2] <= 0.0 {
        return Vec::new();
    }
    let stepped = |v: f64| round(v / STEP) * STEP;
    (0..POOLS)
        .map(|i| {
            let u = |k| fire_draw(v.seed, 20 + i, k);
            let ((s, c), o) = (sin_cos(2.0 * PI * u(0)), v.spring[2] * 0.72 * sqrt(u(1)));
            [v.spring[0] + stepped(o * c), v.spring[1] + stepped(o * s), stepped(4.0 + 18.0 * u(2) * u(2))]
        })
        .collect()
}

/// Those that reach within `reach` m of the point q, the nearest first, told from it; how many.
pub fn give(all: &[Fire], q: V3, reach: f64, to: &mut [V4<f32>; EACH * MOST]) -> i32 {
    let mut near: [(f64, usize); MOST] = [(f64::INFINITY, 0); MOST];
    let mut many = 0;
    for (i, v) in all.iter().enumerate() {
        if long(core::array::from_fn::<f64, 3, _>(|k| q[k] - v.c[k])) > REACH[0] * v.wide + REACH[1] + reach {
            continue;
        }
        let off = v.off(q);
        if off >= reach || (many == MOST && off >= near[MOST - 1].0) {
            continue;
        }
        let at = near[..many].iter().position(|n| off < n.0).unwrap_or(many);
        many = (many + 1).min(MOST);
        near[at..many].rotate_right(1);
        near[at] = (off, i);
    }
    for (n, (_, i)) in near[..many].iter().enumerate() {
        all[*i].put(q, &mut to[EACH * n..][..EACH]);
    }
    many as i32
}
