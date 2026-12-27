//! The land graded to its great rivers (docs/rust-plan/25-erosion/03-the-steps.md, ER1): a river cuts from its mouth up, and in time the land on both its
//! sides comes down to it. A continent's heights come from rules that know no river; this brings them down to theirs, once its water is told.

use base::sums::{self, smooth};

use super::valleys::{THETA, fall_of, relief_of};
use super::water::Water;
use super::ways::{Grid, beside};
use super::wear_of;

/// How long quiet land has had to come down, years.
const YEARS: f64 = 100e6;
/// How mountainous land is from where it comes down in full to where it keeps its height: a range that rises is held up as fast as it wears, and an old one
/// is drawn as low as its age has left it (`belts.rs`).
const HELD: [f64; 2] = [0.05, 0.35];
/// Its foot is held with it, so much less a cell further off (some 100 km), over so many cells: a plain rises to its range, and the range's rivers do not find
/// the land under them gone at once.
const FOOT: (f32, usize) = (0.3, 3);
/// How fast a cut travels up a river, m^0.1 a year, from what it drains to the power `THETA`.
const TRAVELS: f64 = 2e-6;
/// The runoff that gives the whole of it, m a year; land dry today, this share of it: over so many years it had its wet ages too.
const RUNS_OFF: f64 = 0.3;
const DRY: f64 = 0.3;
/// Of what its rock wore over those years, what its height keeps lost: the rest rose again under it, lighter.
const LOST: f64 = 1.0 / 6.0;
/// It loses so much of its height at the most (`rules/tile.wgsl` `laidAt`, the same), and stands so much over its sea at the least, m.
pub const MOST: f64 = 0.75;
const LEAST: f64 = 1.0;

/// What it is graded from: each cell's ground, m over its sea, how mountainous, whether its rivers' rock settled there (1) and whether a canyon runs there;
/// whether its ranges are young.
pub struct GradeFacts<'a> {
    pub grid: &'a Grid,
    pub radius_km: f64,
    pub ground: &'a [f32],
    pub mountains: &'a [f32],
    pub raised: &'a [f32],
    pub canyon: &'a [u8],
    pub young: bool,
}

/// How far each cell's land comes down, whole metres. Its rivers go where they went: none ends under the one it runs into, none under the lake beside it.
pub fn graded_of(w: &Water, f: &GradeFacts<'_>) -> Vec<f32> {
    let n = f.ground.len();
    if w.runoff.iter().all(|r| *r <= 0.0) {
        return vec![0.0; n];
    }
    let around = |c: usize| beside(&f.grid.neighbours, c);
    let mut least = vec![LEAST; n];
    for (c, level) in (0..n).filter_map(|c| w.lake_of(c).map(|l| (c, l.level))) {
        around(c).for_each(|b| least[b] = least[b].max(level));
    }
    // (A canyon's land was raised lately: neither it nor what lies round it has come down.)
    let still = |c: usize| f.raised[c] > 0.0 || w.lake_of(c).is_some() || f.canyon[c] != 0 || around(c).any(|b| f.canyon[b] != 0);
    let mut held = f.mountains.to_vec();
    for _ in 0..FOOT.1 {
        held = (0..n).map(|c| around(c).fold(held[c], |most, b| most.max(held[b] - FOOT.0))).collect();
    }
    let (mut line, mut far, mut down) = (vec![0.0; n], vec![0.0; n], vec![0.0f32; n]);
    for c in w.order.iter().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
        let (ground, mountains) = (f64::from(f.ground[c]), f64::from(f.mountains[c]));
        let drains = f64::from(w.drains[c]).max(1.0) * 1e6;
        let (to, half) = w.next(c).map_or_else(|| (usize::try_from(w.into[c]).ok(), 0.5), |d| (Some(d), 1.0));
        let long = to.map_or(0.0, |d| half * f.grid.angle(c, d) * f.radius_km * 1000.0);
        let (base, came) = w.next(c).map_or((0.0, 0.0), |d| (line[d], far[d]));
        // Its river's falling line, from its mouth up; how far a cut has to travel to it.
        line[c] = w.lake_of(c).map_or(base + fall_of(mountains, f.young, drains) * long, |l| l.level);
        far[c] = came + long / sums::pow(drains, THETA);
        if still(c) {
            continue;
        }
        let wet = DRY + (1.0 - DRY) * (f64::from(w.runoff[c]) / RUNS_OFF).min(1.0);
        let reach = TRAVELS * YEARS * wet;
        let had = smooth(reach, 0.5 * reach, far[c]) * smooth(HELD[1], HELD[0], f64::from(held[c]));
        let over = ground - line[c] - relief_of(mountains) / 2.0;
        let most = (LOST * wet * wear_of(mountains, f.young) * YEARS / 1000.0).min(MOST * ground);
        let next = w.next(c).map_or(0.0, |d| f64::from(f.ground[d]) - f64::from(down[d]));
        let lowest = least[c].max(next);
        down[c] = (had * over).min(most).min(ground - lowest).floor().max(0.0) as f32;
    }
    down
}
