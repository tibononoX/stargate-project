//! The HUD's edge (rust/docs/systems/the-jumpers-hud.md, phase 1; the second round's `rail`, `figures`, `nose`, `going` in
//! docs/jumper-plan/14-hud/edge.html): a lit line in the frame along the pillar and the stepped sill, doubled, straight along the glass's rim, its node at
//! their corner; the mode in a raised tab of the sill with a bar of its speed; speed and height in another past the nose's; where it goes, at infinity. In the second round's
//! points (`Painter::unit` of them a pixel), laid each frame from where the glass's edge falls on the window.
pub use sim::felt::Mode;

use crate::arriving::{CLIMB, Read};
use crate::hud::{Lens, Pane};
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, Ink, LIGHT, PALE, Painter, Pen, WHITE, Words, height, speed};
use crate::hud_signs::{Sign, laid};
use crate::hud_space::clock;

/// The letters' sizes, by their place in `hud::SIZES`.
const FIGURE: usize = 0;
const UNIT: usize = 1;
const SAID: usize = 2;
const SMALL: usize = 3;
/// How much the tabs' panes darken what is behind them.
const TAB_PANE: f32 = 0.3;
/// Where height is said in its tab, from the tab's start (points): past speed at its widest.
const HEIGHT: f64 = 95.0;

/// The rail's way along the glass's edge, from up its pillar down to its corner, then along its sill: its points on the glass's reckoning (across, up;
/// m), how far along it each is (m), which is the corner; which way across the glass the seat it is for faces (1 its port side, -1 its starboard).
pub struct Rail {
    pub points: Vec<[f64; 2]>,
    pub along: Vec<f64>,
    pub corner: usize,
    pub side: f64,
    /// How far from the glass's middle the mode's tab begins, m; a line along the window's foot alone, with no pillar (`hud_outside.rs`).
    pub near: f64,
    pub foot: bool,
}
impl Rail {
    /// Level, from so far to port of the glass's middle to as far to starboard (m).
    pub fn foot(half: f64) -> Rail {
        let steps = (2.0 * half / 0.02).ceil() as usize;
        let along: Vec<f64> = (0..=steps).map(|k| 2.0 * half * k as f64 / steps as f64).collect();
        Rail { points: along.iter().map(|s| [half - s, 0.0]).collect(), along, corner: 0, side: 1.0, near: 0.08, foot: true }
    }
    /// How much of its line there is so far along it: all, but by the ends of one with no pillar.
    fn ends(&self, s: f64) -> f64 {
        let end = self.along.last().copied().unwrap_or(0.0);
        if self.foot { (s.min(end - s) / 0.4).clamp(0.0, 1.0) } else { 1.0 }
    }
    /// Along the glass's outline (`forms::jumper::windshield::glass`, from its starboard lower corner round by its sill) for a seat on that side (1 port):
    /// its points no further apart than 2 cm.
    pub fn of(glass: &[[f64; 2]], side: f64) -> Rail {
        // (Its sill is its first ten points, starboard to port; its pillars rise from either end of it.)
        let (sill, n) = (10, glass.len());
        let pillar: Vec<[f64; 2]> = if side > 0.0 { glass[sill..sill + 25].iter().rev().copied().collect() } else { glass[n - 25..].to_vec() };
        let foot: Vec<[f64; 2]> = if side > 0.0 { glass[..sill].iter().rev().copied().collect() } else { glass[..sill].to_vec() };
        let (mut points, mut corner) = (Vec::new(), 0);
        for (k, p) in pillar.iter().chain(&foot).enumerate() {
            if let Some(last) = points.last().copied() {
                let far = dist(last, *p);
                let steps = (far / 0.02).ceil().max(1.0) as usize;
                points.extend((1..steps).map(|k| lerp(last, *p, k as f64 / steps as f64)));
            }
            // (The corner: the sill's first point, where the pillar comes down to it.)
            if k == pillar.len() {
                corner = points.len();
            }
            points.push(*p);
        }
        let mut along = Vec::with_capacity(points.len());
        let mut s = 0.0;
        for (k, p) in points.iter().enumerate() {
            if k > 0 {
                s += dist(points[k - 1], *p);
            }
            along.push(s);
        }
        Rail { points, along, corner, side, near: 0.64, foot: false }
    }
    /// How far along it a place of its sill is, by how far across the glass (m).
    pub fn at_across(&self, x: f64) -> f64 {
        let k = (self.corner..self.points.len() - 1).find(|&k| (self.points[k][0] - x) * (self.points[k + 1][0] - x) <= 0.0).unwrap_or(self.points.len() - 2);
        let (a, b) = (self.points[k], self.points[k + 1]);
        let t = if (b[0] - a[0]).abs() < 1e-9 { 0.0 } else { ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0) };
        self.along[k] + t * (self.along[k + 1] - self.along[k])
    }
    /// How far along it a place of its pillar is, by how far up the glass (m).
    pub fn at_up(&self, v: f64) -> f64 {
        let k = (0..self.corner).rev().find(|&k| (self.points[k][1] - v) * (self.points[k + 1][1] - v) <= 0.0).unwrap_or(0);
        let (a, b) = (self.points[k], self.points[k + 1]);
        let t = if (b[1] - a[1]).abs() < 1e-9 { 0.0 } else { ((v - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0) };
        self.along[k] + t * (self.along[k + 1] - self.along[k])
    }
}

