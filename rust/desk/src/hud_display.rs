//! The displays called out of the pillar (rust/docs/systems/the-jumpers-hud-displays.md, phase 6; the second round's `display` and `row`, and its flow,
//! in docs/jumper-plan/14-hud/edge.html). The display key at the controls brings the mode's displays in turn, then puts them away; each comes out in
//! three steps (the rail lit where it leaves, its tab and spine, its rows) and hangs on a spine along the pillar's curve, its words on one left edge.
//! The use key held frees the cursor: a row it is over is lit, its line runs on dashed to its place, and let go there, that place is kept as the
//! target (again, let go). The orbit's comes by itself where the path meets the ground soon, the rail warning in amber first. A display fades some
//! 10 s after it was last looked at or used, and is put away.
use std::time::Instant;

use crate::hud_edge::{Laid, Mode, inward};
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, Ink, LIGHT, PALE, Painter, Pen, WHITE, Words};

/// So long after it was last looked at or used (s) a display fades, over so long, and is put away.
const LOOKED: f64 = 10.0;
const FADE: f64 = 1.0;
/// It comes out in three steps: its tab and spine after so long (s), its rows after so long.
const STEPS: [f64; 2] = [0.25, 0.5];
/// The orbit's comes by itself where the path meets the ground within so long (s), the rail having warned so long first.
pub const SOON: f64 = 180.0;
const WARNED: f64 = 1.5;
/// Where it hangs: its top so high up the glass (m, its reckoning); its spine so far into the glass from the rail, its words so far past the spine
/// where it is farthest in, its rows' arrows so far past where its words begin (points); looked at while its middle is within so much of the window's
/// width of its middle.
const TOP: f64 = 2.9;
const SPINE: f64 = 64.0;
const WORDS: f64 = 34.0;
const ARROWS: f64 = 200.0;
const LOOKED_AT: f64 = 0.15;
/// How much its pane darkens what is behind it, over sky (the owner, 2026-12-22: "more faint, more subtle"); over land, so many times that
/// (`OVER_LAND_`, hud_corners.wgsl).
const PANE: f32 = 0.22;
/// How far inside its edges it fades (points).
const SOFT: f64 = 28.0;
/// The letters' sizes, by their place in `hud::SIZES`: a display's heading, a figure's unit, what is said, small.
const HEAD: usize = 5;
const UNIT: usize = 1;
const SAID: usize = 2;
const SMALL: usize = 3;

/// A display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Land,
    Orbit,
    System,
}
impl Shown {
    pub fn title(self) -> &'static str {
        match self {
            Shown::Land => "THE LAND",
            Shown::Orbit => "ORBIT",
            Shown::System => "SYSTEM",
        }
    }
    /// What the key brings, as its hint says it.
    pub fn called(self) -> &'static str {
        match self {
            Shown::Land => "The land",
            Shown::Orbit => "The orbit",
            Shown::System => "The system",
        }
    }
}
/// The displays a mode calls, in turn.
pub fn calls(mode: Mode) -> &'static [Shown] {
    match mode {
        Mode::Space => &[Shown::Orbit, Shown::System],
        _ => &[Shown::Land, Shown::System],
    }
}

