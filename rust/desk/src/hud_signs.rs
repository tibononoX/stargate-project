//! The small signs that say on the HUD what a figure is, in place of words (rust/docs/systems/the-jumpers-hud-displays.md; the owner, 2026-12-26: "Prefer icons
//! than text to pass information and keepe the HUD less cluttered"). Each a few thin lines in a square of 12 points round its middle, y down; drawn the same
//! on a display's sheet (`Hand::sign`) and on the window (`laid`).
use crate::hud_painter::{Painter, Pen};

type P2 = [f64; 2];

/// What a figure is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// How far it is from what it goes round.
    Far,
    /// How long once round.
    Round,
    Day,
    /// How wide it is.
    Across,
    /// How hard it pulls.
    Pull,
    Air,
    NoAir,
    Warmth,
    /// Whether people could live there, and not.
    People,
    NoPeople,
    Moons,
    Planets,
    Mass,
    Light,
    Age,
    /// How high over the sea.
    High,
    /// How high over what is under it.
    Over,
    /// The highest its orbit takes it; the lowest.
    Peak,
    Low,
    /// Its engine, as its display has it; its power.
    Power,
    /// Its ramp.
    Ramp,
    /// It may set down, or may not; what refuses it: water, a slope, what stands there.
    Clear,
    Refused,
    Water,
    Steep,
    Stands,
    /// Which way.
    Up,
    Down,
    Left,
    Right,
    /// Its orbit stays up; comes down; leaves.
    Stays,
    Falls,
    Leaves,
    /// More speed asked for, or less.
    Faster,
    Slower,
    /// Night there.
    Night,
    /// The ship itself; what is set of it on its own screen: its engine, its headlight, its lights, those overhead, at its sides, of its desk, of its pods; a door, a hatch.
    Ship,
    /// How it stands: a gauge.
    Gauge,
    Engine,
    Headlight,
    Lights,
    Overhead,
    Sides,
    Desk,
    Pod,
    Door,
    Hatch,
}
/// A piece of a sign.
pub enum Bit {
    Line(&'static [P2]),
    /// A ring's part: its middle, how wide, from one angle to another (from the right, down first), how filled.
    Arc(P2, f64, [f64; 2], f64),
}
use Bit::{Arc, Line};
use core::f64::consts::{PI, TAU};
const ALL: [f64; 2] = [0.0, TAU];

impl Sign {
    pub const EVERY: [Sign; 47] = [
        Sign::Far,
        Sign::Round,
        Sign::Day,
        Sign::Across,
        Sign::Pull,
        Sign::Air,
        Sign::NoAir,
        Sign::Warmth,
        Sign::People,
        Sign::NoPeople,
        Sign::Moons,
        Sign::Planets,
        Sign::Mass,
        Sign::Light,
        Sign::Age,
        Sign::High,
        Sign::Over,
        Sign::Peak,
        Sign::Low,
        Sign::Power,
        Sign::Ramp,
        Sign::Clear,
        Sign::Refused,
        Sign::Water,
        Sign::Steep,
        Sign::Stands,
        Sign::Up,
        Sign::Down,
        Sign::Left,
        Sign::Right,
        Sign::Stays,
        Sign::Falls,
        Sign::Leaves,
        Sign::Faster,
        Sign::Slower,
        Sign::Night,
        Sign::Ship,
        Sign::Gauge,
        Sign::Engine,
        Sign::Headlight,
        Sign::Lights,
        Sign::Overhead,
        Sign::Sides,
        Sign::Desk,
        Sign::Pod,
        Sign::Door,
        Sign::Hatch,
    ];
    pub const fn bits(self) -> &'static [Bit] {
        match self {
            Sign::Far => &[Arc([-4.0, 0.0], 2.4, ALL, 0.8), Line(&[[-1.0, 0.0], [3.2, 0.0]]), Arc([4.8, 0.0], 1.2, ALL, 1.0)],
            Sign::Round => &[Arc([0.0, 0.0], 5.0, [-0.6, 1.5 * PI - 0.6], 0.0), Line(&[[-4.7, -5.6], [-2.6, -4.2], [-4.4, -2.0]]), Arc([0.0, 0.0], 1.3, ALL, 1.0)],
            Sign::Day => &[Arc([0.0, 0.0], 5.0, ALL, 0.0), Line(&[[0.0, -5.0], [0.0, 5.0]]), Line(&[[2.2, -3.9], [2.2, 3.9]]), Line(&[[4.0, -2.2], [4.0, 2.2]])],
            Sign::Across => &[
                Line(&[[-6.0, -4.0], [-6.0, 4.0]]),
                Line(&[[6.0, -4.0], [6.0, 4.0]]),
                Line(&[[-4.2, 0.0], [4.2, 0.0]]),
                Line(&[[-2.4, -2.0], [-4.4, 0.0], [-2.4, 2.0]]),
                Line(&[[2.4, -2.0], [4.4, 0.0], [2.4, 2.0]]),
            ],
            Sign::Pull => &[Line(&[[0.0, -5.5], [0.0, 2.4]]), Line(&[[-3.0, -0.6], [0.0, 2.6], [3.0, -0.6]]), Line(&[[-5.0, 5.2], [5.0, 5.2]])],
            Sign::Air => &[Line(&[[-6.0, -3.6], [3.6, -3.6]]), Line(&[[-3.6, 0.0], [6.0, 0.0]]), Line(&[[-6.0, 3.6], [1.6, 3.6]])],
            Sign::NoAir => &[Line(&[[-6.0, -3.6], [3.6, -3.6]]), Line(&[[-3.6, 0.0], [6.0, 0.0]]), Line(&[[-6.0, 3.6], [1.6, 3.6]]), Line(&[[-4.8, 5.8], [4.8, -5.8]])],
            Sign::Warmth => &[Arc([0.0, 3.6], 2.3, ALL, 1.0), Line(&[[-1.7, 1.8], [-1.7, -5.6], [1.7, -5.6], [1.7, 1.8]]), Line(&[[0.0, 2.0], [0.0, -2.2]])],
            Sign::People => &[Arc([0.0, -3.2], 2.1, ALL, 0.0), Arc([0.0, 5.4], 4.4, [PI, TAU], 0.0)],
            Sign::NoPeople => &[Arc([0.0, -3.2], 2.1, ALL, 0.0), Arc([0.0, 5.4], 4.4, [PI, TAU], 0.0), Line(&[[-5.2, 5.8], [5.2, -5.8]])],
            Sign::Moons => &[Arc([-1.2, 1.2], 3.6, ALL, 0.0), Arc([4.4, -4.0], 1.4, ALL, 1.0)],
            Sign::Planets => &[Arc([0.0, 0.0], 1.5, ALL, 1.0), Arc([0.0, 0.0], 5.2, ALL, 0.0), Arc([3.7, -3.7], 1.3, ALL, 1.0)],
            Sign::Mass => &[Line(&[[-3.4, -1.8], [3.4, -1.8], [5.4, 5.4], [-5.4, 5.4], [-3.4, -1.8]]), Arc([0.0, -3.9], 1.8, ALL, 0.0)],
            Sign::Light => &[
                Arc([0.0, 0.0], 2.3, ALL, 1.0),
                Line(&[[0.0, -4.0], [0.0, -6.0]]),
                Line(&[[0.0, 4.0], [0.0, 6.0]]),
                Line(&[[-4.0, 0.0], [-6.0, 0.0]]),
                Line(&[[4.0, 0.0], [6.0, 0.0]]),
            ],
            Sign::Age => &[Line(&[[-3.6, -5.4], [3.6, -5.4], [-3.6, 5.4], [3.6, 5.4], [-3.6, -5.4]])],
            Sign::High => &[Line(&[[0.0, 2.6], [0.0, -5.4]]), Line(&[[-2.8, -2.6], [0.0, -5.6], [2.8, -2.6]]), Line(&[[-5.4, 5.2], [5.4, 5.2]])],
            Sign::Over => &[
                Line(&[[0.0, -4.6], [0.0, 3.4]]),
                Line(&[[-2.4, -2.6], [0.0, -5.0], [2.4, -2.6]]),
                Line(&[[-2.4, 1.2], [0.0, 3.6], [2.4, 1.2]]),
                Line(&[[-6.0, 5.6], [-2.0, 5.0], [2.0, 5.8], [6.0, 5.0]]),
            ],
            Sign::Peak => &[Arc([0.0, 5.0], 5.6, [PI, TAU], 0.0), Arc([0.0, -3.0], 1.9, ALL, 1.0)],
            Sign::Low => &[Arc([0.0, -5.0], 5.6, [0.0, PI], 0.0), Arc([0.0, 3.0], 1.9, ALL, 1.0)],
            Sign::Power => &[Arc([0.0, 0.6], 4.9, [-0.9, PI + 0.9], 0.0), Line(&[[0.0, -6.0], [0.0, -0.6]])],
            Sign::Ramp => &[Line(&[[-6.0, -4.6], [0.4, -4.6], [0.4, 1.0]]), Line(&[[0.4, 1.0], [6.0, 5.4]]), Line(&[[-6.0, 5.4], [6.0, 5.4]])],
            Sign::Clear => &[Line(&[[-5.0, 0.4], [-1.6, 4.0], [5.4, -4.4]])],
            Sign::Refused => &[Line(&[[-4.2, -4.2], [4.2, 4.2]]), Line(&[[4.2, -4.2], [-4.2, 4.2]])],
            Sign::Water => &[Line(&[[-3.2, 1.0], [0.0, -5.8], [3.2, 1.0]]), Arc([0.0, 1.6], 3.3, [-0.2, PI + 0.2], 0.0)],
            Sign::Steep => &[Line(&[[-6.0, 4.6], [6.0, 4.6], [6.0, -4.6], [-6.0, 4.6]])],
            Sign::Stands => &[Line(&[[0.0, 5.8], [0.0, 1.4]]), Line(&[[0.0, -5.8], [4.2, 1.4], [-4.2, 1.4], [0.0, -5.8]])],
            Sign::Up => &[Line(&[[0.0, 5.0], [0.0, -5.0]]), Line(&[[-3.4, -1.8], [0.0, -5.4], [3.4, -1.8]])],
            Sign::Down => &[Line(&[[0.0, -5.0], [0.0, 5.0]]), Line(&[[-3.4, 1.8], [0.0, 5.4], [3.4, 1.8]])],
            Sign::Left => &[Line(&[[5.0, 0.0], [-5.0, 0.0]]), Line(&[[-1.8, -3.4], [-5.4, 0.0], [-1.8, 3.4]])],
            Sign::Right => &[Line(&[[-5.0, 0.0], [5.0, 0.0]]), Line(&[[1.8, -3.4], [5.4, 0.0], [1.8, 3.4]])],
            Sign::Stays => &[Arc([0.0, 0.0], 5.4, ALL, 0.0), Arc([0.0, 0.0], 2.0, ALL, 1.0)],
            Sign::Falls => {
                &[Arc([-3.0, 3.0], 2.0, ALL, 1.0), Arc([-3.0, 3.0], 8.4, [-1.5, -0.55], 0.0), Line(&[[4.4, -1.6], [3.8, 5.4]]), Line(&[[0.8, 3.0], [3.8, 5.8], [6.0, 2.6]])]
            }
            Sign::Leaves => &[Arc([-3.6, 3.6], 2.0, ALL, 1.0), Line(&[[-0.6, 0.6], [5.4, -5.4]]), Line(&[[0.8, -5.6], [5.6, -5.6], [5.6, -0.8]])],
            Sign::Faster => &[Line(&[[-4.6, -4.2], [-0.4, 0.0], [-4.6, 4.2]]), Line(&[[0.8, -4.2], [5.0, 0.0], [0.8, 4.2]])],
            Sign::Slower => &[Line(&[[4.6, -4.2], [0.4, 0.0], [4.6, 4.2]]), Line(&[[-0.8, -4.2], [-5.0, 0.0], [-0.8, 4.2]])],
            Sign::Night => &[Arc([0.0, 0.0], 5.2, [0.9, TAU - 0.9], 0.0), Arc([3.9, 0.0], 4.1, [0.5 * PI + 0.45, 1.5 * PI - 0.45], 0.0)],
            Sign::Ship => &[Line(&[[-5.2, -3.0], [2.2, -3.0], [5.2, -1.2], [5.2, 1.2], [2.2, 3.0], [-5.2, 3.0], [-5.2, -3.0]]), Line(&[[-0.8, -3.0], [-0.8, 3.0]])],
            Sign::Gauge => &[Arc([0.0, 1.2], 5.4, [PI, TAU], 0.0), Line(&[[0.0, 1.2], [2.8, -2.0]]), Line(&[[-5.4, 1.2], [-5.4, 2.8]]), Line(&[[5.4, 1.2], [5.4, 2.8]])],
            Sign::Engine => &[
                Line(&[[-5.2, -3.0], [-0.8, -3.0], [2.2, -1.5], [2.2, 1.5], [-0.8, 3.0], [-5.2, 3.0], [-5.2, -3.0]]),
                Line(&[[3.8, -1.5], [6.0, -2.3]]),
                Line(&[[3.8, 0.0], [6.0, 0.0]]),
                Line(&[[3.8, 1.5], [6.0, 2.3]]),
            ],
            Sign::Headlight => &[
                Line(&[[-5.2, -3.0], [-2.2, -3.0], [-2.2, 3.0], [-5.2, 3.0], [-5.2, -3.0]]),
                Line(&[[0.0, -2.2], [5.2, -4.5]]),
                Line(&[[0.0, 0.0], [6.0, 0.0]]),
                Line(&[[0.0, 2.2], [5.2, 4.5]]),
            ],
            Sign::Lights => &[
                Arc([0.0, 0.0], 2.2, ALL, 0.0),
                Line(&[[3.9, 0.0], [5.7, 0.0]]),
                Line(&[[-3.9, 0.0], [-5.7, 0.0]]),
                Line(&[[0.0, 3.9], [0.0, 5.7]]),
                Line(&[[0.0, -3.9], [0.0, -5.7]]),
                Line(&[[2.8, 2.8], [4.0, 4.0]]),
                Line(&[[-2.8, 2.8], [-4.0, 4.0]]),
                Line(&[[2.8, -2.8], [4.0, -4.0]]),
                Line(&[[-2.8, -2.8], [-4.0, -4.0]]),
            ],
            Sign::Overhead => &[Line(&[[-5.2, -3.8], [5.2, -3.8]]), Line(&[[-3.0, -0.8], [-4.5, 4.5]]), Line(&[[0.0, -0.8], [0.0, 4.5]]), Line(&[[3.0, -0.8], [4.5, 4.5]])],
            Sign::Sides => &[Line(&[[-3.8, -5.2], [-3.8, 5.2]]), Line(&[[-0.8, -3.0], [4.5, -4.5]]), Line(&[[-0.8, 0.0], [5.2, 0.0]]), Line(&[[-0.8, 3.0], [4.5, 4.5]])],
            Sign::Desk => &[
                Line(&[[-5.2, 4.5], [5.2, 4.5], [3.8, 0.8], [-3.8, 0.8], [-5.2, 4.5]]),
                Line(&[[-3.0, -1.5], [-3.8, -4.5]]),
                Line(&[[0.0, -1.5], [0.0, -5.2]]),
                Line(&[[3.0, -1.5], [3.8, -4.5]]),
            ],
            Sign::Pod => &[Line(&[[-2.6, 5.2], [-2.6, -3.0], [0.0, -5.2], [2.6, -3.0], [2.6, 5.2], [-2.6, 5.2]]), Line(&[[0.0, -2.2], [0.0, 3.0]])],
            Sign::Door => &[Line(&[[-4.5, -5.2], [-0.8, -5.2], [-0.8, 5.2], [-4.5, 5.2], [-4.5, -5.2]]), Line(&[[0.8, -5.2], [4.5, -5.2], [4.5, 5.2], [0.8, 5.2], [0.8, -5.2]])],
            Sign::Hatch => &[Line(&[[-2.2, -5.2], [2.2, -5.2], [4.5, -1.5], [3.0, 5.2], [-3.0, 5.2], [-4.5, -1.5], [-2.2, -5.2]]), Line(&[[0.0, -5.2], [0.0, 5.2]])],
        }
    }
}
/// What refuses a landing (`Relief::landing`'s word), as a sign.
pub fn why(word: &str) -> Sign {
    match word {
        "WATER" => Sign::Water,
        "TOO STEEP" => Sign::Steep,
        _ => Sign::Stands,
    }
}
/// The way to a place so far to the right and ahead, by the more of the two.
pub fn way([right, ahead]: P2) -> Sign {
    match (right.abs() > ahead.abs(), right > 0.0, ahead > 0.0) {
        (true, true, _) => Sign::Right,
        (true, false, _) => Sign::Left,
        (false, _, true) => Sign::Up,
        (false, _, false) => Sign::Down,
    }
}
/// One laid on the window, its middle there (px), so large.
pub fn laid(p: &mut Painter, at: P2, sign: Sign, pen: &Pen, k: f64) {
    let u = p.unit * k;
    let on = |q: &P2| [at[0] + q[0] * u, at[1] + q[1] * u];
    for bit in sign.bits() {
        match bit {
            Line(points) => {
                let mut all = [[0.0; 2]; 8];
                points.iter().zip(&mut all).for_each(|(q, a)| *a = on(q));
                p.path(&all[..points.len()], pen, false);
            }
            Arc(q, r, part, fill) => p.round(on(q), r * k, pen, *fill as f32, *part),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Each keeps to its square, no two are the same, none has more corners than there is room for.
    #[test]
    fn a_sign_keeps_to_its_square() {
        let mut told = Vec::new();
        for s in Sign::EVERY {
            let mut said = String::new();
            for b in s.bits() {
                match b {
                    Line(q) => {
                        assert!((2..=8).contains(&q.len()) && q.iter().flatten().all(|v| v.abs() <= 6.01), "{s:?}");
                        said += &format!("{q:?}");
                    }
                    Arc(c, r, part, fill) => {
                        assert!(part[1] > part[0] && (part[1] - part[0] < TAU || c.iter().all(|v| v.abs() + r <= 6.6)), "{s:?}");
                        said += &format!("{c:?} {r} {part:?} {fill}");
                    }
                }
            }
            assert!(!told.contains(&said), "{s:?} is another's");
            told.push(said);
        }
    }
}
