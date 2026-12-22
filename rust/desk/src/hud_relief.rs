//! The HUD's relief in hover (rust/docs/systems/the-jumpers-hud.md, phase 3; the second round's `holo` in docs/jumper-plan/14-hud/edge.html): the
//! ground under the jumper as a hologram on a beam out of the sill's middle notch, brighter where higher, too steep to set down hatched amber, the gate
//! on it where it is, the jumper over the spot under it. Its heights read on a grid fixed to the land, a few of its points a frame, nearest first, and
//! kept; the plate laid from them each frame, fixed to the glass as the rail is.
use world::moment::Chart;
use world::worlds::Which;

use crate::hud_edge::{Laid, inward};
use crate::hud_painter::{AMBER, CYAN, GOLD, Painter, Pen};

/// The plate's radii (m): the least that is so many times the jumper's radio height.
pub const RADII: [f64; 5] = [25.0, 50.0, 100.0, 200.0, 400.0];
const PER_HEIGHT: f64 = 5.0;
/// The grid's cells across the plate's radius.
const CELLS: i64 = 8;
/// Its slots along a side: a cell's slot is its place on the land modulo so many, more than the cells a plate reaches across.
const SIDE: usize = 20;
/// How many of the grid's points are read a frame.
pub const READS: usize = 32;
/// Too steep to set down: a slope over 15°, rise over run (a guess: the jumper has no rule for it yet).
pub const STEEP: f64 = 0.267_949_192;
/// The plate in the second round's points: half its width; how deep it is; how far into the glass its front is, and the beam's foot; how far a rise
/// lifts it at most (eased); a rise that lights it whole, over the plate's width.
const WIDE: f64 = 200.0;
const DEEP: f64 = 96.0;
const FRONT: f64 = 50.0;
const FOOT: f64 = 6.0;
const EASE: f64 = 60.0;
const LIGHT: f64 = 42.0;
/// The mesh: lines across and along it, pieces in each.
const ACROSS: usize = 12;
const ALONG: usize = 14;
const PIECES: usize = 28;
/// The mesh's dark edge, points: thin, so many lines close together stay cyan.
const MESH_EDGE: f64 = 0.4;
/// The rim's four arcs, radians round the plate from its right, far side up (the mockup's gaps between them).
const ARCS: [(f64, f64); 4] = [(0.16, 1.5), (1.7, 3.05), (3.3, 4.5), (4.92, 6.12)];

