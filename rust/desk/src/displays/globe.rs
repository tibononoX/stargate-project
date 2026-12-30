//! REFERENCE BODY, in space: the body that holds it (the owner, 2026-12-27: "Reference Body"), the world it is by as a ball, its own land and seas on it, turned so that what is under the
//! jumper is what is seen outside, its night its own; another, its sun too, as it looks in small, as small beside the way as it is; the jumper's
//! path over it to the same scale, where it comes down or once round; a look ahead along it (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/
//! 06-the-displays.md, step 5; the mockup's `globe`). The path is on this small world alone, never on the glass (the owner, 2026-12-23).
use core::fmt::Write;

use super::hand::{Hand, Kind, Look, P2, mix};
use super::small::{Ball, Room, Small, V3, World};
use super::under::{AT, Below, Facts, crossed, tall};
use super::{Told, come_all};
use crate::hud_in_orbit::By;
use crate::hud_orbit::{POINTS, Path};
use crate::hud_painter::{AMBER, GOLD, GREEN, WHITE, Words};
use crate::hud_signs::Sign;
use crate::hud_space::time;

/// The least a path that comes down is seen from its side by, radians of the ball.
const NEAR: f64 = 0.7;
/// The least a body's ball is drawn, points.
const LEAST: f64 = 4.0;
/// Its path: how wide, points; so many places of it, one between each two it is reckoned at; how much of it is seen through the ball; from how far off its corner's sides it
/// goes, points.
const LINE: f64 = 2.5;
const PLACES: usize = 2 * POINTS - 1;
const BEHIND: f64 = 0.26;
const FADES: f64 = 34.0;
/// How much of the way out to the jumper is up on the picture, seen from near.
const ABOVE: f64 = 0.80;
/// One that leaves is seen till so many times as far as it is.
const LEAVES: f64 = 1.7;
/// Where on its corner of the window its lines are drawn, points: left, top, right, bottom.
const CLIP: [f64; 4] = [AT[0] + 4.0, AT[1] - 40.0, AT[0] + 476.0, AT[1] + 248.0];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|v| v / l)
}
fn all(p: [(V3, f64); 3]) -> V3 {
    core::array::from_fn(|k| p.iter().map(|(v, s)| v[k] * s).sum())
}

/// How the ball is held: the world's three ways at the jumper (out, the way it goes, their side), and where each is on the picture (right, up, to the eye).
struct Held {
    world: [V3; 3],
    seen: [V3; 3],
    at: P2,
    r: f64,
    /// How large the ball is drawn: never next to nothing.
    ball: f64,
    radius: f64,
    /// Which seat it is seen from (`Sheet::side`).
    side: f64,
}
impl Held {
    /// A way of the world, as the picture has it.
    fn way(&self, w: V3) -> V3 {
        all([0, 1, 2].map(|k| (self.seen[k], dot(self.world[k], w))))
    }
    /// Where a place is (m from the world's middle), points of the sheet; whether the ball is not before it.
    fn put(&self, p: V3) -> (P2, bool) {
        let q = self.way(p).map(|v| v * self.r / self.radius);
        (Small::from(self.side, Room::Under, AT, [self.at[0] + q[0], self.at[1] - q[1]]), q[2] > 0.0 || q[0].hypot(q[1]) > self.ball)
    }
}
/// How far round the world the path goes, radians.
fn round(p: &Path) -> f64 {
    p.points().windows(2).map(|w| dot(unit(w[0].at), unit(w[1].at)).clamp(-1.0, 1.0).acos()).sum()
}
/// Whether it comes down near: seen from its side, its end shown first.
pub fn falls(p: &Path) -> bool {
    p.meets.is_some() && round(p) < NEAR
}
/// Where on it, so much of it in time and place gone by.
fn along(p: &Path, t: f64) -> (V3, f64) {
    let q = p.points();
    let f = t.clamp(0.0, 1.0) * (q.len() - 1) as f64;
    let i = (f as usize).min(q.len() - 2);
    let k = f - i as f64;
    (core::array::from_fn(|c| mix(q[i].at[c], q[i + 1].at[c], k)), mix(q[i].after, q[i + 1].after, k))
}

