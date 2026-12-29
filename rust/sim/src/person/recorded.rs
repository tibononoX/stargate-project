//! A character walking and running as people were recorded to (today's `lib/character/anim/recorded.ts`). The rules (`foot`) say where he is and
//! where he is going; the recording that goes there from how his legs are now is played under him, a little faster or slower, kept near him; a
//! foot on the ground stays where it came down. From one way of moving to another, recorded or not, what differs is eased out (`Ease`): nothing
//! of him jumps. Pure.
mod body;
mod eases;
mod turned;

use super::feet::Him;
use super::motion::{AHEAD, Among, Legs, Motion, Way};
use super::style::{Felt, Styled, style_at};
use crate::foot::MOVES;
use base::sums::atan2;
pub use body::{Body, Feet, footed, jointed, recorded_body};
pub use eases::{Ease, Going, ease_from, eased_on, going_from, legs_of};
pub use turned::{Turned, hips_of};
use turned::looking;
use forms::person::math::{between, clamp, hypot2, least, most, toward, turn, turn_to, turn_y};
use forms::person::pose::Grade;

/// From how fast one jogs, m/s, and whether those asked for more are played as running (today's `JOGS`, which Play in 3D sets: from its setting,
/// 2.2 by default, and above).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jogs {
    pub from: f64,
    pub above: bool,
}
/// Play in 3D's.
pub const JOGS: Jogs = Jogs { from: 2.2, above: true };

/// Which moment, counted in moments; how long until he looks for a better one, and since he had nowhere to go, s; where the recording is played,
/// and the way it faces; how much higher the ground is under each foot than under him; how the ground slopes there; how fast its legs carry him,
/// m/s; what carries him, how high; his speed as his style goes by it, following his own; his own speed, followed as gently; what he feels;
/// how he is turned from the way the recording faces, facing where he looks (`turned`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recorded {
    pub at: f64,
    pub look: f64,
    pub idle: f64,
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub rate: f64,
    pub under: [f64; 2],
    pub tilts: [Grade; 2],
    pub want: [f64; 2],
    pub goes: [f64; 2],
    pub level: f64,
    pub styled: f64,
    pub speed: f64,
    pub felt: Felt,
    pub turned: Turned,
}

/// His way ahead by the rules, from where the recording is.
fn way_of(m: &Him, r: &Recorded) -> Way {
    let (mut x, mut z, mut vx, mut vz, mut facing) = (m.x, m.z, m.vx, m.vz, m.facing);
    let back = turn_y(-r.heading);
    let wants = hypot2(m.go[0], m.go[1]);
    let mut t = 0.0;
    AHEAD.map(|end| {
        while t < end - 1e-6 {
            let dt = least(0.05, end - t);
            let (ax, az) = (m.go[0] - vx, m.go[1] - vz);
            let gap = hypot2(ax, az);
            let k = least(1.0, ((if wants < 0.05 { MOVES.stop } else { MOVES.start * 0.85 }) * dt) / if gap == 0.0 { 1.0 } else { gap });
            vx += ax * k;
            vz += az * k;
            x += vx * dt;
            z += vz * dt;
            if wants > 0.05 {
                let d = turn_to(facing, atan2(m.go[0], m.go[1]));
                facing += clamp(d * toward(8.0, dt), -MOVES.turn * dt, MOVES.turn * dt);
            }
            t += dt;
        }
        let p = turn(back, [x - r.x, 0.0, z - r.z]);
        [p[0], p[2], turn_to(r.heading, facing)]
    })
}

/// How often he looks for a better moment, s; another has to be this much better.
const LOOK: f64 = 0.1;
const BETTER: f64 = 0.82;
/// The recording is played near him: further than this from him, m, it comes back faster; never further than that.
const NEAR: f64 = 0.15;
const FARTHEST: f64 = 0.5;
/// How fast it turns to the way he faces, and comes to where he stops, a second; played this much faster at most.
const TURNS: f64 = 9.0;
const STOPS: f64 = 11.0;
const FASTEST: f64 = 1.35;
/// Asked for less than this, m/s, one who jogs isn't played launching into a sprint.
const STEADY: f64 = 4.2;

/// How he goes otherwise than as recorded: the man, whose recordings have strides that go round.
pub(super) fn style_of(motion: &Motion, r: &Recorded) -> Option<Styled> {
    if motion.speeds.is_empty() { None } else { Some(style_at(r.styled, &r.felt)) }
}
/// A moment's number.
fn whole(at: f64) -> usize {
    at.floor() as usize
}
/// How fast to play it for him to go so fast.
fn rate_for(motion: &Motion, at: f64, speed: f64) -> f64 {
    let a = motion.moment_at(at);
    let b = if f64::from(motion.last[whole(at)]) > at + 2.0 { motion.moment_at(at + 2.0) } else { a };
    let goes = (hypot2(b.x - a.x, b.z - a.z) * motion.rate) / 2.0;
    let round = motion.round[whole(at)] != 0.0;
    if goes > 0.7 && speed > 0.7 { clamp(speed / goes, if round { 0.65 } else { 0.85 }, if round { 1.7 } else { FASTEST }) } else { 1.0 }
}
/// The recording's last moment from one of its moments.
fn last(motion: &Motion, at: f64) -> f64 {
    f64::from(motion.last[whole(at)])
}

