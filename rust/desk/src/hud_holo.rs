//! The HUD's relief in hover drawn (rust/docs/systems/the-jumpers-hud.md, phase 3; the owner, 2026-12-22: "a 3d simplified representation of what's
//! directly below the jumper", a terrain hologram's block the reference): the land under the jumper cut out as a block, seen in perspective from behind
//! and over it, fixed to the glass on a beam out of the sill's middle. Its top the ground, shaded and gridded, too steep amber and the sea blue;
//! its walls gridded down to its floor, its corners lit; its room on the ground and whether it may set down there; faces and lines laid far first, each
//! face lit by its turn. Then what stands on it, in a picture of its own (`hud_pictured.rs`, the owner: "Build the pass, but only for near trees anyway,
//! not far ones"): the trees near by their pictures, all else and the gate as solids (`hud_solids.rs`), hidden by its ground before them, and the jumper
//! as a solid among them, a tree before it seen through a little. Laid from what `hud_relief.rs` keeps, each frame.
use draw::hud::{MOST, Mark};

use crate::hud_edge::{Laid, inward};
use crate::hud_painter::{GREEN, AMBER, Align, CYAN, Ink, PALE, Painter, Pen};
use crate::hud_signs::Sign;
use crate::hud_pictured::Pictured;
use crate::hud_relief::{KEPT, Landing, RADII, Relief, STEEP};
use crate::hud_stands::{LOW, ROOM, Room, outline};

/// A place in the block's own frame, points: right, up, ahead.
pub type P3 = [f64; 3];

/// The block, in points: half its side; how deep its walls go under its lowest ground at the least; its front's foot so far from the sill, the beam's.
pub const SIDE: f64 = 120.0;
const WALL: f64 = 14.0;
const FRONT: f64 = 36.0;
const FOOT: f64 = 6.0;
/// How far the land lifts or sinks it, eased past it (points).
pub const EASE: f64 = 60.0;
/// The eye it is seen from: so high over its middle (radians), so far from it (times its half side).
const ABOVE: f64 = 0.46;
const AWAY: f64 = 5.0;
/// Its grid: so many cells across; every so many a brighter line.
const GRID: usize = 16;
const MAJOR: usize = 4;
/// Where its light comes from (a way in its own frame), and how lit what faces away from it still is.
const LIGHT_WAY: P3 = [-0.45, 0.8, -0.4];
const SHADE: f64 = 0.35;
/// Its faces' colours, before they are lit, and how much of them: the land, too steep, the sea, its walls.
const LAND: ([f32; 3], f32) = ([0.07, 0.27, 0.42], 0.82);
const TOO_STEEP: ([f32; 3], f32) = ([0.78, 0.46, 0.1], 0.85);
const SEA: ([f32; 3], f32) = ([0.14, 0.34, 0.9], 0.75);
const WALLED: ([f32; 3], f32) = ([0.05, 0.2, 0.32], 0.6);
/// Ground it may set down on as it faces now (the owner, 2026-12-22: "highlight ground that are landable around it for quick identification").
const LANDABLE: ([f32; 3], f32) = ([0.1, 0.62, 0.38], 0.85);
/// The letters' size its word is told in (`hud::SIZES`).
const SAID: usize = 3;
/// Every thing standing within so far of it is shown (m) by a solid; every tree out to `KEPT` by its pictures (`hud_relief::KEPT`), none farther.
const ALL: f64 = 35.0;
/// The trees fade from so high over the ground (m) to gone at so high (the owner, 2026-12-22: "make them fade out gently when high enough until they
/// disappear (as they're irrelevant)").
const TREES_FADE: [f64; 2] = [40.0, 80.0];
/// How tall a tree must be at `KEPT` to be shown (m), from nothing at `ALL`; how much shorter it fades away over (m).
const TALLER: f64 = 30.0;
const FADING: f64 = 6.0;
/// How long its radius takes to go two thirds of the way to a new one (s).
const ZOOM: f64 = 0.25;

/// What the plate shows this frame: the place under the jumper on the chart (m) and its heading there (a level unit way, on the chart's x and z); its
/// height over the ground (m) (its feet's); the gate's place on the chart; whether it may set down where it is (none: not known yet).
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub at: [f64; 2],
    pub ahead: [f64; 2],
    pub high: f64,
    pub gate: Option<[f64; 2]>,
    pub landing: Option<Landing>,
    /// Which ship hovers there.
    pub craft: sim::craft::Craft,
}

/// How much less of what stands is seen while the clear places among it are shown (the mockup's trees are clear bubbles).
const THROUGH: f32 = 0.62;

