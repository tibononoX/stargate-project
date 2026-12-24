//! What stands between the jumper and the eye outside it (docs/rust-plan/16-flying-better/03-the-outside-camera.md, step 3): a ball round the eye, its way
//! out from the jumper felt against what stands near. How far out it may go, so that it touches nothing on its way: it nears before it would touch,
//! the jumper's own way foretold, and goes back out slower. Pure.
use base::sums::{exp, length};

use crate::ship::{V3, add, dot};

/// The ball round the eye, m; a stem narrower than so much from side to side may cross the view.
pub const BALL: f64 = 1.0;
const THIN: f64 = 0.5;
/// So much of a second the jumper's way is foretold; how soon it nears, and goes back out, s.
const FORETOLD: f64 = 0.5;
const NEARS: f64 = 0.16;
const LEAVES: f64 = 1.5;
/// Never nearer to the jumper than this, m: past its hull.
pub const LEAST: f64 = 7.5;

/// Something it goes round, in one frame with the eye (m): a stem from its foot up; a crown or a rock (a ball stretched up: its middle, how far it
/// reaches round and up); a ring stood up (its middle, the way through it, its inner and outer radii, how thick it is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    Stem { foot: V3, high: f64, wide: f64 },
    Crown { middle: V3, wide: f64, high: f64 },
    Ring { middle: V3, way: V3, radii: [f64; 2], thick: f64 },
}
fn minus(a: V3, b: V3) -> V3 {
    add(a, b, -1.0)
}
/// Where along a way (0 to 1 of `d`, from `o` from its middle) a ball of one is first met; none if it is never, or if it began inside.
fn into_ball(o: V3, d: V3) -> Option<f64> {
    let (a, b, c) = (dot(d, d), dot(o, d), dot(o, o) - 1.0);
    let under = b * b - a * c;
    if a <= 0.0 || under <= 0.0 || c <= 0.0 {
        return None;
    }
    Some((-b - under.sqrt()) / a).filter(|t| (0.0..=1.0).contains(t))
}
impl Solid {
    /// How much of the way from `from` to `to` the ball goes before it touches it: none if it goes all of it.
    fn met(&self, from: V3, to: V3) -> Option<f64> {
        let d = minus(to, from);
        match *self {
            Solid::Stem { wide, .. } if 2.0 * wide < THIN => None,
            Solid::Stem { foot, high, wide } => {
                let r = wide + BALL;
                let t = into_ball([(from[0] - foot[0]) / r, 0.0, (from[2] - foot[2]) / r], [d[0] / r, 0.0, d[2] / r])?;
                let y = from[1] + d[1] * t - foot[1];
                (-BALL..=high + BALL).contains(&y).then_some(t)
            }
            Solid::Crown { middle, wide, high } => {
                let (r, h) = (wide + BALL, high + BALL);
                let o = minus(from, middle);
                into_ball([o[0] / r, o[1] / h, o[2] / r], [d[0] / r, d[1] / h, d[2] / r])
            }
            Solid::Ring { middle, way, radii: [inner, outer], thick } => {
                // (Where it goes through the ring's plane, and by how much that is off its hole and its outside.)
                let (o, across) = (minus(from, middle), dot(d, way));
                if across.abs() < 1e-9 {
                    return None;
                }
                let t = -dot(o, way) / across;
                let at = add(o, d, t);
                let off = length(at);
                let hits = (0.0..=1.0 + (0.5 * thick + BALL) / across.abs()).contains(&t) && off > inner - BALL && off < outer + BALL;
                hits.then(|| (t - (0.5 * thick + BALL) / across.abs()).max(0.0)).filter(|t| *t < 1.0)
            }
        }
    }
}
/// How far out the eye may go on its way from `from` to `to`, 0 to 1 of it.
pub fn goes(from: V3, to: V3, solids: &[Solid]) -> f64 {
    solids.iter().filter_map(|s| s.met(from, to)).fold(1.0, f64::min)
}
/// How much of its way out it is, from beat to beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clear {
    share: f64,
}
impl Default for Clear {
    fn default() -> Clear {
        Clear { share: 1.0 }
    }
}
impl Clear {
    /// A beat on, `dt` s: the eye kept from what stands near, the jumper going `v` m/s; where it is then.
    pub fn step(&mut self, from: V3, to: V3, v: V3, solids: &[Solid], dt: f64) -> V3 {
        let far = length(minus(to, from)).max(1e-6);
        let least = (LEAST / far).min(1.0);
        let now = goes(from, to, solids);
        let ahead = v.map(|c| c * FORETOLD);
        let soon = goes(add(from, ahead, 1.0), add(to, ahead, 1.0), solids).min(goes(add(from, ahead, 0.5), add(to, ahead, 0.5), solids));
        let goal = now.min(soon).max(least);
        let time = if goal < self.share { NEARS } else { LEAVES };
        self.share = (goal + (self.share - goal) * exp(-dt * 2.5 / time)).min(now.max(least));
        add(from, minus(to, from), self.share)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: V3 = [0.0, 5.0, 0.0];
    const BACK: V3 = [0.0, 5.0, -22.0];
    /// A trunk, a crown and a rock behind it stop the eye a ball short of them; what is beside it, over it, thin, or round the jumper itself does not.
    #[test]
    fn it_stops_before_what_stands_behind() {
        let stem = |x: f64, wide: f64, high: f64| Solid::Stem { foot: [x, 0.0, -12.0], high, wide };
        assert!((goes(FROM, BACK, &[stem(0.0, 0.5, 20.0)]) * 22.0 - 10.5).abs() < 1e-9);
        for s in [stem(1.6, 0.5, 20.0), stem(0.0, 0.2, 20.0), stem(0.0, 0.5, 3.0)] {
            assert_eq!(goes(FROM, BACK, &[s]), 1.0, "{s:?}");
        }
        let crown = |z: f64| Solid::Crown { middle: [0.0, 6.0, z], wide: 3.0, high: 4.0 };
        assert!((8.0..8.3).contains(&(goes(FROM, BACK, &[crown(-12.0)]) * 22.0)));
        assert_eq!(goes(FROM, BACK, &[crown(-1.0)]), 1.0, "the jumper in its leaves");
    }
    /// Through the gate's ring it follows with nothing in its way; past its side, the ring stops it.
    #[test]
    fn it_follows_through_the_ring() {
        let ring = |x: f64| Solid::Ring { middle: [x, 5.0, -10.0], way: [0.0, 0.0, 1.0], radii: [2.6, 3.4], thick: 0.6 };
        assert_eq!([0.0, 1.5, 4.5].map(|x| goes(FROM, BACK, &[ring(x)])), [1.0; 3]);
        assert!((goes(FROM, BACK, &[ring(3.0)]) * 22.0 - 8.7).abs() < 1e-9);
    }
    /// Going past a wood it nears before it would touch, goes out again slower, and is never in anything.
    #[test]
    fn it_nears_before_and_leaves_slower() {
        let trees: Vec<Solid> = (0..12).map(|k| Solid::Crown { middle: [10.0 + 9.0 * f64::from(k), 6.0, -16.0], wide: 3.0, high: 4.0 }).collect();
        let (mut c, mut was, mut quick, dt) = (Clear::default(), 22.0, [0f64; 2], 1.0 / 120.0);
        for k in 0..1800 {
            let x = 12.0 * f64::from(k) * dt;
            let at = c.step([x, 5.0, 0.0], [x, 5.0, -22.0], [12.0, 0.0, 0.0], &trees, dt);
            assert!(goes([x, 5.0, 0.0], at, &trees) > 1.0 - 1e-9, "in leaves at {x}");
            let far = -at[2];
            quick = [quick[0].max((was - far) / dt), quick[1].max((far - was) / dt)];
            was = far;
        }
        println!("it nears by {:.0} m/s at the most, goes out by {:.0}", quick[0], quick[1]);
        assert!(quick[0] < 150.0 && quick[1] < 25.0 && was > 21.0);
    }
}
