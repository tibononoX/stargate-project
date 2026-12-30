//! The HUD in flight mode (rust/docs/systems/the-jumpers-hud.md, phase 2; the second round's `horizonLine` in docs/jumper-plan/14-hud/edge.html):
//! the level through the eye, a line out of the near rail's tick across the glass, broken round the heading; ticks every 10° where those ways are on it,
//! N, E, S and W named; the heading under where it goes; all of it on the glass alone, as light on it is: its nose so high that the level is behind the
//! sill, its heading is told between the sill's two tabs. In the second round's points. (Its track on the land every 15 s was here till the owner had it
//! taken off, 2026-12-23.)
use crate::hud::Lens;
use crate::hud_dock::Glass;
use crate::hud_edge::{Edged, Laid, inward};
use crate::hud_painter::{Align, CYAN, Ink, PALE, Painter, Pen, Words};

/// The letters' sizes, by their place in `hud::SIZES`.
const SAID: usize = 2;
const SMALL: usize = 3;
/// Half the break in the horizon round the heading, points; the line drawn this far past the rail's tick.
const BREAK: f64 = 92.0;
const PAST: f64 = 20.0;
/// What flight mode shows of the world, on the chart at the eye: the level ways north and east; where it goes (its level part is its heading).
pub struct Seen {
    pub north: [f64; 3],
    pub east: [f64; 3],
    pub going: Option<[f64; 3]>,
}

/// The level ways north and east on the chart at the eye (its axes `frame` in the land's frame, its up `up`), from where the planet's pole is (in the
/// land's frame): north toward the pole, east to its right as one faces north. At a pole, north is any way.
pub fn compass(pole: [f64; 3], frame: [[f64; 3]; 3], up: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let d = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let k = d(up, pole);
    let n = [pole[0] - k * up[0], pole[1] - k * up[1], pole[2] - k * up[2]];
    let on = [d(n, frame[0]), 0.0, d(n, frame[2])];
    let long = on[0].hypot(on[2]);
    let north = if long > 1e-9 { [on[0] / long, 0.0, on[2] / long] } else { [0.0, 0.0, -1.0] };
    (north, [-north[2], 0.0, north[0]])
}

/// The level through the eye on the window: the foot of the window's middle on it (px), its way from the near rail across (a unit), its way down (to
/// what is under the level), and how far along it it is drawn from and to (px from that foot).
#[derive(Clone, Copy, Debug)]
pub struct Horizon {
    pub at: [f64; 2],
    pub along: [f64; 2],
    pub down: [f64; 2],
    pub from: f64,
    pub to: f64,
}
impl Horizon {
    /// The place on it so far along, px.
    pub fn place(&self, s: f64) -> [f64; 2] {
        [self.at[0] + s * self.along[0], self.at[1] + s * self.along[1]]
    }
    /// How far along it a place of the window is, px.
    pub fn along_to(&self, p: [f64; 2]) -> f64 {
        (p[0] - self.at[0]) * self.along[0] + (p[1] - self.at[1]) * self.along[1]
    }
    /// How far under it a place of the window is, px.
    pub fn under(&self, p: [f64; 2]) -> f64 {
        (p[0] - self.at[0]) * self.down[0] + (p[1] - self.at[1]) * self.down[1]
    }
}

/// The level through the eye where it falls on the window, the near rail on the side `side` (1 the window's left): none, looking straight up or down.
pub fn horizon(lens: &Lens, side: f64) -> Option<Horizon> {
    // (A way is level where it is square to the up: on the window, a straight line whatever the bank.)
    let u = lens.laid_plane(lens.turned([0.0, 1.0, 0.0]));
    let long = u[0].hypot(u[1]).hypot(u[2]).max(1e-12);
    let u = u.map(|c| c / long);
    let flat = u[0] * u[0] + u[1] * u[1];
    if flat < 1e-9 {
        return None;
    }
    let (f, root) = (lens.focal, flat.sqrt());
    let at = [0.5 * lens.size[0] - u[2] * f * u[0] / flat, 0.5 * lens.size[1] + u[2] * f * u[1] / flat];
    let along = [side * u[1] / root, side * u[0] / root];
    let down = [-u[0] / root, u[1] / root];
    let [x0, y0, x1, y1] = lens.bounds();
    let (from, to) = clipped(at, along, [x0, y0], [x1, y1])?;
    Some(Horizon { at, along, down, from, to })
}

