//! How wide the lake is that the eye is by, for the room its wind has over it (docs/rust-plan/28-water, WA1).
use std::f64::consts::TAU;

/// How wide a lake is: looked for a place a beat, round the eye, then every way from the water found.
#[derive(Default)]
pub(super) struct Lake {
    step: usize,
    from: Option<[f64; 2]>,
    far: [f64; WAYS],
    ends: [bool; WAYS],
    pub wide: Option<f64>,
    /// Whether the last look found one.
    pub here: bool,
}
const WAYS: usize = 8;
const ROUND: [f64; 4] = [0.0, 25.0, 120.0, 500.0];
const OUT: [f64; 9] = [15.0, 40.0, 90.0, 180.0, 350.0, 700.0, 1400.0, 2800.0, 5600.0];
/// A lake not looked at yet, m.
pub(super) const A_LAKE: f64 = 1500.0;
fn round(k: usize) -> [f64; 2] {
    let a = TAU * k as f64 / WAYS as f64;
    [a.cos(), a.sin()]
}
impl Lake {
    /// One place looked at; `water`: whether a lake's or a river's water stands so far off the eye's own place, none where the land is not there. Whether it is told.
    pub fn look(&mut self, water: &mut impl FnMut([f64; 2]) -> Option<bool>) -> bool {
        let Some(from) = self.from else {
            let (k, n) = (self.step / WAYS, self.step % WAYS);
            if k >= ROUND.len() {
                (self.step, self.here) = (0, false);
                return true;
            }
            let at = round(n).map(|c| c * ROUND[k]);
            if water(at) == Some(true) {
                (self.from, self.step, self.far, self.ends) = (Some(at), 0, [OUT[0]; WAYS], [false; WAYS]);
            } else {
                self.step += if k == 0 { WAYS } else { 1 };
            }
            return false;
        };
        while self.step < WAYS * OUT.len() {
            let (k, n) = (self.step / WAYS, self.step % WAYS);
            self.step += 1;
            if self.ends[n] {
                continue;
            }
            let at = round(n);
            if water([from[0] + at[0] * OUT[k], from[1] + at[1] * OUT[k]]) == Some(true) {
                self.far[n] = OUT[k];
            } else {
                self.ends[n] = true;
            }
            return false;
        }
        // (As wide as it is every way on the mean, there and back.)
        self.wide = Some(2.0 * self.far.iter().sum::<f64>() / WAYS as f64);
        (self.step, self.from, self.here) = (0, None, true);
        true
    }
}
