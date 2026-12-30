//! The solids on the ground under a hover (rust/docs/systems/the-jumpers-hud.md, phase 3): what stands, whatever it is, as a simple solid of its form (`hud_stands::Form`: a crown on a trunk,
//! a dome, a box), and the gate's ring. Each face lit by its turn and laid into its picture (`hud_holo::Sink`), at the block's scale, its heights eased as the land's. The ship is its own model.
use core::f64::consts::TAU;

use crate::hud_holo::{P3, Sink};
use crate::hud_relief::Relief;
use crate::hud_stands::{Form, Stands};

/// How many sides a round solid has.
const SIDES: usize = 6;
/// A crown so much taller than wide is a cone.
const SPIRE: f64 = 2.2;

/// Something standing, as a solid of its form on its ground; none off the block.
pub fn stands(s: &mut Sink<'_>, r: &Relief, (st, in_room): (&Stands, bool)) {
    let v = s.view;
    let at = v.own(st.at);
    if !v.holds(at, 6.0) {
        return;
    }
    let ground = r.height(st.at).unwrap_or(st.foot) - v.under;
    let look = if in_room { s.looks.room } else { s.looks.thing };
    match st.form {
        Form::Crown { low, high, wide, trunk } => {
            let t = high - low;
            let half = trunk.max(0.08 * wide);
            post(s, (at, ground), (0.0, low + 0.3 * t), [half, half], look);
            if t > SPIRE * wide {
                lathe(s, (at, ground), &[(low, wide), (low + 0.15 * t, 0.9 * wide), (high, 0.0)], look);
            } else {
                lathe(s, (at, ground), &[(low, 0.55 * wide), (low + 0.35 * t, wide), (low + 0.75 * t, 0.8 * wide), (high, 0.25 * wide)], look);
            }
        }
        Form::Round { wide, high } => lathe(s, (at, ground), &[(0.0, wide), (0.5 * high, 0.85 * wide), (high, 0.35 * wide)], look),
        Form::Block { half, turn, high } => {
            // (Its corners on the chart, then in the block's reckoning.)
            let (sin, cos) = turn.sin_cos();
            let corner = |x: f64, z: f64| v.own([st.at[0] + x * cos - z * sin, st.at[1] + x * sin + z * cos]);
            let [x, z] = half;
            boxed(s, ground, [corner(-x, -z), corner(x, -z), corner(x, z), corner(-x, z)], (0.0, high), look);
        }
    }
}

/// The gate where it is, when it is on the block: its ring standing, turned to the eye; from straight above, as wide and as thick as it is.
pub fn gate(s: &mut Sink<'_>, r: &Relief) {
    const SEGMENTS: usize = 12;
    // (Its ring's outer and inner radius, how high its middle is over its ground, m.)
    const RING: (f64, f64, f64) = (3.35, 2.7, 3.3);
    /// (Seen from above, half as thick as this, m.)
    const THICK: f64 = 0.55;
    let v = s.view;
    let Some(stands) = v.shown.gate else { return };
    let at = v.own(stands);
    if !v.holds(at, RING.0) {
        return;
    }
    let ground = r.height(stands).map_or(0.0, |g| g - v.under);
    let gilt = s.looks.gilt;
    if v.flat.is_some() {
        let corner = |a: f64, b: f64| [at[0] + a, at[1] + b];
        boxed(s, ground, [corner(-RING.0, -THICK), corner(RING.0, -THICK), corner(RING.0, THICK), corner(-RING.0, THICK)], (0.0, RING.0 + RING.2), gilt);
        return;
    }
    let point = |t: f64, round: f64| v.at([at[0] + round * t.cos(), at[1]], ground + RING.2 + round * t.sin());
    for k in 0..SEGMENTS {
        let (t0, t1) = (TAU * k as f64 / SEGMENTS as f64, TAU * (k + 1) as f64 / SEGMENTS as f64);
        s.face(&[point(t0, RING.0), point(t1, RING.0), point(t1, RING.1), point(t0, RING.1)], gilt, None);
    }
}

