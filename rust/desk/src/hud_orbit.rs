//! The jumper's path in space, for its HUD in space mode (rust/docs/systems/the-jumpers-hud.md, phase 4; the second round's `trajectory` in
//! docs/jumper-plan/14-hud/edge.html): its orbit as Kepler has it from where it is and how it goes as the stars see it, ahead of it till it meets the
//! ground or for one turn round; where it meets the ground, its highest and lowest; each place told in the land's frame at the time it is there (the
//! planet turning under it meanwhile). Pure; no memory asked: its points in a list of fixed length.

/// So many points along the path at the most.
pub const POINTS: usize = 64;
/// Past so many of its radii a path leaving it is not followed further (enough for any view), or four times as far as it is, from farther.
const FARTHEST: f64 = 20.0;

/// A place of the path: where (m, from the planet's middle, the land's frame), in how many seconds it is there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub at: [f64; 3],
    pub after: f64,
}

/// The path, ahead of it: its points; where it meets the ground (none: it does not, in the turn followed); its highest and lowest over the ground's
/// radius told (m; the highest none if it leaves for good) and where each is, if it comes there before the ground.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub points: [Point; POINTS],
    pub count: usize,
    pub meets: Option<Point>,
    pub apses: [f64; 2],
    pub highest: Option<Point>,
    pub lowest: Option<Point>,
    /// How fast it goes at the lowest it comes, as the stars see it (m/s): where it meets the ground, else its periapsis.
    pub fastest: f64,
}
impl Default for Path {
    fn default() -> Path {
        Path { points: [Point::default(); POINTS], count: 0, meets: None, apses: [f64::INFINITY, 0.0], highest: None, lowest: None, fastest: 0.0 }
    }
}
impl Path {
    pub fn points(&self) -> &[Point] {
        &self.points[..self.count]
    }
}

/// Its path from `p` (m from the planet's middle, the land's frame) going `v` there (m/s, the land's frame), round a planet pulling `mu` (m³/s²) and
/// turning `spin` (radians a second, its axis): ahead till it meets a ground `ground` m from the middle, or one turn round. None where it does not move
/// as an orbit (at the middle, or still as the stars see it).
pub fn path(p: [f64; 3], v: [f64; 3], mu: f64, spin: [f64; 3], ground: f64) -> Option<Path> {
    // (As the stars see it: the land's turning added.)
    let v = add(v, cross(spin, p));
    let r0 = length(p);
    let h = cross(p, v);
    let hl = length(h);
    if r0 < 1.0 || hl < 1e-6 || mu <= 0.0 {
        return None;
    }
    // (Its shape: how round, which way its lowest is; a round one's from where it is.)
    let ev = sub(scale(cross(v, h), 1.0 / mu), scale(p, 1.0 / r0));
    let e = length(ev).max(1e-9);
    let (x, e) = if e < 1e-7 { (scale(p, 1.0 / r0), 0.0) } else { (scale(ev, 1.0 / e), e) };
    // (Not quite a parabola: the times are a hyperbola's or an ellipse's.)
    let e = if (e - 1.0).abs() < 1e-6 { 1.0 + 1e-6 } else { e };
    let y = scale(cross(h, x), 1.0 / hl);
    let l = hl * hl / mu;
    let at = |th: f64| {
        let r = l / (1.0 + e * th.cos());
        add(scale(x, r * th.cos()), scale(y, r * th.sin()))
    };
    let th0 = dot(p, y).atan2(dot(p, x));
    let time = timer(e, l, mu);
    let t0 = time(th0);
    // (How far round it goes: to the ground, if it comes down there, else a turn, or as far as a leaving one is followed.)
    let ground_at = (e > 0.0).then(|| ((l / ground - 1.0) / e).clamp(-1.0, 1.0).acos());
    let mut end = if e < 1.0 { th0 + core::f64::consts::TAU } else { (-1.0 / e).acos() - 1e-3 };
    if e >= 1.0 {
        // (A leaving one, as far as it is followed.)
        let far = ((l / (FARTHEST * ground).max(4.0 * r0) - 1.0) / e).clamp(-1.0, 1.0).acos();
        end = end.min(far.max(th0));
    }
    let mut meets = None;
    if let Some(g) = ground_at.filter(|_| l / (1.0 + e) < ground) {
        // (It comes down to the ground where its way is past its highest and the ground's at -g, round from where it is.)
        let down = wrap_after(core::f64::consts::TAU - g, th0);
        if down <= end {
            end = down;
            meets = Some(down);
        }
    }
    // (Its time goes on with the angle, whole turns kept: `timer`.)
    let at_time = |th: f64| {
        let t = time(th) - t0;
        Point { at: unturned(at(th), spin, t), after: t }
    };
    let mut path = Path::default();
    for k in 0..POINTS {
        let th = th0 + (end - th0) * k as f64 / (POINTS - 1) as f64;
        path.points[k] = at_time(th);
    }
    path.count = POINTS;
    path.meets = meets.map(at_time);
    let lo = l / (1.0 + e);
    path.apses = [if e < 1.0 { l / (1.0 - e) - ground } else { f64::INFINITY }, lo - ground];
    let before = |th: f64| {
        let th = wrap_after(th, th0);
        (th <= end).then(|| at_time(th))
    };
    path.lowest = (lo > ground && e > 1e-6).then(|| before(0.0)).flatten();
    path.highest = (e < 1.0 && e > 1e-6).then(|| before(core::f64::consts::PI)).flatten();
    // (Its energy kept: v² = mu (2/r - (1 - e²)/l).)
    let low = if path.meets.is_some() { ground } else { lo };
    path.fastest = (mu * (2.0 / low - (1.0 - e * e) / l)).max(0.0).sqrt();
    Some(path)
}

