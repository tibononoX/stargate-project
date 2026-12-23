//! Where someone walks through the grass, and where they went these last seconds: the blades pushed aside there, standing again by and by (the owner,
//! 2026-12-22: "walk through that grass by pushing it away, like it does when walking on grass"). The grass's shader reads it (draw/shaders/tufts.wgsl
//! `trodden`): how far a body parts it, and how soon it stands, by how tall it is.
use base::sums::length;

/// How many places of a walker's way the grass is told, the first where they stand now.
pub const TRAIL: usize = 16;
/// A place kept each time they are so far from the last kept, m: a body some 0.6 m wide covers what lies between two.
const STRIDE: f64 = 0.3;
/// How long a place is kept, s: grass trodden flat stands again within some seconds (the shader: tall grass sooner).
const KEPT: f64 = 8.0;
/// Farther than this from where they stood a beat before, m: not walked but put there (a chart laid anew, stood elsewhere), the way forgotten.
const PUT: f64 = 20.0;

/// A walker's way: where they stand now; then the places they went through, the latest first, each on the chart, its ground's height, and how long
/// ago they were there, s.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trail {
    now: Option<[f64; 3]>,
    kept: Vec<[f64; 4]>,
}
impl Trail {
    /// A beat of `s` seconds: where their feet are now on the chart (none: nobody walks, the way forgotten).
    pub fn step(&mut self, feet: Option<[f64; 3]>, s: f64) {
        let Some([x, y, z]) = feet else {
            (self.now, self.kept) = (None, Vec::new());
            return;
        };
        let off = |p: [f64; 3]| length([p[0] - x, p[2] - z]);
        if self.now.is_some_and(|p| off(p) > PUT) {
            self.kept.clear();
        }
        for p in &mut self.kept {
            p[3] += s;
        }
        self.kept.retain(|p| p[3] <= KEPT);
        // (A place kept a stride past the last kept.)
        if self.kept.first().is_none_or(|k| off([k[0], k[1], k[2]]) >= STRIDE) {
            self.kept.insert(0, [x, y, z, 0.0]);
            self.kept.truncate(TRAIL - 1);
        }
        self.now = Some([x, y, z]);
    }
    /// As the grass is told it: where they stand now, then each place kept: its x, its ground's height, z, how long ago (s); a place none were at,
    /// -1 long ago.
    pub fn told(&self) -> [[f32; 4]; TRAIL] {
        let all: Vec<[f64; 4]> = self.now.map(|[x, y, z]| [x, y, z, 0.0]).into_iter().chain(self.kept.iter().copied()).collect();
        core::array::from_fn(|k| all.get(k).map_or([0.0, 0.0, 0.0, -1.0], |p| p.map(|v| v as f32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Walking on, a place is kept each stride, the first always where they stand, the oldest let go; standing, none more; put elsewhere or gone, none.
    #[test]
    fn a_walker_leaves_a_way_behind() {
        let mut t = Trail::default();
        for k in 0..20 {
            t.step(Some([0.1 * f64::from(k), 2.0, 0.0]), 0.1);
        }
        let told = t.told();
        assert_eq!(told[0], [1.9, 2.0, 0.0, 0.0]);
        // (The place kept latest within a stride behind, those before it a stride apart, older and older.)
        assert!(told[1][0] <= 1.9 && told[1][0] > 1.9 - STRIDE as f32 - 0.11, "{told:?}");
        assert!(told[1..8].windows(2).all(|w| w[1][3] > w[0][3] && (w[0][0] - w[1][0]) >= STRIDE as f32 - 1e-4), "{told:?}");
        let ways = |t: &Trail| t.told().iter().filter(|p| p[3] >= 0.0).count();
        assert!((7..=9).contains(&ways(&t)), "{told:?}");
        for _ in 0..100 {
            t.step(Some([1.9, 2.0, 0.0]), 0.1);
        }
        let stood = t.told();
        assert!(ways(&t) <= 2 && stood[1][0] == 1.9, "the way stood again after {KEPT} s: {stood:?}");
        t.step(Some([1.9, 2.0, 0.5]), 0.1);
        t.step(Some([100.0, 2.0, 0.0]), 0.1);
        assert_eq!(ways(&t), 2, "put elsewhere: {:?}", t.told());
        t.step(None, 0.1);
        assert_eq!(t.told()[0][3], -1.0, "nobody walks");
    }
}
