//! What the land and its thick woods hide of what stands farther off, from where the eye is (today's `camera/skyline.ts`, finer): in so many ways round
//! the eye, how steeply one must look up to see over all that is nearer, and how far off what made it so rise ends. Put in once a beat (`stands`), the
//! nearest first; then asked of anything (`behind`). On the safe side: what hides is taken as low as it may be, what is hidden as high. Pure.

use std::f64::consts::PI;

use base::sums::far;

/// The ways round the eye: twice today's, so that a wood or a rise of ground 90 m wide hides in a way of its own 3 km off.
pub const WAYS: usize = 512;
const TURN: f64 = WAYS as f64 / (2.0 * PI);

/// How far off a way worked out quickly may be, in ways: what hides fills so much less of them, what is hidden so much more.
const SLACK: f64 = 0.002;
/// The angle whose tangent is `t`, 0 to 1, rad, within SLACK of a way: asked by the ten thousand a frame, of which `atan2` was the most part.
fn angle(t: f64) -> f64 {
    let s = t * t;
    t * (0.999_977_26 + s * (-0.332_623_47 + s * (0.193_543_46 + s * (-0.116_432_87 + s * (0.052_653_32 - s * 0.011_721_20)))))
}
/// Which way (x, z) is, in ways, as `z.atan2(x) * TURN`.
fn toward(x: f64, z: f64) -> f64 {
    let (a, b) = (x.abs(), z.abs());
    let t = angle(a.min(b) / a.max(b));
    let t = if b > a { PI / 2.0 - t } else { t };
    let t = if x < 0.0 { PI - t } else { t };
    t.copysign(z) * TURN
}
/// Half as wide as a ball looks that reaches `s` of the way to the eye, in ways, or a little more (its arcsine, never less).
fn wide_of(s: f64) -> f64 {
    s * (1.0 + (PI / 2.0 - 1.0) * s * s) * TURN
}

pub struct Skyline {
    up: Vec<f64>,
    /// In each way, as it rose: how far off what made it rise ends, m, and how steep it was then. Both only grow along each way.
    ends: Vec<Vec<f64>>,
    ups: Vec<Vec<f64>>,
}
/// How many times a way may rise with no memory asked: what is put in rises a way at most once a patch of 90 m along it, out to the far trees' 6.5 km
/// (some 75), with room to spare; 2 MB in all.
const RISES: usize = 256;
impl Default for Skyline {
    fn default() -> Skyline {
        Skyline { up: vec![f64::NEG_INFINITY; WAYS], ends: (0..WAYS).map(|_| Vec::with_capacity(RISES)).collect(), ups: (0..WAYS).map(|_| Vec::with_capacity(RISES)).collect() }
    }
}
fn way(k: i64) -> usize {
    k.rem_euclid(WAYS as i64) as usize
}
impl Skyline {
    /// Nothing put in: nothing hidden. What it holds kept for the next beat: it asks for no memory.
    pub fn clear(&mut self) {
        self.up.fill(f64::NEG_INFINITY);
        for w in 0..WAYS {
            self.ends[w].clear();
            self.ups[w].clear();
        }
    }
    /// What is (x, z) off the eye, nowhere under `high` m over the eye within `half` m of that: it hides what is farther, in the ways it fills wholly.
    pub fn stands(&mut self, x: f64, z: f64, half: f64, high: f64) {
        let off = far(x, z);
        // (Or so narrow so far off that it fills no way: most of a wood's patches past 7 km.)
        if off <= half * 1.01 || half * TURN < 0.5 * off {
            return;
        }
        // (Where each way through it passes its middle: never farther than that.)
        let steep = high / if high > 0.0 { far(off, half) } else { off };
        let (at, wide) = (toward(x, z), angle(half / off) * TURN - 2.0 * SLACK);
        for k in (at - wide).ceil() as i64..=(at + wide).floor() as i64 - 1 {
            let w = way(k);
            if steep > self.up[w] {
                self.up[w] = steep;
                let end = (off + half).max(self.ends[w].last().copied().unwrap_or(0.0));
                self.ends[w].push(end);
                self.ups[w].push(steep);
            }
        }
    }
    /// Whether what is (x, z) off the eye, `round` m round that at most, its top `top` m over the eye, is wholly under what was put in nearer than it.
    pub fn behind(&self, x: f64, z: f64, round: f64, top: f64) -> bool {
        let off = far(x, z);
        if off <= round * 1.01 {
            return false;
        }
        let near = off - round;
        let steep = top / if top > 0.0 { near } else { off + round };
        let (at, wide) = (toward(x, z), wide_of(round / off) + SLACK);
        for k in (at - wide).floor() as i64..=(at + wide).floor() as i64 {
            let w = way(k);
            // (The last time it rose with what ends nearer than this begins.)
            let lo = self.ends[w].partition_point(|e| *e <= near);
            if lo == 0 || self.ups[w][lo - 1] <= steep {
                return false;
            }
        }
        true
    }
    /// The same, of what has all that was put in nearer than it: whatever was put in, as high as it rose in each way (today's `hides`).
    pub fn hides(&self, x: f64, z: f64, round: f64, top: f64) -> bool {
        let off = far(x, z);
        if off <= round * 1.01 {
            return false;
        }
        let steep = top / if top > 0.0 { off - round } else { off + round };
        let (at, wide) = (toward(x, z), wide_of(round / off) + SLACK);
        ((at - wide).floor() as i64..=(at + wide).floor() as i64).all(|k| self.up[way(k)] > steep)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quick ways are as near as they are taken to be, all round, and what is hidden never looks narrower than it is.
    #[test]
    fn quick_ways_are_near_enough() {
        for k in 0..100_000 {
            let a = (f64::from(k) / 50_000.0 - 1.0) * PI;
            let off = (toward(a.cos(), a.sin()) - a * TURN).abs();
            assert!(off.min(WAYS as f64 - off) < SLACK, "{a}: {off}");
            let s = f64::from(k) / 100_000.0;
            assert!((angle(s) - s.atan()).abs() * TURN < SLACK && wide_of(s) >= s.asin() * TURN, "{s}");
        }
    }
}