/// When it is at each way round (seconds since its lowest), on an orbit so round (`e`), so wide (`l`, m), round a pull `mu`.
fn timer(e: f64, l: f64, mu: f64) -> impl Fn(f64) -> f64 {
    move |th: f64| {
        if e < 1.0 {
            let a = l / (1.0 - e * e);
            let n = (mu / (a * a * a)).sqrt();
            // (The angle within a turn, whole turns kept apart, so its time goes on smoothly through every half turn.)
            let turns = (th / core::f64::consts::TAU).round();
            let within = th - turns * core::f64::consts::TAU;
            let big = 2.0 * ((1.0 - e).sqrt() * (0.5 * within).sin()).atan2((1.0 + e).sqrt() * (0.5 * within).cos());
            (big - e * big.sin()) / n + turns * core::f64::consts::TAU / n
        } else {
            let a = l / (e * e - 1.0);
            let n = (mu / (a * a * a)).sqrt();
            let k = ((e - 1.0) / (e + 1.0)).sqrt() * (0.5 * th).tan();
            let f = 2.0 * k.clamp(-0.999_999_999, 0.999_999_999).atanh();
            (e * f.sinh() - f) / n
        }
    }
}
/// An angle on from `from`, within a turn.
fn wrap_after(th: f64, from: f64) -> f64 {
    from + (th - from).rem_euclid(core::f64::consts::TAU)
}
/// A place as the stars see it, `t` s on, in the land's frame then: turned back by the land's turn meanwhile.
fn unturned(p: [f64; 3], spin: [f64; 3], t: f64) -> [f64; 3] {
    let w = length(spin);
    if w < 1e-12 {
        return p;
    }
    let k = scale(spin, 1.0 / w);
    let (s, c) = (-w * t).sin_cos();
    // (Rodrigues: about the spin's axis, by -w t.)
    add(add(scale(p, c), scale(cross(k, p), s)), scale(k, dot(k, p) * (1.0 - c)))
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6.0e6;
    const MU: f64 = 9.81 * R * R;

    /// A round orbit 400 km up: every point of its path at its height, one turn round in its period, nothing met, no apses said (it has none).
    #[test]
    fn a_round_orbit_keeps_its_height() {
        let r = R + 4.0e5;
        let v = (MU / r).sqrt();
        let p = path([r, 0.0, 0.0], [0.0, 0.0, v], MU, [0.0; 3], R).expect("an orbit");
        assert!(p.meets.is_none() && p.lowest.is_none() && p.highest.is_none(), "{:?} {:?} {:?}", p.meets, p.lowest, p.highest);
        for q in p.points() {
            assert!((length(q.at) - r).abs() < 1.0, "{q:?} off its height");
        }
        let turn = core::f64::consts::TAU * (r * r * r / MU).sqrt();
        let last = p.points()[POINTS - 1];
        assert!((last.after - turn).abs() < 1.0 && length(sub(last.at, [r, 0.0, 0.0])) < 10.0, "{last:?} after {turn} s");
        assert!((p.apses[0] - 4.0e5).abs() < 1.0 && (p.apses[1] - 4.0e5).abs() < 1.0, "{:?}", p.apses);
        assert!((p.fastest - v).abs() < 0.01, "as fast all round: {} for {v}", p.fastest);
    }

    /// Too slow 400 km up: it comes down ahead of it, past its highest (where it is), its lowest under the ground; the place it meets is on the ground,
    /// later than every point before, the path's last; the same as a fine step-by-step flight puts it.
    #[test]
    fn a_path_into_the_ground_meets_it_where_it_falls() {
        let r = R + 4.0e5;
        let v = 0.8 * (MU / r).sqrt();
        let p = path([r, 0.0, 0.0], [0.0, 0.0, v], MU, [0.0; 3], R).expect("an orbit");
        let m = p.meets.expect("it meets the ground");
        assert!((length(m.at) - R).abs() < 1.0, "{m:?} not on the ground");
        assert!(p.apses[1] < 0.0 && p.lowest.is_none(), "its lowest under the ground: {:?}", p.apses);
        assert!(p.points().windows(2).all(|w| w[1].after > w[0].after), "its points in time");
        assert!(length(sub(p.points()[POINTS - 1].at, m.at)) < 1.0, "it ends where it meets");
        // (Flown step by step.)
        let (mut q, mut u, mut t) = ([r, 0.0, 0.0], [0.0, 0.0, v], 0.0);
        let dt = 0.05;
        while length(q) > R {
            let a = scale(q, -MU / length(q).powi(3));
            u = add(u, scale(a, dt));
            q = add(q, scale(u, dt));
            t += dt;
        }
        assert!(length(sub(q, m.at)) < 2000.0 && (t - m.after).abs() < 2.0, "flown: {q:?} after {t} s; Kepler's: {m:?}");
    }

    /// With the planet turning, where it meets the ground is told in the land's frame then: turned back by the land's turn over the time it takes.
    #[test]
    fn where_it_meets_is_on_the_turning_land() {
        let r = R + 4.0e5;
        let v = 0.8 * (MU / r).sqrt();
        let w = 7.0e-5;
        // (Still on the land: as the stars see it, the land's speed there; here the land's frame is given it less.)
        let still = path([r, 0.0, 0.0], [0.0, 0.0, v], MU, [0.0; 3], R).expect("an orbit").meets.expect("meets");
        let turning = path([r, 0.0, 0.0], [0.0, 0.0, v - w * r], MU, [0.0, -w, 0.0], R).expect("an orbit").meets.expect("meets");
        assert!((turning.after - still.after).abs() < 1e-6, "{} {}", turning.after, still.after);
        let back = unturned(still.at, [0.0, -w, 0.0], still.after);
        assert!(length(sub(back, turning.at)) < 1.0, "{back:?} {:?}", turning.at);
    }

    /// Rising on an ellipse: its highest is ahead, then its lowest, each at its height, in turn.
    #[test]
    fn its_highest_and_lowest_come_in_turn() {
        let r = R + 3.0e5;
        let v = 1.1 * (MU / r).sqrt();
        // (Rising: a little outward.)
        let p = path([r, 0.0, 0.0], [0.05 * v, 0.0, v], MU, [0.0; 3], R).expect("an orbit");
        let (hi, lo) = (p.highest.expect("its highest"), p.lowest.expect("its lowest"));
        assert!(hi.after < lo.after, "{hi:?} {lo:?}");
        assert!((length(hi.at) - R - p.apses[0]).abs() < 1.0 && (length(lo.at) - R - p.apses[1]).abs() < 1.0, "{:?}", p.apses);
        assert!(p.meets.is_none());
    }

    /// Fast enough to leave: no highest, followed as far as it is, never back.
    #[test]
    fn a_path_that_leaves_has_no_highest() {
        let r = R + 4.0e5;
        let v = 1.6 * (MU / r).sqrt();
        let p = path([r, 0.0, 0.0], [0.0, 0.0, v], MU, [0.0; 3], R).expect("a path");
        assert!(p.apses[0].is_infinite() && p.highest.is_none() && p.meets.is_none());
        assert!(p.points().windows(2).all(|w| length(w[1].at) >= length(w[0].at) - 1.0 && w[1].after > w[0].after));
    }
}
