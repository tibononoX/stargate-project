//! Where one goes on world 3000's ground (`desk/src/placed/destined.rs`): how high its mark is, whatever its world's coarse map has there.

use crate::common::shared::on_3000;
use desk::displays::heights::Reads;
use desk::placed::way_at;
use desk::start::From;
use sim::beat::Asked;
use sim::places::Place;
use sim::way::{To, What};

/// A spot picked on the highest peak: at first as high as the whole map has it, hundreds of metres inside the mountain; soon on the ground really there, read by a job, and
/// still so once something else of the store changes (ticket 282).
#[test]
fn a_place_high_in_the_mountains_is_on_its_ground() {
    on_3000(From { hour: Some(12.0), ..From::default() }, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let place = f.over.place().clone();
        let peak = [4.124_106_1, 52.322_844_2];
        let way = way_at(&place, peak);
        let (ground, _) = Reads::default().at(&place, way).expect("its ground");
        let map = place.high(way).max(0.0) + place.globe.land[0];
        assert!(ground - map > 300.0, "the map is far off there, or this holds nothing: {map:.0} m for {ground:.0}");
        f.goes(Some(To::new(Place::world("3000").expect("a world").on(peak[0], peak[1], 0.0), What::Spot, "")));
        let mut off = |f: &mut desk::flown::Flown| {
            f.step(&Asked { walks: true, ..Asked::default() });
            f.frame(card, pool, scene, 1.0 / 60.0).expect("a frame");
            let at = f.placed.going.at.expect("it is on this world").at;
            base::sums::length(at) - place.globe.radius - ground
        };
        println!("at first {:.0} m off its ground", off(f));
        let since = std::time::Instant::now();
        while off(f).abs() > 1.0 {
            assert!(since.elapsed().as_secs() < 60, "its ground was never read: {:.0} m off", off(f));
        }
        println!("on it after {:.1} s", since.elapsed().as_secs_f64());
        f.placed.star(41, "Chulak", true);
        for _ in 0..3 {
            assert!(off(f).abs() < 1.0, "as something else of the store changes");
        }
        f.goes(None);
    });
}