/// How much is left of the recording the way it is played; the moment so many on that way.
fn left_of(motion: &Motion, at: f64, back: bool) -> f64 {
    if back { at - f64::from(motion.from[whole(at)]) } else { last(motion, at) - at }
}
fn on_from(motion: &Motion, at: f64, by: f64, back: bool) -> f64 {
    if back { most(f64::from(motion.from[whole(at)]), at - by) } else { least(last(motion, at), at + by) }
}

/// What a look for a better moment goes by.
struct Look<'a> {
    m: &'a Him,
    motion: &'a Motion,
    jogs: &'a Jogs,
    wants: f64,
    has: f64,
    paced: f64,
    straight: bool,
    longer: f64,
    ends: bool,
    /// He goes the other way round than he did: no moment he was at is one of it.
    round: bool,
}
/// The recording gone to a better moment, if there is one (and whether it went).
fn looked(r: Recorded, l: &Look, legs: &dyn Fn(f64) -> Legs) -> (Recorded, bool) {
    let Look { m, motion, jogs, wants, has, .. } = *l;
    let way = way_of(m, &r);
    let on = r.at >= 0.0;
    let now = if on { whole(r.at) } else { 0 };
    let walks = wants > 0.05 && wants < jogs.from && has < jogs.from;
    let runs = jogs.above && wants > jogs.from && has > jogs.from;
    let (own, back) = (turn(turn_y(-r.heading), [m.vx, 0.0, m.vz]), r.turned.back);
    let t = if on { motion.asked(now, &way) } else { motion.from_own(&way, [own[0], own[2]], &turned::legs(legs(r.heading), back)) };
    let round = if back { motion.nearest_loop(l.paced) } else if l.straight { motion.loop_for(l.paced) } else { 0.0 };
    let steady = round != 0.0;
    let found = if steady { motion.best(&t, &Among { round, back, ..Among::default() }) } else { motion.best(&t, &Among { walks, jogs: runs, steady: runs && wants < STEADY, back, round: 0.0 }) };
    let here = if !on || l.round || l.ends || steady || (walks && motion.runs[now] > 0) || (runs && motion.runs[now] < 2) { f64::INFINITY } else { motion.differs(now, &t, f64::INFINITY) };
    let same = on && !l.round && motion.from[found.0] == motion.from[now] && (found.0 as f64 - r.at).abs() < 6.0;
    let mut r = r;
    let cut = !same && found.1 < here * BETTER;
    if cut {
        // (From a walk to a jog or back, its own pace at once: played as fast as the walk was, a jog looks a sprint.)
        let changes = jogs.above && on && (motion.runs[now] == 2) != (motion.runs[found.0] == 2);
        r = Recorded { at: found.0 as f64, rate: if changes { rate_for(motion, found.0 as f64, has / l.longer) } else { r.rate }, ..r };
    }
    (Recorded { look: LOOK, want: m.go, ..r }, cut)
}