impl Rail {
    /// The place so far along it (m).
    fn at(&self, s: f64) -> [f64; 2] {
        let k = self.along.partition_point(|a| *a < s).clamp(1, self.points.len() - 1);
        let (a, b) = (self.along[k - 1], self.along[k]);
        lerp(self.points[k - 1], self.points[k], ((s - a) / (b - a).max(1e-9)).clamp(0.0, 1.0))
    }
}

/// What the edge shows of the flight: its mode, its throttle (0 to 1), its nose's way and where it goes (on the chart; none, too slow to say), its speed
/// (m/s), its height (m) said with what (R: over what is under it), and the figure under that with what it is; what its bar and its time say.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub mode: Mode,
    pub throttle: f64,
    pub nose: [f64; 3],
    pub going: Option<[f64; 3]>,
    pub speed: f64,
    pub height: (Option<Sign>, f64),
    pub under: Option<(Sign, f64)>,
    pub engine: Engine,
    pub read: Read,
}
/// Its engine as the edge shows it (the owner, 2026-12-24: the HUD up with it off, and "some UI change to visually show the player its engines are off"):
/// on or off, for how long, s; off, whether it falls.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    pub on: bool,
    pub since: f64,
    pub falls: bool,
}
impl Engine {
    /// Long on.
    pub const RUNS: Engine = Engine { on: true, since: 1e9, falls: false };
    pub fn of(p: &sim::aboard::power::Power, in_the_air: bool) -> Engine {
        Engine { on: p.engine, since: p.since, falls: in_the_air && !p.engine }
    }
}

/// What the edge is laid on this frame: the eye; the plane of the frame's face round the glass as it sees it, where the view through the glass ends
/// (the rail runs along the glass's outline there); how far across the glass the eye is (m, its reckoning), the rail for its seat; kept from frame to
/// frame, its points on the window (none, behind or too near), a line's points and how faded each is.
pub struct Laid<'a> {
    pub lens: &'a Lens,
    pub rim: &'a Pane,
    pub across: f64,
    pub rail: &'a Rail,
    pub on: &'a mut Vec<Option<[f64; 2]>>,
    pub line: &'a mut Vec<[f64; 2]>,
    pub fades: &'a mut Vec<f32>,
}

/// What the edge leaves for the rest: which side of the rail the glass is on, on the window (1: the way `inward` takes as into it); the box speed
/// and height take on the window (left, top, right, bottom; px), kept clear; the box both tabs of the sill take, kept clear of docks; the middle of
/// the room between the two, on their words' line.
#[derive(Clone, Copy, Debug)]
pub struct Edged {
    pub sign: f64,
    pub figures: Option<[f64; 4]>,
    pub tabs: Option<[f64; 4]>,
    pub between: Option<[f64; 2]>,
}

/// The edge, this frame.
pub fn edge(p: &mut Painter, l: &mut Laid<'_>, f: &Flight) -> Edged {
    let edged = rail(p, l, f);
    going(p, l.lens, f);
    edged
}

/// Where the rail's points fall on the window, and the way into the glass at each (mitred at its corners), px; none where a point is behind the eye.
fn project(l: &mut Laid<'_>) -> Option<[f64; 2]> {
    l.on.clear();
    for q in &l.rail.points {
        l.on.push(placed(l.lens, l.rim, *q));
    }
    // (The glass's middle, to know which side of the rail is in it.)
    l.lens.on_window(l.rim.at([0.0, 2.7]))
}
/// Where a place of the glass's reckoning falls on the window, px; none behind the eye or beside it.
fn placed(lens: &Lens, rim: &Pane, q: [f64; 2]) -> Option<[f64; 2]> {
    let e = rim.at(q);
    if e[2] > 0.05 { lens.on_window(e).filter(|w| w[0].abs() < 1e5 && w[1].abs() < 1e5) } else { None }
}
/// The same, so far into the glass (px) off a line through it that goes `way` there (its reckoning).
fn off(l: &Laid<'_>, q: [f64; 2], way: [f64; 2], (sign, into): (f64, f64)) -> Option<[f64; 2]> {
    let (a, b) = (placed(l.lens, l.rim, q)?, placed(l.lens, l.rim, [q[0] + 0.01 * way[0], q[1] + 0.01 * way[1]])?);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let k = into * sign / dx.hypot(dy).max(1e-9);
    Some([a[0] + k * dy, a[1] - k * dx])
}
/// The way into the glass at a point of the rail, px: square to it, mitred where it turns; none, where it is not on the window.
pub(crate) fn inward(on: &[Option<[f64; 2]>], k: usize, sign: f64) -> Option<[f64; 2]> {
    let at = on[k]?;
    let square = |a: [f64; 2], b: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-9);
        [sign * dy / l, -sign * dx / l]
    };
    let before = k.checked_sub(1).and_then(|j| on[j]).map(|b| square(b, at));
    let after = on.get(k + 1).copied().flatten().map(|a| square(at, a));
    match (before, after) {
        (Some(a), Some(b)) => {
            let m = [a[0] + b[0], a[1] + b[1]];
            let l = m[0].hypot(m[1]);
            if l < 1e-6 {
                return Some(a);
            }
            let m = [m[0] / l, m[1] / l];
            let k = 1.0 / (m[0] * b[0] + m[1] * b[1]).max(0.5);
            Some([m[0] * k, m[1] * k])
        }
        (Some(a), None) | (None, Some(a)) => Some(a),
        (None, None) => None,
    }
}