/// The heights under the jumper, kept from frame to frame: each slot the cell it holds (its place over the cell's size, on the chart) and its ground's
/// height there (m over the gate's ground); what the grid is of (its world, its chart, its radius's place in `RADII`).
pub struct Relief {
    slots: [Option<([i64; 2], f64)>; SIDE * SIDE],
    of: Option<(Which, Chart, usize)>,
}
impl Default for Relief {
    fn default() -> Relief {
        Relief { slots: [None; SIDE * SIDE], of: None }
    }
}
impl Relief {
    /// The radius's place in `RADII` for a height over the ground (m).
    pub fn radius_for(high: f64) -> usize {
        RADII.iter().position(|r| *r >= PER_HEIGHT * high).unwrap_or(RADII.len() - 1)
    }
    /// This frame's reads, for the grid of a world, a chart and a radius about a place of the chart (m): at most `READS` of the points it lacks round
    /// the place read (`read`: its ground's height there; none, not there yet), nearest first. How many were tried.
    pub fn beat(&mut self, of: (Which, Chart, usize), at: [f64; 2], read: &mut dyn FnMut([f64; 2]) -> Option<f64>) -> usize {
        if self.of != Some(of) {
            self.slots = [None; SIDE * SIDE];
            self.of = Some(of);
        }
        let size = RADII[of.2] / CELLS as f64;
        let middle = [(at[0] / size).round() as i64, (at[1] / size).round() as i64];
        let mut tried = 0;
        for ring in 0..=CELLS + 1 {
            for k in 0..ring_cells(ring) {
                let [dx, dz] = ring_cell(ring, k);
                if dx * dx + dz * dz > (CELLS + 2) * (CELLS + 2) {
                    continue;
                }
                let key = [middle[0] + dx, middle[1] + dz];
                let slot = slot_of(key);
                if self.slots[slot].is_some_and(|(k, _)| k == key) {
                    continue;
                }
                if tried == READS {
                    return tried;
                }
                tried += 1;
                if let Some(g) = read([key[0] as f64 * size, key[1] as f64 * size]) {
                    self.slots[slot] = Some((key, g));
                }
            }
        }
        tried
    }
    /// How many of its points are read.
    pub fn held(&self) -> usize {
        self.slots.iter().flatten().count()
    }
    /// The ground's height at a place of the chart (m), from the four points round it; none, one of them not read.
    pub fn height(&self, p: [f64; 2]) -> Option<f64> {
        let size = RADII[self.of?.2] / CELLS as f64;
        let (fx, fz) = (p[0] / size, p[1] / size);
        let (i, j) = (fx.floor() as i64, fz.floor() as i64);
        let (tx, tz) = (fx - i as f64, fz - j as f64);
        let g = |key: [i64; 2]| self.slots[slot_of(key)].filter(|(k, _)| *k == key).map(|(_, g)| g);
        let (a, b, c, d) = (g([i, j])?, g([i + 1, j])?, g([i, j + 1])?, g([i + 1, j + 1])?);
        Some((a + (b - a) * tx) * (1.0 - tz) + (c + (d - c) * tx) * tz)
    }
    /// How steep the ground is there, rise over run, over a cell either way; none, not read.
    pub fn slope(&self, p: [f64; 2]) -> Option<f64> {
        let e = RADII[self.of?.2] / CELLS as f64;
        let dx = self.height([p[0] + e, p[1]])? - self.height([p[0] - e, p[1]])?;
        let dz = self.height([p[0], p[1] + e])? - self.height([p[0], p[1] - e])?;
        Some(dx.hypot(dz) / (2.0 * e))
    }
}
/// How many cells a ring about the middle has, so far out (in cells).
fn ring_cells(ring: i64) -> i64 {
    if ring == 0 { 1 } else { 8 * ring }
}
/// A ring's cell, by its place round it.
fn ring_cell(ring: i64, k: i64) -> [i64; 2] {
    if ring == 0 {
        return [0, 0];
    }
    let side = 2 * ring;
    let (edge, at) = (k / side, k % side);
    match edge {
        0 => [-ring + at, -ring],
        1 => [ring, -ring + at],
        2 => [ring - at, ring],
        _ => [-ring, ring - at],
    }
}
fn slot_of([x, z]: [i64; 2]) -> usize {
    x.rem_euclid(SIDE as i64) as usize * SIDE + z.rem_euclid(SIDE as i64) as usize
}

/// What the plate shows this frame: the place under the jumper on the chart (m) and its heading there (a level unit way, on the chart's x and z); its
/// height over the ground (m); the gate's place on the chart.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub at: [f64; 2],
    pub ahead: [f64; 2],
    pub high: f64,
    pub gate: [f64; 2],
}

/// The plate on the window, fixed to the glass: the front of its middle (px), its ways right and into the glass (units), how many px a point is; its
/// radius (m), where it stands and which way it faces on the chart, the height under its middle (m).
struct Plate {
    front: [f64; 2],
    right: [f64; 2],
    up: [f64; 2],
    unit: f64,
    radius: f64,
    shown: Shown,
    under: f64,
}
impl Plate {
    /// A place of the plate (across it from -1 to 1, into it from 0 to 1) on the chart.
    fn ground(&self, [u, v]: [f64; 2]) -> [f64; 2] {
        let (s, [fx, fz]) = (&self.shown, self.shown.ahead);
        let w = 2.0 * v - 1.0;
        [s.at[0] + self.radius * (-u * fz + w * fx), s.at[1] + self.radius * (u * fx + w * fz)]
    }
    /// Where a place of the plate falls on the window (px), lifted so far (points).
    fn on(&self, [u, v]: [f64; 2], lift: f64) -> [f64; 2] {
        let (x, y) = (u * WIDE * (1.0 - 0.18 * v), FRONT + v * DEEP + lift);
        self.at(x, y)
    }
    /// A place so far right and into the glass from the front of its middle (points) on the window.
    fn at(&self, x: f64, y: f64) -> [f64; 2] {
        let u = self.unit;
        [self.front[0] + (self.right[0] * x + self.up[0] * y) * u, self.front[1] + (self.right[1] * x + self.up[1] * y) * u]
    }
    /// How far a rise of the ground over the spot under the jumper lifts the plate (points): true to its width, eased.
    fn lift(&self, rise: f64) -> f64 {
        EASE * (rise * WIDE / self.radius / EASE).tanh()
    }
    /// How lit a rise is, 0 to 1: as the mockup's heights.
    fn lit(&self, rise: f64) -> f64 {
        ((rise * WIDE / self.radius / LIGHT + 0.45) / 1.35).clamp(0.0, 1.0)
    }
    /// A place of the plate with its ground: where it falls on the window and how lit it is; none, its ground not read.
    fn seen(&self, r: &Relief, q: [f64; 2]) -> Option<([f64; 2], f64)> {
        let rise = r.height(self.ground(q))? - self.under;
        Some((self.on(q, self.lift(rise)), self.lit(rise)))
    }
}
fn inside([u, v]: [f64; 2]) -> bool {
    u * u + (2.0 * v - 1.0) * (2.0 * v - 1.0) <= 1.0001
}