/// What is kept from frame to frame to lay its faces far first: each mark's depth, their order, and room to lay them again (made once); what its
/// picture is told; the radius it shows (m) and when it was last laid.
#[derive(Default)]
pub struct Kept {
    depths: Vec<f32>,
    order: Vec<(f32, u32)>,
    again: Vec<Mark>,
    pub picture: Pictured,
    zoom: Option<(f64, web_time::Instant)>,
    /// How far the lowest ground of its block lies under the spot (points, none or less), eased.
    low: f64,
    /// How wide it is asked to be (m; none: as wide as the relief's own radius), how much of its word is said, the nearest clear place where it may not set down here; how
    /// it was seen as it was last laid.
    pub wide: Option<f64>,
    pub word: f64,
    pub nearest: Option<(f64, Sign)>,
    pub view: Option<View>,
    /// How far out the display that shows the clear places is, 0 to 1: what stands is seen through the more.
    pub through: f64,
    /// Its words alone, no hologram.
    pub bare: bool,
}
impl Kept {
    /// The radius it shows now (m), eased toward the one its height asks (`to`), by as much of the way, in proportion, as `ZOOM` makes of the time
    /// since it was last laid (the owner, 2026-12-22: "Make the automatic zoom levels change smoothly instead of instant"); at once the first time.
    pub fn zoomed(&mut self, to: f64, now: web_time::Instant) -> f64 {
        let r = self.zoom.map_or(to, |(r, _)| (r.ln() + (to.ln() - r.ln()) * self.part(now)).exp());
        self.zoom = Some((r, now));
        r
    }
    /// How much of the way to what is asked it goes, since it was last laid.
    fn part(&self, now: web_time::Instant) -> f64 {
        self.zoom.map_or(1.0, |(_, then)| 1.0 - (-now.saturating_duration_since(then).as_secs_f64() / ZOOM).exp())
    }
}

/// The block as the eye sees it: where its middle falls on the window (px), its ways right and up there (units), how many px a point is; how many points
/// a metre is (its half side over its radius), its radius (m); what it shows, the ground's height under the spot (m); how high the eye is over it and
/// how far.
pub struct View {
    anchor: [f64; 2],
    right: [f64; 2],
    up: [f64; 2],
    unit: f64,
    pub k: f64,
    pub radius: f64,
    pub shown: Shown,
    pub under: f64,
    sin: f64,
    cos: f64,
    away: f64,
}
impl View {
    /// Of the block so wide (m), its front's foot at a place of the window (px), its ways right and up (units), so many px a point.
    pub fn of(radius: f64, (foot, right, up, unit): ([f64; 2], [f64; 2], [f64; 2], f64), shown: Shown, under: f64) -> View {
        let mut v = View { anchor: foot, right, up, unit, k: SIDE / radius, radius, shown, under, sin: ABOVE.sin(), cos: ABOVE.cos(), away: AWAY * SIDE };
        v.stood(foot, 0.0);
        v
    }
    /// Its front's foot at that place of the window, its lowest ground so far under the spot's (points).
    fn stood(&mut self, foot: [f64; 2], low: f64) {
        self.anchor = foot;
        if let Some((w, _)) = self.seen([0.0, low - WALL, -SIDE]) {
            let by = FRONT * self.unit;
            self.anchor = [2.0 * foot[0] + self.up[0] * by - w[0], 2.0 * foot[1] + self.up[1] * by - w[1]];
        }
    }
    /// A place of the chart in the block's own reckoning (m: right of the spot, ahead of it), and back.
    pub fn own(&self, c: [f64; 2]) -> [f64; 2] {
        let (s, [fx, fz]) = (&self.shown, self.shown.ahead);
        let d = [c[0] - s.at[0], c[1] - s.at[1]];
        [-d[0] * fz + d[1] * fx, d[0] * fx + d[1] * fz]
    }
    pub fn chart(&self, [a, b]: [f64; 2]) -> [f64; 2] {
        let (s, [fx, fz]) = (&self.shown, self.shown.ahead);
        [s.at[0] - a * fz + b * fx, s.at[1] + a * fx + b * fz]
    }
    /// How far a rise over the spot's ground lifts it (points): true to its width, eased.
    pub fn lift(&self, rise: f64) -> f64 {
        EASE * (rise * self.k / EASE).tanh()
    }
    /// A place so far right and ahead of the spot (m), so high over its ground, in the block's frame.
    pub fn at(&self, [a, b]: [f64; 2], rise: f64) -> P3 {
        [a * self.k, self.lift(rise), b * self.k]
    }
    /// Where the eye is, in the block's frame; its height's sine and cosine and how far it is (points); how many px a point is.
    pub fn eye(&self) -> P3 {
        [0.0, self.away * self.sin, -self.away * self.cos]
    }
    pub fn camera(&self) -> (f64, f64, f64) {
        (self.sin, self.cos, self.away)
    }
    pub fn unit(&self) -> f64 {
        self.unit
    }
    /// Where a place of the block falls as the eye sees it (points, across and up from its middle's way) and how far it is from the eye (points);
    /// none, behind it.
    pub fn projected(&self, q: P3) -> Option<([f64; 2], f64)> {
        let (s, c, w) = (self.sin, self.cos, self.away);
        let p = [q[0], q[1] - w * s, q[2] + w * c];
        let d = -p[1] * s + p[2] * c;
        (d >= 0.2 * w).then(|| ([q[0] * w / d, (p[1] * c + p[2] * s) * w / d], d))
    }
    /// Where a place so seen falls on the window (px).
    pub fn window(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let u = self.unit;
        [self.anchor[0] + (self.right[0] * x + self.up[0] * y) * u, self.anchor[1] + (self.right[1] * x + self.up[1] * y) * u]
    }
    /// Where a place of the block falls on the window (px) and how far it is from the eye (points); none, behind it.
    pub fn seen(&self, q: P3) -> Option<([f64; 2], f64)> {
        self.projected(q).map(|(w, d)| (self.window(w), d))
    }
}

