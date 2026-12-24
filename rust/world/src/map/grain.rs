//! Which way its mountains lie (rust-plan/18, A6): what its streams go along, a length across them counted for more and one along them for less. Read off
//! the map itself, not off its plates' edges: the way its heights change the most over some 300 km round a cell, whatever made them. Where three belts meet
//! they change every way, and there is none; round a volcano neither.

use super::crew::Crew;
use super::ways::{Grid, V3, beside, dot};

/// The way across its mountains at a cell, as a square table (xx, yy, zz, xy, xz, yz) of trace 1: a way across them comes out of it whole, one along them
/// as nothing, any way by half where they lie no way of their own. Nothing at all where the land is level.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Across([f32; 6]);
impl Across {
    fn of(g: V3) -> Across {
        Across([g[0] * g[0], g[1] * g[1], g[2] * g[2], g[0] * g[1], g[0] * g[2], g[1] * g[2]].map(|v| v as f32))
    }
    /// A length as its streams take it: so much longer across its mountains (`by`, of itself) and as much shorter along them; as it is where they lie no way.
    pub fn stretched(&self, v: V3, by: f64) -> V3 {
        let t = self.0.map(f64::from);
        let rows = [[t[0], t[3], t[4]], [t[3], t[1], t[5]], [t[4], t[5], t[2]]];
        core::array::from_fn(|i| v[i] + by * (2.0 * dot(rows[i], v) - v[i] * (t[0] + t[1] + t[2])))
    }
}

/// So many m of height count as much as all mountains against none; so many times each cell's is laid over those beside it.
const HIGH: f64 = 3000.0;
const ROUNDS: usize = 3;

/// Each cell's.
pub fn grain_of(grid: &Grid, ground: &[f32], mountains: &[f32], crew: Crew<'_>) -> Vec<Across> {
    let high = |c: usize| f64::from(ground[c].max(0.0)) / HIGH + f64::from(mountains[c]);
    let mut t: Vec<Across> = crew.fill(grid.len(), |c| {
        let (w, h) = (grid.ways[c], high(c));
        let g = beside(&grid.neighbours, c).fold([0.0; 3], |g: V3, b| {
            let d: V3 = core::array::from_fn(|i| grid.ways[b][i] - w[i]);
            let k = (high(b) - h) / dot(d, d);
            core::array::from_fn(|i| g[i] + k * d[i])
        });
        Across::of(g)
    });
    for _ in 0..ROUNDS {
        t = crew.fill(grid.len(), |c| {
            let sum = beside(&grid.neighbours, c).fold(t[c].0.map(|v| 2.0 * v), |s, b| core::array::from_fn(|i| s[i] + t[b].0[i]));
            Across(sum.map(|v| v / 10.0))
        });
    }
    t.iter_mut().for_each(|t| {
        let all = t.0[0] + t.0[1] + t.0[2];
        *t = if all > 1e-12 { Across(t.0.map(|v| v / all)) } else { Across::default() };
    });
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Across {
        /// How much of a way (one long) goes across, 0 to 1.
        fn off(&self, v: V3) -> f64 {
            let t = self.0.map(f64::from);
            t[0] * v[0] * v[0] + t[1] * v[1] * v[1] + t[2] * v[2] * v[2] + 2.0 * (t[3] * v[0] * v[1] + t[4] * v[0] * v[2] + t[5] * v[1] * v[2])
        }
        /// How much of one way its mountains lie there, 0 to 1.
        fn one_way(&self) -> f64 {
            let t = self.0.map(f64::from);
            let squares = t[0] * t[0] + t[1] * t[1] + t[2] * t[2] + 2.0 * (t[3] * t[3] + t[4] * t[4] + t[5] * t[5]);
            (2.0 * squares - (t[0] + t[1] + t[2])).max(0.0)
        }
    }

    /// A belt along the equator lies one way, east and west, on both its sides and along its crest; round a lone height there is no way, nor on level land.
    #[test]
    fn a_belt_lies_along_itself() {
        let grid = Grid::new(48, Crew(None));
        let none = vec![0.0; grid.len()];
        let of = |high: &dyn Fn(V3) -> f64| grain_of(&grid, &grid.ways.iter().map(|w| high(*w) as f32).collect::<Vec<_>>(), &none, Crew(None));
        let belt = of(&|w| 4000.0 * (-(w[1] / 0.08).powi(2)).exp());
        for (w, a) in grid.ways.iter().zip(&belt).filter(|(w, _)| w[1].abs() < 0.12) {
            let east = [w[2] / w[0].hypot(w[2]), 0.0, -w[0] / w[0].hypot(w[2])];
            let long = |v: V3| dot(a.stretched(v, 0.6), a.stretched(v, 0.6)).sqrt();
            assert!(long(east) < 0.5 && long([0.0, 1.0, 0.0]) > 1.5, "{} along, {} across", long(east), long([0.0, 1.0, 0.0]));
            assert!(a.off(east) < 0.1 && a.off([0.0, 1.0, 0.0]) > 0.9 && a.one_way() > 0.8, "at {w:?}: {} along, {}", a.off(east), a.one_way());
        }
        let top: V3 = grid.ways[grid.len() / 12];
        let cone = of(&|w| 4000.0 * (-(1.0 - dot(w, top)) / 0.006).exp());
        assert!(cone[grid.len() / 12].one_way() < 0.4, "{}", cone[grid.len() / 12].one_way());
        let level = of(&|_| 300.0)[7];
        assert_eq!((level, level.stretched([1.0, 2.0, 3.0], 0.6)), (Across::default(), [1.0, 2.0, 3.0]));
    }
}
