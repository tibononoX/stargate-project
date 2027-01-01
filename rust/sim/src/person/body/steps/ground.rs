//! Standing, and each foot's step on the ground (today's `walked`: `standing`, `step`).
use super::{Frame, Stands};
use crate::person::body::follows as fl;
use crate::person::feet::{Foot, Manner, Spot, even_at, heel_for, home, lifted, put_down, stance_slope, stays, swings, ways};
use crate::person::feet::swing::Round;
use crate::person::over::gestures::{GESTURES, IDLE, into_gesture};
use crate::person::holds::Figure;
use base::sums::{cos, sin};
use forms::person::math::{RAD, clamp, hypot2, least, mix, most, sign, toward, turn_to};
use forms::person::skeleton::{Sided, sided};

/// Standing, a foot steps to where it belongs when this far from it (m, radians), in this long (s).
const STRAY: f64 = 0.06;
const STRAY_TURN: f64 = 26.0 * RAD;
const STEP_TIME: f64 = 0.26;
/// A foot on the ground turns on its ball once his hips are turned this far from it, this fast, radians a second.
const PIVOTS: f64 = 20.0 * RAD;
const PIVOT: f64 = 6.5;

/// The next of a walker's own numbers, 0 to 1.
fn next(seed: u32) -> (u32, f64) {
    let s = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (s, f64::from(s) / 4_294_967_296.0)
}
/// Standing on one leg more than the other: the free foot a little ahead and turned out.
fn stance_on(onto: f64) -> crate::person::feet::Stance {
    if onto > 0.0 { [[0.088, -0.02, 8.0 * RAD], [-0.135, 0.045, -20.0 * RAD]] } else { [[0.135, 0.045, 20.0 * RAD], [-0.088, -0.02, -8.0 * RAD]] }
}

