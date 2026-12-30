//! Whoever is aboard has the jumper for the world (the owner, 2026-12-14: "when entering a ship, it should become the new reference for the player";
//! today's `jumperFly.ts` `tiltOf`, `tilted`, `tiltedSkin`, `tiltedEye` and `CameraTrial.tsx` `carriedIn`): he walks and sits in it as if it stood
//! level where it was as he came aboard, whatever it does since (`own`), and what is drawn of him is moved and turned from there to where it is
//! (`now`). So its floors are level under him on any slope, he goes with it as it flies, and nothing of him has to be carried from beat to beat.
//! Coming aboard or leaving it on a slope, he leans over to its upright, or back to the world's, over a moment (`Lean`), about his feet. Pure.
use base::sums::{acos, atan2, cos, exp, length, sin};

use crate::rig::{Eye, Land};
use crate::ship::{Q, matrix_of, times};
use crate::views::eye_turn;
use forms::jumper::V3;
use forms::jumper::told::{Parked, turn_of};

/// The jumper as it would stand level, round as it is; as it is, where it stands so already.
pub fn level_of(p: &Parked) -> Parked {
    if (p.turn[4] - 1.0).abs() < 1e-15 { *p } else { Parked { at: p.at, turn: turn_of(atan2(p.turn[6], p.turn[8])) } }
}
/// Where who is aboard is reckoned, and where the jumper is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Within {
    pub own: Parked,
    pub now: Parked,
}
impl Within {
    /// Come aboard as it is now.
    pub fn of(now: &Parked) -> Within {
        Within { own: level_of(now), now: *now }
    }
    /// From where he is reckoned to the chart; none: they are the same.
    pub fn held(&self) -> Option<Held> {
        (self.own != self.now).then(|| Held { from: self.own.at, to: self.now.at, turn: times_back(&self.now.turn, &self.own.turn) })
    }
    /// How far it has turned round the upright since he came aboard, radians; and how it is tilted now.
    pub fn turned(&self) -> (f64, Q) {
        let (now, own) = (level_of(&self.now).turn, self.own.turn);
        let (yaw, was) = (atan2(now[6], now[8]), atan2(own[6], own[8]));
        (if now == own { 0.0 } else { atan2(sin(yaw - was), cos(yaw - was)) }, quat_of(&times_back(&self.now.turn, &now)))
    }
}
/// a times b's other way round, column by column.
fn times_back(a: &[f64; 9], b: &[f64; 9]) -> [f64; 9] {
    std::array::from_fn(|k| (0..3).map(|j| a[j * 3 + k % 3] * b[j * 3 + k / 3]).sum())
}
/// A turn as a quaternion, from its matrix (`ship::matrix_of`'s other way).
pub fn quat_of(m: &[f64; 9]) -> Q {
    let (xx, yy, zz) = (m[0], m[4], m[8]);
    // (From the greatest of the four, none of which is then divided by next to nothing.)
    let four = [1.0 + xx + yy + zz, 1.0 + xx - yy - zz, 1.0 - xx + yy - zz, 1.0 - xx - yy + zz];
    let k = (1..4).fold(0, |k, i| if four[i] > four[k] { i } else { k });
    let s = 2.0 * four[k].max(0.0).sqrt();
    let q = match k {
        0 => [0.25 * s, (m[5] - m[7]) / s, (m[6] - m[2]) / s, (m[1] - m[3]) / s],
        1 => [(m[5] - m[7]) / s, 0.25 * s, (m[1] + m[3]) / s, (m[6] + m[2]) / s],
        2 => [(m[6] - m[2]) / s, (m[1] + m[3]) / s, 0.25 * s, (m[5] + m[7]) / s],
        _ => [(m[1] - m[3]) / s, (m[6] + m[2]) / s, (m[5] + m[7]) / s, 0.25 * s],
    };
    crate::ship::unit(q)
}
pub fn back(q: Q) -> Q {
    [q[0], -q[1], -q[2], -q[3]]
}
/// So much of a turn (0 none, 1 all of it), the short way.
pub fn share(q: Q, k: f64) -> Q {
    let q = if q[0] < 0.0 { q.map(|c| -c) } else { q };
    let long = length([q[1], q[2], q[3]]);
    if long < 1e-12 {
        return UPRIGHT;
    }
    let half = acos(q[0].min(1.0)) * k;
    let s = sin(half) / long;
    [cos(half), q[1] * s, q[2] * s, q[3] * s]
}

