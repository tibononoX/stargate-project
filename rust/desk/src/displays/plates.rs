//! What the HUD on a sheet of light is built of (docs/teltak-plan/hud.md; the show's Tel'tak its idea, the shapes our own): dark red plates with cut corners, gold ones that
//! catch the light, black screens, chevrons; its colours, and the jumper's as they are told on it, so that what both HUDs show is laid once.
use super::hand::{Hand, Icon, Kind, Look, P2, mix};
use crate::hud_edge::Mode;
use crate::hud_painter as blue;

pub const fn rgb(v: u32) -> [f32; 3] {
    [(v >> 16) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
pub const GOLD: [f32; 3] = rgb(0xf6bd4a);
pub const CREAM: [f32; 3] = rgb(0xffe7b4);
pub const IVORY: [f32; 3] = rgb(0xfff6e0);
pub const CORAL: [f32; 3] = rgb(0xff7d52);
pub const RED: [f32; 3] = rgb(0xff3b26);
pub const GREEN: [f32; 3] = rgb(0xa6e06a);
pub const PINK: [f32; 3] = rgb(0xffd9c8);
/// Words of what is wrong, on black.
pub const WARM: [f32; 3] = rgb(0xff8a72);

/// The jumper's colours as they are here; any other bluish one as warm as it was cool.
pub fn toned(c: [f32; 3]) -> [f32; 3] {
    const OF: [([f32; 3], [f32; 3]); 8] = [
        (blue::GOLD, GOLD),
        (blue::PALE, CREAM),
        (blue::CYAN, CORAL),
        (blue::BLUE, rgb(0xc98a2c)),
        (blue::LIGHT, CREAM),
        (blue::AMBER, WARM),
        (blue::WHITE, IVORY),
        (blue::GREEN, GREEN),
    ];
    let near = |a: [f32; 3]| (0..3).all(|k| (a[k] - c[k]).abs() < 0.012);
    match OF.iter().find(|(was, _)| near(*was)) {
        Some((_, now)) => *now,
        None if c[2] > c[0] && c[2] > 0.75 * c[1] => [c[2], 0.5 * (c[0] + c[1]), c[0]],
        None => c,
    }
}

/// A plate: its colour, how bright at its top and at its foot, how much of what is behind it hides.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    colour: [f32; 3],
    lit: P2,
    thick: f64,
}
pub const WINE: Plate = Plate { colour: rgb(0x530e1a), lit: [1.45, 0.55], thick: 0.84 };
pub const GILT: Plate = Plate { colour: rgb(0xb67a2c), lit: [1.38, 0.55], thick: 0.93 };
pub const BLACK: Plate = Plate { colour: rgb(0x0b0405), lit: [1.0, 1.0], thick: 0.88 };
pub const HEAD: Plate = Plate { colour: rgb(0x6a1220), lit: [1.1, 0.9], thick: 0.95 };
pub const ALARM: Plate = Plate { colour: rgb(0x8c1008), lit: [1.1, 0.9], thick: 0.9 };
pub const BROWN: Plate = Plate { colour: rgb(0x8a5a26), lit: [1.0, 1.0], thick: 0.34 };
pub const HELD: Plate = Plate { colour: rgb(0xc98a2c), lit: [1.0, 1.0], thick: 0.75 };
/// A row in hand: gold, seen through.
pub const BAR: Plate = Plate { colour: GOLD, lit: [1.0, 1.0], thick: 0.26 };

/// A box with its corners cut, so much at each: its top left, its top right, those under them the other way round.
pub fn cut([x0, y0, x1, y1]: [f64; 4], [a, b, c, d]: [f64; 4]) -> [P2; 8] {
    [[x0 + a, y0], [x1 - b, y0], [x1, y0 + b], [x1, y1 - c], [x1 - c, y1], [x0 + d, y1], [x0, y1 - d], [x0, y0 + a]]
}
pub fn inset([x0, y0, x1, y1]: [f64; 4], by: f64) -> [f64; 4] {
    [x0 + by, y0 + by, x1 - by, y1 - by]
}
pub fn part(a: P2, b: P2, t: f64) -> P2 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}

