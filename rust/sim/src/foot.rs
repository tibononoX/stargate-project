//! On foot (today's `camera/onFoot.ts` `moved`, with what it reads of `lib/character/ground.ts`): walking, running and sprinting over the ground,
//! kept out of what stands in the way, bumped up onto what is near the ground, jumping, falling, crouching. As Play in 3D calls it: nothing to
//! stand on but the ground itself (its rocks' tops and a ship's floor are in it), no screen's sides, no gate's ring in the way. Steps of 1/90 s at
//! the most. Pure.
use std::sync::Arc;

use base::sums::{atan2, cos, exp, length, sin};

/// How much room he takes, m; how tall he is, and crouched; what he steps down without a fall.
pub const RADIUS: f64 = 0.25;
pub const TALL: f64 = 1.84;
pub const DUCK: f64 = 1.3;
pub const STEP: f64 = 0.22;
/// What is near the ground is bumped onto, as high as his knee (today's `rockSolids.ts` `BUMP`).
pub const BUMP: f64 = 0.3;
/// Earth's gravity, m/s².
pub const G: f64 = 9.81;
/// His speeds, m/s; how fast he gets there, stops, and turns back, m/s²; in the air he steers less; how fast he turns, radians a second; he leaves the
/// ground at this speed; how long his knees bend before it, s; a jump let go on the way up is cut short, gravity pulling this many times as hard.
pub struct Moves {
    pub walk: f64,
    pub run: f64,
    pub sprint: f64,
    pub crouch: f64,
    pub start: f64,
    pub stop: f64,
    pub back: f64,
    pub turn: f64,
    pub jump: f64,
    pub wind: f64,
    pub cut: f64,
    pub air: f64,
}
pub const MOVES: Moves = Moves { walk: 1.5, run: 3.8, sprint: 6.2, crouch: 0.95, start: 14.0, stop: 15.0, back: 20.0, turn: 15.0, jump: 4.65, wind: 0.06, cut: 2.4, air: 6.5 };
/// How fast he rises onto what is higher than `EASED` over his feet, m/s.
const RISE: f64 = 2.5;
const EASED: f64 = 0.05;
/// A jump pressed this long before he lands, or this long after he left an edge, still counts, s.
const EARLY: f64 = 0.12;
const LATE: f64 = 0.09;
/// How soon he turns as fast as he does, a second; how much of his push he has with both feet off the ground in a stride; how fast what he drops
/// beside pushes him clear of it, m/s; the longest step of time worked out at once, s; how much faster or slower than his legs he may go, m/s.
const TURN_EASE: f64 = 13.0;
const FLIES: f64 = 0.25;
const PUSH: f64 = 2.0;
const TICK: f64 = 1.0 / 90.0;
const LEAD: f64 = 1.6;
/// On a rock, the steepest he walks up its top: a step's height in so far ahead of him, m. So far within a rock's edge its top is what stands in
/// his way from outside it.
const AHEAD: f64 = 0.2;
const WITHIN_EDGE: f64 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Walk,
    Run,
    Sprint,
}
/// What is asked: a way to go (1 long at the most, shorter for slower), how fast, what is held down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    pub x: f64,
    pub z: f64,
    pub pace: Pace,
    pub jump: bool,
    pub crouch: bool,
}
pub const STILL: Input = Input { x: 0.0, z: 0.0, pace: Pace::Run, jump: false, crouch: false };

/// Him: where, how fast, which way he faces (radians: 0 along z, a quarter turn along x); on the ground or not; how hard he last came down; going up
/// from a jump still held, the jump held last time, how long a press still counts and how long he has been off the ground, s; his knees bending
/// before a jump, this long still; the speed he is asked to go at; how fast his legs carry him and whether a foot is down to push, if his body says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub facing: f64,
    pub grounded: bool,
    pub landed: f64,
    pub crouched: bool,
    pub leap: bool,
    pub held: bool,
    pub wish: f64,
    pub off: f64,
    pub wind: f64,
    pub go: [f64; 2],
    pub legs: Option<([f64; 2], bool)>,
}
impl Mover {
    /// Standing at a place, facing the way said.
    pub fn standing([x, y, z]: [f64; 3], facing: f64) -> Mover {
        Mover { x, y, z, vx: 0.0, vy: 0.0, vz: 0.0, facing, grounded: true, landed: 0.0, crouched: false, leap: false, held: false, wish: 0.0, off: 0.0, wind: 0.0, go: [0.0; 2], legs: None }
    }
}

