//! What a creeping plant grows on by a gate: the ground, the gate's outer ring, its DHD, as one skin (how far off it a place is, which way out), and
//! where on them it may not go: the ring that turns, the chevrons' faces, the DHD's keys. Metres from the gate's foot, x right, y up, z to the viewer.
use base::sums::{atan2, cos, length, round, sin};

use crate::dhd::layout::{OVAL_RIM, on_oval};
use crate::dhd::place::{DhdPlace, to_head};
use crate::dhd::stand::{LEGS, STANCE_FOOT, STANCE_TOP, STANDS};
use crate::gate::layout::{BAND, CHEVRONS, COLLAR, DEG, RADIUS, frame_at, through};
use crate::grow::{V3, add, mul, sub, unit};
use crate::place::{clamp, lerp};

/// The ground round a gate, read by the metre: its heights, row by row along x.
#[derive(Clone, Debug)]
pub struct Land {
    pub high: Vec<f64>,
}
impl Land {
    /// Where its grid begins, how far apart its places are, m; how many of them along x and along z.
    pub const FROM: [f64; 2] = [-8.4, -6.0];
    pub const STEP: f64 = 0.4;
    pub const SIZE: [usize; 2] = [43, 36];

    /// Its places, in the order its heights are told.
    pub fn places() -> impl Iterator<Item = [f64; 2]> {
        (0..Land::SIZE[1]).flat_map(|j| (0..Land::SIZE[0]).map(move |i| [Land::FROM[0] + Land::STEP * i as f64, Land::FROM[1] + Land::STEP * j as f64]))
    }
    /// How high it is at a place, its edge's height past it.
    pub fn at(&self, x: f64, z: f64) -> f64 {
        let on = |v: f64, k: usize| {
            let at = ((v - Land::FROM[k]) / Land::STEP).clamp(0.0, (Land::SIZE[k] - 1) as f64 - 1e-6);
            (at.floor() as usize, at - at.floor())
        };
        let ((i, u), (j, v)) = (on(x, 0), on(z, 1));
        let h = |i: usize, j: usize| self.high.get(j * Land::SIZE[0] + i).copied().unwrap_or(0.0);
        lerp(lerp(h(i, j), h(i + 1, j), u), lerp(h(i, j + 1), h(i + 1, j + 1), u), v)
    }
    /// Whether a place is on it, a step from its edge.
    pub fn holds(&self, [x, _, z]: V3) -> bool {
        let far = |k: usize| Land::FROM[k] + Land::STEP * (Land::SIZE[k] - 2) as f64;
        x > Land::FROM[0] + Land::STEP && z > Land::FROM[1] + Land::STEP && x < far(0) && z < far(1)
    }
}

/// How rounded the skin is where two of them meet, m; the gate's own corners.
const MEETS: f64 = 0.07;
const CORNER: f64 = 0.03;
/// How far round a chevron's face is kept bare, radii: at its foot, at the frame's corner.
const CHEVRON: [[f64; 2]; 2] = [[0.86, 0.05], [0.985, 0.125]];