/// A tab of the sill, raised over it for words: from where to where along the rail (m); how far up the glass its foot is (m, its reckoning), the
/// highest the sill comes under it: the tab is level though the sill steps down or up under its words (the owner, 2026-12-23, of the line that went
/// through them: "Fix all nine"); where its two ends come down to the rail's line.
struct Tab {
    span: [f64; 2],
    level: f64,
    foot: [f64; 2],
}
/// How high a tab stands over its foot; how high its words' line does (points).
const TAB_HIGH: f64 = 22.0;
const TAB_LINE: f64 = 9.0;
impl Tab {
    fn of(r: &Rail, span: [f64; 2]) -> Tab {
        let ends = r.at(span[0])[1].max(r.at(span[1])[1]);
        let level = r.points.iter().zip(&r.along).filter(|(_, s)| (span[0]..=span[1]).contains(*s)).fold(ends, |v, (q, _)| v.max(q[1]));
        // (As steep whether it comes down to the sill at its foot or to a step under it.)
        let foot = |s: f64, out: f64| s + out * (0.016 + 0.2 * (level - r.at(s)[1]));
        Tab { span, level, foot: [foot(span[0], -1.0), foot(span[1], 1.0)] }
    }
    /// A place of its foot, by how far along the rail (m), so far into the glass on the window (px).
    fn over(&self, l: &Laid<'_>, s: f64, (sign, into): (f64, f64)) -> Option<[f64; 2]> {
        off(l, [l.rail.at(s)[0], self.level], [-l.rail.side, 0.0], (sign, into))
    }
    /// The rail's line round it, so far into the glass (points): up from the rail, over it, down to the rail.
    fn corners(&self, l: &Laid<'_>, (sign, into, u): (f64, f64, f64)) -> [Option<[f64; 2]>; 4] {
        let r = l.rail;
        let rail = |s: f64| {
            let (a, b) = (r.at(s - 0.004), r.at(s + 0.004));
            let long = dist(a, b).max(1e-9);
            off(l, r.at(s), [(b[0] - a[0]) / long, (b[1] - a[1]) / long], (sign, into * u))
        };
        let top = (sign, (into + TAB_HIGH) * u);
        [rail(self.foot[0]), self.over(l, self.span[0], top), self.over(l, self.span[1], top), rail(self.foot[1])]
    }
}

/// One of the rail's lines, so far into the glass (points; over the tabs), from and to where along it (m), each piece as faded as `fade` says there;
/// broken where it leaves the window.
fn rail_line(p: &mut Painter, l: &mut Laid<'_>, (sign, into, tabs): (f64, f64, &[Tab]), (from, to): (f64, f64), pen: &Pen, fade: &dyn Fn(f64) -> f32) {
    let u = p.unit;
    l.line.clear();
    l.fades.clear();
    let flush = |p: &mut Painter, line: &mut Vec<[f64; 2]>, fades: &mut Vec<f32>| {
        if line.len() > 1 {
            p.path_faded(line, pen, false, &|i| 0.5 * (fades[i] + fades[(i + 1).min(fades.len() - 1)]));
        }
        line.clear();
        fades.clear();
    };
    let mut over = None;
    for k in 0..l.rail.points.len() {
        let s = l.rail.along[k];
        if s < from || s > to {
            continue;
        }
        // (A tab: its corners once, in place of the rail's points under it.)
        let tab = tabs.iter().position(|t| (t.foot[0]..=t.foot[1]).contains(&s));
        if let Some(i) = tab {
            if over != tab {
                let t = &tabs[i];
                for (c, s) in t.corners(l, (sign, into, u)).into_iter().zip([t.foot[0], t.span[0], t.span[1], t.foot[1]]) {
                    match c {
                        Some(c) => {
                            l.line.push(c);
                            l.fades.push(fade(s));
                        }
                        None => flush(p, l.line, l.fades),
                    }
                }
            }
            over = tab;
            continue;
        }
        match (l.on[k], inward(l.on, k, sign)) {
            (Some(at), Some(n)) => {
                let d = into * u;
                l.line.push([at[0] + n[0] * d, at[1] + n[1] * d]);
                l.fades.push(fade(s));
            }
            _ => flush(p, l.line, l.fades),
        }
    }
    flush(p, l.line, l.fades);
}

