//! A character's feet on the ground (today's `lib/character/anim/footing.ts`; the owner's rule: a foot on the ground stays there, it is what moves
//! him). Whatever says where his feet should be (a recording, his gait), each is either down, and the part of its sole that touches the ground
//! does not move, rolling from its heel to its ball to its toes; or in the air, clear of the ground. One too far from where it should be steps
//! there. Pure; m in the world.
use super::feet::BODY;
use base::sums::{asin, atan2, exp};
use forms::person::math::{Quat, RAD, V3, about, add, add_k, blend, clamp, cross, dot, facing, hypot2, least, length, most, sub, times, turn, turn_x, turn_y, undo, unit};
use forms::person::model::Model;
use forms::person::skeleton::{Sided, sided};

/// Whether it is down; the part of the sole that touches (its heel, its ball, its toes' tip) and where; in the air, how far its ankle is from where
/// it should be, and how fast that changes; how far its toes are bent up and its heel is up for his leg to reach it, radians; how long it has been
/// in the air, or down, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    pub down: bool,
    pub part: usize,
    pub x: f64,
    pub z: f64,
    pub off: V3,
    pub d: V3,
    pub bend: f64,
    pub raised: f64,
    pub since: f64,
}
/// Where a foot should be: its ankle, how it and its toes are turned, how fast its ankle goes; whether it is down, and how long until it is, s
/// (none: it is clear of the ground by itself); `bends`: its toes bend with the ground, not as said; `slack`: how much further its heel can come
/// up, radians (none: as far as it goes); `up`: the way up from the ground there; `strict`: he stands, one that came down further off than this,
/// m, steps there now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootTo {
    pub ankle: V3,
    pub foot: Quat,
    pub toes: Quat,
    pub goes: V3,
    pub down: bool,
    pub until: Option<f64>,
    pub bends: bool,
    pub slack: f64,
    pub up: Option<V3>,
    pub strict: Option<f64>,
}

/// A foot on the ground further than this from where it should be, m, steps there; how fast one in the air comes to where it should be; in the air
/// its sole is this high over the ground at least, m; one that should be down comes down after this long in the air, s, a little off if need be,
/// this fast, m/s; how fast a heel that came up goes down again, and comes up, radians a second; a boot's ball joint over the ground, m.
const FAR: f64 = 0.24;
const COMES: f64 = 15.0;
const CLEAR: f64 = 0.034;
const LATE: f64 = 0.12;
const LANDS: f64 = 1.4;
const LOWERS: f64 = 26.0;
const RISES: f64 = 13.0;
const BALL: f64 = 0.02;
/// How far a boot bends at the ball; how far an ankle in a boot goes against the shin: its toes down and up, turned in and out.
const BENDS: f64 = 48.0 * RAD;
const ANKLE: [f64; 3] = [-36.0 * RAD, 24.0 * RAD, 16.0 * RAD];
/// A number held between two, gently at its ends.
fn within(v: f64, lo: f64, hi: f64) -> f64 {
    let soft = 6.0 * RAD;
    if v > hi {
        hi + soft * (1.0 - exp(-(v - hi) / soft))
    } else if v < lo {
        lo - soft * (1.0 - exp(-(lo - v) / soft))
    } else {
        v
    }
}
const UP: V3 = [0.0, 1.0, 0.0];
/// A foot as an ankle can hold it under a shin, its sole along the ground (`ground`: the way up from it; none: straight up) from side to side.
pub fn ankled(shin: Quat, foot: Quat, ground: Option<V3>) -> Quat {
    let ground = ground.unwrap_or(UP);
    let ahead = turn(undo(shin), turn(foot, [0.0, 0.0, 1.0]));
    // (Up a slope it gives further, his weight on it: his heel stays down.)
    let z0 = turn(shin, [0.0, 0.0, 1.0]);
    let rises = most(0.0, -(z0[0] * ground[0] + z0[2] * ground[2]));
    let up = within(asin(clamp(ahead[1], -1.0, 1.0)), ANKLE[0], ANKLE[1] + least(14.0 * RAD, rises * 0.8));
    let out = within(if ahead[1].abs() > 0.97 { 0.0 } else { atan2(ahead[0], ahead[2]) }, -ANKLE[2], ANKLE[2]);
    let held = times(shin, times(turn_y(out), turn_x(-up)));
    // (Not with its heel up behind him: there it is as the shin has it.)
    let level = clamp((dot(turn(held, UP), ground) - 0.45) / 0.35, 0.0, 1.0);
    if level == 0.0 {
        return held;
    }
    let z = turn(held, [0.0, 0.0, 1.0]);
    let side = unit(cross(ground, z));
    blend(held, facing(side, cross(z, side), z), level)
}
/// How much further an ankle lets the heel up, reaching for the ground.
pub fn slack_of(shin: Quat, foot: Quat) -> f64 {
    most(0.0, asin(clamp(turn(undo(shin), turn(foot, [0.0, 0.0, 1.0]))[1], -1.0, 1.0)) + 46.0 * RAD)
}

