//! The vest: a back and two fronts of padded nylon closed by a zip, broad over the shoulders, open at the neck.
use crate::body::Body;
use crate::flat::{Side, curve};
use crate::jacket::{mirror, other, side, trunk};
use crate::measured::Measured;
use crate::sewn::{Cloth, Pattern, Piece};
use crate::v::Q;

pub const PADDED: Cloth = Cloth { weight: 0.7, bend: 4e-3, give: 1.2e-3 };
pub struct Cut {
    pub half: f32,
    pub under: f32,
    pub tip: Q,
    pub neck: Q,
    pub drop: f32,
    /// How high its lower edge is.
    pub foot: f32,
}
impl Cut {
    pub fn of(m: &Measured) -> Cut {
        let s = m.size;
        let foot = m.waist + 0.012 * s;
        let neck = [0.098 * s, m.neck[1] - foot + 0.03 * s];
        let tip = [m.tip[0] - 0.028 * s, neck[1] - 0.8 * (m.neck[1] - m.tip[1])];
        Cut { half: m.chest_round * 0.25 + 0.04 * s, under: tip[1] - 0.245 * s, tip, neck, drop: 0.17 * s, foot }
    }
    fn hole(&self) -> Vec<Q> {
        curve([self.half, self.under], [self.half - 0.05, self.under + 0.004], [self.tip[0] - 0.03, self.under + 0.09], self.tip)
    }
    pub fn back(&self) -> Vec<Side> {
        let [u, v] = self.neck;
        let right = [[self.half, 0.0], [self.half, self.under]];
        vec![
            side("hem", vec![[-self.half, 0.0], [self.half, 0.0]]),
            side("side right", right.to_vec()),
            side("hole right", self.hole()),
            side("shoulder right", vec![self.tip, self.neck]),
            side("neck", curve(self.neck, [u * 0.6, v - 0.055], [-u * 0.6, v - 0.055], [-u, v])),
            side("shoulder left", mirror(&[self.tip, self.neck])),
            side("hole left", mirror(&self.hole())),
            side("side left", mirror(&right)),
        ]
    }
    pub fn front(&self) -> Vec<Side> {
        let [u, v] = self.neck;
        let top = v - self.drop;
        vec![
            side("hem", vec![[0.0, 0.0], [self.half, 0.0]]),
            side("side", vec![[self.half, 0.0], [self.half, self.under]]),
            side("hole", self.hole()),
            side("shoulder", vec![self.tip, self.neck]),
            side("neck", curve(self.neck, [u - 0.006, v - self.drop * 0.45], [u * 0.55, top + 0.012], [0.0, top])),
            side("zip", vec![[0.0, top], [0.0, 0.0]]),
        ]
    }
}
pub fn pattern<'a>(b: &'a Body, m: &'a Measured, c: &Cut) -> Pattern<'a> {
    let piece = |name, sides, ahead| Piece { name, sides, cloth: PADDED, lay: trunk(b, m, c.foot, [c.neck[1], c.half, c.under], ahead), gathered: &[], pinned: false };
    Pattern {
        pieces: vec![piece("back", c.back(), -1.0), piece("front left", c.front(), 1.0), piece("front right", other(&c.front()), 1.0)],
        seams: vec![
            [("back", "side left"), ("front left", "side")],
            [("back", "side right"), ("front right", "side")],
            [("back", "shoulder left"), ("front left", "shoulder")],
            [("back", "shoulder right"), ("front right", "shoulder")],
            [("front left", "zip"), ("front right", "zip")],
        ],
    }
}
