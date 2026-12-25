//! The water of a gate stirred by whatever is in it, for as long as it is (the owner, 2026-12-25: "a constant ripple effect ... shaping like what is getting
//! inside"): where each of its limbs is cut by the water's plane, and how much that part of the water is stirred by it now. The water's own waves go out from there (`stirred.wgsl`).
//! For another thing (the jumper): its own lines, cut the same way.
use draw::through::{Block, LIMBS};
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::HORIZON_RADIUS;

/// Each limb's cut in the water, a line and how thick, m; none: that limb is not in it.
pub type Cuts = [Option<([f32; 4], f32)>; LIMBS];

/// The ripples come up round a limb in so long, and are gone round where it was, s; all of them come and go in so long, once something is in it or nothing is.
const COMES: f64 = 0.07;
const GOES: f64 = 0.35;
const ALL: [f64; 2] = [0.15, 0.9];
/// How far out they are at once, m; they go on as fast as a touch's.
const REACHES: f64 = 0.25;

/// A limb cut by the water's plane (z = 0): a line from `a` to `b`, `r` thick, in the gate's frame, m.
pub fn cut(a: [f64; 3], b: [f64; 3], r: f64) -> Option<([f32; 4], f32)> {
    let down = b[2] - a[2];
    let level = down.abs() < 1e-6;
    // (Where along it it is nearest the plane, and how far from it there.)
    let near = if level { 0.5 } else { (-a[2] / down).clamp(0.0, 1.0) };
    let off = (a[2] + down * near).abs();
    if off >= r {
        return None;
    }
    let ends = if level { [0.0, 1.0] } else { [-0.7 * r, 0.7 * r].map(|z| (z - a[2]) / down) };
    let (from, to) = (ends[0].min(ends[1]).max(0.0), ends[0].max(ends[1]).min(1.0));
    let [from, to] = if from < to { [from.min(near), to.max(near)] } else { [near; 2] };
    let at = |k: f64| [0, 1].map(|i| (a[i] + (b[i] - a[i]) * k) as f32);
    let ([ax, ay], [bx, by]) = (at(from), at(to));
    Some(([ax, ay, bx, by], (r * r - off * off).sqrt() as f32))
}

/// How it is stirred now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stir {
    limbs: [[f32; 4]; LIMBS],
    thick: [f32; LIMBS],
    /// How much each of them stirs it, 0 to 1.
    strong: [f32; LIMBS],
    much: f64,
    /// Since something came into it, s.
    since: f64,
}
impl Stir {
    /// Whether anything of it shows.
    pub fn shows(&self) -> bool {
        self.much > 0.0
    }
    /// `s` seconds on, cut so.
    pub fn goes(&mut self, cuts: &Cuts, s: f64) {
        let ([up, down], touched) = (ALL, cuts.iter().any(Option::is_some));
        self.much = (self.much + if touched { s / up } else { -s / down }).clamp(0.0, 1.0);
        if self.much <= 0.0 {
            return *self = Stir::default();
        }
        self.since += s;
        for (k, c) in cuts.iter().enumerate() {
            if let Some((limb, thick)) = c {
                (self.limbs[k], self.thick[k]) = (*limb, *thick);
                self.strong[k] += (1.0 - self.strong[k]) * (1.0 - (-s / COMES).exp()) as f32;
            } else {
                self.strong[k] *= (-s / GOES).exp() as f32;
            }
        }
    }
    /// Told to the card.
    pub(crate) fn tells(&self, told: &mut Block) {
        (told.across, told.wide, told.strong) = (self.limbs, self.thick, self.strong);
        told.stir = [self.much, self.since, REACHES + HORIZON_DEFAULTS.wave_speed * HORIZON_RADIUS * self.since, HORIZON_RADIUS].map(|v| v as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An arm held out through it is a round spot as thick as itself; one along it, all of its length; one not there yet, nothing; and it comes with no jump.
    #[test]
    fn a_limb_is_cut_where_it_goes_through() {
        let (spot, wide) = cut([0.3, 1.2, 0.4], [0.3, 1.2, -0.4], 0.05).expect("through it");
        assert!((wide - 0.05).abs() < 1e-6 && (spot[0] - 0.3).abs() < 1e-6 && (spot[1] - spot[3]).abs() < 1e-6);
        let (line, _) = cut([0.0, 1.0, 0.01], [0.0, 1.6, 0.01], 0.1).expect("along it");
        assert_eq!([line[1], line[3]], [1.0, 1.6]);
        assert_eq!(cut([0.0, 1.0, 0.3], [0.0, 1.6, 0.2], 0.1), None);
        let mut was: Option<([f32; 4], f32)> = None;
        for k in 0..400 {
            let z = 0.3 - f64::from(k) * 0.002;
            let now = cut([0.0, 1.0, z], [0.0, 1.5, z - 0.2], 0.1);
            let (a, b) = (was.map_or(0.0, |w| w.1), now.map_or(0.0, |w| w.1));
            assert!((a - b).abs() < 0.03, "at {z:.3}: {a} then {b}");
            if let (Some(a), Some(b)) = (was, now) {
                assert!((0..4).all(|i| (a.0[i] - b.0[i]).abs() < 0.03), "at {z:.3}: {a:?} then {b:?}");
            }
            was = now;
        }
    }
    /// It ripples for as long as something stands in it, and dies away after.
    #[test]
    fn it_is_stirred_as_long_as_something_is_in_it() {
        let (mut s, mut cuts): (Stir, Cuts) = (Stir::default(), [None; LIMBS]);
        s.goes(&cuts, 0.016);
        assert!(!s.shows());
        cuts[3] = Some(([0.0, 1.0, 0.0, 1.4], 0.1));
        (0..4000).for_each(|_| s.goes(&cuts, 0.016));
        assert!(s.much == 1.0 && s.strong[3] > 0.99 && s.strong[2] == 0.0);
        cuts[3] = None;
        (0..30).for_each(|_| s.goes(&cuts, 0.016));
        assert!(s.shows() && s.strong[3] < 0.5);
        (0..40).for_each(|_| s.goes(&cuts, 0.016));
        assert!(!s.shows());
    }
}