/// A foot being stepped: how it is turned now, its sole's parts from its ankle.
struct Sole<'a> {
    model: &'a Model,
    side: usize,
    to: &'a FootTo,
    top: &'a dyn Fn(f64, f64) -> f64,
    dt: f64,
    was_bend: f64,
    foot: Quat,
    toes: Quat,
    bend: f64,
    raised: f64,
    parts: [V3; 3],
}
impl Sole<'_> {
    /// The foot with its heel so far up; its toes as a boot bends at the ball (his heel up, his toes stay flat on the ground; in the air they come
    /// back); the parts of its sole.
    fn tipped(&mut self, raised: f64, down: bool) {
        let to = self.to;
        self.raised = raised;
        self.foot = if raised > 1e-3 { times(about(turn(to.foot, [1.0, 0.0, 0.0]), raised), to.foot) } else { to.foot };
        self.toes = if to.bends {
            let slope = -asin(clamp(dot(turn(self.foot, [0.0, 0.0, 1.0]), to.up.unwrap_or(UP)), -1.0, 1.0));
            let flat = if down { clamp(slope, 0.0, BENDS) } else { 0.12 };
            self.bend = self.was_bend + (flat - self.was_bend) * (1.0 - exp(-(if down { 40.0 } else { 12.0 }) * self.dt));
            times(self.foot, turn_x(-self.bend))
        } else {
            to.toes
        };
        let k = self.model.size;
        let ball = turn(self.foot, self.model.offsets[sided(Sided::Toes, self.side)]);
        self.parts = [turn(self.foot, [0.0, -BODY.ankle * k, -BODY.heel * k]), turn(self.foot, [0.0, -BODY.ankle * k, BODY.ball * k]), add(ball, turn(self.toes, [0.0, -BALL * k, (BODY.toe - BODY.ball) * k]))];
    }
    /// The lowest part with its ankle there, over the ground; the one it was on (`kept`) unless another is lower still.
    fn lowest(&self, ankle: V3, kept: Option<usize>) -> (usize, f64) {
        let over: [f64; 3] = std::array::from_fn(|i| ankle[1] + self.parts[i][1] - (self.top)(ankle[0] + self.parts[i][0], ankle[2] + self.parts[i][2]) - if kept == Some(i) { 0.002 } else { 0.0 });
        let low = least(least(over[0], over[1]), over[2]);
        let part = over.iter().position(|o| *o == low).unwrap_or(0);
        (part, over[part] + if kept == Some(part) { 0.002 } else { 0.0 })
    }
    fn landed(&self, ankle: V3, part: usize) -> Footing {
        Footing { down: true, part, x: ankle[0] + self.parts[part][0], z: ankle[2] + self.parts[part][2], off: [0.0; 3], d: [0.0; 3], bend: self.bend, raised: self.raised, since: 0.0 }
    }
    /// Its ankle, the sole's part at (x, z) on the ground.
    fn stands(&self, part: usize, x: f64, z: f64) -> V3 {
        let ankle = [x - self.parts[part][0], 0.0, z - self.parts[part][2]];
        [ankle[0], -self.lowest(ankle, None).1, ankle[2]]
    }
}
/// A foot a moment later: how it holds the ground, its ankle, its turn and its toes'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stepped {
    pub footing: Footing,
    pub ankle: V3,
    pub foot: Quat,
    pub toes: Quat,
}
/// What a step is given of the body: its leg's joint, his model, which side, how high the ground is.
pub struct Leg<'a> {
    pub hip: V3,
    pub model: &'a Model,
    pub side: usize,
    pub top: &'a dyn Fn(f64, f64) -> f64,
}

/// On the ground still, if it may stay: rolling on its sole, its heel up as far as his leg needs.
fn held(s: &mut Sole, now: &Footing, leg: &Leg, long: f64, needed: bool) -> Result<Stepped, V3> {
    let (to, k, dt) = (s.to, leg.model.size, s.dt);
    let Footing { mut part, mut x, mut z, .. } = *now;
    let ankle = [x - s.parts[part][0], to.ankle[1], z - s.parts[part][2]];
    let rolls = s.lowest(ankle, Some(part)).0;
    if rolls != part {
        (part, x, z) = (rolls, ankle[0] + s.parts[rolls][0], ankle[2] + s.parts[rolls][2]);
    }
    let mut ankle = s.stands(part, x, z);
    // His leg doesn't reach: his heel comes up.
    if length(sub(leg.hip, ankle)) > long {
        if part == 0 {
            (part, x, z) = (1, ankle[0] + s.parts[1][0], ankle[2] + s.parts[1][2]);
        }
        let raised = s.raised;
        let (mut lo, mut hi) = (raised, least(least(55.0 * RAD, raised + RISES * dt), most(raised, to.slack)));
        for i in 0..7 {
            s.tipped(if i > 0 { (lo + hi) / 2.0 } else { hi }, now.down);
            ankle = s.stands(part, x, z);
            if length(sub(leg.hip, ankle)) > long {
                if i == 0 {
                    break;
                }
                lo = s.raised;
            } else {
                hi = s.raised;
            }
        }
    }
    let strained = length(sub(leg.hip, ankle)) - long;
    if hypot2(ankle[0] - to.ankle[0], ankle[2] - to.ankle[2]) < (if needed { 2.0 } else { 1.0 }) * to.strict.unwrap_or(FAR) * k && strained < 0.01 * k {
        return Ok(Stepped { footing: Footing { part, x, z, bend: s.bend, raised: s.raised, since: now.since + dt, ..*now }, ankle, foot: s.foot, toes: s.toes });
    }
    Err(ankle)
}

