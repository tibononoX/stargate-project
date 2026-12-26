//! Where the birds of world 3000 sing from by its gate: trees the game stands there.
#![allow(clippy::unwrap_used)]
mod common;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::round::There;
use desk::start::From;
use sound::place::{Around, Trees};
use world::worlds::Which;

/// What a bird is given to sing from is a tree the game stands there, as high as it is drawn, and the nearest one to the place asked.
#[test]
fn a_bird_is_given_a_tree_that_stands_there() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = desk::open::trust(&card, desk::told::By::default(), std::path::Path::new("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let there = There::of(&f);
    let ([ex, ey, ez], chart, place) = (there.listener.at, f.over.under.chart, f.over.place());
    let (mut given, mut none, mut later) = (Vec::new(), 0, 0);
    for k in 0..60 {
        let (a, d) = (f64::from(k) * 2.4, 18.0 + 100.0 * f64::from(k % 11) / 10.0);
        let (east, north) = (a.sin() * d, a.cos() * d);
        match there.land.tree([east as f32, north as f32], 12.0) {
            Trees::Tree(foot, high) => {
                let (at, asked) = ([ex + f64::from(foot.x), ez - f64::from(foot.z)], [ex + east, ez - north]);
                // (Each tree of its tile: how far from the place told and from the place asked, whether it is as high as a bird's.)
                let all = |trees: &[world::woods::Standing]| {
                    let one = |t: &world::woods::Standing| {
                        let [x, z] = t.on(place, &chart).0;
                        let tall = f.forest().model(t.tree).filter(|(_, m, _)| !m.lies).map_or(0.0, |(_, m, _)| m.top * t.shape()[1] * t.size);
                        ((x - at[0]).hypot(z - at[1]), (x - asked[0]).hypot(z - asked[1]), t.foot - ey, tall)
                    };
                    trees.iter().map(one).collect::<Vec<_>>()
                };
                let (its, trees) = f.forest().tiles().find_map(|(_, t)| all(t).into_iter().find(|t| t.0 < 0.01).map(|its| (its, all(t)))).expect("a tree of the game's");
                assert!((its.2 - f64::from(foot.y)).abs() < 0.01 && (its.3 - f64::from(high)).abs() < 0.01, "{its:?}, told {foot:?}, {high} m");
                assert!(its.1 < 12.0 && trees.iter().all(|t| t.3 < 3.0 || t.1 > its.1 - 0.01), "another is nearer");
                given.push(high);
            }
            Trees::None => none += 1,
            // (A window so small has few of the woods' tiles near.)
            Trees::Later => later += 1,
            Trees::Untold => panic!("the game knows its trees"),
        }
    }
    let (least, most) = (given.iter().copied().fold(f32::MAX, f32::min), given.iter().copied().fold(0.0, f32::max));
    println!("of 60 places round him, {} have a tree for a bird, {least:.0} to {most:.0} m high; {none} none, {later} are farther than its near tiles", given.len());
    assert!(given.len() > 30, "{} trees", given.len());
}