/// Where a row's line runs to: a place (m from the planet's middle, the land's frame), or a body of the sky (its id).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    At([f64; 3]),
    Body(u32),
}
/// A row's kind: the display's first words, big; a line said; a figure with its label; a row that can be picked, its name and how far; bars, the
/// ground ahead against its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Head,
    Said,
    Pair,
    Pick,
    Bars,
}
/// So many bars a row of them.
pub const BARS: usize = 20;
/// A row: its kind, its label (a pair's), its words (a pick's name, over its line), its figure or how far (a pick's, under its line at its end), a
/// pick's fact under its line (none: empty), its colour, where its line runs.
#[derive(Clone, Copy)]
pub struct Row {
    pub kind: Kind,
    pub label: &'static str,
    pub name: Words,
    pub far: Words,
    pub fact: Words,
    /// Bars' heights, each a share of the height of the line over them.
    pub bars: [f32; BARS],
    pub colour: [f32; 3],
    pub to: Option<To>,
}
impl Row {
    pub fn of(kind: Kind, colour: [f32; 3]) -> Row {
        Row { kind, label: "", name: Words::default(), far: Words::default(), fact: Words::default(), bars: [0.0; BARS], colour, to: None }
    }
    /// How far down from the row before, points.
    fn step(&self) -> f64 {
        match self.kind {
            Kind::Head => 26.0,
            Kind::Said => 22.0,
            Kind::Pair => 30.0,
            Kind::Pick => 42.0,
            Kind::Bars => 52.0,
        }
    }
}
/// The target kept: where, and its name.
#[derive(Clone, Copy)]
pub struct Kept {
    pub to: To,
    pub name: Words,
}

/// What it keeps: the display out, when it came out, when it was last looked at or used, whether it came by itself; when the rail began to warn
/// that the orbit's will, whether it may; the row lit and where the cursor is (none: not out); the target kept; this frame's rows; a line's points.
pub struct Displays {
    /// The mode it was last laid in.
    pub mode: Option<Mode>,
    pub out: Option<Shown>,
    since: f64,
    looked: f64,
    warn: bool,
    warned: Option<f64>,
    armed: bool,
    lit: Option<usize>,
    pointer: Option<[f64; 2]>,
    pub kept: Option<Kept>,
    /// The box the display out took last (left, top, right, bottom; px), from the window's side to its rows' far end: no dock under it.
    pub took: Option<[f64; 4]>,
    pub rows: Vec<Row>,
    line: Vec<[f64; 2]>,
    began: Instant,
    /// Time put ahead, for the tests' pictures (s).
    ahead: f64,
}
impl Default for Displays {
    fn default() -> Displays {
        Displays {
            mode: None,
            out: None,
            since: 0.0,
            looked: 0.0,
            warn: false,
            warned: None,
            armed: true,
            lit: None,
            pointer: None,
            kept: None,
            took: None,
            rows: Vec::with_capacity(16),
            line: Vec::with_capacity(64),
            began: Instant::now(),
            ahead: 0.0,
        }
    }
}

impl Displays {
    fn now(&self) -> f64 {
        self.began.elapsed().as_secs_f64() + self.ahead
    }
    /// For the tests' pictures: time put ahead.
    pub fn hurry(&mut self, s: f64) {
        self.ahead += s;
    }
    /// What the key brings next in a mode: a display, or none (they are put away).
    pub fn next(&self, mode: Mode) -> Option<Shown> {
        let list = calls(mode);
        match self.out.and_then(|o| list.iter().position(|s| *s == o)) {
            None => list.first().copied(),
            Some(i) => list.get(i + 1).copied(),
        }
    }
    /// The key, pressed at the controls: the next display out, or them put away. The orbit's then waits till the path no longer meets the ground soon.
    pub fn call(&mut self, mode: Mode) {
        let next = self.next(mode);
        self.put(next, false);
        self.armed = false;
        self.warned = None;
    }
    fn put(&mut self, shown: Option<Shown>, warn: bool) {
        let now = self.now();
        (self.out, self.since, self.looked, self.warn, self.lit) = (shown, now, now, warn, None);
    }
    /// Where the cursor is this frame (window px; none: not out). Let go over a row, its place is kept as the target, or no longer if it was.
    pub fn point(&mut self, at: Option<[f64; 2]>) {
        if at.is_none()
            && self.pointer.is_some()
            && let Some(row) = self.lit.and_then(|i| self.rows.get(i))
            && let Some(to) = row.to
        {
            self.kept = if self.kept.is_some_and(|k| k.to == to) { None } else { Some(Kept { to, name: row.name }) };
        }
        self.pointer = at;
        if at.is_some() {
            self.looked = self.now();
        }
    }
    /// Each frame, in a mode, its path meeting the ground so soon (s; none: not): the orbit's out by itself, the rail warning first; a display the
    /// mode does not call put away.
    pub fn by_itself(&mut self, mode: Mode, meets: Option<f64>) {
        self.mode = Some(mode);
        if self.out.is_some_and(|o| !calls(mode).contains(&o)) {
            self.out = None;
        }
        let soon = mode == Mode::Space && meets.is_some_and(|t| t < SOON);
        if !soon {
            (self.armed, self.warned) = (true, None);
            return;
        }
        if !self.armed || self.out == Some(Shown::Orbit) {
            return;
        }
        let now = self.now();
        let began = *self.warned.get_or_insert(now);
        if now - began >= WARNED {
            self.put(Some(Shown::Orbit), true);
            (self.armed, self.warned) = (false, None);
        }
    }

