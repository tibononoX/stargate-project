//! How he holds himself (today's `walked`, from his hold to his pose).
use super::steps::{Airs, Frame, Stride};
use super::{Last, Walker, follows as fl};
use crate::person::feet::{BODY, LEG, REACHES, too_high, ways};
use crate::person::gestures::{GESTURES, gestured, into_gesture};
use crate::person::holds::{air_hold, crouched_hold, easy_hold, going_hold};
use crate::person::feet::Gait;
use base::sums::sin;
use forms::person::math::{between, clamp, ease, least, mix, most, turn_to};
use forms::person::pose::{Arm, Bend, Hold, Spot, mix_arm, mix_hold, posed};

fn plus(b: Bend, forward: f64, left: f64, roll: f64) -> Bend {
    [b[0] + forward, b[1] + left, b[2] + roll]
}
/// Nothing told of the wind: none at him, none across.
const AGAINST: f64 = 0.0;
const ACROSS: f64 = 0.0;

impl Frame<'_> {
    /// Standing, going, crouched, in the air; a landing, his leans, his breath over it.
    fn held(&mut self) -> (Hold, f64) {
        let (w, m, time, tired, filled) = (self.w, self.m, self.time, self.tired, self.filled);
        let manner = w.manner;
        let Stride { pace, gait, beat, hips_face, shoulders, .. } = self.s;
        let Airs { air, rising, fell, apart, lead, low, wound, hard, forward, aside, dip, .. } = self.a;
        let going = between(0.05, 0.8, self.follow(fl::GOES, pace, 16.0));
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
        // (A landing bends his back as his legs take it, not all at once.)
        let jarred = hard * (1.0 - ease(air));
        let bowed = dip * (1.0 - ease(air));
        let settle = 1.0 - 0.55 * low;
        // His shoulders lead his hips round a turn, his head both.
        let lag = clamp(turn_to(hips_face, shoulders), -0.9, 0.9);
        let looks = clamp(turn_to(shoulders, m.facing), -0.6, 0.6);
        let weary = 0.05 * tired * (1.0 - going);
        let hold = Hold {
            up: hold.up + dip * settle - 0.02 * tired * (1.0 - going) - 0.16 * wound,
            hips: plus(hold.hips, forward * 0.35 - bowed * 0.75 + 0.1 * jarred + 0.16 * wound, 0.0, aside * 0.6 - ACROSS * 0.0022),
            spine: plus(hold.spine, forward * 0.25 - bowed * 0.55 + 0.12 * jarred + 0.1 * wound + 0.0035 * clamp(AGAINST, -12.0, 26.0) + weary, lag * 0.3, 0.0),
            chest: plus(hold.chest, forward * 0.22 - bowed * 0.4 + 0.12 * jarred + 0.08 * wound + 0.0035 * clamp(AGAINST, -12.0, 26.0) + weary, lag * 0.4, aside * 0.25 - ACROSS * 0.0018),
            upper: plus(hold.upper, forward * 0.18 - dip * 0.2 - 0.045 * filled * tired, lag * 0.3, aside * 0.15),
            neck: plus(hold.neck, -forward * 0.4 + bowed * 0.6 - 0.16 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4),
            head: plus(hold.head, -forward * 0.4 + bowed * 0.7 - 0.12 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4 + ACROSS * 0.002),
            arms: hold.arms.map(|a| Arm { flex: a.flex - dip * 1.1 + 0.5 * jarred - 0.5 * wound * (1.0 - 0.75 * going), out: a.out - dip * 0.9 + most(0.0, -forward) * 1.4, elbow: a.elbow - dip * 1.6, up: a.up + 0.045 * filled * (0.3 + tired), ..a }),
            breath: mix(0.0042, 0.014, tired) * filled,
            ..hold
        };
        (hold, going)
    }
    /// Where he looks, standing: now and then about him.
    fn gazes(&mut self, hold: Hold, going: f64) -> Hold {
        let (mut yaw, mut pitch) = (0.0, 0.0);
        if self.st.standing {
            let t = self.time * 0.23 + f64::from(self.w.random % 997) * 0.01;
            yaw = 0.5 * sin(t) * ease((sin(t * 2.7) + 0.35) * 1.2);
            pitch = 0.06 * sin(t * 1.7);
        }
        let heed = (1.0 - going * 0.45) * (1.0 - self.a.air * 0.7) * (1.0 - between(4.0, 6.0, self.s.pace) * 0.8) * (1.0 - self.follows[fl::SHIELD].v);
        let gaze = [self.follow(fl::LEFT, yaw * heed, 7.0), self.follow(fl::UP, pitch * heed, 7.0)];
        Hold { upper: plus(hold.upper, 0.0, gaze[0] * 0.16, 0.0), neck: plus(hold.neck, -gaze[1] * 0.4, gaze[0] * 0.34, 0.0), head: plus(hold.head, -gaze[1] * 0.6, gaze[0] * 0.5, -gaze[0] * 0.06), ..hold }
    }
    /// No higher than his legs reach: a foot on the ground stays on it.
    fn sinks(&mut self, hold: Hold, going: f64) -> Hold {
        let (m, manner) = (self.m, self.w.manner);
        let mut need: f64 = 0.0;
        if m.grounded {
            let way = ways(self.s.hips_face);
            for (i, f) in self.s.feet.iter().enumerate() {
                let s = if i == 1 { -1.0 } else { 1.0 };
                // (The hip of the side that tips down is lower.)
                let hip = [m.x + way.lx * (s * BODY.hip + hold.aside) + way.fx * hold.ahead, self.a.level + hold.up + sin(hold.hips[2]) * s * BODY.hip, m.z + way.lz * (s * BODY.hip + hold.aside) + way.fz * hold.ahead];
                // (One about to come down takes him down with it.)
                need = most(need, too_high(hip, [f.at.x, f.at.y, f.at.z], mix(LEG - BODY.ankle - manner.bent, REACHES, going)) * if f.planted { 1.0 } else { ease((f.u - 0.45) / 0.5) });
            }
        }
        let rate = if need > self.follows[fl::SINK].v { 34.0 } else if m.grounded { 10.0 } else { 16.0 };
        let sink = self.follow(fl::SINK, least(0.5, need), rate);
        Hold { up: hold.up - sink, ..hold }
    }
    /// His pose from all that, and him a moment later.
    pub(super) fn finished(mut self, last: Last, left: bool) -> Walker {
        let (w, m, size, model) = (self.w, self.m, self.size, self.who.model);
        let (hold, going) = self.held();
        let hold = self.gazes(hold, going);
        let mut hold = self.sinks(hold, going);
        let Stride { phase, beat, moving, pace, hurry, feet, ax, az, hips_face, .. } = self.s;
        let Airs { air: _, rising, fell, apart, lead, dipping, hard, carried, dip, level, .. } = self.a;
        let spot = Spot { x: self.at.x, y: level * size, z: self.at.z, facing: hips_face };
        let legs = [feet[0].at, feet[1].at];
        let gesture = self.st.gesture;
        if let Some((name, t)) = gesture {
            let of = &GESTURES[name];
            hold = gestured(&hold, &|h| posed(model, spot, h, &legs, None, None), of, into_gesture(of, most(0.0, t)) * (1.0 - going), most(0.0, t), size);
        }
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
