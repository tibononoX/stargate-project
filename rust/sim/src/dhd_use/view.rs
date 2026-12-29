//! The DHD on the view (today's `dhdUse.ts`, what it sees): the way seen at a point of the view and which part of the DHD lies there; where a place
//! of the world is on the view; the eye over its dial; where the address book goes beside it (with today's `dhd/view.ts` `bookIn`). Sines, cosines
//! and arcs are taken: V8's and ours may differ in a last place.
use std::f64::consts::PI;

use base::sums::{atan2, cos, length, power, round, sin, sqrt};
use forms::dhd::layout::{DhdKey, HEAD, KEY_HEIGHT, Ring, Step, around, dial_height};
use forms::dhd::mesh::{DIAL_FOOT_R, DIAL_FOOT_Y, DOME_BASE, DOME_RISE, STANDS};
use forms::dhd::place::{DhdPlace, head_outline, to_head, to_world};
use forms::dhd::told::Spot;

type V3 = [f64; 3];

/// The view's size, px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}
/// The eye as the camera has it: `level`, how far down the view what it looks straight at is (0 its top, 1 its foot); `roll`, its up leaning to
/// its right (none: 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub level: f64,
    pub roll: f64,
}

/// JavaScript's `Math.min` and `Math.max`: no number if either is none, -0 under 0.
fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}
fn most(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == b && a.is_sign_positive()) {
        a
    } else {
        b
    }
}

/// The way seen at a point of the view (px from its top left corner), one metre ahead; `focal`: px a metre, a metre off.
pub fn way_at(eye: &Eye, focal: f64, size: Size, x: f64, y: f64) -> V3 {
    let (cr, sr) = (cos(eye.roll), sin(eye.roll));
    let (across, up) = ((x - size.w / 2.0) / focal, (eye.level * size.h - y) / focal);
    let (a, b) = (across * cr + up * sr, up * cr - across * sr);
    let (c, s) = (cos(eye.pitch), sin(eye.pitch));
    let (ca, sa) = (cos(eye.yaw), sin(eye.yaw));
    // (Its right, its up, what is behind it.)
    [ca * a - sa * s * b - sa * c, c * b - s, -sa * a - ca * s * b - ca * c]
}

const TURN: f64 = 2.0 * PI;
/// The dome's round top as a ball: how much taller it is made.
const ROUND: f64 = HEAD.dome / DOME_RISE;
/// Over the dome's collar, as the 2D panel's red button goes.
const COLLAR: f64 = HEAD.inner.y0 + 0.02;

/// Which part of the DHD standing there is at a point of the view. No press falls between two keys of a ring: each takes its whole share.
pub fn part_at(eye: &Eye, focal: f64, size: Size, place: &DhdPlace, keys: &[DhdKey], x: f64, y: f64) -> Option<Spot> {
    part_on([eye.x, eye.y, eye.z], way_at(eye, focal, size, x, y), place, keys)
}
/// Which part of it a way from an eye there comes to first (both in its land's frame).
pub fn part_on(eye: V3, way: V3, place: &DhdPlace, keys: &[DhdKey]) -> Option<Spot> {
    let from = to_head(place.turn, [eye[0] - place.x, eye[1] - place.y - STANDS, eye[2] - place.z]);
    let way = to_head(place.turn, way);
    // (Only from above its dial.)
    if way[1] > -1e-4 || from[1] < HEAD.inner.y0 {
        return None;
    }
    let at = |t: f64| -> V3 { [from[0] + t * way[0], from[1] + t * way[1], from[2] + t * way[2]] };
    let (mut found, mut near) = (None, f64::INFINITY);
    let over = (COLLAR - from[1]) / way[1];
    let [cx, _, cz] = at(over);
    if length([cx, cz]) <= HEAD.collar {
        (found, near) = (Some(Spot::Dome), over);
    }
    // The dome, over its collar: where the way goes into it.
    let (oy, wy) = ((from[1] - DOME_BASE) * ROUND, way[1] * ROUND);
    let a = power(way[0], 2.0) + power(wy, 2.0) + power(way[2], 2.0);
    let b = from[0] * way[0] + oy * wy + from[2] * way[2];
    let d = b * b - a * (power(from[0], 2.0) + power(oy, 2.0) + power(from[2], 2.0) - power(HEAD.dome, 2.0));
    if d >= 0.0 {
        let t = (-b - sqrt(d)) / a;
        if t > 0.0 && t < near && at(t)[1] >= DOME_BASE {
            (found, near) = (Some(Spot::Dome), t);
        }
    }
    for ring in [Ring::Inner, Ring::Outer] {
        let step = HEAD.of(ring);
        // (The rings slope a little: the height looked for again where the way comes to it, four times over.)
        let (mut t, mut r) = (0.0, (step.r0 + step.r1) / 2.0);
        for _ in 0..4 {
            t = (dial_height(ring, least(step.r1, most(step.r0, r))) + KEY_HEIGHT - from[1]) / way[1];
            let [px, _, pz] = at(t);
            r = length([px, pz]);
        }
        // (`continue` where any of these holds, as today's: what is no number goes on.)
        if t <= 0.0 || t >= near || r < step.r0 || r > step.r1 {
            continue;
        }
        let [px, _, pz] = at(t);
        let angle = atan2(-px, pz);
        let on = |key: &DhdKey| key.ring == ring && ((((angle - key.angle) % TURN) + 1.5 * TURN) % TURN - TURN / 2.0).abs() <= key.half + 1e-9;
        if let Some(k) = keys.iter().position(on) {
            (found, near) = (Some(Spot::Key(k)), t);
        }
    }
    found
}