/// How far he still leans from the upright he is to stand by: turned so about his feet.
pub const UPRIGHT: Q = [1.0, 0.0, 0.0, 0.0];
/// He comes upright so fast, a second; upright once within so much, radians.
const RIGHTS: f64 = 7.0;
const THERE: f64 = 1e-3;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean(pub Q);
impl Lean {
    pub fn beat(&mut self, s: f64) {
        if self.0 != UPRIGHT {
            self.0 = share(self.0, exp(-s * RIGHTS));
            if length([self.0[1], self.0[2], self.0[3]]) < 0.5 * THERE {
                self.0 = UPRIGHT;
            }
        }
    }
    /// Come aboard what is tilted so: he leans as he stood; left it: as he stood in it.
    pub fn aboard(&mut self, tilt: Q) {
        self.0 = times(self.0, back(tilt));
    }
    pub fn ashore(&mut self, tilt: Q) {
        self.0 = times(self.0, tilt);
    }
}

/// Places and ways as they are reckoned taken to the chart: turned so (column by column) about `from`, which is at `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub from: V3,
    pub to: V3,
    pub turn: [f64; 9],
}
impl Held {
    /// Where they are reckoned.
    pub const NONE: Held = Held { from: [0.0; 3], to: [0.0; 3], turn: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    /// That (none: as reckoned), leaning about his feet, where they are reckoned; none: it moves nothing.
    pub fn leaning(held: Option<Held>, feet: V3, lean: Q) -> Option<Held> {
        if lean == UPRIGHT {
            return held;
        }
        let turn = quat_of(&held.map_or([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], |h| h.turn));
        Some(Held { from: feet, to: held.map_or(feet, |h| h.at(feet)), turn: matrix_of(times(lean, turn)) })
    }
    pub fn at(&self, p: V3) -> V3 {
        let v = self.way([p[0] - self.from[0], p[1] - self.from[1], p[2] - self.from[2]]);
        [self.to[0] + v[0], self.to[1] + v[1], self.to[2] + v[2]]
    }
    pub fn way(&self, v: V3) -> V3 {
        crate::ship::out_of(&self.turn, v)
    }
    /// From the chart to where they are reckoned.
    pub fn back(&self, p: V3) -> V3 {
        let v = self.back_way([p[0] - self.to[0], p[1] - self.to[1], p[2] - self.to[2]]);
        [self.from[0] + v[0], self.from[1] + v[1], self.from[2] + v[2]]
    }
    pub fn back_way(&self, v: V3) -> V3 {
        crate::ship::into(&self.turn, v)
    }
    /// An eye: its place, its way and its roll.
    pub fn eye(&self, e: Eye) -> Eye {
        let (ahead, right) = eye_ways(&e);
        let [yaw, pitch, roll] = eye_turn(self.way(ahead), self.way(right));
        Eye { at: self.at(e.at), pitch, yaw, roll }
    }
    /// The land's height where they are reckoned: what of it stands over or under a place there, up along its own upright. `near`: a height by
    /// it. (A slope the jumper lies on is level there; far under it as it flies, somewhere under.)
    pub fn land(&self, land: Land, [x, z]: [f64; 2], near: f64) -> f64 {
        let mut y = near;
        for _ in 0..3 {
            let [cx, cy, cz] = self.at([x, y, z]);
            y += (land(cx, cz) - cy) / self.turn[4].max(0.5);
        }
        y
    }
    /// A character's joints for the card (three rows of an affine matrix each) taken there, reckoned from the eye, into `out`, its room kept. (From
    /// the chart's middle, millions of km out, their short numbers went by kilometres: he was drawn as a strip along the jumper's way, 2026-12-26.)
    pub fn skin(&self, skin: &[f32], eye: V3, out: &mut Vec<f32>) {
        let (t, at) = (&self.turn, self.at([0.0; 3]));
        let o = [at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]];
        out.clear();
        out.reserve(skin.len());
        for bone in skin.chunks_exact(12) {
            for i in 0..3 {
                for k in 0..4 {
                    let v: f64 = (0..3).map(|j| t[j * 3 + i] * f64::from(bone[j * 4 + k])).sum();
                    out.push((v + if k == 3 { o[i] } else { 0.0 }) as f32);
                }
            }
        }
    }
}
/// The ways an eye looks and has to its right.
fn eye_ways(e: &Eye) -> (V3, V3) {
    let ([sy, cy], [sp, cp], [sr, cr]) = ([sin(e.yaw), cos(e.yaw)], [sin(e.pitch), cos(e.pitch)], [sin(e.roll), cos(e.roll)]);
    let (right, up) = ([cy, 0.0, -sy], [-sy * sp, cp, -cy * sp]);
    ([-sy * cp, -sp, -cy * cp], [0, 1, 2].map(|k| right[k] * cr - up[k] * sr))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ship::round_up;
    use forms::jumper::told::{into_ship, out_of_ship};

    fn off(a: V3, b: V3) -> f64 {
        length([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
    }
    /// The jumper so far round, then its nose so far up and rolled so, degrees, at a place.
    fn tilted(at: V3, [yaw, up, roll]: [f64; 3]) -> Parked {
        let half = |d: f64| (d.to_radians() / 2.0).sin_cos();
        let ((su, cu), (sr, cr)) = (half(-up), half(roll));
        Parked { at, turn: matrix_of(times(times(round_up(yaw.to_radians()), [cu, su, 0.0, 0.0]), [cr, 0.0, 0.0, sr])) }
    }
    #[test]
    fn a_turn_is_the_same_from_its_matrix() {
        for q in [[1.0, 0.0, 0.0, 0.0], [0.1, 0.9, 0.3, -0.2], [0.1, -0.2, 0.9, 0.3], [-0.1, 0.3, 0.2, 0.9], [0.5, 0.5, -0.5, 0.5]] {
            let q = crate::ship::unit(q);
            let (a, b) = (matrix_of(q), matrix_of(quat_of(&matrix_of(q))));
            assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-12), "{q:?}: {a:?} {b:?}");
        }
    }
    /// However far out it is, his bones are where they are to a hair, told from the eye; from the chart's middle they went by kilometres.
    #[test]
    fn his_bones_hold_however_far_out() {
        let far = [3.1e9, 1.6e11, -7.7e10];
        let w = Within { own: Within::of(&tilted([40.0, 310.0, -7.0], [0.0; 3])).own, now: tilted(far, [25.0, 5.0, 3.0]) };
        let bone = [1.0, 0.0, 0.0, 40.4, 0.0, 1.0, 0.0, 311.2, 0.0, 0.0, 1.0, -6.1];
        let (eye, mut out) = ([far[0] + 3.0, far[1] + 5.0, far[2] - 20.0], Vec::new());
        w.held().unwrap().skin(&bone, eye, &mut out);
        let true_at = w.held().unwrap().at([40.4, 311.2, -6.1]);
        let told = [f64::from(out[3]) + eye[0], f64::from(out[7]) + eye[1], f64::from(out[11]) + eye[2]];
        assert!(off(told, true_at) < 1e-4, "{told:?} {true_at:?}");
    }
    /// Wherever it goes and however it turns, looping over too, who stands in it stands at the same place of it, looking the same way in it, the same
    /// way up; back from the chart, where he was.
    #[test]
    fn who_is_aboard_goes_with_it() {
        let mut w = Within::of(&tilted([40.0, 310.0, -7.0], [25.0, 5.0, 3.0]));
        let stands = [0.4, 0.8, -1.2];
        let own = out_of_ship(&w.own, stands);
        let e = Eye { at: own, pitch: 0.2, yaw: 1.1, roll: 0.0 };
        let looks = into_ship(&w.own, eye_ways(&e).0, true);
        for turn in [[25.0, 5.0, 3.0], [25.0, 45.0, 0.0], [200.0, 0.0, 45.0], [310.0, 89.0, 170.0], [310.0, 91.0, 170.0], [-90.0, 180.0, 10.0]] {
            w.now = tilted([5000.0, 2.0, 900.0], turn);
            let h = w.held().expect("moved");
            assert!(off(into_ship(&w.now, h.at(own), false), stands) < 1e-9 && off(h.back(h.at(own)), own) < 1e-9);
            let seen = h.eye(e);
            let (ahead, right) = eye_ways(&seen);
            assert!(off(into_ship(&w.now, ahead, true), looks) < 1e-9, "{turn:?}: looks another way in it");
            assert!(into_ship(&w.now, right, true)[1].abs() < 1e-9, "{turn:?}: his head rolled in it");
        }
    }
    /// Coming aboard on a slope nothing of him jumps: his feet where they were, leaning as he stood, upright in it soon after; leaving it the same.
    #[test]
    fn he_leans_over_to_its_upright_and_back() {
        let ship = tilted([10.0, 500.0, 3.0], [70.0, 15.0, 4.0]);
        let (w, feet) = (Within::of(&ship), [11.0, 499.4, 5.0]);
        let mut lean = Lean(UPRIGHT);
        let head = [feet[0] + 0.1, feet[1] + 1.7, feet[2]];
        let h = w.held().unwrap();
        lean.aboard(w.turned().1);
        let own = h.back(feet);
        let same = |v: V3| [own[0] + v[0] - feet[0], own[1] + v[1] - feet[1], own[2] + v[2] - feet[2]];
        let now = Held::leaning(Some(h), own, lean.0).unwrap();
        assert!(off(now.at(own), feet) < 1e-9 && off(now.at(same(head)), head) < 1e-9, "his head jumps");
        for _ in 0..240 {
            lean.beat(1.0 / 120.0);
        }
        assert_eq!(Held::leaning(Some(h), own, lean.0), Some(h), "upright in it");
        lean.ashore(w.turned().1);
        let out = Held::leaning(None, feet, lean.0).unwrap();
        assert!(off(out.at(head), h.at(same(head))) < 1e-9, "his head jumps as he leaves");
        // (Turned round meanwhile, he is turned as much.)
        let turned = Within { own: w.own, now: tilted([0.0; 3], [100.0, 15.0, 4.0]) };
        assert!((turned.turned().0 - 30f64.to_radians()).abs() < 1e-9, "{}", turned.turned().0);
    }
    /// On the slope it lies along, the land is level under him, under its floors all along; and parked level nothing is moved at all.
    #[test]
    fn a_slope_is_level_under_it() {
        for up in [5.0, 15.0] {
            let ship = tilted([10.0, 500.0, 3.0], [0.0, up, 0.0]);
            let w = Within::of(&ship);
            let slope = |_: f64, z: f64| 500.0 + (z - 3.0) * f64::tan(up.to_radians());
            for z in [-6.0, 0.0, 4.0] {
                let y = w.held().unwrap().land(&slope, [10.5, 3.0 + z], 501.0);
                assert!((y - 500.0).abs() < 1e-3, "{up} degrees, {z} m along it: {y}");
            }
        }
        let flat = Parked { at: [11.0, 3.0, 2.0], turn: turn_of(std::f64::consts::PI) };
        assert!(Within::of(&flat).held().is_none() && Within::of(&flat).own == flat);
    }
}
