//! The HUD's painter (rust/docs/systems/the-jumpers-hud.md): its marks laid each frame into a list kept from frame to frame (`draw::hud::Mark`), lines
//! joined at their corners and words off the letters' picture laid by hand, figures written a digit at a time: none of it asks for memory once its list
//! has its room.
use core::fmt::Write;

use draw::hud::{MOST, Mark};
use ui::letters::Letters;

/// Its colours, saturated so that each holds against a bright sky as it glows at night (the owner, 2026-12-22, of a mockup beside the second round's
/// paler ones: "Use saturated"): the jumper's own and its destinations, words that are not names, the land and what displays show, the frame, the
/// frame's second line, danger (red-orange, apart from the gold).
pub const GOLD: [f32; 3] = rgb(0xff, 0xbe, 0x2e);
pub const PALE: [f32; 3] = rgb(0x9f, 0xe0, 0xff);
pub const CYAN: [f32; 3] = rgb(0x16, 0xd8, 0xff);
pub const BLUE: [f32; 3] = rgb(0x2a, 0x7d, 0xff);
pub const LIGHT: [f32; 3] = rgb(0x7c, 0xc4, 0xff);
pub const AMBER: [f32; 3] = rgb(0xff, 0x5a, 0x36);
/// Names, white.
pub const WHITE: [f32; 3] = rgb(0xff, 0xff, 0xff);
const fn rgb(r: u8, g: u8, b: u8) -> [f32; 3] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}
/// How strong the light round every mark is, its own colour (the owner, 2026-12-22: no dark edge, the colours luminescent, as Elite Dangerous's).
const HALO: f32 = 1.0;
/// A place that may be set down on, or is reached.
pub const GREEN: [f32; 3] = rgb(0x4d, 0xf0, 0xa0);
/// A display's pane: a deep blue near black, darkening what is behind it.
const PANE: [f32; 3] = rgb(0x03, 0x0a, 0x16);

/// How a line is drawn, in the second round's points: its colour and how much of it there is, its width, its dark edge's, its glow's.
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    pub colour: [f32; 3],
    pub alpha: f32,
    pub width: f64,
    pub edge: f64,
    pub glow: f64,
}
impl Pen {
    pub const fn of(colour: [f32; 3], alpha: f32, width: f64) -> Pen {
        Pen { colour, alpha, width, edge: 1.5, glow: 0.0 }
    }
    pub const fn glowing(self, glow: f64) -> Pen {
        Pen { glow, ..self }
    }
    pub const fn faded(self, by: f32) -> Pen {
        Pen { alpha: self.alpha * by, ..self }
    }
}
/// Where a word stands from the place it is laid at: begun there, about it, ended there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Middle,
    End,
}
impl Align {
    /// How much of the word is before the place it is laid at.
    fn share(self) -> f64 {
        match self {
            Align::Start => 0.0,
            Align::Middle => 0.5,
            Align::End => 1.0,
        }
    }
    /// The same seen the other way round: from the co-pilot's seat.
    pub fn turned(self) -> Align {
        match self {
            Align::Start => Align::End,
            Align::Middle => Align::Middle,
            Align::End => Align::Start,
        }
    }
}
/// A word's look: its size (its place among the letters' sizes), colour, how much of it there is, room between its letters (points).
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub size: usize,
    pub colour: [f32; 3],
    pub alpha: f32,
    pub spacing: f64,
}

