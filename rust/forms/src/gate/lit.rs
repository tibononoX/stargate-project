//! The gate as the displays on the jumper's glass draw it, in light (the owner, 2026-12-24, of the plain ring that stood for it: "replace that by a
//! simplified holo version of our 3d gate"): its own measures (`layout`), what is too small to be seen there left out: its frame, its symbol ring with its 39
//! places, its nine chevrons, each its V, its shoulders and its lamp; its edges as lines. Metres, z towards the viewer. Made once, on any thread.
use base::sums::{cos, length, sin};

use super::layout::{ARM, BAND, CHEVRONS, COLLAR, DEG, RADIUS, RISE, SHOULDER, SYMBOLS, WEDGE};
use super::{V2, V3};
use crate::jumper::lit::Lit;

/// Its parts, in this order: its frame; its symbol ring, which turns; its chevrons' stone, then their lamps, from the top one on, each made at the top.
pub const FRAME: usize = 0;
pub const RING: usize = 1;
pub const STONES: usize = 2;
pub const LAMPS: usize = STONES + CHEVRONS;
pub const PARTS: usize = LAMPS + CHEVRONS;
/// Round it in so many pieces; its chevrons so much wider than they are, and standing so much further out, or they would not be read so small.
const ROUND: usize = 78;
const WIDER: f64 = 1.3;
const OUT: f64 = 0.02;

