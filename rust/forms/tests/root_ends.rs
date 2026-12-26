//! A tree's roots end under its ground (ticket 108: seen cut off on it).
#![allow(clippy::unwrap_used)]
use forms::age::AGES;
use forms::mesh::STRIDE;
use forms::mesh::tree::made_in;
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Sort, Want, whole_of};

const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 };
const MILD: TreePlace = TreePlace { warmth: [18.0, 10.0, 3.0, 10.0], rain: [1.1, 1.2, 1.4, 1.2], drying: 1.0, wind: 3.0, open: 0.3 };
const SORTS: [Sort; 10] = [Sort::Broad, Sort::Spire, Sort::Larch, Sort::Pine, Sort::Cypress, Sort::Palm, Sort::Fern, Sort::Forked, Sort::Ribbed, Sort::Culms];

/// Of every sort at every age, whole and at the middle level: its roots' ends, the first corners of its mesh, all lie under level ground; as many as a whole
/// set has, or none.
#[test]
fn a_tree_s_roots_end_under_level_ground() {
    let mut rooted = 0;
    for sort in SORTS {
        for seed in [11, 12] {
            let whole = whole_of(seed, &MILD, &EARTH, Want::a(sort));
            for age in AGES {
                let t = made_in(&whole, 0, age, 1.0).tree;
                for (level, (many, most)) in [&t.full, &t.mid].into_iter().zip(t.ends.into_iter().zip([210, 120])) {
                    let under = level[..many * STRIDE].chunks_exact(STRIDE).all(|c| c[1] < 0.0);
                    assert!(under && (many == 0 || many == most), "{sort:?} {seed} {age:?}: {many} corners of roots' ends, under the ground: {under}");
                    rooted += u32::from(many > 0);
                }
            }
        }
    }
    println!("{rooted} levels with roots' ends");
    assert!(rooted > 40, "{rooted} levels with roots' ends");
}
