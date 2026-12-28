//! The puddle jumper's space mode (today's `camera/jumperSpace.ts`). In flight mode, out of its world's air, it is in space mode by itself: its
//! drive carries it faster than its own speed, by as much as the bodies round it allow there, growing as it gets away from them. In flight mode it
//! helps already from a little over its world's highest land (the owner, 2026-12-25: "it needs to be more gradual"): one rule all the way up, no
//! step where space begins. Its own speed stays a real one, the one gravity
//! pulls on; what the drive adds is the drive's alone, gone at once when it is powered off. Far out it is kept from the body whose pull holds
//! it, in the system's axes, still among the stars; near a moon it is carried with it, and with its ground's turning. Pure.
use base::sums::{acos, asin, cos, exp, length, power, sin};

use crate::aloft::{Aloft, quat_of};
use crate::ship::{FIRM, Flight, Q, V3, add, closing_at, cross, dot, guard_of, limits_of, times, unit};
use crate::space::{Body, COMES, CRUISE_LEAST, CRUISE_TOP, FALL, GROW, GROW_NEAR, SHEDS, WELL_TIME, Which, allowed_in, held_for};

/// Space mode's most comes in from the top of its world's air out to so many times as high again over it.
pub const SPACE_BLEND: f64 = 1.0;
/// The Earth's mass times the gravitational constant, m³/s².
pub const GM_EARTH: f64 = 3.986_004_418e14;

fn unit_v(a: V3) -> V3 {
    let n = match length(a) {
        0.0 => 1.0,
        n => n,
    };
    [a[0] / n, a[1] / n, a[2] / n]
}
fn conj(q: Q) -> Q {
    [q[0], -q[1], -q[2], -q[3]]
}
/// A way turned by a turn (its own frame's into the one it is turned into).
fn turned_by(q: Q, v: V3) -> V3 {
    let r = times(times(q, [0.0, v[0], v[1], v[2]]), conj(q));
    [r[1], r[2], r[3]]
}
/// From the land's ways to the system's (`axes`: the system's x, y, z in the land's frame), and back.
fn out_of_land(axes: &[V3; 3], v: V3) -> V3 {
    add(add([axes[0][0] * v[0], axes[0][1] * v[0], axes[0][2] * v[0]], axes[1], v[1]), axes[2], v[2])
}
fn into_land(axes: &[V3; 3], v: V3) -> V3 {
    [dot(v, axes[0]), dot(v, axes[1]), dot(v, axes[2])]
}

