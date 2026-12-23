//! How many stones of each size lie on so much ground (docs/plant-maker-plan/06, "How many, by size"): under cliffs a power of their size; on stony
//! deserts, on Mars and round craters Golombek's law ([F188]); by rivers and on shores about a middle size. From a law, how many a hectare the small
//! things' cells and the big ones' hold of a kind, and how big each is by its own number: its floors, and its caps where the law asks for more.
use base::sums::{exp, log, power, sqrt};
use core::f64::consts::PI;

/// The smallest stone that is a thing of its own, m: under it stones are the ground's (LOOK_RULES l.38: no pebbles as things).
pub const FLOOR: f64 = 0.3;
/// Where the big things' cells take over from the small ones', m.
pub const BIG: f64 = 0.6;
/// The most a hectare on the small cells (some 5,100 a hectare) and on the big ones (some 320).
pub const CAPS: [f64; 2] = [4000.0, 250.0];

/// How many stones over a size, a hectare.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Law {
    /// Golombek's: the share of ground under stones over D m is k e^(-q D), q = 1.79 + 0.152 / k.
    Ground { k: f64 },
    /// So many over 1 m, the number over D as D^-b.
    Power { many: f64, b: f64 },
    /// So many in all, about a middle size, the logarithm of it spread so.
    Middle { many: f64, size: f64, spread: f64 },
}
impl Law {
    /// How many over `d` m, a hectare.
    pub fn over(self, d: f64) -> f64 {
        match self {
            Law::Ground { k } => {
                let q = 1.79 + 0.152 / k;
                // (Each covers a disc of its size: the ground covered by those between two sizes, over a disc's, summed by the logarithm of the size.)
                let (steps, far) = (240, d.max(6.0 / q) * 8.0);
                let by = log(far / d) / f64::from(steps);
                let sum: f64 = (0..steps).map(|i| d * exp((f64::from(i) + 0.5) * by)).map(|x| k * q * exp(-q * x) * 4.0 / (PI * x * x) * x * by).sum();
                1e4 * sum
            }
            Law::Power { many, b } => many * power(d, -b),
            Law::Middle { many, size, spread } => many * normal(log(size / d) / spread),
        }
    }
    /// The size so many a hectare are over, m, within these two.
    fn size_of(self, many: f64, [lo, hi]: [f64; 2]) -> f64 {
        let (mut a, mut b) = (lo, hi);
        for _ in 0..40 {
            let d = sqrt(a * b);
            if self.over(d) > many { a = d } else { b = d }
        }
        sqrt(a * b)
    }
}
/// A normal law's share under x (Abramowitz and Stegun's 26.2.17).
fn normal(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let tail = 0.398_942_3 * exp(-x * x / 2.0) * t * (0.319_381_5 + t * (-0.356_563_8 + t * (1.781_477_9 + t * (-1.821_256 + t * 1.330_274_4))));
    if x > 0.0 { 1.0 - tail } else { tail }
}

/// The shares of a kind's own numbers its sizes are kept at, on each lattice (`Lot::at`).
pub const KNOTS: [f64; 4] = [0.4, 0.7, 0.9, 0.98];
/// What lies of a kind on one of the lattices: how many a hectare; from which size to which, m; its sizes where `KNOTS` of them are smaller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub many: f64,
    pub from: f64,
    pub to: f64,
    pub at: [f64; 4],
}
/// What of a law lies on the small cells and on the big ones, within the kind's own sizes: under the caps each as the law has it; over them the floor
/// raised until as many as the cap are left. None: none of it there.
pub fn lots(law: Law, [least, most]: [f64; 2]) -> [Option<Lot>; 2] {
    let lot = |[lo, hi]: [f64; 2], cap: f64| {
        if hi <= lo * 1.001 {
            return None;
        }
        let past = law.over(hi);
        let from = if law.over(lo) - past > cap { law.size_of(cap + past, [lo, hi]) } else { lo };
        let many = law.over(from) - past;
        // (By their own number: the first share of them the smallest.)
        let at = KNOTS.map(|k| law.size_of(past + (1.0 - k) * many, [from, hi]));
        (many > 0.01).then_some(Lot { many, from, to: hi, at })
    };
    let big = lot([BIG.max(least), most], CAPS[1]);
    // (The small ones up to where the big ones begin, or are no more.)
    let small = lot([FLOOR.max(least), big.map_or(most.min(BIG), |b| b.from.min(1.1))], CAPS[0]);
    [small, big]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Golombek's law as worked out for the plan (docs/plant-maker-plan/13, "How many"): at each k how many over 0.3, 0.6 and 1 m a hectare; the
    /// floors where the caps are reached, and as many as the caps then.
    #[test]
    fn a_law_lies_as_the_plan_has_it() {
        for (k, over, floors) in [(0.05, [804.0, 62.0, 4.0], [0.3, 0.6]), (0.1, [2108.0, 268.0, 31.0], [0.3, 0.61]), (0.2, [4590.0, 759.0, 121.0], [0.31, 0.83]), (0.4, [9363.0, 1771.0, 333.0], [0.43, 1.08])] {
            let law = Law::Ground { k };
            for (d, n) in [0.3, 0.6, 1.0].into_iter().zip(over) {
                assert!((law.over(d) - n).abs() <= 0.02 * n + 1.0, "k {k} over {d}: {} for {n}", law.over(d));
            }
            let [small, big] = lots(law, [0.1, 12.0]).map(|l| l.unwrap_or(Lot { many: 0.0, from: 0.0, to: 0.0, at: [0.0; 4] }));
            assert!((small.from - floors[0]).abs() < 0.03 && (big.from - floors[1]).abs() < 0.03, "k {k}: {small:?} {big:?}");
            assert!(small.many <= CAPS[0] * 1.001 && big.many <= CAPS[1] * 1.001);
            assert!([small, big].iter().all(|l| l.from <= l.at[0] && l.at.windows(2).all(|w| w[0] < w[1]) && l.at[3] < l.to));
        }
    }
}
