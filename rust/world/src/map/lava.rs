use core::f64::consts::PI;

use base::sums::{self, smooth};

use super::fire::{Drawn, Flow, LiveFire, REACH, TURNS, across_at, mix32};
use super::ways::{V3, dot, long};

/// Its ash's plume, so many times as long and as wide as it lies round its vent.
const PLUME: (f64, f64) = (2.6, 0.5);
/// A lake of lava in an erupting one's crater, of its crater's width.
pub(crate) const LAKE: f64 = 0.45;
/// How near its vent, its springs' field, its flows' edges anything of it is (its crater's or its ash's widths; m; m), and how far a flow sways, of its length.
const NEAR_VENT: f64 = 4.2;
const NEAR_M: f64 = 130.0;
const NEAR_SWAY: f64 = 0.115;
/// How far from it all a gate stands, m.
const CLEAR_BY: f64 = 60.0;

/// A live volcano near a place, its sizes in m.
struct Fire<'a> {
    of: &'a LiveFire,
    c: V3,
    east: V3,
    north: V3,
    wide: f64,
    crater: f64,
    drawn: Drawn,
}
/// A ragged swell over the ground, some `size` m across, -1 to 1: sines bent by one another, no bands.
pub(crate) fn rag(a: f64, b: f64, size: f64, s: f64) -> f64 {
    0.5 * sums::sin(a / size + 1.9 * sums::sin(b / (1.7 * size) + s) + s) + 0.5 * sums::sin(b / (0.83 * size) + 1.7 * sums::sin(a / (1.3 * size) - s) + 2.1 * s)
}
/// How far out or in the edge of a pool or a fall so wide goes, a share of it (`made/fire.wgsl` `fireBays_`).
pub(crate) fn bays(a: f64, b: f64, size: f64, at: f64) -> f64 {
    0.15 * rag(a, b, 0.45 * size, at + 7.0) + 0.08 * rag(a, b, 0.16 * size, at + 9.0)
}
/// A soft noise over its flows, 0 to 1 (`made/fire.wgsl` `lavaSoft_`).
fn soft(p: [f64; 2], size: f64, salt: f64) -> f64 {
    let g = p.map(|v| v / size + salt);
    let o = g.map(f64::floor);
    let f: [f64; 2] = core::array::from_fn(|k| (g[k] - o[k]) * (g[k] - o[k]) * (3.0 - 2.0 * (g[k] - o[k])));
    let hash = |x: f64, y: f64| f64::from(mix32(((o[0] + x) as i32).wrapping_mul(73_856_093) as u32 ^ ((o[1] + y) as i32).wrapping_mul(19_349_663) as u32) & 0xffff) / 65535.0;
    let row = |y: f64| hash(0.0, y) + (hash(1.0, y) - hash(0.0, y)) * f[0];
    row(0.0) + (row(1.0) - row(0.0)) * f[1]
}
/// A place under a way, m from under the planet's top.
fn point(d: V3, radius: f64) -> V3 {
    [d[0] * radius, (d[1] - 1.0) * radius, d[2] * radius]
}