/// What lays its faces and lines, each with its depth, to be laid far first; or its faces into its picture, as lit (`pictured`).
pub struct Sink<'a> {
    pub p: &'a mut Painter,
    depths: &'a mut Vec<f32>,
    pub picture: &'a mut Pictured,
    pub pictured: bool,
    pub view: &'a View,
    eye: P3,
    light: P3,
}
impl<'a> Sink<'a> {
    /// Laying into a painter, its depths kept, for a view.
    pub fn new(p: &'a mut Painter, kept: &'a mut Kept, view: &'a View) -> Sink<'a> {
        Sink { p, depths: &mut kept.depths, picture: &mut kept.picture, pictured: false, view, eye: view.eye(), light: light() }
    }
    fn marked(&mut self, depth: f64, from: usize) {
        for _ in from..self.p.marks.len() {
            self.depths.push(depth as f32);
        }
    }
    /// Corners in threes into its picture, of a colour as lit (premultiplied; none: their depth alone).
    fn flat(&mut self, c: &[P3], colour: [f32; 4]) {
        let corner = |q: P3| [[q[0] as f32, q[1] as f32, q[2] as f32, 1.0], colour];
        let f = &mut self.picture.flat;
        if f.len() + 6 <= draw::holo::FLATS {
            f.extend([c[0], c[1], c[2]].map(corner));
            if c.len() == 4 {
                f.extend([c[0], c[2], c[3]].map(corner));
            }
        }
    }
    /// A flat face (three or four corners), lit by its turn: its way out from a place inside what it bounds (none: two-sided, turned to the eye); none
    /// drawn turned away from the eye, or a corner behind it.
    pub fn face(&mut self, c: &[P3], (colour, alpha): ([f32; 3], f32), inside: Option<P3>) {
        let n = c.len();
        let middle = c.iter().fold([0.0; 3], |m, q| add(m, scale(*q, 1.0 / n as f64)));
        let mut normal = if n == 4 { cross(sub(c[2], c[0]), sub(c[3], c[1])) } else { cross(sub(c[1], c[0]), sub(c[2], c[0])) };
        let out = inside.map_or_else(|| sub(self.eye, middle), |i| sub(middle, i));
        if dot(normal, out) < 0.0 {
            normal = scale(normal, -1.0);
        }
        let l = dot(normal, normal).sqrt();
        if l < 1e-9 || (inside.is_some() && dot(normal, sub(self.eye, middle)) <= 0.0) {
            return;
        }
        let lit = (SHADE + (1.0 - SHADE) * (dot(normal, self.light) / l).max(0.0)) as f32;
        if self.pictured {
            let a = alpha.clamp(0.0, 1.0);
            self.flat(c, [colour[0] * lit * a, colour[1] * lit * a, colour[2] * lit * a, a]);
            return;
        }
        let mut on = [[0.0; 2]; 4];
        let mut depth = 0.0;
        for (k, q) in c.iter().enumerate() {
            let Some((w, d)) = self.view.seen(*q) else { return };
            on[k] = w;
            depth += d / n as f64;
        }
        let from = self.p.marks.len();
        let colour = colour.map(|v| v * lit);
        self.p.triangle([on[0], on[1], on[2]], colour, alpha);
        if n == 4 {
            self.p.triangle([on[0], on[2], on[3]], colour, alpha);
        }
        self.marked(depth, from);
    }
    /// A line between two places, laid as though it were so much nearer (points: over the faces it lies on).
    pub fn line(&mut self, a: P3, b: P3, pen: &Pen, nearer: f64) {
        let (Some((wa, da)), Some((wb, db))) = (self.view.seen(a), self.view.seen(b)) else { return };
        let from = self.p.marks.len();
        self.p.line(wa, wb, pen);
        self.marked(0.5 * (da + db) - nearer, from);
    }
    /// A lit node at a place, so wide (points).
    fn node(&mut self, a: P3, r: f64, nearer: f64) {
        let Some((w, d)) = self.view.seen(a) else { return };
        let from = self.p.marks.len();
        self.p.diamond(w, r, &Pen::of(CYAN, 1.0, 1.0).glowing(4.0));
        self.marked(d - nearer, from);
    }
}

/// Where what stands on the sill's middle before the eye has its foot on the window (px), and its ways right and up there.
pub(crate) fn foot(l: &Laid<'_>, sign: f64) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    let rail = l.rail;
    let axis = rail.at_across(l.across);
    let k = (rail.corner..rail.points.len()).min_by(|i, j| (rail.along[*i] - axis).abs().total_cmp(&(rail.along[*j] - axis).abs()))?;
    let (foot, n) = (l.on[k]?, inward(l.on, k, sign)?);
    let ln = n[0].hypot(n[1]).max(1e-9);
    let up = [n[0] / ln, n[1] / ln];
    Some((foot, if up[1] <= 0.0 { [-up[1], up[0]] } else { [up[1], -up[0]] }, up))
}
/// Where it stands on the window, its ways right and up there.
type On = ([f64; 2], [f64; 2], [f64; 2]);
/// The hologram this frame, out of the sill's middle before the eye (the edge laid first: `sign`, the side of its rail the glass is on).
pub fn holo(p: &mut Painter, (l, sign): (&Laid<'_>, f64), (r, shown): (&Relief, &Shown), kept: &mut Kept) {
    let Some(on) = foot(l, sign).filter(|_| r.of.is_some()) else { return };
    if !kept.bare {
        standing(p, (on, p.unit, true), (r, shown), kept);
    }
    said(p, on, shown.landing, (kept.word, kept.nearest));
}
/// Itself alone, its front's foot at a place of the window (px), its ways right and up there (units), so many px a point; on a beam of light or not.
pub fn standing(p: &mut Painter, ((foot, right, up), unit, beams): (On, f64, bool), (r, shown): (&Relief, &Shown), kept: &mut Kept) {
    let Some(of) = r.of else { return };
    let now = web_time::Instant::now();
    let part = kept.part(now);
    let radius = kept.zoomed(kept.wide.unwrap_or(RADII[of.2]), now);
    let mut view = View::of(radius, (foot, right, up, unit), *shown, r.height(shown.at).unwrap_or(0.0));
    let ground = Ground::of(r, &view);
    kept.low += (ground.low - kept.low) * part;
    view.stood(foot, kept.low);
    if beams {
        beam(p, (foot, right, up));
    }
    if kept.depths.capacity() < MOST {
        kept.depths.reserve(MOST);
        kept.order.reserve(MOST);
        kept.again.reserve(MOST);
    }
    kept.depths.clear();
    let seen = trees_seen(shown.high);
    let ([thing, room_look], dim) = ([crate::hud_solids::THING, crate::hud_solids::IN_ROOM], seen as f32);
    kept.picture.begin(&view, (light(), SHADE), ((thing.0, thing.1 * dim * (1.0 - THROUGH * kept.through as f32)), (room_look.0, room_look.1 * dim)));
    let room = Room { at: shown.at, ahead: shown.ahead, craft: shown.craft };
    let from = p.marks.len();
    {
        let mut sink = Sink::new(p, kept, &view);
        block(&mut sink, r, &ground);
        ground_room(&mut sink, r, &room);
        // (What stands, into its picture: a tree near by its pictures, all else by a solid of its form.)
        sink.pictured = true;
        // (Every thing within `ALL` of it; every tree out to `KEPT` by its pictures, as much as its height lets them be seen (the owner,
        // 2026-12-22: "Can we extend impostors to larger radius now?"); none farther.)
        for s in r.stands_near(shown.at, if seen > 0.0 { KEPT } else { ALL }) {
            let far = (s.at[0] - shown.at[0]).hypot(s.at[1] - shown.at[1]);
            let near = far <= ALL;
            // (Farther, the small ones fade and are left out (the owner, 2026-12-22: "Drop the small far trees to keep the CPU lower and fade them
            // out gradually too").)
            let tall = tall_enough(far, s.form.top());
            match s.tree.filter(|_| seen > 0.0 && tall > 0.0) {
                Some(t) => sink.picture.tree(&view, (s, &t), r.height(s.at).unwrap_or(s.foot) - view.under, (room.holds(s), tall as f32)),
                None if near => crate::hud_solids::stands(&mut sink, r, (s, room.holds(s))),
                None => {}
            }
        }
        crate::hud_solids::gate(&mut sink, r);
        // (The jumper in the picture too, so that a tree before it is before it, the jumper seen a little through it (the owner, 2026-12-22: "Don't
        // always draw the jumper above the cards, if a tree is in front, show it in front").)
        crate::hud_solids::ship(&mut sink);
    }
    far_first(p, from, kept);
    kept.picture.told();
    kept.picture.mark(p);
    kept.view = Some(view);
}

/// Its marks from `from` on laid again far first.
fn far_first(p: &mut Painter, from: usize, kept: &mut Kept) {
    let Kept { depths, order, again, .. } = kept;
    order.clear();
    order.extend(depths.iter().enumerate().map(|(i, d)| (*d, i as u32)));
    order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    again.clear();
    again.extend(order.iter().filter_map(|(_, i)| p.marks.get(from + *i as usize).copied()));
    p.marks.truncate(from);
    p.marks.extend_from_slice(again);
}

/// The beam from the sill to the block's front, .4 fading to nothing: bands across it.
pub(crate) fn beam(p: &mut Painter, (foot, right, up): ([f64; 2], [f64; 2], [f64; 2])) {
    const BANDS: usize = 8;
    let tall = (FRONT - FOOT) / BANDS as f64;
    let u = p.unit;
    let at = |x: f64, y: f64| [foot[0] + (right[0] * x + up[0] * y) * u, foot[1] + (right[1] * x + up[1] * y) * u];
    for k in 0..BANDS {
        let t = (k as f64 + 0.5) / BANDS as f64;
        let (y, half) = (FOOT + tall * (k as f64 + 0.5), 12.0 + 16.0 * t);
        let pen = Pen { edge: 0.0, ..Pen::of(CYAN, (0.4 * (1.0 - t)) as f32, tall) };
        p.line(at(-half, y), at(half, y), &pen);
    }
}

/// A side of the block's grid; where its places lie, right or ahead of the spot, m.
const N: usize = GRID + 1;
fn place(v: &View, i: usize) -> f64 {
    -v.radius + 2.0 * v.radius * i as f64 / GRID as f64
}
/// The block's ground: at each place how high over the spot's, m (none: not read yet), and whether the sea; its lowest under the spot's (points, none or less).
struct Ground {
    rise: [[Option<f64>; N]; N],
    wet: [[bool; N]; N],
    low: f64,
}
impl Ground {
    fn of(r: &Relief, v: &View) -> Ground {
        let mut g = Ground { rise: [[None; N]; N], wet: [[false; N]; N], low: 0.0 };
        for i in 0..N {
            for j in 0..N {
                if let Some((h, sea)) = r.ground(v.chart([place(v, i), place(v, j)])) {
                    (g.rise[i][j], g.wet[i][j]) = (Some(h - v.under), sea);
                    g.low = g.low.min(v.lift(h - v.under));
                }
            }
        }
        g
    }
}

/// The block: its top the ground on a grid turned with the jumper (each cell's face lit by its turn, too steep amber, the sea blue; none where a corner
/// is not read yet), its grid's lines over it, its walls down to its floor gridded, its corners lit.
fn block(s: &mut Sink<'_>, r: &Relief, Ground { rise, wet, low }: &Ground) {
    let v = s.view;
    let place = |i: usize| place(v, i);
    let floor = low - WALL;
    let held = held(r, v);
    let top = |i: usize, j: usize| rise[i][j].map(|h| v.at([place(i), place(j)], h));
    // (The faces; each cell's depth kept, for the lines between them to lie over both.)
    let mut depth = [[f64::INFINITY; GRID]; GRID];
    let cell = 2.0 * v.radius / GRID as f64;
    for i in 0..GRID {
        for j in 0..GRID {
            let (Some(a), Some(b), Some(c), Some(d)) = (top(i, j), top(i + 1, j), top(i + 1, j + 1), top(i, j + 1)) else { continue };
            let h = |i: usize, j: usize| rise[i][j].unwrap_or(0.0);
            let (dx, dz) = (h(i + 1, j) + h(i + 1, j + 1) - h(i, j) - h(i, j + 1), h(i, j + 1) + h(i + 1, j + 1) - h(i, j) - h(i + 1, j));
            let look = if wet[i][j] || wet[i + 1][j] || wet[i][j + 1] || wet[i + 1][j + 1] {
                SEA
            } else if 0.5 * dx.hypot(dz) / cell > STEEP {
                TOO_STEEP
            } else if held[i][j] {
                LAND
            } else {
                LANDABLE
            };
            let middle = scale(add(add(a, b), add(c, d)), 0.25);
            // (Its depth in the picture: what stands behind it is hidden there.)
            s.flat(&[a, b, c, d], [0.0; 4]);
            let n = s.p.marks.len();
            s.face(&[a, b, c, d], look, Some([middle[0], middle[1] - 1000.0, middle[2]]));
            if s.p.marks.len() > n {
                depth[i][j] = f64::from(s.depths[s.depths.len() - 1]);
            }
        }
    }
    // (Its lines: along each way, between two read places, over the nearer of the faces either side.)
    for i in 0..N {
        for j in 0..GRID {
            for along in [false, true] {
                let ((i0, j0), (i1, j1)) = if along { ((i, j), (i, j + 1)) } else { ((j, i), (j + 1, i)) };
                let (Some(a), Some(b)) = (top(i0, j0), top(i1, j1)) else { continue };
                let beside = |c: Option<usize>| c.and_then(|c| if along { depth.get(c).map(|d| d[j]) } else { depth[j].get(c).copied() });
                let near = beside(i.checked_sub(1)).into_iter().chain(beside(Some(i))).fold(f64::INFINITY, f64::min);
                if !near.is_finite() {
                    continue;
                }
                let edge = i == 0 || i == GRID;
                let pen = if edge || i % MAJOR == 0 { Pen { edge: 0.3, ..Pen::of(CYAN, 1.0, 1.1) }.glowing(2.5) } else { Pen { edge: 0.2, ..Pen::of(CYAN, 0.7, 0.7) } };
                let at = s.view.seen(scale(add(a, b), 0.5)).map_or(near, |w| w.1);
                s.line(a, b, &pen, at - near + 0.5);
            }
        }
    }
    walls(s, (&top, floor));
}

/// How much of a tree so far from the jumper (m) and so tall (m) is shown: past `ALL`, one must be taller the farther it is, `TALLER` more at `KEPT`;
/// one that is not by up to `FADING` fades; shorter, none.
fn tall_enough(far: f64, tall: f64) -> f64 {
    let need = TALLER * ((far - ALL) / (KEPT - ALL)).clamp(0.0, 1.0);
    ((tall - need) / FADING + 1.0).clamp(0.0, 1.0)
}

/// How much its trees are seen at a height over the ground (m): whole, fading, none (`TREES_FADE`).
fn trees_seen(high: f64) -> f64 {
    let t = ((high - TREES_FADE[0]) / (TREES_FADE[1] - TREES_FADE[0])).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Which of the block's cells the jumper, set down with its middle on the cell's and facing as it does now, would find something standing in
/// (`Room::holds`, as its landing counts it); those whose middle is farther than what stands is kept (`KEPT`), not known: held.
fn held(r: &Relief, v: &View) -> [[bool; GRID]; GRID] {
    let cell = 2.0 * v.radius / GRID as f64;
    let middle = |i: usize| -v.radius + (i as f64 + 0.5) * cell;
    let [wide, _, long] = outline(v.shown.craft);
    let room = 0.5 * long.hypot(wide) + ROOM;
    let mut held: [[bool; GRID]; GRID] = core::array::from_fn(|i| core::array::from_fn(|j| middle(i).hypot(middle(j)) + room > KEPT));
    for s in r.stands_round(v.shown.at, KEPT).filter(|s| s.form.top() > LOW) {
        let o = v.own(s.at);
        // (Only the cells whose middle is near enough to bring it within the jumper's room there, whichever way it faces.)
        let reach = room + s.form.reach();
        let span = |c: f64| {
            let lo = ((c - reach + v.radius) / cell - 0.5).ceil().clamp(0.0, GRID as f64) as usize;
            let hi = ((c + reach + v.radius) / cell - 0.5).floor().clamp(-1.0, GRID as f64 - 1.0) + 1.0;
            lo..(hi as usize).max(lo)
        };
        for i in span(o[0]) {
            for j in span(o[1]) {
                let (di, dj) = (middle(i) - o[0], middle(j) - o[1]);
                if !held[i][j] && di * di + dj * dj <= reach * reach && (Room { at: v.chart([middle(i), middle(j)]), ahead: v.shown.ahead, craft: v.shown.craft }).holds(s) {
                    held[i][j] = true;
                }
            }
        }
    }
    held
}

/// Its walls, those turned to the eye: each side's pieces from the ground's edge down to its floor, lines down each and along its floor and halfway, its
/// corners at its floor lit.
fn walls(s: &mut Sink<'_>, (top, floor): (&dyn Fn(usize, usize) -> Option<P3>, f64)) {
    let last = GRID;
    let middle = [0.0, floor, 0.0];
    // (Each side: which of the grid's places runs along it, and its way out.)
    let sides: [(&dyn Fn(usize) -> (usize, usize), P3); 4] =
        [(&|k| (k, 0), [0.0, 0.0, -1.0]), (&|k| (last, k), [1.0, 0.0, 0.0]), (&|k| (last - k, last), [0.0, 0.0, 1.0]), (&|k| (0, last - k), [-1.0, 0.0, 0.0])];
    for (along, out) in sides {
        let Some(edge) = top(along(0).0, along(0).1).or_else(|| top(along(last).0, along(last).1)) else { continue };
        if dot(out, sub(s.eye, [edge[0], floor, edge[2]])) <= 0.0 {
            continue;
        }
        let soft = Pen { edge: 0.2, ..Pen::of(CYAN, 0.45, 0.7) };
        for k in 0..last {
            let ((i0, j0), (i1, j1)) = (along(k), along(k + 1));
            let (Some(a), Some(b)) = (top(i0, j0), top(i1, j1)) else { continue };
            let (fa, fb) = ([a[0], floor, a[2]], [b[0], floor, b[2]]);
            s.face(&[a, b, fb, fa], WALLED, Some(middle));
            s.line(fa, fb, &Pen { edge: 0.3, ..Pen::of(CYAN, 0.9, 1.0) }.glowing(2.0), 1.0);
            let half = |q: P3| [q[0], 0.5 * (q[1] + floor), q[2]];
            if half(a)[1] > floor + 6.0 && half(b)[1] > floor + 6.0 {
                s.line(half(a), half(b), &soft, 1.0);
            }
            let down = if k % MAJOR == 0 { Pen { edge: 0.3, ..Pen::of(CYAN, 0.8, 0.9) } } else { soft };
            s.line(a, fa, &down, 1.0);
            // (Its corners: lit at its floor, an edge up each.)
            for (end, (q, fq)) in [(0, (a, fa)), (last - 1, (b, fb))] {
                if k == end {
                    s.node(fq, 4.0, 2.0);
                    s.line(q, fq, &Pen { edge: 0.3, ..Pen::of(CYAN, 1.0, 1.2) }.glowing(3.0), 1.5);
                }
            }
        }
    }
}

/// The jumper's room on the ground, as big as it is: cyan, it may set down there; amber, it may not; dim, not known yet. A dashed line up from it to the
/// jumper's feet.
fn ground_room(s: &mut Sink<'_>, r: &Relief, room: &Room) {
    let v = s.view;
    let pen = match v.shown.landing {
        Some(Landing::Clear) => Pen::of(CYAN, 1.0, 1.6).glowing(3.0),
        Some(Landing::Refused(_)) => Pen::of(AMBER, 1.0, 1.6).glowing(3.0),
        None => Pen::of(PALE, 0.5, 1.2),
    };
    let points = room.points();
    let corners = [0, 2, 8, 6].map(|k| points[k]);
    let on = |c: [f64; 2]| v.at(v.own(c), r.height(c).map_or(0.0, |g| g - v.under));
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        const STEPS: usize = 3;
        for t in 0..STEPS {
            let at = |t: usize| {
                let f = t as f64 / STEPS as f64;
                on([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f])
            };
            s.line(at(t), at(t + 1), &pen, 3.0);
        }
    }
    let belly = v.lift(v.shown.high.max(0.0));
    let mut y = 2.0;
    while y + 1.0 < belly {
        s.line([0.0, y, 0.0], [0.0, (y + 3.0).min(belly), 0.0], &Pen::of(crate::hud_painter::GOLD, 0.9, 1.2), 2.0);
        y += 6.0;
    }
}

/// Whether it may set down, beside the hologram: a tick, or a cross and why, and which way and how far the nearest clear place is; nothing while it is not known.
fn said(p: &mut Painter, (foot, right, up): ([f64; 2], [f64; 2], [f64; 2]), landing: Option<Landing>, (much, nearest): (f64, Option<(f64, Sign)>)) {
    if much <= 0.01 {
        return;
    }
    let (word, why, colour) = match landing {
        Some(Landing::Clear) => (Sign::Clear, None, GREEN),
        Some(Landing::Refused(w)) => (Sign::Refused, Some(crate::hud_signs::why(w)), AMBER),
        None => return,
    };
    let u = p.unit;
    // (Past the hologram's side and over the sill's tabs, where speed and height are.)
    let at = [foot[0] + (right[0] * 170.0 + up[0] * 44.0) * u, foot[1] + (right[1] * 170.0 + up[1] * 44.0) * u];
    let from = p.marks.len();
    let sign = |p: &mut Painter, x: f64, y: f64, s: Sign, colour: [f32; 3], k: f64| crate::hud_signs::laid(p, [at[0] + x * u, at[1] + y * u], s, &Pen::of(colour, much as f32, 1.8).glowing(3.0), k);
    sign(p, 8.0, -5.5, word, colour, 1.5);
    let (wide, mut why_wide) = (18.0 * u, 0.0);
    if let Some(why) = why {
        sign(p, 34.0, -5.5, why, PALE, 1.4);
        why_wide = 18.0 * u;
    }
    let why = why_wide;
    // (A faint pane under them, as under the tabs' words; none too dark over the sky.)
    let (left, right, line) = (at[0] - 12.0 * u, at[0] + wide + 8.0 * u + why + 12.0 * u, [up[0] * 20.0 * u, up[1] * 20.0 * u]);
    let least = at[1] + if nearest.is_some() { line[1].min(0.0) } else { 0.0 } - 20.0 * u;
    let most = at[1] + if nearest.is_some() { line[1].max(0.0) } else { 0.0 } + 10.0 * u;
    p.pane_piece(from, [[left, least], [right, least], [left, most]], 14.0, 0.13 * much as f32, (0.0, most - least, Some([left, right])));
    if let Some((far, way)) = nearest {
        let mut w = crate::hud_painter::Words::default();
        let _ = core::fmt::Write::write_fmt(&mut w, format_args!("{far:.0} m"));
        sign(p, up[0] * 20.0 + 8.0, up[1] * 20.0 - 5.0, way, GREEN, 1.0);
        p.word([at[0] + (up[0] * 20.0 + 20.0) * u, at[1] + up[1] * 20.0 * u], w.as_str(), &Ink { size: SAID, colour: PALE, alpha: much as f32, spacing: 0.0 }, Align::Start);
    }
}

/// Its light's way, a unit.
fn light() -> P3 {
    scale(LIGHT_WAY, 1.0 / dot(LIGHT_WAY, LIGHT_WAY).sqrt())
}

pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: P3, k: f64) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn view(radius: f64) -> View {
        let shown = Shown { at: [100.0, 50.0], ahead: [0.0, -1.0], high: 2.0, gate: Some([88.0, 52.0]), landing: None, craft: Default::default() };
        View::of(radius, ([792.0, 700.0], [1.0, 0.0], [0.0, -1.0], 1.0), shown, 0.0)
    }