/// Out in space: the body whose pull holds it, and it from that body's middle, in the system's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Far {
    pub of: Which,
    pub a: Aloft,
}
/// A frame level where it is, any way round (its right, its up, its back): what it is flown in out in space, where no land lies under it.
pub fn level_frame(up: V3) -> [V3; 3] {
    let u = unit_v(up);
    let right = unit_v(cross(u, if u[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }));
    [right, u, cross(right, u)]
}
/// A body's pull out there: its gravity at its radius (m/s², m). Its own world's as given; another body's by its mass and its radius.
pub fn pull_of(b: &Body, gravity: f64, radius: f64) -> [f64; 2] {
    if b.key == Which::Home { [gravity, radius] } else { [(GM_EARTH * b.mass) / (b.radius * b.radius), b.radius] }
}
/// Kept from its world's middle in its land's frame, which turns with the planet (`spin`), to the space frames: as the stars see it.
pub fn far_of(a: &Aloft, axes: &[V3; 3], spin: V3) -> Far {
    let qa = quat_of(*axes);
    Far { of: Which::Home, a: Aloft { p: out_of_land(axes, a.p), v: out_of_land(axes, add(a.v, cross(spin, a.p), 1.0)), q: unit(times(qa, a.q)), w: add(a.w, turned_by(conj(a.q), spin), 1.0) } }
}
/// And back, from its world's middle (`f` from the home's middle).
pub fn aloft_of_far(f: &Aloft, axes: &[V3; 3], spin: V3) -> Aloft {
    let qa = quat_of(*axes);
    let (p, q) = (into_land(axes, f.p), unit(times(conj(qa), f.q)));
    Aloft { p, v: add(into_land(axes, f.v), cross(spin, p), -1.0), q, w: add(f.w, turned_by(conj(q), spin), -1.0) }
}
/// Kept from another body from now on (`from`, `to`: where each is from the home's middle, in the land's frame): its place from the new one's
/// middle; its speed carried over as it is.
pub fn rebased(f: &Far, of: Which, from: V3, to: V3, axes: &[V3; 3]) -> Far {
    Far { of, a: Aloft { p: add(f.a.p, out_of_land(axes, add(from, to, -1.0)), 1.0), ..f.a } }
}
/// How far space mode's most has come in, so high over its world's radius (`top`, the top of its air there), 0 to 1.
pub fn space_share(height: f64, top: f64) -> f64 {
    let t = ((height - top) / (SPACE_BLEND * top).max(1.0)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The most its own speed goes ahead, m/s: flight mode's at the top of its air, its pods out.
pub fn own_most(top: f64, f: &Flight) -> f64 {
    limits_of(f, top, 1.0).0.forward
}
/// How fast its engines take it so high over the land in flight mode, m/s, `hands` the most: at no throttle, and at all of it.
pub fn level_at(height: f64, hands: f64, f: &Flight) -> [f64; 2] {
    let (l, least) = limits_of(f, height.max(0.0), 1.0);
    let most = l.forward.min(hands);
    [least.min(most), most]
}
/// Flight mode's highest speed and space mode's lowest, m/s, where space begins over a world: what it can stop from in that height, never past
/// its own engines' most there.
pub fn hands_at(top: f64, own: f64, f: &Flight) -> f64 {
    own.min(closing_at(top, guard_of(f)))
}
/// The fastest flight mode went so high over the sea, m/s, before its drive helped it there: what the air is still heard and felt by (the owner, 2026-12-25:
/// "jumper keeps its current wind sound").
pub fn climb_most(altitude: f64, top: f64, hands: f64) -> f64 {
    hands * (altitude / top.max(1.0)).max(0.25).min(1.0).sqrt()
}
/// How fast its own speed closes on that world while its drive carries it in, m/s: by its throttle, from its least there to `hands`.
pub fn closes_at(throttle: f64, top: f64, hands: f64, f: &Flight) -> f64 {
    let least = hands.min(limits_of(f, top, 1.0).1);
    least + throttle.min(1.0).max(0.0) * (hands - least)
}
/// Its drive comes in so high over a body's highest land, m, and wholly over some so much more; over a small body, no more than such shares of its radius.
const HELPS: [f64; 2] = [3_000.0, 8_000.0];
const HELPS_SMALL: [f64; 2] = [0.05, 0.1];
/// Where that is over a body: from so high, over so much, m.
pub fn helps_from(highest: f64, radius: f64) -> [f64; 2] {
    let [from, over] = [0, 1].map(|k| HELPS[k].min(HELPS_SMALL[k] * radius));
    [highest.max(0.0) + from, over]
}
/// How much of a height its drive counts, m: none under where it comes in, gently more over it, no kink; far up, all but a little.
pub fn counted(height: f64, [from, over]: [f64; 2]) -> f64 {
    let x = (height - from).max(0.0);
    x * x / (x + over).max(1.0)
}
/// How much of it its drive does there, 0 (where it comes in) to 1.
pub fn helping(height: f64, [from, over]: [f64; 2]) -> f64 {
    let x = (height - from).max(0.0);
    x / (x + over).max(1.0)
}
/// What its drive takes over of its engines' speed a beat (`dt` s), m/s, where they go faster than its throttle asks (`goes`): they shed it far slower than it
/// does, and it fell fast, then crawled (the owner, 2026-12-26: "speed changes are still a bit off"). The more, the more its drive does there.
pub fn taken_over(own: f64, goes: f64, share: f64, dt: f64) -> f64 {
    (own - goes).max(0.0) * share * (1.0 - exp(-dt / TAKES))
}
/// How many times as long as at the speed it has now it takes to come down between two heights, m: its drive (`[its own speed, its drive's]`, m/s) carries it
/// there no faster than it lets it, and while it does its engines go no faster than they stop from; told by its speed alone, the ground was seconds off all
/// the way from space.
pub fn longer([from, to]: [f64; 2], [own, drive]: [f64; 2], helps: [f64; 2], f: &Flight) -> f64 {
    const PLACES: usize = 48;
    let (own, drive) = (own.max(0.0), drive.max(0.0));
    let all = own + drive;
    if drive <= 0.0 {
        return 1.0;
    }
    // (Its engines alone, near the ground: as fast as it goes, the ground met.)
    let carried = (drive / own.max(1.0)).min(1.0);
    let engines = |at: f64| own - carried * (own - closing_at(at - to, guard_of(f))).max(0.0);
    let goes = |at: f64| (engines(at) + drive.min(counted(at, helps) / f.nears)).max(0.02 * all);
    (0..PLACES).map(|i| all / goes(from + (to - from) * (i as f64 + 0.5) / PLACES as f64)).sum::<f64>() / PLACES as f64
}
/// A body as space mode meets it: where space begins over it, m over its ground; where its drive comes in over that (`helps_from`); that ground over its
/// radius, m; its own engines' most there; how much longer it holds one back, by its mass (`held_for`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meets {
    pub top: f64,
    pub helps: [f64; 2],
    pub ground: f64,
    pub own: f64,
    pub held: f64,
}
/// The most it may go with its drive at a place, heading `ahead` (a unit long), m/s, and the body that holds it back there (none: open space).
pub fn space_most<'a>(bodies: &'a [Body], at: V3, ahead: V3, meets: &dyn Fn(&Body) -> Meets, f: &Flight) -> (f64, Option<&'a Body>) {
    space_most_of(bodies.iter().map(|b| (b, meets(b))), at, ahead, f)
}
/// The same, each body told with how it is met.
pub fn space_most_of<'a>(bodies: impl Iterator<Item = (&'a Body, Meets)>, at: V3, ahead: V3, f: &Flight) -> (f64, Option<&'a Body>) {
    // (Open space's most is a slower ship's by as much as it is slower at a body.)
    let (mut most, mut by) = (CRUISE_TOP * (WELL_TIME / f.nears).min(1.0), None);
    for (b, Meets { helps, ground, own, held, .. }) in bodies {
        let height = length([at[0] - b.at[0], at[1] - b.at[1], at[2] - b.at[2]]) - b.radius - ground;
        let stops = own.min(closing_at(height, guard_of(f)));
        let here = stops + allowed_in(b, at, ahead, f.nears * held) * (counted(height, helps) / (height + ground).max(1.0));
        if here < most {
            (most, by) = (here, Some(b));
        }
    }
    (most, by)
}
/// What its drive goes for past its own speed, m/s: its throttle's share of space mode's most there, past how fast it goes ahead by itself.
pub fn drive_to(throttle: f64, most: f64, own: f64, share: f64) -> f64 {
    (throttle.min(1.0).max(0.0) * most - if own > 0.0 { own } else { share * own }).max(0.0)
}
/// How soon its speed grows by as much again and more (e times), s, a heavier ship's later (`Flight::grows`): longer near a body, so that it leaves it evenly; from a radius over it, as in open space.
pub fn grows_in(bodies: &[Body], at: V3, f: &Flight) -> f64 {
    let near = bodies.iter().map(|b| (length([at[0] - b.at[0], at[1] - b.at[1], at[2] - b.at[2]]) - b.radius) / b.radius.max(1.0)).fold(1.0, f64::min).max(0.0);
    f.grows * (GROW_NEAR + (GROW - GROW_NEAR) * near * near * (3.0 - 2.0 * near))
}
/// From rest it grows as if it went already at so much of the most there, never over `CRUISE_LEAST`.
const FROM_REST: f64 = 0.05;
pub fn from_rest(most: f64) -> f64 {
    (FROM_REST * most).min(CRUISE_LEAST)
}
/// Lower than so high over the land, m, its engines brake by themselves: they hand its drive no more of their speed, which it could not shed in what is left.
pub const LOW: f64 = 1_500.0;
/// The most it may go along its path and still stop over ground so far under it, m/s: how fast it goes, how steeply down (1: straight), its engines' answer reckoned.
pub fn stops_over(high: f64, goes: f64, down: f64, f: &Flight) -> f64 {
    if down > 0.0 { closing_at(high - goes * down * FIRM, guard_of(f)) / down } else { f64::INFINITY }
}
/// The most it may go with its drive, m/s, near ground it stops over from `stops`: that, and what its drive adds so high (`most` but `rests`, its engines' part of it).
pub fn may_go(most: f64, rests: f64, stops: f64) -> f64 {
    most.min(stops + (most - rests).max(0.0))
}
/// It takes that over in about so long, s.
const TAKES: f64 = 0.5;
/// Its drive's part a beat later (`dt` s), m/s, going for `to`, the most there and how soon its speed grows (`grows_in`) told; `by`: what holds it back.
/// Up, it comes evenly to it; down, it sheds a share of its speed a second at the most (`SHEDS`), but where it goes faster than it may there: the more over, by a
/// quarter over as fast as it can.
pub fn driven_on(drive: f64, to: f64, own: f64, [most, grows]: [f64; 2], by: Option<&Body>, dt: f64) -> f64 {
    if drive <= to {
        return to.min(drive + ((drive + own.max(0.0)).max(from_rest(most)) / grows).min((to - drive) / COMES) * dt);
    }
    let (all, held) = (drive + own.max(0.0), by.map_or(1.0, held_for).min(1.0));
    let falls = to + (drive - to) * exp(-dt / (FALL * held));
    let (evenly, over) = (falls.max(drive - SHEDS / held * all * dt), (4.0 * (all / most.max(1.0) - 1.0)).max(0.0).min(1.0));
    evenly + (falls - evenly) * over
}
/// With a fine hand on it, all it has comes to a round orbit's speed there in so long, s, its throttle open; never held to less than so much of that.
const FINE: f64 = 40.0;
const FINE_LEAST: f64 = 0.05;
/// How hard it is pushed on and slowed then, m/s² (`round`: how fast a round orbit there goes, m/s): as hard as its throttle is open; slowed, as at all of it.
pub fn gently(round: f64, throttle: f64) -> [f64; 2] {
    [throttle.min(1.0).max(FINE_LEAST) * round / FINE, round / FINE]
}
/// Its drive's part a beat later so, from what it was (`was`) and would be (`next`): what is far over any orbit's speed is shed as ever, and all that is over
/// the most there (`most`; `own`: its engines' part).
pub fn finely(was: f64, next: f64, [own, most, round]: [f64; 3], [on, back]: [f64; 2], dt: f64) -> f64 {
    if next >= was {
        return next.min(was + on * dt);
    }
    if own + was > most { next } else { next.max(was.min(2.0 * round - own) - back * dt) }
}
/// What its drive hands on to its own speed along its nose as it comes in to where flight mode takes over, m/s.
pub fn handed_over(own: f64, drive: f64, share: f64, down: f64, closes: f64) -> f64 {
    if down <= 0.0 || share >= 1.0 {
        return 0.0;
    }
    let lacks = (1.0 - share) * closes - own;
    if lacks > 0.0 { lacks.min(drive.max(0.0)) } else { (closes / ((1.0 - share) * down) - own).min(0.0) }
}
/// Its nose's way out there (its turn's own z).
pub fn nose_of(q: Q) -> V3 {
    turned_by(q, [0.0, 0.0, 1.0])
}
/// The way it goes out there, its path trailing its nose (`ship::Body::lags`): what its drive carries it along.
pub fn path_of(q: Q, lags: V3) -> V3 {
    if lags == [0.0; 3] { nose_of(q) } else { turned_by(q, unit_v([-lags[1], lags[0], 1.0])) }
}
/// Its engine off, it keeps the speed it had, up to so much of what would tear it from what holds it: an orbit.
pub const KEEPS: f64 = 0.97;
/// How it goes on as its drive lets go of it: as fast as it went with it (`v` its own speed as the stars see it, `drove` its drive's part, m/s), no faster than
/// an orbit there holds (`mu`, `far`: the pull of what holds it, how far its middle is), nor slower than its own.
pub fn let_go(v: V3, drove: V3, mu: f64, far: f64) -> V3 {
    let whole = add(v, drove, 1.0);
    let (goes, most) = (length(whole), (KEEPS * (2.0 * mu / far.max(1.0)).sqrt()).max(length(v)));
    if goes > most { whole.map(|c| c * (most / goes)) } else { whole }
}
/// In orbit mode, what share of its speed it keeps a beat on (`v` as the stars see it, `dt` s): all of it, but where it goes straight at a body faster than it could
/// stop from (counting where its drive would let go of it near one): of that its drive lets go.
pub fn coasts_on(bodies: &[Body], at: V3, v: V3, meets: &dyn Fn(&Body) -> Meets, f: &Flight, dt: f64) -> f64 {
    let goes = length(v);
    let mut most = f64::INFINITY;
    for b in bodies {
        let (to, m) = (add(b.at, at, -1.0), meets(b));
        let (far, along) = (length(to), dot(to, v) / goes.max(1.0));
        if along > 0.0 && far * far - along * along < power(b.radius + m.ground + m.top, 2.0) {
            let high = far - b.radius - m.ground;
            most = most.min(stops_over(high, goes, along / far, f) + counted(high, [m.top, b.radius]) / (f.nears * m.held));
        }
    }
    if goes > most { (most + (goes - most) * exp(-dt / FALL)) / goes } else { 1.0 }
}
/// How much of its sun it sees from where it is, 0 to 1: all of it unless a body stands between. `sun`, `bodies`: where each is and its radius.
pub fn sun_shown(at: V3, sun: (V3, f64), bodies: &[(V3, f64)]) -> f64 {
    let to = add(sun.0, at, -1.0);
    let far = length(to);
    if far.is_nan() || far <= 0.0 {
        return 1.0;
    }
    let way = [to[0] / far, to[1] / far, to[2] / far];
    let sun_wide = asin((sun.1 / far).min(1.0));
    let mut shown: f64 = 1.0;
    for (b_at, radius) in bodies {
        let off = add(*b_at, at, -1.0);
        let d = length(off);
        // (Only what is nearer than the sun, its way.)
        if d.is_nan() || d <= *radius || d > far || dot(off, way) <= 0.0 {
            if d <= *radius {
                return 0.0;
            }
            continue;
        }
        let wide = asin((radius / d).min(1.0));
        let apart = acos((dot(off, way) / d).min(1.0).max(-1.0));
        if apart >= wide + sun_wide {
            continue;
        }
        let most = power(wide / sun_wide.max(1e-12), 2.0).min(1.0);
        let lo = (wide - sun_wide).abs();
        let t = ((apart - lo) / (wide + sun_wide - lo).max(1e-12)).max(0.0).min(1.0);
        shown = shown.min(1.0 - most * (1.0 - t * t * (3.0 - 2.0 * t)));
    }
    shown
}
/// How far over a body's surface it is put back when it has come into it, m.
pub const KEPT_OVER: f64 = 3.0;
/// Something it is kept out of: where it is, its radius, how fast it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub at: V3,
    pub radius: f64,
    pub v: Option<V3>,
}
/// Never into another body: come into one, it is put back on its surface, what took it in undone, as the body goes; true says so.
pub fn kept_out(p: V3, v: V3, bodies: &[Ball]) -> (V3, V3, bool) {
    for b in bodies {
        let off = add(p, b.at, -1.0);
        let d = length(off);
        if d >= b.radius + KEPT_OVER {
            continue;
        }
        let way = if d > 0.0 { [off[0] / d, off[1] / d, off[2] / d] } else { [0.0, 1.0, 0.0] };
        let inward = dot(v, way) - b.v.map_or(0.0, |bv| dot(bv, way));
        return (add(b.at, way, b.radius + KEPT_OVER), if inward < 0.0 { add(v, way, -inward) } else { v }, true);
    }
    (p, v, false)
}

