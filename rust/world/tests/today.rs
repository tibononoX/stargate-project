//! The relief and its craters against today's TypeScript (tools/today/answers/rules.ts): all of them where they were written out (rust/answers/), else the
//! few kept here.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use base::bytemuck::{self, Pod, Zeroable};
use base::num::{V2, V3};
use world::given::{Lattices, World_};
use world::land::one::State;

fn read<T: Pod>(folder: &Path, name: &str) -> Vec<T> {
    std::fs::read(folder.join(name)).unwrap().chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned).collect()
}

fn worlds() -> Vec<PathBuf> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let of = |p: PathBuf| std::fs::read_dir(p).map(|d| d.flatten().map(|e| e.path()).collect::<Vec<_>>()).unwrap_or_default();
    let all = of(here.join("../answers/rules"));
    if all.is_empty() { of(here.join("tests/given/today/rules")) } else { all }
}

/// m: today's sums are made in numbers twice as long, and its lattices' places told from the planet's middle.
const HILLS: (f64, f64) = (5e-4, 0.02);
const CRATERS: (f64, f64) = (1e-4, 0.02);

#[test]
fn the_relief_is_today_s() {
    let worlds = worlds();
    assert!(!worlds.is_empty());
    for folder in worlds {
        let world: World_ = bytemuck::pod_read_unaligned(&read::<u8>(&folder, "world.u8")[..size_of::<World_>()]);
        let (cell, within): (Vec<[i32; 3]>, Vec<[f32; 3]>) = (read(&folder, "cell.i32"), read(&folder, "within.f32"));
        let mut lattices = Lattices::zeroed();
        for k in 0..cell.len() {
            (lattices.cell[k].x, lattices.cell[k].y, lattices.cell[k].z) = (cell[k][0], cell[k][1], cell[k][2]);
            (lattices.within[k].x, lattices.within[k].y, lattices.within[k].z) = (within[k][0], within[k][1], within[k][2]);
        }
        let (points, answers): (Vec<[f32; 13]>, Vec<[f64; 2]>) = (read(&folder, "points.f32"), read(&folder, "answers.f64"));
        let mut s = State::new(&world, &lattices);
        let (mut sum, mut most) = ([0.0; 2], [(0.0, 0); 2]);
        for (k, (p, a)) in points.iter().zip(&answers).enumerate() {
            let q = V3::new(p[0], p[1], p[2]);
            let h = s.reliefHere(q, V2::new(p[6], p[7]), p[8], V3::new(p[9], p[10], p[11]), p[12], 3.0 * p[12]);
            let c = s.cratersHere(q, V3::new(p[3], p[4], p[5]), p[8], p[12], 7);
            for (i, v) in [h, c].into_iter().enumerate() {
                let d = (f64::from(v) - a[i]).abs();
                sum[i] += d;
                if d > most[i].0 {
                    most[i] = (d, k);
                }
            }
        }
        let mean = sum.map(|v| v / points.len() as f64);
        let deep = answers.iter().map(|a| a[1].abs()).fold(0.0, f64::max);
        println!(
            "{}: hills {:.1e} m on average, {:.1e} at most; craters (to {deep:.0} m) {:.1e}, {:.1e}",
            folder.file_name().unwrap().display(),
            mean[0],
            most[0].0,
            mean[1],
            most[1].0
        );
        assert!(mean[0] < HILLS.0 && most[0].0 < HILLS.1, "hills, point {}", most[0].1);
        assert!(mean[1] < CRATERS.0 && most[1].0 < CRATERS.1, "craters, point {}", most[1].1);
    }
}