    /// Its radius eases to a new one, in proportion: two thirds of the way in `ZOOM`, nearly all in four times that; the first is at once.
    #[test]
    fn its_zoom_eases_to_the_new_radius() {
        let mut k = Kept::default();
        let t0 = web_time::Instant::now();
        assert_eq!(k.zoomed(25.0, t0), 25.0);
        let at = |s: f64| t0 + std::time::Duration::from_secs_f64(s);
        let r = k.zoomed(100.0, at(ZOOM));
        assert!((r / 25.0).ln() / (4.0f64).ln() > 0.6 && r < 70.0, "{r}");
        let r = k.zoomed(100.0, at(5.0 * ZOOM));
        assert!(r > 95.0 && r <= 100.0, "{r}");
    }

    /// Near, every tree is shown; at the edge of what is kept, only one 30 m tall, one 3 m shorter half seen, one 6 m shorter none.
    #[test]
    fn small_far_trees_fade_and_are_left_out() {
        assert_eq!(tall_enough(20.0, 1.0), 1.0);
        assert_eq!(tall_enough(KEPT, 30.0), 1.0);
        assert!((tall_enough(KEPT, 27.0) - 0.5).abs() < 1e-9);
        assert_eq!(tall_enough(KEPT, 24.0), 0.0);
        assert!(tall_enough(0.5 * (ALL + KEPT), 12.0) > 0.0 && tall_enough(0.5 * (ALL + KEPT), 8.0) == 0.0);
    }

