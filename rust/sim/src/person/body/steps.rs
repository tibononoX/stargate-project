//! His steps (today's `walked`, from his breath to each foot's place).
mod air;
mod ground;

use super::{Cue, Did, Follows, Last, Walker, Who, follows as fl, land};
use crate::foot::{Ground, MOVES, Mover};
use crate::person::feet::{Foot, Gait, Him, Land, Stance, come_down, gait_of, lifted};
use crate::person::over::springs::{Room, Swings};
use base::sums::{cos, exp, sin};
use forms::person::math::{RAD, V3, between, chase, clamp, ease, hypot2, least, mix, most, toward, turn_to};
use forms::person::skeleton::bone;

/// Landing this hard, m/s, his hands and back take some of it; this hard, all they can.
const HARD: f64 = 4.4;
const HARDEST: f64 = 8.0;
/// Past this his hips turned from it, a foot on the ground has to leave; further from under him than this, m, too.
const TWISTED: f64 = 62.0 * RAD;
const TRAILS: f64 = 0.78;
/// His shortest stride (two steps), s; his speed changes no faster than this of his own, m/s²; landing on his way this fast, m/s, he runs on.
pub(super) const QUICKEST: f64 = 0.38;
const STOPPED: f64 = 45.0;
const RUNS_ON: f64 = 1.3;
/// His sole is down under this slope, radians.
const FLAT: f64 = 2.0 * RAD;

/// A moment of him being worked out: what the rules say, what he was, and what is known so far.
pub(in crate::person) struct Frame<'a> {
    pub w: &'a Walker,
    pub who: &'a Who<'a>,
    pub at: &'a Mover,
    pub earth: &'a dyn Fn(f64, f64) -> f64,
    /// What he bumps into: his hands are kept clear of it.
    pub blocks: &'a [crate::foot::Solid],
    pub m: Him,
    pub g: Land<'a>,
    pub dt: f64,
    pub size: f64,
    pub follows: Follows,
    pub did: Vec<Did>,
    pub time: f64,
    pub speed: f64,
    pub tired: f64,
    pub breath: f64,
    pub filled: f64,
    /// Whether he goes (1) or stands (0), as his hold has it.
    pub going: f64,
    pub head: V3,
    pub s: Stride,
    pub a: Airs,
    pub st: Stands,
    pub spare: Spare,
}
/// What a beat of him refills rather than makes anew, taken out of the last one: so that what else of him is copied asks for no memory.
#[derive(Default)]
pub(in crate::person) struct Spare {
    pub swings: Swings,
    pub skin: Vec<f32>,
    pub room: Room,
}
impl Spare {
    /// Taken out of him, with his cues' list emptied.
    fn taken(w: &mut Walker) -> (Spare, Vec<Did>) {
        let mut did = std::mem::take(&mut w.did);
        did.clear();
        (Spare { swings: std::mem::take(&mut w.swings), skin: std::mem::take(&mut w.skin), room: std::mem::take(&mut w.room) }, did)
    }
}
/// His stride: his speed's change, the speed his steps are made for, the way he goes, his gait, the ways his hips and shoulders face, where in
/// his stride his feet and his arms are, his feet, whether he has just landed, how much he hurries.
#[derive(Clone, Copy)]
pub(in crate::person) struct Stride {
    pub ax: f64,
    pub az: f64,
    pub pace: f64,
    pub travel: [f64; 2],
    pub gait: Gait,
    pub moving: bool,
    pub hips_face: f64,
    pub shoulders: f64,
    pub phase: f64,
    pub beat: f64,
    pub feet: [Foot; 2],
    pub landing: bool,
    pub hurry: f64,
    pub quick: f64,
}
/// Off the ground and back, leaning, carried.
#[derive(Clone, Copy, Default)]
pub(in crate::person) struct Airs {
    pub air: f64,
    pub rising: f64,
    pub fell: f64,
    pub apart: f64,
    pub lead: usize,
    pub low: f64,
    pub wound: f64,
    pub dipping: f64,
    pub hard: f64,
    pub push: f64,
    pub forward: f64,
    pub aside: f64,
    pub carried: f64,
    pub dip: f64,
    pub level: f64,
}
/// Standing: his weight, his hands' business.
#[derive(Clone, Copy)]
pub(in crate::person) struct Stands {
    pub standing: bool,
    pub random: u32,
    pub onto: f64,
    pub shift: f64,
    pub gesture: Option<(usize, f64)>,
    pub on: f64,
    pub stance: Stance,
}

