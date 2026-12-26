// A species' year where it stands: when its buds open, its leaves turn and fall, by the warmth and the water at its foot, not a date; whether it sheds them at
// all, by what its year asks. Worked out once a species and a place.
use std::f64::consts::PI;

use base::sums::{cos, sin};
use serde::{Deserialize, Serialize};

use crate::place::{Four, TreePlace, clamp, within};

/// A year is lived in so many steps, whatever its length.
pub const STEPS: usize = 96;
/// A step, in days of the Earth's year.
const DAYS: f64 = 365.0 / STEPS as f64;
/// What a ground holds for roots, m.
const HOLDS: f64 = 0.15;
pub type Steps = [f64; STEPS];

/// A smooth year through its four moments, step by step, from its spring's equinox.
pub fn through(v: &Four) -> Steps {
    let mean = (v[0] + v[1] + v[2] + v[3]) / 4.0;
    std::array::from_fn(|k| {
        let a = 2.0 * PI * (k as f64 / STEPS as f64 - 0.25);
        mean + ((v[0] - v[2]) / 2.0) * cos(a) + ((v[1] - v[3]) / 2.0) * sin(a) + ((v[0] - v[1] + v[2] - v[3]) / 4.0) * cos(2.0 * a)
    })
}

/// A place's year: its warmth, °C, and how full of water its ground is (0 to 1), step by step.
pub struct YearHere {
    warmth: Steps,
    water: Steps,
}
/// What a place's year asks of leaves: its shares too cold for them, warm and wet enough to grow, dry; its coldest, °C.
#[derive(Clone, Copy, Debug)]
pub struct Asks {
    pub cold: f64,
    pub grows: f64,
    pub dry: f64,
    coldest: f64,
}
/// What a species does with its leaves: keeps them, sheds them for the cold, or for the dry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Habit {
    Keeps,
    Cold,
    Dry,
}
impl YearHere {
    pub fn of(p: &TreePlace) -> YearHere {
        let warmth = through(&p.warmth);
        let rain = through(&p.rain).map(|r| 0f64.max(r));
        // (The air dries by its warmth then: none under freezing; its year's sum the place's.)
        let pull = warmth.map(|t| 0f64.max(t + 2.0));
        let sum = pull.iter().fold(0.0, |a, b| a + b) / STEPS as f64;
        let sum = if sum == 0.0 { 1.0 } else { sum };
        let mut water = [0.0; STEPS];
        let mut w = HOLDS / 2.0;
        for k in 0..3 * STEPS {
            let i = k % STEPS;
            let dry = (p.drying * pull[i]) / sum;
            w = within(w + (rain[i] - dry * 1f64.min((2.0 * w) / HOLDS)) / STEPS as f64, 0.0, HOLDS);
            water[i] = w / HOLDS;
        }
        YearHere { warmth, water }
    }
    pub fn asks(&self) -> Asks {
        let share = |f: &dyn Fn(f64, f64) -> bool| self.warmth.iter().zip(self.water).filter(|(t, w)| f(**t, *w)).count() as f64 / STEPS as f64;
        Asks {
            cold: share(&|t, _| t < 5.0),
            grows: share(&|t, w| t > 10.0 && w > 0.2),
            dry: share(&|t, w| t >= 5.0 && w < 0.2),
            coldest: self.warmth.iter().fold(f64::INFINITY, |least, t| least.min(*t)),
        }
    }
}
impl Asks {
    pub fn of(p: &TreePlace) -> Asks {
        YearHere::of(p).asks()
    }
    /// What a plant of the ground does there, one that dies back to its root (a grass, a bracken, a soft herb): goes with nearly every bad season, a tree's draw or not.
    pub fn dies_back(&self, draw: f64) -> Habit {
        let killed = clamp((2.0 - self.coldest) / (2.0 - -5.0));
        if self.cold > 0.12 && (self.cold >= self.dry || killed > 0.5) {
            return if draw < killed.max(0.93) { Habit::Cold } else { Habit::Keeps };
        }
        if self.dry > 0.15 && draw < 0.93 { Habit::Dry } else { Habit::Keeps }
    }
    /// What a broad leaf does there, by one draw: shed for a long bad season where the good one pays for new leaves, and wherever the cold would kill them.
    pub fn habit(&self, draw: f64) -> Habit {
        let killed = clamp((2.0 - self.coldest) / (2.0 - -5.0));
        if self.cold > 0.12 && (self.cold >= self.dry || killed > 0.5) {
            let sheds = killed.max(if self.grows > 0.28 { 0.88 } else { 0.4 });
            return if draw < sheds { Habit::Cold } else { Habit::Keeps };
        }
        let sheds = if self.dry > 0.6 { 0.3 } else { 0.6 };
        if self.dry > 0.15 && draw < sheds { Habit::Dry } else { Habit::Keeps }
    }
}