    /// The display out this frame on the edge laid (`l`, the glass on the window on `sign`'s side of the rail), its rows as they are; where a row's
    /// place is on the window, seen through the glass (none: not).
    /// The box speed and height take (`clear`) is kept clear.
    pub fn lay(&mut self, p: &mut Painter, (l, sign, clear): (&Laid<'_>, f64, Option<[f64; 4]>), place_on: &dyn Fn(To) -> Option<[f64; 2]>) {
        let (u, now) = (p.unit, self.now());
        let r = l.rail;
        self.took = None;
        let s0 = r.at_up(TOP);
        let Some(k0) = (0..r.corner).min_by(|a, b| (r.along[*a] - s0).abs().total_cmp(&(r.along[*b] - s0).abs())) else { return };
        let (Some(c0), Some(n0)) = (l.on[k0], inward(l.on, k0, sign)) else { return };
        // (The rail lit where it leaves, amber where it warns.)
        let warning = self.warned.is_some() && self.out != Some(Shown::Orbit);
        let Some(shown) = self.out else {
            if warning {
                let flash = 0.6 + 0.4 * (now * 6.0).sin().abs();
                self.lit_rail(p, l, (sign, s0), &Pen::of(AMBER, flash as f32, 4.2).glowing(4.0));
            }
            return;
        };
        // (Used while the cursor is out.)
        if self.pointer.is_some() {
            self.looked = now;
        }
        let seen = 1.0 - ((now - self.looked - LOOKED) / FADE).clamp(0.0, 1.0);
        if seen <= 0.0 {
            self.out = None;
            return;
        }
        let a = seen as f32;
        let t = now - self.since;
        let rail_pen = Pen::of(if self.warn { AMBER } else { LIGHT }, a, if t < STEPS[0] { 4.2 } else { 3.2 }).glowing(4.0);
        self.lit_rail(p, l, (sign, s0), &rail_pen);
        if t < STEPS[0] {
            return;
        }
        let dir = if n0[0] >= 0.0 { 1.0 } else { -1.0 };
        let spine0 = [c0[0] + n0[0] * SPINE * u, c0[1] + n0[1] * SPINE * u];
        let y0 = spine0[1];
        let y1 = y0 + 40.0 * u + self.rows.iter().map(Row::step).sum::<f64>() * u - self.rows.first().map_or(0.0, Row::step) * u + 8.0 * u;
        tab(p, (c0, y0, dir), shown, self.next_title(shown), a);
        // (The spine: the rail's pillar, so far into the glass, from the tab to its last row.)
        self.line.clear();
        for k in 0..r.corner {
            if let (Some(c), Some(n)) = (l.on[k], inward(l.on, k, sign)) {
                let s = [c[0] + n[0] * SPINE * u, c[1] + n[1] * SPINE * u];
                if s[1] >= y0 && s[1] <= y1 {
                    self.line.push(s);
                }
            }
        }
        self.line.sort_unstable_by(|a, b| a[1].total_cmp(&b[1]));
        let inmost = self.line.iter().map(|s| s[0] * dir).fold(spine0[0] * dir, f64::max) * dir;
        let far = inmost + dir * (WORDS + ARROWS + 10.0) * u;
        self.took = Some([if dir > 0.0 { 0.0 } else { far }, y0 - 20.0 * u, if dir > 0.0 { far } else { l.lens.size[0] }, y1 + 20.0 * u]);
        let spine_a = if t < STEPS[1] { 0.7 } else { 1.0 } * a;
        p.path(&self.line, &Pen::of(BLUE, spine_a, 1.8).glowing(3.0), false);
        if t < STEPS[1] {
            return;
        }
        let spine_x = |y: f64| spine_at(&self.line, y, spine0[0]);
        let tx = inmost + dir * WORDS * u;
        let mut xr = inmost + dir * (WORDS + ARROWS) * u;
        // (Short of the figures, where they are beside it.)
        if let Some(f) = clear.filter(|f| f[1] < y1 && f[3] > y0) {
            let edge = if dir > 0.0 { f[0] - 16.0 * u } else { f[2] + 16.0 * u };
            if (edge - tx) * dir > 100.0 * u && (xr - edge) * dir > 0.0 {
                xr = edge;
            }
        }
        let mut y = y0 + 40.0 * u - self.rows.first().map_or(0.0, Row::step) * u;
        let mut lit = None;
        let from = p.marks.len();
        for (i, row) in self.rows.iter().enumerate() {
            y += row.step() * u;
            let sx = spine_x(y);
            let over = self.pointer.is_some_and(|w| row.kind == Kind::Pick && (w[1] - y).abs() < 14.0 * u && (w[0] - sx) * dir > 0.0 && (xr - w[0]) * dir > -8.0 * u);
            if over {
                lit = Some(i);
            }
            let kept = self.kept.is_some_and(|k| row.to == Some(k.to));
            // (Its words start so far from the spine, following it down (the owner, 2026-12-22: "have it follow the curves, and the text too").)
            let tx = sx + dir * WORDS * u;
            laid_row(p, row, (sx, tx, xr, y, dir), (over || kept, a));
            if (over || kept)
                && let Some(w) = row.to.and_then(place_on)
            {
                dashed(p, [xr + dir * 6.0 * u, y], w, &Pen::of(if kept { GOLD } else { CYAN }, 0.6 * a, 1.3));
            }
        }
        // (Its window: a faint pane under its rows, its soft edges past their words: the last row's second line is under its line.)
        pane(p, from, &self.line, (y0 + 2.0 * u, y + 40.0 * u, xr, dir), (spine0[0], a));
        self.lit = lit;
        // (Looked at: its middle near the view's.)
        let middle = [0.5 * (spine0[0] + xr), 0.5 * (y0 + y1)];
        let size = l.lens.size;
        if (middle[0] - 0.5 * size[0]).hypot(middle[1] - 0.5 * size[1]) < LOOKED_AT * size[0] {
            self.looked = now;
        }
    }
    /// What the tab names faintly: what the key brings after this one.
    fn next_title(&self, shown: Shown) -> Option<&'static str> {
        let list: &[Shown] = if shown == Shown::Orbit { calls(Mode::Space) } else { calls(Mode::Flight) };
        list.iter().position(|s| *s == shown).and_then(|i| list.get(i + 1)).map(|s| s.title())
    }
    /// The rail lit where the display leaves it, along so far either side.
    fn lit_rail(&mut self, p: &mut Painter, l: &Laid<'_>, (sign, s0): (f64, f64), pen: &Pen) {
        let u = p.unit;
        self.line.clear();
        for k in 0..l.rail.points.len() {
            if (l.rail.along[k] - s0).abs() < 0.07
                && let (Some(c), Some(n)) = (l.on[k], inward(l.on, k, sign))
            {
                self.line.push([c[0] + n[0] * 5.0 * u, c[1] + n[1] * 5.0 * u]);
            }
        }
        p.path(&self.line, pen, false);
    }
}

