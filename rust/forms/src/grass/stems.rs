//! A far card's picture's blades (`paint`), by its kind's genes: its rows of tufts from the farthest, the highest in it, to the nearest, along its
//! foot; where each tuft stands by its kind's habit; each blade's height, width, lean and droop, a seed stem here and there, a dead one. Shares of
//! the picture.
use base::stream::Stream;
use base::sums::{round, sin_cos, sqrt};

use super::genes::{Grass, Habit, Head, Section};
use super::paint::Kind;

/// Blades a tuft; how much higher than a tuft's mean blade its highest is; how much taller a seed stem is; the highest a head reaches, of the
/// picture's height (never cut off at its top).
const BLADES: usize = 6;
const OVER: f64 = 1.35;
const STEM_OVER: f64 = 1.4;
pub(super) const TOP: f64 = 0.96;
/// Half a bunch's width, m (today's); a row's bunches in a picture of one row, fewer the more rows (over their root: one in each row of eight,
/// where today's three were shared by all eight).
const BUNCH: f64 = 0.06;
const BUNCHES: usize = 3;
/// The height a blade's lean is reckoned on, of its kind's: today's meadow leaned by 0.24 m of its 0.32.
const LEAN_ON: f64 = 0.75;
/// A blade's length (m) under which a flat one droops no more than today's did: past it the tip falls as its length cubed over its stiffness.
const DROOPS: f64 = 0.4;
/// A head's awns: how far out of it they reach, of its blade's half width, at the most.
pub(super) const AWNS: f64 = 1.4;
/// How much narrower a flat blade is where it begins to taper to its tip, were that at its tip.
const GRADUAL: f64 = 0.4;

/// What a blade in a picture is: a leaf, a dead one (straw), a seed stem with its head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sort {
    Leaf,
    Dead,
    Seed,
    DeadSeed,
}
/// How far a seed stem leans, of what a leaf does: a stalk is stiff (as near: grass/blade_corners.wgsl `STEM_STIFF_`). As far as one, a field of tall grass had its
/// ears lying every way, like leaves fallen on it (World 27, 2026-12-25).
const STEM_STIFF: f64 = 0.6;
/// A blade in a picture: where its foot stands, how high, how tall, half its width (its turn not yet counted), how far its tip leans (shares of
/// the picture); how much it droops (0 to 1); its brightness; its turn's sine and cosine; which side its head's spikes are on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stem {
    pub(super) at: f64,
    pub(super) foot: f64,
    pub(super) tall: f64,
    pub(super) half: f64,
    pub(super) lean: f64,
    pub(super) droop: f64,
    pub(super) shade: f64,
    pub(super) turn: (f64, f64),
    pub(super) side: f64,
    pub(super) sort: Sort,
}

/// How a kind's blades are drawn, from its genes: the least share of their width they show edge-on (1, as a bristle's or a rush's, whichever
/// way they face); over what share of their length they narrow (its inverse), how much narrower they are where they begin to (a flat blade
/// narrows a little all along, then to its tip); their twist, radians from foot to tip; how much narrower than `wide` they are drawn; how soft
/// (a flat one's 1); how many of a tuft's blades show, whole and the share of one more; its heads, how far they reach out (of a blade's half
/// width, awns with them), how many fingers, how awned.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub(super) edge: f64,
    pub(super) narrows: f64,
    pub(super) along: f64,
    pub(super) twist: f64,
    width: f64,
    soft: f64,
    shown: (f64, f64),
    pub(super) head: Head,
    pub(super) reach: f64,
    pub(super) fingers: usize,
    pub(super) awns: f64,
}
/// Where up a seed stem its head begins, and how far it reaches out of it (of its blade's half width), by its form (`Head`'s order).
/// (A plume's was half of it and a third wider: nearly a metre long on a tall kind, half a metre near; a field of them white from afar, World 27.)
pub(super) const HEAD_FROM: [f64; 10] = [1.0, 0.7, 0.7, 0.76, 0.8, 0.62, 0.65, 0.8, 0.7, 0.84];
const HEAD_REACH: [f64; 10] = [0.35, 2.6, 1.5, 1.1, 2.1, 2.5, 2.4, 1.3, 2.7, 2.6];

