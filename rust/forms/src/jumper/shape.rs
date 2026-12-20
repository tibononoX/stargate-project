//! The puddle jumper's shape (today's `ships/shape.ts`): its size, its section, where its ends are; what its hull, its ramp and its cabin are all
//! built on. In metres: its port side +x, up y from its hull's floor, its nose +z, its middle at z = 0. Sums in today's order.
use super::mesh::unit;
use super::relief::{least, most};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::{asin, fixed, length, power, round};
use std::f64::consts::PI;

/// Its shape, m: its length from its nose's lip to its roof's rear edge, its width and height (its pods in); how high it is widest; how round its
/// section is over that and under it (a superellipse's power each), how wide it is flat under; its nose's face from its lip (so high) up and back to
/// the roof (so far back), the chin under the lip back to the floor; its rear, the ramp's plane, leaning out from the floor to the roof (so far); how
/// far the roof runs on past that plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub long: f64,
    pub wide: f64,
    pub tall: f64,
    pub waist: f64,
    pub top: f64,
    pub low: f64,
    pub keel: f64,
    pub lip: f64,
    pub nose_run: f64,
    pub chin_run: f64,
    pub rear_run: f64,
    pub tail: f64,
}
pub const SHAPE: Shape =
    Shape { long: 9.11, wide: 3.61, tall: 2.75, waist: 1.05, top: 2.0, low: 2.5, keel: 1.58, lip: 0.0, nose_run: 3.6, chin_run: 0.0, rear_run: 1.54, tail: 0.418 };
/// What hangs under its floor (today's `SKIRT`, `MEET`, `CHIN`, `TRAY`): its sides run on down so far; where its two floor plates meet; where its
/// sides' lower part begins to slope back under the nose, and where at its foot; its belly's tray.
pub const SKIRT: f64 = 0.13;
pub const MEET: f64 = 2.839;
pub struct Chin {
    pub top: f64,
    pub foot: f64,
}
pub const CHIN: Chin = Chin { top: 4.04, foot: 3.85 };
pub struct Tray {
    pub deep: f64,
    pub half: f64,
    pub top: f64,
    pub fore: f64,
    pub slope: f64,
}
pub const TRAY: Tray = Tray { deep: 0.37, half: 1.165, top: 1.32, fore: 3.504, slope: 1.08 };
/// How big it is, its pods in: long, wide, tall; how far its belly hangs under its floor (today's `JUMPER`).
pub fn size() -> [f64; 4] {
    [SHAPE.long, SHAPE.wide, fixed(SHAPE.tall + TRAY.deep, 2), TRAY.deep]
}

/// Its section, as a superellipse over its waist and another under it, cut flat at the floor: that one's half-height.
fn low_axis(s: &Shape) -> f64 {
    let a = s.wide / 2.0;
    s.waist / power(1.0 - power(least([s.keel / a, 0.999]), s.low), 1.0 / s.low)
}
/// Its half-width so high up.
pub fn half_at(y: f64, s: &Shape) -> f64 {
    let a = s.wide / 2.0;
    if y >= s.waist {
        return a * power(most([0.0, 1.0 - power((y - s.waist) / (s.tall - s.waist), s.top)]), 1.0 / s.top);
    }
    a * power(most([0.0, 1.0 - power((s.waist - y) / low_axis(s), s.low)]), 1.0 / s.low)
}

