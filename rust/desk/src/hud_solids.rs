//! The solids on the jumper's hologram (rust/docs/systems/the-jumpers-hud.md, phase 3): what stands, whatever it is, as a simple solid of its form
//! (`hud_stands::Form`: a crown on a trunk, a dome, a box), the gate's ring, and the jumper as big as it is, a cylinder along its heading. Each face lit by
//! its turn and laid with its depth (`hud_holo::Sink`), at the block's scale, its heights eased as the land's.
use core::f64::consts::TAU;

use crate::hud_holo::{P3, Sink};
use crate::hud_painter::{AMBER, GOLD};
use crate::hud_relief::Relief;
use crate::hud_stands::{Form, LONG, Stands, TALL, WIDE};

/// How many sides a round solid has.
const SIDES: usize = 6;
/// Their colours, before they are lit, and how much of them: what stands, what stands in the jumper's room, the gate and the jumper.
pub const THING: ([f32; 3], f32) = ([0.52, 0.8, 0.88], 0.92);
pub const IN_ROOM: ([f32; 3], f32) = (AMBER, 0.95);
const GILT: ([f32; 3], f32) = (GOLD, 0.95);
/// A crown so much taller than wide is a cone.
const SPIRE: f64 = 2.2;

/// Something standing, as a solid of its form on its ground; none off the block.
pub fn stands(s: &mut Sink<'_>, r: &Relief, (st, in_room): (&Stands, bool)) {
    let v = s.view;
    let at = v.own(st.at);
    if at[0].abs() > v.radius || at[1].abs() > v.radius {
        return;
    }
    let ground = r.height(st.at).unwrap_or(st.foot) - v.under;
    let look = if in_room { IN_ROOM } else { THING };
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

/// The gate where it is, when it is on the block: its ring standing, turned to the eye.
pub fn gate(s: &mut Sink<'_>, r: &Relief) {
    const SEGMENTS: usize = 12;
    // (Its ring's outer and inner radius, how high its middle is over its ground, m.)
    const RING: (f64, f64, f64) = (3.35, 2.7, 3.3);
    let v = s.view;
    let Some(stands) = v.shown.gate else { return };
    let at = v.own(stands);
    if at[0].abs() > v.radius || at[1].abs() > v.radius {
        return;
    }
    let ground = r.height(stands).map_or(0.0, |g| g - v.under);
    let point = |t: f64, round: f64| v.at([at[0] + round * t.cos(), at[1]], ground + RING.2 + round * t.sin());
    for k in 0..SEGMENTS {
        let (t0, t1) = (TAU * k as f64 / SEGMENTS as f64, TAU * (k + 1) as f64 / SEGMENTS as f64);
        s.face(&[point(t0, RING.0), point(t1, RING.0), point(t1, RING.1), point(t0, RING.1)], GILT, None);
    }
}

/// The jumper over its room, as big as it is and as high: a cylinder along its heading, its section a rounded box as wide and tall as it is, its floor
/// flat, lower and narrower at its nose; its tail and its nose closed.
pub fn jumper(s: &mut Sink<'_>) {
    const ROUND: usize = 10;
    // (Its sections: how far along it from its middle, over its length; how wide and how tall, over its own.)
    const ALONG: [(f64, f64, f64); 3] = [(-0.5, 1.0, 1.0), (0.2, 1.0, 1.0), (0.5, 0.86, 0.72)];
    let v = s.view;
    let belly = v.shown.high.max(0.0);
    let point = |(b, w, t): (f64, f64, f64), k: usize| {
        let a = TAU * k as f64 / ROUND as f64;
        let (c, sn) = (a.cos(), a.sin());
        let x = c.signum() * c.abs().powf(2.0 / 3.0);
        let y = if sn >= 0.0 { sn.powf(2.0 / 3.0) } else { -(-sn).powf(1.0 / 3.0) };
        v.at([0.5 * WIDE * w * x, b * LONG], belly + 0.5 * TALL * t * (1.0 + y))
    };
    let inside = v.at([0.0, 0.0], belly + 0.5 * TALL);
    for pair in ALONG.windows(2) {
        for k in 0..ROUND {
            s.face(&[point(pair[0], k), point(pair[0], k + 1), point(pair[1], k + 1), point(pair[1], k)], GILT, Some(inside));
        }
    }
    for end in [ALONG[0], ALONG[2]] {
        let middle = v.at([0.0, end.0 * LONG], belly + 0.5 * TALL * end.2);
        for k in 0..ROUND {
            s.face(&[middle, point(end, k), point(end, k + 1)], GILT, Some(inside));
        }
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
    use crate::hud_holo::{Kept, Shown, View};
    use crate::hud_painter::Painter;

    fn view(radius: f64) -> View {
        let shown = Shown { at: [0.0, 0.0], ahead: [0.0, -1.0], high: 2.0, gate: None, landing: None };
        View::of(radius, ([792.0, 700.0], [1.0, 0.0], [0.0, -1.0], 1.0), shown, 0.0)
    }
    /// How wide on the window the triangles laid are, px.
    fn across(p: &Painter) -> f32 {
        let xs: Vec<f32> = p.marks.iter().flat_map(|m| [m[0][0], m[0][2], m[1][0]]).collect();
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min)
    }

    /// The jumper is drawn as wide as it is against what stands beside it: a dome as wide, where it is, as wide on the window; on a block four times
    /// wider, a quarter as wide.
    #[test]
    fn the_jumper_is_as_big_as_it_is_against_what_stands() {
        let mut wide = Vec::new();
        for radius in [25.0, 100.0] {
            let v = view(radius);
            let (mut p, mut kept) = (Painter::default(), Kept::default());
            p.begin(1.0);
            jumper(&mut Sink::new(&mut p, &mut kept, &v));
            let jumper = across(&p);
            p.begin(1.0);
            let dome = Stands { at: [0.0, 0.0], foot: 0.0, form: Form::Round { wide: 0.5 * WIDE, high: 2.0 }, what: "ROCKS", drawn: true, tree: None };
            stands(&mut Sink::new(&mut p, &mut kept, &v), &Relief::default(), (&dome, false));
            let rock = across(&p);
            assert!(jumper > 0.0 && (jumper / rock - 1.0).abs() < 0.12, "the jumper {jumper} px across, a dome as wide {rock} px at a radius of {radius}");
            wide.push(jumper);
        }
        assert!((wide[0] / wide[1] - 4.0).abs() < 0.4, "four times smaller on a block four times wider: {wide:?}");
    }

    /// A crown taller than wide is a cone, its top a point; a round one is wider at its middle than at its foot; a box has its top.
    #[test]
    fn what_stands_is_a_solid_of_its_form() {
        let v = view(25.0);
        let (mut p, mut kept) = (Painter::default(), Kept::default());
        let mut faces = |form: Form| {
            p.begin(1.0);
            let st = Stands { at: [3.0, -6.0], foot: 0.0, form, what: "TREES", drawn: true, tree: None };
            stands(&mut Sink::new(&mut p, &mut kept, &v), &Relief::default(), (&st, false));
            p.marks.len()
        };
        let (cone, round) = (faces(Form::Crown { low: 2.0, high: 12.0, wide: 1.5, trunk: 0.2 }), faces(Form::Crown { low: 2.0, high: 7.0, wide: 2.5, trunk: 0.2 }));
        let block = faces(Form::Block { half: [2.0, 3.0], turn: 0.4, high: 4.0 });
        assert!(cone > 8 && round > cone && block >= 6, "faces seen: a cone {cone}, a round crown {round}, a box {block}");
    }
}
