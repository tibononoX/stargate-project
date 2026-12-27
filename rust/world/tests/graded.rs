//! The land graded to its great rivers (`map/graded.rs`; docs/rust-plan/25-erosion/03-the-steps.md, ER1): what it may never do, on whole maps.
#![allow(clippy::unwrap_used)]

use base::jobs::Pool;
use world::map::crew::Crew;
use world::map::graded::MOST;
use world::map::ways::{CHANNELS, Grid, beside};
use world::worlds::{Facts, Mapped, Which};

/// The game's own first world; one of many lakes; the one with the most mountains; one dry, with canyons.
const WORLDS: [u32; 4] = [3000, 66, 114, 4];

fn each(judge: impl Fn(u32, &Mapped, &Grid)) {
    let pool = Pool::new(4);
    for seed in WORLDS {
        let m = Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool)));
        let grid = Grid::new(m.map.size, Crew(Some(&pool)));
        judge(seed, &m, &grid);
    }
}

#[test]
fn no_land_comes_down_under_what_its_water_runs_to() {
    each(|seed, m, grid| {
        let (plan, w) = (&m.plan, &m.plan.water);
        let ground = |c: usize| w.ground[c];
        let mut lowered = 0;
        for c in (0..grid.len()).filter(|c| plan.lowered[*c] > 0.0) {
            lowered += 1;
            assert!(!w.is_ocean(c) && w.lake_of(c).is_none() && plan.raised[c] == 0.0, "world {seed}, cell {c}: a sea, a lake or settled land came down");
            assert!(ground(c) >= 1.0, "world {seed}, cell {c}: {} m over its sea", ground(c));
            assert!(f64::from(plan.lowered[c]) <= MOST * f64::from(ground(c) + plan.lowered[c]) + 1.0, "world {seed}, cell {c}: more than the tiles take from it");
            if let Some(d) = w.next(c) {
                assert!(ground(c) >= ground(d), "world {seed}: cell {c} at {} m runs to {d} at {} m", ground(c), ground(d));
            }
            for l in beside(&grid.neighbours, c).filter_map(|b| w.lake_of(b)) {
                assert!(f64::from(ground(c)) >= l.level, "world {seed}, cell {c}: at {} m beside a lake at {} m", ground(c), l.level);
            }
        }
        assert!(lowered * 20 > grid.len() / 4, "world {seed}: {lowered} cells came down");
    });
}

#[test]
fn a_canyon_keeps_its_land_high() {
    each(|seed, m, grid| {
        let (plan, marks) = (&m.plan, &m.plan.marks);
        for c in (0..grid.len()).filter(|c| marks.canyon[*c] != 0) {
            let came = beside(&grid.neighbours, c).chain([c]).find(|b| plan.lowered[*b] > 0.0);
            assert!(came.is_none(), "world {seed}: the land by the canyon at {c} came down");
        }
        assert!(seed != 4 || marks.canyons > 0, "world 4 has its canyons");
    });
}

#[test]
fn the_map_and_its_water_tell_the_same_ground() {
    each(|seed, m, grid| {
        let (plan, cells) = (&m.plan, &m.map.cells);
        let apart = (0..grid.len()).find(|c| plan.lowered[*c] > 0.0 && plan.marks.loess[*c] == 0.0 && plan.water.ground[*c] != cells[c * CHANNELS]);
        assert!(apart.is_none(), "world {seed}, cell {apart:?}");
    });
}
