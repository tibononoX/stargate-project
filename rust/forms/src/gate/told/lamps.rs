//! Our own gate's chevrons' lamps (today's `gate3d/look.ts`): which are lit, and each on its way to lit or dark.
use crate::gate::layout::CHEVRONS;

/// Each chevron's ninth of the frame, clockwise from the top, in the order they lock.
pub const CHEVRON_SECTORS: [usize; 8] = [1, 2, 3, 6, 7, 8, 4, 5];
/// The ninths whose chevron is lit: the first `count` of eight, and the top one.
pub fn lit_sectors(count: i32, lock: bool) -> [bool; CHEVRONS] {
    let mut lit = [false; CHEVRONS];
    for s in CHEVRON_SECTORS.iter().take(count.max(0) as usize) {
        lit[*s] = true;
    }
    lit[0] = lock;
    lit
}
/// How long a lamp takes to come up and to go, ms.
const PACE_UP: f64 = 110.0;
const PACE_DOWN: f64 = 380.0;
/// The chevrons' lamps on their way to lit or dark, 0 to 1 each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lamps {
    pub levels: [f64; CHEVRONS],
    at: Option<f64>,
}
impl Lamps {
    /// Brings them on to `now` (ms); the first time, there at once.
    pub fn step(&mut self, lit: [bool; CHEVRONS], now: f64) -> [f64; CHEVRONS] {
        let ms = self.at.map_or(f64::INFINITY, |at| (now - at).max(0.0));
        self.at = Some(now);
        for (v, on) in self.levels.iter_mut().zip(lit) {
            *v = if on { (*v + ms / PACE_UP).min(1.0) } else { (*v - ms / PACE_DOWN).max(0.0) };
        }
        self.levels
    }
}