/// The sill's two tabs: the mode's, the figures' past the nose. Each as long on the window however wide its speed makes the view: its words are as large,
/// and the glass smaller there.
fn tabs_of(p: &Painter, l: &Laid<'_>) -> [Tab; 2] {
    let (r, k) = (l.rail, p.wider());
    let (x, axis, end) = (|v: f64| r.side * v, r.at_across(l.across), *r.along.last().unwrap_or(&0.0));
    [Tab::of(r, [r.at_across(x(r.near + 0.29 * k)), r.at_across(x(r.near))]), Tab::of(r, [axis + 0.05, (axis + 0.05 + 0.53 * k).min(end - 0.1)])]
}
/// A light runs along the edge in so long, s, as the mode changes, and dies in so long after.
const RUNS: f64 = 0.4;
const DIES: f64 = 0.25;
/// The rail, its engine off: so much of it; how long it takes to fade to that, s.
const FAINT: f64 = 0.4;
const FADES: f64 = 0.3;
/// From where on the rail its light runs, and to where, either way (m along it): out of the mode's tab.
struct Run {
    top: f64,
    from: f64,
    end: f64,
}
impl Run {
    fn of(r: &Rail, tab: &Tab) -> Run {
        Run { top: r.at_up(3.3), from: 0.5 * (tab.span[0] + tab.span[1]), end: *r.along.last().unwrap_or(&0.0) }
    }
    /// How much of the rail there is so far along it: all of it, its engine on, from as the light has gone by; faint, off.
    fn strong(&self, s: f64, e: &Engine) -> f32 {
        let at = if s < self.from { (self.from - s) / (self.from - self.top) } else { (s - self.from) / (self.end - self.from) };
        let lit = if e.on { (e.since / RUNS - at.min(1.0)) / 0.12 } else { 1.0 - e.since / FADES };
        (FAINT + (1.0 - FAINT) * lit.clamp(0.0, 1.0)) as f32
    }
}
/// The mode changed, or its engine came on, `since` s ago: from its tab up the pillar and along the sill at once, to their ends (the edge laid already this frame).
pub fn runs(p: &mut Painter, l: &mut Laid<'_>, (sign, since): (f64, f64)) {
    if !(0.0..RUNS + DIES).contains(&since) || l.on.is_empty() {
        return;
    }
    let tabs = tabs_of(p, l);
    let Run { top, from, end } = Run::of(l.rail, &tabs[0]);
    let (left, rail) = (1.0 - ((since - RUNS) / DIES).clamp(0.0, 1.0), l.rail);
    let lit = move |s: f64| {
        let (gone, all) = if s < from { (from - s, from - top) } else { (s - from, end - from) };
        // (Its head sharp, its tail long.)
        let behind = all * since / RUNS - gone;
        let v = if behind < 0.0 { 1.0 + behind / 0.06 } else { (-behind / (0.18 * all.max(0.1))).exp() };
        (left * v.max(0.0) * rail.ends(s)) as f32
    };
    rail_line(p, l, (sign, 5.0, &tabs), (top, end), &Pen::of(WHITE, 1.0, 2.6).glowing(8.0), &lit);
}