/// What a part of it stands in, in its own frame (`to_head`), told round its middle: from how far round (radians, from `middle`), how high and how far out, to how far; how much higher it is a
/// metre farther out; its middle's way round. A key above the gaps beside it, the dome above its collar. None: no such key.
pub fn outline_of(part: Spot, keys: &[DhdKey]) -> Option<([V3; 2], f64, f64)> {
    let Spot::Key(k) = part else {
        return Some(([[-4.0, DOME_BASE + 0.002, -1.0], [4.0, DOME_BASE + DOME_RISE + 0.02, HEAD.dome + 0.004]], 0.0, 0.0));
    };
    let key = keys.get(k)?;
    let (ring, Step { r0, r1, y0, y1 }) = (key.ring, HEAD.of(key.ring));
    let low = dial_height(ring, r0) + 0.35 * KEY_HEIGHT;
    Some(([[-key.half, low, r0], [key.half, low + 3.0 * KEY_HEIGHT, r1]], (y1 - y0) / (r1 - r0), key.angle))
}

/// How far round (to the left) and down a way goes, from where an eye looks (its yaw, its pitch), radians.
pub fn aside_of(yaw: f64, pitch: f64, way: V3) -> [f64; 2] {
    let round = atan2(-way[0], -way[2]) - yaw;
    [atan2(sin(round), cos(round)), atan2(-way[1], length([way[0], way[2]])) - pitch]
}

/// Where the camera goes over the dial: so far over the level from its middle (radians), so far from it (m), so far round from its front (radians,
/// to its right); how much of the view's height the dial takes, how much is left under it; how long it takes to go there, s.
pub const DIAL_UP: f64 = 0.35;
pub const DIAL_FAR: f64 = 1.35;
pub const DIAL_ROUND: f64 = -0.6;
pub const DIAL_TALL: f64 = 0.46;
pub const DIAL_UNDER: f64 = 0.05;
pub const DIAL_TAKES: f64 = 0.75;
/// The dial's middle, a little over the dish: what it looks at.
const MIDDLE: V3 = [0.0, 0.06, 0.0];
/// Its outline: its foot, its keys' outer edge, its dome's top.
fn outline() -> Vec<V3> {
    let rings = [(DIAL_FOOT_R, DIAL_FOOT_Y), (HEAD.outer.r1, HEAD.outer.y1 + KEY_HEIGHT)];
    let round = (0..48).flat_map(|i| {
        rings.map(|(r, y)| {
            let [x, z] = around(r, (f64::from(i) / 48.0) * TURN);
            [x, y, z]
        })
    });
    round.chain([[0.0, DOME_BASE + DOME_RISE, 0.0]]).collect()
}

/// Where a place of the world is on the view, px.
pub fn seen_at(eye: &Eye, focal: f64, size: Size, [x, y, z]: V3) -> [f64; 2] {
    let (dx, dy, dz) = (x - eye.x, y - eye.y, z - eye.z);
    let (c, s) = (cos(eye.pitch), sin(eye.pitch));
    let (ca, sa) = (cos(eye.yaw), sin(eye.yaw));
    let far = -(sa * c * dx + s * dy + ca * c * dz);
    let (a, b) = ((ca * dx - sa * dz) / far, (-sa * s * dx + c * dy - ca * s * dz) / far);
    let (cr, sr) = (cos(eye.roll), sin(eye.roll));
    [size.w / 2.0 + focal * (a * cr - b * sr), eye.level * size.h - focal * (b * cr + a * sr)]
}