/// How far along a line through `at` going `along` it is in a box (its least corner and its most, px), from and to: none, missing it.
fn clipped(at: [f64; 2], along: [f64; 2], least: [f64; 2], most: [f64; 2]) -> Option<(f64, f64)> {
    let (mut from, mut to) = (f64::MIN, f64::MAX);
    for k in 0..2 {
        if along[k].abs() < 1e-12 {
            if at[k] < least[k] || at[k] > most[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((least[k] - at[k]) / along[k], (most[k] - at[k]) / along[k]);
        from = from.max(a.min(b));
        to = to.min(a.max(b));
    }
    (from < to).then_some((from, to))
}

/// Flight mode's marks, this frame: the edge's laid first (its rail's points on the window), through the glass alone.
pub fn flight(p: &mut Painter, (l, glass): (&Laid<'_>, &Glass<'_>), edged: &Edged, s: &Seen) {
    let u = p.unit;
    let level = s.going.map(|g| [g[0], 0.0, g[2]]).filter(|g| g[0].hypot(g[2]) > 1e-6);
    // (From outside, how it lies is seen: its heading alone, between the tabs.)
    if l.rail.foot {
        if let (Some(at), Some(g)) = (edged.between, level) {
            named(p, at, degrees(g, s.north, s.east));
        }
        return;
    }
    let Some(h) = horizon(l.lens, l.rail.side) else {
        // (The level off the window, climbing or diving: its heading is told all the same.)
        if let (Some(at), Some(g)) = (edged.between.filter(|q| glass.through(*q)), level) {
            named(p, at, degrees(g, s.north, s.east));
        }
        return;
    };
    let (mut h, cross) = oriented(l, edged.sign, h);
    if let Some((c, n)) = cross.filter(|(c, _)| glass.through(h.place(h.along_to(*c) + PAST * u))) {
        let end = [c[0] + n[0] * 18.0 * u, c[1] + n[1] * 18.0 * u];
        if clear(glass, end) {
            p.line(c, end, &Pen::of(CYAN, 1.0, 2.4));
        }
        h.from = h.from.max(h.along_to(c) + PAST * u);
    }
    // (Its heading: where the level part of its way meets the horizon.)
    let heading = level.and_then(|g| l.lens.way(g)).map(|at| (at, h.along_to(at)));
    // (Broken round the heading, and across the sill's two tabs where it comes down to them, its end ticks with it.)
    let gap = heading.map(|(_, s)| (s - BREAK * u, s + BREAK * u));
    let figures = edged.tabs.or(edged.figures).and_then(|[x0, y0, x1, y1]| clipped(h.at, h.along, [x0 - 5.0 * u, y0 - 7.0 * u], [x1 + 5.0 * u, y1 + 7.0 * u]));
    let gaps = merged([gap, figures]);
    let mut from = h.from;
    for (a, b) in gaps.iter().flatten() {
        line((p, glass), &h, (from, a.min(h.to)));
        from = from.max(*b);
    }
    line((p, glass), &h, (from, h.to));
    for end in gap.map_or([f64::NAN; 2], |(a, b)| [a, b]) {
        let clear = figures.is_none_or(|(a, b)| !(a..=b).contains(&end));
        let at = h.place(end);
        if (h.from..=h.to).contains(&end) && clear && glass.through(at) {
            let d = [h.down[0] * 6.0 * u, h.down[1] * 6.0 * u];
            p.line([at[0] - d[0], at[1] - d[1]], [at[0] + d[0], at[1] + d[1]], &Pen::of(CYAN, 1.0, 1.6));
        }
    }
    ticks((p, glass), &h, s, &gaps);
    if let Some(g) = level {
        said((p, glass), &h, (heading.map(|(at, _)| at), edged.between), degrees(g, s.north, s.east));
    }
}

/// Two breaks of a line (from and to, px along it) in order, made one where they meet.
fn merged(gaps: [Option<(f64, f64)>; 2]) -> [Option<(f64, f64)>; 2] {
    match gaps {
        [Some(a), Some(b)] => {
            let (a, b) = if a.0 <= b.0 { (a, b) } else { (b, a) };
            if b.0 <= a.1 { [Some((a.0, a.1.max(b.1))), None] } else { [Some(a), Some(b)] }
        }
        [a, b] => [a.or(b), None],
    }
}

/// The horizon turned to run from where it first crosses the rail (from the top of its pillar) into the glass, whatever the bank; that crossing and the
/// way into the glass there (none: it crosses no rail on the window, and is left as it is).
pub fn oriented(l: &Laid<'_>, sign: f64, mut h: Horizon) -> (Horizon, Option<([f64; 2], [f64; 2])>) {
    let cross = crossing(l, sign, &h);
    if cross.is_some_and(|(_, n)| n[0] * h.along[0] + n[1] * h.along[1] < 0.0) {
        h.along = [-h.along[0], -h.along[1]];
        (h.from, h.to) = (-h.to, -h.from);
    }
    (h, cross)
}

/// Where the horizon crosses the rail on the window, from the top of its pillar, and the way into the glass there.
fn crossing(l: &Laid<'_>, sign: f64, h: &Horizon) -> Option<([f64; 2], [f64; 2])> {
    let on = &l.on[..];
    (0..on.len().saturating_sub(1)).find_map(|k| {
        let (a, b) = (on[k]?, on[k + 1]?);
        let (da, db) = (h.under(a), h.under(b));
        if da * db > 0.0 || da == db {
            return None;
        }
        let t = da / (da - db);
        Some(([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])], inward(on, k, sign)?))
    })
}