/// The rail: its outer line, lit, straight along the glass's edge (the owner, 2026-12-23: "Make the lines follow the windshield rim straight tho, avoid
/// weird jumps like these": it had a notch before the eye and two up the pillar), raised over its tabs alone; its inner line, thin, broken round
/// the tabs; its root, a node at the corner and a short third line up the pillar; the mode in the first tab, the throttle at its
/// end (the tab long enough for both at 100 %); speed and height in the second, past the nose, as far as where the sill rises again.
fn rail(p: &mut Painter, l: &mut Laid<'_>, f: &Flight) -> Edged {
    let Some(middle) = project(l) else { return Edged { sign: 1.0, figures: None, tabs: None, between: None } };
    let r = l.rail;
    let (corner, end) = (r.along[r.corner], *r.along.last().unwrap_or(&0.0));
    // (Which side of the rail the glass is on, on the window: that of its middle, seen from the corner.)
    let sign = match (l.on[r.corner], inward(l.on, r.corner, 1.0)) {
        (Some(c), Some(n)) if n[0] * (middle[0] - c[0]) + n[1] * (middle[1] - c[1]) < 0.0 => -1.0,
        _ => 1.0,
    };
    let tabs = tabs_of(p, l);
    // (The outer line fades in up the pillar, from nothing at its top to whole a metre above the corner.)
    // (Its engine off, all of it faint; as it comes on, whole behind the light that runs along it.)
    let (run, engine) = (Run::of(r, &tabs[0]), f.engine);
    let top = run.top;
    let strong = |s: f64| run.strong(s, &engine) * r.ends(s) as f32;
    let fade_in = |s: f64| strong(s) * (((s - top) / (corner - 0.3 - top).max(0.1)).clamp(0.0, 1.0)) as f32;
    let outer = Pen::of(BLUE, 0.8, 1.8).glowing(2.4);
    rail_line(p, l, (sign, 5.0, &tabs), (top, end), &outer, &fade_in);
    let inner = Pen::of(LIGHT, 0.6, 1.0);
    let inner_in = |s: f64| strong(s) * (0.6 * (((s - r.at_up(3.0)) / 0.5).clamp(0.0, 1.0)) as f32 + 0.4);
    rail_line(p, l, (sign, 12.0, &[]), (r.at_up(3.0), corner + 0.002), &inner, &inner_in);
    for (a, b) in [(corner + 0.002, tabs[0].foot[0]), (tabs[0].foot[1], tabs[1].foot[0]), (tabs[1].foot[1], end)] {
        rail_line(p, l, (sign, 12.0, &[]), (a, b), &inner, &strong);
    }
    rail_line(p, l, (sign, 19.0, &[]), (corner - 0.09, corner - 0.005), &Pen::of(LIGHT, 0.45, 1.0), &strong);
    if let (Some(c), Some(n), false) = (l.on[r.corner], inward(l.on, r.corner, sign), r.foot) {
        let d = 5.0 * p.unit;
        p.diamond([c[0] + n[0] * d, c[1] + n[1] * d], 6.0, &Pen::of(LIGHT, strong(corner), 1.0).glowing(3.0));
    }
    let from = p.marks.len();
    let mode = tab_words(p, l, (&tabs[0], sign), f);
    let figures = figures(p, l, (&tabs[1], sign), f);
    // (A faint pane under each tab's words, as a display has, so that they hold over a bright sky.)
    // (Its engine off, said over land that may be coming up at it: twice as dark.)
    let off = if engine.on { TAB_PANE } else { 2.0 * TAB_PANE };
    for ([x0, y0, x1, y1], dark) in [mode.map(|b| (b, off)), figures.map(|b| (b, TAB_PANE))].into_iter().flatten() {
        p.pane_under(from, [[x0, y0], [x1, y0], [x0, y1 + 4.0 * p.unit]], 12.0, dark);
    }
    let (tabs, between) = match (mode, figures) {
        (Some(a), Some(b)) => (
            Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
            // (From the co-pilot's seat the first is on the right.)
            Some([0.5 * (a[2].min(b[2]) + a[0].max(b[0])), 0.5 * (a[3] + b[3]) - 6.0 * p.unit]),
        ),
        (a, b) => (a.or(b), None),
    };
    Edged { sign, figures, tabs, between }
}

/// A tab's line, left to right on the window: so far into the glass from its foot at either end of it.
fn tab_line(p: &Painter, l: &Laid<'_>, (tab, sign): (&Tab, f64)) -> Option<([f64; 2], [f64; 2])> {
    let line = (sign, TAB_LINE * p.unit);
    let (start, end) = (tab.over(l, tab.span[0], line)?, tab.over(l, tab.span[1], line)?);
    Some(if start[0] <= end[0] { (start, end) } else { (end, start) })
}

/// The mode by its word, or what is so in its place; whether that is a warning.
pub fn says(f: &Flight) -> (&'static str, bool) {
    match (f.engine.on, f.read.brings, f.mode) {
        (false, ..) => ("ENGINE OFF", true),
        (_, Some(true), _) => ("NO WAY IN", true),
        (_, Some(false), _) => ("BRINGING IN", false),
        (.., Mode::Hover) => ("HOVER", false),
        (.., Mode::Flight) => ("FLIGHT", f.read.free),
        (.., Mode::Space) => (if f.read.fine { "PRECISION" } else { "SPACE" }, false),
        (.., Mode::Orbit) => ("ORBIT", false),
    }
}
/// The mode in the tab, level, and its bar to the tab's end; its engine off, that alone, in amber, beating as it falls; the box the tab takes.
fn tab_words(p: &mut Painter, l: &Laid<'_>, tab: (&Tab, f64), f: &Flight) -> Option<[f64; 4]> {
    let (start, end) = tab_line(p, l, tab)?;
    let (u, (mode, warns)) = (p.unit, says(f));
    if !f.engine.on {
        // (It beats by growing paler, never fainter: read at any moment of it over land that comes up.)
        let beats = if f.engine.falls { 0.5 - 0.5 * (core::f64::consts::TAU * 1.2 * f.engine.since).cos() } else { 0.0 } as f32;
        let colour = [0, 1, 2].map(|k| AMBER[k] + 0.6 * beats * (WHITE[k] - AMBER[k]));
        p.word([start[0] + 14.0 * u, start[1]], mode, &Ink { size: SAID, colour, alpha: 1.0, spacing: 2.6 }, Align::Start);
        return Some([start[0], start[1] - 22.0 * u, end[0], start[1] + 6.0 * u]);
    }
    let from = start[0] + 14.0 * u;
    // (Bringing itself in, that in the mode's place, closer, its bar shorter.)
    let brings = f.read.brings.is_some();
    let colour = if warns { AMBER } else if brings { GOLD } else { LIGHT };
    let ink = Ink { size: SAID, colour, alpha: 1.0, spacing: if brings || f.read.fine { 0.6 } else { 2.6 } };
    let wide = p.word([from, start[1]], mode, &ink, Align::Start);
    if let Some(goes) = f.read.goes {
        bar(p, [from + wide + 12.0 * u, end[0] - 12.0 * u], start[1], (goes, f.read.asks), (f.read.most.as_str(), f.read.less));
    }
    Some([start[0], start[1] - 22.0 * u, end[0], start[1] + 6.0 * u])
}