/// The relief this frame, out of the sill's middle notch before the eye (the edge laid first: `sign`, the side of its rail the glass is on).
pub fn relief(p: &mut Painter, l: &Laid<'_>, sign: f64, r: &Relief, shown: &Shown) {
    let Some(of) = r.of else { return };
    let rail = l.rail;
    let axis = rail.at_across(l.across);
    let Some(k) = (rail.corner..rail.points.len()).min_by(|i, j| (rail.along[*i] - axis).abs().total_cmp(&(rail.along[*j] - axis).abs())) else { return };
    let (Some(foot), Some(n)) = (l.on[k], inward(l.on, k, sign)) else { return };
    let ln = n[0].hypot(n[1]).max(1e-9);
    let up = [n[0] / ln, n[1] / ln];
    let right = if up[1] <= 0.0 { [-up[1], up[0]] } else { [up[1], -up[0]] };
    let radius = RADII[of.2];
    let under = r.height(shown.at).unwrap_or(0.0);
    let plate = Plate { front: foot, right, up, unit: p.unit, radius, shown: *shown, under };
    beam(p, &plate);
    mesh(p, r, &plate);
    hatched(p, r, &plate);
    rim(p, r, &plate);
    gate(p, r, &plate);
    jumper(p, &plate);
}

/// The beam from the notch to the plate's front, .4 fading to nothing: bands across it.
fn beam(p: &mut Painter, plate: &Plate) {
    const BANDS: usize = 10;
    let tall = (FRONT - FOOT) / BANDS as f64;
    for k in 0..BANDS {
        let t = (k as f64 + 0.5) / BANDS as f64;
        let (y, half) = (FOOT + tall * (k as f64 + 0.5), 12.0 + 10.0 * t);
        let pen = Pen { edge: 0.0, ..Pen::of(CYAN, (0.4 * (1.0 - t)) as f32, tall) };
        p.line(plate.at(-half, y), plate.at(half, y), &pen);
    }
}

/// The mesh: lines across the plate and along it, each piece as bright and as wide as its ground is high; broken where a point is not read.
fn mesh(p: &mut Painter, r: &Relief, plate: &Plate) {
    let mut points = [[0.0; 2]; PIECES + 1];
    let mut lit = [0.0; PIECES + 1];
    let lines = (1..ACROSS).map(|i| (true, i as f64 / ACROSS as f64)).chain((1..ALONG).map(|j| (false, -1.0 + 2.0 * j as f64 / ALONG as f64)));
    for (across, at) in lines {
        let mut n = 0;
        for k in 0..=PIECES {
            let s = k as f64 / PIECES as f64;
            let q = if across { [-1.0 + 2.0 * s, at] } else { [at, s] };
            match plate.seen(r, q).filter(|_| inside(q)) {
                Some((w, l)) => {
                    points[n] = w;
                    lit[n] = l;
                    n += 1;
                }
                None => {
                    run(p, &points[..n], &lit[..n]);
                    n = 0;
                }
            }
        }
        run(p, &points[..n], &lit[..n]);
    }
}
fn run(p: &mut Painter, points: &[[f64; 2]], lit: &[f64]) {
    if points.len() > 1 {
        p.path_by(points, false, &|i| {
            let l = 0.5 * (lit[i] + lit[i + 1]);
            Pen { edge: MESH_EDGE, ..Pen::of(CYAN, (0.28 + 0.72 * l) as f32, 0.8 + 0.7 * l) }
        });
    }
}