/// Something he bumps into: a box, its top level or sloping along z; its underside, when he can go under it; its outline when it is no box (x, z by
/// twos, going one way round), as a rock's, with its top over a place of it.
#[derive(Clone)]
pub struct Solid {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub top0: f64,
    pub top1: f64,
    pub low: Option<f64>,
    pub poly: Option<Arc<[f64]>>,
    pub surface: Option<Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
}
impl Solid {
    /// A box as high as said everywhere.
    pub fn boxed([x0, x1]: [f64; 2], [z0, z1]: [f64; 2], top: f64) -> Solid {
        Solid { x0, x1, z0, z1, top0: top, top1: top, low: None, poly: None, surface: None }
    }
    fn top_of(&self, z: f64) -> f64 {
        self.top0 + (self.top1 - self.top0) * ((z - self.z0) / (self.z1 - self.z0)).max(0.0).min(1.0)
    }
    /// Its top near a place, as he meets it there: over it, where he is; from outside, a little within its edge; a box's by where he is along it.
    fn top_near(&self, x: f64, z: f64) -> f64 {
        if self.poly.is_none() {
            return self.top_of(z.max(self.z0).min(self.z1));
        }
        let Some(surface) = &self.surface else { return self.top0 };
        let e = self.edge(x, z);
        let top = if e.within { surface(x, z) } else { surface(e.x - e.nx * WITHIN_EDGE, e.z - e.nz * WITHIN_EDGE) };
        if top.is_finite() { top } else { self.top0 }
    }
    fn in_way(&self, z: f64, y: f64, tall: f64, step: f64) -> bool {
        self.top_of(z.max(self.z0).min(self.z1)) > y + step && self.low.is_none_or(|low| low < y + tall)
    }
    fn in_way_at(&self, x: f64, z: f64, y: f64, tall: f64, step: f64) -> bool {
        self.top_near(x, z) > y + step && self.low.is_none_or(|low| low < y + tall)
    }
    /// Where a place is against its outline: whether within it; the nearest point of its edge; the way out of it there, a unit way.
    fn edge(&self, x: f64, z: f64) -> Edge {
        let Some(p) = &self.poly else {
            let within = x > self.x0 && x < self.x1 && z > self.z0 && z < self.z1;
            if within {
                let mut sides = [(x - self.x0, -1.0, 0.0), (self.x1 - x, 1.0, 0.0), (z - self.z0, 0.0, -1.0), (self.z1 - z, 0.0, 1.0)];
                sides.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (d, nx, nz) = sides[0];
                return Edge { within, x: x + nx * d, z: z + nz * d, nx, nz };
            }
            let (ex, ez) = (x.max(self.x0).min(self.x1), z.max(self.z0).min(self.z1));
            let off = match length([x - ex, z - ez]) {
                0.0 => 1.0,
                off => off,
            };
            return Edge { within, x: ex, z: ez, nx: (x - ex) / off, nz: (z - ez) / off };
        };
        // (Which way round it goes: its area's sign.)
        let n = p.len();
        let area: f64 = (0..n).step_by(2).fold(0.0, |a, i| a + (p[i] * p[(i + 3) % n] - p[(i + 2) % n] * p[i + 1]));
        let turn = if area < 0.0 { -1.0 } else { 1.0 };
        let (mut within, mut best, mut b) = (true, f64::INFINITY, (x, z, 0.0, 0.0));
        for i in (0..n).step_by(2) {
            let (ax, az, cx, cz) = (p[i], p[i + 1], p[(i + 2) % n], p[(i + 3) % n]);
            let (ex, ez) = (cx - ax, cz - az);
            let long = match ex * ex + ez * ez {
                0.0 => 1e-12,
                long => long,
            };
            if turn * (ex * (z - az) - ez * (x - ax)) < 0.0 {
                within = false;
            }
            let t = (((x - ax) * ex + (z - az) * ez) / long).max(0.0).min(1.0);
            let (qx, qz) = (ax + ex * t, az + ez * t);
            let d = length([x - qx, z - qz]);
            if d < best {
                let k = 1.0 / long.sqrt();
                (best, b) = (d, (qx, qz, turn * ez * k, -turn * ex * k));
            }
        }
        if within {
            return Edge { within, x: b.0, z: b.1, nx: b.2, nz: b.3 };
        }
        let far = if best == 0.0 { 1.0 } else { best };
        Edge { within, x: b.0, z: b.1, nx: (x - b.0) / far, nz: (z - b.1) / far }
    }
}
struct Edge {
    within: bool,
    x: f64,
    z: f64,
    nx: f64,
    nz: f64,
}