    /// Its trees are whole low, fade from 40 m over the ground, and are gone at 80.
    #[test]
    fn its_trees_fade_with_height() {
        assert_eq!(trees_seen(10.0), 1.0);
        assert_eq!(trees_seen(40.0), 1.0);
        assert!((trees_seen(60.0) - 0.5).abs() < 1e-9);
        assert_eq!(trees_seen(80.0), 0.0);
        assert_eq!(trees_seen(300.0), 0.0);
    }

    /// A cell is landable where the jumper, set down on it as it faces, would find nothing standing in it: not by a tree, yes farther off; past what
    /// stands is kept (`KEPT`), not known, so never.
    #[test]
    fn landable_ground_is_where_nothing_stands_in_the_jumper_s_room() {
        use crate::hud_stands::{Form, SHARES, Stands};
        let tree = Stands { at: [100.0, 40.0], foot: 0.0, form: Form::Crown { low: 2.0, high: 10.0, wide: 2.0, trunk: 0.3 }, what: "TREES", drawn: true, tree: None };
        let mut r = Relief::default();
        let room = Room { at: [100.0, 50.0], ahead: [0.0, -1.0], ..Room::default() };
        for _ in 0..SHARES {
            r.stood(&room, &mut |out| out(tree));
        }
        let cell_of = |v: &View, c: [f64; 2]| {
            let (o, size) = (v.own(c), 2.0 * v.radius / GRID as f64);
            (((o[0] + v.radius) / size) as usize, ((o[1] + v.radius) / size) as usize)
        };
        let v = view(25.0);
        let near = held(&r, &v);
        let (i, j) = cell_of(&v, tree.at);
        assert!(near[i][j], "on the tree");
        let (i, j) = cell_of(&v, [118.0, 62.0]);
        assert!(!near[i][j], "18 m right and 12 behind, clear");
        let wide = view(400.0);
        let far = held(&r, &wide);
        let (i, j) = cell_of(&wide, [370.0, 50.0]);
        assert!(far[i][j], "270 m off: what stands there is not kept");
    }