/// The marks of this frame, and what they are laid with: the letters (none: no word is laid), how many of the window's pixels a point of the second
/// round's pictures is.
#[derive(Default)]
pub struct Painter {
    pub marks: Vec<Mark>,
    pub letters: Option<Letters>,
    pub unit: f64,
    /// How much less of what is laid now there is, 0 to 1: it is on its way in or out.
    pub less: f32,
    /// The same at the width of the view the player set (0: not told, the same): what is made once and kept, letters and small pictures, is made for it.
    pub own: f64,
}
impl Painter {
    /// How many times as wide as the player set it the view is now: its speed widens it, and its letters stay as large.
    pub fn wider(&self) -> f64 {
        if self.own > 0.0 { self.own / self.unit.max(1e-9) } else { 1.0 }
    }
    /// A frame begun: its marks emptied, their room kept.
    pub fn begin(&mut self, unit: f64) {
        if self.marks.capacity() < MOST {
            self.marks.reserve(MOST);
        }
        self.marks.clear();
        (self.unit, self.less) = (unit, 0.0);
    }
    fn push(&mut self, mut m: Mark) {
        if self.less > 0.0 {
            m[2] = m[2].map(|c| c * (1.0 - self.less));
        }
        if self.marks.len() < MOST {
            self.marks.push(m);
        }
    }
    fn colour(c: [f32; 3], alpha: f32) -> [f32; 4] {
        let a = alpha.clamp(0.0, 1.0);
        [c[0] * a, c[1] * a, c[2] * a, a]
    }
    /// A line from `a` to `b` (px), its ends soft.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], pen: &Pen) {
        let n = normal(a, b);
        self.segment((a, n), (b, n), pen, true);
    }
    /// A segment of a line between two corners, each with the way its edge is turned there (a unit, square to the line where it ends).
    fn segment(&mut self, (a, na): ([f64; 2], f64), (b, nb): ([f64; 2], f64), pen: &Pen, soft: bool) {
        let u = self.unit;
        let half = 0.5 * pen.width * u;
        let m = [
            [a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32],
            [half as f32, (pen.edge * u) as f32, (pen.glow * u) as f32, if soft { 1.0 } else { 0.0 }],
            Self::colour(pen.colour, pen.alpha),
            [0.0, HALO, na as f32, nb as f32],
        ];
        self.push(m);
    }
    /// A line through these points (px), joined at its corners; `closed`, back to its first.
    pub fn path(&mut self, points: &[[f64; 2]], pen: &Pen, closed: bool) {
        self.path_faded(points, pen, closed, &|_| 1.0);
    }
    /// The same, each piece of it (from each point to the next) as much of it as `fade` says.
    pub fn path_faded(&mut self, points: &[[f64; 2]], pen: &Pen, closed: bool, fade: &dyn Fn(usize) -> f32) {
        self.path_by(points, closed, &|i| pen.faded(fade(i)));
    }
    /// The same, each piece of it drawn with the pen `pen_of` gives it.
    pub fn path_by(&mut self, points: &[[f64; 2]], closed: bool, pen_of: &dyn Fn(usize) -> Pen) {
        let n = points.len();
        if n < 2 {
            return;
        }
        let way = |i: usize| normal(points[i], points[(i + 1) % n]);
        let corner = |i: usize| -> f64 {
            match (i, closed) {
                (0, false) => way(0),
                (i, false) if i == n - 1 => way(n - 2),
                (i, _) => joined(way((i + n - 1) % n), way(i % n)),
            }
        };
        let last = if closed { n } else { n - 1 };
        for i in 0..last {
            let j = (i + 1) % n;
            self.segment((points[i], corner(i)), (points[j], corner(j)), &pen_of(i), false);
        }
    }
    /// A triangle filled (its corners, px), of a colour and so much of it.
    pub fn triangle(&mut self, [a, b, c]: [[f64; 2]; 3], colour: [f32; 3], alpha: f32) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), 0.0, 0.0], Self::colour(colour, alpha), [2.0, 0.0, 0.0, 0.0]]);
    }
    /// A plate's triangle (its corners, px): its colour, how bright at each corner, how much of what is behind it hides.
    pub fn plate(&mut self, [a, b, c]: [[f64; 2]; 3], colour: [f32; 3], lit: [f64; 3], cover: f64) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), 0.0, 0.0], Self::colour(colour, f(cover)), [13.0, f(lit[0]), f(lit[1]), f(lit[2])]]);
    }
    /// What was laid since the mark `from`, each colour as `map` has it; its displays' solids as warm as they were cool (`hud.wgsl`, `warmed_`); the ground's hologram, a ship's map and its lamps as they are told.
    pub fn toned(&mut self, from: usize, map: &dyn Fn([f32; 3]) -> [f32; 3]) {
        for m in self.marks.iter_mut().skip(from) {
            match m[3][0] as u32 {
                0..=2 | 7..=9 | 12 | 14 if m[2][3] > 0.0 => {
                    let [r, g, b, a] = m[2];
                    let c = map([r / a, g / a, b / a]);
                    m[2] = [c[0] * a, c[1] * a, c[2] * a, a];
                }
                6 => m[3][1] = 1.0,
                _ => {}
            }
        }
    }
    /// The hologram's picture laid on the window (`draw::holo`): its top left, its top right and its bottom left (px), its near corner in that
    /// picture and its far one (0 to 1 across and down), so much of it.
    pub fn picture(&mut self, [a, b, c]: [[f64; 2]; 3], (near, far): ([f32; 2], [f32; 2]), alpha: f32) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), far[0], far[1]], [alpha; 4], [3.0, 0.0, near[0], near[1]]]);
    }
    /// A ring about a place, so wide (points).
    pub fn ring(&mut self, at: [f64; 2], r: f64, pen: &Pen) {
        let r = r * self.unit;
        let mut points = [[0.0; 2]; 24];
        for (k, p) in points.iter_mut().enumerate() {
            let a = core::f64::consts::TAU * k as f64 / 24.0;
            *p = [at[0] + r * a.cos(), at[1] + r * a.sin()];
        }
        self.path(&points, pen, true);
    }
    /// A corner of the displays' solids' picture laid on the window (`draw::solids`): its top left, its top right and its bottom left (px), its near
    /// corner in that picture and its far one (0 to 1 across and down), so much of it.
    pub fn solid(&mut self, [a, b, c]: [[f64; 2]; 3], (near, far): ([f32; 2], [f32; 2]), alpha: f32) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), far[0], far[1]], [alpha.clamp(0.0, 1.0); 4], [6.0, 0.0, near[0], near[1]]]);
    }
    /// A piece of the picture of a ship's inside seen from above (`draw::cutaway`): its top left, its top right and those under them (px); which of its pieces it is, across and down, of
    /// how many; so much of it.
    pub fn cutaway(&mut self, [a, b, c, d]: [[f64; 2]; 4], [i, j]: [usize; 2], [across, down]: [usize; 2], alpha: f32) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), f(d[0]), f(d[1])], [alpha.clamp(0.0, 1.0); 4], [15.0, (i + 16 * j) as f32, 1.0 / across as f32, 1.0 / down as f32]]);
    }
    /// A piece filled that fades across: its first corner, the one across from it, those under them (px), of a colour, so strong at its first side and at
    /// the other.
    pub fn fade(&mut self, [a, b, c, d]: [[f64; 2]; 4], colour: [f32; 3], [from, to]: [f32; 2]) {
        let f = |v: f64| v as f32;
        self.push([[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), f(d[0]), f(d[1])], Self::colour(colour, 1.0), [7.0, from.clamp(0.0, 1.0), to.clamp(0.0, 1.0), 0.0]]);
    }
    /// A ring of one piece about a place (px), so wide (points), so filled (0 to 1), from one angle to another (round from the right, down first; radians).
    pub fn round(&mut self, at: [f64; 2], r: f64, pen: &Pen, fill: f32, [from, to]: [f64; 2]) {
        let (f, u) = (|v: f64| v as f32, self.unit);
        let how = [f(pen.edge * u), f(pen.glow * u), f(from), f(to)];
        self.push([[f(at[0]), f(at[1]), f(r * u), f(0.5 * pen.width * u)], how, Self::colour(pen.colour, pen.alpha), [8.0, HALO, fill, 0.0]]);
    }
    /// A box with rounded corners about a place (px): the way from its middle to the middle of one side of it (px), half its other way and its corners' radius (points); so filled (0 to 1).
    pub fn boxed(&mut self, at: [f64; 2], to: [f64; 2], [half, r]: [f64; 2], pen: &Pen, fill: f32) {
        let (f, u) = (|v: f64| v as f32, self.unit);
        self.push([[f(at[0]), f(at[1]), f(to[0]), f(to[1])], [f(half * u), f(r * u), f(0.5 * pen.width * u), f(pen.glow * u)], Self::colour(pen.colour, pen.alpha), [16.0, HALO, fill, 0.0]]);
    }
    /// A diamond about a place, so far to each corner (points), filled.
    pub fn diamond(&mut self, at: [f64; 2], r: f64, pen: &Pen) {
        let s = r * self.unit * core::f64::consts::FRAC_1_SQRT_2;
        let width = 2.0 * s / self.unit;
        self.line([at[0] - s * 0.5, at[1] - s * 0.5], [at[0] + s * 0.5, at[1] + s * 0.5], &Pen { width, ..*pen });
    }
    /// A word laid so large (points) though no letters are made at that size: those of the next size up drawn smaller, between their pixels; how wide it
    /// is, px. For what grows: at the size it grows to, `word`'s own letters.
    pub fn grown(&mut self, at: [f64; 2], word: &str, points: f64, ink: &Ink, align: Align) -> f64 {
        let sizes = &crate::hud::SIZES;
        let Some((k, made)) = sizes.iter().enumerate().filter(|s| *s.1 >= points - 0.01).min_by(|a, b| a.1.total_cmp(b.1)) else { return 0.0 };
        if *made - points < 0.01 {
            return self.word(at, word, &Ink { size: k, ..*ink }, align);
        }
        let Some(l) = self.letters.as_ref() else { return 0.0 };
        let (by, spacing) = (points / made, ink.spacing * self.unit);
        let wide = by * f64::from(l.wide(k, word)) + spacing * word.chars().count().saturating_sub(1) as f64;
        let mut x = at[0] - align.share() * wide;
        let colour = Self::colour(ink.colour, ink.alpha);
        let mut laid = [[[0f32; 4]; 4]; 48];
        let mut n = 0;
        for c in word.chars() {
            let advance = by * f64::from(l.advance(k, c));
            if let Some(g) = l.of(k, c).filter(|g| g.size[0] > 2 * 3 && n < laid.len()) {
                let inside = 0.5 * (advance - by * f64::from(g.advance));
                let corner = [x + inside + by * f64::from(g.from[0]), at[1] + by * f64::from(g.from[1])];
                let size = g.size.map(|s| (by * f64::from(s)) as f32);
                laid[n] = [
                    [corner[0] as f32, corner[1] as f32, size[0], size[1]],
                    [f32::from(g.at[0]), f32::from(g.at[1]), f32::from(g.size[0]), f32::from(g.size[1])],
                    colour,
                    [9.0, HALO, 0.0, 0.0],
                ];
                n += 1;
            }
            x += advance + spacing;
        }
        for m in &laid[..n] {
            self.push(*m);
        }
        wide
    }
    /// A word laid with its line at `at` (px); how wide it is, px.
    pub fn word(&mut self, at: [f64; 2], word: &str, ink: &Ink, align: Align) -> f64 {
        let Some(l) = self.letters.as_ref() else { return 0.0 };
        let spacing = ink.spacing * self.unit;
        let count = word.chars().count();
        let wide = f64::from(l.wide(ink.size, word)) + spacing * count.saturating_sub(1) as f64;
        let mut x = at[0] - align.share() * wide;
        let colour = Self::colour(ink.colour, ink.alpha);
        let mut laid = [[[0f32; 4]; 4]; 48];
        let mut n = 0;
        for c in word.chars() {
            let advance = f64::from(l.advance(ink.size, c));
            if let Some(g) = l.of(ink.size, c).filter(|g| g.size[0] > 2 * 3 && n < laid.len()) {
                // (A figure in the middle of the room all figures have.)
                let inside = 0.5 * (advance - f64::from(g.advance));
                let corner = [(x + inside + f64::from(g.from[0])).round(), (at[1] + f64::from(g.from[1])).round()];
                laid[n] = [
                    [corner[0] as f32, corner[1] as f32, f32::from(g.size[0]), f32::from(g.size[1])],
                    [f32::from(g.at[0]), f32::from(g.at[1]), 0.0, 0.0],
                    colour,
                    [1.0, HALO, 0.0, 0.0],
                ];
                n += 1;
            }
            x += advance + spacing;
        }
        for m in &laid[..n] {
            self.push(*m);
        }
        wide
    }
    /// A word laid on a sheet that stands aslant, so large (its points): `on`, where so far along it and down from its place is on the window (px). How wide it is, points.
    pub fn stood(&mut self, word: &str, points: f64, ink: &Ink, align: Align, on: &dyn Fn(f64, f64) -> Option<[f64; 2]>) -> f64 {
        let Some(l) = self.letters.as_ref() else { return 0.0 };
        let (k, by) = self.nearest(points);
        let wide = by * f64::from(l.wide(k, word)) + ink.spacing * word.chars().count().saturating_sub(1) as f64;
        let mut x = -align.share() * wide;
        let colour = Self::colour(ink.colour, ink.alpha);
        let mut laid = [[[0f32; 4]; 4]; 48];
        let mut n = 0;
        for c in word.chars() {
            let advance = by * f64::from(l.advance(k, c));
            if let Some(g) = l.of(k, c).filter(|g| g.size[0] > 2 * 3 && n < laid.len()) {
                let (a, d) = (x + 0.5 * (advance - by * f64::from(g.advance)) + by * f64::from(g.from[0]), by * f64::from(g.from[1]));
                let [w, h] = g.size.map(f64::from);
                if let [Some(p), Some(q), Some(r)] = [on(a, d), on(a + by * w, d), on(a, d + by * h)] {
                    let f = |v: f64| v as f32;
                    laid[n] = [[f(p[0]), f(p[1]), f(q[0]), f(q[1])], [f(r[0]), f(r[1]), f32::from(g.at[0]), f32::from(g.at[1])], colour, [14.0, HALO, f(w), f(h)]];
                    n += 1;
                }
            }
            x += advance + ink.spacing;
        }
        for m in &laid[..n] {
            self.push(*m);
        }
        wide
    }
    /// Which of the letters' sizes a word so large (points) is drawn from, and how many of its points a pixel of them is.
    fn nearest(&self, points: f64) -> (usize, f64) {
        let sizes = &crate::hud::SIZES;
        let most = (0..sizes.len()).max_by(|a, b| sizes[*a].total_cmp(&sizes[*b])).unwrap_or(0);
        let k = (0..sizes.len()).filter(|k| sizes[*k] >= points - 0.01).min_by(|a, b| sizes[*a].total_cmp(&sizes[*b])).unwrap_or(most);
        let unit = if self.own > 0.0 { self.own } else { self.unit };
        (k, points / (sizes[k] * unit.max(1e-9)))
    }
    /// How wide a word so laid would be, points.
    pub fn stood_wide(&self, word: &str, points: f64, spacing: f64) -> f64 {
        let (k, by) = self.nearest(points);
        self.letters.as_ref().map_or(0.0, |l| by * f64::from(l.wide(k, word)) + spacing * word.chars().count().saturating_sub(1) as f64)
    }
    /// A word laid along a curve, each letter turned as the curve goes: `at`, where the pen is so far from the word's middle (px) and which way it goes there (a
    /// unit); raised so far over the curve (px); each letter as much of it as `by` says of where it is.
    pub fn along(&mut self, word: &str, ink: &Ink, raised: f64, at: &dyn Fn(f64) -> ([f64; 2], [f64; 2]), by: &dyn Fn([f64; 2]) -> f32) {
        let spacing = ink.spacing * self.unit;
        let mut x = -0.5 * self.wide(word, ink);
        for c in word.chars() {
            let Some((advance, g)) = self.letters.as_ref().map(|l| (f64::from(l.advance(ink.size, c)), l.of(ink.size, c).copied())) else { return };
            if let Some(g) = g.filter(|g| g.size[0] > 2 * 3) {
                let (q, [wx, wy]) = at(x + 0.5 * advance);
                // (From the letter's middle on its line: so far along the curve, so far down from it.)
                let on = |a: f64, d: f64| [(q[0] + a * wx - d * wy) as f32, (q[1] + a * wy + d * wx) as f32];
                let [w, h] = g.size.map(f64::from);
                let (a, d) = (f64::from(g.from[0]) - 0.5 * f64::from(g.advance), f64::from(g.from[1]) - raised);
                let ([x0, y0], [x1, y1], [x2, y2]) = (on(a, d), on(a + w, d), on(a, d + h));
                let picture = [f32::from(g.at[0]), f32::from(g.at[1])];
                self.push([[x0, y0, x1, y1], [x2, y2, picture[0], picture[1]], Self::colour(ink.colour, ink.alpha * by(q)), [12.0, HALO, w as f32, h as f32]]);
            }
            x += advance + spacing;
        }
    }
    /// A see-through dark pane laid under the marks laid since the mark `from`: its top left, its top right and its bottom left (px; the fourth across
    /// from its first), fading to nothing over so far inside its every edge (points); so dark at its middle. A piece of a taller pane (its pieces one
    /// under the other, so that it bends): how far below that pane's top its own top is and how far below it that pane's bottom is (px). One given the
    /// whole pane's sides (left, right; px) is darker as more of what is behind that pane is land, not sky (`hud_corners.wgsl`).
    pub fn pane_piece(&mut self, from: usize, [a, b, c]: [[f64; 2]; 3], soft: f64, alpha: f32, (above, below, sides): (f64, f64, Option<[f64; 2]>)) {
        if self.marks.len() >= MOST {
            return;
        }
        let f = |v: f64| v as f32;
        let [left, right] = sides.unwrap_or_default();
        let kind = if sides.is_some() { 5.0 } else { 4.0 };
        let m = [[f(a[0]), f(a[1]), f(b[0]), f(b[1])], [f(c[0]), f(c[1]), f(left), f(right)], Self::colour(PANE, alpha), [kind, f(soft * self.unit), f(above), f(below)]];
        self.marks.insert(from.min(self.marks.len()), m);
    }
    /// A piece of a pane of four corners (its top left, its top right, those under them; px), its sides as they lean: pieces one under the other, so that
    /// it follows a curve. The rest as a `pane_piece`'s, laid here, over what is laid already: a display's panes are laid before all its marks.
    pub fn pane_quad(&mut self, [a, b, c, d]: [[f64; 2]; 4], soft: f64, alpha: f32, (above, below, [left, right]): (f64, f64, [f64; 2])) {
        let f = |v: f64| v as f32;
        self.push([
            [f(a[0]), f(a[1]), f(b[0]), f(b[1])],
            [f(c[0]), f(c[1]), f(d[0]), f(d[1])],
            [f(left), f(right), alpha.clamp(0.0, 1.0), 0.0],
            [10.0, f(soft * self.unit), f(above), f(below)],
        ]);
    }
    /// The light a display throws on what is by it in the cabin, never on the view: about a place (px), so far across and up (px), of a colour, so strong.
    pub fn thrown(&mut self, at: [f64; 2], [across, up]: [f64; 2], colour: [f32; 3], strong: f32) {
        let f = |v: f64| v as f32;
        self.push([[f(at[0]), f(at[1]), f(across), f(up)], [0.0; 4], Self::colour(colour, strong), [11.0, 0.0, 0.0, 0.0]]);
    }
    /// What was laid since the mark `from`, so much of it.
    pub fn dimmed(&mut self, from: usize, by: f32) {
        for m in self.marks.iter_mut().skip(from) {
            // (A pane's piece of four corners has its darkness third in its colour's place.)
            if m[3][0] == 10.0 {
                m[2][2] *= by;
            } else {
                let by = if squared(m) { by.sqrt() } else { by };
                m[2] = m[2].map(|v| v * by);
            }
        }
    }
    /// What was laid since the mark `from`, each as much of it as is said of where its middle is on the window (px).
    pub fn dimmed_by(&mut self, from: usize, by: &dyn Fn([f64; 2]) -> f64) {
        for k in from..self.marks.len() {
            let [x0, y0, x1, y1] = self.marks[k][0].map(f64::from);
            // (A ring is held by its middle, a letter by its corner and how large it is, a picture by three of its corners: between the two that are across from each other.)
            let at = match self.marks[k][3][0] as u32 {
                8 => [x0, y0],
                1 | 9 => [x0 + 0.5 * x1, y0 + 0.5 * y1],
                3 | 6 => [0.5 * (x1 + f64::from(self.marks[k][1][0])), 0.5 * (y1 + f64::from(self.marks[k][1][1]))],
                _ => [0.5 * (x0 + x1), 0.5 * (y0 + y1)],
            };
            let by = by(at) as f32;
            if by < 1.0 {
                let by = if squared(&self.marks[k]) { by.sqrt() } else { by };
                self.marks[k][2] = self.marks[k][2].map(|v| v * by);
            }
        }
    }
    /// A pane of one piece.
    pub fn pane_under(&mut self, from: usize, [a, b, c]: [[f64; 2]; 3], soft: f64, alpha: f32) {
        self.pane_piece(from, [a, b, c], soft, alpha, (0.0, (c[0] - a[0]).hypot(c[1] - a[1]), None));
    }
    /// How high a capital of that size stands over its line, px.
    pub fn cap(&self, size: usize) -> f64 {
        self.letters.as_ref().and_then(|l| l.caps.get(size)).map_or(0.0, |c| f64::from(*c))
    }
    /// How wide a word would be, px.
    pub fn wide(&self, word: &str, ink: &Ink) -> f64 {
        self.letters.as_ref().map_or(0.0, |l| f64::from(l.wide(ink.size, word)) + ink.spacing * self.unit * word.chars().count().saturating_sub(1) as f64)
    }
}