/// A corner of its section: where, the way out of it, how far round it is (m from the floor's middle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub p: P2,
    pub n: P2,
    pub s: f64,
}
/// Its section drawn fine: from the middle of its floor round to the middle of its roof.
fn fine(s: &Shape) -> Vec<P2> {
    let a = s.wide / 2.0;
    let b = low_axis(s);
    let mut fine: Vec<P2> = (0..=200).map(|k| [(s.keel * f64::from(k)) / 200.0, 0.0]).collect();
    let t0 = asin(power(least([1.0, s.waist / b]), s.low / 2.0));
    for k in 1..=2000 {
        let t = t0 * (1.0 - f64::from(k) / 2000.0);
        fine.push([a * power(cos(t), 2.0 / s.low), s.waist - b * power(sin(t), 2.0 / s.low)]);
    }
    for k in 1..=2000 {
        let t = (f64::from(k) / 2000.0) * (PI / 2.0);
        fine.push([a * power(cos(t), 2.0 / s.top), s.waist + (s.tall - s.waist) * power(sin(t), 2.0 / s.top)]);
    }
    let last = fine.len() - 1;
    fine[last] = [0.0, s.tall];
    fine
}
/// Its section's right half (its port side, +x), from the middle of its floor round to the middle of its roof: corners some `step` apart along it.
/// Heights in `keep` get a corner of their own, and so do places across its floor in `keep_across`.
pub fn section(s: &Shape, step: f64, keep: &[f64], keep_across: &[f64]) -> Vec<Round> {
    let fine = fine(s);
    // (Along it, m; then corners every `step`, and at the heights kept.)
    let mut along = vec![0.0];
    for i in 1..fine.len() {
        along.push(along[i - 1] + length([fine[i][0] - fine[i - 1][0], fine[i][1] - fine[i - 1][1]]));
    }
    let total = along[along.len() - 1];
    let n = most([8.0, round(total / step)]);
    let mut marks: Vec<f64> = (0..=n as usize).map(|k| (total * k as f64) / n).collect();
    for &y in keep {
        for i in 1..fine.len() {
            let (p, q) = (fine[i - 1], fine[i]);
            if (p[1] - y) * (q[1] - y) < 0.0 || (q[1] == y && p[1] != y) {
                marks.push(along[i - 1] + ((y - p[1]) / (q[1] - p[1])) * (along[i] - along[i - 1]));
            }
        }
    }
    // (On the floor, how far round is how far across; its edge, where the side begins, always has one.)
    marks.extend(keep_across.iter().chain([&s.keel]).filter(|&&x| x > 0.0 && x <= s.keel));
    marks.sort_by(f64::total_cmp);
    marks.dedup();
    let sorted: Vec<f64> = (0..marks.len()).filter(|&i| i == 0 || marks[i] - marks[i - 1] > 1e-4).map(|i| marks[i]).collect();
    let mut out: Vec<Round> = Vec::new();
    let mut i = 1;
    for m in sorted {
        while i < fine.len() - 1 && along[i] < m {
            i += 1;
        }
        let gap = along[i] - along[i - 1];
        let t = (m - along[i - 1]) / if gap == 0.0 { 1.0 } else { gap };
        out.push(Round { p: [fine[i - 1][0] + (fine[i][0] - fine[i - 1][0]) * t, fine[i - 1][1] + (fine[i][1] - fine[i - 1][1]) * t], n: [0.0, 0.0], s: m });
    }
    ways_out(&mut out);
    out
}
/// The way out of each corner: square to the chord through its neighbours; straight down on the floor, straight up at the roof's middle; at the
/// floor's edge, where the side begins, the side's way out there, as its next corner gives it.
fn ways_out(out: &mut [Round]) {
    let across = |p: P2, q: P2| {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l = length([dx, dy]);
        let l = if l == 0.0 { 1.0 } else { l };
        [dy / l, -dx / l]
    };
    let last = out.len() - 1;
    for k in 0..out.len() {
        let (p, q) = (out[k.saturating_sub(1)].p, out[(k + 1).min(last)].p);
        out[k].n = if out[k].p[1] < 1e-9 {
            [0.0, -1.0]
        } else if k == last {
            [0.0, 1.0]
        } else {
            across(p, q)
        };
    }
    let keel = (0..out.len()).find(|&i| out[i].p[1] < 1e-9 && out.get(i + 1).map_or(1.0, |c| c.p[1]) >= 1e-9);
    if let Some(keel) = keel.filter(|k| k + 1 < out.len()) {
        out[keel].n = across(out[keel].p, out[keel + 1].p);
    }
}

/// How high its side is so far round from its floor's middle (m): of a section drawn every centimetre (`section(s, 0.01, &[], &[])`).
pub fn height_on(fine: &[Round], r: f64) -> f64 {
    let k = fine.iter().position(|c| c.s >= r).map_or(1, |k| k.max(1));
    let (a, b) = (fine[k - 1], fine[k]);
    a.p[1] + ((b.p[1] - a.p[1]) * (r - a.s)) / (b.s - a.s)
}
pub fn height_at(s: &Shape, r: f64) -> f64 {
    height_on(&section(s, 0.01, &[], &[]), r)
}

/// Its ends: where the nose's face, the chin and the ramp's plane are so high up (z), and the ways out of them; `rear`: the roof's own end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ends {
    s: Shape,
    pub front: f64,
    pub rear: f64,
    pub face_out: V3,
    pub chin_out: V3,
    pub rear_out: V3,
}
pub fn ends(s: &Shape) -> Ends {
    Ends {
        s: *s,
        front: s.long / 2.0,
        rear: -s.long / 2.0,
        face_out: unit([0.0, s.nose_run, s.tall - s.lip]),
        chin_out: unit([0.0, -s.chin_run, s.lip]),
        rear_out: unit([0.0, -s.rear_run, -s.tall]),
    }
}
impl Ends {
    pub fn face_at(&self, y: f64) -> f64 {
        self.front - ((y - self.s.lip) * self.s.nose_run) / (self.s.tall - self.s.lip)
    }
    pub fn chin_at(&self, y: f64) -> f64 {
        self.front - ((self.s.lip - y) * self.s.chin_run) / most([self.s.lip, 1e-6])
    }
    pub fn nose_at(&self, y: f64) -> f64 {
        if y >= self.s.lip { self.face_at(y) } else { self.chin_at(y) }
    }
    pub fn rear_at(&self, y: f64) -> f64 {
        self.rear + self.s.tail + ((self.s.tall - y) * self.s.rear_run) / self.s.tall
    }
}