/// A round solid about an upright way: its rings, so high over its foot and so wide (m), about a place of the block (m) on ground so high; its top
/// closed where its last ring is wide.
fn lathe(s: &mut Sink<'_>, (at, ground): ([f64; 2], f64), rings: &[(f64, f64)], look: ([f32; 3], f32)) {
    let v = s.view;
    let point = |(h, round): (f64, f64), k: usize| {
        let t = TAU * k as f64 / SIDES as f64 + 0.3;
        v.at([at[0] + round * t.cos(), at[1] + round * t.sin()], ground + h)
    };
    let (Some(first), Some(last)) = (rings.first(), rings.last()) else { return };
    let inside = v.at(at, ground + 0.5 * (first.0 + last.0));
    for pair in rings.windows(2) {
        for k in 0..SIDES {
            s.face(&[point(pair[0], k), point(pair[0], k + 1), point(pair[1], k + 1), point(pair[1], k)], look, Some(inside));
        }
    }
    if last.1 > 0.0 {
        let top = v.at(at, ground + last.0);
        for k in 0..SIDES {
            s.face(&[top, point(*last, k), point(*last, k + 1)], look, Some(inside));
        }
    }
}

/// An upright post, square, so wide each way (half, m) from so high to so high over its foot.
fn post(s: &mut Sink<'_>, (at, ground): ([f64; 2], f64), (from, to): (f64, f64), [x, z]: [f64; 2], look: ([f32; 3], f32)) {
    let c = |dx: f64, dz: f64| [at[0] + dx, at[1] + dz];
    boxed(s, ground, [c(-x, -z), c(x, -z), c(x, z), c(-x, z)], (from, to), look);
}

/// A box: its four corners on the ground in the block's reckoning (m, round it in turn), so high to so high over its ground; its top closed.
fn boxed(s: &mut Sink<'_>, ground: f64, corners: [[f64; 2]; 4], (from, to): (f64, f64), look: ([f32; 3], f32)) {
    let v = s.view;
    let (low, high): ([P3; 4], [P3; 4]) = (corners.map(|c| v.at(c, ground + from)), corners.map(|c| v.at(c, ground + to)));
    let middle = corners.iter().fold([0.0; 2], |m, c| [m[0] + 0.25 * c[0], m[1] + 0.25 * c[1]]);
    let inside = v.at(middle, ground + 0.5 * (from + to));
    for k in 0..4 {
        let n = (k + 1) % 4;
        s.face(&[low[k], low[n], high[n], high[k]], look, Some(inside));
    }
    s.face(&high, look, Some(inside));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_holo::{BLUE, Flat, View};
    use crate::hud_pictured::Pictured;

    /// A crown taller than wide is a cone, its top a point; a round one is wider at its middle than at its foot; a box has its top; from above and from behind, each is as wide as it is.
    #[test]
    fn what_stands_is_a_solid_of_its_form() {
        let aslant = crate::hud_holo::tests::view(25.0);
        let flat = View::above(25.0, Flat { corners: [[0.0, 0.0], [400.0, 0.0], [0.0, 200.0], [400.0, 200.0]], span: [150.0, 75.0] }, aslant.shown, 0.0);
        for v in [aslant, flat] {
            let mut pic = Pictured::default();
            let mut faces = |form: Form| {
                pic.flat.clear();
                let st = Stands { at: v.chart([3.0, 6.0]), foot: 0.0, form, what: "TREES", drawn: true, tree: None };
                stands(&mut Sink::new(&mut pic, &v, &BLUE), &Relief::default(), (&st, false));
                let xs = || pic.flat.iter().map(|c| f64::from(c[0][0]) / v.k);
                (pic.flat.len() / 3, xs().fold(f64::NEG_INFINITY, f64::max) - xs().fold(f64::INFINITY, f64::min))
            };
            let (cone, round) = (faces(Form::Crown { low: 2.0, high: 12.0, wide: 1.5, trunk: 0.2 }), faces(Form::Crown { low: 2.0, high: 7.0, wide: 2.5, trunk: 0.2 }));
            let block = faces(Form::Block { half: [2.0, 3.0], turn: 0.0, high: 4.0 });
            assert!(cone.0 >= 6 && round.0 > cone.0 && block.0 >= 2, "faces seen: a cone {cone:?}, a round crown {round:?}, a box {block:?}");
            assert!(cone.1 > 2.5 && cone.1 < 3.1 && round.1 > 4.2 && round.1 < 5.1 && (block.1 - 4.0).abs() < 1e-3, "as wide, m: {cone:?} {round:?} {block:?}");
        }
    }
}
