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
use world::tiles::Cutter;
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

/// Round lakes with no way out no stream is left over its ground: old shorelines, floods' channels and the lake's own hollow cut none from under it (RW2). (Before, 8 in 10 were, half
/// of them by over 20 m.)
#[test]
fn no_stream_is_left_over_its_ground() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (w, planes) = (&p.mapped.plan.water, &p.mapped.planes);
    let cut = Cutter::of(&p.mapped.plan, &p.mapped.map, planes, 407.0, true);
    let ends: Vec<V3> = (0..w.down.len()).filter(|c| w.lake_of(*c).is_some_and(|l| l.closed && w.stands(l.cells[0] as usize))).filter_map(|c| cut.leaving(c)).map(|l| l.at).collect();
    let mut told = Lies::default();
    let mut each: Vec<Lies> = std::thread::scope(|s| {
        let all: Vec<_> = (0..8)
            .map(|n| {
                let (p, ways) = (&p, ends.iter().skip(n * ends.len() / 24).step_by(ends.len() / 3).copied().collect::<Vec<V3>>());
                s.spawn(move || {
                    let mut lies = Lies::default();
                    beside(p, ways.into_iter(), &mut lies, &mut Vec::new());
                    lies
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    each.iter_mut().for_each(|l| (0..4).for_each(|k| told[k].append(&mut l[k])));
    let over = &told[1];
    if let Some(l) = told.iter().flatten().find(|l| !l.0.is_finite()) {
        panic!("no land at all, at {:.5?}", self::told(l.1));
    }
    let under = over.iter().filter(|l| l.0 < -3.0).count();
    println!("{} places where a stream runs, {under} of them over 3 m under its water", over.len());
    assert!(over.len() > 200 && under * 20 < over.len(), "{under} of {}", over.len());
}

/// Every river that ends in a lake runs on under its water, falling all the way, to the lake's middle at its level; in one gone dry, to its lowest ground (RW2). (Before, it ended
/// half a map's cell short, some 50 km, on dry land wherever the lake had shrunk.)
#[test]
fn every_river_reaches_its_lake() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (map, plan, planes) = (&p.mapped.map, &p.mapped.plan, &p.mapped.planes);
    let cut = Cutter::of(plan, map, planes, 407.0, true);
    let (w, v) = (&plan.water, &plan.valleys);
    let (mut reach, mut dry) = (0, 0);
    for c in (0..w.down.len()).filter(|c| v.runs(*c)) {
        let Some(d) = w.next(c).filter(|d| cut.leaving(*d).is_none()) else { continue };
        let mut all = Vec::new();
        cut.chords(c, &mut all);
        let [.., before, a, b, e, last] = &all[..] else { panic!("no river of its own, at {c}") };
        let same = |a: V3, b: V3| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12);
        assert!(last.last && same(last.b, cut.grid.ways[d]), "it ends elsewhere, at {c}");
        let level = w.lake_of(d).filter(|_| w.stands(d)).map_or(f64::from(v.bed[d]), |l| l.level);
        assert!((last.bed_b - level).abs() < 0.01, "it ends at {} m, its lake at {level}, at {c}", last.bed_b);
        for [from, to] in [[before, a], [a, b], [b, e], [e, last]] {
            assert!(same(from.b, to.a) && from.bed_b == to.bed_a && to.bed_b <= to.bed_a, "it stops on its way, or climbs, at {c}");
        }
        (reach, dry) = (reach + 1, dry + usize::from(!w.stands(d)));
    }
    println!("{reach} rivers run into lakes, {dry} of them into dry ones");
    assert!(reach > 100, "{reach}");
}