/// The ground as he meets it: its height at a place (what he stands on: the land, a rock's top, a floor), and what he bumps into.
pub struct Ground<'a> {
    pub earth: &'a dyn Fn(f64, f64) -> f64,
    pub blocks: &'a [Solid],
}
impl Ground<'_> {
    /// The underside of the lowest thing over someone whose feet are at `y`, if it hangs over any of the room he takes.
    fn ceiling(&self, x: f64, z: f64, y: f64, room: f64) -> f64 {
        self.blocks.iter().filter_map(|s| s.low.filter(|low| *low > y + DUCK * 0.75 && x > s.x0 - room && x < s.x1 + room && z > s.z0 - room && z < s.z1 + room)).fold(f64::INFINITY, f64::min)
    }
    /// Kept out of what is too high to get up onto and too low to go under: a wall stops him; already within its reach as he was (`from`), he goes
    /// no further into it, and out of it gently, `most` m at a time.
    fn clear(&self, (mut x, mut z): (f64, f64), y: f64, tall: f64, from: (f64, f64), most: f64) -> (f64, f64) {
        for s in self.blocks {
            if s.poly.is_some() {
                (x, z) = clear_of_outline(s, (x, z), y, tall, from, most);
                continue;
            }
            let (nx, nz) = (x.max(s.x0).min(s.x1), z.max(s.z0).min(s.z1));
            if !s.in_way(nz, y, tall, BUMP) {
                continue;
            }
            let (dx, dz) = (x - nx, z - nz);
            let off = length([dx, dz]);
            let was = length([from.0 - from.0.max(s.x0).min(s.x1), from.1 - from.1.max(s.z0).min(s.z1)]);
            let clear = RADIUS.min(was + most);
            if off >= clear {
                continue;
            }
            if off > 1e-6 {
                x += (dx / off) * (clear - off);
                z += (dz / off) * (clear - off);
                continue;
            }
            // (Inside it: out by the nearest side.)
            let mut ways = [(x - s.x0 + RADIUS, -1.0, 0.0), (s.x1 - x + RADIUS, 1.0, 0.0), (s.z1 - z + RADIUS, 0.0, 1.0)];
            ways.sort_by(|a, b| a.0.total_cmp(&b.0));
            let push = most.min(ways[0].0);
            x += ways[0].1 * push;
            z += ways[0].2 * push;
        }
        (x, z)
    }
    /// Whether he would be in something there.
    fn inside(&self, x: f64, z: f64, y: f64, tall: f64) -> bool {
        self.blocks.iter().any(|s| if s.poly.is_some() { s.edge(x, z).within && s.in_way_at(x, z, y, tall, BUMP) } else { x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1 && s.in_way(z, y, tall, BUMP) })
    }
}
/// The same against what has an outline of its own (a rock's: its sides as they are, its top where he meets it).
fn clear_of_outline(s: &Solid, (x, z): (f64, f64), y: f64, tall: f64, from: (f64, f64), most: f64) -> (f64, f64) {
    if !s.in_way_at(x, z, y, tall, BUMP) {
        return up_its_top(s, (x, z), y, from);
    }
    let (e, f) = (s.edge(x, z), s.edge(from.0, from.1));
    let was = if f.within { 0.0 } else { length([from.0 - f.x, from.1 - f.z]) };
    let clear = RADIUS.min(was + most);
    if !e.within {
        let off = length([x - e.x, z - e.z]);
        return if off >= clear { (x, z) } else { (x + e.nx * (clear - off), z + e.nz * (clear - off)) };
    }
    // (Inside it: out by its nearest side, gently.)
    let push = most.min(length([e.x - x, e.z - z]) + RADIUS);
    (x + e.nx * push, z + e.nz * push)
}
/// On something with a top of its own (a rock), going up it: no steeper than he walks, else along its face, as much of his way into it taken out.
fn up_its_top(s: &Solid, (x, z): (f64, f64), y: f64, from: (f64, f64)) -> (f64, f64) {
    let Some(surface) = s.surface.as_ref().filter(|_| s.edge(from.0, from.1).within) else { return (x, z) };
    let (dx, dz) = (x - from.0, z - from.1);
    let d = length([dx, dz]);
    if d < 1e-6 {
        return (x, z);
    }
    let (px, pz) = (x + (dx / d) * AHEAD, z + (dz / d) * AHEAD);
    if !(surface(px, pz) > y + BUMP) {
        return (x, z);
    }
    let e = 0.05;
    let (gx, gz) = (surface(px + e, pz) - surface(px - e, pz), surface(px, pz + e) - surface(px, pz - e));
    let g = length([gx, gz]);
    if !g.is_finite() || g < 1e-6 {
        return from;
    }
    let into = (dx * gx + dz * gz) / g;
    if into > 0.0 { (x - (gx / g) * into, z - (gz / g) * into) } else { (x, z) }
}