/// How much of the most it may go here it goes (docs/rust-plan/16-flying-better/05): a bar, gold so far along; under it the throttle's mark, where that
/// throttle takes it, and across it the notch its keys stop at; over its end who holds it back in space, else that most.
fn bar(p: &mut Painter, [x0, x1]: [f64; 2], line: f64, (goes, asks): (f64, Option<[f64; 2]>), (said, less): (&str, f32)) {
    let u = p.unit;
    let (y, at) = (line - 1.5 * u, |k: f64| x0 + k * (x1 - x0));
    p.line([x0, y], [x1, y], &Pen::of(LIGHT, 0.4, 3.0));
    if goes > 0.01 {
        p.line([x0, y], [at(goes), y], &Pen::of(GOLD, 1.0, 3.0).glowing(3.0));
    }
    if let Some([asks, notch]) = asks {
        p.line([at(notch), y - 3.0 * u], [at(notch), y + 3.0 * u], &Pen::of(PALE, 0.9, 1.1));
        let x = at(asks);
        p.triangle([[x, y + 2.5 * u], [x - 3.0 * u, y + 7.0 * u], [x + 3.0 * u, y + 7.0 * u]], GOLD, 1.0);
    }
    let ink = Ink { size: SMALL, colour: CYAN, alpha: 0.9, spacing: 0.0 };
    // (A long name without its first word, where it has no room.)
    let mut said = said;
    while p.wide(said, &ink) > x1 - x0 + 3.0 * u {
        let Some((_, rest)) = said.split_once(' ') else { break };
        said = rest;
    }
    p.less = p.less.max(less);
    p.word([x1, line - 6.5 * u], said, &ink, Align::End);
    p.less = 0.0;
}

/// Where it goes, at infinity: a small gold point between two brackets, not the ringed mark of today's aircraft (the owner, 2026-12-22: "the vector
/// should be much more discreet, and a different shape than the one used by today's aviation"); the nose has none.
fn going(p: &mut Painter, lens: &Lens, f: &Flight) {
    let u = p.unit;
    let Some(g) = f.going.and_then(|w| lens.way(w)) else { return };
    let pen = Pen::of(GOLD, 0.85, 1.3);
    p.ring(g, 1.4, &Pen::of(GOLD, 1.0, 1.6));
    for s in [-1.0, 1.0] {
        let q = |x: f64, y: f64| [g[0] + s * x * u, g[1] + y * u];
        p.path(&[q(5.0, -4.5), q(8.5, 0.0), q(5.0, 4.5)], &pen, false);
    }
}