impl<'a> Frame<'a> {
    pub(in crate::person) fn follow(&mut self, what: usize, to: f64, rate: f64) -> f64 {
        self.follows[what] = chase(self.follows[what], to, rate, self.dt);
        self.follows[what].v
    }
    fn world(&self, on: &crate::person::feet::Spot) -> V3 {
        [on.x * self.size, on.y * self.size, on.z * self.size]
    }
    /// Tired by running, rested by standing; his breath goes with it.
    fn breathes(&mut self) {
        let (w, dt) = (self.w, self.dt);
        if w.time == 0.0 && dt > 0.0 {
            // (As he comes: what hears him gets this ground's sounds ready for his first step.)
            self.did.push(Did::of(Cue::Cloth, w.pose.at[0], 0.15, 0));
        }
        let effort = between(4.0, 6.0, self.speed) * 0.1 + between(2.4, 3.6, self.speed) * 0.025;
        let tired = clamp(w.tired + (if effort > 0.01 { effort * (1.0 - w.tired) } else { -0.055 }) * dt, 0.0, 1.0);
        let breath = (w.breath + dt / mix(4.2, 1.45, tired)) % 1.0;
        // (In for two fifths of it, out for the rest.)
        self.filled = if breath < 0.4 { ease(breath / 0.4) } else { 1.0 - ease((breath - 0.4) / 0.5) };
        if w.breath < 0.4 && breath >= 0.4 {
            self.did.push(Did::of(Cue::Exhale, self.head, 0.15 + 0.85 * tired, 0).long(mix(2.0, 0.7, tired)));
        }
        if breath < w.breath {
            self.did.push(Did::of(Cue::Inhale, self.head, 0.1 + 0.8 * tired, 0).long(mix(1.6, 0.55, tired)));
        }
        (self.tired, self.breath) = (tired, breath);
    }
    /// How badly a foot on the ground needs to leave it: his hips turned away from it, or too far from it.
    pub(super) fn needs(&self, f: &Foot) -> f64 {
        if !f.planted {
            return 0.0;
        }
        most((turn_to(f.at.heading, self.s.hips_face).abs() - 0.6 * TWISTED) / (0.4 * TWISTED), (hypot2(f.on.x - self.m.x, f.on.z - self.m.z) - 0.88 * TRAILS) / (0.12 * TRAILS))
    }
    /// His speed's change, his gait, the ways he faces.
    fn gathers(&mut self) {
        let (w, m, dt, speed) = (self.w, self.m, self.dt, self.speed);
        let gain = if dt > 0.0 && m.grounded && w.grounded { [(m.vx - w.last.vx) / dt, (m.vz - w.last.vz) / dt] } else { [0.0, 0.0] };
        let most_ = hypot2(gain[0], gain[1]);
        if most_ > STOPPED {
            // A wall stopped him at once: he goes on into it a little.
            self.follows[fl::SLIP[0]].d -= gain[0] * dt * self.size;
            self.follows[fl::SLIP[2]].d -= gain[1] * dt * self.size;
        }
        let sane = if most_ > STOPPED { 12.0 / most_ } else { 1.0 };
        let ax = w.ax + (gain[0] * sane - w.ax) * toward(40.0, dt);
        let az = w.az + (gain[1] * sane - w.az) * toward(40.0, dt);
        // (Getting going, he steps for the speed he is about to have.)
        let gains = if speed > 0.01 { most(0.0, (ax * m.vx + az * m.vz) / speed) } else { 0.0 };
        let pace = if m.grounded { w.pace + (speed + least(gains, 11.0) * 0.2 - w.pace) * toward(13.0, dt) } else { w.pace };
        let travel = if speed > 0.2 { [m.vx / speed, m.vz / speed] } else { [sin(m.facing), cos(m.facing)] };
        self.follow(fl::STEEP, 0.0, 12.0);
        let moving = m.grounded && speed > (if w.moving { 0.07 } else { 0.12 });
        let hips = self.follows[fl::HIPS].v;
        let hips_face = self.follow(fl::HIPS, hips + turn_to(hips, m.facing), if m.grounded { 17.0 } else { 11.0 });
        let sh = self.follows[fl::SHOULDERS].v;
        let shoulders = self.follow(fl::SHOULDERS, sh + turn_to(sh, m.facing), 30.0);
        self.s = Stride { ax, az, pace, travel, gait: gait_of(pace), moving, hips_face, shoulders, phase: w.phase, beat: w.beat, feet: w.feet, landing: m.grounded && !w.grounded, hurry: 0.0, quick: 1.0 };
    }
    /// Come down, set off; where in his stride he is.
    fn strides(&mut self) {
        let (w, m, dt, speed) = (self.w, self.m, self.dt, self.speed);
        let Stride { ax, az, travel, gait, moving, landing, .. } = self.s;
        // Come down: standing, both feet where they are; on his way, the foot ahead, and he runs on.
        if landing {
            self.s.feet = self.s.feet.map(|f| come_down(&f, &self.g, &m));
            if speed > RUNS_ON {
                let ahead = self.s.feet.map(|f| f.on.x * travel[0] + f.on.z * travel[1]);
                let first = usize::from(ahead[0] < ahead[1]);
                self.s.phase = (if first == 1 { 0.5 } else { 0.0 }) + 0.02;
                self.s.feet[1 - first] = lifted(&self.s.feet[1 - first], false);
            }
            let at = [self.at.x, self.at.y, self.at.z];
            self.did.push(Did::of(Cue::Land, at, clamp(m.landed / HARDEST, 0.15, 1.0), 0));
            if m.landed > HARD {
                self.did.push(Did::of(Cue::Effort, self.head, clamp(m.landed / HARDEST, 0.3, 1.0), 0));
            }
        }
        let feet = self.s.feet;
        if moving && !w.moving && !landing {
            // Off with the foot already on its way, else with the one further behind, the other taking his weight.
            let going = if feet[0].planted && feet[1].planted { None } else { Some(usize::from(feet[0].planted || (!feet[1].planted && feet[1].u > feet[0].u))) };
            let ahead = feet.map(|f| f.at.x * travel[0] + f.at.z * travel[1]);
            let first = going.unwrap_or(usize::from(ahead[0] > ahead[1]));
            self.s.phase = (gait.duty + 0.001 + if first == 1 { 0.5 } else { 0.0 }) % 1.0;
        }
        let strained = if m.crouched || self.follows[fl::LOW].v > 0.2 { 0.0 } else { (self.follows[fl::SINK].v - 0.05) / 0.08 };
        // He hurries his steps to turn, to brake, or to keep his feet under him.
        let brakes = if speed > 0.3 { between(5.0, 12.0, -(ax * m.vx + az * m.vz) / speed) } else { 0.0 };
        let hurry = if moving { w.hurry + (clamp(most(most(most(self.needs(&feet[0]), self.needs(&feet[1])), strained), brakes * 0.75), 0.0, 1.0) - w.hurry) * toward(28.0, dt) } else { 0.0 };
        let quick = most(1.0, least(1.0 + 1.7 * hurry, gait.period / QUICKEST));
        let gone = if moving && (w.moving || landing) { (dt / gait.period) * quick } else { 0.0 };
        let mut phase = (self.s.phase + gone) % 1.0;
        if moving {
            for side in 0..2 {
                let t = (phase + side as f64 * 0.5) % 1.0;
                // (One foot at least on the ground, but at a run.)
                if self.needs(&feet[side]) >= 1.0 && t < gait.duty && (gait.run > 0.5 || (feet[1 - side].planted && t > 0.02)) {
                    phase = (gait.duty + 1e-6 + side as f64 * 0.5) % 1.0;
                }
            }
        }
        // (No faster than arms swing: they don't hurry with his feet.)
        let mut beat = (self.s.beat + gone / quick + 1.0) % 1.0;
        beat = (beat + clamp((((phase - beat + 1.5) % 1.0) - 0.5) * toward(11.0, dt), (-0.5 * dt) / gait.period, (0.8 * dt) / gait.period) + 1.0) % 1.0;
        // (From standing: turning back, he stops for a beat, his arms don't.)
        if !w.moving && !landing && moving && w.follows[fl::GOES].v < 0.12 {
            beat = phase;
        }
        self.s = Stride { phase, beat, hurry, quick, ..self.s };
    }
    /// Off the ground and back on it; leaning; up and down with what carries him.
    fn airs(&mut self) {
        let (w, m, dt, speed) = (self.w, self.m, self.dt, self.speed);
        let Stride { ax, az, travel, landing, hips_face, .. } = self.s;
        let at = [self.at.x, self.at.y, self.at.z];
        let leaving = !m.grounded && w.grounded;
        if leaving && m.vy > 0.5 {
            self.did.extend([Did::of(Cue::Jump, at, 0.5, 0), Did::of(Cue::Gear, w.pose.at[bone::UPPER_CHEST], 0.4, 0)]);
        }
        let air = self.follow(fl::AIR, if m.grounded { 0.0 } else { 1.0 }, if m.grounded { 22.0 } else { 24.0 });
        let rising = if m.grounded { w.rising * exp(-7.0 * dt) } else { w.rising + (clamp(m.vy / MOVES.jump, -1.0, 1.0) - w.rising) * toward(if w.grounded { 60.0 } else { 14.0 }, dt) };
        let fell = if m.grounded || m.vy >= 0.0 || m.vy.is_nan() { 0.0 } else { w.fell + dt };
        // (Off the ground, the foot ahead stays ahead.)
        let apart = if !m.grounded && leaving { between(1.2, MOVES.run * 0.9, hypot2(m.vx, m.vz)) } else { w.apart };
        let along = |f: &Foot| f.at.x * travel[0] + f.at.z * travel[1];
        let lead = if leaving { usize::from(along(&w.feet[0]) < along(&w.feet[1])) } else { w.lead };
        let low = self.follow(fl::LOW, if m.crouched { 1.0 } else { 0.0 }, 15.0);
        let wound = self.follow(fl::WOUND, if m.wind > 0.0 { 1.0 } else { 0.0 }, if m.wind > 0.0 { 45.0 } else if m.grounded { 16.0 } else { 34.0 });
        // A spring, stopped as fast as it can without swinging.
        let dipping = (if landing { -m.landed * 0.97 } else { w.dipping }) + (-90.0 * w.dip - 18.5 * w.dipping) * dt;
        let hard = if landing { between(HARD, HARDEST, m.landed) } else { most(0.0, w.hard - dt * 1.5) };
        let ahead = m.vx * sin(m.facing) + m.vz * cos(m.facing);
        let push = if m.grounded { ax * sin(hips_face) + az * cos(hips_face) } else { 0.0 };
        let veer = if dt > 0.0 { (turn_to(w.last.facing, m.facing) / dt) * speed * clamp(if speed > 0.0 { ahead / speed } else { 0.0 }, 0.0, 1.0) } else { 0.0 };
        let forward = self.follow(fl::FORWARD, clamp(push * 0.014, -0.17, 0.19), 13.0);
        let aside = self.follow(fl::ASIDE, clamp(-veer * 0.0085, -0.2, 0.2), 11.0);
        // Up and down with what carries him; what changes at once (the top of a jump), he takes a moment over.
        let carried = m.y;
        let went = carried - w.last.carried;
        // (He comes down in the middle of a beat: his knees give for what is left of it.)
        let dip = clamp(w.dip + if landing { least(0.0, dipping * dt - least(0.0, went)) } else { dipping * dt }, -0.42, 0.012);
        let steady = if m.grounded && w.grounded { clamp(went, -(0.3 * speed * dt + 0.002), 0.3 * speed * dt + 0.002) } else if m.grounded { clamp(went, -m.landed * dt, 0.0) } else { m.vy * dt };
        let lift = self.follows[fl::LIFT];
        self.follows[fl::LIFT] = forms::person::math::Eased { v: clamp(lift.v - if dt > 0.0 { went - steady } else { 0.0 }, -0.5, 0.5), d: lift.d - if leaving && m.vy > 0.0 { 0.7 * m.vy } else { 0.0 } };
        let level = carried + self.follow(fl::LIFT, 0.0, 15.0);
        self.a = Airs { air, rising, fell, apart, lead, low, wound, dipping, hard, push, forward, aside, carried, dip, level };
    }
}

