//! The HUD in flight mode (rust/docs/systems/the-jumpers-hud.md, phase 2; the second round's `horizonLine` and `track` in docs/jumper-plan/14-hud/edge.html):
//! the level through the eye, a line out of the near rail's tick across the glass, broken round the heading; ticks every 10° where those ways are on it,
//! N, E, S and W named; the heading under where it goes; its track on the land every 15 s, the minutes named. In the second round's points.
use crate::hud::Lens;
use crate::hud_edge::{Laid, inward};
use crate::hud_painter::{Align, CYAN, Ink, PALE, Painter, Pen, Words};
use crate::hud_track::{MARKS, Mark};

/// The letters' sizes, by their place in `hud::SIZES`.
const SAID: usize = 2;
const SMALL: usize = 3;
const TINY: usize = 4;
/// Half the break in the horizon round the heading, points; the line drawn this far past the rail's tick.
const BREAK: f64 = 92.0;
const PAST: f64 = 20.0;
/// How far apart two lines of the track must be on the window for the quarter between minutes to be drawn, points.
const APART: f64 = 30.0;
/// The minutes among the track's marks (each 15 s): one and two.
const MINUTES: [usize; 2] = [3, 7];

/// What flight mode shows of the world, on the chart at the eye: the level ways north and east; where it goes (its level part is its heading); its
/// track's marks; the box the figures by the nose take on the window (left, top, right, bottom; px), kept clear.
pub struct Seen<'a> {
    pub north: [f64; 3],
    pub east: [f64; 3],
    pub going: Option<[f64; 3]>,
    pub track: &'a [Option<Mark>; MARKS],
    pub figures: Option<[f64; 4]>,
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
    let u = lens.turned([0.0, 1.0, 0.0]);
    let flat = u[0] * u[0] + u[1] * u[1];
    if flat < 1e-9 {
        return None;
    }
    let (f, root) = (lens.focal, flat.sqrt());
    let at = [0.5 * lens.size[0] - u[2] * f * u[0] / flat, 0.5 * lens.size[1] + u[2] * f * u[1] / flat];
    let along = [side * u[1] / root, side * u[0] / root];
    let down = [-u[0] / root, u[1] / root];
    let (from, to) = clipped(at, along, [0.0; 2], lens.size)?;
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

