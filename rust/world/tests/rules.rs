mod common;

use std::time::Instant;

use common::{POINTS, eights, given, one, points};

const PX: [f32; 3] = [0.5, 20.0, 200.0];

#[test]
fn eight_points_answer_as_one_to_the_bit() {
    // (A living world with its mountains' ranges too, 9b, i: today's blocks have none.)
    for (kind, ranged) in [("living", false), ("living", true), ("airless", false)] {
        let (mut world, lattices) = given(kind);
        if ranged {
            world.ranges_ = world::numbers::RANGES as f32;
            world.gullies_ = 1.0;
            world.spurs_ = world::numbers::SPURS as f32;
        }
        let all = points(&world, POINTS);
        for px in PX {
            let mut apart = 0;
            for p in all.chunks_exact(8) {
                let e = eights(&world, &lattices, p, px);
                for (p, e) in p.iter().zip(e) {
                    let o = one(&world, &lattices, p, px);
                    if o.map(f32::to_bits) != e.map(f32::to_bits) {
                        if apart == 0 {
                            println!("{kind} {px}: {o:?}\n{e:?}");
                        }
                        apart += 1;
                    }
                }
            }
            assert_eq!(apart, 0, "{kind}, seen {px} m at a time");
        }
    }
}

#[test]
#[ignore = "a timing"]
fn how_long_a_point_takes() {
    // (A living world with its mountains' ranges too, 9b, i: today's blocks have none.)
    for (kind, ranged) in [("living", false), ("living", true), ("airless", false)] {
        let (mut world, lattices) = given(kind);
        if ranged {
            world.ranges_ = world::numbers::RANGES as f32;
            world.gullies_ = 1.0;
            world.spurs_ = world::numbers::SPURS as f32;
        }
        let all = points(&world, if cfg!(debug_assertions) { 4_000 } else { POINTS });
        let time = |f: &dyn Fn() -> f32| {
            let t = Instant::now();
            assert!(f().is_finite());
            t.elapsed().as_nanos() as f64 / all.len() as f64
        };
        let mut told = format!("{kind}{}, ns a point, one at a time and eight:", if ranged { " with its ranges" } else { "" });
        let a = time(&|| all.iter().map(|p| world::land::one::State::new(&world, &lattices).reliefHere(p.q, p.land, p.over, p.climate, 2.0, 6.0, p.up, p.lies)).sum());
        let b = time(&|| all.chunks_exact(8).map(|p| relief(&world, &lattices, p)).sum());
        let c = time(&|| all.iter().map(|p| world::land::one::State::new(&world, &lattices).cratersHere(p.q, p.up, p.over, 2.0, 7)).sum());
        let d = time(&|| all.chunks_exact(8).map(|p| craters(&world, &lattices, p)).sum());
        told += &format!(" relief {a:.0} and {b:.0}, craters {c:.0} and {d:.0}");
        println!("{told}");
    }
}

fn relief(world: &world::given::World_, lattices: &world::given::Lattices, p: &[common::Point]) -> f32 {
    use common::eight;
    let mut s = world::land::eight::State::new(world, lattices);
    s.reliefHere(
        base::num::M8::all(true),
        eight(p, |p| p.q),
        eight(p, |p| p.land),
        eight(p, |p| p.over),
        eight(p, |p| p.climate),
        2.0,
        6.0,
        eight(p, |p| p.up),
        eight(p, |p| p.lies),
    )
    .array()
    .iter()
    .sum()
}
fn craters(world: &world::given::World_, lattices: &world::given::Lattices, p: &[common::Point]) -> f32 {
    use common::eight;
    let mut s = world::land::eight::State::new(world, lattices);
    s.cratersHere(base::num::M8::all(true), eight(p, |p| p.q), eight(p, |p| p.up), eight(p, |p| p.over), 2.0, 7).array().iter().sum()
}