/// The way square to a line from `a` to `b`, as an angle (its x along the window's right, its y down it).
fn normal(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).atan2(-(b[1] - a[1]))
}
/// Whether a mark's light goes as the square of how much of it there is (`hud.wgsl`'s last lines: the edge's lines are made to that): a line, a letter, a triangle, a ring.
fn squared(m: &Mark) -> bool {
    matches!(m[3][0] as u32, 0..=2 | 8 | 9 | 12 | 14)
}

/// The way between two ways square to two lines that meet (their corner's mitre).
fn joined(a: f64, b: f64) -> f64 {
    let (x, y) = (a.cos() + b.cos(), a.sin() + b.sin());
    if x.hypot(y) < 1e-9 { a } else { y.atan2(x) }
}

/// A figure written where nothing asks for memory: so many letters at the most.
#[derive(Clone, Copy, PartialEq)]
pub struct Words {
    bytes: [u8; 56],
    len: usize,
}
impl Default for Words {
    fn default() -> Words {
        Words { bytes: [0; 56], len: 0 }
    }
}
impl core::fmt::Debug for Words {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.as_str().fmt(f)
    }
}
impl Write for Words {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        if end > self.bytes.len() {
            return Err(core::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
impl Words {
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    /// A whole number with its thousands parted by commas.
    pub fn grouped(&mut self, v: f64) {
        let n = v.abs().round() as u64;
        if v < 0.0 && n > 0 {
            let _ = self.write_str("-");
        }
        let mut digits = [0u8; 20];
        let mut k = 0;
        let mut m = n;
        loop {
            digits[k] = b'0' + (m % 10) as u8;
            k += 1;
            m /= 10;
            if m == 0 {
                break;
            }
        }
        for i in (0..k).rev() {
            let _ = self.write_char(char::from(digits[i]));
            if i > 0 && i % 3 == 0 {
                let _ = self.write_str(",");
            }
        }
    }
}
/// Light's speed, m/s; a light-second and a light-year, m.
pub const C: f64 = 299_792_458.0;
const LIGHT_YEAR: f64 = C * 365.25 * 86_400.0;
/// A speed, m/s, as the HUD says it: m/s, km/s, and past 1,000 km/s a share of light's (the owner, 2026-12-22: "speed switched to c when above
/// 1000km/s"); its figure, and its unit.
pub fn speed(v: f64, w: &mut Words) -> &'static str {
    w.clear();
    let v = v.abs();
    if v < 999.95 {
        let _ = write!(w, "{v:.1}");
        "m/s"
    } else if v < 1_000_000.0 {
        let km = v / 1000.0;
        if km < 99.995 {
            let _ = write!(w, "{km:.2}");
        } else {
            w.grouped(km);
        }
        "km/s"
    } else {
        let c = v / C;
        // (No wider than the height's place leaves it, whatever it is.)
        let _ = match c {
            ..0.1 => write!(w, "{c:.4}"),
            ..99.9995 => write!(w, "{c:.3}"),
            ..999.95 => write!(w, "{c:.1}"),
            _ => {
                w.grouped(c);
                Ok(())
            }
        };
        "c"
    }
}
/// A length past a light-second, as the HUD says it (the owner, 2026-12-22: "The units should be ly, ls, km, m"): light-seconds, then past a tenth
/// of a light-year, light-years; its figure written, its unit; none nearer.
pub fn light(m: f64, w: &mut Words) -> Option<&'static str> {
    let a = m.abs();
    if a < C {
        return None;
    }
    if a < 0.1 * LIGHT_YEAR {
        let s = m / C;
        if s.abs() < 99.95 {
            let _ = write!(w, "{s:.1}");
        } else {
            w.grouped(s);
        }
        Some("ls")
    } else {
        let _ = write!(w, "{:.2}", m / LIGHT_YEAR);
        Some("ly")
    }
}
/// A height, m, as the HUD says it: its figure and its unit; endless, none.
pub fn height(m: f64, w: &mut Words) -> &'static str {
    w.clear();
    if !m.is_finite() {
        let _ = w.write_str("∞");
        return "";
    }
    let a = m.abs();
    if a < 99.95 {
        let _ = write!(w, "{m:.1}");
        "m"
    } else if a < 9_999.5 {
        w.grouped(m);
        "m"
    } else if a < 999_950.0 {
        let _ = write!(w, "{:.1}", m / 1000.0);
        "km"
    } else if let Some(unit) = light(m, w) {
        unit
    } else {
        w.grouped(m / 1000.0);
        "km"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_said_as_the_second_round_shows_them() {
        let mut w = Words::default();
        let said = |f: &dyn Fn(f64, &mut Words) -> &'static str, v: f64| {
            let mut w = Words::default();
            let unit = f(v, &mut w);
            format!("{} {unit}", w.as_str())
        };
        assert_eq!(said(&speed, 30.43), "30.4 m/s");
        assert_eq!(said(&speed, 6_690.0), "6.69 km/s");
        assert_eq!(said(&speed, 123_456.0), "123 km/s");
        assert_eq!(said(&speed, 999_000.0), "999 km/s");
        assert_eq!(said(&speed, 1_500_000.0), "0.0050 c");
        assert_eq!(said(&speed, 0.5 * C), "0.500 c");
        assert_eq!(said(&speed, 75.7094 * C), "75.709 c");
        assert_eq!(said(&speed, 242.879 * C), "242.9 c");
        assert_eq!(said(&speed, 4_321.0 * C), "4,321 c");
        assert_eq!(said(&height, 4.5e8), "1.5 ls");
        assert_eq!(said(&height, 3.0 * C * 3600.0), "10,800 ls");
        assert_eq!(said(&height, 2.0 * LIGHT_YEAR), "2.00 ly");
        assert_eq!(said(&height, 4.21), "4.2 m");
        assert_eq!(said(&height, 2_394.2), "2,394 m");
        assert_eq!(said(&height, 390_020.0), "390.0 km");
        assert_eq!(said(&height, 1_804_300.0), "1,804 km");
        assert_eq!(said(&height, -12.34), "-12.3 m");
        assert_eq!(said(&height, f64::INFINITY), "∞ ");
        w.grouped(1_234_567.0);
        assert_eq!(w.as_str(), "1,234,567");
    }

