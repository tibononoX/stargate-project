//! A sky asks for no memory once it has had what it needs.
#![allow(unsafe_code)]

#[path = "common/told.rs"]
mod told;

use std::sync::Arc;

use base::jobs::Pool;
use told::{ASKED, ON, OURS};
use world::given::Frame;
use world::map::crew::Crew;
use world::sky::given::{Seen, give_light};
use world::sky::{Eye, Hour, Sky};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// A world's sky, its light and its numbers, an hour after another, from the ground and from space: once its lists are filled they ask for no more.
#[test]
fn a_sky_asks_for_no_memory() {
    let pool = Pool::new(4);
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(114)).expect("a gate's")), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut sky = Sky::new(&p).expect("its sky");
    let table = world::sky::light::SkyLight { values: vec![[0.1; 3]; 1024], top: sky.air.top };
    let (mut hour, mut frame, mut tones) = (Hour::default(), Box::new(<Frame as base::bytemuck::Zeroable>::zeroed()), Box::new([[0.0; 3]; 192]));
    // (Beats at life's pace; then each hours after the last; and with its suns as they truly are: their faces made again, their flares looked for.)
    for (step, truly) in [(16.0, false), (8e6, false), (16.0, true), (8e6, true)] {
        sky.look_at_suns(truly);
        let mut took = Vec::new();
        for k in 0..400 {
            let eye = if k % 2 == 0 { Eye::GATE } else { Eye { y: 4e5 * f64::from(k), high: 4e5 * f64::from(k), aloft: Some(1.0), ..Eye::GATE } };
            let from = std::time::Instant::now();
            ON.set(k > 200);
            sky.at(1.765e12 + step * f64::from(k), None, &eye, &mut hour);
            sky.tones.now(hour.season, &mut tones);
            let seen = Seen { adapt: 0.2, drawn_at: 0.2, stars: 1.0, suns_seen: [1.0; 3], look: None };
            sky.give(&hour, &eye, &seen, &mut frame);
            sky.give_seasons(&hour, &tones, &mut frame);
            std::hint::black_box(sky.give_faces(&hour, &eye, &seen, None));
            give_light(&sky.land_light(&hour, &eye, &table, 100.0, 3.0), [0.1; 3], &mut frame);
            ON.set(false);
            took.push(from.elapsed());
        }
        took.sort();
        println!("{step} ms apart: {:?} at the middle, {:?} at most; {} asked in all", took[200], took[399], ASKED.replace(0));
        assert_eq!(OURS.replace(0), 0, "a sky asks for memory");
    }
}
