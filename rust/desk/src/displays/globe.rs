//! WHAT IS UNDER IT, in space: the world as a ball, its own land and seas on it, turned so that what is under the jumper is what is seen outside, its night its own; the jumper's
//! path over it to the same scale, where it comes down or once round; a look ahead along it (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/
//! 06-the-displays.md, step 5; the mockup's `globe`). The path is on this small world alone, never on the glass (the owner, 2026-12-23).
use core::fmt::Write;

use super::hand::{Hand, Kind, Look, P2, mix};
use super::small::{Ball, Room, Small, V3, World};
use super::under::{AT, Below, Facts, crossed, tall};
use super::{Told, come_all};
use crate::hud_orbit::{POINTS, Path};
use crate::hud_painter::{AMBER, CYAN, GOLD, PALE, WHITE, Words};
use crate::hud_space::time;

/// The least a path that comes down is seen from its side by, radians of the ball.
const NEAR: f64 = 0.7;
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
        (Small::from(self.side, Room::Under, AT, [self.at[0] + q[0], self.at[1] - q[1]]), q[2] > 0.0 || q[0].hypot(q[1]) > self.r)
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
pub fn globe(h: &mut Hand<'_>, small: &mut Small, [reach, look]: P2, form: f64, t: &Told<'_>, b: &Below<'_>) -> Facts {
    let path = b.path.filter(|p| p.count > 1);
    let turn = path.map_or(0.0, round);
    let short = path.is_some_and(falls);
    let r = if short { reach.min(300.0 / turn.max(0.3)) } else { reach };
    let k = |v: f64| v.clamp(0.0, 1.0);
    let at = [240.0, mix(mix(24.0, 60.0, k((r - 150.0) / 300.0)) + r, 126.0, k((120.0 - r) / 54.0))];
    // (It seen from over it and a little aside; one that comes down near, from its side.)
    let p = unit(if short { [-0.24, 0.95, 0.2] } else { [-0.42, 0.80, 0.43] });
    let q = if short { [1.0, 0.05, 0.12] } else { [0.93, 0.30, 0.02] };
    let q = unit(all([(q, 1.0), (p, -dot(p, q)), ([0.0; 3], 0.0)]));
    let up = b.up;
    let to = path.map_or(b.going, |w| core::array::from_fn(|c| w.points[1].at[c] - w.points[0].at[c]));
    let way = all([(to, 1.0), (up, -dot(to, up)), ([0.0; 3], 0.0)]);
    let way = if dot(way, way) > 1e-6 { unit(way) } else { super::heights::level(up)[0] };
    let held = Held { world: [up, way, cross(up, way)], seen: [p, q, cross(p, q)], at, r, radius: b.place.globe.radius, side: h.s.side };
    let turned = core::array::from_fn(|c| all([0, 1, 2].map(|k| (held.world[k], held.seen[k][c]))));
    let deep = k((r - 156.0) / 300.0);
    let world = World {
        ball: Ball::This,
        at,
        r,
        turn: turned,
        sun: held.way(b.sun),
        seed: 0.0,
        lines: 1.0,
        fade: [mix(0.14, 0.36, deep), mix(0.16, 0.4, deep), mix(0.05, 0.2, deep)],
        tallest: b.place.mapped.map.land.peak,
        seas: b.sea.is_some(),
        formed: form,
    };
    small.world(Room::Under, &world);
    small.lay(h, Room::Under, AT);
    h.alpha(come_all(form), |h| {
        if let Some(path) = path {
            drawn(h, &held, path, look, t.now);
        }
        let (me, _) = held.put(up.map(|v| v * held.radius));
        if let Some((at, seen)) = b.gate.map(|g| held.put(g.map(|v| v * held.radius)))
            && seen
            && at[1] < 660.0
            && inside(at)
            && (at[0] - me[0]).hypot(at[1] - me[1]) > 20.0
        {
            h.mark(at, Kind::Gate, GOLD, 0.95, (1.0, 4.0));
        }
    });
    told(path, look, b)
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
/// A line, those pieces of it that are seen: from each place to the next, as strong as that piece is.
fn seen(h: &mut Hand<'_>, p: &[(P2, bool)], look: &Look) {
    for w in p.windows(2) {
        let [(a, sa), (b, sb)] = [w[0], w[1]];
        if !sa || !sb {
            continue;
        }
        match (inside(a), inside(b)) {
            (true, true) => h.line(&[a, b], look),
            (true, false) => h.line(&[a, cut(a, b)], look),
            (false, true) => h.line(&[cut(b, a), b], look),
            _ => {}
        }
    }
}
fn drawn(h: &mut Hand<'_>, held: &Held, path: &Path, look: f64, now: f64) {
    let n = path.count.min(POINTS);
    let ground = |p: V3| {
        let l = dot(p, p).sqrt().max(1.0);
        p.map(|v| v * held.radius / l)
    };
    let (mut over, mut foot) = ([([0.0; 2], false); POINTS], [([0.0; 2], false); POINTS]);
    for (k, q) in path.points().iter().enumerate() {
        (over[k], foot[k]) = (held.put(q.at), held.put(ground(q.at)));
    }
    let down = path.meets.is_some();
    seen(h, &foot[..n], &Look::of(GOLD, 1.0).op(0.3).glow(0.0));
    for k in 0..n - 1 {
        let c = [over[k], over[k + 1], foot[k], foot[k + 1]];
        if c.iter().all(|c| c.1 && inside(c.0)) {
            h.fade(c.map(|c| c.0), if down { AMBER } else { GOLD }, [0.13, 0.13]);
        }
    }
    seen(h, &over[..n], &Look::of(GOLD, 1.9));
    if down {
        seen(h, &over[n - 1 - (n * 3).div_ceil(10).min(n - 1)..n], &Look::of(AMBER, 2.1));
        let (last, on) = over[n - 1];
        if on && inside(last) {
            crossed(h, last, AMBER, now);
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
/// What is said: where it is looked at ahead; or whether it stays up, comes down, or leaves.
fn told(path: Option<&Path>, look: f64, b: &Below<'_>) -> Facts {
    let mut f = Facts::new(WHITE);
    let Some(path) = path else {
        let _ = write!(f.name, "Far out");
        tall(b.high - b.sea.unwrap_or(0.0), &mut f.lines[0].0);
        let _ = write!(f.lines[0].0, " high");
        return f;
    };
    let [name, first, second] = [&mut Words::default(), &mut Words::default(), &mut Words::default()];
    if look > 0.01 {
        let (p, after) = along(path, look);
        let l = dot(p, p).sqrt();
        let _ = write!(name, "In ");
        time(after, name);
        tall(l - b.place.globe.radius - b.sea.unwrap_or(0.0), first);
        let _ = write!(first, " high");
        let _ = write!(second, "in the {}", if dot(p, b.sun) < 0.0 { "night" } else { "day" });
    } else if let Some(m) = path.meets {
        f.colour = AMBER;
        let _ = write!(name, "Comes down");
        let _ = write!(first, "in ");
        time(m.after, first);
        if b.need >= 1.0 {
            second.grouped(b.need.ceil());
            let _ = write!(second, " m/s more stays up");
        }
        (f.lines[0].1, f.lines[1].1) = (PALE, CYAN);
    } else if !path.apses[0].is_finite() {
        let _ = write!(name, "Leaves");
        let _ = write!(first, "this world behind for good");
        f.lines[0].1 = PALE;
    } else {
        let _ = write!(name, "Stays up");
        let [far, low] = path.apses.map(|a| a / 1000.0);
        first.grouped(low);
        let _ = write!(first, " to ");
        let mut w = Words::default();
        w.grouped(far);
        let _ = write!(first, "{} km high", w.as_str());
        let _ = write!(second, "once round in ");
        time(path.points()[path.count - 1].after, second);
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
        let held = Held { world: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], seen: [p, q, cross(p, q)], at: [240.0, 174.0], r: 150.0, radius: R, side: 1.0 };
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
