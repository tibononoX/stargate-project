//! The HUD's ground under a hover (rust/docs/systems/the-jumpers-hud.md, phase 3; docs/rust-plan/16-flying-better/12-the-ground-under-a-hover.md; the owner, 2026-12-29: "make it look less
//! "blocky", with gently fading edges and a better visual clarity"): the land under the ship as one smooth round piece, seen in perspective from behind and over it, fixed to the glass on a
//! beam out of the sill's middle, gone gently toward its rim; or flat, from straight above, on a screen (`hud_modes/flat.rs`). What one may set down on, what is too steep and the sea
//! each in its colour; the ship's outline where it would stand. On it what stands: the trees near by their pictures, all else and the gate as solids (`hud_solids.rs`), and the ship by its
//! own model, whatever ship it is ("make sure the correct models are displayed in holo for the ships too"). All of it is a picture of its own (`hud_pictured.rs`, `draw::holo`), told here each
//! frame from what `hud_relief.rs` keeps.
use crate::hud_edge::{Laid, inward};
use crate::hud_painter::{AMBER, Align, CYAN, GOLD, GREEN, Ink, PALE, Painter, Pen};
use crate::hud_pictured::Pictured;
use crate::hud_relief::{KEPT, Landing, RADII, Relief};
use crate::hud_signs::Sign;
use crate::hud_stands::Room;

/// A place in the block's own frame, points: right, up, ahead.
pub type P3 = [f64; 3];

/// The block, in points: half its side; its front's foot so far from the sill, the beam's; of its half side, how far its front's foot is taken to be.
pub const SIDE: f64 = 120.0;
const FRONT: f64 = 30.0;
const FOOT: f64 = 6.0;
const FORE: f64 = 0.86;
/// How far the land lifts or sinks it, eased past it (points).
pub const EASE: f64 = 60.0;
/// The eye it is seen from: so high over its middle (radians), so far from it (times its half side).
const ABOVE: f64 = 0.46;
const AWAY: f64 = 5.0;
/// From straight above, points: as good as without end.
const HIGH_OVER: f64 = 1e4;
/// Where its light comes from (a way in its own frame), and how lit what faces away from it still is; from straight above, more aslant, so that a slope is seen.
const LIGHT_WAY: P3 = [-0.45, 0.8, -0.4];
const SHADE: f64 = 0.35;
const FROM_ABOVE: (P3, f64) = ([-0.6, 0.62, 0.5], 0.28);
/// From how far out it fades, to nothing, over half its side.
pub const FADES: [f64; 2] = [0.52, 1.0];
/// How far a place on it may be to be marked, over half its side: past it, too faint.
const MARKED: f64 = 0.86;

/// Its colours, a HUD's own: ground one may set down on, ground one may not, too steep, water; its lines and how strong; the light on its hills' edges (from above, the water's);
/// the ship's outline, where it may set down and where not; what stands, what stands in its room and how much of each; the gate; the ship itself.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    pub clear: [f32; 3],
    pub held: [f32; 3],
    pub steep: [f32; 3],
    pub sea: [f32; 3],
    pub line: ([f32; 3], f32),
    pub rim: [f32; 3],
    pub print: [[f32; 3]; 2],
    pub thing: ([f32; 3], f32),
    pub room: ([f32; 3], f32),
    pub gilt: ([f32; 3], f32),
    /// How much of what is behind it its ground hides.
    pub hides: f32,
}
/// The jumper's.
pub const BLUE: Looks = Looks {
    clear: [0.07, 0.54, 0.37],
    held: [0.12, 0.30, 0.37],
    steep: [0.80, 0.42, 0.08],
    sea: [0.10, 0.30, 0.86],
    line: ([0.45, 0.95, 1.0], 0.45),
    rim: [0.10, 0.36, 0.42],
    print: [[0.49, 1.0, 0.82], [1.0, 0.42, 0.16]],
    thing: ([0.30, 0.70, 0.78], 0.9),
    room: (AMBER, 0.95),
    gilt: (GOLD, 0.95),
    hides: 0.84,
};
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