/// Speed and height in their tab of the sill (the owner, 2026-12-22: "move the speed and altitudes readings at the bottom of the hud, alongside the
/// lines"), level on the tab's line: speed from its start, height past the widest speed said, the figure under it after it where it has room; a target kept, how long to it
/// still, and the speed small after it. The box they take.
fn figures(p: &mut Painter, l: &Laid<'_>, tab: (&Tab, f64), f: &Flight) -> Option<[f64; 4]> {
    let (start, end) = tab_line(p, l, tab)?;
    let u = p.unit;
    let (line, gap) = (start[1], p.wide(" ", &Ink { size: UNIT, colour: PALE, alpha: 1.0, spacing: 0.0 }));
    let (figure, unit) = (Ink { size: FIGURE, colour: GOLD, alpha: 1.0, spacing: 0.0 }, Ink { size: UNIT, colour: PALE, alpha: 1.0, spacing: 0.0 });
    let mut words = Words::default();
    let mut x = start[0] + 13.0 * u;
    let mut say = |p: &mut Painter, said: &str, words: &Words, (large, small): (&Ink, &Ink)| {
        x += p.word([x, line], words.as_str(), large, Align::Start) + gap;
        x += p.word([x, line], said, small, Align::Start);
        x += 8.0 * u;
        x
    };
    let of_speed = if let Some(left) = f.read.left {
        let said = clock(left, &mut words);
        say(p, said, &words, (&figure, &unit));
        Ink { size: SMALL, ..unit }
    } else {
        figure
    };
    let said = speed(f.speed, &mut words);
    let ends = say(p, said, &words, (&of_speed, if f.read.left.is_some() { &of_speed } else { &unit }));
    let mut x = if f.read.left.is_some() { ends + 4.0 * u } else { ends.max(start[0] + HEIGHT * u) };
    p.less = f.read.less;
    if let Some(what) = f.height.0 {
        laid(p, [x + 6.0 * u, line - 5.5 * u], what, &Pen::of(CYAN, 1.0, 1.4), 0.95);
        x += 13.0 * u + gap;
    }
    let said = height(f.height.1, &mut words);
    x += p.word([x, line], words.as_str(), &figure, Align::Start) + gap;
    x += p.word([x, line], said, &unit, Align::Start);
    // (Near where one mode gives way to the other, how far up to it one is, in the figure's place.)
    let space = f.read.climb.filter(|_| end[0] - 12.0 * u - x > 52.0 * u);
    if let Some([up, top]) = space {
        let said = height(top, &mut words);
        let mut told = Words::default();
        let _ = core::fmt::Write::write_fmt(&mut told, format_args!("{} {} {said}", match f.mode {
            Mode::Space => "FLIGHT",
            Mode::Orbit => "HOVER",
            _ => "SPACE",
        }, words.as_str()));
        let (x0, x1) = ((x + 12.0 * u).max(end[0] - 100.0 * u), end[0] - 12.0 * u);
        bar(p, [x0, x1], line, (up / CLIMB, None), (told.as_str(), 0.0));
        let there = x0 + (x1 - x0) / CLIMB;
        p.line([there, line - 4.5 * u], [there, line + 1.5 * u], &Pen::of(WHITE, 1.0, 1.4));
    }
    if let Some((what, v)) = f.under.filter(|_| space.is_none()) {
        let small = Ink { size: SMALL, colour: CYAN, alpha: 0.85, spacing: 0.0 };
        let said = height(v, &mut words);
        // (Closer to the height where a height of thousands of km leaves it no room.)
        let wide = 11.0 * u + p.wide(words.as_str(), &small) + p.wide(said, &small) + 2.0 * gap;
        let room = end[0] - 5.0 * u - wide - x;
        if room >= 5.0 * u || f.read.left.is_none() {
            x += room.clamp(6.0 * u, 12.0 * u);
            laid(p, [x + 5.0 * u, line - 4.5 * u], what, &Pen::of(CYAN, 0.85, 1.2), 0.78);
            x += 11.0 * u + gap;
            x += p.word([x, line], words.as_str(), &small, Align::Start) + gap;
            p.word([x, line], said, &small, Align::Start);
        }
    }
    p.less = 0.0;
    Some([start[0], line - p.cap(FIGURE) - 6.0 * u, end[0], line + 6.0 * u])
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
fn lerp(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_painter::C;

    /// A letter's core on the window (its room for the light round it left out): left, top, right, bottom.
    fn letter(m: &draw::hud::Mark) -> [f64; 4] {
        let [x, y, w, h] = m[0].map(f64::from);
        [x + 3.0, y + 3.0, x + w - 3.0, y + h - 3.0]
    }
    /// Whether a line crosses a box, read at each half pixel of it.
    fn crosses(m: &draw::hud::Mark, [x0, y0, x1, y1]: [f64; 4]) -> bool {
        let [ax, ay, bx, by] = m[0].map(f64::from);
        let n = (2.0 * (bx - ax).hypot(by - ay)).ceil().max(1.0);
        (0..=n as usize).any(|k| {
            let t = k as f64 / n;
            let (x, y) = (ax + t * (bx - ax), ay + t * (by - ay));
            x > x0 && x < x1 && y > y0 && y < y1
        })
    }

    /// From either pilot's seat, at the widest each figure is said: no line of the rail goes through a word of the sill's tabs, though the sill steps
    /// under them; no two words touch, the mode and the throttle at 100 % the least far apart; the last word ends inside its tab. The view widened by its
    /// speed as well, the letters as large as before.
    #[test]
    fn the_tabs_hold_their_words() {
        let glass = forms::jumper::windshield::glass();
        let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), ..Painter::default() };
        let said = [
            (Mode::Hover, 0.0, 0.0, (Some(Sign::Over), 3.6), Some((Sign::High, 576.0))),
            (Mode::Hover, 1.0, 88.8, (Some(Sign::Over), 9_888.0), Some((Sign::High, 9_888.0))),
            (Mode::Flight, 1.0, 888.8, (None, 9_888.0), Some((Sign::Over, 9_888.0))),
            (Mode::Flight, -1.0, 999.9, (None, 88_800.0), Some((Sign::Over, 88_800.0))),
            (Mode::Flight, 1.0, 88_880.0, (None, 98_800.0), Some((Sign::Over, 98_800.0))),
            (Mode::Flight, 1.0, 8_880.0, (None, 28_800.0), Some((Sign::Over, 28_800.0))),
            (Mode::Space, 1.0, 3_870.0, (None, 888_800.0), Some((Sign::Peak, 888_800.0))),
            (Mode::Space, 1.0, 888_000.0, (None, 8.888e7), Some((Sign::Peak, 8.888e7))),
            (Mode::Space, 1.0, 8.8e7, (None, 2.88e8), Some((Sign::Peak, f64::INFINITY))),
            (Mode::Space, 1.0, 88.888 * C, (None, 1_288.0 * C), Some((Sign::Peak, f64::INFINITY))),
            (Mode::Space, 1.0, 888.8 * C, (None, 8_888.0 * C), Some((Sign::Peak, f64::INFINITY))),
            (Mode::Space, 1.0, 8_888.0 * C, (None, 8_888.0 * C), Some((Sign::Peak, f64::INFINITY))),
        ];
        let mut faults = Vec::new();
        for (side, wider) in [(1.0, 1.0), (-1.0, 1.0), (1.0, 1.1), (-1.0, 1.1)] {
            let (lens, rim) = crate::hud::seated_wider(side, wider);
            let rail = Rail::of(&glass, side);
            // (Its engine on, and off: that said in the mode's place, with no bar; a target kept, so long to it, the jumper bringing itself in or knowing no way, and none.)
            for ((mode, throttle, speed, height, under), runs, left) in said.into_iter().flat_map(|s| [(s, true, None), (s, false, None), (s, true, Some(3_599.0)), (s, true, Some(9.0))]) {
                let what = format!("seat {side}, {wider} times as wide, {mode:?}, its engine on: {runs}, {speed} m/s, {height:?}, {left:?} s to go");
                let mut most = Words::default();
                let _ = core::fmt::Write::write_str(&mut most, if mode == Mode::Space { "CMa 248888 12b" } else { "888.8 km/s" });
                let set = f64::abs(throttle);
                let brings = left.filter(|_| mode != Mode::Hover).map(|l| l < 60.0);
                let read = Read { goes: Some(set), asks: (mode != Mode::Hover).then_some([set, 0.75]), most, left, brings, free: false, fine: mode == Mode::Space && speed > 1e6, climb: (mode == Mode::Flight && height.1 > 50_000.0).then_some([0.9, 98_800.0]), less: 0.0 };
                let flight = Flight { mode, throttle, nose: [0.0, 0.0, -1.0], going: None, speed, height, under, engine: Engine { on: runs, ..Engine::RUNS }, read };
                p.begin(1.0 / wider);
                p.own = 1.0;
                let (mut on, mut line, mut fades) = (Vec::new(), Vec::new(), Vec::new());
                let edged = edge(&mut p, &mut Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail: &rail, on: &mut on, line: &mut line, fades: &mut fades }, &flight);
                let letters: Vec<[f64; 4]> = p.marks.iter().filter(|m| m[3][0] == 1.0).map(letter).collect();
                let lines: Vec<_> = p.marks.iter().filter(|m| m[3][0] == 0.0 && m[1][0] > 0.0).collect();
                assert!(letters.len() > 14 && lines.len() > 40, "{what}: {} letters, {} lines", letters.len(), lines.len());
                for (i, a) in letters.iter().enumerate() {
                    if lines.iter().any(|m| crosses(m, *a)) {
                        faults.push(format!("{what}: a line through the letter at {a:?}"));
                    }
                    if let Some(b) = letters[..i].iter().find(|b| a[0] < b[2] - 1.0 && b[0] < a[2] - 1.0) {
                        faults.push(format!("{what}: two letters on each other, {a:?} and {b:?}"));
                    }
                }
                // (The mode's letters are laid first, what is said over its bar after them in the same tab; the figures' tab is past the nose, on the other side of it
                // from the co-pilot's seat.)
                let mode_of = match mode {
                    _ if !runs => "ENGINEOFF".len(),
                    _ if brings.is_some() => brings.map_or(0, |warns| if warns { "NOWAYIN" } else { "BRINGINGIN" }.len()),
                    Mode::Flight => 6,
                    Mode::Space if read.fine => "PRECISION".len(),
                    _ => 5,
                };
                let tab = edged.figures.expect("its figures' box");
                let in_figures = |b: &[f64; 4]| (tab[0] - 30.0..tab[2] + 30.0).contains(&(0.5 * (b[0] + b[2])));
                let ends = letters[..mode_of].iter().fold(0.0f64, |v, b| v.max(b[2]));
                let begins = letters[mode_of..].iter().filter(|b| !in_figures(b)).map(|b| b[0]).fold(f64::INFINITY, f64::min);
                let last = letters.iter().filter(|b| in_figures(b)).fold(0.0f64, |v, b| v.max(b[2]));
                println!("{what}: {:.1} from mode to its bar's word, its last word {:.1} from its tab's end", begins - ends, tab[2] - last);
                if begins - ends < 8.0 || tab[2] - last < 2.0 {
                    faults.push(format!("{what}: {:.1} points from its mode to its bar's word, {:.1} from its last word to its tab's end", begins - ends, tab[2] - last));
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}
