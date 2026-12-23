//! His feet off the ground, and what is heard of them on it (today's `walked`).
use super::{Airs, FLAT, Frame, Stride};
use crate::foot::MOVES;
use crate::person::body::played::STRIKE;
use crate::person::body::{Cue, Did, Part};
use crate::person::feet::{Foot, rocker, ways};
use crate::person::holds::{air_foot, shares};
use forms::person::math::{RAD, between, hypot2, least, mix, most, toward, turn_to};
use forms::person::pose::FootAt;
use forms::person::skeleton::{Sided, bone, sided};

impl Frame<'_> {
    /// His feet off the ground: under him, his legs as a jump has them.
    pub(super) fn feet_in_air(&mut self) {
        let (w, m, size) = (self.w, self.m, self.size);
        let Airs { rising, apart, lead, .. } = self.a;
        let way = ways(self.s.hips_face);
        let k = toward(if w.grounded { 30.0 } else { 15.0 }, self.dt);
        let by = [m.x - w.last.x, m.z - w.last.z];
        let feet = self.s.feet;
        self.s.feet = [0, 1].map(|i| {
            let f = feet[i];
            let s = if i == 1 { -1.0 } else { 1.0 };
            let [ahead, up, slope] = air_foot(rising, apart, i == lead);
            let slope = slope * RAD;
            let to = [m.x + way.lx * s * 0.095 + way.fx * ahead, rocker(slope).1 + up, m.z + way.lz * s * 0.095 + way.fz * ahead];
            // His toes are the last to leave the ground: his hips go first, his legs straighten.
            let hip = w.pose.at[sided(Sided::UpperLeg, i)][1] / size + m.y - w.last.y;
            let hangs = shares(rising)[0] * if i == lead { 1.0 - apart } else { 1.0 };
            let y = most(mix(to[1], least(to[1], hip - 0.835 - m.y), hangs), self.g.at(f.at.x, f.at.z) + rocker(f.at.slope).1 - m.y);
            // (He goes with it: it is eased from where it was under him.)
            let a = f.at;
            let at = FootAt {
                x: mix(a.x + by[0], to[0], k),
                z: mix(a.z + by[1], to[2], k),
                y: m.y + mix(a.y - w.last.y, y, k),
                slope: mix(a.slope, slope, k),
                bend: a.bend * (1.0 - k),
                grade: [a.grade[0] * (1.0 - k), a.grade[1] * (1.0 - k)],
                heading: a.heading + turn_to(a.heading, self.s.hips_face + s * 4.0 * RAD) * k,
                knee: a.knee,
            };
            Foot { at, planted: false, from: None, u: 0.0, ..f }
        });
    }
    /// Each foot as it comes down, and leaves; a skid.
    pub(super) fn heard(&mut self) {
        let (w, m, speed) = (self.w, self.m, self.speed);
        let Stride { gait, moving, pace, feet, .. } = self.s;
        if w.grounded && m.grounded {
            for (side, (f, was)) in feet.iter().zip(&w.feet).enumerate() {
                let force = if moving { most(if gait.run > 0.5 { STRIKE } else { 0.0 }, mix(mix(0.1, 0.3, between(0.4, MOVES.walk, pace)), mix(0.6, 0.88, between(MOVES.run, 6.0, pace)), gait.run) * if m.crouched { 0.35 } else { 1.0 }) } else { 0.12 };
                if f.planted && !was.planted {
                    self.did.push(Did::of(if moving { Cue::Step } else { Cue::Scuff }, self.world(&f.on), force, side).part(if gait.run > 0.5 { Part::Ball } else { Part::Heel }));
                    // (His gear shakes at every step of a run, every other one of a walk.)
                    if moving && (gait.run > 0.5 || side == 0) {
                        self.did.push(Did::of(Cue::Gear, w.pose.at[bone::UPPER_CHEST], force, side));
                    }
                } else if !f.planted && was.planted && moving {
                    self.did.extend([Did::of(Cue::Push, self.world(&was.on), force, side).part(Part::Ball), Did::of(Cue::Cloth, w.pose.at[0], force, side)]);
                } else if f.planted && moving && gait.run <= 0.5 && was.at.slope > FLAT && f.at.slope <= FLAT {
                    // Walking, the sole comes down after the heel.
                    self.did.push(Did::of(Cue::Step, self.world(&f.on), force, side).part(Part::Ball));
                }
            }
        }
        // Stopping hard from a sprint, he skids.
        if m.grounded && self.a.push < -9.0 && hypot2(w.last.vx, w.last.vz) > 3.6 && speed > 1.5 && (self.time * 6.0).floor() != (w.time * 6.0).floor() {
            self.did.push(Did::of(Cue::Skid, [self.at.x, self.at.y, self.at.z], between(2.0, 5.0, speed), 0).long(0.2));
        }
    }
}
