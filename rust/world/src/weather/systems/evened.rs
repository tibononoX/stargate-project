//! What the systems bring made even: how often each layer's field lies under each of its values, by a place's latitude and by season (its systems are placed by both), sampled from the very
//! rule at moments of many years as the world is made. So a cover cut where the climate's share leaves off has that share, on a storm track and off it alike
//! (docs/rust-weather-plan/04, "The cut by the climate").
use base::num::{V3 as Three, V4};

use super::{Lows, Made, Systems, Systems_, way};
use crate::given::World_;
use crate::map::ways::RAD;
use crate::weather::table::LATE;
use crate::weather::{Clock, Table};

/// How many places from its south pole to its north one, how many values of a field: `weather.wgsl` `even_`.
pub const BANDS: usize = 48;
pub const KNOTS: usize = 32;
/// Its year's quarters; moments looked at in each, years apart; places a moment: rows of latitudes, and how many round each.
const QUARTERS: usize = 4;
const MOMENTS: usize = 40;
const ROWS: [usize; 2] = [46, 24];
/// Hours since the epoch from which it is looked at: any would do.
const FROM: f64 = 480_000.0;

/// By quarter, by band, by knot: the share of its hours each field (low, middle, high, towers) lies under that value.
#[derive(Clone, Debug, Default)]
pub struct Evened {
    under: Vec<[f32; 4]>,
}
impl Evened {
    pub fn of(world: &World_, table: &Table, made: &Made) -> Evened {
        let mut counts = vec![[0f32; 4]; QUARTERS * BANDS * KNOTS];
        let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(<Systems_ as base::bytemuck::Zeroable>::zeroed()));
        let year = made.tracks.clock.hours();
        // (From a year's beginning, or each quarter is another one's.)
        let first = FROM - year * made.tracks.clock.phase_at(FROM);
        for q in 0..QUARTERS {
            for m in 0..MOMENTS {
                // (Each some way off the last one's hour, day and place in its quarter.)
                let late = (m as f64 * 0.618_034) % 1.0;
                let hours = first + year * ((3 * m) as f64 + q as f64 / QUARTERS as f64 + LATE + 0.06 * (late - 0.5));
                made.at(table, hours, &mut room, &mut all);
                all.told(&made.tracks, &mut told);
                let mut s = crate::weatherRule::one::State::new(world, &told);
                for k in 0..ROWS[0] * ROWS[1] {
                    let (row, round) = (k / ROWS[1], k % ROWS[1]);
                    let d = way((-88.0 + 176.0 * (row as f64 + late) / ROWS[0] as f64) * RAD, (round as f64 + late + 0.37 * row as f64) * 360.0 / ROWS[1] as f64 * RAD);
                    let f = s.weatherFields(Three::from(d.map(|c| c as f32)), table.land_at(d) as f32);
                    let at = ((s.lat_ + 90.0) / 180.0).clamp(0.0, 1.0) * (BANDS - 1) as f32;
                    let (b, share) = ((at as usize).min(BANDS - 2), at - at.floor());
                    for (c, v) in [f.x, f.y, f.z, f.w].into_iter().enumerate() {
                        let k = 1 + ((v * (KNOTS - 1) as f32) as usize).min(KNOTS - 2);
                        counts[(q * BANDS + b) * KNOTS + k][c] += 1.0 - share;
                        counts[(q * BANDS + b + 1) * KNOTS + k][c] += share;
                    }
                }
            }
        }
        for band in counts.chunks_exact_mut(KNOTS) {
            for c in 0..4 {
                let sum = band.iter().map(|k| k[c]).sum::<f32>().max(1e-6);
                let mut under = 0.0;
                for (k, knot) in band.iter_mut().enumerate() {
                    under += knot[c] / sum;
                    // (None looked at there: as if even already.)
                    knot[c] = if sum > 1.0 { under } else { k as f32 / (KNOTS - 1) as f32 };
                }
            }
        }
        Evened { under: counts }
    }
    /// As it is at a moment, between its quarters.
    pub fn give(&self, clock: &Clock, hours: f64, out: &mut [V4<f32>]) {
        if self.under.is_empty() {
            return;
        }
        let at = (clock.phase_at(hours) - LATE).rem_euclid(1.0) * QUARTERS as f64;
        let (q, u) = (at as usize % QUARTERS, (at - at.floor()) as f32);
        let u = u * u * (3.0 - 2.0 * u);
        let of = |q: usize, k: usize| self.under[q * BANDS * KNOTS + k];
        for (k, v) in out.iter_mut().enumerate().take(BANDS * KNOTS) {
            let (a, b) = (of(q, k), of((q + 1) % QUARTERS, k));
            *v = V4::from(core::array::from_fn::<f32, 4, _>(|c| a[c] + (b[c] - a[c]) * u));
        }
    }
}
