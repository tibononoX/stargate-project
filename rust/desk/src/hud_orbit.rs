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
    // (One that leaves, or all but does: 1 over how long it is, by its energy.)
    let leaves = dot(v, v) / mu - 2.0 / r0;
    if leaves > -1e-9 / r0 {
        return Some(leaving((p, v), 1.0 / leaves.max(1e-9 / r0), (mu, spin, ground)));
    }
    // (Its shape: how round, which way its lowest is; a round one's from where it is.)
    let ev = sub(scale(cross(v, h), 1.0 / mu), scale(p, 1.0 / r0));
    let e = length(ev).max(1e-9);
    let (x, e) = if e < 1e-7 { (scale(p, 1.0 / r0), 0.0) } else { (scale(ev, 1.0 / e), e) };
    let e = e.min(1.0 - 1e-15);
    let y = scale(cross(h, x), 1.0 / hl);
    let l = hl * hl / mu;
    let at = |th: f64| {
        let r = l / (1.0 + e * th.cos());
        add(scale(x, r * th.cos()), scale(y, r * th.sin()))
    };
    let th0 = dot(p, y).atan2(dot(p, x));
    let time = timer(e, l, mu);
    let t0 = time(th0);
    // (How far round it goes: to the ground, if it comes down there, else a turn.)
    let ground_at = (e > 0.0).then(|| ((l / ground - 1.0) / e).clamp(-1.0, 1.0).acos());
    let mut end = th0 + core::f64::consts::TAU;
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
    path.apses = [l / (1.0 - e) - ground, lo - ground];
    let before = |th: f64| {
        let th = wrap_after(th, th0);
        (th <= end).then(|| at_time(th))
    };
    path.lowest = (lo > ground && e > 1e-6).then(|| before(0.0)).flatten();
    path.highest = (e > 1e-6).then(|| before(core::f64::consts::PI)).flatten();
    // (Its energy kept: v² = mu (2/r - (1 - e²)/l).)
    let low = if path.meets.is_some() { ground } else { lo };
    path.fastest = (mu * (2.0 / low - (1.0 - e * e) / l)).max(0.0).sqrt();
    Some(path)
}

/// The path of one that leaves its planet for good (a hyperbola, its half length `long`, m) from `p` going `v` as the stars see it: all told from
/// where it is and how it goes, never by the angle round, which hardly changes far out and on a way almost straight up. Its places `x` on (its hyperbolic
/// anomaly, from where it is).
fn leaving((p, v): ([f64; 3], [f64; 3]), long: f64, (mu, spin, ground): (f64, [f64; 3], f64)) -> Path {
    let (r0, h) = (length(p), cross(p, v));
    let wide = dot(h, h) / mu;
    let e = (1.0 + wide / long).sqrt();
    let n = (mu / (long * long * long)).sqrt();
    // (Its height `x` on is `a cosh x + b sinh x - long`; the two together and apart, the small one by the other.)
    let (a, b) = (r0 + long, dot(p, v) * (long / mu).sqrt());
    let round = long * long * e * e;
    let [sum, less] = if b >= 0.0 { [a + b, round / (a + b)] } else { [round / (a - b), a - b] };
    let at = |x: f64| {
        let (sh, up) = (x.sinh(), 2.0 * (0.5 * x).sinh().powi(2));
        let on = (r0 * sh + b * up) / (long * n);
        let after = on + (sh - x) / n;
        Point { at: unturned(add(scale(p, 1.0 - long / r0 * up), scale(v, on)), spin, after), after }
    };
    let root = |r: f64| (r * r + long * (2.0 * r - wide)).max(0.0).sqrt();
    let far = (FARTHEST * ground).max(4.0 * r0);
    let lo = wide / (1.0 + e);
    let meets = (b < 0.0 && lo < ground && r0 > ground).then(|| (less / (ground + long + root(ground))).ln());
    let end = meets.unwrap_or_else(|| ((far + long + root(far)) / sum).ln());
    let mut path = Path { count: POINTS, apses: [f64::INFINITY, lo - ground], meets: meets.map(at), ..Path::default() };
    for (k, q) in path.points.iter_mut().enumerate() {
        *q = at(end * k as f64 / (POINTS - 1) as f64);
    }
    path.lowest = (b < 0.0 && lo > ground).then(|| at(0.5 * (less / sum).ln()));
    let low = if meets.is_some() { ground } else { lo };
    path.fastest = (mu * (2.0 / low + 1.0 / long)).sqrt();
    path
}