impl Shape {
    /// `own`: the kind's own draws (how many fingers its heads have).
    pub(super) fn of(g: &Grass, own: &mut Stream) -> Shape {
        // (Flat blades foreshortened to a fifth edge-on, a keel's fold, a sedge's three edges a little less, each narrowing a little all
        // along and then over its last `taper`; rolled ones a bristle as wide whichever way, half as wide as unrolled and even to their pointed
        // tip; a rush's round stem the same at its full width.)
        let taper = g.taper.max(0.05);
        let (edge, (narrows, gradual), width, soft) = match g.section {
            Section::Flat => (0.2, (taper, GRADUAL), 1.0, 1.0),
            Section::Keeled => (0.45, (taper, GRADUAL), 1.0, 0.5),
            Section::ThreeEdged => (0.6, (taper, GRADUAL), 1.0, 0.35),
            Section::Rolled => (1.0, (0.25, 0.0), 0.5, 0.4),
            Section::Round => (1.0, (0.3, 0.0), 1.0, 0.15),
        };
        let fingers = 2 + (own.share() * 5.0) as usize;
        Shape {
            edge,
            narrows: (1.0 - gradual * (1.0 - narrows)) / narrows,
            along: gradual,
            twist: 2.0 * core::f64::consts::PI * g.twist,
            width,
            soft,
            shown: (g.shown.floor(), g.shown - g.shown.floor()),
            head: g.head,
            reach: HEAD_REACH[g.head as usize] + AWNS * g.awns,
            fingers: fingers.min(6),
            awns: g.awns,
        }
    }
}

/// By habit (bunch, sod, mat, cushion): how much wider its blades are drawn (a mat as dense as its leaves overlap, not by more of them, which
/// cost); how far a tuft's blades stand apart; how much more they lean; whether its tufts are spread evenly.
const HABITS: [([f64; 3], bool); 4] = [([1.0, 1.0, 1.0], false), ([1.0, 1.0, 1.0], true), ([1.5, 2.5, 1.6], true), ([1.25, 0.6, 0.6], false)];

/// A picture's blades, those behind first: its rows from the farthest, the highest in it, to the nearest, along its foot; by its kind's genes.
/// `random`: where things stand in it, its own; `own`: which its blades are, its own too.
pub(super) fn stems_of(random: &mut Stream, own: &mut Stream, k: &Kind, g: &Grass, shape: &Shape) -> Vec<Stem> {
    let ([dense, apart, leans], even) = HABITS[g.habit as usize];
    let (cushion, mat) = (g.habit == Habit::Cushion, g.habit == Habit::Mat);
    let many = (round(k.tufts * g.thick.clamp(0.5, 1.3)) as usize).max(1);
    // (A cushion's tufts tighter than a bunch's.)
    let bunch = BUNCH * if cushion { 0.7 } else { 1.0 };
    let mut all = Vec::with_capacity(k.rows * many * BLADES);
    for back in 0..k.rows {
        let row = (k.rows - 1 - back) as f64;
        let bunches = [own.share(), own.share(), own.share()];
        let first = all.len();
        let ours = (round(BUNCHES as f64 / sqrt(k.rows as f64)) as usize).clamp(1, BUNCHES);
        for i in 0..many {
            // (Where it happens to be, a sod's spread evenly; a share of them gathered in bunches; each tuft its own brightness.)
            let loose = random.share();
            let loose = if even { (i as f64 + loose) / many as f64 } else { loose };
            let (centre, middle) = if own.share() < g.clumps {
                let c = bunches[((own.share() * ours as f64) as usize).min(ours - 1)];
                (c, c + 2.0 * bunch * (own.share() - 0.5) / k.across)
            } else {
                (loose, loose)
            };
            let shade = 1.0 + k.apart * (random.share() - 0.5);
            let foot = if k.rows > 1 { ((1.0 - k.blade) * (row + if row > 0.0 { 0.8 * (random.share() - 0.5) } else { 0.4 * random.share() })) / (k.rows - 1) as f64 } else { 0.0 };
            // (A cushion a dome: lower the farther from its middle.)
            let dome = if cushion { 1.0 - 0.45 * (((middle - centre) * k.across / bunch).powi(2)).min(1.0) } else { 1.0 };
            let tuft = Tuft { middle, centre, shade, foot, dome };
            for b in 0..BLADES {
                if let Some(s) = blade(random, own, (k, g, shape), &tuft, (b, mat, [dense, apart, leans])) {
                    all.push(s);
                }
            }
        }
        all[first..].sort_by(|a, b| b.tall.total_cmp(&a.tall));
    }
    all
}