/// What the plate shows this frame: the place under the ship on the chart (m) and its heading there (a level unit way, on the chart's x and z); its height over the ground (m) (its
/// feet's); the gate's place on the chart; whether it may set down where it is (none: not known yet).
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    pub at: [f64; 2],
    pub ahead: [f64; 2],
    pub high: f64,
    pub gate: Option<[f64; 2]>,
    pub landing: Option<Landing>,
    /// Which ship hovers there; its ways, to its port, its roof and its nose.
    pub craft: sim::craft::Craft,
    pub ways: [P3; 3],
}

/// How much less of what stands is seen while the clear places among it are shown (the mockup's trees are clear bubbles).
const THROUGH: f32 = 0.62;

/// What is kept from frame to frame: what its picture is told; the radius it shows (m) and when it was last laid.
#[derive(Default)]
pub struct Kept {
    pub picture: Pictured,
    zoom: Option<(f64, web_time::Instant)>,
    /// How far the lowest ground of it lies under the spot (points, none or less), eased.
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
/// how far; flat, seen from straight above.
#[derive(Clone, Copy, Debug)]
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
    pub flat: Option<Flat>,
}
/// Seen from straight above: the four corners of its map on the window (px: its top left, top right, bottom left, bottom right), how far right and ahead of the spot it goes (points).
#[derive(Clone, Copy, Debug)]
pub struct Flat {
    pub corners: [[f64; 2]; 4],
    pub span: [f64; 2],
}
impl View {
    /// Of the block so wide (m), its front's foot at a place of the window (px), its ways right and up (units), so many px a point.
    pub fn of(radius: f64, (foot, right, up, unit): ([f64; 2], [f64; 2], [f64; 2], f64), shown: Shown, under: f64) -> View {
        let mut v = View { anchor: foot, right, up, unit, k: SIDE / radius, radius, shown, under, sin: ABOVE.sin(), cos: ABOVE.cos(), away: AWAY * SIDE, flat: None };
        v.stood(foot, 0.0);
        v
    }
    /// The same from straight above, on a map.
    pub fn above(radius: f64, flat: Flat, shown: Shown, under: f64) -> View {
        let [a, b, c, d] = flat.corners;
        let wide = 0.5 * ((b[0] - a[0]).hypot(b[1] - a[1]) + (d[0] - c[0]).hypot(d[1] - c[1]));
        View { flat: Some(flat), unit: wide / (2.0 * flat.span[0]), ..View::of(radius, ([0.0; 2], [1.0, 0.0], [0.0, -1.0], 1.0), shown, under) }
    }
    /// How far from the spot a mark may lie on it that way (right, ahead; a unit way), m.
    pub fn edge(&self, [a, b]: [f64; 2]) -> f64 {
        match &self.flat {
            Some(f) => (f.span[0] / a.abs().max(1e-9)).min(f.span[1] / b.abs().max(1e-9)) / self.k,
            None => MARKED * self.radius,
        }
    }
    /// Whether anything of what stands at a place of its own reckoning is on it, so wide itself, m.
    pub fn holds(&self, [a, b]: [f64; 2], wide: f64) -> bool {
        match &self.flat {
            Some(f) => a.abs() < f.span[0] / self.k + wide && b.abs() < f.span[1] / self.k + wide,
            None => a.hypot(b) < self.radius,
        }
    }
    /// Its front's foot at that place of the window, its lowest ground so far under the spot's (points).
    fn stood(&mut self, foot: [f64; 2], low: f64) {
        self.anchor = foot;
        if let Some((w, _)) = self.seen([0.0, low, -FORE * SIDE]) {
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
        if self.flat.is_some() { [0.0, HIGH_OVER, 0.0] } else { [0.0, self.away * self.sin, -self.away * self.cos] }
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
        if self.flat.is_some() {
            return Some(([q[0], q[2]], HIGH_OVER - q[1]));
        }
        let (s, c, w) = (self.sin, self.cos, self.away);
        let p = [q[0], q[1] - w * s, q[2] + w * c];
        let d = -p[1] * s + p[2] * c;
        (d >= 0.2 * w).then(|| ([q[0] * w / d, (p[1] * c + p[2] * s) * w / d], d))
    }
    /// Where a place so seen falls on the window (px).
    pub fn window(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        if let Some(Flat { corners: [a, b, c, d], span }) = &self.flat {
            let (s, t) = (0.5 + 0.5 * x / span[0], 0.5 - 0.5 * y / span[1]);
            return [0, 1].map(|k| (a[k] + (b[k] - a[k]) * s) * (1.0 - t) + (c[k] + (d[k] - c[k]) * s) * t);
        }
        let u = self.unit;
        [self.anchor[0] + (self.right[0] * x + self.up[0] * y) * u, self.anchor[1] + (self.right[1] * x + self.up[1] * y) * u]
    }
    /// Where a place of the block falls on the window (px) and how far it is from the eye (points); none, behind it.
    pub fn seen(&self, q: P3) -> Option<([f64; 2], f64)> {
        self.projected(q).map(|(w, d)| (self.window(w), d))
    }
}

/// What lays its flat faces into its picture, as lit.
pub struct Sink<'a> {
    pub picture: &'a mut Pictured,
    pub view: &'a View,
    pub looks: &'a Looks,
    eye: P3,
    light: (P3, f64),
}
impl<'a> Sink<'a> {
    pub fn new(picture: &'a mut Pictured, view: &'a View, looks: &'a Looks) -> Sink<'a> {
        Sink { picture, view, looks, eye: view.eye(), light: light(view) }
    }
    /// A flat face (three or four corners), lit by its turn: its way out from a place inside what it bounds (none: two-sided, turned to the eye); none
    /// drawn turned away from the eye.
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
        let (way, shade) = self.light;
        let (lit, a) = ((shade + (1.0 - shade) * (dot(normal, way) / l).max(0.0)) as f32, alpha.clamp(0.0, 1.0));
        let corner = |q: P3| [[q[0] as f32, q[1] as f32, q[2] as f32, 1.0], [colour[0] * lit * a, colour[1] * lit * a, colour[2] * lit * a, a]];
        let f = &mut self.picture.flat;
        if f.len() + 6 <= draw::holo::FLATS {
            f.extend([c[0], c[1], c[2]].map(corner));
            if n == 4 {
                f.extend([c[0], c[2], c[3]].map(corner));
            }
        }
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
/// Itself alone, its front's foot at a place of the window (px), its ways right and up there (units), so many px a point; on a shaft of light or not.
fn standing(p: &mut Painter, ((foot, right, up), unit, beams): (On, f64, bool), (r, shown): (&Relief, &Shown), kept: &mut Kept) {
    let Some(of) = r.of else { return };
    let now = web_time::Instant::now();
    let part = kept.part(now);
    let radius = kept.zoomed(kept.wide.unwrap_or(RADII[of.2]), now);
    let mut view = View::of(radius, (foot, right, up, unit), *shown, r.height(shown.at).unwrap_or(0.0));
    kept.low += (lowest(r, &view) - kept.low) * part;
    view.stood(foot, kept.low);
    if beams {
        shaft(p, (foot, right, up));
    }
    pictured((r, &BLUE), &view, kept);
    kept.picture.mark(p, &view);
    dropped(p, &view);
    kept.view = Some(view);
}
/// The same from straight above, on a map (`Flat`), in a HUD's own colours; so much of its picture's width beside it the ship's from its side, seen by that. How it was seen is kept too.
pub(crate) fn mapped(p: &mut Painter, (flat, looks, aside): (Flat, &Looks, Option<crate::hud_pictured::Aside>), (r, shown): (&Relief, &Shown), kept: &mut Kept) {
    let Some(of) = r.of else { return };
    let radius = kept.zoomed(kept.wide.unwrap_or(RADII[of.2]), web_time::Instant::now());
    let view = View::above(radius, flat, *shown, r.height(shown.at).unwrap_or(0.0));
    kept.picture.aside = aside;
    pictured((r, looks), &view, kept);
    kept.picture.mark(p, &view);
    kept.view = Some(view);
}
/// Its lowest ground under the spot's, points, none or less: where its foot is to stand.
fn lowest(r: &Relief, v: &View) -> f64 {
    const LOOKED: usize = 9;
    let place = |i: usize| (i as f64 / (LOOKED - 1) as f64 * 2.0 - 1.0) * FORE * v.radius;
    let all = (0..LOOKED * LOOKED).map(|k| [place(k % LOOKED), place(k / LOOKED)]).filter(|q| q[0].hypot(q[1]) <= v.radius);
    all.filter_map(|q| r.height(v.chart(q))).fold(0.0, |low, h| low.min(v.lift(h - v.under)))
}
/// Its picture told: its ground, what stands on it, the gate, the ship's outline; the ship itself is told by who knows its model (`Pictured::ship`).
fn pictured((r, looks): (&Relief, &Looks), v: &View, kept: &mut Kept) {
    let seen = trees_seen(v.shown.high);
    let dim = seen as f32 * (1.0 - THROUGH * kept.through as f32);
    kept.picture.begin(v, light(v), (looks, [dim, seen as f32]));
    let room = Room { at: v.shown.at, ahead: v.shown.ahead, craft: v.shown.craft };
    kept.picture.ground(r, v);
    let mut sink = Sink::new(&mut kept.picture, v, looks);
    // (Every thing within `ALL` of it; every tree out to `KEPT` by its pictures, as much as its height lets them be seen (the owner,
    // 2026-12-22: "Can we extend impostors to larger radius now?"); none farther.)
    for s in r.stands_near(v.shown.at, if seen > 0.0 { KEPT } else { ALL }) {
        let far = (s.at[0] - v.shown.at[0]).hypot(s.at[1] - v.shown.at[1]);
        // (Farther, the small ones fade and are left out (the owner, 2026-12-22: "Drop the small far trees to keep the CPU lower and fade them
        // out gradually too").)
        let tall = tall_enough(far, s.form.top());
        match s.tree.filter(|_| seen > 0.0 && tall > 0.0) {
            Some(t) => sink.picture.tree(v, (s, &t), r.height(s.at).unwrap_or(s.foot) - v.under, (room.holds(s), tall as f32)),
            None if far <= ALL => crate::hud_solids::stands(&mut sink, r, (s, room.holds(s))),
            None => {}
        }
    }
    crate::hud_solids::gate(&mut sink, r);
    kept.picture.laid = true;
}
/// A dashed line from the ship's feet down to the ground under it.
fn dropped(p: &mut Painter, v: &View) {
    let feet = v.lift(v.shown.high.max(0.0));
    let mut y = 2.0;
    while y + 1.0 < feet {
        if let (Some(a), Some(b)) = (v.seen([0.0, y, 0.0]), v.seen([0.0, (y + 3.0).min(feet), 0.0])) {
            p.line(a.0, b.0, &Pen::of(GOLD, 0.9, 1.2));
        }
        y += 6.0;
    }
}
/// The light it stands in, out of the sill, wider and fainter as it goes up: a few one in another, so that its sides are soft.
fn shaft(p: &mut Painter, (foot, right, up): On) {
    let u = p.unit;
    let at = |x: f64, y: f64| [foot[0] + (right[0] * x + up[0] * y) * u, foot[1] + (right[1] * x + up[1] * y) * u];
    for k in 0..4 {
        let by = 1.0 - 0.2 * k as f64;
        let ([near, far], top) = ([14.0 * by, 78.0 * by], FRONT + 26.0);
        p.fade([at(-near, FOOT), at(-far, top), at(near, FOOT), at(far, top)], CYAN, [0.11, 0.0]);
    }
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
    // (Past the hologram's side and over the sill's tabs, where speed and height are, and over the coordinates on their end: `hud_where.rs`.)
    let at = [foot[0] + (right[0] * 170.0 + up[0] * 64.0) * u, foot[1] + (right[1] * 170.0 + up[1] * 64.0) * u];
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

/// Its light's way, a unit, and how lit what faces away from it is.
fn light(v: &View) -> (P3, f64) {
    let (way, shade) = if v.flat.is_some() { FROM_ABOVE } else { (LIGHT_WAY, SHADE) };
    (scale(way, 1.0 / dot(way, way).sqrt()), shade)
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
        let shown = Shown { at: [100.0, 50.0], ahead: [0.0, -1.0], high: 2.0, gate: Some([88.0, 52.0]), landing: None, craft: Default::default(), ways: [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]] };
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
        let (front, _) = v.seen([0.0, 0.0, -FORE * SIDE]).expect("seen");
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
        let (foot, _) = v.seen([0.0, -20.0, -FORE * SIDE]).expect("seen");
        assert!((foot[1] - (700.0 - FRONT)).abs() < 1e-6 && v.seen([0.0, 0.0, -FORE * SIDE]).expect("seen").0[1] < foot[1] - 10.0, "{foot:?}");
    }

    /// Flat, its map's middle is the spot under the ship, its top ahead, its right the ship's; whatever way its screen is seen, nothing of it is marked past that screen's edge.
    #[test]
    fn its_map_lies_in_its_screen() {
        let corners = [[400.0, 300.0], [700.0, 320.0], [390.0, 420.0], [710.0, 450.0]];
        let v = View::above(50.0, Flat { corners, span: [180.0, 74.0] }, view(50.0).shown, 0.0);
        let on = |o: [f64; 2]| v.seen(v.at(o, 0.0)).expect("seen").0;
        let (here, ahead, right) = (on([0.0; 2]), on([0.0, 10.0]), on([10.0, 0.0]));
        assert!(ahead[1] < here[1] - 5.0 && right[0] > here[0] + 5.0, "{here:?} {ahead:?} {right:?}");
        for k in 0..32 {
            let t = k as f64 * 0.2;
            let way = [t.cos(), t.sin()];
            let far = v.edge(way);
            let [x, y] = on([far * way[0], far * way[1]]);
            assert!((390.0..=710.0).contains(&x) && (300.0 - 1e-6..=450.0 + 1e-6).contains(&y), "{way:?}: {x} {y}");
            assert!(v.holds([0.99 * far * way[0], 0.99 * far * way[1]], 0.0) && !v.holds([1.01 * far * way[0], 1.01 * far * way[1]], 0.0));
        }
    }

    /// A face turned away from the eye is not drawn; one turned to it is, lit more as it faces the light.
    #[test]
    fn faces_turned_away_are_not_drawn() {
        let v = view(25.0);
        let mut pic = Pictured::default();
        let mut s = Sink::new(&mut pic, &v, &BLUE);
        let level = [[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 10.0], [-10.0, 0.0, 10.0]];
        s.face(&level, BLUE.thing, Some([0.0, -50.0, 5.0]));
        assert_eq!(s.picture.flat.len(), 6, "a level face, under the eye: two triangles");
        s.face(&level, BLUE.thing, Some([0.0, 50.0, 5.0]));
        assert_eq!(s.picture.flat.len(), 6, "its underside: none");
        s.face(&level.map(|[x, _, z]| [x, z - 5.0, 0.0]), BLUE.thing, Some([0.0, 0.0, 5.0]));
        let green = |k: usize| s.picture.flat[k][1][1];
        assert!(s.picture.flat.len() == 12 && green(0) > green(6), "turned to its light, brighter: {} against {}", green(0), green(6));
    }
}
