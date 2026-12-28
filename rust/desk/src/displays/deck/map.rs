//! A ship's inside seen straight from above, cut open under its ceilings, its nose to the right (docs/rust-plan/16-flying-better/08-engineering.md; the owner, 2026-12-28: "Can we use the actual
//! model of the interior of the ships, simplifief or made to loo "holographic" ... keep it to a top-down view"): its own model, drawn as light in a picture of its own (`draw::cutaway`), laid here;
//! over it its lamps, its doors, its headlight, one's seat, what is in hand in gold. What of it a click takes in hand.
use draw::cutaway::{Block, HIGH};
use sim::craft::plan::{LAMPS, Plan};

use super::super::hand::{Hand, Look, P2, mix, soft};
use super::{Deck, DOORS, HEAD, LIGHTS, ROWS, Row};

type V3 = [f64; 3];
/// So near a lamp or a door a click takes it in hand, points.
const NEAR: f64 = 34.0;
/// Its picture is laid in so many pieces across and down, each corner of theirs where the sheet has it.
const PIECES: [usize; 2] = [6, 3];
/// Its lamps are drawn so high over the floor.
const LAID: f64 = 1.3;
/// So much over the sheet's own fineness its picture is, at the most so wide, px.
const FINEST: f64 = 2048.0;

/// How it is seen: the middle of it (along the ship, across it) and half of what is seen, m; where it is laid; -1 where the sheet is turned about, which it is not.
#[derive(Clone, Copy, Debug)]
pub struct View {
    mid: P2,
    half: P2,
    at: [f64; 4],
    side: f64,
}
impl View {
    /// Of a ship, on a map so wide and so high once open, laid there now.
    pub fn of(plan: &Plan, [w, h]: P2, at: [f64; 4], side: f64) -> View {
        let [lo, hi] = plan.spans;
        let wide = (hi[1] - lo[1]).max((hi[0] - lo[0]) * w / h);
        View { mid: [0.5 * (lo[1] + hi[1]), 0.5 * (lo[0] + hi[0])], half: [0.5 * wide, 0.5 * wide * h / w], at, side }
    }
    /// Where a place of the ship is on the sheet (port, over its floor, nose; m); how many points a metre is there.
    fn on(&self, [x, y, z]: V3) -> (P2, f64) {
        let ([x0, y0, x1, y1], near) = (self.at, HIGH / (HIGH - y));
        let k = [0.5 * (x1 - x0) / self.half[0] * near, 0.5 * (y1 - y0) / self.half[1] * near];
        ([0.5 * (x0 + x1) + self.side * k[0] * (z - self.mid[0]), 0.5 * (y0 + y1) - k[1] * (x - self.mid[1])], k[0])
    }
    /// Its lamps, its doors and its headlight, each by its row and where it is.
    fn all(&self, d: &Deck, each: &mut dyn FnMut(usize, P2)) {
        let Some(n) = d.now else { return };
        for (k, g) in n.plan.groups.iter().enumerate() {
            let row = ROWS.iter().position(|r| *r == Row::Group(k)).unwrap_or(LIGHTS);
            g.glows.iter().for_each(|q| each(row, self.on([q[0], LAID, q[1]]).0));
        }
        for k in 0..2 {
            let row = ROWS.iter().position(|r| *r == Row::Door(k)).unwrap_or(DOORS);
            each(row, self.door(d, k).0);
        }
        each(HEAD, self.on(n.plan.head.0).0);
    }
    /// The row of the one nearest to a place of the sheet, near enough.
    pub fn near(&self, d: &Deck, p: P2) -> Option<usize> {
        let mut best = (NEAR, None);
        self.all(d, &mut |row, q| {
            let far = (q[0] - p[0]).hypot(q[1] - p[1]);
            if far < best.0 {
                best = (far, Some(row));
            }
        });
        best.1
    }
    /// A door as it is now: its middle, half how wide it is along the ship and across it, points.
    fn door(&self, d: &Deck, k: usize) -> (P2, P2) {
        let Some(n) = d.now else { return ([0.0; 2], [0.0; 2]) };
        let (way, v) = (&n.plan.doors[k], soft(n.doors[k].at));
        let at = core::array::from_fn(|i| mix(way.shut.0[i], way.open.0[i], v));
        let half: P2 = core::array::from_fn(|i| mix(way.shut.1[i], way.open.1[i], v));
        let (q, metre) = self.on(at);
        (q, [half[1] * metre, half[0] * metre])
    }