/// Flight mode's marks, this frame: the edge's laid first (its rail's points on the window; `sign`, the side of it the glass is on).
pub fn flight(p: &mut Painter, l: &Laid<'_>, sign: f64, s: &Seen<'_>) {
    let u = p.unit;
    let Some(h) = horizon(l.lens, l.rail.side) else {
        track(p, l.lens, s, None);
        return;
    };
    let (mut h, cross) = oriented(l, sign, h);
    if let Some((c, n)) = cross {
        p.line(c, [c[0] + n[0] * 18.0 * u, c[1] + n[1] * 18.0 * u], &Pen::of(CYAN, 1.0, 2.4));
        h.from = h.from.max(h.along_to(c) + PAST * u);
    }
    // (Its heading: where the level part of its way meets the horizon.)
    let level = s.going.map(|g| [g[0], 0.0, g[2]]).filter(|g| g[0].hypot(g[2]) > 1e-6);
    let heading = level.and_then(|g| l.lens.way(g)).map(|at| (at, h.along_to(at)));
    track(p, l.lens, s, Some((&h, heading.map(|(_, s)| s))));
    // (Broken round the heading, and across the figures by the nose where it meets them.)
    let gap = heading.map(|(_, s)| (s - BREAK * u, s + BREAK * u));
    let figures = s.figures.and_then(|[x0, y0, x1, y1]| clipped(h.at, h.along, [x0, y0], [x1, y1]));
    let gaps = merged([gap, figures]);
    let mut from = h.from;
    for (a, b) in gaps.iter().flatten() {
        line(p, &h, (from, a.min(h.to)));
        from = from.max(*b);
    }
    line(p, &h, (from, h.to));
    for end in gap.map_or([f64::NAN; 2], |(a, b)| [a, b]) {
        let clear = figures.is_none_or(|(a, b)| !(a..=b).contains(&end));
        if (h.from..=h.to).contains(&end) && clear {
            let at = h.place(end);
            let d = [h.down[0] * 6.0 * u, h.down[1] * 6.0 * u];
            p.line([at[0] - d[0], at[1] - d[1]], [at[0] + d[0], at[1] + d[1]], &Pen::of(CYAN, 1.0, 1.6));
        }
    }
    ticks(p, l.lens, &h, s, &gaps);
    if let (Some((at, _)), Some(g)) = (heading, level) {
        said(p, &h, at, degrees(g, s.north, s.east));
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

/// A piece of the horizon, from and to so far along it (px), in steps of some 24 points, each as bright as at its middle along the whole line drawn.
fn line(p: &mut Painter, h: &Horizon, (from, to): (f64, f64)) {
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
    p.path_faded(&points[..=n], &Pen::of(CYAN, 1.0, 1.4), false, &|i| bright((from + (i as f64 + 0.5) * step - h.from) / whole));
}

/// The ticks every 10° where those ways meet the horizon, none in its breaks nor by the rail; N, E, S and W named under theirs.
fn ticks(p: &mut Painter, lens: &Lens, h: &Horizon, s: &Seen<'_>, gaps: &[Option<(f64, f64)>; 2]) {
    let u = p.unit;
    let small = Ink { size: SMALL, colour: PALE, alpha: 1.0, spacing: 0.0 };
    for k in 0..36 {
        let (sin, cos) = (k as f64 * 10f64.to_radians()).sin_cos();
        let way = [0, 1, 2].map(|i| cos * s.north[i] + sin * s.east[i]);
        let Some(at) = lens.way(way) else { continue };
        let along = h.along_to(at);
        if along < h.from + 10.0 * u || along > h.to || gaps.iter().flatten().any(|(a, b)| (a - 4.0 * u..b + 4.0 * u).contains(&along)) {
            continue;
        }
        let name = ["N", "E", "S", "W"].get(k / 9).filter(|_| k % 9 == 0);
        let long = if name.is_some() { 8.0 } else { 4.0 };
        let pen = Pen::of(CYAN, if name.is_some() { 0.9 } else { 0.55 }, 1.2);
        p.line(at, [at[0] + h.down[0] * long * u, at[1] + h.down[1] * long * u], &pen);
        if let Some(name) = name {
            p.word([at[0] + h.down[0] * 21.0 * u, at[1] + h.down[1] * 21.0 * u], name, &small, Align::Middle);
        }
    }
}

/// The heading of a level way, whole degrees from north toward east (0 to 359).
pub fn degrees(way: [f64; 3], north: [f64; 3], east: [f64; 3]) -> u32 {
    let d = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    (d(way, east).atan2(d(way, north)).to_degrees().rem_euclid(360.0).round() as u32) % 360
}

/// The heading under where it goes: a triangle 12 points under the horizon, its figure 34 under.
fn said(p: &mut Painter, h: &Horizon, at: [f64; 2], heading: u32) {
    let u = p.unit;
    let off = |down: f64, along: f64| [at[0] + (h.down[0] * down + h.along[0] * along) * u, at[1] + (h.down[1] * down + h.along[1] * along) * u];
    let pen = Pen::of(CYAN, 1.0, 1.4);
    p.path(&[off(12.5, 0.0), off(17.5, -3.5), off(17.5, 3.5)], &pen, true);
    p.line(off(14.0, 0.0), off(17.0, 0.0), &Pen::of(CYAN, 1.0, 2.6));
    let mut w = Words::default();
    let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{heading:03}"));
    p.word(off(34.0, 0.0), w.as_str(), &Ink { size: SAID, colour: PALE, alpha: 1.0, spacing: 0.0 }, Align::Middle);
}

/// Which of the track's marks are drawn, by where their lines' middles fall on the window (none: not seen): the minutes always; a quarter between only
/// where it is `apart` (px) from the line drawn nearer and from the next minute's.
pub fn chosen(middles: &[Option<[f64; 2]>; MARKS], apart: f64) -> [bool; MARKS] {
    let mut drawn = [false; MARKS];
    let mut last: Option<[f64; 2]> = None;
    let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) >= apart;
    for k in 0..MARKS {
        let Some(m) = middles[k] else { continue };
        let minute = MINUTES.contains(&k);
        let next = MINUTES.iter().find(|&&n| n > k).and_then(|&n| middles[n]);
        if minute || (last.is_none_or(|l| far(l, m)) && next.is_none_or(|n| far(n, m))) {
            drawn[k] = true;
            last = Some(m);
        }
    }
    drawn
}

/// The track's lines on the land: the minutes brighter; the first minute named with how far, or the farthest line before it where it is not drawn; the
/// second named. None on the figures by the nose, nor under the heading (`horizon`: the horizon and how far along it the heading is).
fn track(p: &mut Painter, lens: &Lens, s: &Seen<'_>, horizon: Option<(&Horizon, Option<f64>)>) {
    let u = p.unit;
    let near = |e: [f64; 2]| e[0].abs() < 4.0 * lens.size[0] && e[1].abs() < 4.0 * lens.size[1];
    let clear = |m: [f64; 2]| {
        let on_figures = s.figures.is_some_and(|[x0, y0, x1, y1]| (x0..=x1).contains(&m[0]) && (y0..=y1).contains(&m[1]));
        let under_heading = horizon.is_some_and(|(h, at)| at.is_some_and(|a| (h.along_to(m) - a).abs() <= 22.0 * u && (8.0 * u..=40.0 * u).contains(&h.under(m))));
        !on_figures && !under_heading
    };
    let ends: [Option<[[f64; 2]; 2]>; MARKS] = core::array::from_fn(|k| {
        let m = s.track[k]?;
        let (a, b) = (lens.on_window(lens.turned(m.ends[0]))?, lens.on_window(lens.turned(m.ends[1]))?);
        (near(a) && near(b) && clear([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])])).then_some([a, b])
    });
    let middles = ends.map(|e| e.map(|[a, b]| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]));
    let drawn = chosen(&middles, APART * u);
    // (The line named with how far: the first minute's, else the farthest before it.)
    let named = if drawn[MINUTES[0]] { Some(MINUTES[0]) } else { (0..MINUTES[0]).rev().find(|&k| drawn[k]) };
    let mut w = Words::default();
    for k in (0..MARKS).filter(|&k| drawn[k]) {
        let (Some([a, b]), Some(m)) = (ends[k], s.track[k]) else { continue };
        let (alpha, width) = match k {
            3 => (0.95, 2.0),
            7 => (0.45, 1.5),
            _ => (0.6, 1.5),
        };
        p.line(a, b, &Pen::of(CYAN, alpha, width));
        let right = if a[0] >= b[0] { a } else { b };
        w.clear();
        if named == Some(k) {
            let _ = match k {
                3 => core::fmt::Write::write_fmt(&mut w, format_args!("1 min · {:.1} km", m.far / 1000.0)),
                _ => core::fmt::Write::write_fmt(&mut w, format_args!("{:.0} s · {:.1} km", m.after, m.far / 1000.0)),
            };
            p.word([right[0] + 12.0 * u, right[1] + 5.0 * u], w.as_str(), &Ink { size: SMALL, colour: PALE, alpha: 1.0, spacing: 0.0 }, Align::Start);
        } else if k == MINUTES[1] {
            p.word([right[0] + 10.0 * u, right[1] + 5.0 * u], "2 min", &Ink { size: TINY, colour: PALE, alpha: 0.75, spacing: 0.0 }, Align::Start);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::moment::At;

    fn lens(yaw: f64, pitch: f64, roll: f64) -> Lens {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
        Lens { eye: [0.0; 3], axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [1584.0, 861.0] }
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

    /// The quarters drawn as the second round's: at 30.4 m/s and 616 m up, level, its lines (11 px a degree there) at 45 s, a minute, 75 s and two; those at
    /// 15 and 30 s under the sill, those at 90 and 105 s too near the lines beside them.
    #[test]
    fn the_quarters_are_chosen_as_the_second_round_s() {
        let middles: [Option<[f64; 2]>; MARKS] = core::array::from_fn(|k| {
            let d = 30.4 * EVERY_S * (k + 1) as f64;
            let y = 300.0 + (616.0 / d).atan().to_degrees() * 11.0;
            (y < 652.0).then_some([792.0, y])
        });
        let drawn = chosen(&middles, 30.0);
        let seconds: Vec<u32> = (0..MARKS).filter(|&k| drawn[k]).map(|k| 15 * (k as u32 + 1)).collect();
        assert_eq!(seconds, [45, 60, 75, 120]);
    }
    const EVERY_S: f64 = crate::hud_track::EVERY;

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
