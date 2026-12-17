use core::f64::consts::PI;

use base::sums::{self, smooth};

use super::fire::{LiveFire, across_at, fire_draw};
use super::ways::{V3, dot, long};

/// A volcano's flows of lava: one in each of so many sectors, some there and some not.
const SECTORS: u32 = 6;
/// So far out of its foot's reach nothing of it lies: of its foot's width, and m.
const REACH: (f64, f64) = (1.35, 900.0);
/// Its ash round its vent, of its foot's width, at least and at most, m; its plume so many times as long and as wide.
const ASH: (f64, f64, f64) = (0.22, 500.0, 6000.0);
const PLUME: (f64, f64) = (2.6, 0.5);
/// A lake of lava in an erupting one's crater, of its crater's width.
const LAKE: f64 = 0.45;
/// How near its vent, its springs' field, its flows' edges anything of it is (its crater's or its ash's widths; m; m), and how far a flow sways, of its length.
const NEAR_VENT: f64 = 4.2;
const NEAR_M: f64 = 130.0;
const NEAR_SWAY: f64 = 0.115;
/// How far from it all a gate stands, m.
const CLEAR_BY: f64 = 60.0;

/// A flow: which way it goes from its vent (radians from east towards north), from so far out, so long, half as wide, m; its two sways' phases.
#[derive(Clone, Copy)]
struct Flow {
    way: (f64, f64),
    from: f64,
    long: f64,
    half: f64,
    sways: [f64; 2],
}
/// A live volcano near a place, its sizes in m.
struct Fire<'a> {
    of: &'a LiveFire,
    c: V3,
    east: V3,
    north: V3,
    wide: f64,
    crater: f64,
    flows: [Option<Flow>; SECTORS as usize],
    erupts: bool,
}
/// A ragged swell over the ground, some `size` m across, -1 to 1: sines bent by one another, no bands.
fn rag(a: f64, b: f64, size: f64, s: f64) -> f64 {
    0.5 * sums::sin(a / size + 1.9 * sums::sin(b / (1.7 * size) + s) + s) + 0.5 * sums::sin(b / (0.83 * size) + 1.7 * sums::sin(a / (1.3 * size) - s) + 2.1 * s)
}
/// A place under a way, m from under the planet's top.
fn point(d: V3, radius: f64) -> V3 {
    [d[0] * radius, (d[1] - 1.0) * radius, d[2] * radius]
}