/// When it is at each way round (seconds since its lowest), on an orbit so round (`e`, under 1), so wide (`l`, m), round a pull `mu`.
fn timer(e: f64, l: f64, mu: f64) -> impl Fn(f64) -> f64 {
    let a = l / (1.0 - e * e);
    let n = (mu / (a * a * a)).sqrt();
    move |th: f64| {
        // (The angle within a turn, whole turns kept apart, so its time goes on smoothly through every half turn.)
        let turns = (th / core::f64::consts::TAU).round();
        let within = th - turns * core::f64::consts::TAU;
        let big = 2.0 * ((1.0 - e).sqrt() * (0.5 * within).sin()).atan2((1.0 + e).sqrt() * (0.5 * within).cos());
        (big - e * big.sin()) / n + turns * core::f64::consts::TAU / n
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

    /// Leaving however fast, from however far, as good as straight up or not: it begins where it is, goes on the way it flies, and is where a flight
    /// step by step puts it. (Cut a thousandth of a radian before the way it goes off to, it ran back to the planet: ticket 284.)
    #[test]
    fn a_path_that_leaves_goes_on_the_way_it_flies() {
        for (far, up, aside) in [2.0, 5.0, 40.0, 300.0].into_iter().flat_map(|r| [2.0e4, 1.0e5, 1.0e7].into_iter().flat_map(move |u| [1e-3, 5.0, 465.0, 3000.0].map(|a| (r, u, a)))) {
            let (r, v) = (far * R, [up, 0.0, aside / far]);
            let p = path([r, 0.0, 0.0], v, MU, [0.0; 3], R).expect("a path");
            let (said, points) = (format!("{far} radii out, {up} m/s, {aside} aside"), p.points());
            assert!(length(sub(points[0].at, [r, 0.0, 0.0])) < 1.0 && points[0].after == 0.0, "{said}: {:?}", points[0]);
            assert!(points.windows(2).all(|w| w[1].after > w[0].after && w[1].at[0] > w[0].at[0]), "{said}: it turns back");
            assert!((length(points[POINTS - 1].at) / (20.0 * R).max(4.0 * r) - 1.0).abs() < 1e-6, "{said}: {:?}", points[POINTS - 1]);
        }
        // (Coming in and past, its lowest 3 radii out, flown step by step to its tenth place from the end.)
        let (p0, v0) = ([-30.0 * R, 0.0, 4.0 * R], [1.5e4, 0.0, 0.0]);
        let p = path(p0, v0, MU, [0.0; 3], R).expect("a path");
        let (low, to) = (p.lowest.expect("its lowest"), p.points()[POINTS - 10]);
        assert!(p.meets.is_none() && (length(low.at) - R - p.apses[1]).abs() < 1.0 && p.points().iter().all(|q| length(q.at) > length(low.at) - 1.0), "{low:?}");
        let (mut q, mut u) = (p0, v0);
        let dt = to.after / 200_000.0;
        for _ in 0..200_000 {
            q = add(q, scale(u, 0.5 * dt));
            u = add(u, scale(q, -MU * dt / length(q).powi(3)));
            q = add(q, scale(u, 0.5 * dt));
        }
        assert!(length(sub(q, to.at)) < 1000.0, "flown: {q:?}; told: {to:?}");
        // (Straight at it: where it meets the ground.)
        let m = path([20.0 * R, 0.0, 0.0], [-1.0e5, 0.0, 1.0], MU, [0.0; 3], R).and_then(|p| p.meets).expect("it meets the ground");
        assert!((length(m.at) - R).abs() < 1.0 && (m.after - 19.0 * R / 1.0e5).abs() < 10.0, "{m:?}");
    }
}