pub struct Stood<'a> {
    pub land: &'a Land,
    /// How high the gate's middle is.
    pub gate: f64,
    pub dhd: DhdPlace,
}
/// Two skins as one, rounded where they meet.
fn meet(a: f64, b: f64) -> f64 {
    let h = clamp(0.5 + 0.5 * (b - a) / MEETS);
    lerp(b, a, h) - MEETS * h * (1.0 - h)
}
impl Stood<'_> {
    /// A place as the gate has it: from its middle, in radii.
    fn on_gate(&self, p: V3) -> V3 {
        [p[0] / RADIUS, (p[1] - self.gate) / RADIUS, p[2] / RADIUS]
    }
    /// How far round it a place is from the nearest chevron, radians.
    fn from_chevron([x, y, _]: V3) -> f64 {
        let each = 360.0 / CHEVRONS as f64 * DEG;
        let a = atan2(x, y);
        a - each * round(a / each)
    }
    /// How far off the gate's stone, m.
    pub fn off_gate(&self, p: V3) -> f64 {
        let q = self.on_gate(p);
        let (r, z) = (length([q[0], q[1]]), q[2].abs());
        let high = frame_at(r.clamp(0.9262, BAND.outer));
        let out = if z < COLLAR.wide { COLLAR.floor } else { lerp(BAND.outer + 0.004, 1.018, clamp((0.26 - Stood::from_chevron(q).abs()) / 0.02)) };
        let middle = 0.5 * (out + BAND.opening);
        let (dr, dz) = ((r - middle).abs() - 0.5 * (out - BAND.opening) + CORNER / RADIUS, z - high + CORNER / RADIUS);
        (length([dr.max(0.0), dz.max(0.0)]) + dr.max(dz).min(0.0)) * RADIUS - CORNER
    }
    /// How far off the DHD's legs, its core and its dish, m.
    pub fn off_dhd(&self, p: V3) -> f64 {
        let d = &self.dhd;
        let (dx, dy, dz) = (p[0] - d.x, p[1] - d.y, p[2] - d.z);
        let (c, s) = (cos(d.turn), sin(d.turn));
        let at = [dx * c - dz * s, dy, dx * s + dz * c];
        let core = (length([at[0] / 0.3, at[2] / 0.2]) - 1.0) * 0.2;
        let mut off = core.max(at[1] - 0.72);
        for [top, foot] in LEGS {
            for side in [-1.0, 1.0] {
                let ([tx, tz], [fx, fz]) = (on_oval(STANCE_TOP, side * top), on_oval(STANCE_FOOT, side * foot));
                let (a, along) = ([fx, 0.0, fz], [tx - fx, 0.72, tz - fz]);
                let from = sub(at, a);
                let k = clamp((from[0] * along[0] + from[1] * along[1] + from[2] * along[2]) / (along[0] * along[0] + along[1] * along[1] + along[2] * along[2]));
                off = off.min(length(sub(from, mul(along, k))) - lerp(0.118, 0.095, k));
            }
        }
        // (Its dish and rim: an oval plate, leaning.)
        let h = to_head(d.turn, [dx, dy - STANDS, dz]);
        let front = if h[2] > 0.0 { OVAL_RIM.front } else { OVAL_RIM.back } + 0.05;
        let round = (length([h[0] / (OVAL_RIM.across + 0.05), h[2] / front]) - 1.0) * front;
        off.min(round.max((h[1] + 0.05).abs() - 0.065))
    }
    /// How far off the nearest skin, m.
    pub fn off(&self, p: V3) -> f64 {
        let mut d = p[1] - self.land.at(p[0], p[2]);
        if p[2].abs() < 1.2 {
            d = meet(d, self.off_gate(p));
        }
        if (p[0] - self.dhd.x).abs() < 1.5 && (p[2] - self.dhd.z).abs() < 1.5 {
            d = meet(d, self.off_dhd(p));
        }
        d
    }
    /// Which way out of it is.
    pub fn out(&self, p: V3) -> V3 {
        let e = 0.004;
        let along = |k: usize| {
            let mut by = [0.0; 3];
            by[k] = e;
            self.off(add(p, by)) - self.off(sub(p, by))
        };
        unit([along(0), along(1), along(2)])
    }
    /// A place brought to so far off the skin.
    pub fn onto(&self, mut p: V3, off: f64) -> V3 {
        for _ in 0..3 {
            let d = self.off(p) - off;
            p = sub(p, mul(self.out(p), d));
        }
        p
    }
    /// Which way a stem on the gate's edge bends by a chevron: to the edge's middle, the only way past it.
    pub fn past_chevron(&self, p: V3) -> V3 {
        let q = self.on_gate(p);
        let by = length([q[0], q[1]]) > 0.985 && Stood::from_chevron(q).abs() < 0.24 && q[2].abs() < 0.12;
        [0.0, 0.0, if by { -(q[2] / 0.03).clamp(-1.0, 1.0) } else { 0.0 }]
    }
    /// Whether a place is on a chevron's face, or before it.
    pub fn on_chevron(&self, p: V3) -> bool {
        let q = self.on_gate(p);
        let a = Stood::from_chevron(q);
        let r = length([q[0], q[1]]);
        let (x, y) = ((r * sin(a)).abs(), r * cos(a));
        // (Its wedge's top shows from the edge as well.)
        q[2].abs() < 0.16 && ((q[2].abs() > 0.045 && y > 0.86 && y < 1.03 && x < through(&CHEVRON, y.min(0.985))) || (q[2].abs() > 0.03 && (1.0..1.06).contains(&y) && x < 0.062))
    }
    /// Whether what stands before the gate, off it, would touch what of it turns, or lie on the DHD's keys.
    pub fn touches(&self, p: V3) -> bool {
        let q = self.on_gate(p);
        (q[2].abs() < 0.095 && length([q[0], q[1]]) < 0.93) || self.on_keys(p)
    }
    /// Whether a place is before or behind a chevron, however far off the gate's face: what stands off it leaves them seen.
    pub fn hides_chevron(&self, p: V3) -> bool {
        let q = self.on_gate(p);
        let (a, r) = (Stood::from_chevron(q), length([q[0], q[1]]));
        (r * sin(a)).abs() < 0.1 && (0.85..1.08).contains(&(r * cos(a)))
    }
    /// Whether nothing may grow there: the ring that turns and the opening, a chevron's face, the DHD's keys.
    pub fn bare(&self, p: V3) -> bool {
        let q = self.on_gate(p);
        // (Low over the ground a runner passes under the opening, over what of the ring is buried.)
        let low = p[1] - self.land.at(p[0], p[2]) < 0.16;
        if q[2].abs() < 0.14 && length([q[0], q[1]]) < 0.93 && !low {
            return true;
        }
        self.on_chevron(p) || self.on_keys(p)
    }
    fn on_keys(&self, p: V3) -> bool {
        let d = &self.dhd;
        let h = to_head(d.turn, [p[0] - d.x, p[1] - d.y - STANDS, p[2] - d.z]);
        h[1] > -0.03 && h[1] < 0.4 && length([h[0] / OVAL_RIM.across, h[2] / 0.55]) < 1.02
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The skin is where the gate's stone is: its edge, its frame's face; its ring, its chevrons and the DHD's keys are bare.
    #[test]
    fn it_grows_on_the_stone_and_off_what_moves() {
        let land = Land { high: vec![0.0; Land::SIZE[0] * Land::SIZE[1]] };
        let s = Stood { land: &land, gate: 2.135, dhd: crate::dhd::told::place_at(0.0) };
        let at = |r: f64, a: f64, z: f64| [r * sin(a * DEG), 2.135 + r * cos(a * DEG), z];
        assert!(s.off(at(3.365, 60.0, 0.0)).abs() < 0.01 && s.off(at(3.313, 60.0, 0.12)).abs() < 0.01, "{} {}", s.off(at(3.365, 60.0, 0.0)), s.off(at(3.313, 60.0, 0.12)));
        assert!(s.off(at(3.2, 60.0, 0.23)).abs() < 0.03, "{}", s.off(at(3.2, 60.0, 0.23)));
        assert!(!s.bare(at(3.37, 60.0, 0.0)) && !s.bare(at(3.15, 60.0, 0.25)) && s.bare(at(2.9, 60.0, 0.12)) && s.bare(at(3.2, 40.0, 0.24)));
        assert!(!s.bare([0.5, 0.05, 0.0]) && s.bare([0.0, 1.0, 0.0]));
        let d = s.dhd;
        assert!(s.bare([d.x, STANDS + 0.05, d.z]) && !s.bare([d.x + 0.4, 0.3, d.z]));
        let (p, n) = (s.onto([3.0, 0.4, 2.0], 0.02), s.out([3.0, 0.0, 2.0]));
        assert!((p[1] - 0.02).abs() < 1e-3 && n[1] > 0.99);
    }
}