    /// The block's middle is the spot under the jumper, its far side ahead of it, its right the jumper's; its front's foot where it was put; what is
    /// higher and what is farther is higher on the window, what is farther deeper.
    #[test]
    fn the_block_lies_as_the_jumper_heads() {
        let v = view(25.0);
        assert_eq!(v.chart([0.0, 0.0]), [100.0, 50.0]);
        assert_eq!(v.chart([0.0, 25.0]), [100.0, 25.0], "its far side ahead");
        assert_eq!(v.chart([25.0, 0.0]), [125.0, 50.0], "its right, the jumper's");
        let back = v.chart(v.own([93.0, 41.0]));
        assert!((back[0] - 93.0).abs() < 1e-9 && (back[1] - 41.0).abs() < 1e-9, "a place of the chart in the block and back: {back:?}");
        let (front, _) = v.seen([0.0, -WALL, -SIDE]).expect("seen");
        assert!((front[0] - 792.0).abs() < 1e-6 && (front[1] - (700.0 - FRONT)).abs() < 1e-6, "its front's foot: {front:?}");
        let (low, d0) = v.seen(v.at([3.0, 4.0], 0.0)).expect("seen");
        let (high, _) = v.seen(v.at([3.0, 4.0], 3.0)).expect("seen");
        let (far, d1) = v.seen(v.at([3.0, 12.0], 0.0)).expect("seen");
        assert!(high[1] < low[1] - 10.0 && far[1] < low[1] && d1 > d0, "higher {high:?}, farther {far:?} and deeper than {low:?}");
        let g = v.own(v.shown.gate.expect("this one has its gate"));
        assert!(g[0] < -10.0, "the gate to its left: {g:?}");
        // (Its ground falling away: the whole of it higher, its lowest still over the sill.)
        let mut v = v;
        v.stood([792.0, 700.0], -20.0);
        let (foot, _) = v.seen([0.0, -20.0 - WALL, -SIDE]).expect("seen");
        assert!((foot[1] - (700.0 - FRONT)).abs() < 1e-6 && v.seen([0.0, -WALL, -SIDE]).expect("seen").0[1] < foot[1] - 10.0, "{foot:?}");
    }

