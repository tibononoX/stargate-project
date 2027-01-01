//! What stops the jumper: the ground where it goes into it faster than its legs hold it (`grounded`); besides the ground (ticket 138), trunks, rocks, the gate's ring and its DHD, met by balls along its hull. It is put back out of
//! what it went into and loses the way it went into it, a little given back; along it, it slides on. Its turn is left to it. Pure.
use base::sums::length;

use crate::craft::Shape;
use crate::ship::{Body, V3, add, dot, matrix_of, out_of};

/// It is looked at every so far on its way in a beat, m, at the most: less than a ball reaches, so that nothing is gone through between two looks.
const LOOKS: f64 = 0.5;
/// How much of what it went in by it is given back, and at the most, m/s; how far it is put back in a look, m, at the most.
const BACK: f64 = 0.15;
const BACK_MOST: f64 = 3.0;
const OUT: f64 = 0.55;
/// Deeper in something than this as a beat begins, m, it was put there (come back, a world made round it): that holds it no more till it is out.
const PUT: f64 = 0.7;
/// So many things at the most may touch it in a beat.
const NEAR: usize = 16;

/// Something hard, on the chart, m: a post from its foot up (a trunk, a DHD); one that hangs in the air, met from below too (a part of another ship's hull); a rock (a ball stretched up: its middle, how far it reaches round and up);
/// a ring stood up (its middle, the way through it, its inner and outer radii, how thick it is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hard {
    Post { foot: V3, high: f64, wide: f64 },
    Hung { foot: V3, high: f64, wide: f64 },
    Rock { middle: V3, wide: f64, high: f64 },
    Ring { middle: V3, way: V3, radii: [f64; 2], thick: f64 },
}
/// So far along a way (made one long) and how far that was; none for next to nothing.
fn told(v: V3) -> Option<(V3, f64)> {
    let long = length(v);
    (long > 1e-9).then(|| (v.map(|c| c / long), long))
}
impl Hard {
    /// Whether it may be touched from within so far of there.
    fn within(&self, at: V3, far: f64) -> bool {
        let (middle, wide) = match *self {
            Hard::Post { foot, wide, .. } | Hard::Hung { foot, wide, .. } => (foot, wide),
            Hard::Rock { middle, wide, .. } => (middle, wide),
            Hard::Ring { middle, radii, thick, .. } => (middle, radii[1] + thick),
        };
        (at[0] - middle[0]).hypot(at[2] - middle[2]) < far + wide
    }
    /// How far a ball there is in it, m, and the way out; none: it does not touch it.
    fn holds(&self, at: V3, ball: f64) -> Option<(V3, f64)> {
        match *self {
            Hard::Post { foot, high, wide } | Hard::Hung { foot, high, wide } => {
                let d = add(at, foot, -1.0);
                if d[1] < 0.0 && matches!(self, Hard::Post { .. }) {
                    return None;
                }
                let off = length([d[0], 0.0, d[2]]);
                // (The nearest of it: on its axis' level if beside it, on its top if over it, on its underside if under it.)
                let up = (d[1] - high).max(0.0) + d[1].min(0.0);
                let near = if off > wide { [d[0] * (1.0 - wide / off), up, d[2] * (1.0 - wide / off)] } else { [0.0, up, 0.0] };
                match told(near) {
                    Some((way, far)) => (far < ball).then_some((way, ball - far)),
                    None => {
                        let (way, off) = told([d[0], 0.0, d[2]]).unwrap_or(([1.0, 0.0, 0.0], 0.0));
                        Some((way, ball + wide - off))
                    }
                }
            }
            Hard::Rock { middle, wide, high } => {
                let d = add(at, middle, -1.0);
                let (w, h) = (wide + ball, high + ball);
                let share = length([d[0] / w, d[1] / h, d[2] / w]);
                if share >= 1.0 {
                    return None;
                }
                let (way, _) = told([d[0] / (w * w), d[1] / (h * h), d[2] / (w * w)]).unwrap_or(([0.0, 1.0, 0.0], 0.0));
                // (As far as its side is along the way from its middle, seen square to it.)
                let deep = if share > 1e-6 { dot(d, way).abs() * (1.0 / share - 1.0) } else { w.min(h) };
                Some((way, deep))
            }
            Hard::Ring { middle, way, radii: [inner, outer], thick } => {
                let d = add(at, middle, -1.0);
                let along = dot(d, way);
                let across = add(d, way, -along);
                let (out, off) = told(across)?;
                let (r, a) = (off - off.clamp(inner, outer), along - along.clamp(-0.5 * thick, 0.5 * thick));
                match told([r, a, 0.0]) {
                    Some((v, far)) => (far < ball).then(|| (add(out.map(|c| c * v[0]), way, v[1]), ball - far)),
                    None => Some((way.map(|c| c * along.signum()), ball + 0.5 * thick - along.abs())),
                }
            }
        }
    }
}
/// The deepest any of its balls is in anything there: the way out, how far.
fn deepest(at: V3, (shape, turn): (&Shape, &[f64; 9]), hard: &[Hard]) -> Option<(V3, f64)> {
    let mut worst: Option<(V3, f64)> = None;
    for middle in shape.balls {
        let ball = add(at, out_of(turn, middle), 1.0);
        for (way, deep) in hard.iter().filter_map(|h| h.holds(ball, shape.ball)) {
            if worst.is_none_or(|w| deep > w.1) {
                worst = Some((way, deep));
            }
        }
    }
    worst
}
/// Its belly deeper in the ground than its legs ever give, m, it went into it; the ground's slope is read over so much, m; how much of what it went in by is
/// lost along the ground too.
const DEEP: f64 = 0.6;
const SLOPE: f64 = 1.5;
const SCRAPES: f64 = 0.4;
/// It flown, or fallen, into the ground, faster than its legs stop it (`ship`, whose ground only pushes up): it is put back on it and loses the way it went
/// into it, some of the rest with it, and slides on along it; how fast it struck, m/s (0: it did not).
pub fn grounded(now: &Body, ground: &dyn Fn(f64, f64) -> f64) -> (Body, f64) {
    let (mut b, turn) = (*now, matrix_of(now.q));
    let deep = |foot: &V3| {
        let p = add(now.at, out_of(&turn, *foot), 1.0);
        (ground(p[0], p[2]) - p[1], p)
    };
    let Some((sunk, [x, _, z])) = now.shape().feet.iter().map(deep).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|d| d.0 > DEEP && !now.asleep) else { return (b, 0.0) };
    let rises = [ground(x + SLOPE, z) - ground(x - SLOPE, z), ground(x, z + SLOPE) - ground(x, z - SLOPE)].map(|r| r / (2.0 * SLOPE));
    let way = told([-rises[0], 1.0, -rises[1]]).map_or([0.0, 1.0, 0.0], |t| t.0);
    b.at[1] += sunk;
    let into = -dot(b.v, way);
    if into <= 0.0 {
        return (b, 0.0);
    }
    let along = add(b.v, way, into);
    let left = told(along).map_or(0.0, |(_, fast)| (1.0 - SCRAPES * into / fast).max(0.0));
    b.v = add(along.map(|c| c * left), way, (BACK * into).min(BACK_MOST));
    b.ahead = 0.0;
    (b, into)
}
/// A beat of it gone from `was` to `now`, met by what is hard: where it is then, and how fast it struck, m/s (0: nothing).
pub fn struck(was: V3, now: &Body, hard: &[Hard]) -> (Body, f64) {
    let mut b = *now;
    if hard.is_empty() || now.asleep {
        return (b, 0.0);
    }
    let (shape, turn) = (now.shape(), matrix_of(now.q));
    let whole = add(now.at, was, -1.0);
    let (mut near, mut n) = ([hard[0]; NEAR], 0);
    for h in hard.iter().filter(|h| h.within(was, shape.hull + length(whole))) {
        if n < NEAR && deepest(was, (shape, &turn), core::slice::from_ref(h)).is_none_or(|d| d.1 < PUT) {
            near[n] = *h;
            n += 1;
        }
    }
    let hard = &near[..n];
    if n == 0 {
        return (b, 0.0);
    }
    let looks = (length(whole) / LOOKS).ceil().clamp(1.0, 64.0);
    let (mut step, mut at, mut hit) = (whole.map(|c| c / looks), was, 0.0_f64);
    let mut met = false;
    for _ in 0..looks as u32 {
        at = add(at, step, 1.0);
        for _ in 0..3 {
            let Some((way, deep)) = deepest(at, (shape, &turn), hard) else { break };
            met = true;
            at = add(at, way, deep.min(OUT));
            let (into, on) = (-dot(b.v, way), -dot(step, way));
            if into > 0.0 {
                hit = hit.max(into);
                b.v = add(b.v, way, into + (into * BACK).min(BACK_MOST));
            }
            step = add(step, way, on.max(0.0));
        }
    }
    if met {
        b.at = at;
        // (No faster than it went, all put back: held against a trunk by its drive, it stays put, and its glass tells 0.)
        let (goes, most) = (length(b.v), length(now.v) * length(add(at, was, -1.0)) / length(whole).max(1e-9));
        if goes > most {
            b.v = b.v.map(|c| c * most / goes);
        }
        // (Its way turned at once: what it remembers of the land ahead lies elsewhere from it.)
        if let Some(l) = &mut b.floor {
            l.gone(now.v, b.v, 0.0);
        }
    }
    (b, hit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beat::BEAT;

    /// Flown its nose first at so many m/s along z from there, nothing asked of it: where it is after some seconds, and how hard it struck.
    fn thrown(from: V3, v: f64, seconds: f64, hard: &[Hard]) -> (Body, f64) {
        let (mut b, mut hit) = (Body { asleep: false, touching: false, v: [0.0, 0.0, v], ..Body::parked(from, 0.0) }, 0.0_f64);
        b.at = from;
        for _ in 0..(seconds / BEAT) as u32 {
            let was = b.at;
            b.at = add(b.at, b.v, BEAT);
            let (next, struck) = struck(was, &b, hard);
            (b, hit) = (next, hit.max(struck));
            assert!(deepest(b.at, (b.shape(), &matrix_of(b.q)), hard).is_none_or(|d| d.1 < 0.02), "in it at {:?}", b.at);
        }
        (b, hit)
    }
    const TRUNK: Hard = Hard::Post { foot: [0.0, 0.0, 30.0], high: 20.0, wide: 0.5 };
    const RING: Hard = Hard::Ring { middle: [0.0, 5.0, 30.0], way: [0.0, 0.0, 1.0], radii: [2.65, 3.4], thick: 0.7 };

    /// At a walk, at 50 m/s and as fast as it goes, it stops against a big trunk, a rock and the gate's ring, a little thrown back.
    #[test]
    fn it_stops_against_what_is_hard() {
        let rock = Hard::Rock { middle: [0.0, 0.0, 30.0], wide: 3.0, high: 5.0 };
        for v in [1.5, 50.0, 280.0] {
            for (name, y, hard) in [("a trunk", 4.0, TRUNK), ("a rock", 1.0, rock), ("the ring's side", 1.0, RING)] {
                let (b, hit) = thrown([0.0, y, 0.0], v, 40.0 / v, &[hard]);
                println!("{name} at {v} m/s: struck at {hit:.1}, then at {:.2} m, {:.2} m/s along", b.at[2], b.v[2]);
                assert!(b.at[2] < 27.0 && b.v[2] < 0.05 * v && hit > 0.5 * v, "{name} at {v}");
            }
        }
    }
    /// Through the ring's middle it goes with nothing in its way, half a metre off it too; beside a trunk as well.
    #[test]
    fn it_goes_through_the_ring() {
        for (x, y) in [(0.0, 4.0), (0.5, 4.0), (0.0, 3.6), (0.0, 4.4)] {
            let (b, hit) = thrown([x, y, 0.0], 50.0, 1.2, &[RING]);
            assert!(hit == 0.0 && (b.at[2] - 60.0).abs() < 0.5, "{x} {y}: {hit}");
        }
        assert_eq!(thrown([2.5, 4.0, 0.0], 50.0, 1.0, &[TRUNK]).1, 0.0, "beside the trunk");
    }
    /// Its drive pushing it on against a trunk, dead ahead of it or a little aside: it stays put, and goes as good as nowhere by its own word.
    #[test]
    fn held_against_a_trunk_it_goes_nowhere() {
        for x in [0.0, 0.2] {
            let mut b = Body { asleep: false, touching: false, v: [0.0, 0.0, 20.0], ..Body::parked([x, 4.0, 22.0], 0.0) };
            let (mut from, mut most) = (0.0, 0.0_f64);
            for k in 0..720 {
                let was = b.at;
                // (12 g, all its drive bears: on ahead, and against what throws it aside.)
                b.v[2] += 118.0 * BEAT;
                b.v[0] -= b.v[0].clamp(-118.0 * BEAT, 118.0 * BEAT);
                b.at = add(b.at, b.v, BEAT);
                b = struck(was, &b, &[TRUNK]).0;
                if k == 240 {
                    from = b.at[2];
                } else if k > 240 && x == 0.0 {
                    most = most.max(length(b.v));
                }
            }
            println!("{x} m aside: from {from:.2} m along to {:.2}, {:.2} aside; {most:.2} m/s told at the most", b.at[2], b.at[0]);
            assert!(x > 0.0 || (b.at[2] - from).abs() < 0.1 && most < 0.5, "it goes on, by its own word: {most} m/s");
        }
    }
    /// Risen under what hangs in the air it stops below it, however hard it pushes on; from over it and from aside it is met as a post is; a trunk's foot stops nothing.
    #[test]
    fn it_does_not_rise_through_what_hangs_over_it() {
        let hung = Hard::Hung { foot: [0.0, 12.0, 0.0], high: 3.0, wide: 1.5 };
        let rises = |hard: Hard| {
            let mut b = Body { asleep: false, touching: false, ..Body::parked([0.0, 4.0, 0.0], 0.0) };
            for _ in 0..1200 {
                let was = b.at;
                b.v = [0.0, 6.0, 0.0];
                b.at = add(b.at, b.v, BEAT);
                b = struck(was, &b, &[hard]).0;
            }
            b.at[1]
        };
        let (under, through) = (rises(hung), rises(Hard::Post { foot: [0.0, 12.0, 0.0], high: 3.0, wide: 1.5 }));
        println!("risen from 4 m to {under:.2} under it, to {through:.2} through a post");
        assert!(under < 12.0 && through > 20.0, "{under} {through}");
        let (b, hit) = thrown([0.0, 13.0, -20.0], 10.0, 4.0, &[hung]);
        assert!(b.at[2] < 0.0 && hit > 5.0, "from aside: {:?}, struck at {hit}", b.at);
    }
    /// Struck aside, it slides on along it; over a post's top it stands off it; put in something, it is not held there: it comes out of it, pushed aside once nearly out.
    #[test]
    fn it_slides_on() {
        let (b, hit) = thrown([2.0, 4.0, 0.0], 20.0, 3.0, &[TRUNK]);
        assert!(b.at[2] > 35.0 && b.at[0] > 2.2 && hit < 15.0, "past it: {:?}, struck at {hit}", b.at);
        let mut b = Body { asleep: false, v: [0.0, 0.0, 5.0], ..Body::parked([0.3, 4.0, 30.0], 0.0) };
        for _ in 0..240 {
            let was = b.at;
            b.at = add(b.at, b.v, BEAT);
            b = struck(was, &b, &[TRUNK]).0;
        }
        assert!(deepest(b.at, (b.shape(), &matrix_of(b.q)), &[TRUNK]).is_none_or(|d| d.1 < 0.02), "out of it: {:?}, {:?}", b.at, b.v);
    }
}