/// A part being made.
struct Made<'a> {
    l: &'a mut Lit,
    part: f32,
}
impl Made<'_> {
    fn corner(&mut self, at: V3, out: V3) -> u32 {
        let [a, o] = [at.map(|v| (v * RADIUS) as f32), out.map(|v| v as f32)];
        self.l.corners.push([a[0], a[1], a[2], o[0], o[1], o[2], self.part]);
        self.l.corners.len() as u32 - 1
    }
    /// A flat face by its corners in order, seen from the side `to` is on.
    fn face(&mut self, points: &[V3], to: V3) {
        let [a, b, c] = [points[0], points[1], points[2]];
        let [u, v] = [b, c].map(|p| [0, 1, 2].map(|k| p[k] - a[k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let side = if n[0] * to[0] + n[1] * to[1] + n[2] * to[2] < 0.0 { -1.0 } else { 1.0 };
        let long = side * length(n).max(1e-12);
        let first = self.l.corners.len() as u32;
        for p in points {
            self.corner(*p, n.map(|v| v / long));
        }
        for k in 1..points.len() as u32 - 1 {
            self.l.faces.extend([first, first + k, first + k + 1]);
        }
    }
    /// Lines from each place to the next.
    fn line(&mut self, points: &[V3]) {
        let first = self.l.corners.len() as u32;
        for p in points {
            self.corner(*p, [0.0, 0.0, 1.0]);
        }
        for k in 1..points.len() as u32 {
            self.l.edges.extend([first + k - 1, first + k]);
        }
    }
    /// A band right round it, from one place of its profile (how far out, how high) to the next, seen from its left as one goes along it.
    fn band(&mut self, [r0, z0]: V2, [r1, z1]: V2) {
        let long = (r1 - r0).hypot(z1 - z0);
        let (away, up) = ((z0 - z1) / long, (r1 - r0) / long);
        let first = self.l.corners.len() as u32;
        for i in 0..=ROUND {
            let (s, c) = turned(i as f64 / ROUND as f64);
            for [r, z] in [[r0, z0], [r1, z1]] {
                self.corner([r * s, r * c, z], [away * s, away * c, up]);
            }
        }
        for i in 0..ROUND as u32 {
            let k = first + 2 * i;
            self.l.faces.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
        }
    }
    fn circle(&mut self, r: f64, z: f64) {
        let first = self.l.corners.len() as u32;
        for i in 0..ROUND {
            let (s, c) = turned(i as f64 / ROUND as f64);
            self.corner([r * s, r * c, z], [0.0, 0.0, 1.0]);
        }
        for i in 0..ROUND as u32 {
            self.l.edges.extend([first + i, first + (i + 1) % ROUND as u32]);
        }
    }
}
/// The sine and the cosine of so much of a turn round, from its top.
fn turned(share: f64) -> (f64, f64) {
    let a = share * 360.0 * DEG;
    (sin(a), cos(a))
}

/// It in light.
pub fn lit() -> Lit {
    let mut l = Lit::default();
    let m = &mut Made { l: &mut l, part: FRAME as f32 };
    // (Its rim, its ring's bed, its frame, over its edge to its back, and in through its hole.)
    let front = [[BAND.opening, RISE.inside], [BAND.rim, 0.029], [BAND.lip, RISE.lip], [BAND.scales[1], 0.0555], [BAND.outer, RISE.edge], [COLLAR.floor, 0.04]];
    for k in (0..front.len() - 1).filter(|k| *k != 1) {
        m.band(front[k], front[k + 1]);
        let back = |[r, z]: V2| [r, -z];
        m.band(back(front[k + 1]), back(front[k]));
    }
    m.band([BAND.lip, -RISE.lip], [BAND.rim, -0.029]);
    m.band([COLLAR.floor, 0.04], [COLLAR.floor, -0.04]);
    m.band([BAND.opening, -RISE.inside], [BAND.opening, RISE.inside]);
    for [r, z] in [front[0], front[1], front[2], front[4], [BAND.outer, -RISE.edge]] {
        m.circle(r, z);
    }
    m.part = RING as f32;
    let (near, far) = ([BAND.rim, 0.024], [BAND.lip, 0.0373]);
    m.band(near, far);
    for k in 0..SYMBOLS {
        let (s, c) = turned((k as f64 + 0.5) / SYMBOLS as f64);
        m.line(&[near, far].map(|[r, z]| [r * s, r * c, z]));
    }
    for k in 0..CHEVRONS {
        m.part = (STONES + k) as f32;
        stone(m);
        m.part = (LAMPS + k) as f32;
        lamp(m);
    }
    l
}
/// A place of a chevron's right half, on its side.
fn on([x, y, z]: V3, side: f64) -> V3 {
    [x * side * WIDER, y, z + OUT]
}
/// Its V and its shoulders.
fn stone(m: &mut Made<'_>) {
    const FRONT: V3 = [0.0, 0.0, 1.0];
    let deep = |[x, y, _]: V3| [x, y, 0.0];
    for side in [1.0, -1.0] {
        let [outer, ridge, inner] = [ARM.outer, ARM.ridge, ARM.inner].map(|e| e.map(|p| on(p, side)));
        m.face(&[outer[0], ridge[0], ridge[1], outer[1]], FRONT);
        m.face(&[ridge[0], inner[0], inner[1], ridge[1]], FRONT);
        m.face(&[outer[0], outer[1], deep(outer[1]), deep(outer[0])], [side, 0.0, 0.0]);
        m.line(&[inner[0], outer[0], outer[1], on(ARM.outer[1], -side)]);
        let s = [SHOULDER.low, SHOULDER.tip, SHOULDER.back[0], SHOULDER.back[1], SHOULDER.top, SHOULDER.end].map(|p| on(p, side));
        m.face(&s, FRONT);
        m.face(&[s[1], s[2], deep(s[2]), deep(s[1])], [0.0, 1.0, 0.0]);
        m.face(&[s[2], s[4], deep(s[4]), deep(s[2])], [0.0, 1.0, 0.0]);
        m.line(&[s[0], s[1], s[2], s[3], s[4]]);
    }
    let [a, b] = [1.0, -1.0].map(|side| ARM.outer.map(|p| on(p, side)));
    let [c, d] = [1.0, -1.0].map(|side| ARM.inner.map(|p| on(p, side)));
    m.face(&[a[1], c[1], d[1], b[1]], FRONT);
}
/// The wedge between its arms, all of it as its lamp.
fn lamp(m: &mut Made<'_>) {
    let [r, l] = [1.0, -1.0].map(|side| WEDGE.outer.map(|p| on([p[0], p[1], p[2] + 0.4 * OUT], side)));
    m.face(&[r[0], r[1], l[1], l[0]], [0.0, 0.0, 1.0]);
    m.face(&[r[1], r[2], l[2], l[1]], [0.0, 0.0, 1.0]);
    let deep = |[x, y, _]: V3| [x, y, 0.0];
    m.face(&[r[0], l[0], deep(l[0]), deep(r[0])], [0.0, 1.0, 0.0]);
    for (s, w) in [(1.0, r), (-1.0, l)] {
        m.face(&[w[0], w[1], w[2], deep(w[2]), deep(w[0])], [s, 0.0, 0.0]);
    }
    m.line(&[l[0], r[0], r[1], r[2], l[2], l[1], l[0]]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is as large as the gate, small enough for a display, whole: each of its parts there, its nine chevrons at its top, its 39 places round its ring.
    #[test]
    fn the_gate_in_light_is_small_and_whole() {
        let l = lit();
        assert!((1_000..6_000).contains(&(l.faces.len() / 3)) && (300..1_200).contains(&(l.edges.len() / 2)), "{} {}", l.faces.len() / 3, l.edges.len() / 2);
        assert!(l.faces.iter().chain(&l.edges).all(|c| (*c as usize) < l.corners.len()));
        let far = |c: &[f32; 7]| f64::from(c[0]).hypot(f64::from(c[1])) / RADIUS;
        assert!(l.corners.iter().all(|c| (BAND.opening - 1e-6..1.09).contains(&far(c)) && f64::from(c[2]).abs() < 0.12 * RADIUS));
        assert!(l.corners.iter().all(|c| (f64::from(c[3]).hypot(f64::from(c[4])).hypot(f64::from(c[5])) - 1.0).abs() < 1e-5), "a way out of each");
        for part in 0..PARTS {
            let its: Vec<_> = l.corners.iter().filter(|c| c[6] as usize == part).collect();
            assert!(!its.is_empty() && (part < STONES || its.iter().all(|c| c[1] > 0.8 * RADIUS as f32)), "its part {part}");
        }
        let lines = l.edges.chunks_exact(2).filter(|e| l.corners[e[0] as usize][6] as usize == RING).count();
        assert_eq!(lines, SYMBOLS);
        // (Its front looks to the viewer.)
        let ring = l.corners.iter().filter(|c| c[6] as usize == RING);
        assert!(ring.clone().all(|c| c[5] > 0.9), "{:?}", ring.clone().next());
    }
}