    /// A face turned away from the eye is not drawn; one turned to it is, lit more as it faces the light; laid again, the farthest come first.
    #[test]
    fn faces_turned_away_are_not_drawn_and_the_far_come_first() {
        let v = view(25.0);
        let mut p = Painter::default();
        p.begin(1.0);
        let mut kept = Kept::default();
        let mut s = Sink::new(&mut p, &mut kept, &v);
        let quad = |z: f64, y: f64| [[-10.0, y, z], [10.0, y, z], [10.0, y, z + 10.0], [-10.0, y, z + 10.0]];
        s.face(&quad(0.0, 0.0), LAND, Some([0.0, -50.0, 5.0]));
        assert_eq!(s.p.marks.len(), 2, "a level face, under the eye: two triangles");
        s.face(&quad(0.0, 0.0), LAND, Some([0.0, 50.0, 5.0]));
        assert_eq!(s.p.marks.len(), 2, "its underside: none");
        s.face(&quad(60.0, 0.0), LAND, Some([0.0, -50.0, 65.0]));
        s.face(&quad(-60.0, 0.0), LAND, Some([0.0, -50.0, -55.0]));
        let depths: Vec<f32> = s.depths.clone();
        far_first(&mut p, 0, &mut kept);
        let first = (p.marks[0][0][1] + p.marks[0][1][1]) / 2.0;
        let last = (p.marks[5][0][1] + p.marks[5][1][1]) / 2.0;
        assert!(first < last, "the farthest, higher on the window, first: {first} then {last} ({depths:?})");
    }
}
