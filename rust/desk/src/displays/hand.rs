//! The hand the displays are drawn with (rust/docs/systems/the-jumpers-hud-displays.md): the mockup's own lines, words, rings and shapes, in the points of
//! its picture (`sheet.rs`), laid with the HUD's painter; the mark of each kind of thing, its brackets, its icons, a display's title. As strong and as
//! far aside as what is being laid. Nothing here asks the computer for memory.
use super::sheet::Sheet;
use crate::hud_painter::{Align, BLUE, CYAN, GOLD, Ink, LIGHT, Painter, Pen, WHITE};
use crate::hud_signs::Sign;

pub type P2 = [f64; 2];
/// So many corners of a line at the most.
const LINE: usize = 160;
/// How much a display's pane darkens the sky behind it, over the land as much more as it is bright (`hud_corners.wgsl`).
const DARK: f64 = 0.22;
const TURN: [f64; 2] = [0.0, core::f64::consts::TAU];

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// From 0 to 1, gently at both ends.
pub fn soft(t: f64) -> f64 {
    let k = t.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// So much of a mark as the card is told it: its light goes as the square of that (`hud_painter`'s `squared`), and here half is half, as in the mockup.
pub fn rooted(a: f64) -> f32 {
    a.clamp(0.0, 1.0).sqrt() as f32
}

/// What a thing is, by its mark: the same on the glass, on its row and over the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gate,
    Mark,
    Place,
    Star,
    Planet,
    Moon,
    All,
    Filter,
    Gear,
}
/// A display, by its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Go,
    Ship,
    Under,
}

/// How wide the tab of a display's title is, points.
pub const TAB: f64 = 40.0;

/// How a line is drawn: its colour, its width (points), how strong, its light round it, its dashes (on, off; points) and how far they have moved.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub colour: [f32; 3],
    pub width: f64,
    pub op: f64,
    pub glow: f64,
    pub dash: Option<([f64; 2], f64)>,
}
impl Look {
    pub const fn of(colour: [f32; 3], width: f64) -> Look {
        Look { colour, width, op: 1.0, glow: 4.0, dash: None }
    }
    pub const fn op(self, op: f64) -> Look {
        Look { op, ..self }
    }
    pub const fn glow(self, glow: f64) -> Look {
        Look { glow, ..self }
    }
    pub const fn dashed(self, dash: [f64; 2], moved: f64) -> Look {
        Look { dash: Some((dash, moved)), ..self }
    }
}
/// How a word is said: its size (points), its colour, how strong, from where, the room between its letters.
#[derive(Clone, Copy, Debug)]
pub struct Say {
    pub size: f64,
    pub colour: [f32; 3],
    pub op: f64,
    pub to: Align,
    pub ls: f64,
}
impl Say {
    pub const fn of(size: f64, colour: [f32; 3]) -> Say {
        Say { size, colour, op: 1.0, to: Align::Start, ls: 0.0 }
    }
    pub const fn to(self, to: Align) -> Say {
        Say { to, ..self }
    }
    pub const fn op(self, op: f64) -> Say {
        Say { op, ..self }
    }
    pub const fn ls(self, ls: f64) -> Say {
        Say { ls, ..self }
    }
}