/// Its tab, raised off the rail at its top (`c0`, the rail's point there; `y0`, the spine's top; `dir`, the way into the glass across): its name,
/// underlined in gold, what the key brings next faintly after it, a line fading on across the glass.
fn tab(p: &mut Painter, (c0, y0, dir): ([f64; 2], f64, f64), shown: Shown, next: Option<&str>, a: f32) {
    let u = p.unit;
    let ink = Ink { size: SAID, colour: WHITE, alpha: a, spacing: 2.0 };
    let r0 = c0[0] + dir * 6.0 * u;
    let wide = p.wide(shown.title(), &ink) + 22.0 * u;
    let x1 = r0 + dir * (10.0 * u + wide);
    let pen = Pen::of(BLUE, a, 2.4).glowing(3.0);
    p.path(&[[r0, y0], [r0 + dir * 10.0 * u, y0 - 11.0 * u], [x1, y0 - 11.0 * u], [x1 + dir * 10.0 * u, y0]], &pen, false);
    p.path_faded(&[[x1 + dir * 10.0 * u, y0], [r0 + dir * (SPINE + WORDS + ARROWS) * u, y0]], &Pen::of(BLUE, a, 1.6), false, &|i| if i == 0 { 1.0 } else { 0.0 });
    p.line([r0 + dir * 14.0 * u, y0 + 4.0 * u], [x1 + dir * 2.0 * u, y0 + 4.0 * u], &Pen::of(GOLD, 0.6 * a, 1.2));
    let align = if dir > 0.0 { Align::Start } else { Align::End };
    p.word([r0 + dir * 18.0 * u, y0 - 2.0 * u], shown.title(), &ink, align);
    if let Some(next) = next {
        let x = x1 + dir * 22.0 * u;
        p.triangle([[x, y0 - 8.0 * u], [x, y0 - 2.0 * u], [x + dir * 5.0 * u, y0 - 5.0 * u]], LIGHT, 0.85 * a);
        p.word([x + dir * 10.0 * u, y0 - 2.0 * u], next, &Ink { size: SMALL, colour: LIGHT, alpha: 0.85 * a, spacing: 1.6 }, align);
    }
}