/// The turn from one way to another, the short way round.
pub fn turn_to(from: f64, to: f64) -> f64 {
    atan2(sin(to - from), cos(to - from))
}

/// The speed he is asked to go at, and his own a step later: towards what is asked, as fast as his legs can.
fn sped(m: &Mover, (way, asked): ((f64, f64), f64), top: f64, dt: f64) -> ((f64, f64), (f64, f64)) {
    let want = (way.0 * asked * top, way.1 * asked * top);
    // Towards what is asked, as fast as his legs can.
    let (ax, az) = (want.0 - m.vx, want.1 - m.vz);
    let gap = length([ax, az]);
    let along = want.0 * m.vx + want.1 * m.vz;
    let fast = length([m.vx, m.vz]);
    let legs = if asked == 0.0 { MOVES.stop } else if along < -0.01 { MOVES.back } else if fast > top + 0.1 { MOVES.stop } else { MOVES.start };
    // (Both feet off the ground in a stride, he goes on as he went.)
    let pushes = if m.legs.is_some_and(|l| !l.1) { FLIES } else { 1.0 };
    let most = if m.grounded { legs * pushes } else if asked > 0.0 { MOVES.air } else { 0.0 } * dt;
    let mut k = if gap > most { most / gap } else { 1.0 };
    // (It is his feet that move him: he gets only so far ahead of what his legs do.)
    if let Some((l, _)) = m.legs.filter(|_| m.grounded) {
        let off = |s: f64| length([m.vx + ax * s - l[0], m.vz + az * s - l[1]]);
        let far = LEAD.max(off(0.0));
        for _ in 0..6 {
            if off(k) <= far {
                break;
            }
            k *= 0.6;
        }
    }
    (want, (m.vx + ax * k, m.vz + az * k))
}
/// He faces the way he is asked to go; along what holds him (`slid`), mostly the way he really goes.
fn faced(facing: f64, way: (f64, f64), (vx, vz, speed): (f64, f64, f64), slid: bool, grounded: bool, dt: f64) -> f64 {
    let slides = if slid { ((speed - 0.4).max(0.0) / 0.8).min(1.0) * 0.75 } else { 0.0 };
    let aim = if slides > 0.0 { (way.0 * (1.0 - slides) + (vx / speed) * slides, way.1 * (1.0 - slides) + (vz / speed) * slides) } else { way };
    let turn = turn_to(facing, atan2(aim.0, aim.1));
    let by = (turn.abs() * (1.0 - exp(-TURN_EASE * dt))).min(if grounded { MOVES.turn } else { MOVES.turn / 2.0 } * dt);
    turn_to(0.0, facing + if turn > 0.0 { by } else if turn < 0.0 { -by } else { 0.0 })
}