impl Hand<'_> {
    /// A plate of few corners, none of them turned in.
    pub fn plate(&mut self, points: &[P2], p: &Plate, op: f64) {
        let ends = points.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |e, q| [e[0].min(q[1]), e[1].max(q[1])]);
        for k in 1..points.len().saturating_sub(1) {
            self.piece([points[0], points[k], points[k + 1]], ends, p, op);
        }
    }
    /// One whose sides go in and out: its left side's corners down it, and its right side's as many.
    pub fn plate_between(&mut self, left: &[P2], right: &[P2], p: &Plate, op: f64) {
        let ends = left.iter().chain(right).fold([f64::INFINITY, f64::NEG_INFINITY], |e, q| [e[0].min(q[1]), e[1].max(q[1])]);
        for k in 1..left.len().min(right.len()) {
            self.piece([left[k - 1], right[k - 1], left[k]], ends, p, op);
            self.piece([right[k - 1], right[k], left[k]], ends, p, op);
        }
    }
    fn piece(&mut self, at: [P2; 3], [top, foot]: P2, p: &Plate, op: f64) {
        let op = op * self.fainter()[0];
        let lit = at.map(|q| mix(p.lit[0], p.lit[1], ((q[1] - top) / (foot - top).max(1e-6)).clamp(0.0, 1.0)));
        if let [Some(a), Some(b), Some(c)] = at.map(|q| self.on(q)) {
            self.p.plate([a, b, c], p.colour, lit, self.a * op * p.thick);
        }
    }
    /// How much there is of a plate and of its lines: from outside, less.
    pub fn fainter(&self) -> P2 {
        if self.s.flat { crate::hud_outside::FAINTER } else { [1.0; 2] }
    }
    /// Dark red, its edge a line of cream and one of gold within it.
    pub fn wine(&mut self, at: [f64; 4], corners: [f64; 4], op: f64) {
        // (None quite square: two of its points at one place, and its line's end stood out there.)
        let (corners, line) = (corners.map(|c| c.max(3.5)), op * self.fainter()[1]);
        self.plate(&cut(at, corners), &WINE, op);
        self.round(&cut(at, corners), &Look::of(CREAM, 1.5).op(0.95 * line).glow(5.0));
        self.round(&cut(inset(at, 4.0), corners.map(|c| (c - 2.0).max(0.0))), &Look::of(GOLD, 0.8).op(0.55 * line).glow(0.0));
    }
    /// A small one, its edge a line.
    pub fn tag(&mut self, points: &[P2], plate: &Plate, line: [f32; 3], op: f64) {
        self.plate(points, plate, op);
        self.round(points, &Look::of(line, 1.2).op(op).glow(3.0));
    }
    pub fn gilt(&mut self, points: &[P2], op: f64) {
        self.plate(points, &GILT, op);
        self.round(points, &Look::of(rgb(0xfff0c4), 0.9).op(0.8 * op * self.fainter()[1]).glow(3.0));
    }
    /// A chevron as a roof, its point up (down: `h` under 0): half as wide as `w` is twice, so thick.
    pub fn roof(&mut self, [x, y]: P2, [w, h, t]: [f64; 3], colour: [f32; 3], op: f64) {
        let p = Plate { colour, lit: [1.0, 1.0], thick: 1.0 };
        for s in [-1.0, 1.0] {
            self.plate(&[[x + s * w, y], [x, y - h], [x, y - h + t], [x + s * w, y + t]], &p, op);
        }
    }
    /// A chevron on its side, its point that way.
    pub fn arrow(&mut self, [x, y]: P2, [s, tall]: P2, colour: [f32; 3], op: f64) {
        let p = Plate { colour, lit: [1.0, 1.0], thick: 1.0 };
        for up in [-1.0, 1.0] {
            self.plate(&[[x - 5.0 * s, y + up * tall], [x - 0.6 * s, y + up * tall], [x + 6.4 * s, y], [x + 2.0 * s, y]], &p, op);
        }
    }
    /// What a thing is, by its shape here: the jumper's marks, but a place, a small roof, and a moon, a small ring, so that it is told from its planet at a glance.
    pub fn sigil(&mut self, [x, y]: P2, kind: Kind, colour: [f32; 3], k: f64, op: f64) {
        let p = |a: f64, b: f64| [x + a * k, y + b * k];
        match kind {
            Kind::Place => self.round(&[p(-6.0, 5.0), p(0.0, -5.0), p(6.0, 5.0)], &Look::of(colour, 1.6 * k).op(op).glow(3.0)),
            Kind::Moon => self.ring([x, y], 2.7 * k, &Look::of(colour, 1.5).op(op).glow(2.0), 0.0),
            _ => self.mark([x, y], kind, colour, k, (op, 3.0)),
        }
    }
    /// A display, by its sign here.
    pub fn emblem(&mut self, [x, y]: P2, icon: Icon, colour: [f32; 3], k: f64, op: f64) {
        let p = |a: f64, b: f64| [x + a * k, y + b * k];
        let pen = Look::of(colour, 1.6 * k).op(op).glow(3.0);
        match icon {
            Icon::Go => {
                self.round(&[p(-9.0, 0.0), p(0.0, -9.0), p(9.0, 0.0), p(0.0, 9.0)], &pen);
                self.shape(&[p(-4.0, 0.0), p(0.0, -4.0), p(4.0, 0.0), p(0.0, 4.0)], colour, (op, 3.0));
            }
            Icon::Ship => self.round(&[p(0.0, -10.0), p(3.0, -5.0), p(10.0, 6.0), p(8.0, 10.0), p(0.0, 3.0), p(-8.0, 10.0), p(-10.0, 6.0), p(-3.0, -5.0)], &pen),
            Icon::Under => {
                self.line(&[p(-11.0, 3.0), p(-5.0, -3.0), p(-1.0, 1.0), p(5.0, -7.0), p(11.0, 3.0)], &pen);
                self.line(&[p(-11.0, 8.0), p(11.0, 8.0)], &pen);
            }
        }
    }
    /// A mode, by its sign.
    pub fn moded(&mut self, [x, y]: P2, mode: Mode, colour: [f32; 3], op: f64) {
        let p = |a: f64, b: f64| [x + a, y + b];
        let pen = |w: f64| Look::of(colour, w).op(op).glow(3.0);
        match mode {
            Mode::Hover => {
                self.line(&[p(-8.0, 6.0), p(8.0, 6.0)], &pen(1.6));
                self.shape(&[p(-5.0, 1.0), p(0.0, -6.0), p(5.0, 1.0)], colour, (op, 3.0));
            }
            Mode::Flight => {
                self.line(&[p(-9.0, 3.0), p(0.0, -5.0), p(9.0, 3.0)], &pen(1.8));
                self.line(&[p(-5.0, 7.0), p(0.0, 2.5), p(5.0, 7.0)], &pen(1.6));
            }
            Mode::Space => {
                for [a, b] in [[0.0, 1.0], [1.0, 0.0]] {
                    let q = |s: f64, t: f64| p(s * a * 9.0 + t * b * 2.2, s * b * 9.0 + t * a * 2.2);
                    self.shape(&[q(-1.0, 0.0), q(0.0, 1.0), q(1.0, 0.0), q(0.0, -1.0)], colour, (op, 3.0));
                }
            }
            Mode::Orbit => {
                self.ring([x, y], 3.4, &pen(0.0), 1.0);
                let (s, c) = (-0.4f64).sin_cos();
                let at = |k: usize| {
                    let (b, a) = (core::f64::consts::TAU * k as f64 / 24.0).sin_cos();
                    p(9.5 * a * c - 4.4 * b * s, 9.5 * a * s + 4.4 * b * c)
                };
                self.round(&core::array::from_fn::<P2, 24, _>(at), &pen(1.5));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// None of the jumper's blues is left on it, what is wrong is red on it as there, and what is warm already stays.
    #[test]
    fn the_jumper_s_colours_are_warm_here() {
        for c in [blue::PALE, blue::CYAN, blue::BLUE, blue::LIGHT, [0.1, 0.4, 0.9]] {
            let t = toned(c);
            assert!(t[0] > t[2], "{c:?}: {t:?}");
        }
        assert_eq!((toned(blue::AMBER), toned([0.9, 0.5, 0.2])), (WARM, [0.9, 0.5, 0.2]));
    }
}