/// What is laid with: the painter, the sheet, how strong what is laid is, how far aside (points), how large.
pub struct Hand<'a> {
    pub p: &'a mut Painter,
    pub s: &'a Sheet<'a>,
    pub a: f64,
    pub shift: P2,
    pub k: f64,
}
impl<'a> Hand<'a> {
    pub fn new(p: &'a mut Painter, s: &'a Sheet<'a>) -> Hand<'a> {
        Hand { p, s, a: 1.0, shift: [0.0; 2], k: 1.0 }
    }
    /// What `f` lays, so much of it.
    pub fn alpha(&mut self, a: f64, f: impl FnOnce(&mut Self)) {
        let was = self.a;
        self.a *= a.clamp(0.0, 1.0);
        if self.a > 0.004 {
            f(self);
        }
        self.a = was;
    }
    /// What `f` lays, so far aside.
    pub fn moved(&mut self, by: P2, f: impl FnOnce(&mut Self)) {
        let was = self.shift;
        self.shift = [was[0] + by[0] * self.k, was[1] + by[1] * self.k];
        f(self);
        self.shift = was;
    }
    /// What `f` lays, so many times as large, its own middle at a place; its words no smaller than they are said.
    pub fn scaled(&mut self, k: f64, at: P2, f: impl FnOnce(&mut Self)) {
        let was = (self.shift, self.k);
        self.shift = [was.0[0] + at[0] * was.1, was.0[1] + at[1] * was.1];
        self.k *= k;
        f(self);
        (self.shift, self.k) = was;
    }
    /// Where a point is on the window, px.
    pub fn on(&self, p: P2) -> Option<P2> {
        self.s.on([p[0] * self.k + self.shift[0], p[1] * self.k + self.shift[1]])
    }
    /// And back: which point is at a place of the window (px).
    pub fn point(&self, w: P2) -> Option<P2> {
        self.s.point(w).map(|p| [(p[0] - self.shift[0]) / self.k, (p[1] - self.shift[1]) / self.k])
    }
    fn all<const N: usize>(&self, p: [P2; N]) -> Option<[P2; N]> {
        let mut o = [[0.0; 2]; N];
        for (o, p) in o.iter_mut().zip(p) {
            *o = self.on(p)?;
        }
        Some(o)
    }
    fn pen(&self, l: &Look) -> Pen {
        Pen { colour: l.colour, alpha: rooted(self.a * l.op), width: l.width, edge: 1.2, glow: l.glow }
    }

    pub fn line(&mut self, points: &[P2], l: &Look) {
        self.line_by(points, l, &|_| 1.0);
    }
    /// The same, each piece of it (from each point to the next) as strong as `fade` says.
    pub fn line_by(&mut self, points: &[P2], l: &Look, fade: &dyn Fn(usize) -> f64) {
        let mut on = [[0.0; 2]; LINE];
        let mut n = 0;
        for p in points.iter().take(LINE) {
            let Some(w) = self.on(*p) else { break };
            on[n] = w;
            n += 1;
        }
        let pen = self.pen(l);
        match l.dash {
            None if n == 2 => self.p.line(on[0], on[1], &pen.faded(rooted(fade(0)))),
            None => self.p.path_by(&on[..n], false, &|i| pen.faded(rooted(fade(i)))),
            Some((dash, moved)) => self.dashed(&on[..n], &pen, dash, moved),
        }
    }
    /// A line closed on itself.
    pub fn round(&mut self, points: &[P2], l: &Look) {
        let mut on = [[0.0; 2]; LINE];
        for (k, p) in points.iter().enumerate().take(LINE) {
            let Some(w) = self.on(*p) else { return };
            on[k] = w;
        }
        let pen = self.pen(l);
        self.p.path(&on[..points.len().min(LINE)], &pen, true);
    }
    /// Its dashes, on and off by turns along it, moved on so far.
    fn dashed(&mut self, on: &[P2], pen: &Pen, [long, gap]: [f64; 2], moved: f64) {
        let u = self.p.unit;
        let each = (long + gap) * u;
        let mut s = -(moved * u).rem_euclid(each);
        // (The dash in hand runs from `s` to `s + long`, along the line from its start.)
        let mut from = 0.0;
        for w in on.windows(2) {
            let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            if l < 1e-6 {
                continue;
            }
            let at = |k: f64| [w[0][0] + (w[1][0] - w[0][0]) * k / l, w[0][1] + (w[1][1] - w[0][1]) * k / l];
            loop {
                let (a, b) = ((s - from).max(0.0), (s + long * u - from).min(l));
                if b > a {
                    self.p.path(&[at(a), at(b)], pen, false);
                }
                if s + each - from > l {
                    break;
                }
                s += each;
            }
            from += l;
        }
    }
    /// A shape filled, of few corners, none of them turned in; a thin line round it, so that its edge is even.
    pub fn shape(&mut self, points: &[P2], colour: [f32; 3], (op, glow): (f64, f64)) {
        let mut on = [[0.0; 2]; 12];
        let n = points.len().min(12);
        for (o, p) in on.iter_mut().zip(points) {
            let Some(w) = self.on(*p) else { return };
            *o = w;
        }
        let a = rooted(self.a * op);
        for k in 1..n.saturating_sub(1) {
            self.p.triangle([on[0], on[k], on[k + 1]], colour, a);
        }
        self.p.path(&on[..n], &Pen { colour, alpha: a, width: 0.5, edge: 0.6, glow }, true);
    }
    /// A piece that fades from one side to the other: its corners as they are laid out (its first side's two at 0 and 2, the other's at 1 and 3).
    pub fn fade(&mut self, corners: [P2; 4], colour: [f32; 3], [from, to]: [f64; 2]) {
        if let Some(on) = self.all(corners) {
            self.p.fade(on, colour, [(self.a * from) as f32, (self.a * to) as f32]);
        }
    }
    /// A ring, so filled; a disc where its line has no width.
    pub fn ring(&mut self, at: P2, r: f64, l: &Look, fill: f64) {
        self.arc(at, r, l, fill, TURN);
    }
    /// A part of one, from one angle to another (round from the right, down first).
    pub fn arc(&mut self, at: P2, r: f64, l: &Look, fill: f64, [from, to]: [f64; 2]) {
        let Some(on) = self.on(at) else { return };
        // (Turned about with the sheet: right for left.)
        let part = if self.s.side < 0.0 && to - from < TURN[1] - 1e-6 { [core::f64::consts::PI - to, core::f64::consts::PI - from] } else { [from, to] };
        let pen = self.pen(l);
        self.p.round(on, r * self.k, &pen, fill as f32, part);
    }
    /// A box with rounded corners about a place, half so wide and so high, its corners' radius, so filled.
    pub fn boxed(&mut self, at: P2, [a, b]: P2, r: f64, l: &Look, fill: f64) {
        let Some([on, side]) = self.all([at, [at[0] + a, at[1]]]) else { return };
        let pen = self.pen(l);
        self.p.boxed(on, [side[0] - on[0], side[1] - on[1]], [b * self.k, r.min(a).min(b) * self.k], &pen, fill as f32);
    }
    /// How wide a word is, points.
    pub fn wide(&self, word: &str, say: &Say) -> f64 {
        let k = self.k.max(1.0);
        if self.s.stands() {
            return self.p.stood_wide(word, say.size * k, say.ls * k) / self.k;
        }
        self.flat_wide(word, &Say { size: say.size * k, ls: say.ls * k, ..*say }) / self.k
    }
    fn flat_wide(&self, word: &str, say: &Say) -> f64 {
        let sizes = &crate::hud::SIZES;
        let Some((k, made)) = sizes.iter().enumerate().filter(|s| *s.1 >= say.size - 0.01).min_by(|a, b| a.1.total_cmp(b.1)) else { return 0.0 };
        let wide = self.p.wide(word, &Ink { size: k, colour: say.colour, alpha: 1.0, spacing: 0.0 }) / self.p.unit.max(1e-9);
        wide * say.size / made + say.ls * word.chars().count().saturating_sub(1) as f64
    }
    /// A word; how wide it is, points.
    pub fn word(&mut self, at: P2, word: &str, say: &Say) -> f64 {
        let Some(on) = self.on(at) else { return 0.0 };
        let to = if self.s.side > 0.0 { say.to } else { say.to.turned() };
        let k = self.k.max(1.0);
        let ink = Ink { size: 0, colour: say.colour, alpha: rooted(self.a * say.op), spacing: say.ls * k };
        if self.s.stands() {
            let (s, [x, y]) = (self.s, [at[0] * self.k + self.shift[0], at[1] * self.k + self.shift[1]]);
            return self.p.stood(word, say.size * k, &ink, to, &|a, d| s.on([x + a, y + d])) / self.k;
        }
        self.p.grown(on, word, say.size * k, &ink, to) / (self.p.unit.max(1e-9) * self.k)
    }
    /// Two words one after the other on a line, so far apart, read in that order from either seat.
    pub fn words(&mut self, [x, y]: P2, [(a, la), (b, lb)]: [(&str, Say); 2], gap: f64) {
        let (wa, wb) = (self.wide(a, &la), self.wide(b, &lb));
        let start = match la.to {
            Align::Start => x,
            Align::Middle => x - 0.5 * (wa + gap + wb),
            Align::End => x - wa - gap - wb,
        };
        let turned = self.s.side < 0.0;
        let (first, second) = if turned { (start + gap + wb, start) } else { (start, start + wa + gap) };
        self.word([first, y], a, &la.to(Align::Start));
        self.word([second, y], b, &lb.to(Align::Start));
    }

    /// The mark of a kind of thing, so large, so strong, with so much light round it.
    pub fn mark(&mut self, [x, y]: P2, kind: Kind, colour: [f32; 3], k: f64, (op, glow): (f64, f64)) {
        let p = |a: f64, b: f64| [x + a * k, y + b * k];
        let pen = |w: f64| Look::of(colour, w * k).op(op).glow(glow);
        match kind {
            Kind::Gate => {
                self.ring([x, y], 5.0 * k, &pen(1.7), 0.0);
                for a in [-90.0f64, 30.0, 150.0] {
                    let r = a.to_radians();
                    let v = |d: f64, t: f64| [x + d * k * (r + t).cos(), y + d * k * (r + t).sin()];
                    self.shape(&[v(7.6, 0.0), v(4.6, -0.42), v(4.6, 0.42)], colour, (op, glow));
                }
            }
            Kind::Place => self.round(&[p(0.0, -5.0), p(5.0, 0.0), p(0.0, 5.0), p(-5.0, 0.0)], &pen(1.5)),
            Kind::Star => {
                self.ring([x, y], 3.2 * k, &pen(0.0), 1.0);
                for a in 0..4 {
                    let (s, c) = (core::f64::consts::FRAC_PI_2 * f64::from(a)).sin_cos();
                    self.line(&[p(5.2 * c, 5.2 * s), p(8.0 * c, 8.0 * s)], &pen(1.4));
                }
            }
            Kind::Planet => {
                self.ring([x, y], 3.7 * k, &pen(0.0), 1.0);
                self.line(&[p(-8.0, 2.7), p(-4.6, 1.6)], &pen(1.3));
                self.line(&[p(4.6, -1.6), p(8.0, -2.7)], &pen(1.3));
            }
            Kind::Moon => self.ring([x, y], 3.0 * k, &pen(1.5), 0.35),
            Kind::Mark => {
                self.line(&[p(-3.0, 7.0), p(-3.0, -6.0)], &pen(1.5));
                self.shape(&[p(-3.0, -6.5), p(6.0, -3.2), p(-3.0, 0.0)], colour, (op, glow));
            }
            Kind::Gear => {
                let ([ring, line], [from, to, wide], many) = ui::look::GEAR;
                self.ring([x, y], ring * k, &pen(line), 0.0);
                for a in 0..many {
                    let (s, c) = (core::f64::consts::TAU * a as f64 / many as f64).sin_cos();
                    self.line(&[p(from * c, from * s), p(to * c, to * s)], &pen(wide));
                }
            }
            // (A funnel.)
            Kind::Filter => {
                self.round(&[p(-6.5, -5.5), p(6.5, -5.5), p(0.0, 2.0)], &pen(1.5));
                self.line(&[p(0.0, 2.0), p(0.0, 7.0)], &pen(2.2));
            }
            Kind::All => {
                for d in [-4.0, 0.0, 4.0] {
                    self.line(&[p(-5.5, d), p(5.5, d)], &pen(1.5));
                }
            }
        }
    }
    /// A box ticked, or not: a square filled or hollow, no check in it (the owner, 2027-01-01).
    pub fn tick(&mut self, [x, y]: P2, on: bool, colour: [f32; 3], k: f64, op: f64) {
        let p = |a: f64, b: f64| [x + a * k, y + b * k];
        let square = [p(-4.5, -4.5), p(4.5, -4.5), p(4.5, 4.5), p(-4.5, 4.5)];
        if on {
            self.shape(&square, colour, (op, 3.0));
        } else {
            self.round(&square, &Look::of(colour, 1.3 * k).op(op).glow(1.0));
        }
    }
    /// The four corners round what is in hand, so far from it.
    pub fn brackets(&mut self, [x, y]: P2, r: f64, colour: [f32; 3], width: f64) {
        for [a, b] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            self.line(&[[x + a * r, y + b * (r - 6.0)], [x + a * r, y + b * r], [x + a * (r - 6.0), y + b * r]], &Look::of(colour, width));
        }
    }
    /// A display's icon, bare: brackets round a place, the jumper from its side, the land over a line.
    pub fn icon(&mut self, [x, y]: P2, icon: Icon, colour: [f32; 3], k: f64) {
        let pen = |w: f64| Look::of(colour, w);
        match icon {
            Icon::Go => {
                self.brackets([x, y], 12.0 * k, colour, 1.8);
                self.shape(&[[x, y - 4.5 * k], [x + 4.5 * k, y], [x, y + 4.5 * k], [x - 4.5 * k, y]], colour, (1.0, 4.0));
            }
            Icon::Ship => {
                let p = |z: f64, h: f64| [x + z * 3.5 * k, y - (h - 1.3) * 3.5 * k];
                self.round(&[p(-4.14, 2.75), p(0.95, 2.75), p(4.55, 0.0), p(-2.6, 0.0)], &pen(1.8));
                self.line(&[p(0.2, 2.75), p(2.6, 0.75), p(3.5, 0.75)], &pen(1.2).op(0.8));
                self.line(&[p(-2.8, 1.1), p(0.4, 1.1)], &pen(1.8));
            }
            Icon::Under => {
                let p = |a: f64, b: f64| [x + a * k, y + b * k];
                self.line(&[p(-15.0, 5.0), p(-8.0, 0.0), p(-3.0, 3.0), p(4.0, -8.0), p(9.0, -1.0), p(15.0, 2.0)], &pen(1.8));
                self.line(&[p(-15.0, 11.0), p(15.0, 11.0)], &pen(1.3).op(0.7));
            }
        }
    }
    /// The small sign of what a figure is (`hud_signs`), so large.
    pub fn sign(&mut self, [x, y]: P2, sign: Sign, l: &Look, k: f64) {
        // (As a word is: the same from either seat, never the other way round.)
        if let Some(on) = self.on([x, y]) {
            let pen = self.pen(l);
            crate::hud_signs::laid(self.p, on, sign, &pen, k * self.k.max(0.8));
        }
    }
    /// So much of what is laid there; nothing laid where there is none.
    pub fn there(&mut self, v: f64, lay: impl FnOnce(&mut Self)) {
        if v > 0.01 {
            self.alpha(v, lay);
        }
    }
    /// A display's title: a small tab with its icon, underlined in gold; `to`, which way across it runs. (Its name is said in the ring.)
    pub fn title(&mut self, [x, y]: P2, icon: Icon, to: f64) {
        let w = TAB;
        let a = if to > 0.0 { x } else { x - w - 20.0 };
        self.line(&[[a, y], [a + 10.0, y - 12.0], [a + 10.0 + w, y - 12.0], [a + 20.0 + w, y]], &Look::of(BLUE, 1.8));
        self.icon([a + 0.5 * (w + 20.0), y - 3.5], icon, WHITE, 0.62);
        self.line(&[[a + 14.0, y + 5.0], [a + 14.0 + w, y + 5.0]], &Look::of(GOLD, 1.0).op(0.65).glow(2.0));
    }
    /// The same where that display is; from outside there is no pillar for the two at the sides to leave.
    pub fn lit_there(&mut self, k: Icon, v: f64, colour: [f32; 3]) {
        if !self.s.flat || k == Icon::Under {
            self.moved(self.s.moves(k), |h| h.lit(k, v, colour));
        }
    }
    /// The light along the rail where a display leaves it, as it comes: gone again once it is out.
    pub fn lit(&mut self, icon: Icon, v: f64, colour: [f32; 3]) {
        let t = v.clamp(0.0, 1.0);
        if t <= 0.0 {
            return;
        }
        let pen = Look::of(colour, 2.8).op(0.35 + 0.65 * (core::f64::consts::PI * (t * 1.05).min(1.0)).sin()).glow(8.0);
        let e = soft(t);
        match icon {
            Icon::Go => {
                let half = mix(4.0, 60.0, e);
                let at = |k: usize| super::sheet::off_pillar(176.0 - half + 2.0 * half * k as f64 / 20.0, 5.0);
                self.line(&core::array::from_fn::<P2, 21, _>(at), &pen);
            }
            Icon::Ship => {
                let half = mix(4.0, 78.0, e);
                self.line(&[[1281.0 - half * 0.6, 667.0 + half * 0.13], [1281.0, 667.0], [1281.0 + half, 667.0]], &pen);
            }
            Icon::Under => {
                let y = 676.0 + self.s.sill;
                self.line(&[[mix(792.0, 742.0, e), y], [mix(792.0, 819.0, e), y]], &pen);
            }
        }
    }
    /// The band behind a row in hand, from its spine: strong there, gone at its far end; its two edges.
    pub fn band(&mut self, near: [P2; 2], far: [P2; 2], strong: f64) {
        let part = |a: P2, b: P2, t: f64| [mix(a[0], b[0], t), mix(a[1], b[1], t)];
        let half = [part(near[0], far[0], 0.55), part(near[1], far[1], 0.55)];
        self.fade([near[0], half[0], near[1], half[1]], CYAN, [0.36 * strong, 0.12 * strong]);
        self.fade([half[0], far[0], half[1], far[1]], CYAN, [0.12 * strong, 0.0]);
    }
    /// A light that fades from where it leaves (a point) to its far side.
    pub fn beam(&mut self, from: P2, [a, b]: [P2; 2], colour: [f32; 3], strong: f64) {
        self.fade([from, a, from, b], colour, [strong, 0.0]);
    }
    /// What is behind words, darkened, softly: from one height to another, its two sides at each of them, so strong; its edge as soft as the mockup's blurred so much
    /// (points). Laid before all else, as every pane is; darker of itself over bright land.
    pub fn pane(&mut self, [top, foot]: P2, sides: &dyn Fn(f64) -> P2, strong: f64, blur: f64) {
        const PIECES: usize = 8;
        let alpha = (DARK * strong * self.a) as f32;
        if alpha < 0.004 {
            return;
        }
        // (A blur goes from a twentieth to nineteen of them over 3.3 of its own width: this over 4.5, half of it outside.)
        let grow = 2.25 * blur;
        let (top, foot) = (top - grow, foot + grow);
        let mut on = [[[0.0; 2]; 2]; PIECES + 1];
        for (k, o) in on.iter_mut().enumerate() {
            let y = mix(top, foot, k as f64 / PIECES as f64);
            let [l, r] = sides(y);
            let Some(w) = self.all([[l - grow, y], [r + grow, y]]) else { return };
            *o = w;
        }
        let middle = |k: usize| [0.5 * (on[k][0][0] + on[k][1][0]), 0.5 * (on[k][0][1] + on[k][1][1])];
        let long = |a: P2, b: P2| (b[0] - a[0]).hypot(b[1] - a[1]);
        let whole: f64 = (0..PIECES).map(|k| long(middle(k), middle(k + 1))).sum();
        let across = |f: fn(f64, f64) -> f64, none: f64| on.iter().flatten().fold(none, |m, p| f(m, p[0]));
        let (left, right) = (across(f64::min, f64::INFINITY), across(f64::max, f64::NEG_INFINITY));
        let mut above = 0.0;
        for k in 0..PIECES {
            self.p.pane_quad([on[k][0], on[k][1], on[k + 1][0], on[k + 1][1]], 2.0 * grow, alpha, (above, whole - above, [left, right]));
            above += long(middle(k), middle(k + 1));
        }
    }
    /// A pane as a box.
    pub fn pane_box(&mut self, [x0, y0, x1, y1]: [f64; 4], strong: f64, blur: f64) {
        self.pane([y0, y1], &|_| [x0, x1], strong, blur);
    }
    /// The light a display throws on the cabin by it: about a place, so far across, so high for its width.
    pub fn thrown(&mut self, at: P2, across: f64, high: f64, strong: f64) {
        if let Some(on) = self.on(at).filter(|_| strong > 0.004) {
            let r = across * self.p.unit;
            self.p.thrown(on, [r, r * high], CYAN, (self.a * strong) as f32);
        }
    }
    /// A word's icon colour as it is on or not.
    pub fn told(on: bool) -> [f32; 3] {
        if on { WHITE } else { LIGHT }
    }
}