/// Him `dt` s of the moves that brought him to `at` later (today's `walked`); what he was is refilled, so that a beat asks for no memory.
pub fn walked(mut w: Walker, at: &Mover, ground: &Ground, dt: f64, who: &Who) -> Walker {
    let (spare, did) = Spare::taken(&mut w);
    let w = &w;
    let size = who.model.size;
    let m = Him::of(at, size);
    let blank = Stride { ax: 0.0, az: 0.0, pace: 0.0, travel: [0.0; 2], gait: gait_of(0.0), moving: false, hips_face: 0.0, shoulders: 0.0, phase: 0.0, beat: 0.0, feet: w.feet, landing: false, hurry: 0.0, quick: 1.0 };
    let st = Stands { standing: false, random: w.random, onto: w.onto, shift: w.shift, gesture: w.gesture, on: 0.0, stance: [[0.0; 3]; 2] };
    let mut f = Frame { w, who, at, earth: ground.earth, blocks: ground.blocks, m, g: land(ground, size), dt, size, follows: w.follows, did, time: w.time + dt, speed: if m.grounded { hypot2(m.vx, m.vz) } else { 0.0 }, tired: 0.0, breath: 0.0, filled: 0.0, going: 0.0, head: w.pose.at[bone::HEAD], s: blank, a: Airs::default(), st, spare };
    f.breathes();
    let last = Last { x: m.x, y: m.y, z: m.z, vx: m.vx, vz: m.vz, carried: m.y, facing: m.facing };
    if let Some(done) = f.recorded(last) {
        return done;
    }
    let left = w.recorded.is_some();
    let gone;
    if left {
        gone = f.left();
        f = Frame { w: &gone, ..f };
    }
    f.gathers();
    f.strides();
    f.airs();
    f.stands();
    if m.grounded { f.feet_on_ground() } else { f.feet_in_air() }
    f.heard();
    f.finished(last, left)
}