    /// What is under a display is dimmed where it lies, a letter as a line: by its own place, not by its size.
    #[test]
    fn what_lies_there_alone_is_dimmed() {
        let mut p = Painter { unit: 1.0, ..Painter::default() };
        p.begin(1.0);
        p.marks.push([[600.0, 100.0, 8.0, 10.0], [0.0; 4], [1.0; 4], [1.0, HALO, 0.0, 0.0]]);
        p.line([600.0, 100.0], [610.0, 100.0], &Pen::of(BLUE, 1.0, 2.0));
        p.line([100.0, 100.0], [110.0, 100.0], &Pen::of(BLUE, 1.0, 2.0));
        p.picture([[100.0, 100.0], [300.0, 100.0], [100.0, 300.0]], ([0.0; 2], [1.0; 2]), 1.0);
        p.dimmed_by(3, &|w| if w == [200.0, 200.0] { 1.0 } else { 0.0 });
        assert_eq!(p.marks.pop().map(|m| m[2][0]), Some(1.0), "a picture by its own middle, not its top's");
        p.dimmed_by(0, &|w| if w[0] > 500.0 { 0.25 } else { 1.0 });
        assert_eq!([0, 1, 2].map(|k| p.marks[k][2][3]), [0.5, 0.5, 1.0]);
        p.dimmed(2, 0.25);
        assert_eq!(p.marks[2][2][3], 0.5);
    }
    #[test]
    fn a_line_s_corners_are_mitred_so_its_pieces_meet() {
        let mut p = Painter { unit: 1.0, ..Painter::default() };
        p.begin(1.0);
        p.path(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], &Pen::of(BLUE, 1.0, 2.0), false);
        assert_eq!(p.marks.len(), 2);
        let (first, second) = (p.marks[0][3], p.marks[1][3]);
        // (Square to the first, down the window; to the second, to its left; where they meet, half way between, for both.)
        let near = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-6;
        assert!(first[3] == second[2] && near(first[3], 0.75 * core::f64::consts::PI), "{first:?} {second:?}");
        assert!(near(first[2], core::f64::consts::FRAC_PI_2) && near(second[3], core::f64::consts::PI), "{first:?} {second:?}");
    }
}
