//! Its glaciers' valleys (rust-plan/25, ER4): only as far down as its ice came at its last ice age, each as wide as the ice that fed it, a U in place of a V.
use base::sums::{self, smooth};

use super::valleys::{SUMMIT, relief_of};

/// So mountainous at least, a glacier wears a trough; so much ice over its snow line feeds it at least, km².
const WEARS: (f64, f64) = (0.1, 2.0);
/// Half a trough, m, from where its floor ends to where its walls are straight: by the ice that fed it, km² (some 480 m for 100, 950 for 1,000), from a side valley's to the greatest's.
const TROUGH: (f64, f64, [f64; 2]) = (120.0, 0.3, [150.0, 2000.0]);
/// Its last stretch, m of its fall, over which it narrows to so much of that.
const ENDS: (f64, f64) = (400.0, 0.3);
/// Where no ice ever was, m.
const NEVER: f32 = 1e6;

/// How far under its snow line its tongues came, m: so many °C by its rain, m a year (`rules/iceYears.wgsl` `glacierReach`, today's the same).
fn tongue(rain: f64, lapse: f64) -> f64 {
    1000.0 * (3.0 + 5.0 * smooth(0.2, 1.5, rain)) / lapse
}
/// Its ice age's snow line in a cell, and how low its tongues came, m over its sea; `cap`: how high its glaciers let its land stand there (`stands::ice_cap`, 300 m over that line).
pub fn line_of(cap: f64, rain: f64, lapse: f64) -> [f32; 2] {
    if cap.is_finite() { [cap - 300.0, cap - 300.0 - tongue(rain, lapse)].map(|v| v as f32) } else { [NEVER; 2] }
}
/// How much of its land there stood over that line, 0 to 1: from its valleys' floors to its summits.
pub fn fed_of([line, _]: [f32; 2], ground: f64, mountains: f64) -> f64 {
    let relief = relief_of(mountains);
    ((ground + SUMMIT * relief - f64::from(line)) / relief).clamp(0.0, 1.0)
}
/// Half its trough where its bed is so high, m, so much ice feeding it, km²: 0 where none came.
pub fn trough_of([_, low]: [f32; 2], bed: f64, mountains: f64, fed: f64) -> f64 {
    let over = bed.max(0.0) - f64::from(low);
    if mountains <= WEARS.0 || fed < WEARS.1 || over < 0.0 {
        return 0.0;
    }
    let whole = (TROUGH.0 * sums::pow(fed, TROUGH.1)).clamp(TROUGH.2[0], TROUGH.2[1]);
    whole * (ENDS.1 + (1.0 - ENDS.1) * smooth(0.0, ENDS.0, over))
}
/// A small glacier's valley hangs over a great one's floor by so much of what the one's half width is over the other's: its ice was so much thinner.
const HANGS: f64 = 0.25;
/// How high the lower end of a side valley hangs over the bed of the one it comes to, m, by half their troughs, m.
pub fn hangs_by(own: f64, other: f64) -> f64 {
    HANGS * (other - own).max(0.0)
}
/// How high a valley's side stands over its bed so far out from its floor's edge, m: up a parabola as wide as its trough, then as straight as its side; straight from the edge where it has none
/// (`rules/tileRivers.wgsl` `rise`, which has its mean over a cell).
pub fn over_floor(out: f64, side: f64, trough: f64) -> f64 {
    let t = out.max(0.0);
    if t < trough { side * t * t / (2.0 * trough) } else { side * (t - 0.5 * trough) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trough_is_where_its_ice_came_and_as_wide_as_what_fed_it() {
        let line = line_of(2300.0, 1.5, 6.5);
        assert!(line[0] == 2000.0 && (f64::from(line[1]) - 769.0).abs() < 1.0, "{line:?}");
        assert_eq!(line_of(f64::INFINITY, 1.0, 6.5), [NEVER; 2]);
        let half = |bed, fed| trough_of(line, bed, 0.8, fed);
        assert!(half(700.0, 1000.0) == 0.0 && trough_of(line, 1500.0, 0.05, 1000.0) == 0.0 && half(1500.0, 1.0) == 0.0);
        assert!(half(1500.0, 20.0) < half(1500.0, 200.0) && half(1500.0, 1000.0) < half(1500.0, 5000.0) && half(1500.0, 1e6) == 2000.0);
        assert!(half(800.0, 1000.0) < 0.5 * half(1500.0, 1000.0), "its end is no wall");
        assert!(fed_of(line, 4000.0, 0.8) == 1.0 && fed_of(line, 0.0, 0.2) == 0.0);
    }

    #[test]
    fn a_trough_s_sides_are_a_u_that_meets_its_walls() {
        let high = |t| over_floor(t, 1.0, 600.0);
        assert!((high(600.0 - 1e-6) - high(600.0 + 1e-6)).abs() < 1e-3 && high(60.0) < 5.0 && high(600.0) == 300.0);
        // (With no trough a straight side, to the bit.)
        assert!([0.0, 3.7, 951.3].iter().all(|t| over_floor(*t, 0.43, 0.0) == 0.43 * t));
    }
}