impl<'a> Fire<'a> {
    fn new(of: &'a LiveFire, radius: f64) -> Fire<'a> {
        let (east, north) = across_at(of.at);
        let (wide, crater) = (of.wide * radius, of.crater * radius);
        Fire { of, c: point(of.at, radius), east, north, wide, crater, drawn: Drawn::new(of, radius) }
    }
    /// Whether a place is off its lava, its ash and its springs.
    fn off(&self, q: V3) -> bool {
        let p = [q[0] - self.c[0], q[1] - self.c[1], q[2] - self.c[2]];
        let (a, b) = (dot(p, self.east), dot(p, self.north));
        let r = long([a, b]);
        if r > REACH[0] * self.wide + REACH[1] || (r > 1000.0 && dot(p, p) > 1.1 * r * r) || !self.near(a, b, r) {
            return true;
        }
        let at = f64::from(self.of.seed % 89);
        let wide = rag(a, b, 230.0, at) * 0.6 + rag(a, b, 87.0, at + 4.1) * 0.4;
        let fray = rag(a, b, 41.0, at + 1.3) * 0.6 + rag(a, b, 13.0, at + 2.9) * 0.4;
        let lava = self.drawn.flows.iter().flatten().any(|f| f.covers(a, b, wide, fray));
        let lake = self.drawn.erupts() && self.crater > 0.0 && LAKE * self.crater * (1.0 + 0.12 * wide + bays(a, b, LAKE * self.crater, at)) - r > 0.0;
        let [x, y, field] = self.of.spring;
        let springs = field > 0.0 && field * (1.0 + 0.14 * rag(a, b, 37.0, at)) - long([a - x, b - y]) >= 0.0;
        !lava && !lake && !springs && self.ash(a, b, r, (wide, fray)) < 0.3
    }
    /// Whether any of it may lie there, before its noise is worked out.
    fn near(&self, a: f64, b: f64, r: f64) -> bool {
        let [x, y, field] = self.of.spring;
        let vent = r < NEAR_VENT * self.crater.max(if self.of.ashy { self.drawn.ash } else { 0.0 });
        vent || (field > 0.0 && long([a - x, b - y]) < 1.3 * field + NEAR_M) || self.drawn.flows.iter().flatten().any(|f| f.near(a, b))
    }
    fn ash(&self, a: f64, b: f64, r: f64, (wide, fray): (f64, f64)) -> f64 {
        if !self.of.active || !self.of.ashy {
            return 0.0;
        }
        let far = self.drawn.ash * (1.0 + 0.25 * wide + bays(a, b, self.drawn.ash, f64::from(self.of.seed % 89) + 3.0));
        let (s, c) = sums::sin_cos(self.drawn.wind);
        let down = a * c + b * s;
        let plume = long([down.max(0.0) / PLUME.0, (b * c - a * s) / PLUME.1, down.min(0.0) * 3.0]) / far;
        1.0 - smooth(0.75, 1.0, (r / far).min(plume) + 0.06 * fray)
    }
}
impl Flow {
    fn along(&self, a: f64, b: f64) -> (f64, f64) {
        let (s, c) = sums::sin_cos(self.way);
        (a * c + b * s - self.from, b * c - a * s)
    }
    fn near(&self, a: f64, b: f64) -> bool {
        let (along, off) = self.along(a, b);
        along > -self.half - NEAR_M && along < self.long + self.half + NEAR_M && off.abs() < NEAR_SWAY * self.long + 1.6 * self.half + NEAR_M
    }
    fn covers(&self, a: f64, b: f64, wide: f64, fray: f64) -> bool {
        self.inside(a, b, wide, fray) > 0.0
    }
    /// How far inside its edge a place is, m (under 0: how far from it).
    pub(crate) fn inside(&self, a: f64, b: f64, wide: f64, fray: f64) -> f64 {
        self.lies(a, b, wide, fray).map_or(-1e5, |[_, _, within, _]| within)
    }
    /// How far within the channel its melt runs in, m, where it is living (`made/fire.wgsl` `lavaChannel_`).
    pub(crate) fn molten(&self, a: f64, b: f64, wide: f64, fray: f64) -> f64 {
        let Some([along, off, within, w]) = self.lies(a, b, wide, fray) else { return -1e5 };
        let t = along / self.long;
        let half = (0.15 * w).max(7.0).min(30.0) * (0.7 + 0.55 * soft([along, 3.0], 60.0, 11.0)) * smooth(-0.02, 0.03, t);
        let bends = w * (0.3 * (soft([along, 9.0], (0.03 * self.long).max(120.0).min(620.0), 13.0) - 0.5) + 0.03 * (soft([along, 5.0], 130.0, 19.0) - 0.5));
        (half - (off - bends).abs() + 1.2 * (soft([a, b], 4.0, 17.0) - 0.5) - 60.0 * smooth(0.84, 0.97, t)).min(0.5 * within)
    }
    /// How far down it, how far to the side of its middle, how far within its edge, half how wide it is there, m; none past its ends.
    fn lies(&self, a: f64, b: f64, wide: f64, fray: f64) -> Option<[f64; 4]> {
        let (along, off) = self.along(a, b);
        if along < -self.half || along > self.long + self.half {
            return None;
        }
        let t = (along / self.long).max(0.0).min(1.0);
        let sway = |of: f64, times: f64, phase: f64| of * sums::sin(along / (times * self.long) + phase * 2.0 * PI / TURNS);
        let off = off - self.long * t * (sway(0.09, 0.23, self.sways[0]) + sway(0.02, 0.071, self.sways[1]));
        let w = self.half * (0.28 + (1.0 - 0.28) * smooth(0.0, 0.75, t)) * (1.0 + 0.5 * wide);
        // (Its front round, its vent's end too.)
        let k = ((along - (self.long - 1.5 * w)) / (1.5 * w)).max(-along / w).max(0.0);
        Some([along, off, w * sums::sqrt((1.0 - k * k).max(0.0)) - off.abs() + 12.0 * fray, w])
    }
}

/// Whether a way is off all its live volcanoes' lava, their ash and their hot springs, and a gate's room off them. `radius`: its planet's, m.
pub fn off_fires(all: &[LiveFire], d: V3, radius: f64) -> bool {
    let (east, north) = across_at(d);
    let q = point(d, radius);
    let near = |v: &&LiveFire| sums::acos(dot(v.at, d).min(1.0)) * radius < REACH[0] * v.wide * radius + REACH[1];
    all.iter().filter(near).all(|v| {
        let fire = Fire::new(v, radius);
        [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().all(|(a, b)| fire.off(core::array::from_fn(|k| q[k] + CLEAR_BY * (a * east[k] + b * north[k]))))
    })
}