/// The box on the view that some places of the DHD's take, px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}
fn box_of(eye: &Eye, focal: f64, size: Size, place: &DhdPlace, points: &[V3]) -> Box {
    let mut b = Box { x0: f64::INFINITY, x1: f64::NEG_INFINITY, y0: f64::INFINITY, y1: f64::NEG_INFINITY };
    for p in points {
        let [x, y] = seen_at(eye, focal, size, to_world(place, *p));
        b = Box { x0: least(b.x0, x), x1: most(b.x1, x), y0: least(b.y0, y), y1: most(b.y1, y) };
    }
    b
}

/// A window narrower than this is a phone's, px (today's `dhd/view.ts`).
pub const PHONE: f64 = 650.0;
/// The address book: its width at least and at most, the air round it at least and at most, px; what it takes at least.
const BOOK_LEAST: f64 = 210.0;
const BOOK_MOST: f64 = 1100.0;
const BOOK_AIR: [f64; 2] = [10.0, 36.0];
pub const BESIDE: f64 = BOOK_LEAST + 2.0 * BOOK_AIR[0];
/// Where the address book goes in the `free` px on the left: its left, its width, the air round it (today's `bookIn`, no menu beside it).
fn book_in(free: f64) -> [f64; 3] {
    let air = round(least(BOOK_AIR[1], most(BOOK_AIR[0], 0.04 * free)));
    let width = least(BOOK_MOST, free.floor() - 2.0 * air);
    [free.floor() - air - width, width, air]
}

/// The eye over the dial, its `focal` (px a metre, a metre off), and the box the dial takes there, px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Over {
    pub eye: Eye,
    pub focal: f64,
    pub dial: Box,
}
/// The eye over the dial of the DHD standing there, in a view so big, room left on its left for the address book (but on a phone).
pub fn over_dial(place: &DhdPlace, size: Size) -> Over {
    let [x, y, z] = to_world(place, MIDDLE);
    let yaw = place.turn + DIAL_ROUND;
    let c = cos(DIAL_UP) * DIAL_FAR;
    let eye = Eye { x: x + sin(yaw) * c, y: y + sin(DIAL_UP) * DIAL_FAR, z: z + cos(yaw) * c, pitch: DIAL_UP, yaw, level: 0.0, roll: 0.0 };
    let outline = outline();
    let unit = box_of(&eye, 1.0, Size { w: 0.0, h: 0.0 }, place, &outline);
    let wide = (size.w / 2.0 - (if size.w < PHONE { 4.0 } else { BESIDE })) / most(-unit.x0, unit.x1);
    let focal = least((DIAL_TALL * size.h) / (unit.y1 - unit.y0), wide);
    let there = Eye { level: 1.0 - DIAL_UNDER - (unit.y1 * focal) / size.h, ..eye };
    Over { eye: there, focal, dial: box_of(&there, focal, size, place, &outline) }
}

/// How far down the view the address book begins, beside the dial and down to its foot.
const BOOK: f64 = 0.3;
/// A place on the view, px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub left: f64,
    pub width: f64,
    pub top: f64,
    pub height: f64,
}
/// Where the address book goes: on the DHD's left, clear of its rim where there is room, else of its dial; none: a phone.
pub fn book_beside(place: &DhdPlace, size: Size) -> Option<Place> {
    if size.w < PHONE {
        return None;
    }
    let Over { eye, focal, dial } = over_dial(place, size);
    let [left, width, _] = book_in(most(BESIDE, least(dial.x0, box_of(&eye, focal, size, place, &head_outline()).x0)));
    let top = round(least(dial.y0, BOOK * size.h));
    Some(Place { left, width, top, height: round(dial.y1) - top })
}
/// Where it goes opened by its key, wherever one is: the same place; on a phone, over the view.
pub fn book_aside(place: &DhdPlace, size: Size) -> Place {
    book_beside(place, size).unwrap_or_else(|| Place { left: 8.0, width: least(300.0, size.w - 16.0), top: round(BOOK * size.h), height: round(0.6 * size.h) })
}

/// The eye on its way from one place to another (0 the first, 1 the second), turning the short way round.
pub fn between(a: &Eye, b: &Eye, k: f64) -> Eye {
    let go = |from: f64, to: f64| from + (to - from) * k;
    let turn = atan2(sin(b.yaw - a.yaw), cos(b.yaw - a.yaw));
    Eye { x: go(a.x, b.x), y: go(a.y, b.y), z: go(a.z, b.z), pitch: go(a.pitch, b.pitch), yaw: a.yaw + turn * k, level: go(a.level, b.level), roll: go(a.roll, b.roll) }
}