/// Never nearer than so many of its radii does a moon carry the jumper wholly.
pub const MOON_REACH_LEAST: f64 = 6.0;
/// How near a moon carries the jumper with it wholly, m: its sphere of influence round its planet (`from`, how far it is from its planet's
/// middle; the masses, the Earth's), never under `MOON_REACH_LEAST` of its own radii.
pub fn moon_reach(radius: f64, mass: f64, from: f64, planet_mass: f64) -> f64 {
    (MOON_REACH_LEAST * radius).max(from * power(mass.max(0.0) / planet_mass.max(1e-12), 0.4))
}
/// A moon about the jumper: where it is and how fast it goes in the frame the jumper is kept in, how far it moved this beat, its radius, its
/// mass, its reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    pub key: Which,
    pub at: V3,
    pub v: V3,
    pub moved: V3,
    pub radius: f64,
    pub mass: f64,
    pub reach: f64,
}
/// A moon carrying the jumper with it: which, how much (0 to 1: wholly within its reach, none from twice that), where it is and how fast it
/// goes, its radius, its pull (G times its mass), its reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carry {
    pub key: Which,
    pub share: f64,
    pub at: V3,
    pub v: V3,
    pub moved: V3,
    pub radius: f64,
    pub mu: f64,
    pub reach: f64,
}
pub fn carry_of(p: V3, moons: &[Moon]) -> Option<Carry> {
    let mut best: Option<Carry> = None;
    for m in moons {
        let d = length(add(p, m.at, -1.0));
        let t = ((2.0 * m.reach - d) / m.reach).max(0.0).min(1.0);
        let share = t * t * (3.0 - 2.0 * t);
        if share > 0.0 && best.is_none_or(|b| share > b.share) {
            best = Some(Carry { key: m.key, share, at: m.at, v: m.v, moved: m.moved, radius: m.radius, mu: GM_EARTH * m.mass, reach: m.reach });
        }
    }
    best
}
/// How far the jumper is carried this beat, m; how fast the frame it is flown in goes, m/s.
pub fn carried_by(c: Option<&Carry>) -> V3 {
    c.map_or([0.0; 3], |c| [c.moved[0] * c.share, c.moved[1] * c.share, c.moved[2] * c.share])
}
pub fn carried_v(c: Option<&Carry>) -> V3 {
    c.map_or([0.0; 3], |c| [c.v[0] * c.share, c.v[1] * c.share, c.v[2] * c.share])
}
/// While a moon is not yet carrying it wholly, how much of its speed is still not taken on, m/s, and how long till it is, s, at the speed the
/// jumper closes on it there (none if it is not closing); none at all once wholly carried, or under `least`.
pub fn moon_matching(c: Option<&Carry>, p: V3, v: V3, least: f64) -> Option<(f64, Option<f64>)> {
    let c = c.filter(|c| c.share < 1.0)?;
    let speed = (1.0 - c.share) * length(c.v);
    if speed < least {
        return None;
    }
    let off = add(p, c.at, -1.0);
    let d = length(off);
    let closing = -dot(add(v, c.v, -(1.0 - c.share)), off) / d.max(1.0);
    Some((speed, (closing > 1.0).then(|| (d - c.reach).max(0.0) / closing)))
}
/// Within so many of a moon's radii of its middle its ground's turning carries the jumper wholly; from twice that, none.
pub const SPIN_NEAR: f64 = 3.0;
/// Low over a star its ground carries the jumper: wholly up to a tenth of its radius high, not at all from half of it. (It turns by the worlds' clock: a Sun's went by under a
/// jumper that hung over it at 120 km a second.)
pub fn star_share(d: f64, radius: f64) -> f64 {
    let t = ((1.5 - d / radius) / 0.4).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn spin_share(d: f64, radius: f64) -> f64 {
    let t = ((2.0 * SPIN_NEAR * radius - d) / (SPIN_NEAR * radius)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
/// What the jumper's speed is held against round its planet, m/s, in the land's frame, which turns with it: the stars, less and less from twice
/// `SPIN_NEAR` of its radii in, and the ground itself within them.
pub fn stars_way(p: V3, spin: V3, radius: f64) -> V3 {
    let way = cross(spin, p);
    let k = spin_share(length(p), radius) - 1.0;
    [way[0] * k, way[1] * k, way[2] * k]
}
/// It moved by what its drive adds (`by`, m, in the land's frame), its own speed the same as the stars see it.
pub fn moved_by(a: &Aloft, by: V3, spin: V3) -> Aloft {
    Aloft { p: add(a.p, by, 1.0), v: add(a.v, cross(spin, by), -1.0), ..*a }
}
/// In space mode its drive brings its own speed round to its nose in about so long, s.
pub const SQUARES: f64 = 1.0;
/// Its own speed a beat later as its drive brings it round to its nose (`still`: what it is held against).
pub fn squared(v: V3, nose: V3, still: V3, dt: f64) -> V3 {
    let held = add(v, still, -1.0);
    let aside = add(held, nose, -dot(held, nose));
    add(v, aside, exp(-dt / SQUARES) - 1.0)
}
/// A moon's ground as it lies now (its rows, in the frame the jumper is kept in): its prime meridian, the way east of it, its axis.
pub type GroundFrame = [V3; 3];
pub fn ground_frame_of(axis: V3, face: V3) -> GroundFrame {
    [face, cross(axis, face), axis]
}
/// How a moon's ground turned from one beat to the next, so much of it (`share`): the way about which it turned and by how much, radians.
pub fn ground_turn(was: &GroundFrame, now: &GroundFrame, share: f64) -> (V3, f64) {
    let r = [0, 1, 2].map(|i| [0, 1, 2].map(|j| now[0][i] * was[0][j] + now[1][i] * was[1][j] + now[2][i] * was[2][j]));
    let c = ((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).max(-1.0).min(1.0);
    let angle = acos(c);
    let axis = [r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]];
    let l = length(axis);
    if angle.is_nan() || angle <= 1e-15 || l.is_nan() || l <= 0.0 {
        return ([0.0; 3], 0.0);
    }
    ([axis[0] / l, axis[1] / l, axis[2] / l], angle * share)
}
/// A way turned about `way` by `angle` (Rodrigues').
pub fn turned_about(v: V3, way: V3, angle: f64) -> V3 {
    if angle == 0.0 {
        return v;
    }
    let (c, s, k) = (cos(angle), sin(angle), cross(way, v));
    let d = dot(way, v) * (1.0 - c);
    [v[0] * c + k[0] * s + way[0] * d, v[1] * c + k[1] * s + way[1] * d, v[2] * c + k[2] * s + way[2] * d]
}
/// The jumper carried with a moon's ground's turn about its middle: where it is, how it goes, which way it faces; its own turning as it was.
pub fn turned_with(a: &Aloft, centre: V3, (way, angle): (V3, f64)) -> Aloft {
    if angle == 0.0 {
        return *a;
    }
    let h = angle / 2.0;
    let q = [cos(h), way[0] * sin(h), way[1] * sin(h), way[2] * sin(h)];
    Aloft { p: add(centre, turned_about(add(a.p, centre, -1.0), way, angle), 1.0), v: turned_about(a.v, way, angle), q: unit(times(q, a.q)), w: a.w }
}
/// While a moon's ground's turning is not yet carrying it wholly, how fast its ground there goes against it, m/s (its turning `rate`, radians a
/// second, about `way` through its middle), and how long till it is, at the speed it closes on it; none once wholly carried or under `least`.
pub fn spin_matching(p: V3, v: V3, (centre, radius): (V3, f64), (way, rate): (V3, f64), share: f64, least: f64) -> Option<(f64, Option<f64>)> {
    if share >= 1.0 || rate.is_nan() || rate <= 0.0 {
        return None;
    }
    let off = add(p, centre, -1.0);
    let along = dot(off, way);
    let from_axis = length([off[0] - way[0] * along, off[1] - way[1] * along, off[2] - way[2] * along]);
    let speed = (1.0 - share) * rate * from_axis;
    if speed < least {
        return None;
    }
    let d = length(off);
    let closing = -dot(v, off) / d.max(1.0);
    Some((speed, (closing > 1.0).then(|| (d - SPIN_NEAR * radius).max(0.0) / closing)))
}