/// A tuft in a picture: its middle, its bunch's (its own where it is in none), its brightness, its foot's height, how much of its height its dome
/// leaves it.
struct Tuft {
    middle: f64,
    centre: f64,
    shade: f64,
    foot: f64,
    dome: f64,
}
/// A tuft's `b`th blade, if it shows: any way round, as wide as its kind's, leaning the way it faces (a cushion's out from its middle), its
/// height, its brightness.
fn blade(random: &mut Stream, own: &mut Stream, (k, g, shape): (&Kind, &Grass, &Shape), t: &Tuft, (b, mat, [dense, apart, leans]): (usize, bool, [f64; 3])) -> Option<Stem> {
    let turn = 2.0 * core::f64::consts::PI * random.share();
    let [high, bend, wide, at, shade] = [random.share(), random.share(), random.share(), random.share(), random.share()];
    let (seed, dead) = (g.head != Head::None && own.share() < g.heads, own.share() < g.dead);
    // (As many of its six as show, the last by its share.)
    let (whole, part) = shape.shown;
    if b as f64 >= whole + 1.0 || (b as f64 >= whole && own.share() >= part) {
        return None;
    }
    let high = if mat { 0.85 + 0.3 * high } else { 0.65 + 0.7 * high } * if seed { STEM_OVER } else { 1.0 } * t.dome;
    let bends = ((0.25 + 0.5 * bend) * g.lean * leans * if seed { STEM_STIFF } else { 1.0 }).min(1.0);
    let (sin, cos) = sin_cos(turn);
    // (Long soft blades droop: by their length cubed over their stiffness, as gravity bends them; seed stems stand.)
    let droop = if seed { 0.0 } else { (((g.tall * high / DROOPS).powi(3) - 1.0).max(0.0) * shape.soft).min(1.0) };
    let mut half = ((0.011 + 0.007 * wide) * 1.15 * k.wider * g.wide * shape.width * dense) / k.across;
    if dead {
        // (Rolled when dry, half as wide.)
        half *= 1.0 - 0.5 * g.rolls;
    }
    let jitter = (0.11 * sqrt(k.wider) * apart * (at - 0.5)) / k.across;
    let cos = if g.habit == Habit::Cushion { cos.abs() * (t.middle + jitter - t.centre).signum() } else { cos };
    // (Never over the picture's sides, its head and awns with it: a head 0.45 of the picture's width at the most each way, a lean no more than
    // leaves it room.)
    let widest = if seed { shape.reach } else { 1.0 };
    let half = half.min(0.45 / widest);
    let reach = half * widest;
    let lean = ((cos * bends * high * LEAN_ON * g.tall * (1.0 + 0.5 * droop)) / k.across).clamp(2.0 * reach - 1.0, 1.0 - 2.0 * reach);
    let at = (1.0 - reach - lean.max(0.0)).min((reach - lean.min(0.0)).max(t.middle + jitter));
    // (A seed stem's head never cut off at the picture's top.)
    let tall = (((k.blade * high) / OVER) * (1.0 - 0.22 * bends * bends)).min(TOP);
    let sort = match (seed, dead) {
        (true, false) => Sort::Seed,
        (true, true) => Sort::DeadSeed,
        (false, true) => Sort::Dead,
        (false, false) => Sort::Leaf,
    };
    let top = if seed { TOP } else { 1.0 };
    Some(Stem { at: at.clamp(0.0, 1.0), foot: t.foot.max(0.0).min(top - tall), tall, half, lean, droop, shade: t.shade * (0.94 + 0.12 * shade), turn: (sin, cos), side: if cos < 0.0 { -1.0 } else { 1.0 }, sort })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grass::GRASSES;
    use crate::grass::paint::KINDS;

    /// Every head form, awned, on every kind of picture: no blade nor head over the picture's sides, none over its top, heads under `TOP`.
    #[test]
    fn nothing_over_a_picture_s_sides_nor_top() {
        let heads = [Head::OpenPanicle, Head::TightPanicle, Head::Spike, Head::Fingers, Head::OneSided, Head::Plume, Head::SedgeSpike, Head::RushCluster, Head::Cotton];
        for (n, head) in heads.into_iter().enumerate() {
            for habit in [Habit::Bunch, Habit::Sod, Habit::Mat, Habit::Cushion] {
                let g = Grass { head, habit, heads: 0.2, awns: 1.0, wide: 2.0, lean: 1.8, ..GRASSES[5].genes(n as u32) };
                let shape = Shape::of(&g, &mut Stream::new(g.seed, 6012));
                for (r, k) in KINDS.iter().enumerate() {
                    let seed = 7 * g.seed + r as u32;
                    let stems = stems_of(&mut Stream::new(seed, 6010), &mut Stream::new(seed, 6011), k, &g, &shape);
                    for s in &stems {
                        let reach = s.half * if matches!(s.sort, Sort::Seed | Sort::DeadSeed) { shape.reach } else { 1.0 };
                        let (lo, hi) = (s.at - reach + s.lean.min(0.0), s.at + reach + s.lean.max(0.0));
                        assert!(lo >= -1e-9 && hi <= 1.0 + 1e-9, "{head:?} {habit:?} ring {r}: from {lo} to {hi}");
                        let top = if matches!(s.sort, Sort::Seed | Sort::DeadSeed) { TOP } else { 1.0 };
                        assert!(s.foot >= 0.0 && s.foot + s.tall <= top + 1e-9, "{head:?} {habit:?} ring {r}: up to {}", s.foot + s.tall);
                    }
                }
            }
        }
    }
}
