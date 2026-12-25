//! A tree's far level, the last before its pictures (docs/plant-maker-plan/26-a-level-before-the-pictures.md): seen from some 70 to some 150 m, where the
//! middle one gives way to it unseen.
#![allow(clippy::unwrap_used)]
use forms::age::Age;
use forms::mesh::tree::{LIMITS, made_in};
use forms::mesh::{STRIDE, mat};
use forms::place::{TreePlace, TreeWorld};
use forms::species::{Sort, Want, whole_of};

const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 28.97, oxygen: 0.21, co2: 420.0, star: 5772.0, sun: 1.0, harsh: 0.0 };
const MILD: TreePlace = TreePlace { warmth: [18.0, 10.0, 3.0, 10.0], rain: [1.1, 1.2, 1.4, 1.2], drying: 1.0, wind: 3.0, open: 0.3 };
const SORTS: [Sort; 10] = [Sort::Broad, Sort::Spire, Sort::Larch, Sort::Pine, Sort::Cypress, Sort::Palm, Sort::Fern, Sort::Forked, Sort::Ribbed, Sort::Culms];

/// Its box (least, most) and its leaves' area, m2 (none: its whole box, 0).
fn leaves(m: &[f32]) -> ([f32; 3], [f32; 3], f32) {
    let leafy = |t: &&[f32]| mat::LEAVES.contains(&(t[9].round() as u32));
    let some = m.chunks_exact(3 * STRIDE).any(|t| leafy(&t));
    let (mut lo, mut hi, mut area) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3], 0.0);
    for t in m.chunks_exact(3 * STRIDE).filter(|t| !some || leafy(t)) {
        let at: [[f32; 3]; 3] = std::array::from_fn(|c| std::array::from_fn(|k| t[c * STRIDE + k]));
        for p in &at {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
            }
        }
        let [a, b]: [[f32; 3]; 2] = [1, 2].map(|c| std::array::from_fn(|k| at[c][k] - at[0][k]));
        let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        area += if some { 0.5 * n.iter().map(|v| v * v).sum::<f32>().sqrt() } else { 0.0 };
    }
    (lo, hi, area)
}

/// Of every sort, half-grown, grown and old: within its limit and under two thirds of the middle one's triangles, or under a thousand (a palm's, a fern's; a
/// column cactus's is the same); its crown nearly as wide and as high (some of its outermost sprays gone), as thick with leaves: nothing swells, thins or shrinks
/// as it changes.
#[test]
fn a_tree_s_far_level_is_its_middle_one_with_fewer_triangles() {
    let mut wrong = Vec::new();
    for sort in SORTS {
        for seed in [11, 12] {
            let whole = whole_of(seed, &MILD, &EARTH, Want::a(sort));
            for age in [Age::Half, Age::Grown, Age::Old] {
                let t = made_in(&whole, 0, age, 1.0).tree;
                let many = [&t.full, &t.mid, &t.far].map(|m| m.len() / (3 * STRIDE));
                let its = (many[2] - t.ends[2] / 3) as f64;
                let ((lo, hi, area), (far_lo, far_hi, far_area)) = (leaves(&t.mid), leaves(&t.far));
                let off = (0..3).map(|k| (lo[k] - far_lo[k]).abs().max((hi[k] - far_hi[k]).abs())).fold(0f32, f32::max) / t.radius as f32;
                let thick = if area > 0.0 { far_area / area } else { 1.0 };
                let told = format!("{sort:?} {seed} {age:?}: {many:?} triangles; its crown's box {off:.3} of its ball off; its leaves {thick:.2} of the middle one's");
                println!("{told}");
                let fewer = matches!(sort, Sort::Ribbed) || many[2] * 3 <= many[1] * 2 || many[2] < 1000;
                if its > LIMITS[age as usize][2] || !fewer || off > 0.15 || !(0.6..=1.6).contains(&thick) || t.far.iter().any(|v| !v.is_finite()) {
                    wrong.push(told);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