/// A foot `dt` s on (today's `stepped`). `shown`: its ankle as last drawn, and how fast it went; `cut`: where it should be comes from somewhere
/// else than before; `needed`: the other foot is not down yet, this one carries him until it is, as long as his leg reaches.
pub fn stepped(was: Option<&Footing>, mut shown: (V3, V3), to: &FootTo, mut cut: bool, leg: &Leg, dt: f64, needed: bool) -> Stepped {
    let k = leg.model.size;
    let long = (length(leg.model.offsets[sided(Sided::LowerLeg, leg.side)]) + length(leg.model.offsets[sided(Sided::Foot, leg.side)])) * 0.998;
    let was_bend = was.map_or(0.0, |w| w.bend);
    let mut s = Sole { model: leg.model, side: leg.side, to, top: leg.top, dt, was_bend, foot: to.foot, toes: to.toes, bend: was_bend, raised: 0.0, parts: [[0.0; 3]; 3] };
    s.tipped(was.map_or(0.0, |w| w.raised) * exp(-LOWERS * dt), was.is_some_and(|w| w.down));
    let now = match was {
        Some(now) => *now,
        None => {
            // (As he was: down where it stands, if it stands.)
            let (part, over) = s.lowest(shown.0, None);
            cut = true;
            Footing { down: over < 0.015 * k && length(shown.1) < 0.6, ..s.landed(shown.0, part) }
        }
    };
    if now.down && (to.down || needed) {
        match held(&mut s, &now, leg, long, needed) {
            Ok(stays) => return stays,
            Err(ankle) => shown = (ankle, [0.0; 3]),
        }
    }
    // In the air: off the ground from where it was, or on its way.
    let (mut off, mut d) = (now.off, now.d);
    if now.down || cut {
        off = sub(add_k(shown.0, shown.1, dt), to.ankle);
        d = sub(shown.1, to.goes);
        d = [clamp(d[0], -6.0, 6.0), clamp(d[1], -2.0, 4.0), clamp(d[2], -6.0, 6.0)];
    } else {
        let e = exp(-COMES * dt);
        let v = add_k(d, off, COMES);
        off = std::array::from_fn(|i| (off[i] + v[i] * dt) * e);
        d = std::array::from_fn(|i| (d[i] - v[i] * COMES * dt) * e);
    }
    let since = if now.down { 0.0 } else { now.since + dt };
    let far = hypot2(off[0], off[2]);
    // (Lifted the further it still has to go; clear of the ground but just after it left and just before it lands.)
    // It lands where it should, or near there if that takes long: he needs it.
    let near = if to.strict.is_some() { 0.02 } else if since > LATE { 0.19 } else { 0.05 } * k;
    let lift = least(0.07 * k, 0.45 * most(0.0, far - near + 0.01 * k)) * least(1.0, (since + dt) / 0.05);
    let clear = most(if to.down { lift } else { 0.0 }, to.until.map_or(0.0, |until| CLEAR * k * clamp((since + dt) / 0.05, 0.0, 1.0) * clamp(until / 0.07, 0.0, 1.0)));
    let mut ankle = add(to.ankle, off);
    // (Over where it lands, it comes down.)
    if to.down && far < near && off[1] > 0.0 {
        let by = least(off[1], LANDS * k * dt);
        off = [off[0], off[1] - by, off[2]];
        ankle = add(ankle, [0.0, -by, 0.0]);
    }
    let (part, over) = s.lowest(ankle, None);
    if over < clear {
        ankle = [ankle[0], ankle[1] + clear - over, ankle[2]];
    }
    if to.down && since > 0.03 && far < near && most(over, clear) < 0.012 * k {
        let footing = s.landed(ankle, part);
        return Stepped { footing, ankle: [ankle[0], ankle[1] - s.lowest(ankle, None).1, ankle[2]], foot: s.foot, toes: s.toes };
    }
    Stepped { footing: Footing { down: false, off, d, bend: s.bend, raised: s.raised, since, ..now }, ankle, foot: s.foot, toes: s.toes }
}