    /// It, as much of it as the hand lays: its picture, then its marks once it has formed.
    pub fn lay(&self, h: &mut Hand<'_>, d: &Deck) {
        let Some(n) = d.now.filter(|_| d.drawn) else { return };
        let [x0, y0, x1, y1] = self.at;
        let p = |i: usize, j: usize| {
            let [u, v] = [i as f64 / PIECES[0] as f64, j as f64 / PIECES[1] as f64];
            [if self.side > 0.0 { mix(x0, x1, u) } else { mix(x1, x0, u) }, mix(y0, y1, v)]
        };
        for (i, j) in (0..PIECES[0]).flat_map(|i| (0..PIECES[1]).map(move |j| (i, j))) {
            if let [Some(a), Some(b), Some(c), Some(e)] = [p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)].map(|q| h.on(q)) {
                h.p.cutaway([a, b, c, e], [i, j], PIECES, h.a as f32);
            }
        }
        h.alpha(soft(4.0 * forms(d) - 3.0), |h| {
            self.headlight(h, d, n.plan);
            for (k, g) in n.plan.groups.iter().enumerate() {
                let (v, c, mine) = (n.levels[k], d.style.tints[g.tint as usize], d.holds(Row::Group(k)) || d.holds(Row::Lights));
                for &[x, z, a, b] in g.glows {
                    let (q, metre) = self.on([x, LAID, z]);
                    let (a, b) = (a * metre, b * metre);
                    let shape = rounded(q, b.max(3.0), a.max(3.0), a.min(b).clamp(3.0, 4.0));
                    if v > 0.01 {
                        h.shape(&shape, c, ((if a.min(b) > 0.15 * metre { 0.20 } else { 0.7 }) * v, 14.0 * v));
                    }
                    let look = if mine { Look::of(d.style.pick, 2.0).op(d.beats()).glow(8.0) } else { Look::of(if v > 0.02 { c } else { d.style.line }, 1.0).op(0.45 + 0.4 * v).glow(2.0) };
                    h.round(&shape, &look);
                }
            }
            for k in (0..2).filter(|k| d.holds(Row::Door(*k)) || d.holds(Row::Doors)) {
                let (q, half) = self.door(d, k);
                corners(h, d, q, [half[0] + 7.0, half[1] + 7.0]);
            }
            let ([x, y], _) = self.on([n.you[0], 1.0, n.you[1]]);
            let s = self.side;
            h.shape(&[[x + 6.0 * s, y], [x - 4.0 * s, y - 4.5], [x - 1.5 * s, y], [x - 4.0 * s, y + 4.5]], [1.0; 3], (0.95, 6.0));
        });
    }
    /// Its headlight: the strip itself, across its nose (what it throws is in the picture).
    fn headlight(&self, h: &mut Hand<'_>, d: &Deck, plan: &Plan) {
        let (a, mine) = (d.head(), d.holds(Row::Head));
        let (q, metre) = self.on(plan.head.0);
        let half = (plan.head.1 * metre).max(4.0);
        let shape = rounded(q, 2.6, half, 2.6);
        const LIT: [f32; 3] = [1.0, 0.965, 0.886];
        if a > 0.01 {
            h.shape(&shape, LIT, (0.95 * a, 18.0 * a));
        }
        let c = if mine {
            d.style.pick
        } else if a > 0.1 {
            LIT
        } else {
            d.style.line
        };
        h.round(&shape, &Look::of(c, if mine { 1.8 } else { 1.1 }).op(0.65 + 0.35 * a).glow(3.0));
        if mine {
            corners(h, d, q, [11.0, half + 8.0]);
        }
    }
}
/// How much of it has formed.
fn forms(d: &Deck) -> f64 {
    ((d.out() - 0.25) / 0.75).clamp(0.0, 1.0)
}
/// A box about a place, half so wide and so high, its corners rounded.
fn rounded([x, y]: P2, a: f64, b: f64, r: f64) -> [P2; 12] {
    const SIDES: [P2; 4] = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    core::array::from_fn(|k| {
        let ([sx, sy], (s, c)) = (SIDES[k / 3], ((k / 3) as f64 + (k % 3) as f64 * 0.5).mul_add(core::f64::consts::FRAC_PI_2, 0.0).sin_cos());
        [x + sx * (a - r) + r * c, y + sy * (b - r) + r * s]
    })
}
/// The four corners round what is in hand, so far from it each way.
fn corners(h: &mut Hand<'_>, d: &Deck, [x, y]: P2, [a, b]: P2) {
    let n = (0.6 * a).min(0.6 * b).min(7.0);
    for [u, v] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        h.line(&[[x + u * (a - n), y + v * b], [x + u * a, y + v * b], [x + u * a, y + v * (b - n)]], &Look::of(d.style.pick, 1.8).op(d.beats()).glow(5.0));
    }
}
/// What its picture is told (`draw::cutaway`), and how large it is, px, a point so many of them.
pub fn told(d: &Deck, unit: f64) -> Option<(Block, [u32; 2])> {
    let (n, st) = (d.now.filter(|_| d.out() > 0.2)?, d.style);
    let v = View::of(n.plan, d.full, [0.0, 0.0, 1.0, 1.0], 1.0);
    let fine = unit.clamp(1.0, FINEST / d.full[0]);
    let four = |c: [f32; 3], w: f64| [c[0], c[1], c[2], w as f32];
    let f = |v: [f64; 4]| v.map(|v| v as f32);
    let door = |k: usize| {
        let mine = d.holds(Row::Door(k)) || d.holds(Row::Doors);
        f([if n.doors[k].waits { 1.0 } else { 0.0 }, n.doors[k].at, if mine { 1.0 } else { 0.0 }, 0.0])
    };
    let (mut lamps, mut tints) = ([[0.0; 4]; LAMPS], [[0.0, 0.0, 0.0, 1.0]; LAMPS]);
    let all = n.plan.groups.iter().zip(n.levels).flat_map(|(g, on)| g.lamps.iter().map(move |l| (l, on, g.tint)));
    for ((lamp, tint), (l, on, of)) in lamps.iter_mut().zip(&mut tints).zip(all) {
        *lamp = f([l.at[0], l.at[1], l.at[2], on * l.bright / l.falls]);
        *tint = four(st.tints[of as usize], l.soft / l.falls);
    }
    let block = Block {
        see: f([v.mid[0], v.mid[1], 1.0 / v.half[0], 1.0 / v.half[1]]),
        how: f([n.plan.floor, n.plan.cut, n.plan.wide, forms(d)]),
        line: four(st.line, d.whole()),
        pick: four(st.pick, if n.power { 1.0 } else { 0.35 }),
        open: four(st.open, 0.0),
        wrong: four(st.wrong, 0.0),
        beam: four(st.tints[0], d.head()),
        wall: f([n.plan.wall[0], n.plan.wall[1], n.doors[1].at, 0.0]),
        head: f([n.plan.head.0[2], n.plan.head.1, 0.0, 0.0]),
        // (As its parts are told: the door between its rooms, then its hatch.)
        doors: [door(1), door(0)],
        lamps,
        tints,
    };
    Some((block, d.full.map(|v| (v * fine).round() as u32)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::craft::ALL;

    /// Where the HUD puts a mark is where the card draws what stands there (`cut_corners.wgsl`): on both ships, low and high, in all their length.
    #[test]
    fn the_marks_are_where_the_card_draws() {
        for craft in ALL {
            let v = View::of(&craft.spec().plan, [900.0, 340.0], [100.0, 50.0, 1000.0, 390.0], 1.0);
            for at in [[0.0, 0.0, 0.0], [0.8, 1.7, 2.4], [-1.1, 0.4, -3.0]] {
                let off = HIGH - at[1];
                let card = [(at[2] - v.mid[0]) / v.half[0] * HIGH / off, (at[0] - v.mid[1]) / v.half[1] * HIGH / off];
                let ([x, y], metre) = v.on(at);
                assert!((x - (550.0 + 450.0 * card[0])).abs() < 1e-9 && (y - (220.0 - 170.0 * card[1])).abs() < 1e-9, "{craft:?}: {at:?}");
                // (As large along it as across it.)
                let ([_, over], _) = v.on([at[0] + 1.0, at[1], at[2]]);
                assert!(((y - over) - metre).abs() < 1e-9);
            }
            // (Every lamp, each door and its headlight are on it.)
            let [lo, hi] = craft.spec().plan.spans;
            assert!(craft.spec().plan.groups.iter().flat_map(|g| g.glows).all(|g| g[0] > lo[0] && g[0] < hi[0] && g[1] > lo[1] && g[1] < hi[1]), "{craft:?}");
        }
    }
}