/// The recording `dt` s on; none before: he sets off from standing (today's `played`). `legs`: his legs as he is; `climb`, `tired`: what he
/// feels of the ground and of himself. Whether it went to another moment. Facing where he looks, it is played along the way he goes, or backwards along the way he
/// comes from (`turned::looking`): `m` as the recording has him, `him` as he is.
pub fn played(was: Option<&Recorded>, him: &Him, motion: &Motion, dt: f64, legs: &dyn Fn(f64) -> Legs, [climb, tired]: [f64; 2], jogs: &Jogs) -> (Recorded, bool) {
    let (m, turned) = looking(him, was, dt);
    let m = &m;
    let (back, round) = (turned.back, was.is_some_and(|w| w.turned.back != turned.back));
    let has = hypot2(m.vx, m.vz);
    let mut r = was.copied().unwrap_or(Recorded { at: -1.0, look: 0.0, idle: 0.0, x: m.x, z: m.z, heading: m.facing, rate: 1.0, under: [0.0; 2], tilts: [[0.0; 2]; 2], want: m.go, goes: [0.0; 2], level: m.y, styled: has, speed: has, felt: Felt { tired, ..Felt::default() }, turned });
    r.turned = turned;
    // (Round and round: near its end, back by whole strides, where it is the same.)
    let stride = if r.at >= 0.0 { f64::from(motion.period[whole(r.at)]) } else { 0.0 };
    if back && stride != 0.0 && r.at - f64::from(motion.from[whole(r.at)]) < motion.rate * 1.2 {
        r.at += stride * most(1.0, ((last(motion, r.at) - r.at) / stride).floor() - 1.0);
    } else if !back && stride != 0.0 && last(motion, r.at) - r.at < motion.rate * 1.2 {
        r.at -= stride * most(1.0, ((r.at - f64::from(motion.from[whole(r.at)])) / stride).floor() - 1.0);
    }
    // Straight on or turning gently at a steady speed, he stays on one stride that goes round, if his recordings have one for it.
    let wants = hypot2(m.go[0], m.go[1]);
    // (A jog slowed by a slope stays on the jog's stride, played slower.)
    let paced = if jogs.above && wants > jogs.from { most(wants, 2.75) } else { wants };
    let heads = atan2(m.go[0], m.go[1]);
    let straight = wants > 0.5 && (has - wants).abs() < 0.2 * wants + 0.1 && turn_to(heads, atan2(m.vx, m.vz)).abs() < 0.5 && turn_to(r.heading, heads).abs() < 0.75;
    let feels = Felt { push: clamp((has - r.speed) * if back { -7.0 } else { 7.0 }, -12.0, 12.0), veer: clamp(turn_to(r.heading, m.facing) * TURNS, -MOVES.turn, MOVES.turn) * has, climb: climb * between(0.3, 1.0, has), tired };
    let k = toward(6.0, dt);
    let felt = Felt { push: r.felt.push + (feels.push - r.felt.push) * k, veer: r.felt.veer + (feels.veer - r.felt.veer) * k, climb: r.felt.climb + (feels.climb - r.felt.climb) * k, tired: r.felt.tired + (feels.tired - r.felt.tired) * k };
    // (A jog slowed by a slope is still a jog: no walker's arms.)
    let like = if jogs.above && wants > jogs.from && r.at >= 0.0 && motion.runs[whole(r.at)] == 2 { most(has, 3.2) } else { has };
    r = Recorded { styled: r.styled + (like - r.styled) * toward(7.0, dt), speed: r.speed + (has - r.speed) * toward(7.0, dt), felt, ..r };
    let longer = style_of(motion, &r).map_or(1.0, |s| s.s.stride);
    let keeps = !round && r.at >= 0.0 && if back { f64::from(motion.round[whole(r.at)]) == motion.nearest_loop(paced) } else { straight && motion.fits_loop(whole(r.at), paced) };
    let changed = hypot2(m.go[0] - r.want[0], m.go[1] - r.want[1]) > 0.5;
    let ends = r.at >= 0.0 && left_of(motion, r.at, back) < 2.0;
    let mut cut = false;
    if !keeps && (r.at < 0.0 || round || r.look <= 0.0 || changed || ends) {
        (r, cut) = looked(r, &Look { m, motion, jogs, wants, has, paced, straight, longer, ends, round }, legs);
    }
    let a = motion.moment_at(r.at);
    let rate = r.rate + (rate_for(motion, r.at, has / longer) - r.rate) * toward(8.0, dt);
    let next = on_from(motion, r.at, dt * motion.rate * rate, back);
    let b = motion.moment_at(next);
    let went = turn(turn_y(r.heading - a.heading), [(b.x - a.x) * longer, 0.0, (b.z - a.z) * longer]);
    let mut heading = r.heading + b.heading - a.heading;
    heading += clamp(turned::to_turn(heading, him, m.facing) * toward(TURNS, dt), -MOVES.turn * dt, MOVES.turn * dt);
    heading = turned::held(heading, him);
    let (mut x, mut z) = (r.x + went[0], r.z + went[2]);
    // Towards where the rules have him, gently; never far from there.
    let (ex, ez) = (him.x - x, him.z - z);
    let far = hypot2(ex, ez);
    let stops = wants < 0.05;
    let k = if far > 1e-6 { most(if stops { toward(STOPS, dt) * far } else { least(toward(4.0, dt) * far, (0.15 + 0.22 * has) * dt) + toward(9.0, dt) * most(0.0, far - NEAR) }, far - FARTHEST) / far } else { 0.0 };
    x += ex * k;
    z += ez * k;
    let c = motion.moment_at(on_from(motion, next, 2.0, back));
    let per = (motion.rate * rate * longer) / 2.0;
    let carries = turn(turn_y(heading - b.heading), [(c.x - b.x) * per, 0.0, (c.z - b.z) * per]);
    let idle = if stops || has < 0.05 { r.idle + dt } else { 0.0 };
    let turned = turned.at(heading, him);
    (Recorded { turned, goes: [carries[0], carries[2]], at: next, look: r.look - dt, idle, x, z, heading, rate, level: r.level + (m.y - r.level) * toward(22.0, dt), ..r }, cut)
}
/// He has stopped, and the recording too: he stands by himself again.
pub fn settles(r: &Recorded, m: &Him, motion: &Motion) -> bool {
    if r.idle < 0.04 || hypot2(m.vx, m.vz) > 0.15 {
        return false;
    }
    let (a, b) = (motion.moment_at(r.at), motion.moment_at(least(last(motion, r.at), r.at + 2.0)));
    r.idle > 0.18 || (hypot2(b.x - a.x, b.z - a.z) * motion.rate) / 2.0 < 0.6
}
