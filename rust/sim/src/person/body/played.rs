//! Walking and running on open ground, he goes as people were recorded to; and the moment he no longer does (today's `walked`, those parts).
use super::steps::{Frame, Spare};
use super::{Cue, Did, Last, Part, Walker};
use crate::person::feet::{BODY, Foot, Spot, come_down, even_at, foot_at_home, gait_of, lifted};
use crate::person::recorded::{Feet, ease_from, eased_on, footed, going_from, hips_of, legs_of, played, recorded_body, settles};
use crate::person::over::reaches::reached;
use crate::person::over::springs::dressed;
use base::sums::{asin, atan2, cos, sin};
use forms::person::math::{between, clamp, eased, hypot2, mix, most, scale, sub, turn};
use forms::person::pose::FootAt;
use forms::person::skeleton::{Sided, bone, sided};

/// A run's one strike is at least this hard: softer, it would be a walk's sole.
pub(super) const STRIKE: f64 = 0.45;
/// For this long after he goes over to another way of moving, a foot holds until the other is down, s.
const CARRIES: f64 = 0.2;

impl Frame<'_> {
    /// Whether he goes as recorded now.
    fn records(&self) -> bool {
        let (m, w) = (&self.m, self.w);
        let Some(motion) = self.who.motion else { return false };
        let goes = hypot2(m.go[0], m.go[1]);
        self.dt > 0.0 && m.grounded && m.wind == 0.0 && !m.crouched && w.follows[super::follows::LOW].v < 0.2 && w.recorded.as_ref().map_or(goes > 0.3 && self.speed > 0.02, |r| !settles(r, m, motion))
    }
    /// A foot as the recording's pose has it, and what it is heard to do.
    fn foot_played(&mut self, side: usize, pose: &forms::person::pose::Posed, footing: &crate::person::footing::Footing, (runs, back): (bool, bool), force: f64) -> Foot {
        let (w, size) = (self.w, self.size);
        let f = &w.feet[side];
        let (foot, ball) = (sided(Sided::Foot, side), sided(Sided::Toes, side));
        let (ankle, toes, ahead) = (scale(pose.at[foot], 1.0 / size), scale(pose.at[ball], 1.0 / size), turn(pose.turns[foot], [0.0, 0.0, 1.0]));
        let heading = atan2(ahead[0], ahead[2]);
        let (planted, part) = (footing.down, footing.part);
        let on = if planted && f.planted && w.recorded.is_some() { f.on } else { Spot { x: toes[0] - sin(heading) * BODY.ball, y: self.g.at(toes[0], toes[2]), z: toes[2] - cos(heading) * BODY.ball, grade: f.on.grade } };
        let world = [on.x * size, on.y * size, on.z * size];
        // (Walking, the heel comes down before the sole: `u` says the sole has.)
        let flat = planted && (runs || back || (f.planted && (w.recorded.is_none() || part > 0 || f.u > 0.0)));
        if flat && f.planted && w.recorded.is_some() && f.u == 0.0 && !runs && !back {
            self.did.push(Did::of(Cue::Step, world, force, side).part(Part::Ball));
        }
        if planted && !f.planted {
            self.did.push(Did::of(Cue::Step, world, force, side).part(if flat { Part::Ball } else { Part::Heel }));
            if runs || side == 0 {
                self.did.push(Did::of(Cue::Gear, w.pose.at[bone::UPPER_CHEST], force, side));
            }
        } else if !planted && f.planted {
            self.did.extend([Did::of(Cue::Push, world, force, side).part(Part::Ball), Did::of(Cue::Cloth, w.pose.at[0], force, side)]);
        }
        Foot { at: FootAt { x: ankle[0], y: ankle[1], z: ankle[2], heading, slope: asin(clamp(ahead[1], -1.0, 1.0)), bend: 0.0, ..f.at }, planted, on, aim: on, u: if flat { 1.0 } else { 0.0 }, from: None, ..*f }
    }
    /// Him as recorded, if he goes so now.
    pub(super) fn recorded(&mut self, last: Last) -> Option<Walker> {
        if !self.records() {
            return None;
        }
        let (w, m, g, dt, size, speed) = (self.w, self.m, self.g, self.dt, self.size, self.speed);
        let (model, motion) = (self.who.model, self.who.motion?);
        // (How much the ground rises the way he goes, over a step.)
        let (dx, dz) = if speed > 0.3 { ((m.vx / speed) * 0.4, (m.vz / speed) * 0.4) } else { (0.0, 0.0) };
        let climb = (g.at(m.x + dx, m.z + dz) - g.at(m.x - dx, m.z - dz)) / 0.8;
        let at_y = self.at.y;
        let (r, cut) = played(w.recorded.as_ref(), &m, motion, dt, &|heading| legs_of(&w.pose, w.goes.as_ref(), heading, at_y, size), [climb, self.tired], &self.who.jogs);
        let anew = cut || w.recorded.is_none();
        let body = recorded_body(&r, motion, model, &g, dt);
        let eases = if anew { Some(ease_from(&w.pose, w.goes.as_ref(), &body.pose, &body.goes, dt)) } else { eased_on(w.ease.as_ref(), dt) };
        let earth = self.earth;
        let feet = Feet {
            was: w.footings,
            shown: (&w.pose, w.goes.as_ref()),
            down: body.down,
            goes: body.goes.ankles,
            until: Some(body.until),
            cut: anew,
            top: &|x, z, _| earth(x, z),
            dt,
            carries: eases.is_some_and(|e| e.gone < CARRIES),
            boots: true,
            still: false,
            ups: Some(body.ups),
        };
        let (pose, footings) = footed(model, &body.pose, eases.as_ref(), &feet);
        let pose = w.reach.map_or(pose, |r| reached(model, &pose, &r));
        let runs = speed > 2.2;
        let force = most(if runs { STRIKE } else { 0.0 }, mix(0.1, 0.88, between(0.4, 6.0, speed)));
        // (Backwards, his soles come down whole.)
        let how = (runs, r.turned.back);
        let feet = [self.foot_played(0, &pose, &footings[0], how, force), self.foot_played(1, &pose, &footings[1], how, force)];
        let Spare { mut swings, mut skin, mut room } = std::mem::take(&mut self.spare);
        dressed(model, &pose, (&mut swings, &mut skin, &mut room), dt);
        let follows = std::array::from_fn(|f| eased(if f == super::follows::HIPS { hips_of(&r) } else if f == super::follows::SHOULDERS { r.heading + r.turned.by } else if f == super::follows::GOES { speed } else { 0.0 }));
        Some(Walker {
            room,
            recorded: Some(body.r),
            ease: eases,
            footings: footings.map(Some),
            goes: Some(going_from(&w.pose, &pose, dt)),
            hips_v: scale(sub(pose.at[0], w.pose.at[0]), 1.0 / dt),
            pose,
            feet,
            follows,
            swings,
            skin,
            time: self.time,
            tired: self.tired,
            breath: self.breath,
            moving: true,
            pace: speed,
            hurry: 0.0,
            grounded: true,
            rising: 0.0,
            fell: 0.0,
            dip: 0.0,
            dipping: 0.0,
            hard: 0.0,
            gesture: None,
            shift: 2.0,
            last,
            ax: 0.0,
            az: 0.0,
            phase: 0.0,
            beat: 0.0,
            at_rest: false,
            did: std::mem::take(&mut self.did),
            ..w.clone()
        })
    }
    /// He no longer goes as recorded: his steps go on from where his legs are.
    pub(super) fn left(&mut self) -> Walker {
        let (w, m, g, speed) = (self.w, self.m, self.g, self.speed);
        // (A foot on its way goes on; one left far behind as he was stopped short is drawn under him.)
        let stopped = speed < 0.3;
        let mut feet = [0, 1].map(|i| {
            let f = &w.feet[i];
            let here = come_down(f, &g, &m);
            let far = hypot2(here.at.x - m.x, here.at.z - m.z);
            if far < (if stopped { 0.38 } else { 0.36 }) && (f.planted || !stopped) {
                return if f.planted { here } else { lifted(&here, false) };
            }
            let under = foot_at_home(&m, &g, i, &even_at(0.105));
            if !f.planted && m.grounded {
                self.did.push(Did::of(Cue::Step, [under.on.x * self.size, under.on.y * self.size, under.on.z * self.size], 0.3, i).part(Part::Ball));
            }
            under
        });
        // (The foot that carries him as far along, else the one about to come down.)
        let mut phase = w.phase;
        if speed > 1.0 {
            let gait = gait_of(speed);
            let ahead = [0, 1].map(|i| ((feet[i].at.x - m.x) * m.vx + (feet[i].at.z - m.z) * m.vz) / speed);
            for i in 0..2 {
                // (Left behind: on its way already.)
                if feet[i].planted && ahead[i] < gait.front - gait.stride * gait.duty - 0.05 {
                    feet[i] = lifted(&feet[i], false);
                }
                if !feet[i].planted {
                    feet[i].u = 0.9 * between(-0.45, 0.45, ahead[i]);
                }
            }
            let carries = feet.iter().position(|f| f.planted);
            let side = carries.unwrap_or(usize::from(feet[0].u < feet[1].u));
            let t = if carries.is_some() { gait.duty * clamp((gait.front - ahead[side]) / (gait.stride * gait.duty), 0.0, 0.95) } else { gait.duty + feet[side].u * (1.0 - gait.duty) };
            phase = (t - side as f64 * 0.5 + 1.0) % 1.0;
        }
        Walker { recorded: None, moving: speed > 1.0, phase, beat: phase, feet, last: Last { carried: m.y, ..w.last }, ..w.clone() }
    }
}