/// Too steep to set down: hatched amber, a short slant where it is.
fn hatched(p: &mut Painter, r: &Relief, plate: &Plate) {
    for i in 0..20 {
        for j in 0..20 {
            let q = [-1.0 + (j as f64 + 0.5) / 10.0, (i as f64 + 0.5) / 20.0];
            if !inside(q) || !r.slope(plate.ground(q)).is_some_and(|s| s > STEEP) {
                continue;
            }
            let Some((w, _)) = plate.seen(r, q) else { continue };
            let (a, b) = (plate.at(-4.0, -3.0), plate.at(4.0, 3.0));
            let o = plate.at(0.0, 0.0);
            let pen = Pen::of(AMBER, 0.85, 1.4);
            p.line([w[0] + a[0] - o[0], w[1] + a[1] - o[1]], [w[0] + b[0] - o[0], w[1] + b[1] - o[1]], &pen);
        }
    }
}

/// Its rim, a level plate in four arcs: cyan, amber beside ground too steep.
fn rim(p: &mut Painter, r: &Relief, plate: &Plate) {
    const STEPS: usize = 30;
    let mut points = [[0.0; 2]; STEPS + 1];
    let mut steep = [false; STEPS + 1];
    for (a0, a1) in ARCS {
        for (k, (w, s)) in points.iter_mut().zip(steep.iter_mut()).enumerate() {
            let a = a0 + (a1 - a0) * k as f64 / STEPS as f64;
            let q = [a.cos(), 0.5 * (a.sin() + 1.0)];
            *w = plate.on(q, 0.0);
            *s = r.slope(plate.ground([0.9 * q[0], 0.5 + 0.9 * (q[1] - 0.5)])).is_some_and(|s| s > STEEP);
        }
        p.path_by(&points, false, &|i| Pen::of(if steep[i] || steep[i + 1] { AMBER } else { CYAN }, 1.0, 2.0).glowing(3.0));
    }
}

/// The gate on the plate where it is, when it is on it: a ring standing on a line.
fn gate(p: &mut Painter, r: &Relief, plate: &Plate) {
    let (s, [fx, fz]) = (&plate.shown, plate.shown.ahead);
    let d = [s.gate[0] - s.at[0], s.gate[1] - s.at[1]];
    let (u, w) = ((-d[0] * fz + d[1] * fx) / plate.radius, (d[0] * fx + d[1] * fz) / plate.radius);
    let q = [u, 0.5 * (w + 1.0)];
    if !inside(q) {
        return;
    }
    let rise = r.height(s.gate).map_or(0.0, |g| g - plate.under);
    let at = plate.on(q, plate.lift(rise));
    let o = plate.at(0.0, 0.0);
    let by = |x: f64, y: f64| {
        let c = plate.at(x, y);
        [at[0] + c[0] - o[0], at[1] + c[1] - o[1]]
    };
    let mut ring = [[0.0; 2]; 16];
    for (k, c) in ring.iter_mut().enumerate() {
        let a = core::f64::consts::TAU * k as f64 / 16.0;
        *c = by(5.0 * a.cos(), 11.0 + 11.0 * a.sin());
    }
    p.path(&ring, &Pen::of(GOLD, 1.0, 2.0), true);
    p.line(by(-8.0, 0.0), by(8.0, 0.0), &Pen::of(GOLD, 1.0, 1.6));
}