/// The world, its ball so large (points), looked so far ahead (0 to 1), so formed; what is said of it.
pub fn globe(h: &mut Hand<'_>, small: &mut Small, [reach, look]: P2, form: f64, t: &Told<'_>, (b, ball): (&Below<'_>, Ball)) -> Facts {
    let path = b.path.filter(|p| p.count > 1);
    let turn = path.map_or(0.0, round);
    let short = path.is_some_and(falls);
    let r = if short { reach.min(300.0 / turn.max(0.3)) } else { reach };
    let k = |v: f64| v.clamp(0.0, 1.0);
    let (radius, up, off) = match b.by {
        Some(y) => (y.near[0], unit(y.p), dot(y.p, y.p).sqrt()),
        None => (b.place.globe.radius, b.up, b.place.globe.radius + b.high),
    };
    // (From far: as small as it is, all of the way round it shown but from nearest, the jumper from there; seen from over that way then, the jumper on the left.)
    let round = path.map_or(off, |p| if p.apses[0].is_finite() { (p.apses[0] + radius).max(off) } else { LEAVES * off });
    let wide = mix(round, off, k((reach - 150.0) / 410.0)) / radius;
    let far = k((wide - 1.6) / 1.6);
    let r = mix(r, r.min((0.72 * reach + 90.0).min(400.0) / wide), far);
    // (From nearest, no larger than leaves the jumper in the picture, over the ball's top: from 3,000 km its way was all over it, none of it seen.)
    let over = ABOVE * off / radius - 1.0;
    let r = if over > 0.0 { r.min((46.0 / over).max(120.0)) } else { r };
    let at = [240.0, mix(mix(24.0, 60.0, k((r - 150.0) / 300.0)) + r, 126.0, k((120.0 - r) / 54.0))];
    // (It seen from over it and a little aside; one that comes down near, from its side.)
    let to = |a: V3, b: V3| core::array::from_fn(|c| mix(a[c], b[c], far));
    let p = unit(to(if short { [-0.24, 0.95, 0.2] } else { [-0.42, 0.80, 0.43] }, [-1.0, 0.08, 0.12]));
    let q = to(if short { [1.0, 0.05, 0.12] } else { [0.93, 0.30, 0.02] }, [0.0, 0.55, -0.83]);
    let q = unit(all([(q, 1.0), (p, -dot(p, q)), ([0.0; 3], 0.0)]));
    // (The jumper in the picture, whatever it is far from.)
    let me = [at[0] + p[0] * r * off / radius, at[1] - p[1] * r * off / radius];
    let at = [at[0] + far * (me[0].clamp(44.0, 436.0) - me[0]), at[1] + far * (me[1].clamp(20.0, 236.0) - me[1])];
    let to = path.map_or(b.going, |w| core::array::from_fn(|c| w.points[1].at[c] - w.points[0].at[c]));
    let way = all([(to, 1.0), (up, -dot(to, up)), ([0.0; 3], 0.0)]);
    let way = if dot(way, way) > 1e-6 { unit(way) } else { super::heights::level(up)[0] };
    let held = Held { world: [up, way, cross(up, way)], seen: [p, q, cross(p, q)], at, r, ball: r.max(LEAST), radius, side: h.s.side };
    let turned = core::array::from_fn(|c| all([0, 1, 2].map(|k| (held.world[k], held.seen[k][c]))));
    let deep = k((r - 156.0) / 300.0);
    let world = World {
        ball,
        at,
        r: held.ball,
        turn: turned,
        // (A star is its own light: lit from the eye.)
        sun: if ball == Ball::Star { [0.0, 0.0, 1.0] } else { held.way(b.sun) },
        seed: if ball == Ball::This { 0.0 } else { 3.7 * f64::from(b.body.unwrap_or(0)) + 11.0 },
        lines: if ball == Ball::This { 1.0 } else { 0.5 },
        fade: [mix(0.14, 0.36, deep), mix(0.16, 0.4, deep), mix(0.05, 0.2, deep)],
        tallest: b.place.mapped.map.land.peak,
        seas: b.sea.is_some(),
        formed: form,
    };
    small.world(Room::Under, &world);
    small.lay(h, Room::Under, AT);
    h.alpha(come_all(form), |h| {
        if let Some(path) = path {
            drawn(h, &held, path, look, (t.now, 1.0 - far));
        } else if b.by.is_some() {
            h.ring(held.put(up.map(|v| v * off)).0, 3.0, &Look::of(GOLD, 1.4), 0.0);
        }
        let (me, _) = held.put(up.map(|v| v * held.radius));
        if let Some((at, seen)) = b.gate.filter(|_| b.by.is_none() && ball == Ball::This).map(|g| held.put(g.map(|v| v * held.radius)))
            && seen
            && at[1] < 660.0
            && inside(at)
            && (at[0] - me[0]).hypot(at[1] - me[1]) > 20.0
        {
            h.mark(at, Kind::Gate, GOLD, 0.95, (1.0, 4.0));
        }
    });
    match b.by {
        Some(by) => told_by(path, look, (b, by), off - radius, ball),
        None => told(path, look, b),
    }
}
fn inside([x, y]: P2) -> bool {
    x > CLIP[0] && x < CLIP[2] && y > CLIP[1] && y < CLIP[3]
}
/// Where a line from a place inside its corner to one outside it leaves it.
fn cut(a: P2, b: P2) -> P2 {
    let t = (0..2).fold(1.0f64, |t, k| {
        let d = b[k] - a[k];
        let to = if d > 0.0 { CLIP[k + 2] } else { CLIP[k] };
        if d.abs() < 1e-9 { t } else { t.min(((to - a[k]) / d).max(0.0)) }
    });
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}
/// How much of a line is drawn at a place: all of it, none at its corner's sides.
fn faded([x, y]: P2) -> f64 {
    ((x - CLIP[0]).min(CLIP[2] - x).min(y - CLIP[1]).min(CLIP[3] - y) / FADES).clamp(0.0, 1.0)
}
/// A place of its picture: where, whether nothing is before it, how strong the line is there.
type Place = (P2, bool, f64);
/// A line through those places, whole wherever it is in its corner (piece by piece, its ends one over another made beads of it: the owner, 2026-12-27, "more clear to
/// read"): faint where the ball is before it, gone by its corner's sides; where it left its corner last, and from where.
fn whole(h: &mut Hand<'_>, p: &[Place], look: &Look) -> Option<[P2; 2]> {
    let (mut run, mut n) = ([([0.0; 2], 0.0); PLACES + 2], 0);
    let mut left = None;
    let on = |h: &mut Hand<'_>, run: &[(P2, f64)]| {
        let mut at = [[0.0; 2]; PLACES + 2];
        for (a, r) in at.iter_mut().zip(run) {
            *a = r.0;
        }
        h.line_by(&at[..run.len()], look, &|k| 0.5 * (run[k].1 + run[k + 1].1));
    };
    let strong = |(at, seen, s): Place| (at, s * faded(at) * if seen { 1.0 } else { BEHIND });
    for w in p.windows(2) {
        match (inside(w[0].0), inside(w[1].0)) {
            (true, to) => {
                if n == 0 {
                    (run[0], n) = (strong(w[0]), 1);
                }
                run[n] = if to { strong(w[1]) } else { (cut(w[0].0, w[1].0), 0.0) };
                n += 1;
                if !to {
                    left = Some([w[0].0, run[n - 1].0]);
                    on(h, &run[..n]);
                    n = 0;
                }
            }
            (false, true) => (run[0], run[1], n) = ((cut(w[1].0, w[0].0), 0.0), strong(w[1]), 2),
            _ => {}
        }
    }
    if n > 1 {
        on(h, &run[..n]);
    }
    left
}
/// Halfway from one place of it to the next, on its curve: as far as both are, one over the other.
fn halfway(a: V3, b: V3) -> V3 {
    let (la, lb) = (dot(a, a).sqrt().max(1.0), dot(b, b).sqrt().max(1.0));
    let way = unit(core::array::from_fn(|c| a[c] / la + b[c] / lb));
    way.map(|c| c * 2.0 / (1.0 / la + 1.0 / lb))
}
fn drawn(h: &mut Hand<'_>, held: &Held, path: &Path, look: f64, (now, over_it): (f64, f64)) {
    let ground = |p: V3| {
        let l = dot(p, p).sqrt().max(1.0);
        p.map(|v| v * held.radius / l)
    };
    let q = path.points();
    let n = 2 * q.len() - 1;
    let (mut over, mut foot) = ([([0.0; 2], false, 0.0); PLACES], [([0.0; 2], false, 0.0); PLACES]);
    for k in 0..n {
        let at = if k % 2 == 0 { q[k / 2].at } else { halfway(q[k / 2].at, q[k / 2 + 1].at) };
        // (Strongest where the jumper is, so that which way it goes is seen.)
        let s = 1.0 - 0.45 * k as f64 / (n - 1) as f64;
        let ((a, sa), (b, sb)) = (held.put(at), held.put(ground(at)));
        (over[k], foot[k]) = ((a, sa, s), (b, sb, if sb { s } else { 0.0 }));
    }
    let down = path.meets.is_some();
    // (Coming down, its shadow on the ground, to where it does.)
    if down && over_it > 0.01 {
        whole(h, &foot[..n], &Look::of(GOLD, 1.0).op(0.4 * over_it).glow(0.0));
    }
    let falls = if down { n - 1 - (n * 3).div_ceil(10).min(n - 1) } else { n - 1 };
    let mut left = whole(h, &over[..=falls], &Look::of(GOLD, LINE));
    if down {
        left = whole(h, &over[falls..n], &Look::of(AMBER, LINE)).or(left);
        let (last, on, _) = over[n - 1];
        if on && inside(last) {
            crossed(h, last, AMBER, now);
        }
    }
    // (Out of its corner: which way it goes on.)
    if let Some([a, b]) = left.filter(|_| look < 0.01) {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
        let on = [0, 1].map(|c| (b[c] - a[c]) / long);
        let at = [0, 1].map(|c| b[c] - on[c] * 8.0);
        let p = |x: f64, y: f64| [at[0] + x * on[0] - y * on[1], at[1] + x * on[1] + y * on[0]];
        h.line(&[p(-5.0, 4.5), p(0.0, 0.0), p(-5.0, -4.5)], &Look::of(if down { AMBER } else { GOLD }, 1.6));
    }
    // (Its lowest, a dot; its highest, a ring.)
    for (point, fill) in [(path.lowest, 1.0), (path.highest, 0.0)] {
        if let Some((at, on)) = point.map(|p| held.put(p.at)).filter(|p| inside(p.0)) {
            h.ring(at, 3.2, &Look::of(WHITE, 1.4).op(faded(at) * if on { 1.0 } else { BEHIND }), fill);
        }
    }
    dart(h, held, path, 0.0, GOLD);
    if look > 0.01 {
        dart(h, held, path, look, WHITE);
        let (p, _) = along(path, look);
        let ((a, sa), (b, sb)) = (held.put(p), held.put(ground(p)));
        if sa && sb && inside(a) {
            h.line(&[a, b], &Look::of(WHITE, 1.0).glow(1.0));
        }
    }
}
/// The jumper on its path: a dart along it; a ring where the world is before it.
fn dart(h: &mut Hand<'_>, held: &Held, path: &Path, t: f64, colour: [f32; 3]) {
    let t = t.min(1.0 - 1e-3);
    let ((a, on), (b, _)) = (held.put(along(path, t).0), held.put(along(path, t + 1e-3).0));
    if !inside(a) {
        return;
    }
    if !on {
        return h.ring(a, 3.0, &Look::of(colour, 1.4).op(0.6), 0.0);
    }
    let (s, c) = (b[1] - a[1]).atan2(b[0] - a[0]).sin_cos();
    let p = |x: f64, y: f64| [a[0] + x * c - y * s, a[1] + x * s + y * c];
    for side in [5.0, -5.0] {
        h.shape(&[p(10.0, 0.0), p(-6.0, side), p(-3.0, 0.0)], colour, (1.0, 8.0));
    }
}
/// What is said round another body, or far out: how high over it; whether it stays up, comes down or leaves, and when (its drive on, not when: that slows by itself
/// as it comes near), its lowest and highest; where it is looked at ahead.
fn told_by(path: Option<&Path>, look: f64, (b, by): (&Below<'_>, &By), high: f64, ball: Ball) -> Facts {
    let mut f = Facts::new(WHITE);
    f.signs[0] = Some(Sign::High);
    let Some(path) = path else {
        tall(high, &mut f.name);
        return f;
    };
    let drives = b.drive[0] > 1.0;
    if look > 0.01 {
        let (p, after) = along(path, look);
        tall(dot(p, p).sqrt() - by.near[0], &mut f.name);
        f.signs[1] = Some(Sign::Right);
        if !drives {
            time(after, &mut f.lines[0].0);
        }
        f.signs[2] = (ball != Ball::Star).then_some(if dot(p, b.sun) < 0.0 { Sign::Night } else { Sign::Light });
        return f;
    }
    tall(high, &mut f.name);
    if let Some(m) = path.meets {
        (f.signs[1], f.lines[0].1) = (Some(Sign::Falls), AMBER);
        if !drives {
            time(m.after, &mut f.lines[0].0);
        }
    } else if !path.apses[0].is_finite() {
        (f.signs[1], f.lines[0].1) = (Some(Sign::Leaves), if drives { WHITE } else { AMBER });
    } else {
        (f.signs[1], f.lines[0].1) = (Some(Sign::Stays), GREEN);
        time(path.points()[path.count - 1].after, &mut f.lines[0].0);
        let [mut low, mut far] = [Words::default(); 2];
        tall(path.apses[1], &mut low);
        tall(path.apses[0], &mut far);
        f.signs[2] = Some(Sign::High);
        let _ = write!(f.lines[1].0, "{} - {}", low.as_str(), far.as_str());
    }
    f
}
/// What is said: where it is looked at ahead; or whether it stays up, comes down, or leaves.
fn told(path: Option<&Path>, look: f64, b: &Below<'_>) -> Facts {
    let mut f = Facts::new(WHITE);
    let Some(path) = path else {
        f.signs[0] = Some(Sign::High);
        tall(b.high - b.sea.unwrap_or(0.0), &mut f.name);
        return f;
    };
    let [name, first, second] = [&mut Words::default(), &mut Words::default(), &mut Words::default()];
    if look > 0.01 {
        let (p, after) = along(path, look);
        let l = dot(p, p).sqrt();
        f.signs = [Some(Sign::Right), Some(Sign::High), Some(if dot(p, b.sun) < 0.0 { Sign::Night } else { Sign::Light })];
        time(after, name);
        tall(l - b.place.globe.radius - b.sea.unwrap_or(0.0), first);
    } else if let Some(m) = path.meets {
        f.colour = AMBER;
        f.signs[0] = Some(Sign::Falls);
        time(m.after, name);
        if b.need >= 1.0 {
            f.signs[1] = Some(Sign::Faster);
            first.grouped(b.need.ceil());
            let _ = write!(first, " m/s");
        }
    } else if !path.apses[0].is_finite() {
        (f.colour, f.signs[0]) = (AMBER, Some(Sign::Leaves));
    } else {
        (f.colour, f.signs) = (GREEN, [Some(Sign::Stays), Some(Sign::High), None]);
        time(path.points()[path.count - 1].after, name);
        let [far, low] = path.apses.map(|a| a / 1000.0);
        first.grouped(low);
        let mut w = Words::default();
        w.grouped(far);
        let _ = write!(first, " - {} km", w.as_str());
    }
    (f.name, f.lines[0].0, f.lines[1].0) = (*name, *first, *second);
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_orbit::path;

    const R: f64 = 6.0e6;
    const MU: f64 = 9.81 * R * R;

    /// Once round a round orbit is a whole turn; a fall from low comes down near; half of it by time and place is halfway.
    #[test]
    fn how_far_round_a_path_goes() {
        let r = R + 400_000.0;
        let v = (MU / r).sqrt();
        let whole = path([r, 0.0, 0.0], [0.0, v, 0.0], MU, [0.0; 3], R).expect("an orbit");
        assert!((round(&whole) - core::f64::consts::TAU).abs() < 1e-3);
        let (p, after) = along(&whole, 0.5);
        assert!(p[0] < -0.99 * r && (after - 0.5 * whole.points()[POINTS - 1].after).abs() < 1.0, "{p:?}");
        let falls = path([R + 60_000.0, 0.0, 0.0], [0.0, 0.7 * v, 0.0], MU, [0.0; 3], R).expect("a fall");
        assert!(falls.meets.is_some() && round(&falls) < NEAR, "{}", round(&falls));
    }
    /// The ball is held with the jumper toward the eye and up, its way to the right; a place straight behind it is hidden, one past its edge is not.
    #[test]
    fn the_ball_is_held_as_it_is_outside() {
        let p = unit([-0.42, 0.80, 0.43]);
        let q = unit(all([([0.93, 0.30, 0.02], 1.0), (p, -dot(p, [0.93, 0.30, 0.02])), ([0.0; 3], 0.0)]));
        let held = Held { world: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], seen: [p, q, cross(p, q)], at: [240.0, 174.0], r: 150.0, ball: 150.0, radius: R, side: 1.0 };
        let ((me, on), (next, _)) = (held.put([R, 0.0, 0.0]), held.put([R * 0.99, 0.14 * R, 0.0]));
        assert!(on && next[0] > me[0] && me[1] < AT[1] + 174.0);
        assert!(!held.put([-R, 0.0, 0.0]).1 && held.put([0.0, 0.0, 9.0 * R]).1);
        // (From the co-pilot's seat, its sheet turned about: at the same place of the window, as the ball is.)
        let other = Held { side: -1.0, ..held };
        assert!((other.put([R, 0.0, 0.0]).0[0] + me[0] - super::super::sheet::PICTURE[0]).abs() < 1e-9);
    }
    /// A line that leaves its corner stops at its side.
    #[test]
    fn a_line_stops_at_its_corner_s_side() {
        let a = [700.0, 500.0];
        let c = cut(a, [700.0, 900.0]);
        assert!((c[1] - CLIP[3]).abs() < 1e-9 && (c[0] - 700.0).abs() < 1e-9);
        assert_eq!(cut(a, [710.0, 510.0]), [710.0, 510.0]);
    }
}