/// A row on its line (`y`), from the spine (`sx`), its words from `tx`, its arrow at `xr`; lit (the cursor over it, or the target kept), so faded.
fn laid_row(p: &mut Painter, row: &Row, (sx, tx, xr, y, dir): (f64, f64, f64, f64, f64), (lit, a): (bool, f32)) {
    let u = p.unit;
    let (start, end) = if dir > 0.0 { (Align::Start, Align::End) } else { (Align::End, Align::Start) };
    let ink = |size: usize, colour: [f32; 3]| Ink { size, colour, alpha: a, spacing: 0.0 };
    match row.kind {
        Kind::Head => {
            p.word([tx, y], row.name.as_str(), &ink(HEAD, row.colour), start);
        }
        Kind::Said => {
            p.word([tx, y], row.name.as_str(), &ink(SAID, row.colour), start);
        }
        Kind::Pair => {
            p.word([tx, y], row.label, &ink(SMALL, PALE), start);
            let x = tx + dir * 30.0 * u;
            let w = p.word([x, y], row.name.as_str(), &ink(HEAD, row.colour), start);
            p.word([x + dir * (w + 4.0 * u), y], row.far.as_str(), &ink(SMALL, row.colour), start);
        }
        Kind::Bars => {
            // (The line over them its height, gold, dashed; under the ground's share of it, a bar each, amber where higher.)
            let (top, high) = (y - 30.0 * u, 30.0 * u);
            let wide = (xr - tx) * dir;
            dashed(p, [tx, top], [xr, top], &Pen::of(GOLD, a, 1.3));
            p.triangle([[tx - dir * 9.0 * u, top - 4.0 * u], [tx - dir * 2.0 * u, top], [tx - dir * 9.0 * u, top + 4.0 * u]], GOLD, a);
            let each = wide / BARS as f64;
            for (k, b) in row.bars.iter().enumerate() {
                let (x0, x1) = (tx + dir * (k as f64 * each + 0.8 * u), tx + dir * ((k + 1) as f64 * each - 0.8 * u));
                let h = (f64::from(*b) * high).max(1.5 * u);
                let colour = if *b > 1.0 { AMBER } else { row.colour };
                p.triangle([[x0, y], [x1, y], [x1, y - h]], colour, 0.8 * a);
                p.triangle([[x0, y], [x1, y - h], [x0, y - h]], colour, 0.8 * a);
            }
            p.word([tx, y + 14.0 * u], row.far.as_str(), &ink(SMALL, PALE), start);
        }
        Kind::Pick => {
            let c = row.colour;
            p.ring([sx, y], 4.5, &Pen::of(c, a, 1.5).glowing(if lit { 3.0 } else { 0.0 }));
            if lit {
                p.ring([sx, y], 2.0, &Pen::of(c, a, 2.0));
            }
            let line_a = if lit { 0.9 } else { 0.55 };
            p.line([sx + dir * 8.0 * u, y], [xr - dir * 6.0 * u, y], &Pen::of(c, line_a * a, if lit { 1.5 } else { 1.1 }));
            p.triangle([[xr, y], [xr - dir * 8.0 * u, y - 4.0 * u], [xr - dir * 8.0 * u, y + 4.0 * u]], c, if lit { a } else { 0.6 * a });
            p.word([tx, y - 6.0 * u], row.name.as_str(), &ink(UNIT, WHITE), start);
            if !row.fact.as_str().is_empty() {
                p.word([tx, y + 14.0 * u], row.fact.as_str(), &ink(SMALL, PALE), start);
            }
            p.word([xr - dir * 2.0 * u, y + 14.0 * u], row.far.as_str(), &ink(SAID, c), end);
        }
    }
}

