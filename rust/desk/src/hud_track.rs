//! The jumper's track on the land, for its HUD in flight mode (rust/docs/systems/the-jumpers-hud.md, phase 2; the second round's `track` in
//! docs/jumper-plan/14-hud/edge.html): where it will be every 15 s up to 2 min, along its way over the land now, bent as it turns now; the land's height
//! there read by a reader of its own (none where its squares are not held: no line off the land); each a line 120 m long across its way, laid on the
//! planet's ball as the frame draws the land and seen from the eye. None behind the planet's edge, nor behind the hills and woods the sight knows.
use world::moment::{At, Chart};
use world::worlds::{Ground, Placed, Squares, Which};

use crate::sight::Sight;

/// So many marks, so many seconds apart; half a line's length across its way, m.
pub const MARKS: usize = 8;
pub const EVERY: f64 = 15.0;
const HALF: f64 = 60.0;
/// Under this speed over the land, m/s, no track is said.
const STILL: f64 = 1.0;
/// Each mark's ground is read anew every so many frames, in turn (two marks a frame), and at once where it has moved this far (m) since or was not
/// held; else kept.
const IN_TURN: usize = 4;
const KEPT: f64 = 200.0;

/// A mark of the track: its line's two ends as the eye sees them (on the chart's axes at the eye, m from it: a way as `Lens::turned` takes it); in how many
/// seconds it is there; how far along its way, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub ends: [[f64; 3]; 2],
    pub after: f64,
    pub far: f64,
}

/// The land it is read on, this frame: the world's place and its chart, its squares, its radius (m), its sea's top (m over the gate's ground), the sight
/// (none where it was not looked this frame).
pub struct Land<'a> {
    pub place: &'a Placed,
    pub chart: &'a Chart,
    pub squares: Option<&'a Squares>,
    pub radius: f64,
    pub sea: Option<f64>,
    pub sight: Option<&'a Sight>,
}

/// The track kept from frame to frame: its reader of the land (made the first time it is asked, some 6 MB); each mark's ground as last read (where, a
/// way from the planet's middle, and how high, m), on which world; how many frames it has laid; this frame's marks.
#[derive(Default)]
pub struct Track {
    ground: Option<Ground>,
    read: [Option<([f64; 3], f64)>; MARKS],
    of: Option<Which>,
    frames: usize,
    pub marks: [Option<Mark>; MARKS],
}

impl Track {
    /// At how many of its places the land's height is held, as last read (hidden or not).
    pub fn held(&self) -> usize {
        self.read.iter().flatten().count()
    }

    /// This frame's marks, seen from the eye `at`, of a jumper at `from` on the chart (its height m) going `v` (on the chart, m/s), turning `turn` about
    /// the up (radians a second, to its left): those within half a turn.
    pub fn beat(&mut self, land: &Land<'_>, at: &At, (from, v, turn): ([f64; 3], [f64; 3], f64)) {
        self.marks = [None; MARKS];
        let speed = v[0].hypot(v[2]);
        let Some(squares) = land.squares.filter(|_| speed > STILL) else { return };
        let ground = self.ground.get_or_insert_with(|| Ground::new(land.place.mapped.map.size));
        let which = land.place.mapped.facts.which;
        if self.of.replace(which) != Some(which) {
            self.read = [None; MARKS];
        }
        self.frames += 1;
        let r = land.radius;
        let eye = scale(at.up, r + at.y);
        // (Near to far: the squares one reads are much those of the one before.)
        for (k, mark) in self.marks.iter_mut().enumerate() {
            let after = EVERY * (k + 1) as f64;
            if (turn * after).abs() > core::f64::consts::PI {
                break;
            }
            let ([dx, dz], [tx, tz]) = bent([v[0], v[2]], turn, after);
            let c = [from[0] + dx, from[2] + dz];
            let way = land.chart.way(c, r);
            // (Its ground read anew in its turn, or where it has moved far since; else as it was.)
            let due = k % IN_TURN == self.frames % IN_TURN;
            let g = match self.read[k] {
                Some((was, g)) if !due && r * length(sub(was, way)) < KEPT => g,
                _ if ground.hold(land.place, way, |key| squares.get(key)) => {
                    let g = ground.bed(land.place, way);
                    self.read[k] = Some((way, g));
                    g
                }
                _ => {
                    self.read[k] = None;
                    continue;
                }
            };
            let g = land.sea.map_or(g, |s| g.max(s));
            // (Behind the planet's edge: its line of sight dips under the ground there, the sea and the eye's own height.)
            let low = r + land.sea.unwrap_or(0.0).min(g).min(at.y) - 1.0;
            if beyond(eye, scale(way, r + g), low) {
                continue;
            }
            // (Behind hills or woods the sight knows: a line as wide as it is long, no higher than its ground.)
            let c3 = [c[0], g, c[1]];
            if land.sight.is_some_and(|s| s.in_view(c3, HALF) && !s.shows_under(c3, HALF, g)) {
                continue;
            }
            let end = |side: f64| seen_from(land.chart, at, r, [c[0] - side * HALF * tz, c[1] + side * HALF * tx], g);
            *mark = Some(Mark { ends: [end(-1.0), end(1.0)], after, far: speed * after });
        }
    }
}