impl<'a> Fire<'a> {
    fn new(of: &'a LiveFire, radius: f64) -> Fire<'a> {
        let (east, north) = across_at(of.at);
        let (wide, crater) = (of.wide * radius, of.crater * radius);
        let flows = core::array::from_fn(|i| {
            let u = |k: u32| fire_draw(of.seed, i as u32, k);
            if u(0) > (if of.active { 0.95 } else { 0.7 }) {
                return None;
            }
            let (s, c) = sums::sin_cos((2.0 * PI * (i as f64 + 0.15 + 0.7 * u(2))) / f64::from(SECTORS));
            let turn = |v: f64| (4096.0 * v).floor() * ((2.0 * PI) / 4096.0);
            Some(Flow {
                way: (c, s),
                from: (1.2 * crater).max((0.08 + 0.5 * sums::pow(u(3), 2.0)) * wide),
                long: ((0.35 + 0.6 * u(4)) * wide).max(1500.0).min(22_000.0),
                half: (0.045 * wide * (0.6 + 0.8 * u(5))).max(90.0).min(900.0),
                sways: [turn(u(1)), turn(u(3))],
            })
        });
        // (An active one's first flow may be erupting now.)
        let erupts = of.active && flows[0].is_some() && fire_draw(of.seed, 0, 1) < 0.06;
        Fire { of, c: point(of.at, radius), east, north, wide, crater, flows, erupts }
    }
    fn ash_far(&self) -> f64 {
        (ASH.0 * self.wide).max(ASH.1).min(ASH.2)
    }
    /// Whether a place is off its lava, its ash and its springs.
    fn off(&self, q: V3) -> bool {
        let p = [q[0] - self.c[0], q[1] - self.c[1], q[2] - self.c[2]];
        let (a, b) = (dot(p, self.east), dot(p, self.north));
        let r = long([a, b]);
        if r > REACH.0 * self.wide + REACH.1 || (r > 1000.0 && dot(p, p) > 1.1 * r * r) || !self.near(a, b, r) {
            return true;
        }
        let at = f64::from(self.of.seed % 89);
        let wide = rag(a, b, 230.0, at) * 0.6 + rag(a, b, 87.0, at + 4.1) * 0.4;
        let fray = rag(a, b, 41.0, at + 1.3) * 0.6 + rag(a, b, 13.0, at + 2.9) * 0.4;
        let lava = self.flows.iter().flatten().any(|f| f.covers(a, b, wide, fray));
        let lake = self.erupts && self.crater > 0.0 && LAKE * self.crater * (1.0 + 0.12 * wide) - r > 0.0;
        let [x, y, field] = self.of.spring;
        let springs = field > 0.0 && field * (1.0 + 0.14 * rag(a, b, 37.0, at)) - long([a - x, b - y]) >= 0.0;
        !lava && !lake && !springs && self.ash(a, b, r, (wide, fray)) < 0.3
    }
    /// Whether any of it may lie there, before its noise is worked out.
    fn near(&self, a: f64, b: f64, r: f64) -> bool {
        let [x, y, field] = self.of.spring;
        let vent = r < NEAR_VENT * self.crater.max(if self.of.ashy { self.ash_far() } else { 0.0 });
        vent || (field > 0.0 && long([a - x, b - y]) < 1.3 * field + NEAR_M) || self.flows.iter().flatten().any(|f| f.near(a, b))
    }
    fn ash(&self, a: f64, b: f64, r: f64, (wide, fray): (f64, f64)) -> f64 {
        if !self.of.active || !self.of.ashy {
            return 0.0;
        }
        let far = self.ash_far() * (1.0 + 0.25 * wide);
        let (s, c) = sums::sin_cos(2.0 * PI * fire_draw(self.of.seed, 9, 0));
        let down = a * c + b * s;
        let plume = long([down.max(0.0) / PLUME.0, (b * c - a * s) / PLUME.1, down.min(0.0) * 3.0]) / far;
        1.0 - smooth(0.75, 1.0, (r / far).min(plume) + 0.06 * fray)
    }
}
impl Flow {
    fn along(&self, a: f64, b: f64) -> (f64, f64) {
        let (c, s) = self.way;
        (a * c + b * s - self.from, b * c - a * s)
    }
    fn near(&self, a: f64, b: f64) -> bool {
        let (along, off) = self.along(a, b);
        along > -self.half - NEAR_M && along < self.long + self.half + NEAR_M && off.abs() < NEAR_SWAY * self.long + 1.6 * self.half + NEAR_M
    }
    fn covers(&self, a: f64, b: f64, wide: f64, fray: f64) -> bool {
        let (along, off) = self.along(a, b);
        if along < -self.half || along > self.long + self.half {
            return false;
        }
        let t = (along / self.long).max(0.0).min(1.0);
        let sway = |of: f64, times: f64, phase: f64| of * sums::sin(along / (times * self.long) + phase);
        let off = off - self.long * t * (sway(0.09, 0.23, self.sways[0]) + sway(0.02, 0.071, self.sways[1]));
        let w = self.half * (0.28 + (1.0 - 0.28) * smooth(0.0, 0.75, t)) * (1.0 + 0.5 * wide);
        // (Its front round, its vent's end too.)
        let k = ((along - (self.long - 1.5 * w)) / (1.5 * w)).max(-along / w).max(0.0);
        w * sums::sqrt((1.0 - k * k).max(0.0)) - off.abs() + 12.0 * fray > 0.0
    }
}

/// Whether a way is off all its live volcanoes' lava, their ash and their hot springs, and a gate's room off them. `radius`: its planet's, m.
pub fn off_fires(all: &[LiveFire], d: V3, radius: f64) -> bool {
    let (east, north) = across_at(d);
    let q = point(d, radius);
    let near = |v: &&LiveFire| sums::acos(dot(v.at, d).min(1.0)) * radius < REACH.0 * v.wide * radius + REACH.1;
    all.iter().filter(near).all(|v| {
        let fire = Fire::new(v, radius);
        [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(a, b)| fire.off(core::array::from_fn(|k| q[k] + CLEAR_BY * (a * east[k] + b * north[k]))))
    })
}