fn tick(m: &Mover, input: &Input, g: &Ground<'_>, dt: f64, gravity: f64) -> Mover {
    let asked = length([input.x, input.z]).min(1.0);
    let way = if asked > 0.0 { (input.x / length([input.x, input.z]), input.z / length([input.x, input.z])) } else { (0.0, 0.0) };
    // (Under something low he stays down until he is clear of it; upright, it stops him.)
    let low = g.ceiling(m.x, m.z, m.y, if m.crouched { RADIUS + 0.01 } else { RADIUS - 0.03 }) < m.y + TALL;
    let crouched = m.grounded && (input.crouch || low);
    let top = if crouched {
        MOVES.crouch
    } else {
        match input.pace {
            Pace::Walk => MOVES.walk,
            Pace::Run => MOVES.run,
            Pace::Sprint => MOVES.sprint,
        }
    };
    let (want, (mut vx, mut vz)) = sped(m, (way, asked), top, dt);
    let free = (m.x + vx * dt, m.z + vz * dt);
    let tall = if crouched { DUCK } else { TALL };
    // A wall stops him at once; one he drops beside pushes him clear of it as he falls.
    let mut at = g.clear(free, m.y, tall, (m.x, m.z), PUSH * dt);
    // (Pushed from two sides, he stays where he was rather than go into a wall.)
    if g.inside(at.0, at.1, m.y, tall) && !g.inside(m.x, m.z, m.y, tall) {
        at = (m.x, m.z);
    }
    let (mut y, mut vy, mut grounded, mut leap) = (m.y, m.vy, m.grounded, m.leap);
    let mut landed = (m.landed - 12.0 * dt).max(0.0);
    let mut wish = if input.jump && !m.held { EARLY } else { (m.wish - dt).max(0.0) };
    let mut off = if grounded { 0.0 } else { m.off + dt };
    let mut wind = (m.wind - dt).max(0.0);
    let mut up = m.wind > 0.0 && wind == 0.0;
    if wish > 0.0 && off < LATE && m.wind == 0.0 && !low {
        // His knees bend; just after an edge, they don't.
        wish = 0.0;
        if grounded && MOVES.wind > 0.0 {
            wind = MOVES.wind;
        } else {
            up = true;
        }
    }
    if up {
        (vy, grounded, leap, wish, off) = (MOVES.jump, false, true, 0.0, LATE);
    }
    if !input.jump {
        leap = false;
    }
    let under = (g.earth)(at.0, at.1);
    if grounded {
        // (Risen onto what is higher than `EASED`, not at once.)
        if under > y + EASED {
            y = under.min(y + RISE * dt);
        } else if under >= y - STEP {
            y = under;
        } else {
            grounded = false;
        }
    }
    if !grounded {
        vy -= gravity * G * dt * if vy > 0.0 && !leap { MOVES.cut } else { 1.0 };
        y += vy * dt;
        let over = g.ceiling(at.0, at.1, m.y, RADIUS * 0.8);
        if vy > 0.0 && y + TALL > over {
            y = m.y.max(over - TALL);
            vy = 0.0;
        }
        let floor = (g.earth)(at.0, at.1);
        if y <= floor && vy <= 1.0 {
            (y, landed, vy, grounded, leap) = (floor, (-vy).max(0.0), 0.0, true, false);
        }
    }
    // What stopped him takes his speed that way: he doesn't walk on the spot.
    let own = |v: f64, gone: f64| if (gone - v * dt).abs() > 1e-7 && gone.abs() < v.abs().max(MOVES.sprint) * dt { gone / dt } else { v };
    let held = (at.0 - free.0).abs() + (at.1 - free.1).abs() > 1e-7;
    let fastest = length([vx, vz]).max(MOVES.run);
    vx = own(vx, at.0 - m.x);
    vz = own(vz, at.1 - m.z);
    // (Never faster than he went, or runs.)
    let pushed = length([vx, vz]);
    if pushed > fastest {
        (vx, vz) = ((vx * fastest) / pushed, (vz * fastest) / pushed);
    }
    let speed = pushed.min(fastest);
    if asked == 0.0 && speed < 0.02 {
        (vx, vz) = (0.0, 0.0);
    }
    let facing = if asked > 0.0 { faced(m.facing, way, (vx, vz, speed), held && grounded, grounded, dt) } else { m.facing };
    Mover { x: at.0, y, z: at.1, vx, vy, vz, facing, grounded, landed, crouched: crouched && grounded, leap, held: input.jump, wish, off, wind: if grounded || wind > 0.0 { wind } else { 0.0 }, go: [want.0, want.1], legs: m.legs }
}

/// Him `seconds` later, asked `input` meanwhile; `gravity`: the planet's, in Earth's.
pub fn moved(m: &Mover, input: &Input, g: &Ground<'_>, seconds: f64, gravity: f64) -> Mover {
    let n = (seconds / TICK).ceil().max(1.0) as usize;
    (0..n).fold(*m, |m, _| tick(&m, input, g, seconds / n as f64, gravity))
}
