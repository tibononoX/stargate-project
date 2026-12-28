//! How he holds himself (today's `walked`, from his hold to his pose).
use super::steps::{Airs, Frame, Stride};
use super::{Last, Walker, follows as fl};
use crate::person::holds::{air_hold, crouched_hold, easy_hold, going_hold};
use crate::person::feet::Gait;
use crate::person::over::over;
use forms::person::math::{between, least};
use forms::person::pose::{Hold, Spot, mix_arm, mix_hold};

impl Frame<'_> {
    /// Standing, going, crouched, in the air.
    fn held(&mut self) -> Hold {
        let (w, m, time, tired) = (self.w, self.m, self.time, self.tired);
        let manner = w.manner;
        let Stride { pace, gait, beat, .. } = self.s;
        let Airs { air, rising, fell, apart, lead, low, .. } = self.a;
        let going = between(0.05, 0.8, self.follow(fl::GOES, pace, 16.0));
        self.going = going;
        let swinging = Gait { run: self.follow(fl::RUN, gait.run, 11.0), full: self.follow(fl::FULL, gait.full, 12.0), ..gait };
        let mut hold = mix_hold(&easy_hold(self.st.on, &manner), &going_hold(beat, &swinging, pace, &manner, tired), going);
        hold = mix_hold(&hold, &crouched_hold(beat, going, least(1.0, swinging.full)), low);
        // (Up from a crouch, he unfolds on the way.)
        let flying = air_hold(rising, apart, lead, fell, time);
        let grounded = hold;
        hold = mix_hold(&hold, &flying, air * (1.0 - 0.9 * low));
        // (His arms take longer than his legs.)
        let thrown = self.follow(fl::ARMS, if m.grounded { 0.0 } else { 1.0 }, 14.0) * (1.0 - 0.9 * low);
        hold.arms = [mix_arm(&grounded.arms[0], &flying.arms[0], thrown), mix_arm(&grounded.arms[1], &flying.arms[1], thrown)];
        hold
    }
    /// His pose from all that, and him a moment later.
    pub(super) fn finished(mut self, last: Last, left: bool) -> Walker {
        let (w, m, size, model) = (self.w, self.m, self.size, self.who.model);
        let hold = self.held();
        // (What lies over it: a landing, his leans, his breath, where he looks, his hands' business.)
        let hold = over(&mut self, hold);
        let Stride { phase, beat, moving, pace, hurry, feet, ax, az, hips_face, .. } = self.s;
        let Airs { air: _, rising, fell, apart, lead, dipping, hard, carried, dip, level, .. } = self.a;
        let spot = Spot { x: self.at.x, y: level * size, z: self.at.z, facing: hips_face };
        let gesture = self.st.gesture;
        let resting = self.follows.iter().enumerate().all(|(f, e)| e.d.abs() < if f == fl::ON { 0.02 } else if f == fl::LEFT || f == fl::UP { 0.03 } else { 2e-3 });
        let quiet = m.grounded && !moving && pace < 0.02 && dip.abs() < 5e-4 && hard == 0.0 && gesture.is_none() && self.tired < 0.25 && resting && feet.iter().all(|f| f.planted && f.at.slope.abs() < 0.01);
        let turned = (lead != w.lead || (apart - w.apart).abs() > 0.2) && w.follows[fl::AIR].v > 0.1;
        let next = Walker {
            phase,
            beat,
            moving,
            pace,
            hurry,
            feet,
            follows: self.follows,
            last: Last { carried, ..last },
            ax,
            az,
            rising,
            apart,
            lead,
            fell,
            grounded: m.grounded,
            dip,
            dipping,
            hard,
            time: self.time,
            onto: self.st.onto,
            shift: self.st.shift,
            gesture,
            tired: self.tired,
            breath: self.breath,
            random: self.st.random,
            did: std::mem::take(&mut self.did),
            swings: std::mem::take(&mut self.spare.swings),
            skin: std::mem::take(&mut self.spare.skin),
            room: std::mem::take(&mut self.spare.room),
            ..w.clone()
        };
        // (His hands clear of the rocks and walls he stands by.)
        let clear = super::finish::clear_of_walls(self.blocks, self.at);
        super::finish::finish(next, model, spot, hold, self.dt, (quiet, left || turned), self.earth, clear.as_ref().map(|c| c as forms::person::pose::Clear))
    }
}