/// How bright the horizon is at a share of its way from where it is drawn from to where it ends, as the second round's gradient along it: .3 by the
/// rail, whole from .42 to .58 of it, .2 at its far end.
fn bright(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let b = if t < 0.42 {
        0.3 + (0.85 - 0.3) * t / 0.42
    } else if t <= 0.58 {
        0.85
    } else {
        0.85 + (0.2 - 0.85) * (t - 0.58) / 0.42
    };
    b as f32
}

/// A piece of the horizon, from and to so far along it (px), in steps of some 24 points, each as bright as at its middle along the whole line drawn; none
/// off the glass.
fn line((p, glass): (&mut Painter, &Glass<'_>), h: &Horizon, (from, to): (f64, f64)) {
    let u = p.unit;
    if to - from < u {
        return;
    }
    let mut points = [[0.0; 2]; 96];
    let n = (((to - from) / (24.0 * u)).ceil() as usize).clamp(1, points.len() - 1);
    for (k, q) in points.iter_mut().take(n + 1).enumerate() {
        *q = h.place(from + (to - from) * k as f64 / n as f64);
    }
    let (step, whole) = ((to - from) / n as f64, (h.to - h.from).max(u));
    let on = points.map(|q| glass.through(q));
    let pen = Pen::of(CYAN, 1.0, 1.4);
    let mut k = 0;
    while k < n {
        // (From one place on the glass as far as the last beside it.)
        let long = on[k..=n].iter().take_while(|q| **q).count();
        if long > 1 {
            p.path_faded(&points[k..k + long], &pen, false, &|i| bright((from + ((k + i) as f64 + 0.5) * step - h.from) / whole));
        }
        k += long.max(1);
    }
}

/// Whether a place is on the glass, clear of the sill's figures.
fn clear(glass: &Glass<'_>, q: [f64; 2]) -> bool {
    glass.through(q) && !glass.on_tabs([q[0], q[1], q[0], q[1]], 6.0 * glass.unit)
}
/// The ticks every 10° where those ways meet the horizon on the glass, none in its breaks nor by the rail; N, E, S and W named under theirs, not over the
/// sill's figures.
fn ticks((p, glass): (&mut Painter, &Glass<'_>), h: &Horizon, s: &Seen, gaps: &[Option<(f64, f64)>; 2]) {
    let u = p.unit;
    let small = Ink { size: SMALL, colour: PALE, alpha: 1.0, spacing: 0.0 };
    for k in 0..36 {
        let (sin, cos) = (k as f64 * 10f64.to_radians()).sin_cos();
        let way = [0, 1, 2].map(|i| cos * s.north[i] + sin * s.east[i]);
        let Some(at) = glass.lens.way(way) else { continue };
        let along = h.along_to(at);
        if along < h.from + 10.0 * u || along > h.to || gaps.iter().flatten().any(|(a, b)| (a - 4.0 * u..b + 4.0 * u).contains(&along)) {
            continue;
        }
        let name = ["N", "E", "S", "W"].get(k / 9).filter(|_| k % 9 == 0);
        let long = if name.is_some() { 8.0 } else { 4.0 };
        let pen = Pen::of(CYAN, if name.is_some() { 0.9 } else { 0.55 }, 1.2);
        let under = |far: f64| [at[0] + h.down[0] * far * u, at[1] + h.down[1] * far * u];
        let beside = |q: [f64; 2], x: f64| [q[0] + h.along[0] * x * u, q[1] + h.along[1] * x * u];
        if glass.through(at) && clear(glass, under(long)) {
            p.line(at, under(long), &pen);
        }
        if let Some(name) =
            name.filter(|_| glass.through(at) && [[-8.0, 11.0], [8.0, 11.0], [-8.0, 24.0], [8.0, 24.0]].iter().all(|[x, far]| clear(glass, beside(under(*far), *x))))
        {
            p.word(under(21.0), name, &small, Align::Middle);
        }
    }
}

/// The heading of a level way, whole degrees from north toward east (0 to 359).
pub fn degrees(way: [f64; 3], north: [f64; 3], east: [f64; 3]) -> u32 {
    let d = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    (d(way, east).atan2(d(way, north)).to_degrees().rem_euclid(360.0).round() as u32) % 360
}

/// The heading under where it goes: a triangle 12 points under the horizon, its figure 34 under; where that is not on the glass or is over the sill's
/// figures, its figure between the sill's tabs.
fn said((p, glass): (&mut Painter, &Glass<'_>), h: &Horizon, (at, between): (Option<[f64; 2]>, Option<[f64; 2]>), heading: u32) {
    let u = p.unit;
    let off = |at: [f64; 2], down: f64, along: f64| [at[0] + (h.down[0] * down + h.along[0] * along) * u, at[1] + (h.down[1] * down + h.along[1] * along) * u];
    if let Some(at) = at.filter(|at| [-14.0, 14.0].iter().all(|x| clear(glass, off(*at, 38.0, *x)) && clear(glass, off(*at, 24.0, *x)))) {
        p.path(&[off(at, 12.5, 0.0), off(at, 17.5, -3.5), off(at, 17.5, 3.5)], &Pen::of(CYAN, 1.0, 1.4), true);
        p.line(off(at, 14.0, 0.0), off(at, 17.0, 0.0), &Pen::of(CYAN, 1.0, 2.6));
        named(p, off(at, 34.0, 0.0), heading);
    } else if let Some(place) = between.filter(|q| glass.through(*q)) {
        named(p, place, heading);
    }
}
/// A heading, degrees, its middle there.
fn named(p: &mut Painter, at: [f64; 2], heading: u32) {
    let mut w = Words::default();
    let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{heading:03}"));
    p.word(at, w.as_str(), &Ink { size: SAID, colour: PALE, alpha: 1.0, spacing: 0.0 }, Align::Middle);
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::moment::At;

    fn lens(yaw: f64, pitch: f64, roll: f64) -> Lens {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
        Lens { eye: [0.0; 3], axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [1584.0, 861.0], still: None }
    }

    /// The horizon on the window is the level: every level way in front falls on its line, at any bank and pitch; what is under the level falls on its
    /// down side; level, it lies across the window, the near rail's side first.
    #[test]
    fn the_horizon_is_the_level() {
        for (yaw, pitch, roll) in [(0.0, 0.0, 0.0), (0.7, 0.2, 0.4), (-2.0, -0.3, -0.6), (3.0, 0.5, 1.2)] {
            let l = lens(yaw, pitch, roll);
            let h = horizon(&l, 1.0).expect("a horizon");
            for k in 0..72 {
                let a = k as f64 * 5f64.to_radians();
                let way = [a.cos(), 0.0, a.sin()];
                if let Some(at) = l.way(way).filter(|a| a[0].abs() < 1e5 && a[1].abs() < 1e5) {
                    assert!(h.under(at).abs() < 1e-6, "{yaw} {pitch} {roll}: the level way {a} falls {} px off it", h.under(at));
                    if let Some(low) = l.way([a.cos(), -0.05, a.sin()]) {
                        assert!(h.under(low) > 0.0, "{yaw} {pitch} {roll}: a way under the level falls over it");
                    }
                }
            }
        }
        let h = horizon(&lens(0.0, 0.0, 0.0), 1.0).expect("a horizon");
        assert!((h.at[1] - 430.5).abs() < 1e-9 && h.along == [1.0, 0.0] && h.down == [0.0, 1.0] && h.from < -700.0 && h.to > 700.0, "{h:?}");
        assert_eq!(horizon(&lens(0.0, 0.0, 0.0), -1.0).expect("a horizon").along, [-1.0, 0.0]);
        assert!(horizon(&lens(0.0, core::f64::consts::FRAC_PI_2, 0.0), 1.0).is_none(), "looking straight down");
    }

    /// A heading is degrees from north toward east: the way east is 90, west 270, a little west of north 350.
    #[test]
    fn a_heading_is_from_north_toward_east() {
        let (north, east) = ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0]);
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            [c * north[0] + s * east[0], 0.0, c * north[2] + s * east[2]]
        };
        assert_eq!([0.0, 90.0, 180.0, 270.0, 350.0, 359.7].map(|d| degrees(at(d), north, east)), [0, 90, 180, 270, 350, 0]);
    }

    /// North on the chart at the eye leans to the pole, square to the up; east is north × up, the way the planet turns (`whereabouts::bearing_of`), to
    /// one's right facing north on a chart of right-handed axes: so at a place 40° north on a ball whose pole is its land's y, the chart turned 30° about
    /// the up there.
    #[test]
    fn north_leans_to_the_pole_and_east_is_to_its_right() {
        let (lat, turned) = (40f64.to_radians(), 30f64.to_radians());
        let up = [lat.cos(), lat.sin(), 0.0];
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let toward_pole = [-lat.sin(), lat.cos(), 0.0];
        let east = cross(toward_pole, up);
        // (The chart's axes there, right-handed: facing north its right is east and its back south; turned about the up.)
        let (s, c) = turned.sin_cos();
        let right = [0, 1, 2].map(|i| c * east[i] + s * toward_pole[i]);
        let back = [0, 1, 2].map(|i| -c * toward_pole[i] + s * east[i]);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        assert!((dot(cross(right, up), back) - 1.0).abs() < 1e-12, "right-handed");
        let (n, e) = compass([0.0, 1.0, 0.0], [right, up, back], up);
        let land = |v: [f64; 3]| [0, 1, 2].map(|i| v[0] * right[i] + v[2] * back[i]);
        assert!((dot(land(n), toward_pole) - 1.0).abs() < 1e-9, "north on the land {:?}", land(n));
        assert!((dot(land(e), east) - 1.0).abs() < 1e-9 && east[2] < 0.0, "east on the land {:?}, the planet's way {east:?}", land(e));
        assert_eq!(degrees(e, n, e), 90);
    }
}