/// Its leaves step by step: how many are on it, how fresh they are (1 just open), how far turned (1 wholly).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeafYear {
    pub leaves: Vec<f64>,
    pub fresh: Vec<f64>,
    pub turned: Vec<f64>,
}
impl LeafYear {
    /// `early`: a species' own pace, -1 to 1: some weeks before others or after.
    pub fn of(c: &YearHere, habit: Habit, early: f64) -> LeafYear {
        let mut out = LeafYear { leaves: vec![1.0; STEPS], fresh: vec![0.0; STEPS], turned: vec![0.0; STEPS] };
        if habit == Habit::Keeps {
            // (A little of its crown always new; most when the good season begins.)
            for k in 0..STEPS {
                let before = (k + STEPS - 8) % STEPS;
                let better = (c.warmth[k] - c.warmth[before]) / 6.0 + (c.water[k] - c.water[before]) * 2.0;
                out.fresh[k] = within(0.1 + better, 0.05, 0.7) * if c.warmth[k] > 5.0 { 1.0 } else { 0.0 };
            }
            return out;
        }
        out.shed(c, habit, early);
        out
    }
    /// Where summers are cold, less warmth opens them, and holds them.
    fn shed(&mut self, c: &YearHere, habit: Habit, early: f64) {
        let peak = c.warmth.iter().fold(f64::NEG_INFINITY, |most, t| most.max(*t));
        let base = 5f64.min(peak - 5.0);
        let before = |k: usize| c.warmth[(k + STEPS - 1) % STEPS];
        let spring = (0..STEPS).fold(0.0, |s, k| s + if c.warmth[k] > base && c.warmth[k] >= before(k) { (c.warmth[k] - base) * DAYS } else { 0.0 });
        let enough = (130.0 - 70.0 * early).min(0.4 * spring);
        let chill = (11.0 + 2.0 * early).min(base + 0.6 * (peak - base));
        let (mut leaves, mut fresh, mut turned, mut sum) = (1.0, 0.0, 0.0, 0.0);
        // (Three times round, so that its year begins as it ends.)
        for n in 0..3 * STEPS {
            let k = n % STEPS;
            let (t, w) = (c.warmth[k], c.water[k]);
            let cooling = t < before(k);
            let out = leaves > 0.02 && turned < 0.02;
            let grows = if habit == Habit::Cold {
                // Warmth since the cold's end, degree-days over its base; it turns as the days cool under some 11.
                if t < base {
                    sum = 0.0;
                } else if !cooling {
                    sum += (t - base) * DAYS;
                }
                if out { !(cooling && t < chill) } else { sum > enough && !cooling }
            } else if out {
                w > 0.16 - 0.06 * early
            } else {
                w > 0.34 - 0.08 * early
            };
            if grows {
                if leaves < 0.02 {
                    (turned, fresh) = (0.0, 1.0);
                }
                leaves = clamp(leaves + DAYS / 18.0);
                fresh = clamp(fresh - DAYS / 45.0);
                if turned > 0.0 && leaves >= 0.02 {
                    turned = clamp(turned - DAYS / 5.0);
                }
            } else {
                fresh = 0.0;
                turned = clamp(turned + DAYS / 24.0);
                if turned > 0.65 {
                    leaves = clamp(leaves - DAYS / 22.0);
                }
            }
            self.leaves[k] = leaves;
            self.fresh[k] = if leaves > 0.02 { fresh } else { 0.0 };
            self.turned[k] = if leaves > 0.02 { turned } else { 0.0 };
        }
    }
    /// A step's value at a share of the year, smoothly.
    pub fn at(v: &[f64], phase: f64) -> f64 {
        let x = phase.rem_euclid(1.0) * STEPS as f64;
        let (k, t) = (x.floor() as usize % STEPS, x - x.floor());
        v[k] * (1.0 - t) + v[(k + 1) % STEPS] * t
    }
}