/// The jumper over the spot under it: a ring on the ground, a dashed line up to it, as high as it is at the plate's scale (12 to 40 points).
fn jumper(p: &mut Painter, plate: &Plate) {
    let spot = plate.on([0.0, 0.5], 0.0);
    let o = plate.at(0.0, 0.0);
    let by = |x: f64, y: f64| {
        let c = plate.at(x, y);
        [spot[0] + c[0] - o[0], spot[1] + c[1] - o[1]]
    };
    let mut ring = [[0.0; 2]; 16];
    for (k, c) in ring.iter_mut().enumerate() {
        let a = core::f64::consts::TAU * k as f64 / 16.0;
        *c = by(12.0 * a.cos(), 4.0 * a.sin());
    }
    p.line(by(-9.0, 0.0), by(9.0, 0.0), &Pen { edge: 0.0, ..Pen::of(CYAN, 0.25, 5.0) });
    p.path(&ring, &Pen::of(CYAN, 1.0, 1.4), true);
    let high = (plate.shown.high * WIDE / plate.radius).clamp(12.0, 40.0);
    let mut y = 5.0;
    while y < 4.0 + high {
        p.line(by(0.0, y), by(0.0, (y + 3.0).min(4.0 + high)), &Pen::of(GOLD, 1.0, 1.3));
        y += 6.0;
    }
    let base = 5.0 + high;
    p.line(by(-11.0, base + 5.0), by(11.0, base + 5.0), &Pen { edge: 0.0, ..Pen::of(GOLD, 0.25, 9.0) });
    p.path(&[by(-14.0, base), by(14.0, base), by(10.0, base + 10.0), by(-10.0, base + 10.0)], &Pen::of(GOLD, 1.0, 1.4), true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(k: usize) -> (Which, Chart, usize) {
        (Which::gate(3000), Chart::default(), k)
    }

    /// The grid is read so many points a frame, nearest the jumper first, each once while its cell is the same; moved by a cell, only the new points
    /// are read; another radius reads it again.
    #[test]
    fn a_point_is_read_once_nearest_first() {
        let mut r = Relief::default();
        let mut asked = Vec::new();
        let mut read = |c: [f64; 2]| {
            asked.push(c);
            Some(0.0)
        };
        assert_eq!(r.beat(of(0), [0.0, 0.0], &mut read), READS);
        assert_eq!(asked[0], [0.0, 0.0], "the spot under it first");
        let far = |c: &[f64; 2]| c[0].abs().max(c[1].abs());
        assert!(asked.windows(2).all(|w| far(&w[0]) <= far(&w[1])), "nearest first");
        let mut frames = 1;
        while r.beat(of(0), [0.0, 0.0], &mut |_| Some(0.0)) > 0 {
            frames += 1;
        }
        let whole = r.held();
        println!("{whole} points in {frames} frames");
        assert!(whole > 200 && frames < 12, "{whole} points, {frames} frames");
        // (Moved by a cell: the new edge alone.)
        let size = RADII[0] / CELLS as f64;
        let mut more = 0;
        r.beat(of(0), [size, 0.0], &mut |_| {
            more += 1;
            Some(0.0)
        });
        assert!(more > 0 && more < 25, "{more} read anew after a cell");
        assert_eq!(r.beat(of(1), [size, 0.0], &mut |_| Some(0.0)), READS, "another radius: read again");
    }

    /// A slope over 15° is too steep to set down, one under it is not; the height between points is theirs, mixed.
    #[test]
    fn a_slope_over_fifteen_degrees_is_too_steep() {
        for (rise, steep) in [(0.2, false), (0.35, true)] {
            let mut r = Relief::default();
            while r.beat(of(1), [0.0, 0.0], &mut |c| Some(rise * c[0] + 0.5 * rise * c[1])) > 0 {}
            let s = r.slope([3.0, -2.0]).expect("read");
            let slope = rise * 1.25f64.sqrt();
            assert!((s - slope).abs() < 1e-9, "{s} for {slope}");
            assert_eq!(s > STEEP, steep, "rise {rise}");
            let h = r.height([3.3, -2.7]).expect("read");
            assert!((h - rise * (3.3 - 0.5 * 2.7)).abs() < 1e-9, "{h}");
        }
    }

    /// The plate's middle is the spot under the jumper and its far side ahead of it; its right is the jumper's right; a rise lifts a place into the
    /// glass; the gate to its left is on the plate's left.
    #[test]
    fn the_plate_lies_as_the_jumper_heads() {
        // (Heading along the chart's -z, as the frame looks with no turn: its right is +x.)
        let shown = Shown { at: [100.0, 50.0], ahead: [0.0, -1.0], high: 4.0, gate: [88.0, 52.0] };
        let plate = Plate { front: [792.0, 670.0], right: [1.0, 0.0], up: [0.0, -1.0], unit: 1.0, radius: 25.0, shown, under: 0.0 };
        assert_eq!(plate.ground([0.0, 0.5]), [100.0, 50.0]);
        assert_eq!(plate.ground([0.0, 1.0]), [100.0, 25.0], "its far side ahead");
        assert_eq!(plate.ground([1.0, 0.5]), [125.0, 50.0], "its right, the jumper's");
        let (low, high) = (plate.on([0.2, 0.6], plate.lift(0.0)), plate.on([0.2, 0.6], plate.lift(3.0)));
        assert!(high[1] < low[1] - 10.0 && (high[0] - low[0]).abs() < 1e-9, "a rise of 3 m lifts it: {low:?} {high:?}");
        assert!(plate.lit(3.0) > plate.lit(0.0) && plate.lit(-3.0) < plate.lit(0.0), "brighter higher");
        let d = [shown.gate[0] - shown.at[0], shown.gate[1] - shown.at[1]];
        let u = (-d[0] * shown.ahead[1] + d[1] * shown.ahead[0]) / plate.radius;
        assert!(u < -0.4, "the gate to its left: {u}");
    }
}
