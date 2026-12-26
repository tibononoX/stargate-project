//! No river climbs (docs/rust-plan/24, RW1): walked on the land as it is drawn near, both ways from rivers of the map's finest squares. By many more, and with where the worst are:
//! `world/examples/rivers`.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;
#[path = "../examples/rivers/walk.rs"]
#[allow(dead_code)]
mod walk;

use base::jobs::Pool;
use walk::{Lies, MAY, On, Walker, beside, stretches};
use world::map::ways::{V3, face_way};
use world::other_world::lat_lon_on_planet;
use world::worlds::Which;

fn told(w: V3) -> [f64; 2] {
    lat_lon_on_planet(3000, w).map(f64::to_degrees)
}
/// So many of its map's squares have their rivers walked.
const PLACES: usize = 10;

/// (Before it, 16 of 20 came back up by more, the worst by 104 m.)
#[test]
fn no_river_climbs() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let runs: Vec<usize> = (0..6 * size * size).filter(|c| (100.0..2500.0).contains(&map.cells[4 * c]) && map.water[4 * c + 2] > 0.7).collect();
    let ways: Vec<V3> = runs.iter().step_by(runs.len() / PLACES).map(|c| face_way(c / size / size, at(c % size), at(c / size % size))).collect();
    let all: Vec<_> = std::thread::scope(|s| {
        let each: Vec<_> = ways
            .iter()
            .map(|way| {
                let p = &p;
                s.spawn(move || {
                    let (mut w, mut begins) = (Walker::of(p), Vec::new());
                    beside(p, [*way].into_iter(), &mut Lies::default(), &mut begins);
                    let walked = begins.iter().filter_map(|b| {
                        let (first, u) = w.met(b)?;
                        let [ahead, behind] = [u, u.map(|v| -v)].map(|u| w.walk(first, u).0);
                        Some(behind.into_iter().rev().map(|o| On { along: -o.along, ..o }).chain([first]).chain(ahead).collect::<Vec<On>>())
                    });
                    walked.flat_map(|line| stretches(&line)).collect::<Vec<_>>()
                })
            })
            .collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let of = |what: fn(&walk::Stretch) -> f64| all.iter().map(what).sum::<f64>();
    let (long, fall, climb, most) = (of(|s| s.long), of(|s| s.fall), of(|s| s.climb), all.iter().map(|s| s.back).fold(0.0, f64::max));
    if let Some(s) = all.iter().max_by(|a, b| a.back.total_cmp(&b.back)) {
        println!("the worst, from {:.5?} to {:.5?}", told(s.between[0]), told(s.between[1]));
    }
    println!("{} stretches, {:.0} km: they fall {fall:.0} m and climb {climb:.1}, the worst {most:.1}", all.len(), long / 1000.0);
    assert!(all.len() >= 5 && long > 100_000.0, "{} stretches, {long} m", all.len());
    assert!(most <= MAY && climb < 0.001 * fall, "it climbs {climb} m for {fall} down, {most} m at once");
}