/// A dashed line, 5 points on, 6 off.
fn dashed(p: &mut Painter, from: [f64; 2], to: [f64; 2], pen: &Pen) {
    let u = p.unit;
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let long = dx.hypot(dy);
    if long < 1.0 {
        return;
    }
    let (ux, uy) = (dx / long, dy / long);
    let mut s = 0.0;
    while s < long {
        let e = (s + 5.0 * u).min(long);
        p.line([from[0] + ux * s, from[1] + uy * s], [from[0] + ux * e, from[1] + uy * e], pen);
        s += 11.0 * u;
    }
}

/// Where the spine is at a height (px), between its points (sorted down); `or` where it has none.
fn spine_at(line: &[[f64; 2]], y: f64, or: f64) -> f64 {
    let k = line.partition_point(|s| s[1] < y);
    match (k.checked_sub(1).map(|j| line[j]), line.get(k).copied()) {
        (Some(a), Some(b)) if b[1] > a[1] => a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]),
        (Some(a), _) | (None, Some(a)) => a[0],
        (None, None) => or,
    }
}

/// A display's pane, under the marks laid since `from`: from `top` to `bottom` (px), its near side following the spine, so wide everywhere that it
/// reaches past the rows' far end `xr` on the side `dir`, its edges soft; in pieces so high. So faded as the display is.
fn pane(p: &mut Painter, from: usize, line: &[[f64; 2]], (top, bottom, xr, dir): (f64, f64, f64, f64), (or, a): (f64, f32)) {
    let u = p.unit;
    let near = |y: f64| spine_at(line, y, or) + dir * 8.0 * u;
    let wide = (xr - near(top)) * dir + 30.0 * u;
    let pieces = ((bottom - top) / (16.0 * u)).ceil().max(1.0) as usize;
    let down = |k: usize| top + (bottom - top) * k as f64 / pieces as f64;
    // (The whole pane's sides, the same for each piece: what is behind it all says how dark it is.)
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    for k in 0..=pieces {
        let x = near(down(k));
        (left, right) = (left.min(x.min(x + dir * wide)), right.max(x.max(x + dir * wide)));
    }
    for k in 0..pieces {
        let (a_y, b_y) = (down(k), down(k + 1));
        let (a_x, b_x) = (near(a_y), near(b_y));
        p.pane_piece(from, [[a_x, a_y], [a_x + dir * wide, a_y], [b_x, b_y]], SOFT, PANE * a, (a_y - top, bottom - a_y, Some([left, right])));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key brings the mode's displays in turn, then puts them away; a display the mode does not call is put away.
    #[test]
    fn the_key_brings_each_display_in_turn() {
        let mut d = Displays::default();
        let mut seen = Vec::new();
        for _ in 0..3 {
            d.call(Mode::Flight);
            seen.push(d.out);
        }
        assert_eq!(seen, [Some(Shown::Land), Some(Shown::System), None]);
        d.call(Mode::Flight);
        d.by_itself(Mode::Space, None);
        assert_eq!(d.out, None, "the land's display is not space's");
        assert_eq!(d.next(Mode::Space), Some(Shown::Orbit));
    }

    /// Where its path meets the ground soon, the orbit's comes out by itself once the rail has warned; put away by the key, it waits till the path no
    /// longer meets the ground soon.
    #[test]
    fn the_orbit_s_comes_by_itself_when_the_ground_is_near() {
        let mut d = Displays::default();
        d.by_itself(Mode::Space, Some(400.0));
        assert!(d.out.is_none() && d.warned.is_none(), "not soon");
        d.by_itself(Mode::Space, Some(100.0));
        assert!(d.out.is_none() && d.warned.is_some(), "the rail warns first");
        d.hurry(WARNED);
        d.by_itself(Mode::Space, Some(98.0));
        assert_eq!(d.out, Some(Shown::Orbit));
        d.call(Mode::Space);
        d.call(Mode::Space);
        assert_eq!(d.out, None, "put away");
        d.hurry(WARNED * 2.0);
        d.by_itself(Mode::Space, Some(90.0));
        assert!(d.out.is_none() && d.warned.is_none(), "not again while it still falls");
        d.by_itself(Mode::Space, None);
        d.by_itself(Mode::Space, Some(150.0));
        assert!(d.warned.is_some(), "again once the path changed");
    }

    /// Let go over a row, its place is kept as the target; let go over it again, no longer.
    #[test]
    fn a_row_let_go_over_is_kept_as_the_target() {
        let mut d = Displays::default();
        let mut row = Row::of(Kind::Pick, CYAN);
        row.to = Some(To::Body(4));
        d.rows.push(row);
        d.point(Some([10.0, 10.0]));
        d.lit = Some(0);
        d.point(None);
        assert!(d.kept.is_some_and(|k| k.to == To::Body(4)));
        d.point(Some([10.0, 10.0]));
        d.lit = Some(0);
        d.point(None);
        assert!(d.kept.is_none());
    }

    /// Not looked at nor used for 10 s, it fades and is put away.
    #[test]
    fn a_display_not_looked_at_is_put_away() {
        let mut d = Displays::default();
        d.call(Mode::Hover);
        let now = d.now();
        let seen = |d: &Displays| 1.0 - ((d.now() - d.looked - LOOKED) / FADE).clamp(0.0, 1.0);
        assert!((seen(&d) - 1.0).abs() < 1e-9 && d.looked <= now);
        d.hurry(LOOKED + FADE * 0.5);
        assert!(seen(&d) > 0.0 && seen(&d) < 1.0, "fading");
        d.hurry(FADE);
        assert!(seen(&d) <= 0.0, "gone");
    }
}