/// A place of the land (on the chart, m over the gate's ground) as the eye `at` sees it: on the planet's ball, as the frame draws the land (`rel = (R + h)
/// d - (R + y) up`, on the chart's axes at the eye: `pass_pack_corners.wgsl`), m from the eye on those axes (a way as `Lens::turned` takes it).
pub fn seen_from(chart: &Chart, at: &At, r: f64, c: [f64; 2], g: f64) -> [f64; 3] {
    let frame = chart.frame(at.up);
    let d = sub(scale(chart.way(c, r), r + g), scale(at.up, r + at.y));
    [dot(frame[0], d), dot(frame[1], d), dot(frame[2], d)]
}

/// Where a way `v` (m/s, on the chart) turning `w` (radians a second about the up, to its left) takes it in `t` seconds, m; and its way then, a unit.
pub fn bent([vx, vz]: [f64; 2], w: f64, t: f64) -> ([f64; 2], [f64; 2]) {
    let a = w * t;
    let (s, c) = a.sin_cos();
    let speed = vx.hypot(vz).max(1e-9);
    let way = [(vx * c + vz * s) / speed, (-vx * s + vz * c) / speed];
    if w.abs() < 1e-9 {
        return ([vx * t, vz * t], way);
    }
    // (1 - cos a, kept exact however small the turn.)
    let less = 2.0 * (0.5 * a).sin().powi(2);
    ([(vx * s + vz * less) / w, (-vx * less + vz * s) / w], way)
}

/// Whether a place `p` is behind the planet's edge from the eye at `e` (both from the planet's middle, m): the line between them dips under `low`.
fn beyond(e: [f64; 3], p: [f64; 3], low: f64) -> bool {
    let w = sub(p, e);
    let t = -dot(e, w) / dot(w, w).max(1e-9);
    (0.0..1.0).contains(&t) && dot(add(e, scale(w, t)), add(e, scale(w, t))) < low * low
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Turning to its left (yaw growing), its track bends to its left: going north (along -z), its places lie ever further west (-x), each as far from the
    /// turn's middle; turning none, a straight line; a turn as small as a ten-thousandth of a radian a second still bends it at two minutes.
    #[test]
    fn a_turn_bends_the_track_the_way_it_turns() {
        let v = [0.0, -100.0];
        let (straight, way) = bent(v, 0.0, 60.0);
        assert!((straight[0]).abs() < 1e-9 && (straight[1] + 6000.0).abs() < 1e-9 && (way[1] + 1.0).abs() < 1e-12);
        let w = 0.02;
        let radius = 100.0 / w;
        let mut last = 0.0;
        for t in [15.0, 30.0, 60.0, 90.0] {
            let ([x, z], way) = bent(v, w, t);
            assert!(x < last, "at {t} s it went to {x}, {z}: not ever further to its left");
            last = x;
            // (Its turn's middle is to its left, `radius` off: west of where it began.)
            let d = (x + radius).hypot(z);
            assert!((d - radius).abs() < 1e-6, "at {t} s, {d} m from the turn's middle, not {radius}");
            let a = w * t;
            assert!((way[0] + a.sin()).abs() < 1e-9 && (way[1] + a.cos()).abs() < 1e-9, "its way at {t} s: {way:?}");
        }
        let ([x, _], _) = bent([0.0, -300.0], 1e-4, 120.0);
        assert!((x + 0.5 * 300.0 * 1e-4 * 120.0 * 120.0).abs() < 1.0, "a small turn, {x} m aside at two minutes");
    }

    /// A place of the land lies on the planet's ball as the eye sees it: straight under the eye, its height under it; 36 km off along the chart's x on a
    /// ball of 6,371 km, as far across and as far down as the angle it is round the ball says (some 102 m under the level), from an eye 300 m up.
    #[test]
    fn a_mark_lies_on_the_ball_as_the_land_is_drawn() {
        let (chart, r) = (Chart::default(), 6.371e6);
        let at = At { up: chart.way([0.0, 0.0], r), y: 300.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let under = seen_from(&chart, &at, r, [0.0, 0.0], 40.0);
        assert!(under[0].abs() < 1e-6 && (under[1] + 260.0).abs() < 1e-6 && under[2].abs() < 1e-6, "under the eye: {under:?}");
        let (s, g) = (36_000.0, 25.0);
        let a = s / r;
        let far = seen_from(&chart, &at, r, [s, 0.0], g);
        let (across, down) = ((r + g) * a.sin(), (r + g) * a.cos() - (r + 300.0));
        assert!((far[0] - across).abs() < 1e-3 && (far[1] - down).abs() < 1e-3 && far[2].abs() < 1e-3, "36 km off: {far:?}, the ball's {across} {down}");
        assert!((down - (g - 300.0) + s * s / (2.0 * r)).abs() < 1.0, "fallen {} m under its height", g - 300.0 - down);
    }

    /// Behind the planet's edge: a place on the far side of a ball of 1,000 km from an eye 100 m over it, one 30 km off (its horizon is 14 km off) and one
    /// 5 km off.
    #[test]
    fn what_is_past_the_planet_s_edge_is_hidden() {
        let r = 1.0e6;
        let e = [0.0, r + 100.0, 0.0];
        let on = |s: f64| scale([(s / r).sin(), (s / r).cos(), 0.0], r);
        assert!(beyond(e, scale([0.0, -1.0, 0.0], r), r - 1.0), "the far side");
        assert!(beyond(e, on(30_000.0), r - 1.0), "30 km off");
        assert!(!beyond(e, on(5_000.0), r - 1.0), "5 km off");
    }
}