impl Frame<'_> {
    /// Standing: his weight from one leg to the other, his hands finding something to do.
    pub(in crate::person::body) fn stands(&mut self) {
        let (w, m, dt) = (self.w, self.m, self.dt);
        let (manner, own_eyes) = (w.manner, self.who.own_eyes);
        let standing = m.grounded && !self.s.moving && !m.crouched;
        let Stands { mut random, mut onto, mut shift, mut gesture, .. } = self.st;
        let mut roll = || {
            let (s, v) = next(random);
            random = s;
            v
        };
        if standing {
            shift -= dt;
            if shift <= 0.0 {
                onto = if onto > 0.0 { -1.0 } else { 1.0 };
                shift = 7.0 + roll() * 9.0;
                if gesture.is_none() && roll() < 0.62 {
                    let name = IDLE[(roll() * IDLE.len() as f64).floor() as usize];
                    // (No hand at his cap or his neck through his own eyes: it was across the view, 2026-12-29.)
                    // (`then_some`, not `then`: the chance is drawn either way.)
                    gesture = (!(own_eyes && GESTURES[name].at_face())).then_some((name, -0.4 - roll() * 1.5));
                }
            }
        } else {
            shift = most(shift, 0.9);
        }
        if let Some((name, t0)) = gesture {
            let of = &GESTURES[name];
            let t = t0 + dt;
            // (Called away, or seen through his eyes from now on: his hands come back as fast as they went.)
            let stays = standing && !(own_eyes && of.at_face());
            gesture = if t >= of.long { None } else { Some((name, if !stays && t < of.long - of.into * 0.8 { of.long - of.into * 0.8 * into_gesture(of, most(0.0, t)) } else { t })) };
        }
        let on = self.follow(fl::ON, if standing { onto } else { 0.0 }, if standing { 4.5 } else { 12.0 });
        let stance = if standing && manner.motion != Figure::Man { stance_on(onto) } else { even_at(manner.apart) };
        // (The weather's hold on him, and the cold's: never, as Play in 3D asks for him.)
        self.follow(fl::SHIELD, 0.0, 8.0);
        self.follow(fl::CHILL, 0.0, 4.5);
        self.st = Stands { standing, random, onto, shift, gesture, on, stance };
    }
    /// Standing: a foot stays, or steps to where it belongs.
    fn stands_step(&self, mut f: Foot, side: usize, turned: f64, pivot: f64, round: &Round) -> Foot {
        let other = &self.s.feet[1 - side];
        let (h, heading) = home(&self.m, &self.g, side, &self.st.stance);
        // (A stride he no longer makes: a small step, from where the foot is.)
        if !f.planted && f.from.is_some_and(|l| !l.small) {
            f = lifted(&f, true);
        }
        if f.planted {
            let stray = hypot2(f.on.x - h.x, f.on.z - h.z) > STRAY || turn_to(f.at.heading, heading).abs() > STRAY_TURN;
            if !stray || !(other.planted || other.u > 0.7) {
                return stays(&f, 0.0, self.dt, turned, pivot);
            }
            f = lifted(&f, true);
        }
        swings(&f, self.dt / STEP_TIME, &h, heading, None, round)
    }
    /// A foot's step: on the ground it stays there, in the air it goes to where it will be needed.
    fn step(&self, side: usize) -> Foot {
        let (w, m, dt, speed, size) = (self.w, self.m, self.dt, self.speed, self.size);
        let super::Stride { ax, az, pace, gait, moving, hips_face, phase, quick, feet, .. } = self.s;
        let (mut f, other) = (feet[side], &feet[1 - side]);
        let s = if side == 1 { -1.0 } else { 1.0 };
        let hip = w.pose.at[sided(Sided::UpperLeg, side)];
        let twist = turn_to(f.at.heading, hips_face + s * 6.0 * RAD);
        let pivot = if twist.abs() > PIVOTS { PIVOT * dt } else { 0.0 };
        let turned = f.at.heading + sign(twist) * most(0.0, twist.abs() - PIVOTS);
        let mut round = Round { other: if other.planted { Some(other) } else { None }, aside: [cos(hips_face) * s, -sin(hips_face) * s], g: &self.g, dt, roof: f64::INFINITY };
        if !moving {
            return self.stands_step(f, side, turned, pivot, &round);
        }
        let way = ways(m.facing);
        let t = (phase + side as f64 * 0.5) % 1.0;
        let heading = m.facing + s * mix(6.0, 2.0, gait.run) * RAD;
        if f.planted {
            // (At a run the other foot is well on its way before this one leaves.)
            if t < gait.duty || (!other.planted && other.u < 0.6 && self.needs(&f) < 1.0) {
                // (Over its toes only as far as he goes the way it points.)
                let along = if speed > 0.0 { (m.vx * sin(f.at.heading) + m.vz * cos(f.at.heading)) / speed } else { 0.0 };
                let slope = stance_slope(&gait, least(1.0, t / gait.duty)) * clamp(along * 1.3, 0.0, 1.0) - if pivot != 0.0 { 9.0 * RAD } else { 0.0 };
                // (Its heel up early rather than pull him down: up a slope, round a turn.)
                let heel = if slope > 0.1 { 0.0 } else { heel_for(&f, [hip[0] / size + m.x - w.last.x, hip[1] / size, hip[2] / size + m.z - w.last.z]) };
                return stays(&f, least(slope, if heel == 0.0 { f64::INFINITY } else { heel }), dt, turned, pivot);
            }
            f = lifted(&f, false);
        } else if f.from.is_some_and(|l| l.small) {
            f = lifted(&f, false);
        }
        // Where his hips will be as it comes down, and how fast he goes then.
        let left = ((1.0 - f.u) * (1.0 - gait.duty) * gait.period) / quick;
        let slows = if speed > 0.0 { -(ax * m.vx + az * m.vz) / speed } else { 0.0 };
        let stops = if slows > 1.0 { speed / slows } else { f64::INFINITY };
        let then = least(left, stops);
        let share = if stops < left { 0.0 } else if slows > 1.0 { 1.0 - left / stops } else { 1.0 };
        let speeds = [m.vx * share + if slows > 1.0 { 0.0 } else { ax * 0.5 * left }, m.vz * share + if slows > 1.0 { 0.0 } else { az * 0.5 * left }];
        let reach = gait.front / most(0.4, pace);
        let line = s * mix(mix(0.105, 0.06, least(1.0, gait.full)), 0.035, gait.run);
        let to: Spot = put_down(&self.g, m.x + ((m.vx + m.vx * share) / 2.0) * then + speeds[0] * reach + way.lx * line, m.z + ((m.vz + m.vz * share) / 2.0) * then + speeds[1] * reach + way.lz * line);
        let from = f.from.map_or([f.at.x, f.at.z], |l| [l.x, l.z]);
        let (dx, dz) = (to.x - from[0], to.z - from[1]);
        let far = hypot2(dx, dz);
        let step = Manner { gait, ahead: if far > 0.05 { (dx * sin(heading) + dz * cos(heading)) / far } else { 1.0 }, long: clamp(far / most(0.3, gait.stride * 0.9), 0.1, 1.0) };
        // (A short one is over sooner.)
        let rate = (quick / gait.period / (1.0 - gait.duty)) * mix(1.7, 1.0, clamp(step.long * 1.4, 0.0, 1.0));
        f.rate = if f.u == 0.0 { rate } else { f.rate + (rate - f.rate) * toward(9.0, dt) };
        round.roof = hip[1] / size - 0.34;
        swings(&f, f.rate * dt, &to, heading, Some(&step), &round)
    }
    /// His feet on the ground: each steps; one that comes down begins its stride.
    pub(in crate::person::body) fn feet_on_ground(&mut self) {
        let m = self.m;
        // (Standing, the one further from him comes first.)
        let far = |f: &Foot| hypot2(f.on.x - m.x, f.on.z - m.z);
        let first = usize::from(!self.s.moving && far(&self.s.feet[1]) > far(&self.s.feet[0]));
        for side in [first, 1 - first] {
            let was = self.s.feet[side];
            let now = self.step(side);
            self.s.feet[side] = now;
            if self.s.moving && now.planted && !was.planted {
                self.s.phase = side as f64 * 0.5;
            }
        }
    }
}
